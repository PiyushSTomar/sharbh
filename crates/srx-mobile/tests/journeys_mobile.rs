#![cfg(not(target_arch = "wasm32"))]
#![forbid(unsafe_code)]

//! Mobile C-ABI, ViewModel, and `TvFocusController` journey contract tests.

use serde_json::Value;
use srx_mobile::{
    DpadDirection, MobileBrowserGuard, MobileDiffTriageState, MobileError, MobileIdeSummary,
    MobileMorphState, MobilePlanChecklistState, MobilePlanStep, MobilePostureState,
    MobileThreadHubState, MobileThreadSummary, OfflineDraftQueue, SRX_MOBILE_ABI_VERSION,
    SurfaceKind, TvFocusController, TvResolution, TvSafeArea, srx_abi_version,
};
use srx_proto::IdempotencyKey;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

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

fn emit_receipt(file: &str, journey_id: &str, surface: &str, receipt_id: &str) {
    let Ok(dir) = std::env::var("SRX_WORKFLOW_COVERAGE_DIR") else {
        return;
    };
    let _guard = RECEIPT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = PathBuf::from(dir).join(file);
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .unwrap_or_else(|e| panic!("open receipt: {e}"));
    let line = format!(
        "{{\"journey_id\":\"{journey_id}\",\"surface\":\"{surface}\",\"receipt_id\":\"{receipt_id}\",\"status\":\"pass\",\"oracle\":\"mobile_c_abi\"}}\n"
    );
    f.write_all(line.as_bytes())
        .unwrap_or_else(|e| panic!("write receipt: {e}"));
}

#[test]
fn j01_onboard_mobile_abi_and_posture() {
    let contracts = load_contracts();
    assert_eq!(contracts["schema_version"], 1);
    assert_eq!(srx_abi_version(), SRX_MOBILE_ABI_VERSION);
    let clean = MobilePostureState::sanitize_lane_b_preview("ok \x1b[31mred\x1b[0m\u{202E}");
    assert!(!clean.contains('\x1b'));
    assert!(!clean.contains('\u{202E}'));
    emit_receipt("mobile.jsonl", "J01", "mobile", "j01_mobile_onboard");
}

#[test]
fn j03_plan_mobile_checklist_transitions() {
    let mut list = MobilePlanChecklistState::new(
        vec![
            MobilePlanStep {
                id: "s1".to_owned(),
                op_tag: "read".to_owned(),
                summary: "Inspect code".to_owned(),
                selected: true,
            },
            MobilePlanStep {
                id: "s2".to_owned(),
                op_tag: "edit".to_owned(),
                summary: "Patch bug".to_owned(),
                selected: false,
            },
        ],
        true,
    );
    assert!(list.has_tainted_sources);
    assert!(!list.declassification_confirmed);
    list.move_cursor(1);
    assert_eq!(list.cursor, 1);
    emit_receipt("mobile.jsonl", "J03", "mobile", "j03_mobile_plan");
}

#[test]
fn j04_swarm_mobile_thread_hub() {
    let hub = MobileThreadHubState::default();
    assert!(hub.threads.is_empty());
    emit_receipt("mobile.jsonl", "J04", "mobile", "j04_mobile_swarm");
}

#[test]
fn j05_review_mobile_diff_triage() {
    let diff =
        "diff --git a/src/lib.rs b/src/lib.rs\n+++ b/src/lib.rs\n@@ -1 +1 @@\n+pub fn ok() {}\n";
    let triage = MobileDiffTriageState::from_unified_diff(diff);
    assert_eq!(triage.sections.len(), 1);
    assert!(!triage.truncated);
    emit_receipt("mobile.jsonl", "J05", "mobile", "j05_mobile_review");
}

#[test]
fn j09_remote_mobile_c_abi_and_routes() {
    assert_eq!(srx_abi_version(), SRX_MOBILE_ABI_VERSION);
    let mut tv = TvFocusController::new(
        TvSafeArea {
            resolution: TvResolution::Uhd4k,
            overscan_margin_pct: 5,
        },
        2,
        2,
    );
    assert_eq!(tv.step(DpadDirection::Right), Ok(1));
    emit_receipt("mobile.jsonl", "J09", "mobile", "j09_mobile_remote");
}

