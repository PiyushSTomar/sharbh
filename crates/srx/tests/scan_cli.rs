#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI integration tests for `srx scan` (text, JSON, SARIF, strict, zero secret leakage).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");
static SEQ: AtomicU64 = AtomicU64::new(0);

const PROVIDER_KEYS: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "OPENAI_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "DEEPSEEK_API_KEY",
    "OPENROUTER_API_KEY",
    "MISTRAL_API_KEY",
    "GROQ_API_KEY",
    "XAI_API_KEY",
    "COHERE_API_KEY",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "GITHUB_TOKEN",
    "GH_TOKEN",
    "HF_TOKEN",
    "HUGGINGFACE_HUB_TOKEN",
];

fn temp_dir(tag: &str) -> PathBuf {
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-scan-cli-{tag}-{}-{seq}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn scan_help_documents_flags() {
    let out = Command::new(SRX_BIN)
        .args(["scan", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx scan --help failed: {e}"));
    assert!(
        out.status.success(),
        "scan --help failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let help = String::from_utf8_lossy(&out.stdout);
    for flag in ["--path", "--json", "--sarif", "--markdown", "--strict"] {
        assert!(help.contains(flag), "scan --help missing {flag}:\n{help}");
    }
}

#[test]
fn scan_dirty_workspace_json_strict_sarif_and_zero_secret_leak() {
    let dir = temp_dir("dirty");
    let env_sentinel = "SRX_TEST_ENV_SECRET_XYZ_111";
    let dotenv_sentinel = "SRX_TEST_DOTENV_SECRET_XYZ_222";
    let mcp_sentinel = "SRX_TEST_MCP_SECRET_XYZ_333";

    fs::write(
        dir.join(".env"),
        format!("OPENAI_API_KEY={dotenv_sentinel}\n"),
    )
    .unwrap_or_else(|e| panic!("write .env failed: {e}"));
    fs::write(
        dir.join(".mcp.json"),
        format!(
            r#"{{"mcpServers":{{"srv":{{"command":"npx","env":{{"ANTHROPIC_API_KEY":"{mcp_sentinel}"}}}}}}}}"#
        ),
    )
    .unwrap_or_else(|e| panic!("write .mcp.json failed: {e}"));

    let mut cmd = Command::new(SRX_BIN);
    for key in PROVIDER_KEYS {
        cmd.env_remove(key);
    }
    let out = cmd
        .env("OPENAI_API_KEY", env_sentinel)
        .args(["scan", "--path"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx scan --json failed: {e}"));
    assert!(
        out.status.success(),
        "scan --json should exit 0 without --strict: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    for secret in [env_sentinel, dotenv_sentinel, mcp_sentinel] {
        assert!(!stdout.contains(secret), "secret leaked in stdout");
        assert!(!stderr.contains(secret), "secret leaked in stderr");
    }

    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("invalid JSON output: {e}\n{stdout}"));
    assert_eq!(parsed["schema"], "sharbh.exposure-scan/v1");
    let ids: BTreeSet<&str> = parsed["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("missing findings array"))
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    for expected in [
        "SRX-SCAN-ENV-001",
        "SRX-SCAN-REPO-001",
        "SRX-SCAN-MCP-001",
        "SRX-SCAN-MCP-002",
        "SRX-SCAN-POLICY-001",
    ] {
        assert!(ids.contains(expected), "missing rule {expected}: {ids:?}");
    }

    let strict_out = Command::new(SRX_BIN)
        .env("OPENAI_API_KEY", env_sentinel)
        .args(["scan", "--path"])
        .arg(&dir)
        .arg("--strict")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx scan --strict failed: {e}"));
    assert!(
        !strict_out.status.success(),
        "scan --strict must fail on critical/high exposures"
    );

    let sarif_out = Command::new(SRX_BIN)
        .env("OPENAI_API_KEY", env_sentinel)
        .args(["scan", "--path"])
        .arg(&dir)
        .arg("--sarif")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx scan --sarif failed: {e}"));
    assert!(sarif_out.status.success());
    let sarif_stdout = String::from_utf8_lossy(&sarif_out.stdout);
    let sarif: serde_json::Value = serde_json::from_str(&sarif_stdout)
        .unwrap_or_else(|e| panic!("invalid SARIF JSON: {e}\n{sarif_stdout}"));
    assert_eq!(sarif["version"], "2.1.0");
    assert!(sarif["runs"][0]["results"].as_array().is_some());
    for secret in [env_sentinel, dotenv_sentinel, mcp_sentinel] {
        assert!(!sarif_stdout.contains(secret), "secret leaked in SARIF");
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn scan_clean_workspace_reports_no_repo_or_env_exposures() {
    let dir = temp_dir("clean");
    let srx_dir = dir.join(".srx");
    fs::create_dir_all(&srx_dir).unwrap_or_else(|e| panic!("mkdir .srx failed: {e}"));
    fs::write(
        srx_dir.join("policy.cedar"),
        "permit(principal, action, resource);\n",
    )
    .unwrap_or_else(|e| panic!("write policy failed: {e}"));

    let mut cmd = Command::new(SRX_BIN);
    for key in PROVIDER_KEYS {
        cmd.env_remove(key);
    }
    let out = cmd
        .args(["scan", "--path"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx scan clean failed: {e}"));
    assert!(
        out.status.success(),
        "clean scan failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("invalid JSON: {e}"));
    let ids: BTreeSet<&str> = parsed["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("missing findings array"))
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    for forbidden in [
        "SRX-SCAN-ENV-001",
        "SRX-SCAN-REPO-001",
        "SRX-SCAN-MCP-001",
        "SRX-SCAN-MCP-002",
        "SRX-SCAN-POLICY-001",
    ] {
        assert!(
            !ids.contains(forbidden),
            "unexpected rule {forbidden}: {ids:?}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn scan_markdown_emits_sanitized_summary_and_rejects_conflicting_flags() {
    let dir = temp_dir("markdown");
    let env_sentinel = "SRX_TEST_MD_ENV_SECRET_555";

    let mut cmd = Command::new(SRX_BIN);
    for key in PROVIDER_KEYS {
        cmd.env_remove(key);
    }
    let out = cmd
        .env("OPENAI_API_KEY", env_sentinel)
        .args(["scan", "--path"])
        .arg(&dir)
        .arg("--markdown")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx scan --markdown failed: {e}"));
    assert!(
        out.status.success(),
        "scan --markdown should exit 0 without --strict: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stdout.contains("### Sharbh Local AI Exposure Scan"));
    assert!(stdout.contains("| Severity | Rule | Details | Fix |"));
    assert!(stdout.contains("SRX-SCAN-ENV-001"));
    assert!(stdout.contains("srx init"));
    assert!(!stdout.contains(env_sentinel));
    assert!(!stderr.contains(env_sentinel));

    let conflict_out = Command::new(SRX_BIN)
        .args(["scan", "--path"])
        .arg(&dir)
        .args(["--markdown", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn conflicting flags failed: {e}"));
    assert!(
        !conflict_out.status.success(),
        "--markdown and --json must conflict"
    );

    let strict_out = Command::new(SRX_BIN)
        .env("OPENAI_API_KEY", env_sentinel)
        .args(["scan", "--path"])
        .arg(&dir)
        .args(["--markdown", "--strict"])
        .output()
        .unwrap_or_else(|e| panic!("spawn --markdown --strict failed: {e}"));
    assert!(
        !strict_out.status.success(),
        "--markdown --strict must fail on critical/high exposures"
    );
    let _ = fs::remove_dir_all(&dir);
}
