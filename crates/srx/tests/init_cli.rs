#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI integration tests for `srx init` (fail-closed baseline generation, scan integration, symlink guards).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");
static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-init-cli-{tag}-{}-{seq}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn init_help_documents_flags() {
    let out = Command::new(SRX_BIN)
        .args(["init", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx init --help failed: {e}"));
    assert!(
        out.status.success(),
        "init --help failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let help = String::from_utf8_lossy(&out.stdout);
    for flag in ["--path", "--profile", "--force", "--dry-run", "--json"] {
        assert!(help.contains(flag), "init --help missing {flag}:\n{help}");
    }
}

#[test]
fn init_dry_run_validates_without_writing_files() {
    let dir = temp_dir("dry-run");
    let out = Command::new(SRX_BIN)
        .args(["init", "--path"])
        .arg(&dir)
        .args(["--dry-run", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx init --dry-run failed: {e}"));
    assert!(
        out.status.success(),
        "init --dry-run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("invalid JSON receipt: {e}"));
    assert_eq!(parsed["schema"], "sharbh.init-receipt/v1");
    assert_eq!(parsed["mode"], "dry_run");
    assert_eq!(parsed["profile"], "standard");
    assert!(
        !dir.join(".srx").exists(),
        "--dry-run must not create .srx/"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn init_writes_valid_baseline_and_clears_scan_policy_finding() {
    let dir = temp_dir("scan-clear");

    let before = Command::new(SRX_BIN)
        .args(["scan", "--path"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn scan before init failed: {e}"));
    assert!(before.status.success());
    let before_json: serde_json::Value = serde_json::from_slice(&before.stdout)
        .unwrap_or_else(|e| panic!("invalid scan JSON before init: {e}"));
    let before_ids: BTreeSet<&str> = before_json["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("missing findings array"))
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    assert!(
        before_ids.contains("SRX-SCAN-POLICY-001"),
        "expected SRX-SCAN-POLICY-001 before init: {before_ids:?}"
    );

    let init_out = Command::new(SRX_BIN)
        .args(["init", "--path"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx init failed: {e}"));
    assert!(
        init_out.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&init_out.stderr)
    );
    let receipt: serde_json::Value = serde_json::from_slice(&init_out.stdout)
        .unwrap_or_else(|e| panic!("invalid init JSON: {e}"));
    assert_eq!(receipt["schema"], "sharbh.init-receipt/v1");
    assert_eq!(receipt["mode"], "written");
    assert_eq!(
        receipt["policy_rules"].as_array().map(Vec::len),
        Some(4),
        "expected 4 standard forbid rules: {receipt}"
    );
    assert!(dir.join(".srx/policy.cedar").is_file());
    assert!(dir.join(".srx/config.toml").is_file());

    let after = Command::new(SRX_BIN)
        .args(["scan", "--path"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn scan after init failed: {e}"));
    assert!(after.status.success());
    let after_json: serde_json::Value = serde_json::from_slice(&after.stdout)
        .unwrap_or_else(|e| panic!("invalid scan JSON after init: {e}"));
    let after_ids: BTreeSet<&str> = after_json["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("missing findings array"))
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    assert!(
        !after_ids.contains("SRX-SCAN-POLICY-001"),
        "expected SRX-SCAN-POLICY-001 cleared after init: {after_ids:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn init_refuses_overwrite_without_force_and_allows_strict_with_force() {
    let dir = temp_dir("overwrite");

    let first = Command::new(SRX_BIN)
        .args(["init", "--path"])
        .arg(&dir)
        .output()
        .unwrap_or_else(|e| panic!("first init failed: {e}"));
    assert!(first.status.success());

    let second = Command::new(SRX_BIN)
        .args(["init", "--path"])
        .arg(&dir)
        .output()
        .unwrap_or_else(|e| panic!("second init spawn failed: {e}"));
    assert!(
        !second.status.success(),
        "second init without --force must fail closed"
    );

    let strict = Command::new(SRX_BIN)
        .args(["init", "--path"])
        .arg(&dir)
        .args(["--profile", "strict", "--force", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("strict init failed: {e}"));
    assert!(
        strict.status.success(),
        "strict --force init failed: {}",
        String::from_utf8_lossy(&strict.stderr)
    );
    let receipt: serde_json::Value = serde_json::from_slice(&strict.stdout)
        .unwrap_or_else(|e| panic!("invalid strict init JSON: {e}"));
    assert_eq!(receipt["profile"], "strict");
    let rules = receipt["policy_rules"]
        .as_array()
        .unwrap_or_else(|| panic!("missing policy_rules"));
    assert_eq!(rules.len(), 5);
    assert!(
        rules
            .iter()
            .any(|v| v.as_str() == Some("ws-strict-forbid-egress-non-human")),
        "missing strict rule in {rules:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn init_rejects_symlink_workspace_and_symlink_policy() {
    let dir = temp_dir("symlink");
    let real_ws = dir.join("real");
    let link_ws = dir.join("link");
    fs::create_dir_all(&real_ws).unwrap_or_else(|e| panic!("mkdir real failed: {e}"));
    std::os::unix::fs::symlink(&real_ws, &link_ws)
        .unwrap_or_else(|e| panic!("symlink workspace failed: {e}"));

    let ws_out = Command::new(SRX_BIN)
        .args(["init", "--path"])
        .arg(&link_ws)
        .output()
        .unwrap_or_else(|e| panic!("spawn symlink ws init failed: {e}"));
    assert!(
        !ws_out.status.success(),
        "symlinked --path must fail closed"
    );

    let srx_dir = real_ws.join(".srx");
    fs::create_dir_all(&srx_dir).unwrap_or_else(|e| panic!("mkdir .srx failed: {e}"));
    let target_file = dir.join("outside.cedar");
    fs::write(&target_file, "// outside\n").unwrap_or_else(|e| panic!("write outside failed: {e}"));
    std::os::unix::fs::symlink(&target_file, srx_dir.join("policy.cedar"))
        .unwrap_or_else(|e| panic!("symlink policy failed: {e}"));

    let pol_out = Command::new(SRX_BIN)
        .args(["init", "--path"])
        .arg(&real_ws)
        .arg("--force")
        .output()
        .unwrap_or_else(|e| panic!("spawn symlink policy init failed: {e}"));
    assert!(
        !pol_out.status.success(),
        "symlinked .srx/policy.cedar must fail closed even with --force"
    );

    let _ = fs::remove_dir_all(&dir);
}