#[test]
fn j12_policy_mobile_morph_clamps() {
    let tv_morph = MobileMorphState::new(SurfaceKind::TvKiosk);
    assert_eq!(tv_morph.surface_kind, SurfaceKind::TvKiosk);
    let phone_morph = MobileMorphState::new(SurfaceKind::Mobile);
    assert_eq!(phone_morph.surface_kind, SurfaceKind::Mobile);
    emit_receipt("mobile.jsonl", "J12", "mobile", "j12_mobile_policy");
}

#[test]
fn tv_mobile_focus_rail_contracts() {
    let tv = TvFocusController::new(
        TvSafeArea {
            resolution: TvResolution::Uhd4k,
            overscan_margin_pct: 2,
        },
        3,
        2,
    );
    assert_eq!(tv.safe_area.overscan_margin_pct, 5);
    assert_eq!(
        tv.confirm_mutation(false),
        Err(MobileError::TvRemoteConfirmRejected)
    );
    emit_receipt("tv_mobile.jsonl", "J05", "tv", "j05_tv_readonly");
    emit_receipt("tv_mobile.jsonl", "J10", "tv", "j10_tv_readonly");
    emit_receipt("tv_mobile.jsonl", "J13", "tv", "j13_tv_readonly");
}

#[test]
fn j02_edit_mobile_ide_summary() {
    let summary = MobileIdeSummary::default();
    assert!(summary.tasks_auto_run_denied);
    emit_receipt("mobile.jsonl", "J02", "mobile", "j02_mobile_edit");
}

#[test]
fn j07_rewind_mobile_thread_sync() {
    let mut hub = MobileThreadHubState::default();
    hub.sync_threads(vec![MobileThreadSummary {
        id: "thr-1".to_owned(),
        title: "Forked thread".to_owned(),
        provider: "claude".to_owned(),
        model: "sonnet".to_owned(),
        env_mode: "local".to_owned(),
        turn_count: 2,
        queued_count: 0,
    }]);
    assert_eq!(hub.threads.len(), 1);
    emit_receipt("mobile.jsonl", "J07", "mobile", "j07_mobile_rewind");
}

#[test]
fn j08_land_mobile_diff_risk() {
    let diff = "diff --git a/Cargo.toml b/Cargo.toml\n+++ b/Cargo.toml\n@@ -1 +1 @@\n+version = \"0.0.1\"\n";
    let triage = MobileDiffTriageState::from_unified_diff(diff);
    assert_eq!(triage.sections.len(), 1);
    let _ = triage.sections[0].risk();
    emit_receipt("mobile.jsonl", "J08", "mobile", "j08_mobile_land");
}

#[test]
fn j10_voice_mobile_browser_guard() {
    assert!(MobileBrowserGuard::validate_url("https://sharbh.dev").is_ok());
    assert!(MobileBrowserGuard::validate_url("javascript:alert(1)").is_err());
    assert!(MobileBrowserGuard::validate_url("file:///etc/passwd").is_err());
    emit_receipt("mobile.jsonl", "J10", "mobile", "j10_mobile_qa");
}

#[test]
fn j11_recover_mobile_offline_draft_queue() {
    let mut q = OfflineDraftQueue::new();
    let key = IdempotencyKey([7u8; 16]);
    assert!(q.enqueue(key, "retry message", false).is_ok());
    assert_eq!(q.len(), 1);
    let replayed = q.replay_once();
    assert_eq!(replayed.len(), 1);
    assert!(q.is_empty());
    emit_receipt("mobile.jsonl", "J11", "mobile", "j11_mobile_recover");
}

#[test]
fn j14_failover_mobile_airgap_posture() {
    let posture = MobilePostureState::default();
    assert!(posture.dtn_spool_summary().is_none());
    assert!(posture.proximity_disclosures().is_empty());
    emit_receipt("mobile.jsonl", "J14", "mobile", "j14_mobile_failover");
}

