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

fn validate_surface_topology(contracts: &Value, surface: &str) {
    let surf = &contracts["surfaces"][surface];
    let cw = surf["canvas_width"].as_i64().unwrap_or(0);
    let ch = surf["canvas_height"].as_i64().unwrap_or(0);
    assert!(cw > 0 && ch > 0, "{surface}: invalid canvas {cw}x{ch}");
    let screens = surf["screens"]
        .as_array()
        .unwrap_or_else(|| panic!("{surface}: missing screens"));
    assert!(!screens.is_empty(), "{surface}: empty screens");
    for sc in screens {
        let sc_id = sc["id"].as_str().unwrap_or("unknown");
        let slots = sc["slots"]
            .as_array()
            .unwrap_or_else(|| panic!("{surface}/{sc_id}: missing slots"));
        assert!(!slots.is_empty(), "{surface}/{sc_id}: empty slots");
        struct SlotBox<'a> {
            parent: Option<&'a str>,
            z: i64,
            x: i64,
            y: i64,
            w: i64,
            h: i64,
            id: &'a str,
        }
        let mut parsed: Vec<SlotBox<'_>> = Vec::new();
        for sl in slots {
            let sid = sl["id"].as_str().unwrap_or("unknown");
            let anchor = sl["anchor"].as_str().unwrap_or("");
            assert!(!anchor.is_empty(), "{surface}/{sc_id}/{sid}: empty anchor");
            let x = sl["rect"]["x"].as_i64().unwrap_or(-1);
            let y = sl["rect"]["y"].as_i64().unwrap_or(-1);
            let w = sl["rect"]["w"].as_i64().unwrap_or(0);
            let h = sl["rect"]["h"].as_i64().unwrap_or(0);
            let z = sl["z_layer"].as_i64().unwrap_or(-1);
            let parent = sl["parent"].as_str();
            assert!(
                w > 0 && h > 0 && x >= 0 && y >= 0 && x + w <= cw && y + h <= ch,
                "{surface}/{sc_id}/{sid}: rect ({x},{y},{w},{h}) outside {cw}x{ch}"
            );
            assert!(z >= 0, "{surface}/{sc_id}/{sid}: negative z_layer {z}");
            parsed.push(SlotBox {
                parent,
                z,
                x,
                y,
                w,
                h,
                id: sid,
            });
        }
        for i in 0..parsed.len() {
            for j in (i + 1)..parsed.len() {
                let a = &parsed[i];
                let b = &parsed[j];
                if a.parent == b.parent && a.z == b.z {
                    let overlaps =
                        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
                    assert!(
                        !overlaps,
                        "{surface}/{sc_id}: sibling slots '{}' and '{}' overlap on z={}",
                        a.id, b.id, a.z
                    );
                }
            }
        }
    }
}

#[test]
fn contracts_surface_topology_and_anchors() {
    let contracts = load_contracts();
    validate_surface_topology(&contracts, "cli");
}

#[test]
fn j02_edit_cli_ide_status_and_keybindings() {
    let root = repo_root();
    let status = Command::new(SRX_BIN)
        .args(["ide", "status", "--dir"])
        .arg(&root)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx ide status: {e}"));
    assert!(
        status.status.success(),
        "srx ide status failed: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let status_doc: Value = serde_json::from_slice(&status.stdout)
        .unwrap_or_else(|e| panic!("parse ide status json: {e}"));
    assert!(status_doc.is_object());

    let keys = Command::new(SRX_BIN)
        .args(["ide", "keybindings", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx ide keybindings: {e}"));
    assert!(
        keys.status.success(),
        "srx ide keybindings failed: {}",
        String::from_utf8_lossy(&keys.stderr)
    );
    let keys_doc: Value = serde_json::from_slice(&keys.stdout)
        .unwrap_or_else(|e| panic!("parse ide keybindings json: {e}"));
    assert!(keys_doc.is_object() || keys_doc.is_array());
    emit_receipt("J02", "j02_cli_edit");
}

#[test]
fn j08_land_cli_worktree_and_gate_help() {
    let wt = Command::new(SRX_BIN)
        .args(["worktree", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx worktree --help: {e}"));
    assert!(wt.status.success());
    let wt_text = String::from_utf8_lossy(&wt.stdout).to_ascii_lowercase();
    assert!(wt_text.contains("worktree"));

    let gate = Command::new(SRX_BIN)
        .args(["gate", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx gate --help: {e}"));
    assert!(gate.status.success());
    let gate_text = String::from_utf8_lossy(&gate.stdout).to_ascii_lowercase();
    assert!(gate_text.contains("gate"));
    emit_receipt("J08", "j08_cli_land");
}

#[test]
fn j10_voice_cli_browser_and_voice_help() {
    let br = Command::new(SRX_BIN)
        .args(["browser", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx browser --help: {e}"));
    assert!(br.status.success());
    let br_text = String::from_utf8_lossy(&br.stdout).to_ascii_lowercase();
    assert!(br_text.contains("navigate") && br_text.contains("snapshot"));

    let vc = Command::new(SRX_BIN)
        .args(["voice", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx voice --help: {e}"));
    assert!(vc.status.success());
    let vc_text = String::from_utf8_lossy(&vc.stdout).to_ascii_lowercase();
    assert!(vc_text.contains("voice"));
    emit_receipt("J10", "j10_cli_voice");
}

#[test]
fn j15_mesh_cli_mesh_and_proximity_help() {
    for sub in ["mesh", "proximity"] {
        let out = Command::new(SRX_BIN)
            .args([sub, "--help"])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx {sub} --help: {e}"));
        assert!(out.status.success(), "srx {sub} --help failed");
    }
    emit_receipt("J15", "j15_cli_mesh");
}

#[test]
fn j16_wedge_cli_demo_scan_wrap_init_help() {
    for sub in ["demo", "scan", "wrap", "init"] {
        let out = Command::new(SRX_BIN)
            .args([sub, "--help"])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx {sub} --help: {e}"));
        assert!(out.status.success(), "srx {sub} --help failed");
    }
    emit_receipt("J16", "j16_cli_wedge");
}

#[test]
fn j17_identity_cli_id_help() {
    for args in [
        &["id", "--help"][..],
        &["id", "federation", "--help"][..],
        &["id", "profile", "--help"][..],
    ] {
        let out = Command::new(SRX_BIN)
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("spawn srx {args:?}: {e}"));
        assert!(out.status.success(), "srx {args:?} failed");
    }
    emit_receipt("J17", "j17_cli_identity");
}
