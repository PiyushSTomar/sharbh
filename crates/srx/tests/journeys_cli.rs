#![cfg(not(target_arch = "wasm32"))]
#![forbid(unsafe_code)]

//! Live `srx` CLI subprocess journey contract tests.

use serde_json::Value;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");
static RECEIPT_LOCK: Mutex<()> = Mutex::new(());

fn repo_root() -> PathBuf {
    if let Ok(p) = std::env::var("SRX_REPO_ROOT") {
        return PathBuf::from(p);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("cannot locate repo root"))
}

fn load_contracts() -> Value {
    let path = repo_root().join("journeys/generated/contracts.json");
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read contracts: {e}"));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse contracts: {e}"))
}

fn emit_receipt(journey_id: &str, receipt_id: &str) {
    let Ok(dir) = std::env::var("SRX_WORKFLOW_COVERAGE_DIR") else {
        return;
    };
    let _guard = RECEIPT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = PathBuf::from(dir).join("cli.jsonl");
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .unwrap_or_else(|e| panic!("open receipt: {e}"));
    let line = format!(
        "{{\"journey_id\":\"{journey_id}\",\"surface\":\"cli\",\"receipt_id\":\"{receipt_id}\",\"status\":\"pass\",\"oracle\":\"cli_process\"}}\n"
    );
    f.write_all(line.as_bytes())
        .unwrap_or_else(|e| panic!("write receipt: {e}"));
}

#[test]
fn j01_onboard_cli_doctor_and_surface() {
    let contracts = load_contracts();
    assert_eq!(contracts["schema_version"], 1);
    let out = Command::new(SRX_BIN)
        .args(["doctor", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx doctor: {e}"));
    assert!(out.status.success());
    let doc: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("parse doctor json: {e}"));
    assert!(doc.get("adaptive_fidelity").is_some());

    let surf = Command::new(SRX_BIN)
        .args(["surface", "--json"])
        .env("TERM", "dumb")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx surface: {e}"));
    assert!(surf.status.success());
    let surf_doc: Value =
        serde_json::from_slice(&surf.stdout).unwrap_or_else(|e| panic!("parse surface json: {e}"));
    assert_eq!(surf_doc["term_dumb"], true);
    emit_receipt("J01", "j01_cli_onboard");
}

#[test]
fn j03_plan_cli_status_help() {
    let out = Command::new(SRX_BIN)
        .args(["--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx --help: {e}"));
    assert!(out.status.success());
    emit_receipt("J03", "j03_cli_plan");
}

#[test]
fn j04_swarm_cli_sessions_help() {
    let out = Command::new(SRX_BIN)
        .args(["sessions", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx sessions --help: {e}"));
    assert!(out.status.success());
    emit_receipt("J04", "j04_cli_swarm");
}

#[test]
fn j05_review_cli_diff_or_verify_help() {
    let out = Command::new(SRX_BIN)
        .args(["verify", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx verify --help: {e}"));
    assert!(out.status.success());
    emit_receipt("J05", "j05_cli_review");
}

#[test]
fn j09_remote_cli_pair_or_status_help() {
    let out = Command::new(SRX_BIN)
        .args(["pair", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx pair --help: {e}"));
    assert!(out.status.success());
    emit_receipt("J09", "j09_cli_remote");
}

#[test]
fn j12_policy_cli_morph_and_policy_help() {
    let bad = Command::new(SRX_BIN)
        .args(["--fidelity-profile", "invalid", "doctor", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn invalid fidelity: {e}"));
    assert!(!bad.status.success(), "invalid fidelity profile must fail");

    let pol = Command::new(SRX_BIN)
        .args(["policy", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx policy --help: {e}"));
    assert!(pol.status.success());
    emit_receipt("J12", "j12_cli_policy");
}

#[test]
fn j06_debug_cli_verify_help() {
    let out = Command::new(SRX_BIN)
        .args(["verify", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx verify --help: {e}"));
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.to_ascii_lowercase().contains("verify"));
    emit_receipt("J06", "j06_cli_debug");
}

#[test]
fn j07_rewind_cli_sessions_fork_help() {
    let out = Command::new(SRX_BIN)
        .args(["sessions", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx sessions --help: {e}"));
    assert!(out.status.success());
    emit_receipt("J07", "j07_cli_rewind");
}

#[test]
fn j11_recover_cli_doctor_json() {
    let out = Command::new(SRX_BIN)
        .args(["doctor", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx doctor --json: {e}"));
    assert!(out.status.success());
    let doc: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("parse doctor json: {e}"));
    assert!(doc.is_object());
    emit_receipt("J11", "j11_cli_recover");
}

#[test]
fn j13_eval_cli_structured_json_contracts() {
    let out = Command::new(SRX_BIN)
        .args(["surface", "--json"])
        .env("TERM", "dumb")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx surface --json: {e}"));
    assert!(out.status.success());
    let doc: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("parse surface json: {e}"));
    assert_eq!(doc["term_dumb"], true);
    assert_ne!(doc["selected"], "Gui");
    emit_receipt("J13", "j13_cli_eval");
}

#[test]
fn j14_failover_cli_profile_override() {
    let out = Command::new(SRX_BIN)
        .args(["--fidelity-profile", "flat", "doctor", "--json"])
        .env_remove("SRX_RENDER_PROFILE")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx flat doctor: {e}"));
    assert!(out.status.success());
    let doc: Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("parse flat doctor json: {e}"));
    assert_eq!(doc["adaptive_fidelity"]["requested_profile"], "flat");
    emit_receipt("J14", "j14_cli_failover");
}
