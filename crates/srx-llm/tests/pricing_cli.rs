//! Integration tests for signed `PricingRateCardV1` consumption in `srx-llm catalog`.

use ed25519_dalek::SigningKey;
use serde_json::{Value, json};
use srx_policy::sign_pricing_rate_card_v1;
use srx_proto::{
    ModelPriceOverride, OrgKeySig, PRICING_RATE_CARD_V1_SCHEMA_VER, PricingRateCardV1,
};
use std::collections::BTreeMap;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn llm_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_srx-llm"))
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[test]
fn catalog_applies_verified_pricing_rate_card_and_fails_closed_on_tamper() -> TestResult {
    let now_ns = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as i64;
    let base = std::env::temp_dir().join(format!(
        "srx-llm-pricing-cli-{}-{}",
        std::process::id(),
        now_ns
    ));
    std::fs::create_dir_all(&base)?;

    // 1. Baseline catalog output without --pricing-card.
    let base_out = llm_bin().args(["catalog", "--json"]).output()?;
    assert!(
        base_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&base_out.stderr)
    );
    let base_json: Value = serde_json::from_slice(&base_out.stdout)?;
    let base_digest = base_json["digest_sha256"]
        .as_str()
        .ok_or("missing base digest_sha256")?
        .to_owned();
    assert_eq!(base_digest.len(), 64);
    assert!(base_json.get("pricing_card_verified").is_none());

    // 2. Sign a PricingRateCardV1 and write quorum roots.
    let sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let vk_hex = hex_lower(&sk.verifying_key().to_bytes());
    let roots_path = base.join("roots.json");
    std::fs::write(
        &roots_path,
        serde_json::to_vec(&json!({
            "schema_ver": 1,
            "roots": {
                "acme": {
                    "signer_set_epoch": 1,
                    "keys": {
                        "k1": vk_hex,
                    }
                }
            }
        }))?,
    )?;

    let mut overrides = BTreeMap::new();
    overrides.insert(
        "gpt-5".to_owned(),
        ModelPriceOverride {
            input_micro_usd_per_mtok: 1_500_000,
            output_micro_usd_per_mtok: 3_000_000,
        },
    );
    overrides.insert(
        "claude-sonnet-4".to_owned(),
        ModelPriceOverride {
            input_micro_usd_per_mtok: 2_000_000,
            output_micro_usd_per_mtok: 9_000_000,
        },
    );
    let mut card = PricingRateCardV1 {
        schema_ver: PRICING_RATE_CARD_V1_SCHEMA_VER,
        org_scope: "acme".to_owned(),
        signer_set_epoch: 1,
        revision_epoch: 7,
        issued_ns: now_ns.saturating_sub(1_000_000_000),
        expires_ns: now_ns.saturating_add(3_600_000_000_000),
        zero_byok_markup: true,
        overrides,
        signature: OrgKeySig {
            key_id: "k1".to_owned(),
            signature_hex: String::new(),
        },
    };
    card.signature = sign_pricing_rate_card_v1(&card, "k1", &sk);
    let card_path = base.join("pricing.json");
    std::fs::write(&card_path, serde_json::to_vec(&card)?)?;

    // 3. Verified override changes catalog digest and surfaces overridden prices.
    let ov_out = llm_bin()
        .args(["catalog", "--pricing-card"])
        .arg(&card_path)
        .arg("--pricing-roots")
        .arg(&roots_path)
        .args(["--min-pricing-epoch", "7", "--json"])
        .output()?;
    assert!(
        ov_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ov_out.stderr)
    );
    let ov_json: Value = serde_json::from_slice(&ov_out.stdout)?;
    assert_eq!(ov_json["pricing_card_verified"], true);
    assert_eq!(ov_json["pricing_revision_epoch"], 7);
    assert_eq!(ov_json["override_count"], 2);
    let ov_digest = ov_json["digest_sha256"]
        .as_str()
        .ok_or("missing override digest_sha256")?;
    assert_ne!(ov_digest, base_digest);
    assert_eq!(
        ov_json["pricing_rev_sha256"].as_str().map(str::len),
        Some(64)
    );
    assert_eq!(
        ov_json["overrides"]["gpt-5"]["input_micro_usd_per_mtok"],
        1_500_000
    );
    assert_eq!(
        ov_json["overrides"]["gpt-5"]["output_micro_usd_per_mtok"],
        3_000_000
    );
    assert_eq!(
        ov_json["overrides"]["claude-sonnet-4"]["output_micro_usd_per_mtok"],
        9_000_000
    );

    // 4. Missing --pricing-roots fails closed.
    assert!(
        !llm_bin()
            .args(["catalog", "--pricing-card"])
            .arg(&card_path)
            .arg("--json")
            .output()?
            .status
            .success()
    );

    // 5. Rollback (--min-pricing-epoch > revision_epoch) fails closed.
    assert!(
        !llm_bin()
            .args(["catalog", "--pricing-card"])
            .arg(&card_path)
            .arg("--pricing-roots")
            .arg(&roots_path)
            .args(["--min-pricing-epoch", "8", "--json"])
            .output()?
            .status
            .success()
    );

    // 6. Tampered override price fails closed.
    let mut bad_card = serde_json::to_value(&card)?;
    bad_card["overrides"]["gpt-5"]["input_micro_usd_per_mtok"] = Value::from(1);
    let bad_path = base.join("pricing-tampered.json");
    std::fs::write(&bad_path, serde_json::to_vec(&bad_card)?)?;
    assert!(
        !llm_bin()
            .args(["catalog", "--pricing-card"])
            .arg(&bad_path)
            .arg("--pricing-roots")
            .arg(&roots_path)
            .arg("--json")
            .output()?
            .status
            .success()
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}
