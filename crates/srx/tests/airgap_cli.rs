//! CLI integration tests for `ADR-0017` (`srx doctor --airgap`, `srx bundle`, `srx depot sync`).

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let p = std::env::temp_dir().join(format!(
        "srx-airgap-cli-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::create_dir_all(&p);
    p
}

#[test]
fn bundle_help_omits_verify_and_depot_help_lists_sync() -> Result<(), String> {
    let bundle = Command::new(SRX_BIN)
        .args(["bundle", "--help"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(bundle.status.success());
    let text = String::from_utf8_lossy(&bundle.stdout);
    for cmd in ["export", "inspect", "import", "promote", "discard"] {
        assert!(text.contains(cmd), "bundle --help missing `{cmd}`: {text}");
    }
    assert!(
        !text
            .lines()
            .any(|l| { l.split_whitespace().next() == Some("verify") }),
        "bundle --help must not include two-pass `verify`: {text}"
    );

    let depot = Command::new(SRX_BIN)
        .args(["depot", "--help"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(depot.status.success());
    let dtext = String::from_utf8_lossy(&depot.stdout);
    assert!(
        dtext.contains("sync"),
        "depot --help missing `sync`: {dtext}"
    );
    Ok(())
}

#[test]
fn doctor_airgap_sarif_and_advisory_and_proxy_redaction() -> Result<(), String> {
    let out = Command::new(SRX_BIN)
        .args(["doctor", "--airgap", "--sarif"])
        .env("HTTP_PROXY", "http://user:secretpass@127.0.0.1:8080")
        .output()
        .map_err(|e| e.to_string())?;
    let code = out.status.code().unwrap_or(255);
    assert!(
        matches!(code, 0 | 10 | 11 | 12 | 13),
        "unexpected doctor --airgap exit code {code}"
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stdout.contains("secretpass"),
        "proxy secret leaked to stdout"
    );
    assert!(
        !stderr.contains("secretpass"),
        "proxy secret leaked to stderr"
    );
    assert!(stdout.contains("SRX-AIRGAP-AMBIENT-EGRESS"));
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).map_err(|e| format!("invalid SARIF JSON: {e}"))?;
    assert_eq!(parsed["version"], "2.1.0");

    let adv = Command::new(SRX_BIN)
        .args(["doctor", "--airgap", "--sarif", "--advisory"])
        .output()
        .map_err(|e| e.to_string())?;
    let adv_stdout = String::from_utf8_lossy(&adv.stdout);
    let adv_doc: serde_json::Value =
        serde_json::from_str(&adv_stdout).map_err(|e| format!("invalid advisory SARIF: {e}"))?;
    if let Some(results) = adv_doc["runs"][0]["results"].as_array() {
        for r in results {
            if r["ruleId"] == "SRX-AIRGAP-SANDBOX-TIER" {
                assert_eq!(r["level"], "warning");
            }
        }
    }
    Ok(())
}

#[test]
fn bundle_export_blocks_encoded_secrets_opaque_and_unlinked_pqc() -> Result<(), String> {
    let base = temp_dir("export-gates");
    let state = base.join("state");

    // 1. Percent-encoded and base64-encoded secrets rejected without leaking tokens.
    let secret_file = base.join("encoded.txt");
    fs::write(
        &secret_file,
        "token=ghp%5fabcdef1234567890\nZ2hwX2FiY2RlZjEyMzQ1Njc4OTA=\n",
    )
    .map_err(|e| e.to_string())?;
    let sec_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(base.join("media_sec"))
        .arg("--input")
        .arg(&secret_file)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!sec_out.status.success());
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&sec_out.stdout),
        String::from_utf8_lossy(&sec_out.stderr)
    );
    assert!(!combined.contains("abcdef1234567890"));
    assert!(!combined.contains("Z2hwX2FiY2RlZjEyMzQ1Njc4OTA="));

    // 2. Opaque binary file rejected without OrgMdm + receipt.
    let bin_file = base.join("weights.bin");
    fs::write(&bin_file, [0u8, 0x01, 0x02, 0x03]).map_err(|e| e.to_string())?;
    let bin_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(base.join("media_bin"))
        .arg("--input")
        .arg(&bin_file)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bin_out.status.success());

    // 3. Clean file fails closed when srx-pqc-sys G17.5 archive is absent.
    let clean_file = base.join("clean.txt");
    fs::write(&clean_file, "clean offline notes\n").map_err(|e| e.to_string())?;
    let clean_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(base.join("media_clean"))
        .arg("--input")
        .arg(&clean_file)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!clean_out.status.success());
    let clean_err = String::from_utf8_lossy(&clean_out.stderr);
    assert!(
        clean_err.contains("srx-pqc-sys") || clean_err.contains("archive absent"),
        "expected fail-closed PQC error, got: {clean_err}"
    );

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_inspect_validates_manifest_and_sig_length() -> Result<(), String> {
    let base = temp_dir("inspect");
    let depot = base.join("depot");
    fs::create_dir_all(&depot).map_err(|e| e.to_string())?;

    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(1_000_000_000);
    let created = now_ns - 5_000_000_000;
    let commitment = "ab".repeat(48);
    let slice_b3 = "11".repeat(32);
    let slice_sha = "22".repeat(32);
    let manifest = format!(
        r#"format_version = 1
bundle_id = "bnd-inspect-1"
created_unix_ns = {created}
export_ttl_ns = 3600000000000
export_scan_class = "Clean"
manifest_commitment_xof48 = "{commitment}"
crl_epoch = 1
entries = []

[[slices]]
name = "part-0001.bin"
byte_len = 16
blake3_hex = "{slice_b3}"
sha256_hex = "{slice_sha}"
"#
    );
    fs::write(depot.join("manifest.toml"), manifest).map_err(|e| e.to_string())?;
    fs::write(depot.join("manifest.sig"), vec![0x42u8; 3_405]).map_err(|e| e.to_string())?;

    let ok = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        ok.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&ok.stdout).map_err(|e| format!("invalid inspect JSON: {e}"))?;
    assert_eq!(parsed["bundle_id"], "bnd-inspect-1");
    assert_eq!(parsed["sig_bytes"], 3_405);
    assert_eq!(parsed["sig_verified"], false);

    // Wrong signature length must fail.
    fs::write(depot.join("manifest.sig"), vec![0x42u8; 64]).map_err(|e| e.to_string())?;
    let bad_sig = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_sig.status.success());

    // Oversized manifest (> 256 KiB) must fail.
    fs::write(depot.join("manifest.sig"), vec![0x42u8; 3_405]).map_err(|e| e.to_string())?;
    fs::write(depot.join("manifest.toml"), vec![b'a'; 256 * 1024 + 1])
        .map_err(|e| e.to_string())?;
    let big = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!big.status.success());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_live_g17_5_export_inspect_import_promote_and_tamper_rejection() -> Result<(), String> {
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        eprintln!("skipping live G17.5 E2E test: srx-pqc-sys archive is not linked");
        return Ok(());
    }

    let base = temp_dir("g17-e2e");
    let src_state = base.join("src_state");
    let dst_state = base.join("dst_state");
    let depot = base.join("depot");
    let promoted = base.join("promoted");
    let vk_path = base.join("vk.bin");
    let sk_path = base.join("sk.bin");
    let input_path = base.join("notes.txt");

    let seed = [0x5Au8; srx_sandbox_sys::pqc::PQC_COMPSIG_KEYGEN_SEED_BYTES];
    let (vk, sk) = srx_sandbox_sys::pqc::compsig_keypair(&seed)
        .map_err(|e| format!("compsig_keypair failed: {e}"))?;
    fs::write(&vk_path, vk).map_err(|e| e.to_string())?;
    fs::write(&sk_path, sk).map_err(|e| e.to_string())?;
    fs::write(
        &input_path,
        "release notes\n\x1b[31mstyled\x1b[0m\u{202E}safe\n",
    )
    .map_err(|e| e.to_string())?;

    // 1. Export sealed .srx-depot/ bundle signed with real G17.5 archive.
    let exp_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(&depot)
        .arg("--input")
        .arg(&input_path)
        .args([
            "--kind",
            "text",
            "--license",
            "Apache-2.0",
            "--crl-epoch",
            "3",
        ])
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&src_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        exp_out.status.success(),
        "export stderr: {}",
        String::from_utf8_lossy(&exp_out.stderr)
    );
    let exp_json: serde_json::Value =
        serde_json::from_slice(&exp_out.stdout).map_err(|e| format!("invalid export JSON: {e}"))?;
    let bundle_id = exp_json["bundle_id"]
        .as_str()
        .ok_or_else(|| "missing bundle_id in export JSON".to_owned())?
        .to_owned();
    assert_eq!(exp_json["scan_class"], "Clean");
    assert_eq!(exp_json["slices"], 1);
    let commitment = exp_json["manifest_commitment_xof48"]
        .as_str()
        .ok_or_else(|| "missing manifest_commitment_xof48".to_owned())?;
    assert_eq!(commitment.len(), 96);
    let sig_len = fs::metadata(depot.join("manifest.sig"))
        .map_err(|e| e.to_string())?
        .len();
    assert_eq!(sig_len, srx_sandbox_sys::pqc::PQC_COMPSIG_SIG_BYTES as u64);

    // 2. Inspect bundle with real G17.5 verifying key.
    let insp_out = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        insp_out.status.success(),
        "inspect stderr: {}",
        String::from_utf8_lossy(&insp_out.stderr)
    );
    let insp_json: serde_json::Value = serde_json::from_slice(&insp_out.stdout)
        .map_err(|e| format!("invalid inspect JSON: {e}"))?;
    assert_eq!(insp_json["bundle_id"], bundle_id);
    assert_eq!(
        insp_json["sig_bytes"],
        srx_sandbox_sys::pqc::PQC_COMPSIG_SIG_BYTES
    );
    assert_eq!(insp_json["sig_verified"], true);
    assert_eq!(insp_json["crl_epoch"], 3);
    assert_eq!(insp_json["slices"], 1);
    assert_eq!(insp_json["entries"], 1);

    // 3. Import into 0700 quarantine with Lane B classification.
    let imp_out = Command::new(SRX_BIN)
        .args(["bundle", "import", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .args(["--min-crl-epoch", "3"])
        .arg("--state-dir")
        .arg(&dst_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        imp_out.status.success(),
        "import stderr: {}",
        String::from_utf8_lossy(&imp_out.stderr)
    );
    let imp_json: serde_json::Value =
        serde_json::from_slice(&imp_out.stdout).map_err(|e| format!("invalid import JSON: {e}"))?;
    assert_eq!(imp_json["state"], "Verified");
    assert_eq!(
        imp_json["lane"],
        srx_policy::QuarantineLane::HumanReview as u8
    );
    let import_id = imp_json["import_id"]
        .as_str()
        .ok_or_else(|| "missing import_id in import JSON".to_owned())?
        .to_owned();

    // 4. Promote without --human-approved must be denied by Cedar inv-13c.
    let denied = Command::new(SRX_BIN)
        .args(["bundle", "promote", &import_id, "--to"])
        .arg(&promoted)
        .arg("--state-dir")
        .arg(&dst_state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!denied.status.success());

    // 5. Promote with --human-approved succeeds and strips terminal hazards.
    let prom_out = Command::new(SRX_BIN)
        .args(["bundle", "promote", &import_id, "--to"])
        .arg(&promoted)
        .arg("--human-approved")
        .arg("--state-dir")
        .arg(&dst_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        prom_out.status.success(),
        "promote stderr: {}",
        String::from_utf8_lossy(&prom_out.stderr)
    );
    let prom_json: serde_json::Value = serde_json::from_slice(&prom_out.stdout)
        .map_err(|e| format!("invalid promote JSON: {e}"))?;
    assert_eq!(prom_json["state"], "Promoted");

    let mut promoted_files = Vec::new();
    for entry in fs::read_dir(&promoted).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_file() {
            promoted_files.push(entry.path());
        }
    }
    assert_eq!(promoted_files.len(), 1);
    let promoted_text = fs::read_to_string(&promoted_files[0]).map_err(|e| e.to_string())?;
    assert_eq!(promoted_text, "release notes\nstyledsafe\n");

    // 6a. Tampered signature must fail both inspect and import.
    let sig_path = depot.join("manifest.sig");
    let orig_sig = fs::read(&sig_path).map_err(|e| e.to_string())?;
    let mut bad_sig = orig_sig.clone();
    bad_sig[17] ^= 0x01;
    fs::write(&sig_path, &bad_sig).map_err(|e| e.to_string())?;

    let bad_insp = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_insp.status.success());

    let bad_imp_sig = Command::new(SRX_BIN)
        .args(["bundle", "import", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--state-dir")
        .arg(&dst_state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_imp_sig.status.success());

    // 6b. Restored signature with tampered slice must fail import dual-digest check.
    fs::write(&sig_path, &orig_sig).map_err(|e| e.to_string())?;
    let slices_dir = depot.join("slices");
    let mut slice_path = None;
    for entry in fs::read_dir(&slices_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_file() {
            slice_path = Some(entry.path());
            break;
        }
    }
    let slice_path = slice_path.ok_or_else(|| "missing slice file in depot/slices".to_owned())?;
    let mut slice_bytes = fs::read(&slice_path).map_err(|e| e.to_string())?;
    slice_bytes[0] ^= 0x01;
    fs::write(&slice_path, &slice_bytes).map_err(|e| e.to_string())?;

    let bad_imp_slice = Command::new(SRX_BIN)
        .args(["bundle", "import", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--state-dir")
        .arg(&dst_state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_imp_slice.status.success());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

fn sha256_lower_hex(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = sha2::Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for &b in &digest {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[test]
fn depot_sync_live_g17_5_lane_a_auto_promote_and_unpinned_lane_c() -> Result<(), String> {
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        eprintln!("skipping live G17.5 depot sync test: srx-pqc-sys archive is not linked");
        return Ok(());
    }

    let base = temp_dir("g17-depot-sync");
    let src_state = base.join("src_state");
    let dst_state_a = base.join("dst_state_a");
    let dst_state_c = base.join("dst_state_c");
    let depot = base.join("depot");
    let promoted_a = base.join("promoted_a");
    let promoted_c = base.join("promoted_c");
    let vk_path = base.join("vk.bin");
    let sk_path = base.join("sk.bin");
    let crate_path = base.join("dep.crate");
    let lock_match = base.join("Cargo.lock");
    let lock_mismatch = base.join("Cargo.mismatch.lock");

    let seed = [0x6Bu8; srx_sandbox_sys::pqc::PQC_COMPSIG_KEYGEN_SEED_BYTES];
    let (vk, sk) = srx_sandbox_sys::pqc::compsig_keypair(&seed)
        .map_err(|e| format!("compsig_keypair failed: {e}"))?;
    fs::write(&vk_path, vk).map_err(|e| e.to_string())?;
    fs::write(&sk_path, sk).map_err(|e| e.to_string())?;

    let payload = b"pure-rust-offline-crate-payload\n";
    fs::write(&crate_path, payload).map_err(|e| e.to_string())?;
    let crate_sha = sha256_lower_hex(payload);
    fs::write(&lock_match, format!("checksum = \"{crate_sha}\"\n")).map_err(|e| e.to_string())?;
    fs::write(
        &lock_mismatch,
        format!("checksum = \"{}\"\n", "0".repeat(64)),
    )
    .map_err(|e| e.to_string())?;

    let exp_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(&depot)
        .arg("--input")
        .arg(&crate_path)
        .args(["--kind", "crate", "--license", "MIT", "--crl-epoch", "4"])
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&src_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        exp_out.status.success(),
        "export stderr: {}",
        String::from_utf8_lossy(&exp_out.stderr)
    );

    // Matching local Cargo.lock checksum auto-promotes Lane A.
    let sync_a = Command::new(SRX_BIN)
        .args(["depot", "sync", "--in"])
        .arg(&depot)
        .arg("--to")
        .arg(&promoted_a)
        .arg("--verifying-key")
        .arg(&vk_path)
        .args(["--min-crl-epoch", "4"])
        .arg("--local-cargo-lock")
        .arg(&lock_match)
        .arg("--state-dir")
        .arg(&dst_state_a)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        sync_a.status.success(),
        "sync Lane A stderr: {}",
        String::from_utf8_lossy(&sync_a.stderr)
    );
    let json_a: serde_json::Value =
        serde_json::from_slice(&sync_a.stdout).map_err(|e| format!("invalid sync A JSON: {e}"))?;
    assert_eq!(json_a["lane"], srx_policy::QuarantineLane::AutoPinned as u8);
    assert_eq!(json_a["state"], "Promoted");

    let mut promoted_files = Vec::new();
    for entry in fs::read_dir(&promoted_a).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_file() {
            promoted_files.push(entry.path());
        }
    }
    assert_eq!(promoted_files.len(), 1);
    let promoted_bytes = fs::read(&promoted_files[0]).map_err(|e| e.to_string())?;
    assert_eq!(promoted_bytes, payload);

    // Mismatched Cargo.lock checksum stays Verified in Lane C without auto-promotion.
    let sync_c = Command::new(SRX_BIN)
        .args(["depot", "sync", "--in"])
        .arg(&depot)
        .arg("--to")
        .arg(&promoted_c)
        .arg("--verifying-key")
        .arg(&vk_path)
        .args(["--min-crl-epoch", "4"])
        .arg("--local-cargo-lock")
        .arg(&lock_mismatch)
        .arg("--state-dir")
        .arg(&dst_state_c)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        sync_c.status.success(),
        "sync Lane C stderr: {}",
        String::from_utf8_lossy(&sync_c.stderr)
    );
    let json_c: serde_json::Value =
        serde_json::from_slice(&sync_c.stdout).map_err(|e| format!("invalid sync C JSON: {e}"))?;
    assert_eq!(json_c["lane"], srx_policy::QuarantineLane::Hardened as u8);
    assert_eq!(json_c["state"], "Verified");
    assert!(!promoted_c.exists());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_export_live_g17_5_tainted_single_use_receipt_and_replay_rejection() -> Result<(), String>
{
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        eprintln!("skipping live G17.5 receipt replay test: srx-pqc-sys archive is not linked");
        return Ok(());
    }

    let base = temp_dir("g17-receipt-replay");
    let state = base.join("state");
    let depot_ok = base.join("depot_ok");
    let depot_replay = base.join("depot_replay");
    let media_obstacle = base.join("media-file-not-dir");
    let vk_path = base.join("vk.bin");
    let sk_path = base.join("sk.bin");
    let input_path = base.join("tainted.txt");
    let rcpt_path = base.join("rcpt.json");

    let seed = [0x7Cu8; srx_sandbox_sys::pqc::PQC_COMPSIG_KEYGEN_SEED_BYTES];
    let (vk, sk) = srx_sandbox_sys::pqc::compsig_keypair(&seed)
        .map_err(|e| format!("compsig_keypair failed: {e}"))?;
    fs::write(&vk_path, vk).map_err(|e| e.to_string())?;
    fs::write(&sk_path, sk).map_err(|e| e.to_string())?;

    let payload = b"clean tainted-lineage notes\n";
    fs::write(&input_path, payload).map_err(|e| e.to_string())?;
    fs::write(&media_obstacle, b"obstacle").map_err(|e| e.to_string())?;

    // 1. Tainted export without receipt must fail closed (Cedar inv-13a).
    let denied = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(base.join("depot_no_rcpt"))
        .arg("--input")
        .arg(&input_path)
        .args(["--tainted", "--crl-epoch", "2"])
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!denied.status.success());

    // Build deterministic single-use receipt bound to the exact manifest commitment.
    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(1_000_000_000);
    let created_ns = now_ns - 5_000_000_000;
    let ttl_ns = 3_600_000_000_000i64;
    let bundle_id = "rcpt-live-g17-1";
    let slice = srx_sys::DepotSlice {
        name: "part-0001.bin".to_owned(),
        byte_len: payload.len() as u64,
        blake3_hex: blake3::hash(payload).to_hex().to_string(),
        sha256_hex: sha256_lower_hex(payload),
    };
    let entry = srx_sys::DepotEntry {
        kind: "text".to_owned(),
        path: "tainted.txt".to_owned(),
        license_spdx: "Apache-2.0".to_owned(),
        slice_ref: "part-0001.bin".to_owned(),
        extra_slices: Vec::new(),
    };
    let commitment = srx_sys::compute_manifest_commitment_xof48(
        bundle_id,
        created_ns,
        ttl_ns,
        "Clean",
        2,
        &[slice],
        &[entry],
        Some(bundle_id),
    );
    let receipt = srx_proto::AirgapExportReceipt {
        receipt_id: bundle_id.to_owned(),
        manifest_commitment_xof48: commitment,
        issuer_key_id: "issuer-g17-test".to_owned(),
        org_mdm_authorized: false,
        created_unix_ns: created_ns,
        export_ttl_ns: ttl_ns,
    };
    let rcpt_json = serde_json::to_string(&receipt).map_err(|e| e.to_string())?;
    fs::write(&rcpt_path, rcpt_json).map_err(|e| e.to_string())?;

    // 2. Media copy failure must preserve the single-use receipt unconsumed.
    let fail_copy = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(&media_obstacle)
        .arg("--input")
        .arg(&input_path)
        .args([
            "--kind",
            "text",
            "--license",
            "Apache-2.0",
            "--crl-epoch",
            "2",
            "--tainted",
            "--bundle-id",
            bundle_id,
        ])
        .arg("--receipt")
        .arg(&rcpt_path)
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!fail_copy.status.success());

    // 3. Retry with valid media directory consumes receipt and emits valid G17.5 signature.
    let ok_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(&depot_ok)
        .arg("--input")
        .arg(&input_path)
        .args([
            "--kind",
            "text",
            "--license",
            "Apache-2.0",
            "--crl-epoch",
            "2",
            "--tainted",
            "--bundle-id",
            bundle_id,
        ])
        .arg("--receipt")
        .arg(&rcpt_path)
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        ok_out.status.success(),
        "export with receipt stderr: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let ok_json: serde_json::Value =
        serde_json::from_slice(&ok_out.stdout).map_err(|e| format!("invalid export JSON: {e}"))?;
    assert_eq!(ok_json["receipt_consumed"], true);
    assert_eq!(ok_json["bundle_id"], bundle_id);

    let insp_out = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot_ok)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        insp_out.status.success(),
        "inspect stderr: {}",
        String::from_utf8_lossy(&insp_out.stderr)
    );
    let insp_json: serde_json::Value = serde_json::from_slice(&insp_out.stdout)
        .map_err(|e| format!("invalid inspect JSON: {e}"))?;
    assert_eq!(insp_json["sig_verified"], true);

    // 4. Replaying the same receipt must fail closed.
    let replay_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(&depot_replay)
        .arg("--input")
        .arg(&input_path)
        .args([
            "--kind",
            "text",
            "--license",
            "Apache-2.0",
            "--crl-epoch",
            "2",
            "--tainted",
            "--bundle-id",
            bundle_id,
        ])
        .arg("--receipt")
        .arg(&rcpt_path)
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!replay_out.status.success());
    let replay_err = String::from_utf8_lossy(&replay_out.stderr);
    assert!(
        replay_err.contains("already consumed"),
        "expected already consumed error, got: {replay_err}"
    );

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_live_g17_5_multi_slice_split_and_byte_exact_reassembly() -> Result<(), String> {
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        eprintln!("skipping live G17.5 multi-slice test: srx-pqc-sys archive is not linked");
        return Ok(());
    }

    let base = temp_dir("g17-multi-slice");
    let src_state = base.join("src_state");
    let dst_state = base.join("dst_state");
    let depot = base.join("depot");
    let promoted = base.join("promoted");
    let vk_path = base.join("vk.bin");
    let sk_path = base.join("sk.bin");
    let input_path = base.join("large_notes.txt");

    let seed = [0x8Du8; srx_sandbox_sys::pqc::PQC_COMPSIG_KEYGEN_SEED_BYTES];
    let (vk, sk) = srx_sandbox_sys::pqc::compsig_keypair(&seed)
        .map_err(|e| format!("compsig_keypair failed: {e}"))?;
    fs::write(&vk_path, vk).map_err(|e| e.to_string())?;
    fs::write(&sk_path, sk).map_err(|e| e.to_string())?;

    let mut payload = String::with_capacity(14_000);
    for i in 0..700 {
        payload.push_str(&format!("line-{i:04}-0123456789\n"));
    }
    fs::write(&input_path, payload.as_bytes()).map_err(|e| e.to_string())?;

    let exp_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(&depot)
        .arg("--input")
        .arg(&input_path)
        .args([
            "--kind",
            "text",
            "--license",
            "Apache-2.0",
            "--crl-epoch",
            "5",
            "--max-slice-bytes",
            "4096",
        ])
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&src_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        exp_out.status.success(),
        "export stderr: {}",
        String::from_utf8_lossy(&exp_out.stderr)
    );
    let exp_json: serde_json::Value =
        serde_json::from_slice(&exp_out.stdout).map_err(|e| format!("export JSON: {e}"))?;
    assert_eq!(exp_json["slices"], 4);

    let insp_out = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(insp_out.status.success());
    let insp_json: serde_json::Value =
        serde_json::from_slice(&insp_out.stdout).map_err(|e| format!("inspect JSON: {e}"))?;
    assert_eq!(insp_json["sig_verified"], true);
    assert_eq!(insp_json["slices"], 4);

    let imp_out = Command::new(SRX_BIN)
        .args(["bundle", "import", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .args(["--min-crl-epoch", "5"])
        .arg("--state-dir")
        .arg(&dst_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        imp_out.status.success(),
        "import stderr: {}",
        String::from_utf8_lossy(&imp_out.stderr)
    );
    let imp_json: serde_json::Value =
        serde_json::from_slice(&imp_out.stdout).map_err(|e| format!("import JSON: {e}"))?;
    let import_id = imp_json["import_id"]
        .as_str()
        .ok_or_else(|| "missing import_id".to_owned())?
        .to_owned();

    let prom_out = Command::new(SRX_BIN)
        .args(["bundle", "promote", &import_id, "--to"])
        .arg(&promoted)
        .arg("--human-approved")
        .arg("--state-dir")
        .arg(&dst_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        prom_out.status.success(),
        "promote stderr: {}",
        String::from_utf8_lossy(&prom_out.stderr)
    );

    let reassembled = fs::read_to_string(promoted.join("large_notes.txt"))
        .map_err(|e| format!("read promoted multi-slice file: {e}"))?;
    assert_eq!(reassembled, payload);

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_live_g17_5_revoked_verifying_key_rejected_fail_closed() -> Result<(), String> {
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        eprintln!("skipping live G17.5 revoked key test: srx-pqc-sys archive is not linked");
        return Ok(());
    }

    let base = temp_dir("g17-revoked-vk");
    let src_state = base.join("src_state");
    let dst_state = base.join("dst_state");
    let depot = base.join("depot");
    let vk_path = base.join("vk.bin");
    let sk_path = base.join("sk.bin");
    let input_path = base.join("notes.txt");
    let revoked_path = base.join("revoked_keys.txt");

    let seed = [0x9Eu8; srx_sandbox_sys::pqc::PQC_COMPSIG_KEYGEN_SEED_BYTES];
    let (vk, sk) = srx_sandbox_sys::pqc::compsig_keypair(&seed)
        .map_err(|e| format!("compsig_keypair failed: {e}"))?;
    fs::write(&vk_path, vk).map_err(|e| e.to_string())?;
    fs::write(&sk_path, sk).map_err(|e| e.to_string())?;
    fs::write(&input_path, b"signed offline note\n").map_err(|e| e.to_string())?;

    let exp_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(&depot)
        .arg("--input")
        .arg(&input_path)
        .args([
            "--kind",
            "text",
            "--license",
            "Apache-2.0",
            "--crl-epoch",
            "1",
        ])
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&src_state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(exp_out.status.success());

    let vk_fp = sha256_lower_hex(&vk);
    fs::write(
        &revoked_path,
        format!("# Compromised signing key\n{vk_fp}\n"),
    )
    .map_err(|e| e.to_string())?;

    let imp_out = Command::new(SRX_BIN)
        .args(["bundle", "import", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--revoked-keys")
        .arg(&revoked_path)
        .arg("--state-dir")
        .arg(&dst_state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!imp_out.status.success());
    let stderr = String::from_utf8_lossy(&imp_out.stderr);
    assert!(
        stderr.contains("revoked"),
        "expected revoked key error, got: {stderr}"
    );

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_frontier_optical_qr_unsigned_and_live_g17_5_signed() -> Result<(), String> {
    let base = temp_dir("frontier-qr");
    let head_oid = "a".repeat(40);
    let crdt_digest = "b".repeat(64);
    let unsigned_file = base.join("unsigned.qr");

    // 1. Unsigned single-frame QR roundtrip works without PQC archive.
    let exp_u = Command::new(SRX_BIN)
        .args([
            "bundle",
            "frontier",
            "export",
            "--workspace-id",
            "sharbh-w4",
            "--head-oid",
            &head_oid,
            "--crdt-digest",
            &crdt_digest,
            "--out",
        ])
        .arg(&unsigned_file)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        exp_u.status.success(),
        "unsigned frontier export failed: {}",
        String::from_utf8_lossy(&exp_u.stderr)
    );
    let exp_u_json: serde_json::Value =
        serde_json::from_slice(&exp_u.stdout).map_err(|e| e.to_string())?;
    assert_eq!(exp_u_json["frame_count"], 1);
    assert_eq!(exp_u_json["signed"], false);

    let imp_u = Command::new(SRX_BIN)
        .args(["bundle", "frontier", "import", "--in"])
        .arg(&unsigned_file)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        imp_u.status.success(),
        "unsigned frontier import failed: {}",
        String::from_utf8_lossy(&imp_u.stderr)
    );
    let imp_u_json: serde_json::Value =
        serde_json::from_slice(&imp_u.stdout).map_err(|e| e.to_string())?;
    assert_eq!(imp_u_json["workspace_id"], "sharbh-w4");
    assert_eq!(imp_u_json["signature_verified"], false);

    // --require-signature rejects unsigned frames.
    let req_fail = Command::new(SRX_BIN)
        .args(["bundle", "frontier", "import", "--in"])
        .arg(&unsigned_file)
        .arg("--require-signature")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!req_fail.status.success());

    // 2. Live G17.5 multi-frame QR sign, verify, tamper reject, and revocation reject.
    if srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        let vk_path = base.join("vk.bin");
        let sk_path = base.join("sk.bin");
        let signed_file = base.join("signed.qr");
        let revoked_file = base.join("revoked.txt");
        let seed = [0x91u8; srx_sandbox_sys::pqc::PQC_COMPSIG_KEYGEN_SEED_BYTES];
        let (vk, sk) = srx_sandbox_sys::pqc::compsig_keypair(&seed)
            .map_err(|e| format!("compsig_keypair failed: {e}"))?;
        fs::write(&vk_path, vk).map_err(|e| e.to_string())?;
        fs::write(&sk_path, sk).map_err(|e| e.to_string())?;

        let exp_s = Command::new(SRX_BIN)
            .args([
                "bundle",
                "frontier",
                "export",
                "--workspace-id",
                "sharbh-w4-signed",
                "--head-oid",
                &head_oid,
                "--crdt-digest",
                &crdt_digest,
                "--signing-key",
            ])
            .arg(&sk_path)
            .arg("--out")
            .arg(&signed_file)
            .arg("--json")
            .output()
            .map_err(|e| e.to_string())?;
        assert!(
            exp_s.status.success(),
            "signed frontier export failed: {}",
            String::from_utf8_lossy(&exp_s.stderr)
        );
        let exp_s_json: serde_json::Value =
            serde_json::from_slice(&exp_s.stdout).map_err(|e| e.to_string())?;
        assert_eq!(exp_s_json["signed"], true);
        assert_eq!(exp_s_json["frame_count"], 3);

        // Signed frame without --verifying-key fails closed.
        let no_vk = Command::new(SRX_BIN)
            .args(["bundle", "frontier", "import", "--in"])
            .arg(&signed_file)
            .output()
            .map_err(|e| e.to_string())?;
        assert!(!no_vk.status.success());

        // Verified multi-frame import succeeds.
        let imp_s = Command::new(SRX_BIN)
            .args(["bundle", "frontier", "import", "--in"])
            .arg(&signed_file)
            .arg("--verifying-key")
            .arg(&vk_path)
            .args(["--require-signature", "--json"])
            .output()
            .map_err(|e| e.to_string())?;
        assert!(
            imp_s.status.success(),
            "signed frontier import failed: {}",
            String::from_utf8_lossy(&imp_s.stderr)
        );
        let imp_s_json: serde_json::Value =
            serde_json::from_slice(&imp_s.stdout).map_err(|e| e.to_string())?;
        assert_eq!(imp_s_json["signature_verified"], true);

        // Revoked verifying key rejected fail-closed.
        let vk_fp = sha256_lower_hex(&vk);
        fs::write(&revoked_file, format!("{vk_fp}\n")).map_err(|e| e.to_string())?;
        let rev_fail = Command::new(SRX_BIN)
            .args(["bundle", "frontier", "import", "--in"])
            .arg(&signed_file)
            .arg("--verifying-key")
            .arg(&vk_path)
            .arg("--revoked-keys")
            .arg(&revoked_file)
            .output()
            .map_err(|e| e.to_string())?;
        assert!(!rev_fail.status.success());
        assert!(String::from_utf8_lossy(&rev_fail.stderr).contains("revoked"));
    }

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_export_change_flag_validates_id_scans_secrets_and_exports_git_commit()
-> Result<(), String> {
    let base = temp_dir("export-change");
    let state = base.join("state");
    let repo = base.join("repo");
    fs::create_dir_all(&repo).map_err(|e| e.to_string())?;

    // Missing both --input and --change must fail closed.
    let missing = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(base.join("depot_missing"))
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!missing.status.success());

    // Unsafe --change identifiers must fail closed.
    for bad in ["--exec=pwn", "../escape", "a/b", ""] {
        let out = Command::new(SRX_BIN)
            .args(["bundle", "export", "--change", bad, "--repo"])
            .arg(&repo)
            .arg("--out")
            .arg(base.join("depot_bad"))
            .arg("--state-dir")
            .arg(&state)
            .output()
            .map_err(|e| e.to_string())?;
        assert!(
            !out.status.success(),
            "expected failure for --change `{bad}`"
        );
    }

    // Initialize a minimal local repo with one clean commit.
    for args in [
        vec!["init"],
        vec!["config", "user.name", "Sharbh Test"],
        vec!["config", "user.email", "test@example.invalid"],
        vec!["config", "commit.gpgsign", "false"],
    ] {
        let st = Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(&args)
            .status()
            .map_err(|e| format!("git {args:?}: {e}"))?;
        assert!(st.success(), "git {args:?} failed");
    }
    fs::write(repo.join("hello.txt"), "clean offline change\n").map_err(|e| e.to_string())?;
    assert!(
        Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["add", "hello.txt"])
            .status()
            .map_err(|e| e.to_string())?
            .success()
    );
    assert!(
        Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["commit", "-m", "clean change"])
            .status()
            .map_err(|e| e.to_string())?
            .success()
    );

    // Secret-bearing commit must fail closed via StreamingSecretScrubber.
    fs::write(
        repo.join("secret.txt"),
        "token=ghp_abcdef1234567890abcdef1234567890\n",
    )
    .map_err(|e| e.to_string())?;
    assert!(
        Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["add", "secret.txt"])
            .status()
            .map_err(|e| e.to_string())?
            .success()
    );
    assert!(
        Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["commit", "-m", "secret change"])
            .status()
            .map_err(|e| e.to_string())?
            .success()
    );
    let sec_exp = Command::new(SRX_BIN)
        .args(["bundle", "export", "--change", "HEAD", "--repo"])
        .arg(&repo)
        .arg("--out")
        .arg(base.join("depot_secret"))
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!sec_exp.status.success());

    // When G17.5 archive is linked, clean commit exports cleanly via --change.
    if srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        let sk_path = base.join("sk.bin");
        let seed = [0x6Au8; srx_sandbox_sys::pqc::PQC_COMPSIG_KEYGEN_SEED_BYTES];
        let (_vk, sk) = srx_sandbox_sys::pqc::compsig_keypair(&seed)
            .map_err(|e| format!("compsig_keypair failed: {e}"))?;
        fs::write(&sk_path, sk).map_err(|e| e.to_string())?;

        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&repo)
                .args(["branch", "chg-clean", "HEAD~1"])
                .status()
                .map_err(|e| e.to_string())?
                .success()
        );
        let depot = base.join("depot_clean");
        let ok_exp = Command::new(SRX_BIN)
            .args(["bundle", "export", "--change", "chg-clean", "--repo"])
            .arg(&repo)
            .arg("--out")
            .arg(&depot)
            .arg("--signing-key")
            .arg(&sk_path)
            .arg("--state-dir")
            .arg(&state)
            .arg("--json")
            .output()
            .map_err(|e| e.to_string())?;
        assert!(
            ok_exp.status.success(),
            "clean --change export failed: {}",
            String::from_utf8_lossy(&ok_exp.stderr)
        );
        let json: serde_json::Value =
            serde_json::from_slice(&ok_exp.stdout).map_err(|e| e.to_string())?;
        assert_eq!(json["bundle_id"], "change-chg-clean");
        assert_eq!(json["scan_class"], "Clean");
        assert!(depot.join("manifest.toml").is_file());
    }

    let _ = fs::remove_dir_all(&base);
    Ok(())
}
