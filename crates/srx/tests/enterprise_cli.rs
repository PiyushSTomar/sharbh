//! CLI integration tests for `srx audit verify|export|report` and `srx diag bundle`.

use serde_json::Value;
use srx_kernel::{
    AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, BreakerLedger, ChangeId,
    Generation, IdempotencyKey, MicroUsd, OutboxSeq, Sha256Digest, Sha384Digest,
    SwarmComputeReceiptInput, SwarmVerifyReceiptInput, TaskId,
};
use srx_store::AuditStore;
use std::process::Command;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const CANARY_OPENAI: &str = "sk-live-canary-999999999999999999999999";
const CANARY_GITHUB: &str = "ghp_CanarySecretToken12345678901234567890";
const CANARY_PATH: &str = "/Users/alice/secret-repo/payroll.rs";
const CANARY_PROMPT: &str = "CONFIDENTIAL_PROMPT_CANARY_42";

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn srx_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_srx"))
}

#[test]
fn audit_export_report_and_diag_bundle_enforce_redaction_and_allowlist() -> TestResult {
    let state_dir = std::env::temp_dir().join(format!("srx-enterprise-cli-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");
    let change_a = ChangeId([0x42; 16]);
    let change_b = ChangeId([0x43; 16]);

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        let task = TaskId(Uuid::now_v7());
        store.append_idempotent(&AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "agent".to_owned(),
            payload_jcs: format!(
                r#"{{"change_id":"{}","note":"{CANARY_PROMPT}","path":"{CANARY_PATH}","token":"{CANARY_OPENAI}"}}"#,
                hex_lower(&change_a.0)
            ),
            created_ns: 1_000,
        })?;
        store.record_attempt(task, Generation(1), 2_000)?;
        store.record_compute_receipt(&SwarmComputeReceiptInput {
            receipt_id: Uuid::now_v7(),
            idempotency_key: IdempotencyKey([0x10; 16]),
            leg_id: "primary".to_owned(),
            request_digest: Sha256Digest([0x20; 32]),
            change_id: change_a,
            class: "llm".to_owned(),
            target_id: "local-gguf".to_owned(),
            target_kind: "engine".to_owned(),
            platform_os: "macos".to_owned(),
            platform_arch: "aarch64".to_owned(),
            input_digest: Sha256Digest([0x30; 32]),
            output_digest: Some(Sha256Digest([0x40; 32])),
            exit_code: Some(0),
            availability_hold: false,
            duration_ms: 25,
            llm_ms: 20,
            remote_compute_ms: 0,
            queue_ms: 2,
            human_wait_ms: 0,
            local_tool_ms: 3,
            cost_micro_usd: MicroUsd(0),
            ext_jcs: format!(r#"{{"gh":"{CANARY_GITHUB}"}}"#),
            created_ns: 3_000,
        })?;
        store.record_verify_receipt(&SwarmVerifyReceiptInput {
            envelope_id: Uuid::now_v7(),
            change_id: change_b,
            lane: "lane0".to_owned(),
            bucket: "deterministic".to_owned(),
            evidence_tier: 2,
            assurance_rank: 3,
            disposition: 0,
            status_tag: "pass".to_owned(),
            verdict: "ok".to_owned(),
            attribution: "self".to_owned(),
            read_only_ok: true,
            pre_tree_sha384: Sha384Digest([0x55; 48]),
            post_tree_sha384: Sha384Digest([0x66; 48]),
            ext_jcs: "{}".to_owned(),
            created_ns: 4_000,
        })?;
    }

    // 1. srx audit verify --json
    let verify_out = srx_bin()
        .args(["audit", "verify", "--state-dir"])
        .arg(&state_dir)
        .arg("--json")
        .output()?;
    assert!(
        verify_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let verify_json: Value = serde_json::from_slice(&verify_out.stdout)?;
    assert_eq!(verify_json["ok"], true);
    assert_eq!(
        verify_json["table_chains"].as_array().map(Vec::len),
        Some(7)
    );

    // 2. srx audit export --format json (redacts secrets)
    let export_out = srx_bin()
        .args(["audit", "export", "--state-dir"])
        .arg(&state_dir)
        .args(["--format", "json"])
        .output()?;
    assert!(
        export_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );
    let export_str = String::from_utf8_lossy(&export_out.stdout);
    assert!(!export_str.contains(CANARY_OPENAI), "OpenAI canary leaked");
    assert!(!export_str.contains(CANARY_GITHUB), "GitHub canary leaked");
    let export_json: Value = serde_json::from_str(&export_str)?;
    assert_eq!(export_json["rows"].as_array().map(Vec::len), Some(4));

    // 3. srx audit export --change-id <change_a> --format jsonl
    let change_hex = hex_lower(&change_a.0);
    let change_out = srx_bin()
        .args(["audit", "export", "--state-dir"])
        .arg(&state_dir)
        .args(["--change-id", &change_hex, "--format", "jsonl"])
        .output()?;
    assert!(
        change_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&change_out.stderr)
    );
    let change_text = String::from_utf8_lossy(&change_out.stdout);
    let lines: Vec<&str> = change_text.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 2);

    // 4. srx audit report --json (zero canary strings)
    let report_out = srx_bin()
        .args(["audit", "report", "--state-dir"])
        .arg(&state_dir)
        .arg("--json")
        .output()?;
    assert!(
        report_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&report_out.stderr)
    );
    let report_str = String::from_utf8_lossy(&report_out.stdout);
    for canary in [CANARY_OPENAI, CANARY_GITHUB, CANARY_PATH, CANARY_PROMPT] {
        assert!(!report_str.contains(canary), "report leaked {canary}");
    }
    let report_json: Value = serde_json::from_str(&report_str)?;
    assert_eq!(report_json["audit_chain_ok"], true);
    assert_eq!(
        report_json["policy_bundle_sha256"].as_str().map(str::len),
        Some(64)
    );

    // 5. srx diag bundle --inspect (strict allowlist: zero canary strings)
    let diag_out = srx_bin()
        .args(["diag", "bundle", "--state-dir"])
        .arg(&state_dir)
        .arg("--inspect")
        .output()?;
    assert!(
        diag_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&diag_out.stderr)
    );
    let diag_str = String::from_utf8_lossy(&diag_out.stdout);
    for canary in [CANARY_OPENAI, CANARY_GITHUB, CANARY_PATH, CANARY_PROMPT] {
        assert!(!diag_str.contains(canary), "diag bundle leaked {canary}");
    }
    let diag_json: Value = serde_json::from_str(&diag_str)?;
    assert_eq!(diag_json["schema_version"], 1);
    assert_eq!(diag_json["audit_chain_ok"], true);
    assert_eq!(diag_json["audit_table_counts"]["audit_events"], 1);
    assert_eq!(diag_json["audit_table_counts"]["compute_receipts"], 1);
    assert_eq!(diag_json["audit_table_counts"]["verify_receipts"], 1);

    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}

