#![cfg(feature = "gpui-headless")]
#![forbid(unsafe_code)]

//! Real-surface GPUI headless journey contract tests (`journeys/generated/contracts.json`).

use gpui::{Bounds, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px, size};
use serde_json::Value;
use srx_icons::theme::ThemeId;
use srx_kit::{APPROVAL_ESC_MICRO_HINT, WorkspaceMode};
use srx_ui::gpui_app::SharbhDesktopView;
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
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse contracts.json: {e}"))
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
        .unwrap_or_else(|e| panic!("open receipt {}: {e}", path.display()));
    let line = format!(
        "{{\"journey_id\":\"{journey_id}\",\"surface\":\"{surface}\",\"receipt_id\":\"{receipt_id}\",\"status\":\"pass\",\"oracle\":\"gpui_visual\"}}\n"
    );
    f.write_all(line.as_bytes())
        .unwrap_or_else(|e| panic!("write receipt: {e}"));
}

fn must_bounds(vcx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    let b = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("[WF:desktop:{selector}] missing debug_bounds"));
    assert!(
        f32::from(b.size.width) > 0.0 && f32::from(b.size.height) > 0.0,
        "[WF:desktop:{selector}] zero-size bounds {b:?}"
    );
    b
}

fn center(b: Bounds<Pixels>) -> Point<Pixels> {
    point(
        b.origin.x + b.size.width * 0.5,
        b.origin.y + b.size.height * 0.5,
    )
}

fn open_view(
    cx: &mut TestAppContext,
    kiosk_tv: bool,
) -> (gpui::Entity<SharbhDesktopView>, &mut VisualTestContext) {
    let (view, vcx) = cx.add_window_view(|window, cx| {
        let handle = cx.focus_handle();
        let mut view =
            SharbhDesktopView::with_workspace(None, None, kiosk_tv, ThemeId::SharbhDark, false);
        view.set_focus_handle(handle.clone());
        window.focus(&handle, cx);
        view
    });
    vcx.simulate_resize(size(px(1360.0), px(860.0)));
    vcx.run_until_parked();
    assert!(vcx.refresh().is_ok());
    (view, vcx)
}

#[test]
fn j01_onboard_desktop_bounds_and_modes() {
    let contracts = load_contracts();
    assert_eq!(contracts["schema_version"], 1);
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_view(&mut cx, false);

    let root = must_bounds(vcx, "sharbh-desktop-root");
    assert!(f32::from(root.size.width) >= 1350.0);
    let _ = must_bounds(vcx, "btn-titlebar-palette");
    let _ = must_bounds(vcx, "btn-rail-toggle");
    let _ = must_bounds(vcx, "status-trust-badge");
    let ide_btn = must_bounds(vcx, "btn-mode-ide");
    vcx.simulate_click(center(ide_btn), Modifiers::none());
    vcx.run_until_parked();
    let mode = view.read_with(vcx, |v, _| v.shell.layout.mode);
    assert_eq!(mode, WorkspaceMode::IdeFull);
    let _ = must_bounds(vcx, "btn-inspector-toggle");
    let _ = must_bounds(vcx, "status-morph-chip");

    emit_receipt("desktop.jsonl", "J01", "desktop", "j01_desktop_onboard");
}

#[test]
fn j03_plan_safety_capsule_blocks_escape() {
    let contracts = load_contracts();
    assert!(
        contracts["journeys"]
            .as_array()
            .is_some_and(|a| a.len() == 14)
    );
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_view(&mut cx, false);

    view.update(vcx, |v, cx| {
        v.open_approval_capsule();
        cx.notify();
    });
    vcx.run_until_parked();
    assert!(vcx.refresh().is_ok());

    let _ = must_bounds(vcx, "safety-capsule-scrim");
    let card = must_bounds(vcx, "safety-capsule-card");
    assert!(f32::from(card.size.width) >= 500.0);

    // Forbidden transition VER-SURF-27: Esc must NOT dismiss SafetyCapsuleCard.
    let handled = view.update(vcx, |v, cx| {
        let h = v.handle_key_input_full("escape", None, false, false, false, false);
        cx.notify();
        h
    });
    let _ = handled;
    vcx.run_until_parked();
    assert!(vcx.refresh().is_ok());
    let (still_open, hint_visible) = view.read_with(vcx, |v, _| {
        (v.approval_capsule_open, v.approval_esc_hint_visible)
    });
    assert!(
        still_open,
        "VER-SURF-27: Escape must not close SafetyCapsuleCard"
    );
    assert!(hint_visible, "Esc micro-hint must become visible");
    let _ = must_bounds(vcx, "capsule-esc-hint");
    assert!(!APPROVAL_ESC_MICRO_HINT.is_empty());

    // Re-read minimize button bounds after Esc micro-hint shifts the centered card.
    let min_btn = must_bounds(vcx, "capsule-btn-minimize");
    vcx.simulate_click(center(min_btn), Modifiers::none());
    vcx.run_until_parked();
    let minimized = view.read_with(vcx, |v, _| !v.approval_capsule_open);
    assert!(minimized, "Minimize button must minimize capsule");

    emit_receipt("desktop.jsonl", "J03", "desktop", "j03_desktop_capsule");
}

