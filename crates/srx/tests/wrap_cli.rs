#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI integration tests for `srx wrap` (secret scrubbing, receipts, exit propagation, fail-closed checks).

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");
static SEQ: AtomicU64 = AtomicU64::new(0);

const SENTINEL_OPENAI: &str = "sk-proj-SharbhWrapSentinelSecret111111";
const SENTINEL_ANTHROPIC: &str = "sk-ant-SharbhWrapSentinelSecret222222";

fn temp_dir(tag: &str) -> PathBuf {
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-wrap-cli-{tag}-{}-{seq}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn wrap_help_documents_flags_and_command_separator() {
    let out = Command::new(SRX_BIN)
        .args(["wrap", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx wrap --help failed: {e}"));
    assert!(
        out.status.success(),
        "wrap --help failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let help = String::from_utf8_lossy(&out.stdout);
    for flag in [
        "--workdir",
        "--allow-net",
        "--strict-airgap",
        "--allow-env",
        "--dry-run",
        "--json",
        "--receipt",
        "COMMAND",
    ] {
        assert!(help.contains(flag), "wrap --help missing {flag}:\n{help}");
    }
}

#[test]
fn wrap_dry_run_json_reports_scrubbed_names_without_leaking_values() {
    let dir = temp_dir("dry-run");
    let out = Command::new(SRX_BIN)
        .env("OPENAI_API_KEY", SENTINEL_OPENAI)
        .env("ANTHROPIC_API_KEY", SENTINEL_ANTHROPIC)
        .args(["wrap", "--workdir"])
        .arg(&dir)
        .args(["--dry-run", "--json", "--", "srx", "--version"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx wrap --dry-run failed: {e}"));

    assert!(
        out.status.success(),
        "wrap --dry-run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    for secret in [SENTINEL_OPENAI, SENTINEL_ANTHROPIC] {
        assert!(!stdout.contains(secret), "secret leaked in stdout");
        assert!(!stderr.contains(secret), "secret leaked in stderr");
    }

    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("invalid JSON output: {e}\n{stdout}"));
    assert_eq!(parsed["schema"], "sharbh.wrap-receipt/v1");
    assert_eq!(parsed["mode"], "dry_run");
    let scrubbed = parsed["scrubbed_secret_env_keys"]
        .as_array()
        .unwrap_or_else(|| panic!("missing scrubbed_secret_env_keys array"));
    let forwarded = parsed["forwarded_env_keys"]
        .as_array()
        .unwrap_or_else(|| panic!("missing forwarded_env_keys array"));
    for key in ["OPENAI_API_KEY", "ANTHROPIC_API_KEY"] {
        assert!(
            scrubbed.iter().any(|v| v.as_str() == Some(key)),
            "expected {key} in scrubbed_secret_env_keys: {scrubbed:?}"
        );
        assert!(
            !forwarded.iter().any(|v| v.as_str() == Some(key)),
            "unexpected {key} in forwarded_env_keys: {forwarded:?}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn wrap_live_strips_ambient_provider_keys_and_writes_receipt() {
    let dir = temp_dir("live");
    let receipt_path = dir.join("wrap-receipt.json");
    let out = Command::new(SRX_BIN)
        .env("OPENAI_API_KEY", SENTINEL_OPENAI)
        .env("ANTHROPIC_API_KEY", SENTINEL_ANTHROPIC)
        .args(["wrap", "--workdir"])
        .arg(&dir)
        .args(["--quiet", "--receipt"])
        .arg(&receipt_path)
        .args(["--", SRX_BIN, "scan", "--path"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx wrap live failed: {e}"));

    assert!(
        out.status.success(),
        "wrap live failed (status={}): stderr={}\nstdout={}",
        out.status,
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout),
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let receipt_raw =
        fs::read_to_string(&receipt_path).unwrap_or_else(|e| panic!("read receipt failed: {e}"));

    for secret in [SENTINEL_OPENAI, SENTINEL_ANTHROPIC] {
        assert!(!stdout.contains(secret), "secret leaked in child stdout");
        assert!(!stderr.contains(secret), "secret leaked in stderr");
        assert!(
            !receipt_raw.contains(secret),
            "secret leaked in receipt file"
        );
    }

    let scan: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("invalid child scan JSON: {e}\n{stdout}"));
    let findings = scan["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("missing findings array in child scan"));
    assert!(
        !findings
            .iter()
            .any(|f| f["rule_id"].as_str() == Some("SRX-SCAN-ENV-001")),
        "confined child still saw ambient provider keys: {findings:?}"
    );
    assert!(
        !findings
            .iter()
            .any(|f| f["rule_id"].as_str() == Some("SRX-SCAN-CREDS-001")),
        "confined child still saw ambient home credentials: {findings:?}"
    );

    let receipt: serde_json::Value = serde_json::from_str(&receipt_raw)
        .unwrap_or_else(|e| panic!("invalid receipt JSON: {e}\n{receipt_raw}"));
    assert_eq!(receipt["schema"], "sharbh.wrap-receipt/v1");
    assert_eq!(receipt["mode"], "executed");
    assert_eq!(receipt["exit_code"], 0);
    let scrubbed = receipt["scrubbed_secret_env_keys"]
        .as_array()
        .unwrap_or_else(|| panic!("missing scrubbed_secret_env_keys"));
    for key in ["OPENAI_API_KEY", "ANTHROPIC_API_KEY"] {
        assert!(
            scrubbed.iter().any(|v| v.as_str() == Some(key)),
            "expected {key} in receipt scrubbed_secret_env_keys: {scrubbed:?}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn wrap_propagates_nonzero_exit_code() {
    let dir = temp_dir("exit-code");
    let missing = dir.join("does-not-exist");
    let direct = Command::new(SRX_BIN)
        .args(["scan", "--path"])
        .arg(&missing)
        .output()
        .unwrap_or_else(|e| panic!("spawn direct scan failed: {e}"));
    assert!(!direct.status.success());

    let wrapped = Command::new(SRX_BIN)
        .args(["wrap", "--workdir"])
        .arg(&dir)
        .args(["--quiet", "--", SRX_BIN, "scan", "--path"])
        .arg(&missing)
        .output()
        .unwrap_or_else(|e| panic!("spawn wrapped scan failed: {e}"));
    assert!(!wrapped.status.success());
    assert_eq!(wrapped.status.code(), direct.status.code());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn wrap_rejects_symlink_workdir_and_blocked_allow_env() {
    let dir = temp_dir("reject");
    let blocked = Command::new(SRX_BIN)
        .args(["wrap", "--workdir"])
        .arg(&dir)
        .args([
            "--allow-env",
            "OPENAI_API_KEY",
            "--dry-run",
            "--",
            "echo",
            "x",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn blocked allow-env failed: {e}"));
    assert!(
        !blocked.status.success(),
        "--allow-env OPENAI_API_KEY must fail closed"
    );

    #[cfg(unix)]
    {
        let link = dir.join("workdir-link");
        let target = dir.join("real-workdir");
        fs::create_dir_all(&target).unwrap_or_else(|e| panic!("mkdir target failed: {e}"));
        std::os::unix::fs::symlink(&target, &link)
            .unwrap_or_else(|e| panic!("symlink failed: {e}"));
        let symlink_out = Command::new(SRX_BIN)
            .args(["wrap", "--workdir"])
            .arg(&link)
            .args(["--dry-run", "--", "echo", "x"])
            .output()
            .unwrap_or_else(|e| panic!("spawn symlink workdir failed: {e}"));
        assert!(
            !symlink_out.status.success(),
            "symlinked --workdir must fail closed"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}