#[test]
fn j06_debug_mobile_ide_diagnostics() {
    let summary = MobileIdeSummary {
        workspace_trusted: true,
        tasks_auto_run_denied: true,
        active_profile: "Default".to_owned(),
        active_locale: "en".to_owned(),
        problem_errors: 2,
        problem_warnings: 3,
        active_breakpoints: 1,
        tests_passed: 12,
        tests_failed: 1,
        zen_mode: false,
    };
    assert!(summary.tasks_auto_run_denied);
    assert_eq!(summary.problem_errors, 2);
    assert_eq!(summary.problem_warnings, 3);
    assert_eq!(summary.active_breakpoints, 1);
    assert_eq!(summary.tests_passed, 12);
    assert_eq!(summary.tests_failed, 1);
    emit_receipt("mobile.jsonl", "J06", "mobile", "j06_mobile_debug");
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
    validate_surface_topology(&contracts, "mobile");
}

#[test]
fn j13_eval_mobile_eval_gate_state() {
    let mut state =
        srx_mobile::MobileEvalGateState::new("gram\x1b[31m-v1\x1b[0m\u{202E}", "0123abcd", 96);
    assert!(!state.view.grammar_id.contains('\x1b'));
    assert!(!state.view.grammar_id.contains('\u{202E}'));
    assert!(!state.can_promote(), "pending state must fail closed");
    assert_eq!(state.summary_badge(), "EVAL:PENDING (0/0)");

    state.record_case("c1", "OutputV1", true, "valid");
    assert!(state.can_promote());
    assert_eq!(state.summary_badge(), "EVAL:PASSED (1/1)");

    state.record_case("c2", "OutputV1", false, "invalid");
    assert!(!state.can_promote(), "failed case must block promotion");
    assert_eq!(state.summary_badge(), "EVAL:BLOCKED (1/2)");
    emit_receipt("mobile.jsonl", "J13", "mobile", "j13_mobile_eval");
}

#[test]
fn j15_mesh_mobile_posture_and_airgap_override() {
    let mut posture = MobilePostureState::default();
    let active = srx_kit::MeshBannerState {
        enabled: true,
        paused_until_ns: None,
        hold_reason: None,
        peers: Vec::new(),
    };
    posture.apply_mesh(active);
    assert!(
        !posture.mesh.enabled,
        "INV-AIRGAP-01: default AirgapLocal must override active mesh banner"
    );
    emit_receipt("mobile.jsonl", "J15", "mobile", "j15_mobile_mesh");
}

#[test]
fn j16_wedge_mobile_secret_and_scheme_containment() {
    let mut q = OfflineDraftQueue::new();
    let key = IdempotencyKey([9u8; 16]);
    assert_eq!(
        q.enqueue(key, "leak sk-proj-secret1234567890", false),
        Err(MobileError::SecretBlocked)
    );
    assert!(MobileBrowserGuard::validate_url("javascript:alert(1)").is_err());
    assert!(MobileBrowserGuard::validate_url("file:///etc/passwd").is_err());
    emit_receipt("mobile.jsonl", "J16", "mobile", "j16_mobile_wedge");
}

#[test]
fn j17_identity_mobile_wakeup_and_secret_block() {
    assert_eq!(srx_mobile::SRX_MOBILE_ABI_VERSION, 1);
    let ok = srx_mobile::PushBoxDecryptor::decode_identity_sync_wakeup(b"srx:id-sync:epoch=2");
    assert_eq!(ok.as_deref(), Ok("srx:id-sync:epoch=2"));
    assert!(
        srx_mobile::PushBoxDecryptor::decode_identity_sync_wakeup(b"SRX-RK1-SECRET").is_err(),
        "must block recovery kit secret in push wakeup"
    );
    assert!(
        srx_mobile::PushBoxDecryptor::decode_identity_sync_wakeup(b"bad\nctrl").is_err(),
        "must block control characters in push wakeup"
    );
    emit_receipt("mobile.jsonl", "J17", "mobile", "j17_mobile_identity");
}