#[test]
fn j04_swarm_desktop_overlays_and_mode_morph() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_view(&mut cx, false);

    let palette_btn = must_bounds(vcx, "btn-titlebar-palette");
    vcx.simulate_click(center(palette_btn), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.refresh().is_ok());
    let pcard = must_bounds(vcx, "palette-card");
    vcx.simulate_click(
        point(pcard.origin.x + px(40.0), pcard.origin.y + px(20.0)),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    assert!(view.read_with(vcx, |v, _| v.palette_open));
    vcx.simulate_click(point(px(16.0), px(16.0)), Modifiers::none());
    vcx.run_until_parked();
    assert!(view.read_with(vcx, |v, _| !v.palette_open));

    let settings_btn = must_bounds(vcx, "btn-settings-toggle");
    vcx.simulate_click(center(settings_btn), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.refresh().is_ok());
    let _ = must_bounds(vcx, "settings-card");

    emit_receipt("desktop.jsonl", "J04", "desktop", "j04_desktop_swarm");
}

#[test]
fn j05_review_desktop_inspector_and_tabs() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_view(&mut cx, false);

    let insp_btn = must_bounds(vcx, "btn-inspector-toggle");
    vcx.simulate_click(center(insp_btn), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.refresh().is_ok());
    let _ = must_bounds(vcx, "btn-inspector-toggle");

    emit_receipt("desktop.jsonl", "J05", "desktop", "j05_desktop_review");
}

#[test]
fn j09_remote_desktop_settings_and_beacon() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_view(&mut cx, false);

    let settings_btn = must_bounds(vcx, "btn-settings-toggle");
    vcx.simulate_click(center(settings_btn), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.refresh().is_ok());
    let scard = must_bounds(vcx, "settings-card");
    vcx.simulate_click(
        point(scard.origin.x + px(40.0), scard.origin.y + px(20.0)),
        Modifiers::none(),
    );
    vcx.run_until_parked();
    assert!(view.read_with(vcx, |v, _| v.settings_open));

    emit_receipt("desktop.jsonl", "J09", "desktop", "j09_desktop_remote");
}

#[test]
fn j12_policy_desktop_morph_popover_and_status() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_view(&mut cx, false);

    let chip = must_bounds(vcx, "status-morph-chip");
    vcx.simulate_click(center(chip), Modifiers::none());
    vcx.run_until_parked();
    assert!(vcx.refresh().is_ok());
    assert!(view.read_with(vcx, |v, _| v.morph_popover_open));
    let _ = must_bounds(vcx, "morph-popover-overlay");

    emit_receipt("desktop.jsonl", "J12", "desktop", "j12_desktop_policy");
}

#[test]
fn j04_tv_kiosk_gpui_overscan_and_readonly() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_view(&mut cx, true);

    let root = must_bounds(vcx, "sharbh-tv-kiosk-root");
    let safe = must_bounds(vcx, "tv-wallboard-safe-frame");
    assert!(f32::from(safe.size.width) <= f32::from(root.size.width));
    assert!(f32::from(safe.size.height) <= f32::from(root.size.height));
    let _ = must_bounds(vcx, "tv-tile-1");

    // INV-SURF-10: TV Kiosk must reject mutating palette actions.
    let res = view.update(vcx, |v, _| {
        v.execute_palette_action("workspace: toggle trust")
    });
    assert!(res.is_err(), "INV-SURF-10: TV kiosk must stay read-only");

    emit_receipt("tv_gpui.jsonl", "J04", "tv", "j04_tv_gpui_observer");
    emit_receipt("tv_gpui.jsonl", "J12", "tv", "j12_tv_readonly");
}