#[test]
fn audit_diag_hub_cli_hardening_guards() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-cli-hard-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        store.append_idempotent(&AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "agent".to_owned(),
            payload_jcs: format!(r#"{{"{CANARY_OPENAI}":"v"}}"#),
            created_ns: 1_000,
        })?;
    }

    // 1. since-seq 0 and limit 0 fail closed.
    let bad_since = srx_bin()
        .args(["audit", "export", "--state-dir"])
        .arg(&state_dir)
        .args(["--since-seq", "0"])
        .output()?;
    assert!(!bad_since.status.success());

    let bad_limit = srx_bin()
        .args(["audit", "export", "--state-dir"])
        .arg(&state_dir)
        .args(["--limit", "0"])
        .output()?;
    assert!(!bad_limit.status.success());

    // 2. Secret in JSON key name is redacted during export.
    let export_out = srx_bin()
        .args(["audit", "export", "--state-dir"])
        .arg(&state_dir)
        .args(["--format", "json"])
        .output()?;
    assert!(export_out.status.success());
    let export_text = String::from_utf8_lossy(&export_out.stdout);
    assert!(!export_text.contains(CANARY_OPENAI));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        // 3. Symlinked --state-dir rejected by report and diag bundle.
        let sym_state = base.join("sym-state");
        std::os::unix::fs::symlink(&state_dir, &sym_state)?;
        let rep = srx_bin()
            .args(["audit", "report", "--state-dir"])
            .arg(&sym_state)
            .output()?;
        assert!(!rep.status.success());
        let diag_sym_state = srx_bin()
            .args(["diag", "bundle", "--state-dir"])
            .arg(&sym_state)
            .output()?;
        assert!(!diag_sym_state.status.success());

        // 4. Symlinked --out and symlinked --out parent rejected by diag bundle.
        let target = base.join("target.json");
        std::fs::write(&target, b"{}")?;
        let sym_out = base.join("sym-out.json");
        std::os::unix::fs::symlink(&target, &sym_out)?;
        let diag_sym_out = srx_bin()
            .args(["diag", "bundle", "--state-dir"])
            .arg(&state_dir)
            .arg("--out")
            .arg(&sym_out)
            .output()?;
        assert!(!diag_sym_out.status.success());

        let diag_sym_parent = srx_bin()
            .args(["diag", "bundle", "--state-dir"])
            .arg(&state_dir)
            .arg("--out")
            .arg(sym_state.join("bundle.json"))
            .output()?;
        assert!(!diag_sym_parent.status.success());

        // 5. Existing 0o644 --out file is tightened to 0o600 via fchmod.
        let out_file = base.join("diag.json");
        std::fs::write(&out_file, b"{}")?;
        std::fs::set_permissions(&out_file, std::fs::Permissions::from_mode(0o644))?;
        let diag_ok = srx_bin()
            .args(["diag", "bundle", "--state-dir"])
            .arg(&state_dir)
            .arg("--out")
            .arg(&out_file)
            .output()?;
        assert!(diag_ok.status.success());
        let mode = std::fs::metadata(&out_file)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);

        // 6. srx hub verify rejects symlinked --snapshot.
        let real_snap = base.join("snap.json");
        let real_root = base.join("root.json");
        std::fs::write(&real_snap, b"{}")?;
        std::fs::write(&real_root, b"{}")?;
        let sym_snap = base.join("sym-snap.json");
        std::os::unix::fs::symlink(&real_snap, &sym_snap)?;
        let hub_out = srx_bin()
            .args(["hub", "verify", "--snapshot"])
            .arg(&sym_snap)
            .arg("--root")
            .arg(&real_root)
            .output()?;
        assert!(!hub_out.status.success());
        assert!(String::from_utf8_lossy(&hub_out.stderr).contains("regular non-symlink"));
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn audit_dsse_bundle_sign_verify_and_tamper_rejection() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-dsse-bundle-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");
    let change_a = ChangeId([0x77; 16]);
    let change_hex = hex_lower(&change_a.0);

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        store.append_idempotent(&AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "agent".to_owned(),
            payload_jcs: format!(
                r#"{{"change_id":"{change_hex}","token":"{CANARY_OPENAI}","gh":"{CANARY_GITHUB}"}}"#
            ),
            created_ns: 1_000,
        })?;
    }

    let adv_bytes = b"srx-advisory-cli-fixture-v1";
    std::fs::write(state_dir.join("srx-advisory.db"), adv_bytes)?;
    let expected_adv_sha = srx_policy::sha256_hex_lower(adv_bytes);

    let key_path = base.join("audit-ed25519.seed");
    let seed_hex = "42".repeat(32);
    std::fs::write(&key_path, &seed_hex)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600))?;
    }

    let bundle_path = base.join("audit-bundle.json");
    let export_out = srx_bin()
        .args(["audit", "export", "--state-dir"])
        .arg(&state_dir)
        .args(["--change-id", &change_hex, "--format", "dsse-bundle"])
        .args(["--signing-key"])
        .arg(&key_path)
        .args(["--key-id", "org-audit-pilot", "--out"])
        .arg(&bundle_path)
        .output()?;
    assert!(
        export_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );

    let bundle_raw = std::fs::read_to_string(&bundle_path)?;
    assert!(!bundle_raw.contains(CANARY_OPENAI));
    assert!(!bundle_raw.contains(CANARY_GITHUB));
    let bundle_json: Value = serde_json::from_str(&bundle_raw)?;
    assert_eq!(bundle_json["schema_version"], 1);
    assert_eq!(bundle_json["offline_only"], true);
    assert_eq!(
        bundle_json["envelope"]["payloadType"],
        "application/vnd.in-toto+json"
    );
    let vk_hex = bundle_json["verifying_key_hex"]
        .as_str()
        .ok_or("missing verifying_key_hex")?
        .to_owned();

    // Verify succeeds with pinned key.
    let verify_ok = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&bundle_path)
        .args(["--verifying-key-hex", &vk_hex, "--json"])
        .output()?;
    assert!(
        verify_ok.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&verify_ok.stderr)
    );
    let verify_json: Value = serde_json::from_slice(&verify_ok.stdout)?;
    assert_eq!(verify_json["ok"], true);
    assert_eq!(verify_json["pinned_key_verified"], true);
    assert_eq!(verify_json["exported_row_count"], 1);
    assert_eq!(
        verify_json["policy_bundle_sha256"].as_str().map(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        }),
        Some(true)
    );
    assert_eq!(verify_json["advisory_db_sha256"], expected_adv_sha);
    assert_eq!(verify_json["org_mdm_sha256"], Value::Null);

    // Markdown summary mode succeeds without HTML tags.
    let verify_md = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&bundle_path)
        .args(["--verifying-key-hex", &vk_hex, "--markdown"])
        .output()?;
    assert!(
        verify_md.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&verify_md.stderr)
    );
    let md_text = String::from_utf8(verify_md.stdout)?;
    assert!(md_text.contains("### Sharbh Audit Export Proof Bundle"));
    assert!(md_text.contains("| Status | `VERIFIED` |"));
    assert!(!md_text.contains('<'));

    // Wrong pinned key fails closed.
    let wrong_vk = "00".repeat(32);
    let verify_wrong = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&bundle_path)
        .args(["--verifying-key-hex", &wrong_vk])
        .output()?;
    assert!(!verify_wrong.status.success());

    // Tampering with DSSE payload fails closed.
    let mut tampered = bundle_json;
    let payload_b64 = tampered["envelope"]["payload"]
        .as_str()
        .ok_or("missing payload")?
        .to_owned();
    let flipped = if let Some(rest) = payload_b64.strip_prefix('A') {
        format!("B{rest}")
    } else {
        let rest = &payload_b64[1..];
        format!("A{rest}")
    };
    tampered["envelope"]["payload"] = Value::String(flipped);
    let tampered_path = base.join("audit-bundle-tampered.json");
    std::fs::write(&tampered_path, serde_json::to_vec(&tampered)?)?;
    let verify_tampered = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&tampered_path)
        .args(["--verifying-key-hex", &vk_hex])
        .output()?;
    assert!(!verify_tampered.status.success());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn audit_report_via_daemon_flag_and_missing_socket_failure() -> TestResult {
    let help = srx_bin().args(["audit", "report", "--help"]).output()?;
    assert!(
        help.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&help.stderr)
    );
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_text.contains("--via-daemon"),
        "expected --via-daemon in help output: {help_text}"
    );

    let base = std::env::temp_dir().join(format!("srx-audit-report-vd-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;

    let out = srx_bin()
        .args(["audit", "report", "--via-daemon", "--state-dir"])
        .arg(&state_dir)
        .args(["--json"])
        .output()?;
    assert!(
        !out.status.success(),
        "expected failure when no srxd socket exists"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

fn extract_pilot_fenced_block(md: &str, lang: &str) -> String {
    let opener = format!("```{lang}");
    let mut found = false;
    let mut buf = Vec::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if !found {
            if trimmed == opener {
                found = true;
            }
        } else if trimmed == "```" {
            return buf.join("\n");
        } else {
            buf.push(line);
        }
    }
    panic!("missing fenced block '```{lang}' in design/pilot.md");
}

#[test]
fn policy_validate_verifies_pilot_kit_cedar_and_signed_org_mdm() -> TestResult {
    use ed25519_dalek::SigningKey;

    let pilot_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/pilot.md");
    let md = std::fs::read_to_string(&pilot_path)?;
    let org_mdm_json = extract_pilot_fenced_block(&md, "json");
    let addon_cedar = extract_pilot_fenced_block(&md, "cedar");

    let base = std::env::temp_dir().join(format!("srx-policy-validate-ok-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&base)?;
    let mdm_path = base.join("org-mdm.json");
    let sig_path = base.join("org-mdm.sig");
    let cedar_path = base.join("org-addon.cedar");
    std::fs::write(&mdm_path, org_mdm_json.as_bytes())?;
    std::fs::write(&cedar_path, addon_cedar.as_bytes())?;

    let sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let pk_hex = hex_lower(&sk.verifying_key().to_bytes());
    let sig = srx_kernel::sign_mdm_policy_payload(org_mdm_json.as_bytes(), &sk);
    std::fs::write(&sig_path, hex_lower(&sig))?;

    let out = srx_bin()
        .args(["policy", "validate", "--cedar"])
        .arg(&cedar_path)
        .arg("--org-mdm")
        .arg(&mdm_path)
        .arg("--org-mdm-sig")
        .arg(&sig_path)
        .args(["--verifying-key-hex", &pk_hex, "--json"])
        .output()?;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(parsed["ok"], true);
    assert_eq!(parsed["cedar"]["policy_count"], 2);
    assert_eq!(parsed["cedar"]["forbid_count"], 2);
    assert_eq!(parsed["org_mdm"]["autonomy"], "Manual");
    assert_eq!(parsed["org_mdm"]["sandbox"], "Tier1MicroVm");
    assert_eq!(parsed["org_mdm"]["egress"], "AirgapLocal");
    assert_eq!(parsed["org_mdm"]["signature_verified"], true);

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn policy_validate_rejects_bad_cedar_tier3_override_wrong_key_and_symlinks() -> TestResult {
    use ed25519_dalek::SigningKey;

    let base = std::env::temp_dir().join(format!("srx-policy-validate-bad-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&base)?;

    // 1. Missing both --cedar and --org-mdm.
    let empty_out = srx_bin().args(["policy", "validate"]).output()?;
    assert!(!empty_out.status.success());

    let valid_mdm = base.join("valid-mdm.json");
    let bad_mdm = base.join("bad-mdm.json");
    let sig_path = base.join("mdm.sig");
    let bad_cedar = base.join("bad.cedar");
    let valid_json = r#"{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal"}"#;
    std::fs::write(&valid_mdm, valid_json)?;
    std::fs::write(&bad_mdm, r#"{"autonomy":"Manual","tier3_override":false}"#)?;
    let sk = SigningKey::from_bytes(&[0x44u8; 32]);
    let wrong_pk_hex = hex_lower(
        &SigningKey::from_bytes(&[0x55u8; 32])
            .verifying_key()
            .to_bytes(),
    );
    let sig = srx_kernel::sign_mdm_policy_payload(valid_json.as_bytes(), &sk);
    std::fs::write(&sig_path, hex_lower(&sig))?;
    std::fs::write(
        &bad_cedar,
        r#"forbid (principal, action == Srx::Action::"NonExistent", resource);"#,
    )?;

    // 2. --org-mdm-sig without --verifying-key-hex.
    assert!(
        !srx_bin()
            .args(["policy", "validate", "--org-mdm"])
            .arg(&valid_mdm)
            .arg("--org-mdm-sig")
            .arg(&sig_path)
            .output()?
            .status
            .success()
    );

    // 3. Forbidden tier3_override key in org-mdm.json.
    assert!(
        !srx_bin()
            .args(["policy", "validate", "--org-mdm"])
            .arg(&bad_mdm)
            .output()?
            .status
            .success()
    );

    // 4. Invalid Cedar action rejected against strict schema.
    assert!(
        !srx_bin()
            .args(["policy", "validate", "--cedar"])
            .arg(&bad_cedar)
            .output()?
            .status
            .success()
    );

    // 5. Wrong Ed25519 verifying key rejected.
    assert!(
        !srx_bin()
            .args(["policy", "validate", "--org-mdm"])
            .arg(&valid_mdm)
            .arg("--org-mdm-sig")
            .arg(&sig_path)
            .args(["--verifying-key-hex", &wrong_pk_hex])
            .output()?
            .status
            .success()
    );

    // 6. Symlinked --cedar and --org-mdm rejected on Unix.
    #[cfg(unix)]
    {
        let sym_mdm = base.join("sym-mdm.json");
        let sym_cedar = base.join("sym.cedar");
        std::os::unix::fs::symlink(&valid_mdm, &sym_mdm)?;
        std::os::unix::fs::symlink(&bad_cedar, &sym_cedar)?;
        assert!(
            !srx_bin()
                .args(["policy", "validate", "--org-mdm"])
                .arg(&sym_mdm)
                .output()?
                .status
                .success()
        );
        assert!(
            !srx_bin()
                .args(["policy", "validate", "--cedar"])
                .arg(&sym_cedar)
                .output()?
                .status
                .success()
        );
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn policy_sign_and_validate_round_trip_pilot_kit_org_mdm() -> TestResult {
    use ed25519_dalek::SigningKey;

    let pilot_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/pilot.md");
    let md = std::fs::read_to_string(&pilot_path)?;
    let org_mdm_json = extract_pilot_fenced_block(&md, "json");
    let addon_cedar = extract_pilot_fenced_block(&md, "cedar");

    let base = std::env::temp_dir().join(format!("srx-policy-sign-rt-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&base)?;
    let mdm_path = base.join("org-mdm.json");
    let key_path = base.join("ed25519.seed");
    let sig_path = base.join("org-mdm.sig");
    let cedar_path = base.join("org-addon.cedar");

    std::fs::write(&mdm_path, org_mdm_json.as_bytes())?;
    std::fs::write(&cedar_path, addon_cedar.as_bytes())?;
    let seed = [0x66u8; 32];
    let expected_vk = hex_lower(&SigningKey::from_bytes(&seed).verifying_key().to_bytes());
    std::fs::write(&key_path, hex_lower(&seed))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600))?;
    }

    let sign_out = srx_bin()
        .args(["policy", "sign", "--org-mdm"])
        .arg(&mdm_path)
        .arg("--signing-key")
        .arg(&key_path)
        .arg("--out")
        .arg(&sig_path)
        .arg("--json")
        .output()?;
    assert!(
        sign_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&sign_out.stderr)
    );
    let sign_json: Value = serde_json::from_slice(&sign_out.stdout)?;
    assert_eq!(sign_json["ok"], true);
    assert_eq!(sign_json["verifying_key_hex"], expected_vk);
    assert_eq!(sign_json["policy_sha256"].as_str().map(str::len), Some(64));
    assert!(sig_path.is_file());

    let val_out = srx_bin()
        .args(["policy", "validate", "--org-mdm"])
        .arg(&mdm_path)
        .arg("--org-mdm-sig")
        .arg(&sig_path)
        .args(["--verifying-key-hex", &expected_vk, "--cedar"])
        .arg(&cedar_path)
        .arg("--json")
        .output()?;
    assert!(
        val_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&val_out.stderr)
    );
    let val_json: Value = serde_json::from_slice(&val_out.stdout)?;
    assert_eq!(val_json["ok"], true);
    assert_eq!(val_json["org_mdm"]["signature_verified"], true);
    assert_eq!(val_json["cedar"]["policy_count"], 2);

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn policy_keygen_sign_validate_and_dsse_verify_round_trip() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-policy-keygen-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;

    let seed1 = base.join("org-mdm.seed");
    let pub1 = base.join("org-mdm.pub.hex");
    let seed2 = base.join("org-mdm-2.seed");
    let mdm_path = base.join("org-mdm.json");
    let sig_path = base.join("org-mdm.sig");
    let bundle_path = base.join("audit.dsse.json");

    std::fs::write(
        &mdm_path,
        r#"{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal"}"#,
    )?;

    // 1. Generate key 1 with --verifying-key-out.
    let kg1 = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&seed1)
        .arg("--verifying-key-out")
        .arg(&pub1)
        .arg("--json")
        .output()?;
    assert!(
        kg1.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&kg1.stderr)
    );
    let kg1_stdout = String::from_utf8(kg1.stdout)?;
    let kg1_stderr = String::from_utf8(kg1.stderr)?;
    let kg1_json: Value = serde_json::from_str(&kg1_stdout)?;
    assert_eq!(kg1_json["ok"], true);
    let vk1 = kg1_json["verifying_key_hex"]
        .as_str()
        .ok_or("missing verifying_key_hex")?
        .to_owned();
    assert_eq!(vk1.len(), 64);
    assert_eq!(kg1_json["verifying_key_path"], pub1.display().to_string());
    assert_eq!(std::fs::read_to_string(&pub1)?.trim(), vk1);

    let seed1_hex = std::fs::read_to_string(&seed1)?.trim().to_owned();
    assert_eq!(seed1_hex.len(), 64);
    assert!(
        seed1_hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    assert!(!kg1_stdout.contains(&seed1_hex));
    assert!(!kg1_stderr.contains(&seed1_hex));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&seed1)?.permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(&pub1)?.permissions().mode() & 0o777,
            0o644
        );
    }

    // 2. Generate key 2 without --verifying-key-out; verify OS CSPRNG produces a distinct key.
    let kg2 = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&seed2)
        .arg("--json")
        .output()?;
    assert!(
        kg2.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&kg2.stderr)
    );
    let kg2_json: Value = serde_json::from_slice(&kg2.stdout)?;
    assert_eq!(kg2_json["ok"], true);
    assert_eq!(kg2_json["verifying_key_path"], Value::Null);
    assert_ne!(kg2_json["verifying_key_hex"], vk1);

    // 3. Sign OrgMdm with key 1 and verify offline with pinned vk1.
    let sign_out = srx_bin()
        .args(["policy", "sign", "--org-mdm"])
        .arg(&mdm_path)
        .arg("--signing-key")
        .arg(&seed1)
        .arg("--out")
        .arg(&sig_path)
        .arg("--json")
        .output()?;
    assert!(
        sign_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&sign_out.stderr)
    );
    let sign_json: Value = serde_json::from_slice(&sign_out.stdout)?;
    assert_eq!(sign_json["verifying_key_hex"], vk1);

    let val_out = srx_bin()
        .args(["policy", "validate", "--org-mdm"])
        .arg(&mdm_path)
        .arg("--org-mdm-sig")
        .arg(&sig_path)
        .args(["--verifying-key-hex", &vk1, "--json"])
        .output()?;
    assert!(
        val_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&val_out.stderr)
    );
    let val_json: Value = serde_json::from_slice(&val_out.stdout)?;
    assert_eq!(val_json["ok"], true);
    assert_eq!(val_json["org_mdm"]["signature_verified"], true);

    // 4. Export and verify DSSE audit bundle using the same generated seed.
    let change_id = ChangeId([0x88; 16]);
    let change_hex = hex_lower(&change_id.0);
    {
        let store = AuditStore::open(&state_dir.join("srx-audit.db"), BreakerConfig::default())?;
        store.append_idempotent(&AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "agent".to_owned(),
            payload_jcs: format!(r#"{{"change_id":"{change_hex}","decision":"allow"}}"#),
            created_ns: 100,
        })?;
    }
    let export_out = srx_bin()
        .args(["audit", "export", "--state-dir"])
        .arg(&state_dir)
        .args(["--change-id", &change_hex, "--format", "dsse-bundle"])
        .arg("--signing-key")
        .arg(&seed1)
        .args(["--key-id", "pilot-1", "--out"])
        .arg(&bundle_path)
        .output()?;
    assert!(
        export_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&export_out.stderr)
    );
    let verify_out = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&bundle_path)
        .args(["--verifying-key-hex", &vk1, "--json"])
        .output()?;
    assert!(
        verify_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let verify_json: Value = serde_json::from_slice(&verify_out.stdout)?;
    assert_eq!(verify_json["ok"], true);
    assert_eq!(verify_json["pinned_key_verified"], true);

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn policy_keygen_refuses_overwrite_same_path_and_symlinks() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-policy-keygen-bad-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&base)?;

    let existing_seed = base.join("existing.seed");
    std::fs::write(&existing_seed, b"sentinel-seed")?;

    // 1. Refuse overwrite of existing --out without --force.
    let no_force = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&existing_seed)
        .output()?;
    assert!(!no_force.status.success());
    assert_eq!(std::fs::read(&existing_seed)?, b"sentinel-seed");

    // 2. Allow overwrite with --force and tighten Unix mode to 0600.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&existing_seed, std::fs::Permissions::from_mode(0o644))?;
    }
    let forced = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&existing_seed)
        .args(["--force", "--json"])
        .output()?;
    assert!(
        forced.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&forced.stderr)
    );
    let new_seed_hex = std::fs::read_to_string(&existing_seed)?.trim().to_owned();
    assert_eq!(new_seed_hex.len(), 64);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&existing_seed)?.permissions().mode() & 0o777,
            0o600
        );
    }

    // 3. Refuse when --verifying-key-out exists without --force, leaving --out uncreated.
    let new_seed = base.join("not-created.seed");
    let existing_pub = base.join("existing.pub");
    std::fs::write(&existing_pub, b"sentinel-pub")?;
    let pub_clobber = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&new_seed)
        .arg("--verifying-key-out")
        .arg(&existing_pub)
        .output()?;
    assert!(!pub_clobber.status.success());
    assert_eq!(std::fs::read(&existing_pub)?, b"sentinel-pub");
    assert!(!new_seed.exists());

    // 4. Refuse colliding --out and --verifying-key-out.
    let same_path = base.join("same.key");
    let collide = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&same_path)
        .arg("--verifying-key-out")
        .arg(&same_path)
        .output()?;
    assert!(!collide.status.success());
    assert!(!same_path.exists());

    // 5. Refuse symlinked --out and --verifying-key-out even with --force.
    #[cfg(unix)]
    {
        let target_seed = base.join("target.seed");
        let target_pub = base.join("target.pub");
        std::fs::write(&target_seed, b"keep-seed")?;
        std::fs::write(&target_pub, b"keep-pub")?;
        let sym_seed = base.join("sym.seed");
        let sym_pub = base.join("sym.pub");
        std::os::unix::fs::symlink(&target_seed, &sym_seed)?;
        std::os::unix::fs::symlink(&target_pub, &sym_pub)?;

        for force_flag in [false, true] {
            let mut cmd_seed = srx_bin();
            cmd_seed.args(["policy", "keygen", "--out"]).arg(&sym_seed);
            if force_flag {
                cmd_seed.arg("--force");
            }
            assert!(!cmd_seed.output()?.status.success());
            assert_eq!(std::fs::read(&target_seed)?, b"keep-seed");

            let fresh_seed = base.join(if force_flag {
                "fresh-force.seed"
            } else {
                "fresh-noforce.seed"
            });
            let mut cmd_pub = srx_bin();
            cmd_pub
                .args(["policy", "keygen", "--out"])
                .arg(&fresh_seed)
                .arg("--verifying-key-out")
                .arg(&sym_pub);
            if force_flag {
                cmd_pub.arg("--force");
            }
            assert!(!cmd_pub.output()?.status.success());
            assert_eq!(std::fs::read(&target_pub)?, b"keep-pub");
            assert!(!fresh_seed.exists());
        }
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn policy_sign_rejects_invalid_org_mdm_permissive_key_and_symlinks() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-policy-sign-bad-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&base)?;

    let valid_mdm = base.join("valid-mdm.json");
    let bad_mdm = base.join("bad-mdm.json");
    let key_path = base.join("ed25519.seed");
    let out_bad = base.join("bad.sig");

    std::fs::write(
        &valid_mdm,
        r#"{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal"}"#,
    )?;
    std::fs::write(&bad_mdm, r#"{"autonomy":"Manual","tier3_override":false}"#)?;
    std::fs::write(&key_path, hex_lower(&[0x77u8; 32]))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600))?;
    }

    // 1. Invalid OrgMdm (tier3_override) rejected before writing signature.
    assert!(
        !srx_bin()
            .args(["policy", "sign", "--org-mdm"])
            .arg(&bad_mdm)
            .arg("--signing-key")
            .arg(&key_path)
            .arg("--out")
            .arg(&out_bad)
            .output()?
            .status
            .success()
    );
    assert!(!out_bad.exists());

    // 2. Permissive 0644 signing key and symlinked --out rejected on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let out_perm = base.join("perm.sig");
        let weak_key = base.join("weak.seed");
        std::fs::write(&weak_key, hex_lower(&[0x77u8; 32]))?;
        std::fs::set_permissions(&weak_key, std::fs::Permissions::from_mode(0o644))?;
        assert!(
            !srx_bin()
                .args(["policy", "sign", "--org-mdm"])
                .arg(&valid_mdm)
                .arg("--signing-key")
                .arg(&weak_key)
                .arg("--out")
                .arg(&out_perm)
                .output()?
                .status
                .success()
        );
        assert!(!out_perm.exists());

        let target = base.join("target.sig");
        std::fs::write(&target, b"keep")?;
        let sym_out = base.join("sym.sig");
        std::os::unix::fs::symlink(&target, &sym_out)?;
        assert!(
            !srx_bin()
                .args(["policy", "sign", "--org-mdm"])
                .arg(&valid_mdm)
                .arg("--signing-key")
                .arg(&key_path)
                .arg("--out")
                .arg(&sym_out)
                .output()?
                .status
                .success()
        );
        assert_eq!(std::fs::read(&target)?, b"keep");
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn advisory_db_streaming_over_32mib_and_rejects_symlink_fifo_cli() -> TestResult {
    use sha2::{Digest, Sha256};
    use std::io::Write;

    let base = std::env::temp_dir().join(format!("srx-seam01-cli-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;

    let adv_path = state_dir.join("srx-advisory.db");
    let total_bytes: usize = 33 * 1024 * 1024;
    let chunk = vec![0x5au8; 64 * 1024];
    let mut hasher = Sha256::new();
    {
        let mut out = std::fs::File::create(&adv_path)?;
        let mut written = 0usize;
        while written < total_bytes {
            let take = (total_bytes - written).min(chunk.len());
            out.write_all(&chunk[..take])?;
            hasher.update(&chunk[..take]);
            written += take;
        }
        out.flush()?;
    }
    let expected_sha = hex_lower(&hasher.finalize());

    let diag_out = srx_bin()
        .args(["diag", "bundle", "--state-dir"])
        .arg(&state_dir)
        .arg("--inspect")
        .output()?;
    assert!(
        diag_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&diag_out.stderr)
    );
    let diag_json: Value = serde_json::from_slice(&diag_out.stdout)?;
    assert_eq!(diag_json["advisory_db_sha256"], expected_sha);

    #[cfg(unix)]
    {
        let real_target = base.join("real-advisory.db");
        std::fs::write(&real_target, b"real-fixture")?;
        std::fs::remove_file(&adv_path)?;
        std::os::unix::fs::symlink(&real_target, &adv_path)?;
        let sym_out = srx_bin()
            .args(["diag", "bundle", "--state-dir"])
            .arg(&state_dir)
            .arg("--inspect")
            .output()?;
        assert!(
            !sym_out.status.success(),
            "symlink srx-advisory.db must fail closed"
        );

        std::fs::remove_file(&adv_path)?;
        let mkfifo_status = Command::new("mkfifo").arg(&adv_path).status()?;
        assert!(mkfifo_status.success(), "mkfifo failed");
        let fifo_out = srx_bin()
            .args(["diag", "bundle", "--state-dir"])
            .arg(&state_dir)
            .arg("--inspect")
            .output()?;
        assert!(
            !fifo_out.status.success(),
            "FIFO srx-advisory.db must fail closed without blocking"
        );
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn audit_roi_computes_three_buckets_and_signs_dsse_with_rate_card() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-audit-roi-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");
    let change_id = ChangeId([0x91; 16]);

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        store.record_compute_receipt(&SwarmComputeReceiptInput {
            receipt_id: Uuid::now_v7(),
            idempotency_key: IdempotencyKey([0x01; 16]),
            leg_id: "mesh-leg".to_owned(),
            request_digest: Sha256Digest([0x11; 32]),
            change_id,
            class: "llm".to_owned(),
            target_id: "peer-m2-max".to_owned(),
            target_kind: "MeshPeer".to_owned(),
            platform_os: "macos".to_owned(),
            platform_arch: "aarch64".to_owned(),
            input_digest: Sha256Digest([0x12; 32]),
            output_digest: Some(Sha256Digest([0x13; 32])),
            exit_code: Some(0),
            availability_hold: false,
            duration_ms: 120,
            llm_ms: 100,
            remote_compute_ms: 20,
            queue_ms: 0,
            human_wait_ms: 0,
            local_tool_ms: 0,
            cost_micro_usd: MicroUsd(0),
            ext_jcs: r#"{"finops":{"mesh_local_offloaded_input_tokens":10000,"mesh_local_offloaded_output_tokens":2000,"prefix_cache_hit_tokens":5000,"pruned_context_tokens":4000,"spend_lease_halts":2}}"#.to_owned(),
            created_ns: 1_000,
        })?;
        store.record_compute_receipt(&SwarmComputeReceiptInput {
            receipt_id: Uuid::now_v7(),
            idempotency_key: IdempotencyKey([0x02; 16]),
            leg_id: "frontier-leg".to_owned(),
            request_digest: Sha256Digest([0x21; 32]),
            change_id,
            class: "llm".to_owned(),
            target_id: "frontier-api".to_owned(),
            target_kind: "RemoteApi".to_owned(),
            platform_os: "macos".to_owned(),
            platform_arch: "aarch64".to_owned(),
            input_digest: Sha256Digest([0x22; 32]),
            output_digest: Some(Sha256Digest([0x23; 32])),
            exit_code: Some(0),
            availability_hold: false,
            duration_ms: 450,
            llm_ms: 450,
            remote_compute_ms: 0,
            queue_ms: 0,
            human_wait_ms: 0,
            local_tool_ms: 0,
            cost_micro_usd: MicroUsd(50_000),
            ext_jcs: "{}".to_owned(),
            created_ns: 2_000,
        })?;
    }

    // 1. Without --rate-card: zero fabricated prices (P-06), exact counts and actual cost.
    let raw_out = srx_bin()
        .args(["audit", "roi", "--state-dir"])
        .arg(&state_dir)
        .arg("--json")
        .output()?;
    assert!(
        raw_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&raw_out.stderr)
    );
    let raw_json: Value = serde_json::from_slice(&raw_out.stdout)?;
    assert_eq!(raw_json["schema"], "sharbh.audit-roi/v1");
    assert_eq!(raw_json["audit_chain_verified"], true);
    assert_eq!(raw_json["compute_receipts_rows"], 2);
    assert_eq!(raw_json["local_mesh_turns"], 1);
    assert_eq!(raw_json["rate_card_sha256"], "default-zero-rate");
    assert_eq!(raw_json["actual_cost_micro_usd"], 50_000);
    assert_eq!(raw_json["total_measured_avoided_micro_usd"], 0);
    assert_eq!(
        raw_json["prevented_runaway_events_unpriced"]["spend_lease_halts"],
        2
    );
    assert_eq!(raw_json["zero_byok_markup"], true);
    assert_eq!(raw_json["telemetry_sent"], false);

    // 2. With YAML rate card + Ed25519 DSSE signing.
    let rate_card = base.join("srx-pricing.yaml");
    std::fs::write(
        &rate_card,
        "# Customer negotiated rates\nfrontier_input_micro_usd_per_1k: 3000\nfrontier_output_micro_usd_per_1k: 15000\ncache_read_savings_micro_usd_per_1k: 2700\n",
    )?;
    let seed_path = base.join("finops.seed");
    let kg_out = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&seed_path)
        .arg("--json")
        .output()?;
    assert!(kg_out.status.success());
    let kg_json: Value = serde_json::from_slice(&kg_out.stdout)?;
    let vk_hex = kg_json["verifying_key_hex"]
        .as_str()
        .ok_or("missing verifying_key_hex")?
        .to_owned();

    let bundle_path = base.join("roi.dsse.json");
    let signed_out = srx_bin()
        .args(["audit", "roi", "--state-dir"])
        .arg(&state_dir)
        .arg("--rate-card")
        .arg(&rate_card)
        .arg("--signing-key")
        .arg(&seed_path)
        .args(["--key-id", "finops-1", "--out"])
        .arg(&bundle_path)
        .arg("--json")
        .output()?;
    assert!(
        signed_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&signed_out.stderr)
    );
    let bundle_raw = std::fs::read_to_string(&bundle_path)?;
    let bundle_val: Value = serde_json::from_str(&bundle_raw)?;
    assert_eq!(bundle_val["schema_version"], 1);
    assert_eq!(bundle_val["offline_only"], true);
    assert_eq!(bundle_val["key_id"], "finops-1");
    assert_eq!(bundle_val["verifying_key_hex"], vk_hex);

    let env: srx_proto::HubDsseEnvelope = serde_json::from_value(bundle_val["envelope"].clone())?;
    let payload_bytes = srx_policy::verify_single_dsse_ed25519(
        "application/vnd.in-toto+json",
        &env,
        "finops-1",
        &vk_hex,
        64 * 1024,
    )?;
    let statement: Value = serde_json::from_slice(&payload_bytes)?;
    assert_eq!(statement["_type"], "https://in-toto.io/Statement/v1");
    assert_eq!(
        statement["predicateType"],
        "https://sharbh.dev/attestation/audit-roi/v1"
    );
    let pred = &statement["predicate"];
    assert_eq!(
        pred["measured_direct_api_avoidance"]["avoided_micro_usd"],
        73_500
    );
    assert_eq!(
        pred["measured_context_pruning_delta"]["avoided_micro_usd"],
        12_000
    );
    assert_eq!(pred["total_measured_avoided_micro_usd"], 85_500);
    assert_eq!(
        pred["prevented_runaway_events_unpriced"]["spend_lease_halts"],
        2
    );
    assert_eq!(
        pred["measured_direct_api_avoidance"]["disclosure"],
        "API-Only Avoided Spend; Excludes Local Hardware/Power"
    );

    // 3. Verify the signed ROI bundle through `srx audit verify-bundle`.
    let vb_out = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&bundle_path)
        .args(["--verifying-key-hex", &vk_hex, "--json"])
        .output()?;
    assert!(
        vb_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&vb_out.stderr)
    );
    let vb_json: Value = serde_json::from_slice(&vb_out.stdout)?;
    assert_eq!(vb_json["ok"], true);
    assert_eq!(vb_json["pinned_key_verified"], true);
    assert_eq!(
        vb_json["predicate_type"],
        "https://sharbh.dev/attestation/audit-roi/v1"
    );
    assert_eq!(vb_json["compute_receipts_rows"], 2);
    assert_eq!(vb_json["actual_cost_micro_usd"], 50_000);
    assert_eq!(vb_json["total_measured_avoided_micro_usd"], 85_500);
    assert_eq!(vb_json["zero_byok_markup"], true);
    assert_eq!(vb_json["telemetry_sent"], false);

    // Markdown summary mode emits integer USD table and conflicts with --json.
    let vb_md = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&bundle_path)
        .args(["--verifying-key-hex", &vk_hex, "--markdown"])
        .output()?;
    assert!(
        vb_md.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&vb_md.stderr)
    );
    let vb_md_text = String::from_utf8(vb_md.stdout)?;
    assert!(vb_md_text.contains("### Sharbh Offline FinOps ROI Receipt"));
    assert!(vb_md_text.contains("$0.050000"));
    assert!(vb_md_text.contains("$0.085500"));
    assert!(vb_md_text.contains("zero_byok_markup=true"));
    assert!(vb_md_text.contains("telemetry_sent=false"));
    assert!(vb_md_text.contains("API-Only Avoided Spend; Excludes Local Hardware/Power"));
    assert!(!vb_md_text.contains('<'));
    assert!(
        !srx_bin()
            .args(["audit", "verify-bundle"])
            .arg(&bundle_path)
            .args(["--json", "--markdown"])
            .output()?
            .status
            .success()
    );

    // 4. Reject wrong pinned key.
    assert!(
        !srx_bin()
            .args(["audit", "verify-bundle"])
            .arg(&bundle_path)
            .args(["--verifying-key-hex", &"00".repeat(32)])
            .output()?
            .status
            .success()
    );

    // 5. Reject real-key-signed ROI bundle that violates telemetry_sent=false.
    let seed_hex = std::fs::read_to_string(&seed_path)?.trim().to_owned();
    let mut seed = [0u8; 32];
    for (i, slot) in seed.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&seed_hex[i * 2..i * 2 + 2], 16)?;
    }
    let mut bad_stmt = statement.clone();
    bad_stmt["predicate"]["telemetry_sent"] = Value::Bool(true);
    let bad_jcs = srx_kernel::to_jcs(&bad_stmt)?;
    let (bad_env, bad_vk) = srx_policy::sign_dsse_envelope_from_seed(
        "application/vnd.in-toto+json",
        bad_jcs.as_bytes(),
        "finops-1",
        &seed,
    )?;
    let bad_bundle_path = base.join("bad-telemetry-roi.dsse.json");
    std::fs::write(
        &bad_bundle_path,
        serde_json::to_string_pretty(&serde_json::json!({
            "schema_version": 1,
            "offline_only": true,
            "key_id": "finops-1",
            "verifying_key_hex": bad_vk,
            "envelope": bad_env,
        }))?,
    )?;
    assert!(
        !srx_bin()
            .args(["audit", "verify-bundle"])
            .arg(&bad_bundle_path)
            .args(["--verifying-key-hex", &vk_hex])
            .output()?
            .status
            .success()
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn audit_roi_rejects_bad_rate_card_symlink_and_permissive_key() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-audit-roi-bad-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let _store = AuditStore::open(&state_dir.join("srx-audit.db"), BreakerConfig::default())?;

    let bad_key = base.join("bad-key.yaml");
    std::fs::write(&bad_key, "unknown_field: 100\n")?;
    assert!(
        !srx_bin()
            .args(["audit", "roi", "--state-dir"])
            .arg(&state_dir)
            .arg("--rate-card")
            .arg(&bad_key)
            .output()?
            .status
            .success()
    );

    let float_card = base.join("float.yaml");
    std::fs::write(&float_card, "frontier_input_micro_usd_per_1k: 3.5\n")?;
    assert!(
        !srx_bin()
            .args(["audit", "roi", "--state-dir"])
            .arg(&state_dir)
            .arg("--rate-card")
            .arg(&float_card)
            .output()?
            .status
            .success()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let real_card = base.join("real.yaml");
        std::fs::write(&real_card, "frontier_input_micro_usd_per_1k: 3000\n")?;
        let sym_card = base.join("sym.yaml");
        std::os::unix::fs::symlink(&real_card, &sym_card)?;
        assert!(
            !srx_bin()
                .args(["audit", "roi", "--state-dir"])
                .arg(&state_dir)
                .arg("--rate-card")
                .arg(&sym_card)
                .output()?
                .status
                .success()
        );

        let target_out = base.join("target.json");
        std::fs::write(&target_out, b"keep")?;
        let sym_out = base.join("sym.json");
        std::os::unix::fs::symlink(&target_out, &sym_out)?;
        assert!(
            !srx_bin()
                .args(["audit", "roi", "--state-dir"])
                .arg(&state_dir)
                .arg("--out")
                .arg(&sym_out)
                .output()?
                .status
                .success()
        );
        assert_eq!(std::fs::read(&target_out)?, b"keep");

        let weak_seed = base.join("weak.seed");
        std::fs::write(&weak_seed, hex_lower(&[0x42u8; 32]))?;
        std::fs::set_permissions(&weak_seed, std::fs::Permissions::from_mode(0o644))?;
        assert!(
            !srx_bin()
                .args(["audit", "roi", "--state-dir"])
                .arg(&state_dir)
                .arg("--signing-key")
                .arg(&weak_seed)
                .output()?
                .status
                .success()
        );
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn pr_receipt_emits_strict_allowlist_and_verifies_round_trip() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-pr-receipt-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");
    let change_a = ChangeId([0xa1; 16]);
    let change_b = ChangeId([0xb2; 16]);
    let change_a_hex = hex_lower(&change_a.0);
    let commit_oid = "0123456789abcdef0123456789abcdef01234567";
    let mcp_a = "11".repeat(32);
    let mcp_b = "22".repeat(32);

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        store.append_idempotent(&AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: format!("agent:{CANARY_PATH}"),
            payload_jcs: serde_json::json!({
                "prompt": CANARY_PROMPT,
                "openai": CANARY_OPENAI,
                "github": CANARY_GITHUB,
                "path": CANARY_PATH,
            })
            .to_string(),
            created_ns: 1_000,
        })?;
        store.record_verify_receipt(&SwarmVerifyReceiptInput {
            envelope_id: Uuid::now_v7(),
            change_id: change_a,
            lane: "lane0".to_owned(),
            bucket: "deterministic".to_owned(),
            evidence_tier: 2,
            assurance_rank: 2,
            disposition: 1,
            status_tag: "ok".to_owned(),
            verdict: "pass".to_owned(),
            attribution: CANARY_PATH.to_owned(),
            read_only_ok: true,
            pre_tree_sha384: Sha384Digest([0x10; 48]),
            post_tree_sha384: Sha384Digest([0x20; 48]),
            ext_jcs: serde_json::json!({
                "prompt": CANARY_PROMPT,
                "token": CANARY_OPENAI,
                "gh": CANARY_GITHUB,
                "path": CANARY_PATH,
            })
            .to_string(),
            created_ns: 2_000,
        })?;
        store.record_oracle_receipt(
            Uuid::now_v7(),
            srx_kernel::CampaignId(Uuid::now_v7()),
            &format!("suite-{CANARY_PATH}"),
            r#"{"passed":true}"#,
            &serde_json::json!({"prompt": CANARY_PROMPT}).to_string(),
            3_000,
        )?;
    }

    let seed_path = base.join("pr.seed");
    let kg_out = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&seed_path)
        .arg("--json")
        .output()?;
    assert!(
        kg_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&kg_out.stderr)
    );
    let kg_json: Value = serde_json::from_slice(&kg_out.stdout)?;
    let vk_hex = kg_json["verifying_key_hex"]
        .as_str()
        .ok_or("missing verifying_key_hex")?
        .to_owned();

    let receipt_path = base.join("pr-receipt.dsse.json");
    let emit_out = srx_bin()
        .args(["audit", "pr-receipt", "--state-dir"])
        .arg(&state_dir)
        .args(["--commit-oid", commit_oid])
        .args(["--mcp-digest", &mcp_b])
        .args(["--mcp-digest", &mcp_a])
        .args(["--mcp-digest", &mcp_a])
        .arg("--signing-key")
        .arg(&seed_path)
        .args(["--key-id", "org-pr-1", "--out"])
        .arg(&receipt_path)
        .output()?;
    assert!(
        emit_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&emit_out.stderr)
    );

    let raw_bundle = std::fs::read_to_string(&receipt_path)?;
    for canary in [CANARY_OPENAI, CANARY_GITHUB, CANARY_PATH, CANARY_PROMPT] {
        assert!(
            !raw_bundle.contains(canary),
            "raw PR receipt leaked canary {canary}"
        );
    }
    let bundle_val: Value = serde_json::from_str(&raw_bundle)?;
    let payload_b64 = bundle_val["envelope"]["payload"]
        .as_str()
        .ok_or("missing envelope.payload")?;
    let decoded_payload = srx_policy::decode_base64_bounded(payload_b64, 64 * 1024)?;
    let decoded_str = String::from_utf8(decoded_payload)?;
    for canary in [CANARY_OPENAI, CANARY_GITHUB, CANARY_PATH, CANARY_PROMPT] {
        assert!(
            !decoded_str.contains(canary),
            "decoded PR receipt statement leaked canary {canary}"
        );
    }
    let stmt: Value = serde_json::from_str(&decoded_str)?;
    assert_eq!(stmt["_type"], "https://in-toto.io/Statement/v1");
    assert_eq!(
        stmt["predicateType"],
        "https://sharbh.dev/attestation/agent-session/v1"
    );
    let pred = &stmt["predicate"];
    assert_eq!(pred["spec_id"], "V-INV-21");
    assert_eq!(
        pred["mcp_server_digests"],
        serde_json::json!([mcp_a, mcp_b])
    );
    assert_eq!(pred["oracle_verdict"], "pass");
    assert_eq!(pred["oracle_receipts_count"], 1);
    assert_eq!(pred["verify_receipts_count"], 1);
    assert_eq!(
        pred["audit_chain_heads"]
            .as_object()
            .map(serde_json::Map::len),
        Some(7)
    );
    assert_eq!(pred["telemetry_sent"], false);
    assert_eq!(pred["zero_raw_prompts"], true);

    let verify_out = srx_bin()
        .args(["verify", "pr-receipt"])
        .arg(&receipt_path)
        .args(["--verifying-key-hex", &vk_hex])
        .args(["--expected-commit", commit_oid])
        .args(["--require-pass", "--json"])
        .output()?;
    assert!(
        verify_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let verified: Value = serde_json::from_slice(&verify_out.stdout)?;
    assert_eq!(verified["ok"], true);
    assert_eq!(verified["pinned_key_verified"], true);
    assert_eq!(verified["commit_oid"], commit_oid);
    assert_eq!(verified["oracle_verdict"], "pass");

    // Markdown summary mode emits sanitized PR card and conflicts with --json.
    let md_out = srx_bin()
        .args(["verify", "pr-receipt"])
        .arg(&receipt_path)
        .args(["--verifying-key-hex", &vk_hex])
        .args(["--expected-commit", commit_oid])
        .args(["--require-pass", "--markdown"])
        .output()?;
    assert!(
        md_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&md_out.stderr)
    );
    let md_text = String::from_utf8(md_out.stdout)?;
    assert!(md_text.contains("### Sharbh V-INV-21 PR Provenance Receipt"));
    assert!(md_text.contains("| Status | `VERIFIED` |"));
    assert!(md_text.contains(commit_oid));
    assert!(md_text.contains("7/7"));
    assert!(md_text.contains("zero_raw_prompts=true"));
    assert!(md_text.contains("telemetry_sent=false"));
    assert!(!md_text.contains('<'));
    for canary in [CANARY_OPENAI, CANARY_GITHUB, CANARY_PATH, CANARY_PROMPT] {
        assert!(!md_text.contains(canary), "markdown leaked canary {canary}");
    }
    assert!(
        !srx_bin()
            .args(["verify", "pr-receipt"])
            .arg(&receipt_path)
            .args(["--json", "--markdown"])
            .output()?
            .status
            .success()
    );

    // Append a failing verify receipt for change_b: unfiltered becomes "mixed", change_a stays "pass".
    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        store.record_verify_receipt(&SwarmVerifyReceiptInput {
            envelope_id: Uuid::now_v7(),
            change_id: change_b,
            lane: "lane0".to_owned(),
            bucket: "deterministic".to_owned(),
            evidence_tier: 2,
            assurance_rank: 2,
            disposition: 2,
            status_tag: "fail".to_owned(),
            verdict: "fail".to_owned(),
            attribution: "test".to_owned(),
            read_only_ok: true,
            pre_tree_sha384: Sha384Digest([0x30; 48]),
            post_tree_sha384: Sha384Digest([0x40; 48]),
            ext_jcs: "{}".to_owned(),
            created_ns: 4_000,
        })?;
    }

    let unfiltered_path = base.join("unfiltered.dsse.json");
    assert!(
        srx_bin()
            .args(["audit", "pr-receipt", "--state-dir"])
            .arg(&state_dir)
            .args(["--commit-oid", commit_oid])
            .arg("--signing-key")
            .arg(&seed_path)
            .arg("--out")
            .arg(&unfiltered_path)
            .output()?
            .status
            .success()
    );
    let mixed_out = srx_bin()
        .args(["verify", "pr-receipt"])
        .arg(&unfiltered_path)
        .arg("--json")
        .output()?;
    assert!(mixed_out.status.success());
    let mixed_json: Value = serde_json::from_slice(&mixed_out.stdout)?;
    assert_eq!(mixed_json["oracle_verdict"], "mixed");

    let filtered_path = base.join("filtered.dsse.json");
    assert!(
        srx_bin()
            .args(["audit", "pr-receipt", "--state-dir"])
            .arg(&state_dir)
            .args(["--commit-oid", commit_oid])
            .args(["--change-id", &change_a_hex])
            .arg("--signing-key")
            .arg(&seed_path)
            .arg("--out")
            .arg(&filtered_path)
            .output()?
            .status
            .success()
    );
    let pass_out = srx_bin()
        .args(["verify", "pr-receipt"])
        .arg(&filtered_path)
        .args(["--require-pass", "--json"])
        .output()?;
    assert!(
        pass_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&pass_out.stderr)
    );
    let pass_json: Value = serde_json::from_slice(&pass_out.stdout)?;
    assert_eq!(pass_json["oracle_verdict"], "pass");
    assert_eq!(pass_json["change_id_hex"], change_a_hex);

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn pr_receipt_rejects_tamper_unknown_fields_wrong_commit_and_fail_verdict() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-pr-receipt-bad-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");
    let commit_oid = "abcdef0123456789abcdef0123456789abcdef01";
    let wrong_commit = "1111111111111111111111111111111111111111";

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        store.record_verify_receipt(&SwarmVerifyReceiptInput {
            envelope_id: Uuid::now_v7(),
            change_id: ChangeId([0x55; 16]),
            lane: "lane0".to_owned(),
            bucket: "deterministic".to_owned(),
            evidence_tier: 2,
            assurance_rank: 2,
            disposition: 2,
            status_tag: "fail".to_owned(),
            verdict: "fail".to_owned(),
            attribution: "test".to_owned(),
            read_only_ok: true,
            pre_tree_sha384: Sha384Digest([0x11; 48]),
            post_tree_sha384: Sha384Digest([0x22; 48]),
            ext_jcs: "{}".to_owned(),
            created_ns: 1_000,
        })?;
    }

    let seed_path = base.join("pr.seed");
    let kg_out = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&seed_path)
        .arg("--json")
        .output()?;
    assert!(kg_out.status.success());
    let kg_json: Value = serde_json::from_slice(&kg_out.stdout)?;
    let vk_hex = kg_json["verifying_key_hex"]
        .as_str()
        .ok_or("missing verifying_key_hex")?
        .to_owned();
    let seed_hex = std::fs::read_to_string(&seed_path)?.trim().to_owned();
    let mut seed = [0u8; 32];
    for (i, slot) in seed.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&seed_hex[i * 2..i * 2 + 2], 16)?;
    }

    let receipt_path = base.join("fail.dsse.json");
    assert!(
        srx_bin()
            .args(["audit", "pr-receipt", "--state-dir"])
            .arg(&state_dir)
            .args(["--commit-oid", commit_oid])
            .arg("--signing-key")
            .arg(&seed_path)
            .arg("--out")
            .arg(&receipt_path)
            .output()?
            .status
            .success()
    );

    // 1. Failing verdict verifies without --require-pass, fails with --require-pass.
    let ok_fail = srx_bin()
        .args(["verify", "pr-receipt"])
        .arg(&receipt_path)
        .arg("--json")
        .output()?;
    assert!(ok_fail.status.success());
    let ok_fail_json: Value = serde_json::from_slice(&ok_fail.stdout)?;
    assert_eq!(ok_fail_json["oracle_verdict"], "fail");
    assert!(
        !srx_bin()
            .args(["verify", "pr-receipt"])
            .arg(&receipt_path)
            .arg("--require-pass")
            .output()?
            .status
            .success()
    );

    // 2. Wrong --expected-commit rejected.
    assert!(
        !srx_bin()
            .args(["verify", "pr-receipt"])
            .arg(&receipt_path)
            .args(["--expected-commit", wrong_commit])
            .output()?
            .status
            .success()
    );

    // 3. Wrong --verifying-key-hex rejected.
    assert!(
        !srx_bin()
            .args(["verify", "pr-receipt"])
            .arg(&receipt_path)
            .args(["--verifying-key-hex", &"aa".repeat(32)])
            .output()?
            .status
            .success()
    );

    // 4. Tampered payload rejected.
    let mut tampered: Value = serde_json::from_str(&std::fs::read_to_string(&receipt_path)?)?;
    tampered["envelope"]["payload"] =
        Value::String(srx_policy::encode_base64(br#"{"tampered":true}"#));
    let tampered_path = base.join("tampered.dsse.json");
    std::fs::write(&tampered_path, serde_json::to_string_pretty(&tampered)?)?;
    assert!(
        !srx_bin()
            .args(["verify", "pr-receipt"])
            .arg(&tampered_path)
            .output()?
            .status
            .success()
    );

    // 5. Real-key-signed statement containing unknown field ("prompt") rejected by strict allowlist.
    let orig: Value = serde_json::from_str(&std::fs::read_to_string(&receipt_path)?)?;
    let orig_b64 = orig["envelope"]["payload"]
        .as_str()
        .ok_or("missing payload")?;
    let mut crafted_stmt: Value =
        serde_json::from_slice(&srx_policy::decode_base64_bounded(orig_b64, 64 * 1024)?)?;
    crafted_stmt["predicate"]["prompt"] = Value::String("leak".to_owned());
    let crafted_jcs = srx_kernel::to_jcs(&crafted_stmt)?;
    let (crafted_env, crafted_vk) = srx_policy::sign_dsse_envelope_from_seed(
        "application/vnd.in-toto+json",
        crafted_jcs.as_bytes(),
        "org-pr-1",
        &seed,
    )?;
    assert_eq!(crafted_vk, vk_hex);
    let crafted_bundle = serde_json::json!({
        "schema_version": 1,
        "offline_only": true,
        "key_id": "org-pr-1",
        "verifying_key_hex": crafted_vk,
        "envelope": crafted_env,
    });
    let crafted_path = base.join("crafted-leak.dsse.json");
    std::fs::write(
        &crafted_path,
        serde_json::to_string_pretty(&crafted_bundle)?,
    )?;
    assert!(
        !srx_bin()
            .args(["verify", "pr-receipt"])
            .arg(&crafted_path)
            .args(["--verifying-key-hex", &vk_hex])
            .output()?
            .status
            .success()
    );

    // 6. Permissive 0644 signing key and symlink input/output rejected on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let weak_seed = base.join("weak.seed");
        std::fs::write(&weak_seed, &seed_hex)?;
        std::fs::set_permissions(&weak_seed, std::fs::Permissions::from_mode(0o644))?;
        assert!(
            !srx_bin()
                .args(["audit", "pr-receipt", "--state-dir"])
                .arg(&state_dir)
                .args(["--commit-oid", commit_oid])
                .arg("--signing-key")
                .arg(&weak_seed)
                .output()?
                .status
                .success()
        );

        let sym_in = base.join("sym-in.dsse.json");
        std::os::unix::fs::symlink(&receipt_path, &sym_in)?;
        assert!(
            !srx_bin()
                .args(["verify", "pr-receipt"])
                .arg(&sym_in)
                .output()?
                .status
                .success()
        );

        let target_out = base.join("target.dsse.json");
        std::fs::write(&target_out, b"keep")?;
        let sym_out = base.join("sym-out.dsse.json");
        std::os::unix::fs::symlink(&target_out, &sym_out)?;
        assert!(
            !srx_bin()
                .args(["audit", "pr-receipt", "--state-dir"])
                .arg(&state_dir)
                .args(["--commit-oid", commit_oid])
                .arg("--signing-key")
                .arg(&seed_path)
                .arg("--out")
                .arg(&sym_out)
                .output()?
                .status
                .success()
        );
        assert_eq!(std::fs::read(&target_out)?, b"keep");
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn audit_roi_aggregates_seam04_finops_buckets_cost_centers_and_filter() -> TestResult {
    use srx_kernel::{FinOpsBucket, FinOpsExtV1};
    use std::collections::BTreeMap;

    let base = std::env::temp_dir().join(format!("srx-audit-roi-seam04-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");
    let change_id = ChangeId([0x77; 16]);

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        let ext_llm = FinOpsExtV1 {
            schema_ver: srx_kernel::FINOPS_EXT_SCHEMA_VER,
            bucket: FinOpsBucket::Llm,
            estimated: false,
            cost_center: Some("eng-101".to_owned()),
            pricing_rev: None,
            route_attestation_sha256: Some("b".repeat(64)),
            spend_lease_id: None,
            traceparent: Some("00-01010101010101010101010101010101-0a0b0c0d0e0f1011-01".to_owned()),
            billing_tags: BTreeMap::new(),
        }
        .merge_into_ext_jcs(
            r#"{"finops":{"mesh_local_offloaded_input_tokens":2000,"spend_lease_halts":1}}"#,
        )?;
        let ext_oracle = FinOpsExtV1 {
            schema_ver: srx_kernel::FINOPS_EXT_SCHEMA_VER,
            bucket: FinOpsBucket::Oracle,
            estimated: true,
            cost_center: Some("sec-202".to_owned()),
            pricing_rev: None,
            route_attestation_sha256: None,
            spend_lease_id: None,
            traceparent: Some("00-02020202020202020202020202020202-1a1b1c1d1e1f2021-01".to_owned()),
            billing_tags: BTreeMap::new(),
        }
        .merge_into_ext_jcs("{}")?;
        let ext_compute = FinOpsExtV1 {
            schema_ver: srx_kernel::FINOPS_EXT_SCHEMA_VER,
            bucket: FinOpsBucket::Compute,
            estimated: false,
            cost_center: Some("eng-101".to_owned()),
            pricing_rev: None,
            route_attestation_sha256: None,
            spend_lease_id: None,
            traceparent: None,
            billing_tags: BTreeMap::new(),
        }
        .merge_into_ext_jcs("{}")?;

        for (idx, (leg, target, kind, cost, ext_jcs)) in [
            ("llm-leg", "frontier", "RemoteApi", 30_000u64, ext_llm),
            ("oracle-leg", "oracle-1", "Oracle", 15_000u64, ext_oracle),
            ("comp-leg", "mesh-peer", "MeshPeer", 5_000u64, ext_compute),
        ]
        .into_iter()
        .enumerate()
        {
            let tag = u8::try_from(idx + 1)?;
            store.record_compute_receipt(&SwarmComputeReceiptInput {
                receipt_id: Uuid::now_v7(),
                idempotency_key: IdempotencyKey([tag; 16]),
                leg_id: leg.to_owned(),
                request_digest: Sha256Digest([tag; 32]),
                change_id,
                class: "llm".to_owned(),
                target_id: target.to_owned(),
                target_kind: kind.to_owned(),
                platform_os: "macos".to_owned(),
                platform_arch: "aarch64".to_owned(),
                input_digest: Sha256Digest([tag + 0x10; 32]),
                output_digest: Some(Sha256Digest([tag + 0x20; 32])),
                exit_code: Some(0),
                availability_hold: false,
                duration_ms: 50,
                llm_ms: 40,
                remote_compute_ms: 10,
                queue_ms: 0,
                human_wait_ms: 0,
                local_tool_ms: 0,
                cost_micro_usd: MicroUsd(cost),
                ext_jcs,
                created_ns: i64::from(tag) * 1_000,
            })?;
        }
    }

    // 1. Unfiltered SEAM-04 aggregation across all three buckets and two cost centers.
    let all_out = srx_bin()
        .args(["audit", "roi", "--state-dir"])
        .arg(&state_dir)
        .arg("--json")
        .output()?;
    assert!(
        all_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&all_out.stderr)
    );
    let all_json: Value = serde_json::from_slice(&all_out.stdout)?;
    assert_eq!(all_json["compute_receipts_rows"], 3);
    assert!(all_json["cost_center_filter"].is_null());
    assert_eq!(all_json["actual_cost_micro_usd"], 50_000);
    assert_eq!(
        all_json["measured_direct_api_avoidance"]["offloaded_input_tokens"],
        2_000
    );
    assert_eq!(
        all_json["prevented_runaway_events_unpriced"]["spend_lease_halts"],
        1
    );
    let s4 = &all_json["seam04_finops"];
    assert_eq!(s4["tagged_rows"], 3);
    assert_eq!(s4["estimated_rows"], 1);
    assert_eq!(s4["traceparent_rows"], 2);
    assert_eq!(s4["route_attested_rows"], 1);
    assert_eq!(s4["buckets"]["llm"]["rows"], 1);
    assert_eq!(s4["buckets"]["llm"]["actual_cost_micro_usd"], 30_000);
    assert_eq!(s4["buckets"]["compute"]["rows"], 1);
    assert_eq!(s4["buckets"]["compute"]["actual_cost_micro_usd"], 5_000);
    assert_eq!(s4["buckets"]["oracle"]["rows"], 1);
    assert_eq!(s4["buckets"]["oracle"]["actual_cost_micro_usd"], 15_000);
    assert_eq!(s4["cost_centers"]["eng-101"]["rows"], 2);
    assert_eq!(
        s4["cost_centers"]["eng-101"]["actual_cost_micro_usd"],
        35_000
    );
    assert_eq!(s4["cost_centers"]["sec-202"]["rows"], 1);
    assert_eq!(
        s4["cost_centers"]["sec-202"]["actual_cost_micro_usd"],
        15_000
    );

    // 2. Filtered by --cost-center eng-101.
    let cc_out = srx_bin()
        .args(["audit", "roi", "--state-dir"])
        .arg(&state_dir)
        .args(["--cost-center", "eng-101", "--json"])
        .output()?;
    assert!(
        cc_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&cc_out.stderr)
    );
    let cc_json: Value = serde_json::from_slice(&cc_out.stdout)?;
    assert_eq!(cc_json["cost_center_filter"], "eng-101");
    assert_eq!(cc_json["compute_receipts_rows"], 2);
    assert_eq!(cc_json["actual_cost_micro_usd"], 35_000);
    assert_eq!(cc_json["seam04_finops"]["buckets"]["oracle"]["rows"], 0);
    let cc_map = cc_json["seam04_finops"]["cost_centers"]
        .as_object()
        .ok_or("cost_centers must be object")?;
    assert_eq!(cc_map.len(), 1);
    assert!(cc_map.contains_key("eng-101"));

    // 3. Invalid --cost-center values fail closed.
    assert!(
        !srx_bin()
            .args(["audit", "roi", "--state-dir"])
            .arg(&state_dir)
            .args(["--cost-center", ""])
            .output()?
            .status
            .success()
    );
    let too_long = "c".repeat(65);
    assert!(
        !srx_bin()
            .args(["audit", "roi", "--state-dir"])
            .arg(&state_dir)
            .args(["--cost-center", &too_long])
            .output()?
            .status
            .success()
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn org_advisory_import_status_and_symlink_fail_closed() -> TestResult {
    use sha2::{Digest, Sha256};
    use srx_store::{KernelStore, OrgPolicyStateRow};

    let base = std::env::temp_dir().join(format!("srx-org-cli-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;

    // 1. Fresh state_dir reports empty org_policy_state cleanly.
    let empty_out = srx_bin()
        .args(["org", "status", "--state-dir"])
        .arg(&state_dir)
        .arg("--json")
        .output()?;
    assert!(
        empty_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&empty_out.stderr)
    );
    let empty_json: Value = serde_json::from_slice(&empty_out.stdout)?;
    assert_eq!(empty_json["states"].as_array().map(Vec::len), Some(0));

    // 2. Seed a frozen org_policy_state row and confirm status reports frozen.
    {
        let store = KernelStore::open(&state_dir.join("srx-kernel.db"))?;
        store.upsert_org_policy_state(&OrgPolicyStateRow {
            org_scope: "acme".to_owned(),
            signer_set_epoch: 2,
            policy_epoch: 7,
            not_after_ns: i64::MAX / 4,
            max_wall_ns: 86_400_000_000_000,
            elapsed_wall_ns: 1_000,
            freeze_active: true,
            freeze_epoch: 7,
            updated_ns: 100,
        })?;
    }
    let status_out = srx_bin()
        .args(["org", "status", "--state-dir"])
        .arg(&state_dir)
        .args(["--org-scope", "acme", "--json"])
        .output()?;
    assert!(
        status_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&status_out.stderr)
    );
    let status_json: Value = serde_json::from_slice(&status_out.stdout)?;
    assert_eq!(status_json["states"][0]["org_scope"], "acme");
    assert_eq!(status_json["states"][0]["freeze_active"], true);
    assert_eq!(status_json["states"][0]["grace_mode"], "frozen");

    // 3. srx org advisory-import streams into advisory-cas (0400 on Unix) and swaps srx-advisory.db.
    let src = base.join("incoming-advisory.db");
    let payload = b"synthetic-advisory-db-content-for-cli-test";
    std::fs::write(&src, payload)?;
    let expected_sha = hex_lower(&Sha256::digest(payload));

    let import_out = srx_bin()
        .args(["org", "advisory-import", "--file"])
        .arg(&src)
        .args(["--state-dir"])
        .arg(&state_dir)
        .arg("--json")
        .output()?;
    assert!(
        import_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&import_out.stderr)
    );
    let import_json: Value = serde_json::from_slice(&import_out.stdout)?;
    assert_eq!(import_json["sha256"], expected_sha);
    assert_eq!(import_json["bytes"], payload.len() as u64);

    let cas_file = state_dir
        .join("advisory-cas")
        .join(format!("{expected_sha}.db"));
    assert!(cas_file.is_file());
    assert_eq!(std::fs::read(&cas_file)?, payload);
    assert_eq!(std::fs::read(state_dir.join("srx-advisory.db"))?, payload);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&cas_file)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o400);

        // Symlink input rejected for both advisory-import and reload before RPC.
        let link = base.join("link.json");
        std::os::unix::fs::symlink(&src, &link)?;
        assert!(
            !srx_bin()
                .args(["org", "advisory-import", "--file"])
                .arg(&link)
                .args(["--state-dir"])
                .arg(&state_dir)
                .output()?
                .status
                .success()
        );
        assert!(
            !srx_bin()
                .args(["org", "reload", "--file"])
                .arg(&link)
                .args(["--state-dir"])
                .arg(&state_dir)
                .output()?
                .status
                .success()
        );
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn org_offline_sign_and_verify_round_trip_and_hardening() -> TestResult {
    use ed25519_dalek::SigningKey;
    use srx_policy::ORG_QUORUM_COOLDOWN_NS;

    let base = std::env::temp_dir().join(format!("srx-org-offline-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&base)?;

    let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
    let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
    let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
    let k4 = SigningKey::from_bytes(&[0x44u8; 32]);

    let write_seed =
        |name: &str, byte: u8| -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
            let p = base.join(name);
            std::fs::write(&p, hex_lower(&[byte; 32]))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600))?;
            }
            Ok(p)
        };
    let s1 = write_seed("k1.seed", 0x11)?;
    let s2 = write_seed("k2.seed", 0x22)?;
    let s3 = write_seed("k3.seed", 0x33)?;

    let roots_path = base.join("org-quorum-roots.json");
    let roots_json = serde_json::json!({
        "schema_ver": 1,
        "roots": {
            "acme": {
                "signer_set_epoch": 1,
                "keys": {
                    "k1": hex_lower(&k1.verifying_key().to_bytes()),
                    "k2": hex_lower(&k2.verifying_key().to_bytes()),
                    "k3": hex_lower(&k3.verifying_key().to_bytes()),
                }
            }
        }
    });
    std::fs::write(&roots_path, serde_json::to_vec_pretty(&roots_json)?)?;

    let forbid_cedar = base.join("forbid.cedar");
    std::fs::write(
        &forbid_cedar,
        r#"forbid (principal, action == Srx::Action::"WriteFile", resource) when { principal is Srx::Agent };"#,
    )?;
    let permit_cedar = base.join("permit.cedar");
    std::fs::write(
        &permit_cedar,
        r#"permit (principal, action == Srx::Action::"WriteFile", resource) when { principal is Srx::Agent };"#,
    )?;

    let k1_arg = format!("k1={}", s1.display());
    let k2_arg = format!("k2={}", s2.display());
    let k3_arg = format!("k3={}", s3.display());

    // 1. sign-reload + verify round-trip.
    let reload_out = base.join("reload.json");
    let out = srx_bin()
        .args([
            "org",
            "sign-reload",
            "--org-scope",
            "acme",
            "--signer-set-epoch",
            "1",
            "--policy-epoch",
            "5",
            "--not-after-ns",
            "999999999999999999",
            "--max-wall-ns",
            "86400000000000",
            "--cedar-file",
        ])
        .arg(&forbid_cedar)
        .args(["--key", &k1_arg, "--key", &k2_arg, "--out"])
        .arg(&reload_out)
        .arg("--json")
        .output()?;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let v_out = srx_bin()
        .args(["org", "verify", "--kind", "reload", "--file"])
        .arg(&reload_out)
        .arg("--roots")
        .arg(&roots_path)
        .args(["--min-epoch", "5", "--json"])
        .output()?;
    assert!(
        v_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&v_out.stderr)
    );
    let vj: Value = serde_json::from_slice(&v_out.stdout)?;
    assert_eq!(vj["ok"], true);
    assert_eq!(vj["policy_epoch"], 5);

    // 1b. H1 CI mode: --check-smt without pin emits SMT digest and live witness count (Hold).
    let v_smt = srx_bin()
        .args(["org", "verify", "--kind", "reload", "--file"])
        .arg(&reload_out)
        .arg("--roots")
        .arg(&roots_path)
        .args(["--min-epoch", "5", "--check-smt", "--json"])
        .output()?;
    assert!(
        v_smt.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&v_smt.stderr)
    );
    let vs: Value = serde_json::from_slice(&v_smt.stdout)?;
    assert_eq!(vs["ok"], true);
    assert_eq!(vs["smt2_sha256"].as_str().map(str::len), Some(64));
    assert_eq!(vs["overlay_sha256"].as_str().map(str::len), Some(64));
    assert!(vs["overlay_policy_count"].as_u64().unwrap_or(0) >= 1);
    assert!(vs["witness_checks_passed"].as_u64().unwrap_or(0) > 0);
    assert_eq!(vs["formal_disposition"], "Hold");
    assert_eq!(vs["solver_used"], false);

    // --check-smt rejects non-reload envelope kinds fail-closed.
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "freeze", "--file"])
            .arg(&reload_out)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--check-smt"])
            .output()?
            .status
            .success()
    );

    // Explicit --now-ns at/past expiry and non-positive --now-ns fail closed.
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "reload", "--file"])
            .arg(&reload_out)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--now-ns", "999999999999999999"])
            .output()?
            .status
            .success()
    );
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "reload", "--file"])
            .arg(&reload_out)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--now-ns", "0"])
            .output()?
            .status
            .success()
    );

    // Pinned stub cvc5 solver on Unix verifies ShipEligible and rejects bad SHA-256 pin.
    #[cfg(unix)]
    {
        use sha2::{Digest, Sha256};
        use std::os::unix::fs::PermissionsExt;

        let stub = base.join("cvc5-stub");
        let lines = vec!["unsat"; 26].join("\\n");
        let script = format!("#!/bin/sh\ncat >/dev/null\nprintf '{lines}\\n'\n");
        std::fs::write(&stub, script.as_bytes())?;
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o700))?;
        let good_sha = hex_lower(&Sha256::digest(script.as_bytes()));

        let v_pin = srx_bin()
            .args(["org", "verify", "--kind", "reload", "--file"])
            .arg(&reload_out)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--min-epoch", "5", "--check-smt", "--cvc5-bin"])
            .arg(&stub)
            .args(["--cvc5-sha256", &good_sha, "--json"])
            .output()?;
        assert!(
            v_pin.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&v_pin.stderr)
        );
        let vp: Value = serde_json::from_slice(&v_pin.stdout)?;
        assert_eq!(vp["ok"], true);
        assert_eq!(vp["solver_used"], true);
        assert_eq!(vp["obligations_unsat"], 26);
        assert_eq!(vp["formal_disposition"], "ShipEligible");

        let bad_sha = "0".repeat(64);
        assert!(
            !srx_bin()
                .args(["org", "verify", "--kind", "reload", "--file"])
                .arg(&reload_out)
                .arg("--roots")
                .arg(&roots_path)
                .args(["--min-epoch", "5", "--check-smt", "--cvc5-bin"])
                .arg(&stub)
                .args(["--cvc5-sha256", &bad_sha])
                .output()?
                .status
                .success()
        );
    }

    // Tamper 1 byte -> verify fails closed.
    let mut tampered: Value = serde_json::from_slice(&std::fs::read(&reload_out)?)?;
    tampered["policy_epoch"] = Value::from(6);
    let bad_reload = base.join("reload-bad.json");
    std::fs::write(&bad_reload, serde_json::to_vec(&tampered)?)?;
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "reload", "--file"])
            .arg(&bad_reload)
            .arg("--roots")
            .arg(&roots_path)
            .output()?
            .status
            .success()
    );

    // Reject permit Cedar payload.
    assert!(
        !srx_bin()
            .args([
                "org",
                "sign-reload",
                "--org-scope",
                "acme",
                "--signer-set-epoch",
                "1",
                "--policy-epoch",
                "5",
                "--not-after-ns",
                "999999999999999999",
                "--max-wall-ns",
                "86400000000000",
                "--cedar-file",
            ])
            .arg(&permit_cedar)
            .args(["--key", &k1_arg, "--key", &k2_arg, "--out"])
            .arg(base.join("bad-permit.json"))
            .output()?
            .status
            .success()
    );

    // Reject permissive 0644 seed file on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let open_seed = base.join("open.seed");
        std::fs::write(&open_seed, hex_lower(&[0x11u8; 32]))?;
        std::fs::set_permissions(&open_seed, std::fs::Permissions::from_mode(0o644))?;
        let open_arg = format!("k1={}", open_seed.display());
        assert!(
            !srx_bin()
                .args([
                    "org",
                    "sign-freeze",
                    "--org-scope",
                    "acme",
                    "--signer-set-epoch",
                    "1",
                    "--policy-epoch",
                    "5",
                    "--reason-code",
                    "1",
                    "--expires-ns",
                    "999999999999999999",
                    "--key",
                    &open_arg,
                    "--out",
                ])
                .arg(base.join("open-freeze.json"))
                .output()?
                .status
                .success()
        );
    }

    // 2. sign-freeze + verify.
    let freeze_out = base.join("freeze.json");
    let f_sign = srx_bin()
        .args([
            "org",
            "sign-freeze",
            "--org-scope",
            "acme",
            "--signer-set-epoch",
            "1",
            "--policy-epoch",
            "5",
            "--reason-code",
            "9",
            "--issued-ns",
            "1000",
            "--expires-ns",
            "999999999999999999",
            "--key",
            &k3_arg,
            "--out",
        ])
        .arg(&freeze_out)
        .output()?;
    assert!(f_sign.status.success());
    assert!(
        srx_bin()
            .args(["org", "verify", "--kind", "freeze", "--file"])
            .arg(&freeze_out)
            .arg("--roots")
            .arg(&roots_path)
            .output()?
            .status
            .success()
    );

    // 3. sign-thaw + verify --min-epoch check.
    let thaw_out = base.join("thaw.json");
    let t_sign = srx_bin()
        .args([
            "org",
            "sign-thaw",
            "--org-scope",
            "acme",
            "--signer-set-epoch",
            "1",
            "--clear-epoch",
            "5",
            "--issued-ns",
            "2000",
            "--key",
            &k1_arg,
            "--key",
            &k2_arg,
            "--out",
        ])
        .arg(&thaw_out)
        .output()?;
    assert!(t_sign.status.success());
    assert!(
        srx_bin()
            .args(["org", "verify", "--kind", "thaw", "--file"])
            .arg(&thaw_out)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--min-epoch", "5"])
            .output()?
            .status
            .success()
    );
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "thaw", "--file"])
            .arg(&thaw_out)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--min-epoch", "6"])
            .output()?
            .status
            .success()
    );

    // 4. sign-rotate 2-of-3 (immediate: false) vs 3-of-3 (immediate: true).
    let k4_hex = hex_lower(&k4.verifying_key().to_bytes());
    let effective = 1_000i64.saturating_add(ORG_QUORUM_COOLDOWN_NS);
    let eff_str = effective.to_string();

    let rot2_out = base.join("rotate2.json");
    assert!(
        srx_bin()
            .args([
                "org",
                "sign-rotate",
                "--org-scope",
                "acme",
                "--signer-set-epoch",
                "2",
                "--remove-key-id",
                "k3",
                "--add-key-id",
                "k4",
                "--add-verifying-key-hex",
                &k4_hex,
                "--effective-after-ns",
                &eff_str,
                "--key",
                &k1_arg,
                "--key",
                &k2_arg,
                "--out",
            ])
            .arg(&rot2_out)
            .output()?
            .status
            .success()
    );
    let r2_v = srx_bin()
        .args(["org", "verify", "--kind", "rotate", "--file"])
        .arg(&rot2_out)
        .arg("--roots")
        .arg(&roots_path)
        .args(["--now-ns", "1000", "--json"])
        .output()?;
    assert!(r2_v.status.success());
    let r2_json: Value = serde_json::from_slice(&r2_v.stdout)?;
    assert_eq!(r2_json["immediate"], false);

    let rot3_out = base.join("rotate3.json");
    assert!(
        srx_bin()
            .args([
                "org",
                "sign-rotate",
                "--org-scope",
                "acme",
                "--signer-set-epoch",
                "2",
                "--remove-key-id",
                "k3",
                "--add-key-id",
                "k4",
                "--add-verifying-key-hex",
                &k4_hex,
                "--effective-after-ns",
                "1",
                "--key",
                &k1_arg,
                "--key",
                &k2_arg,
                "--key",
                &k3_arg,
                "--out",
            ])
            .arg(&rot3_out)
            .output()?
            .status
            .success()
    );
    let r3_v = srx_bin()
        .args(["org", "verify", "--kind", "rotate", "--file"])
        .arg(&rot3_out)
        .arg("--roots")
        .arg(&roots_path)
        .args(["--now-ns", "1000", "--json"])
        .output()?;
    assert!(r3_v.status.success());
    let r3_json: Value = serde_json::from_slice(&r3_v.stdout)?;
    assert_eq!(r3_json["immediate"], true);

    // 5. sign-lease + verify --kind lease round-trip, tamper, expiry, and >7d TTL rejection.
    let lease_out = base.join("lease.json");
    let issued_ns = 1_700_000_000_000_000_000i64;
    let expires_ns = issued_ns + 3_600 * 1_000_000_000;
    let issued_str = issued_ns.to_string();
    let expires_str = expires_ns.to_string();
    let over_ttl_str = (issued_ns + 8 * 24 * 3600 * 1_000_000_000).to_string();
    let eval_ok_str = (issued_ns + 1_000).to_string();
    let eval_exp_str = (expires_ns + 1).to_string();

    let l_sign = srx_bin()
        .args([
            "org",
            "sign-lease",
            "--lease-id",
            "01950000-0000-7000-8000-000000000001",
            "--org-scope",
            "acme",
            "--signer-set-epoch",
            "1",
            "--cost-center",
            "eng-101",
            "--principal-scope",
            "agent:coder",
            "--budget-micro-usd",
            "5000000",
            "--max-request-micro-usd",
            "500000",
            "--issued-ns",
            &issued_str,
            "--expires-ns",
            &expires_str,
            "--allow-local-fallback",
            "--key",
            &k1_arg,
            "--out",
        ])
        .arg(&lease_out)
        .args(["--json"])
        .output()?;
    assert!(
        l_sign.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&l_sign.stderr)
    );
    let l_sign_json: Value = serde_json::from_slice(&l_sign.stdout)?;
    assert_eq!(l_sign_json["kind"], "lease");

    let l_v = srx_bin()
        .args(["org", "verify", "--kind", "lease", "--file"])
        .arg(&lease_out)
        .arg("--roots")
        .arg(&roots_path)
        .args(["--now-ns", &eval_ok_str, "--json"])
        .output()?;
    assert!(
        l_v.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&l_v.stderr)
    );
    let l_v_json: Value = serde_json::from_slice(&l_v.stdout)?;
    assert_eq!(l_v_json["ok"], true);
    assert_eq!(l_v_json["kind"], "lease");
    assert_eq!(l_v_json["signer_set_epoch"], 1);

    // Tampered budget fails closed.
    let mut bad_lease: Value = serde_json::from_slice(&std::fs::read(&lease_out)?)?;
    bad_lease["budget_micro_usd"] = Value::from(9_999_999);
    let bad_lease_path = base.join("lease-bad.json");
    std::fs::write(&bad_lease_path, serde_json::to_vec(&bad_lease)?)?;
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "lease", "--file"])
            .arg(&bad_lease_path)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--now-ns", &eval_ok_str])
            .output()?
            .status
            .success()
    );

    // Expired lease fails closed.
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "lease", "--file"])
            .arg(&lease_out)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--now-ns", &eval_exp_str])
            .output()?
            .status
            .success()
    );

    // TTL > 7 days rejected at sign time.
    assert!(
        !srx_bin()
            .args([
                "org",
                "sign-lease",
                "--org-scope",
                "acme",
                "--signer-set-epoch",
                "1",
                "--principal-scope",
                "agent:coder",
                "--budget-micro-usd",
                "1000",
                "--issued-ns",
                &issued_str,
                "--expires-ns",
                &over_ttl_str,
                "--key",
                &k1_arg,
                "--out",
            ])
            .arg(base.join("lease-long.json"))
            .output()?
            .status
            .success()
    );

    // 6. sign-pricing + verify --kind pricing round-trip, rollback, tamper, and markup rejection.
    let overrides_path = base.join("overrides.json");
    std::fs::write(
        &overrides_path,
        r#"{"gpt-5":{"input_micro_usd_per_mtok":1500000,"output_micro_usd_per_mtok":3000000},"claude-sonnet-4":{"input_micro_usd_per_mtok":2500000,"output_micro_usd_per_mtok":12000000}}"#,
    )?;
    let pricing_out = base.join("pricing.json");
    let p_sign = srx_bin()
        .args([
            "org",
            "sign-pricing",
            "--org-scope",
            "acme",
            "--signer-set-epoch",
            "1",
            "--revision-epoch",
            "4",
            "--issued-ns",
            &issued_str,
            "--expires-ns",
            &expires_str,
            "--overrides-file",
        ])
        .arg(&overrides_path)
        .args(["--key", &k1_arg, "--out"])
        .arg(&pricing_out)
        .args(["--json"])
        .output()?;
    assert!(
        p_sign.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&p_sign.stderr)
    );
    let p_sign_json: Value = serde_json::from_slice(&p_sign.stdout)?;
    assert_eq!(p_sign_json["kind"], "pricing");

    let p_v = srx_bin()
        .args(["org", "verify", "--kind", "pricing", "--file"])
        .arg(&pricing_out)
        .arg("--roots")
        .arg(&roots_path)
        .args(["--min-epoch", "4", "--now-ns", &eval_ok_str, "--json"])
        .output()?;
    assert!(
        p_v.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&p_v.stderr)
    );
    let p_v_json: Value = serde_json::from_slice(&p_v.stdout)?;
    assert_eq!(p_v_json["ok"], true);
    assert_eq!(p_v_json["kind"], "pricing");
    assert_eq!(p_v_json["override_count"], 2);
    assert_eq!(
        p_v_json["pricing_rev_sha256"].as_str().map(str::len),
        Some(64)
    );

    // Revision rollback fails closed.
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "pricing", "--file"])
            .arg(&pricing_out)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--min-epoch", "5", "--now-ns", &eval_ok_str])
            .output()?
            .status
            .success()
    );

    // Tampered price fails closed.
    let mut bad_price: Value = serde_json::from_slice(&std::fs::read(&pricing_out)?)?;
    bad_price["overrides"]["gpt-5"]["input_micro_usd_per_mtok"] = Value::from(1);
    let bad_price_path = base.join("pricing-bad.json");
    std::fs::write(&bad_price_path, serde_json::to_vec(&bad_price)?)?;
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "pricing", "--file"])
            .arg(&bad_price_path)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--min-epoch", "4", "--now-ns", &eval_ok_str])
            .output()?
            .status
            .success()
    );

    // zero_byok_markup: false fails closed.
    let mut markup_bad: Value = serde_json::from_slice(&std::fs::read(&pricing_out)?)?;
    markup_bad["zero_byok_markup"] = Value::from(false);
    let markup_bad_path = base.join("pricing-markup.json");
    std::fs::write(&markup_bad_path, serde_json::to_vec(&markup_bad)?)?;
    assert!(
        !srx_bin()
            .args(["org", "verify", "--kind", "pricing", "--file"])
            .arg(&markup_bad_path)
            .arg("--roots")
            .arg(&roots_path)
            .args(["--min-epoch", "4", "--now-ns", &eval_ok_str])
            .output()?
            .status
            .success()
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn audit_roi_applies_signed_pricing_rate_card_per_model_and_fails_closed() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-audit-roi-pricing-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");
    let change_id = ChangeId([0x92; 16]);

    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        // Row 1: matches "gpt-5" via ext_jcs.finops.model_id (in=10k, out=2k, pruned=4k, cache=5k).
        store.record_compute_receipt(&SwarmComputeReceiptInput {
            receipt_id: Uuid::now_v7(),
            idempotency_key: IdempotencyKey([0x31; 16]),
            leg_id: "gpt5-leg".to_owned(),
            request_digest: Sha256Digest([0x41; 32]),
            change_id,
            class: "llm".to_owned(),
            target_id: "peer-m2".to_owned(),
            target_kind: "MeshPeer".to_owned(),
            platform_os: "macos".to_owned(),
            platform_arch: "aarch64".to_owned(),
            input_digest: Sha256Digest([0x42; 32]),
            output_digest: Some(Sha256Digest([0x43; 32])),
            exit_code: Some(0),
            availability_hold: false,
            duration_ms: 80,
            llm_ms: 80,
            remote_compute_ms: 0,
            queue_ms: 0,
            human_wait_ms: 0,
            local_tool_ms: 0,
            cost_micro_usd: MicroUsd(0),
            ext_jcs: r#"{"finops":{"model_id":"gpt-5","mesh_local_offloaded_input_tokens":10000,"mesh_local_offloaded_output_tokens":2000,"prefix_cache_hit_tokens":5000,"pruned_context_tokens":4000}}"#.to_owned(),
            created_ns: 1_000,
        })?;
        // Row 2: no model_id; falls back to --pricing-model "claude-sonnet-4" (in=100k, out=10k).
        store.record_compute_receipt(&SwarmComputeReceiptInput {
            receipt_id: Uuid::now_v7(),
            idempotency_key: IdempotencyKey([0x32; 16]),
            leg_id: "fallback-leg".to_owned(),
            request_digest: Sha256Digest([0x51; 32]),
            change_id,
            class: "llm".to_owned(),
            target_id: "local-slot".to_owned(),
            target_kind: "Local".to_owned(),
            platform_os: "macos".to_owned(),
            platform_arch: "aarch64".to_owned(),
            input_digest: Sha256Digest([0x52; 32]),
            output_digest: Some(Sha256Digest([0x53; 32])),
            exit_code: Some(0),
            availability_hold: false,
            duration_ms: 90,
            llm_ms: 90,
            remote_compute_ms: 0,
            queue_ms: 0,
            human_wait_ms: 0,
            local_tool_ms: 0,
            cost_micro_usd: MicroUsd(0),
            ext_jcs: r#"{"finops":{"mesh_local_offloaded_input_tokens":100000,"mesh_local_offloaded_output_tokens":10000}}"#.to_owned(),
            created_ns: 2_000,
        })?;
    }

    // Generate org key + quorum roots + signed PricingRateCardV1.
    let key_path = base.join("org-k1.seed");
    let kg_out = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&key_path)
        .arg("--json")
        .output()?;
    assert!(kg_out.status.success());
    let kg_json: Value = serde_json::from_slice(&kg_out.stdout)?;
    let vk_hex = kg_json["verifying_key_hex"]
        .as_str()
        .ok_or("missing verifying_key_hex")?
        .to_owned();
    let roots_path = base.join("org-roots.json");
    std::fs::write(
        &roots_path,
        serde_json::to_vec(&serde_json::json!({
            "schema_ver": 1,
            "roots": {
                "acme": {
                    "signer_set_epoch": 1,
                    "keys": { "k1": vk_hex }
                }
            }
        }))?,
    )?;

    let now_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos() as i64;
    let issued_str = now_ns.saturating_sub(1_000_000_000).to_string();
    let expires_str = now_ns.saturating_add(3_600_000_000_000).to_string();
    let overrides_path = base.join("overrides.json");
    std::fs::write(
        &overrides_path,
        r#"{"gpt-5":{"input_micro_usd_per_mtok":2000000,"output_micro_usd_per_mtok":6000000},"claude-sonnet-4":{"input_micro_usd_per_mtok":3000000,"output_micro_usd_per_mtok":15000000}}"#,
    )?;
    let pricing_path = base.join("pricing.json");
    let k1_arg = format!("k1={}", key_path.display());
    let sign_out = srx_bin()
        .args([
            "org",
            "sign-pricing",
            "--org-scope",
            "acme",
            "--signer-set-epoch",
            "1",
            "--revision-epoch",
            "5",
            "--issued-ns",
            &issued_str,
            "--expires-ns",
            &expires_str,
            "--overrides-file",
        ])
        .arg(&overrides_path)
        .args(["--key", &k1_arg, "--out"])
        .arg(&pricing_path)
        .args(["--json"])
        .output()?;
    assert!(
        sign_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&sign_out.stderr)
    );

    // Optional flat rate card supplies cache_read_savings_micro_usd_per_1k = 1000 (1M / mtok).
    let flat_card = base.join("cache-rate.yaml");
    std::fs::write(&flat_card, "cache_read_savings_micro_usd_per_1k: 1000\n")?;

    let bundle_path = base.join("roi-pricing.dsse.json");
    let roi_out = srx_bin()
        .args(["audit", "roi", "--state-dir"])
        .arg(&state_dir)
        .args(["--pricing-card"])
        .arg(&pricing_path)
        .args(["--pricing-roots"])
        .arg(&roots_path)
        .args([
            "--pricing-model",
            "claude-sonnet-4",
            "--min-pricing-epoch",
            "5",
        ])
        .args(["--rate-card"])
        .arg(&flat_card)
        .args(["--signing-key"])
        .arg(&key_path)
        .args(["--key-id", "k1", "--out"])
        .arg(&bundle_path)
        .args(["--json"])
        .output()?;
    assert!(
        roi_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&roi_out.stderr)
    );

    // Verify expected avoided spend math:
    // Row 1 (gpt-5): in = 10_000 * 2_000_000 / 1_000_000 = 20_000
    //                out = 2_000 * 6_000_000 / 1_000_000 = 12_000
    //                cache = 5_000 * 1_000_000 / 1_000_000 = 5_000
    //                prune = 4_000 * 2_000_000 / 1_000_000 = 8_000
    // Row 2 (claude-sonnet-4 fallback): in = 100_000 * 3_000_000 / 1_000_000 = 300_000
    //                                   out = 10_000 * 15_000_000 / 1_000_000 = 150_000
    // Total API avoided = 20_000 + 12_000 + 5_000 + 300_000 + 150_000 = 487_000
    // Total pruning avoided = 8_000
    // Grand total = 495_000
    let vb_out = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&bundle_path)
        .args(["--verifying-key-hex", &vk_hex, "--json"])
        .output()?;
    assert!(
        vb_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&vb_out.stderr)
    );
    let vb_json: Value = serde_json::from_slice(&vb_out.stdout)?;
    assert_eq!(vb_json["ok"], true);
    assert_eq!(vb_json["total_measured_avoided_micro_usd"], 495_000);
    assert_eq!(vb_json["pricing_card"]["verified"], true);
    assert_eq!(vb_json["pricing_card"]["revision_epoch"], 5);
    assert_eq!(vb_json["pricing_card"]["override_count"], 2);
    let pricing_rev = vb_json["pricing_card"]["pricing_rev_sha256"]
        .as_str()
        .ok_or("missing pricing_rev_sha256")?;
    assert_eq!(pricing_rev.len(), 64);

    // Markdown output includes Pricing Card Rev row.
    let md_out = srx_bin()
        .args(["audit", "verify-bundle"])
        .arg(&bundle_path)
        .args(["--verifying-key-hex", &vk_hex, "--markdown"])
        .output()?;
    assert!(md_out.status.success());
    let md_text = String::from_utf8_lossy(&md_out.stdout);
    assert!(md_text.contains("| Pricing Card Rev |"));
    assert!(md_text.contains(pricing_rev));

    // Without --rate-card, cache savings default to 0 (P-06) and rate_card_sha256 == pricing_rev.
    let no_flat_out = srx_bin()
        .args(["audit", "roi", "--state-dir"])
        .arg(&state_dir)
        .args(["--pricing-card"])
        .arg(&pricing_path)
        .args(["--pricing-roots"])
        .arg(&roots_path)
        .args(["--pricing-model", "claude-sonnet-4", "--json"])
        .output()?;
    assert!(no_flat_out.status.success());
    let no_flat_json: Value = serde_json::from_slice(&no_flat_out.stdout)?;
    assert_eq!(no_flat_json["rate_card_sha256"], pricing_rev);
    assert_eq!(no_flat_json["total_measured_avoided_micro_usd"], 490_000);

    // Negative: missing --pricing-roots fails closed.
    assert!(
        !srx_bin()
            .args(["audit", "roi", "--state-dir"])
            .arg(&state_dir)
            .args(["--pricing-card"])
            .arg(&pricing_path)
            .output()?
            .status
            .success()
    );

    // Negative: --min-pricing-epoch rollback fails closed.
    assert!(
        !srx_bin()
            .args(["audit", "roi", "--state-dir"])
            .arg(&state_dir)
            .args(["--pricing-card"])
            .arg(&pricing_path)
            .args(["--pricing-roots"])
            .arg(&roots_path)
            .args(["--min-pricing-epoch", "6"])
            .output()?
            .status
            .success()
    );

    // Negative: unknown --pricing-model fails closed.
    assert!(
        !srx_bin()
            .args(["audit", "roi", "--state-dir"])
            .arg(&state_dir)
            .args(["--pricing-card"])
            .arg(&pricing_path)
            .args(["--pricing-roots"])
            .arg(&roots_path)
            .args(["--pricing-model", "unknown-model"])
            .output()?
            .status
            .success()
    );

    // Negative: tampered price fails closed.
    let mut bad: Value = serde_json::from_slice(&std::fs::read(&pricing_path)?)?;
    bad["overrides"]["gpt-5"]["input_micro_usd_per_mtok"] = Value::from(1);
    let bad_path = base.join("pricing-tampered.json");
    std::fs::write(&bad_path, serde_json::to_vec(&bad)?)?;
    assert!(
        !srx_bin()
            .args(["audit", "roi", "--state-dir"])
            .arg(&state_dir)
            .args(["--pricing-card"])
            .arg(&bad_path)
            .args(["--pricing-roots"])
            .arg(&roots_path)
            .output()?
            .status
            .success()
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn policy_import_verifies_v2_quorum_v1_signed_preserves_freeze_and_fails_closed() -> TestResult {
    use srx_store::{KernelStore, OrgPolicyStateRow};

    let base = std::env::temp_dir().join(format!("srx-policy-import-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;

    // Generate 2 org quorum keys (k1, k2) and pinned roots.
    let k1_seed = base.join("k1.seed");
    let k2_seed = base.join("k2.seed");
    let kg1 = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&k1_seed)
        .arg("--json")
        .output()?;
    let kg2 = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&k2_seed)
        .arg("--json")
        .output()?;
    assert!(kg1.status.success() && kg2.status.success());
    let vk1 = serde_json::from_slice::<Value>(&kg1.stdout)?["verifying_key_hex"]
        .as_str()
        .ok_or("missing vk1")?
        .to_owned();
    let vk2 = serde_json::from_slice::<Value>(&kg2.stdout)?["verifying_key_hex"]
        .as_str()
        .ok_or("missing vk2")?
        .to_owned();
    let roots_path = base.join("roots.json");
    std::fs::write(
        &roots_path,
        serde_json::to_vec(&serde_json::json!({
            "schema_ver": 1,
            "roots": {
                "acme": {
                    "signer_set_epoch": 1,
                    "keys": { "k1": vk1, "k2": vk2 }
                }
            }
        }))?,
    )?;

    let cedar_path = base.join("forbid.cedar");
    let cedar_src = "@id(\"org-forbid-force-push\")\nforbid (principal, action == Srx::Action::\"ForcePush\", resource) when { principal is Srx::Agent };\n";
    std::fs::write(&cedar_path, cedar_src)?;
    let permit_path = base.join("permit.cedar");
    std::fs::write(
        &permit_path,
        "@id(\"org-bad-permit\")\npermit (principal, action == Srx::Action::\"ForcePush\", resource);\n",
    )?;

    let now_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos() as i64;
    let future_ns = now_ns.saturating_add(3_600_000_000_000).to_string();
    let past_ns = now_ns.saturating_sub(1_000_000_000).to_string();
    let k1_arg = format!("k1={}", k1_seed.display());
    let k2_arg = format!("k2={}", k2_seed.display());

    let sign_reload = |epoch: &str,
                       not_after: &str,
                       cedar: &std::path::Path,
                       out: &std::path::Path|
     -> TestResult {
        let status = srx_bin()
            .args([
                "org",
                "sign-reload",
                "--org-scope",
                "acme",
                "--signer-set-epoch",
                "1",
                "--policy-epoch",
                epoch,
                "--not-after-ns",
                not_after,
                "--max-wall-ns",
                "3600000000000",
                "--cedar-file",
            ])
            .arg(cedar)
            .args(["--key", &k1_arg, "--key", &k2_arg, "--out"])
            .arg(out)
            .output()?;
        assert!(
            status.status.success(),
            "sign-reload failed: {}",
            String::from_utf8_lossy(&status.stderr)
        );
        Ok(())
    };

    // 1. Mode A: OrgMdm v2 offline import with --check-smt.
    let v2_ep3 = base.join("reload-ep3.json");
    sign_reload("3", &future_ns, &cedar_path, &v2_ep3)?;
    let imp3 = srx_bin()
        .args(["policy", "import", "--bundle"])
        .arg(&v2_ep3)
        .arg("--roots")
        .arg(&roots_path)
        .args(["--state-dir"])
        .arg(&state_dir)
        .args(["--check-smt", "--json"])
        .output()?;
    assert!(
        imp3.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&imp3.stderr)
    );
    let imp3_json: Value = serde_json::from_slice(&imp3.stdout)?;
    assert_eq!(imp3_json["ok"], true);
    assert_eq!(imp3_json["mode"], "org-mdm-v2");
    assert_eq!(imp3_json["applied"], "offline");
    assert_eq!(imp3_json["policy_epoch"], 3);
    assert_eq!(imp3_json["smt2_sha256"].as_str().map(str::len), Some(64));

    let overlays_disk: Value =
        serde_json::from_slice(&std::fs::read(state_dir.join("org-overlays.json"))?)?;
    assert_eq!(overlays_disk["schema_ver"], 1);
    assert_eq!(overlays_disk["overlays"]["acme"], cedar_src);

    let st_out = srx_bin()
        .args(["org", "status", "--state-dir"])
        .arg(&state_dir)
        .arg("--json")
        .output()?;
    assert!(st_out.status.success());
    let st_json: Value = serde_json::from_slice(&st_out.stdout)?;
    assert_eq!(st_json["states"][0]["policy_epoch"], 3);

    // 2. Rollback fails closed.
    let v2_ep2 = base.join("reload-ep2.json");
    sign_reload("2", &future_ns, &cedar_path, &v2_ep2)?;
    assert!(
        !srx_bin()
            .args(["policy", "import", "--bundle"])
            .arg(&v2_ep2)
            .arg("--roots")
            .arg(&roots_path)
            .arg("--state-dir")
            .arg(&state_dir)
            .output()?
            .status
            .success()
    );

    // 3. Sticky freeze survives higher-epoch import.
    {
        let store = KernelStore::open(&state_dir.join("srx-kernel.db"))?;
        let cur = store
            .get_org_policy_state("acme")?
            .ok_or("missing acme org_policy_state")?;
        store.upsert_org_policy_state(&OrgPolicyStateRow {
            freeze_active: true,
            freeze_epoch: 4,
            ..cur
        })?;
    }
    let v2_ep5 = base.join("reload-ep5.json");
    sign_reload("5", &future_ns, &cedar_path, &v2_ep5)?;
    let imp5 = srx_bin()
        .args(["policy", "import", "--bundle"])
        .arg(&v2_ep5)
        .arg("--roots")
        .arg(&roots_path)
        .arg("--state-dir")
        .arg(&state_dir)
        .arg("--json")
        .output()?;
    assert!(imp5.status.success());
    let imp5_json: Value = serde_json::from_slice(&imp5.stdout)?;
    assert_eq!(imp5_json["policy_epoch"], 5);
    assert_eq!(imp5_json["freeze_active"], true);
    assert_eq!(imp5_json["freeze_epoch"], 4);

    // 4. Expired bundle and permit overlay fail closed.
    let v2_expired = base.join("reload-expired.json");
    sign_reload("6", &past_ns, &cedar_path, &v2_expired)?;
    assert!(
        !srx_bin()
            .args(["policy", "import", "--bundle"])
            .arg(&v2_expired)
            .arg("--roots")
            .arg(&roots_path)
            .arg("--state-dir")
            .arg(&state_dir)
            .output()?
            .status
            .success()
    );
    let load_sk =
        |path: &std::path::Path| -> Result<ed25519_dalek::SigningKey, Box<dyn std::error::Error>> {
            let hex = std::fs::read_to_string(path)?;
            let hex = hex.trim();
            let mut seed = [0u8; 32];
            for (i, b) in seed.iter_mut().enumerate() {
                *b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)?;
            }
            Ok(ed25519_dalek::SigningKey::from_bytes(&seed))
        };
    let mut permit_env: srx_proto::OrgMdmEnvelopeV2 =
        serde_json::from_slice(&std::fs::read(&v2_ep5)?)?;
    permit_env.policy_epoch = 6;
    permit_env.cedar_payload = std::fs::read_to_string(&permit_path)?;
    permit_env.signatures = vec![
        srx_policy::sign_org_mdm_v2(&permit_env, "k1", &load_sk(&k1_seed)?),
        srx_policy::sign_org_mdm_v2(&permit_env, "k2", &load_sk(&k2_seed)?),
    ];
    let v2_permit = base.join("reload-permit.json");
    std::fs::write(&v2_permit, serde_json::to_vec(&permit_env)?)?;
    assert!(
        !srx_bin()
            .args(["policy", "import", "--bundle"])
            .arg(&v2_permit)
            .arg("--roots")
            .arg(&roots_path)
            .arg("--state-dir")
            .arg(&state_dir)
            .output()?
            .status
            .success()
    );
    assert!(
        !srx_bin()
            .args(["policy", "import", "--bundle"])
            .arg(&v2_permit)
            .arg("--roots")
            .arg(&roots_path)
            .arg("--state-dir")
            .arg(&state_dir)
            .arg("--check-smt")
            .output()?
            .status
            .success()
    );

    // 5. Symlinked org-overlays.json destination fails closed on Unix.
    #[cfg(unix)]
    {
        let sym_state = base.join("sym-state");
        std::fs::create_dir_all(&sym_state)?;
        let target = base.join("outside.json");
        std::fs::write(&target, "{}")?;
        std::os::unix::fs::symlink(&target, sym_state.join("org-overlays.json"))?;
        assert!(
            !srx_bin()
                .args(["policy", "import", "--bundle"])
                .arg(&v2_ep5)
                .arg("--roots")
                .arg(&roots_path)
                .arg("--state-dir")
                .arg(&sym_state)
                .output()?
                .status
                .success()
        );
    }

    // 6. Mode B: signed OrgMdm v1 policy import (exact byte preservation + negatives).
    let v1_path = base.join("org-mdm.json");
    let v1_bytes = b"{\n  \"autonomy\": \"Manual\",\n  \"sandbox\": \"Tier1MicroVm\",\n  \"egress\": \"AirgapLocal\"\n}\n";
    std::fs::write(&v1_path, v1_bytes)?;
    let v1_sig = base.join("org-mdm.sig");
    let s1 = srx_bin()
        .args(["policy", "sign", "--org-mdm"])
        .arg(&v1_path)
        .args(["--signing-key"])
        .arg(&k1_seed)
        .args(["--out"])
        .arg(&v1_sig)
        .output()?;
    assert!(s1.status.success());

    let v1_state = base.join("v1-state");
    let imp_v1 = srx_bin()
        .args(["policy", "import", "--org-mdm"])
        .arg(&v1_path)
        .args(["--org-mdm-sig"])
        .arg(&v1_sig)
        .args(["--verifying-key-hex", &vk1, "--state-dir"])
        .arg(&v1_state)
        .arg("--json")
        .output()?;
    assert!(
        imp_v1.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&imp_v1.stderr)
    );
    let imp_v1_json: Value = serde_json::from_slice(&imp_v1.stdout)?;
    assert_eq!(imp_v1_json["ok"], true);
    assert_eq!(imp_v1_json["mode"], "org-mdm-v1");
    assert_eq!(imp_v1_json["signature_verified"], true);
    assert_eq!(std::fs::read(v1_state.join("org-mdm.json"))?, v1_bytes);
    assert_eq!(
        std::fs::read(v1_state.join("org-mdm.sig"))?,
        std::fs::read(&v1_sig)?
    );

    // Wrong verifying key fails closed.
    assert!(
        !srx_bin()
            .args(["policy", "import", "--org-mdm"])
            .arg(&v1_path)
            .args(["--org-mdm-sig"])
            .arg(&v1_sig)
            .args(["--verifying-key-hex", &vk2, "--state-dir"])
            .arg(&v1_state)
            .output()?
            .status
            .success()
    );
    // Missing --org-mdm-sig fails closed.
    assert!(
        !srx_bin()
            .args(["policy", "import", "--org-mdm"])
            .arg(&v1_path)
            .args(["--verifying-key-hex", &vk1, "--state-dir"])
            .arg(&v1_state)
            .output()?
            .status
            .success()
    );
    // Mixing --bundle and --org-mdm fails closed.
    assert!(
        !srx_bin()
            .args(["policy", "import", "--bundle"])
            .arg(&v2_ep5)
            .args(["--roots"])
            .arg(&roots_path)
            .args(["--org-mdm"])
            .arg(&v1_path)
            .args(["--state-dir"])
            .arg(&v1_state)
            .output()?
            .status
            .success()
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn audit_roi_counts_srxd_engine_local_offload_receipts() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-audit-roi-engine-{}", Uuid::now_v7()));
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;
    let db_path = state_dir.join("srx-audit.db");

    // Generate org key + roots + signed PricingRateCardV1 matching the receipt's pricing_rev.
    let key_path = base.join("org-k1.seed");
    let kg_out = srx_bin()
        .args(["policy", "keygen", "--out"])
        .arg(&key_path)
        .arg("--json")
        .output()?;
    assert!(kg_out.status.success());
    let vk_hex = serde_json::from_slice::<Value>(&kg_out.stdout)?["verifying_key_hex"]
        .as_str()
        .ok_or("missing verifying_key_hex")?
        .to_owned();
    let roots_path = base.join("org-roots.json");
    std::fs::write(
        &roots_path,
        serde_json::to_vec(&serde_json::json!({
            "schema_ver": 1,
            "roots": {
                "acme": {
                    "signer_set_epoch": 1,
                    "keys": { "k1": vk_hex }
                }
            }
        }))?,
    )?;
    let now_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos() as i64;
    let issued_str = now_ns.saturating_sub(1_000_000_000).to_string();
    let expires_str = now_ns.saturating_add(3_600_000_000_000).to_string();
    let overrides_path = base.join("overrides.json");
    std::fs::write(
        &overrides_path,
        r#"{"gpt-5":{"input_micro_usd_per_mtok":2000000,"output_micro_usd_per_mtok":6000000}}"#,
    )?;
    let pricing_path = base.join("pricing.json");
    let k1_arg = format!("k1={}", key_path.display());
    let s_out = srx_bin()
        .args([
            "org",
            "sign-pricing",
            "--org-scope",
            "acme",
            "--signer-set-epoch",
            "1",
            "--revision-epoch",
            "1",
            "--issued-ns",
            &issued_str,
            "--expires-ns",
            &expires_str,
            "--overrides-file",
        ])
        .arg(&overrides_path)
        .args(["--key", &k1_arg, "--out"])
        .arg(&pricing_path)
        .output()?;
    assert!(s_out.status.success());
    let pricing_rev = serde_json::from_slice::<Value>(
        &srx_bin()
            .args(["org", "verify", "--kind", "pricing", "--file"])
            .arg(&pricing_path)
            .arg("--roots")
            .arg(&roots_path)
            .arg("--json")
            .output()?
            .stdout,
    )?["pricing_rev_sha256"]
        .as_str()
        .ok_or("missing pricing_rev_sha256")?
        .to_owned();

    // Append an srx-llm serve / srxd-shaped ComputeReceiptRow (target_kind = "engine", cost = 0).
    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        let att_sha = "b".repeat(64);
        let ext_jcs = serde_json::json!({
            "srx_finops_v1": {
                "schema_ver": 1,
                "bucket": "llm",
                "estimated": false,
                "cost_center": "eng-101",
                "pricing_rev": pricing_rev,
                "route_attestation_sha256": att_sha,
                "spend_lease_id": "01900000-0000-7000-8000-000000000001",
                "traceparent": "00-11000000000000000000000000000000-2200000000000000-00",
            },
            "finops": {
                "model_id": "gpt-5",
                "mesh_local_offloaded_input_tokens": 10_000,
                "mesh_local_offloaded_output_tokens": 2_000,
                "prefix_cache_hit_tokens": 5_000,
            }
        })
        .to_string();
        store.append_compute_receipt(&srx_store::ComputeReceiptRow {
            receipt_id: [0x71; 16],
            idempotency_key: [0x72; 16],
            request_digest: [0x73; 32],
            change_id: [0x74; 16],
            target_id: "quick".to_owned(),
            input_digest: [0x75; 32],
            duration_ms: 42,
            llm_ms: 40,
            cost_micro_usd: 0,
            ext_jcs,
            created_ns: 1_000,
        })?;
    }

    let roi_out = srx_bin()
        .args(["audit", "roi", "--state-dir"])
        .arg(&state_dir)
        .args(["--pricing-card"])
        .arg(&pricing_path)
        .args(["--pricing-roots"])
        .arg(&roots_path)
        .args(["--cost-center", "eng-101", "--json"])
        .output()?;
    assert!(
        roi_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&roi_out.stderr)
    );
    let roi_json: Value = serde_json::from_slice(&roi_out.stdout)?;
    assert_eq!(roi_json["local_mesh_turns"], 1);
    assert_eq!(roi_json["seam04_finops"]["tagged_rows"], 1);
    assert_eq!(roi_json["seam04_finops"]["traceparent_rows"], 1);
    assert_eq!(roi_json["seam04_finops"]["route_attested_rows"], 1);
    // in: 10_000 * 2_000_000 / 1_000_000 = 20_000
    // out: 2_000 * 6_000_000 / 1_000_000 = 12_000
    assert_eq!(roi_json["total_measured_avoided_micro_usd"], 32_000);

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}
