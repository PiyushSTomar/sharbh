#![cfg(not(target_arch = "wasm32"))]
#![forbid(unsafe_code)]

//! Mobile C-ABI, ViewModel, and `TvFocusController` journey contract tests.

use serde_json::Value;
use srx_mobile::{
    DpadDirection, MobileDiffTriageState, MobileError, MobileMorphState, MobilePlanChecklistState,
    MobilePlanStep, MobilePostureState, MobileThreadHubState, SRX_MOBILE_ABI_VERSION, SurfaceKind,
    TvFocusController, TvResolution, TvSafeArea, srx_abi_version,
};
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
}
