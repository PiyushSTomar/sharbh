#![cfg(not(target_arch = "wasm32"))]
#![forbid(unsafe_code)]

//! Real-surface TUI journey contract tests (`ratatui::backend::TestBackend`).

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use serde_json::Value;
use srx_proto::{ContentDigest, SessionId, Sha256Digest};
use srx_tui::{
    ApprovalModal, DiffReviewController, TuiApp, TuiPane, render_app, smoke_render_summary,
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

fn emit_receipt(journey_id: &str, receipt_id: &str) {
    let Ok(dir) = std::env::var("SRX_WORKFLOW_COVERAGE_DIR") else {
        return;
    };
    let _guard = RECEIPT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = PathBuf::from(dir).join("tui.jsonl");
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .unwrap_or_else(|e| panic!("open receipt: {e}"));
    let line = format!(
        "{{\"journey_id\":\"{journey_id}\",\"surface\":\"tui\",\"receipt_id\":\"{receipt_id}\",\"status\":\"pass\",\"oracle\":\"ratatui_grid\"}}\n"
    );
    f.write_all(line.as_bytes())
        .unwrap_or_else(|e| panic!("write receipt: {e}"));
}

fn draw_text(app: &TuiApp, cols: u16, rows: u16) -> String {
    let mut term = match Terminal::new(TestBackend::new(cols, rows)) {
        Ok(t) => t,
        Err(e) => match e {},
    };
    match term.draw(|f| render_app(f, app)) {
        Ok(_) => {}
        Err(e) => match e {},
    }
    let buf = term.backend().buffer();
    let mut out = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn sample_approval_card() -> srx_proto::ApprovalCard {
    srx_proto::ApprovalCard {
        request_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        worktree_label: "sharbh-journeys".to_owned(),
        agent_label: "srx-agent".to_owned(),
        action_digest: ContentDigest([3u8; 32]),
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        determining_policy_ids: vec!["baseline".to_owned()],
        scope_summary: "Write file".to_owned(),
        command_preview: "write src/lib.rs".to_owned(),
        diff_hunks: vec!["+pub fn ok() {}".to_owned()],
        impacted_file_count: 1,
        impacted_symbol_count: 1,
        top_impacted_paths: vec!["src/lib.rs".to_owned()],
        action_risk: 2,
        reversible: true,
        tainted: false,
        session_scope_eligible: true,
        prompt_options: Vec::new(),
        arming_deadzone_ms: 0,
        expires_ns: 1000,
    }
}

#[test]
fn j01_onboard_tui_full_and_mini() {
    let contracts = load_contracts();
    assert_eq!(contracts["schema_version"], 1);
    let app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
    let full = draw_text(&app, 120, 40);
    for pane in TuiPane::ALL {
        if pane == TuiPane::Editor {
            continue;
        }
        assert!(full.contains(pane.title()), "missing pane {}", pane.title());
    }
    let mini = draw_text(&app, 80, 24);
    assert!(!mini.trim().is_empty());
    assert!(smoke_render_summary().is_ok());
    emit_receipt("J01", "j01_tui_onboard");
}

#[test]
fn j03_plan_tui_approval_modal_blocks_escape() {
    let mut disp = srx_kit::OverlayDispatcher::new();
    disp.push(srx_kit::OverlayKind::ApprovalCard);
    assert_eq!(
        disp.handle_escape(),
        None,
        "VER-SURF-27: Esc must not pop ApprovalCard"
    );

    let mut app = TuiApp::new();
    let mut modal = ApprovalModal::new(sample_approval_card());
    modal.handle_escape_blocked();
    assert!(modal.is_open());
    assert!(modal.esc_hint_visible);
    app.approval_modal = Some(modal);
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains("Approval Required"));
    assert!(screen.contains("Alt+A"));

    if let Some(m) = app.approval_modal.as_mut() {
        assert!(m.toggle_minimize());
        assert!(!m.is_open());
        assert!(!m.esc_hint_visible);
        assert!(!m.toggle_minimize());
        assert!(m.is_open());
    }
    emit_receipt("J03", "j03_tui_approval");
}

#[test]
fn j04_swarm_tui_panes_and_leader_hud() {
    let mut app = TuiApp::new();
    app.active_pane = TuiPane::Sessions;
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains(TuiPane::Sessions.title()));
    app.active_pane = TuiPane::Editor;
    assert!(draw_text(&app, 120, 40).contains(TuiPane::Editor.title()));
    emit_receipt("J04", "j04_tui_swarm");
}

#[test]
fn j05_review_tui_diff_pane() {
    let mut app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
    app.diff_review.hunks.push("@@ -1 +1 @@".to_owned());
    app.diff_review.hunks.push("+reviewed".to_owned());
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains(TuiPane::DiffReview.title()));
    assert!(screen.contains("+reviewed"));
    emit_receipt("J05", "j05_tui_review");
}

#[test]
fn j09_remote_tui_mini_and_status() {
    let app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
    let mini = draw_text(&app, 80, 24);
    assert!(
        mini.contains("Sharbh Mini"),
        "expected compact mini header at 80x24, got:\n{mini}"
    );
    emit_receipt("J09", "j09_tui_remote");
}

#[test]
fn j12_policy_tui_scrub_and_morph() {
    let mut app = TuiApp::new();
    app.chat_lines
        .push("leak sk-proj-secret1234567890".to_owned());
    app.set_theme("dark", Some(true));
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains("[REDACTED:SRX]"));
    assert!(!screen.contains("sk-proj-secret1234567890"));
    assert!(screen.contains("Theme: sharbh-dark+cvd"));
    emit_receipt("J12", "j12_tui_policy");
}

#[test]
fn j02_edit_tui_editor_pane() {
    let mut app = TuiApp::new();
    app.active_pane = TuiPane::Editor;
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains(TuiPane::Editor.title()));
    emit_receipt("J02", "j02_tui_edit");
}

#[test]
fn j06_debug_tui_dag_and_chat_panes() {
    let app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains(TuiPane::DagPlan.title()));
    assert!(screen.contains(TuiPane::ChatPty.title()));
    emit_receipt("J06", "j06_tui_debug");
}

#[test]
fn j07_rewind_tui_undo_toast_and_restore() {
    let mut app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
    app.diff_review
        .set_scope(srx_tui::DiffScopeMode::CumulativeUnreviewed);
    app.diff_review.hunks.push("@@ -1 +1 @@".to_owned());
    let toast = app
        .diff_review
        .reject_all()
        .unwrap_or_else(|e| panic!("reject_all: {e}"));
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains("UndoToast"));
    app.diff_review
        .restore_toast(toast.toast_id)
        .unwrap_or_else(|e| panic!("restore_toast: {e}"));
    assert_eq!(app.diff_review.hunks.len(), 1);
    emit_receipt("J07", "j07_tui_rewind");
}

#[test]
fn j08_land_tui_diff_review_scope() {
    let mut app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
    app.diff_review
        .set_scope(srx_tui::DiffScopeMode::CumulativeUnreviewed);
    app.diff_review.hunks.push("+ready for batch".to_owned());
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains(TuiPane::DiffReview.title()));
    assert!(screen.contains("+ready for batch"));
    emit_receipt("J08", "j08_tui_land");
}

#[test]
fn j11_recover_tui_tiny_viewport_smoke() {
    let app = TuiApp::new();
    let tiny = draw_text(&app, 40, 12);
    assert!(!tiny.trim().is_empty());
    emit_receipt("J11", "j11_tui_recover");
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
    validate_surface_topology(&contracts, "tui");

    let mut app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
    let full = draw_text(&app, 120, 40);
    for pane in [
        TuiPane::Sessions,
        TuiPane::ChatPty,
        TuiPane::DiffReview,
        TuiPane::DagPlan,
    ] {
        assert!(full.contains(pane.title()), "missing pane {}", pane.title());
    }
    let mini = draw_text(&app, 80, 24);
    assert!(mini.contains("Sharbh Mini"));

    app.active_pane = TuiPane::Editor;
    let editor = draw_text(&app, 120, 40);
    assert!(editor.contains(TuiPane::Editor.title()));

    let mut modal = ApprovalModal::new(sample_approval_card());
    modal.handle_escape_blocked();
    app.approval_modal = Some(modal);
    assert!(draw_text(&app, 120, 40).contains("Approval Required"));
    app.approval_modal = None;

    app.diff_review
        .set_scope(srx_tui::DiffScopeMode::CumulativeUnreviewed);
    app.diff_review.hunks.push("@@ -1 +1 @@".to_owned());
    let _ = app
        .diff_review
        .reject_all()
        .unwrap_or_else(|e| panic!("reject_all: {e}"));
    assert!(draw_text(&app, 120, 40).contains("UndoToast"));
}

#[test]
fn j10_voice_tui_browser_and_voice_commands() {
    assert!(
        srx_tui::slash_completions("/voice")
            .iter()
            .any(|s| s.command == "/voice"),
        "expected /voice slash completion"
    );
    assert!(
        srx_tui::slash_completions("/browser")
            .iter()
            .any(|s| s.command == "/browser"),
        "expected /browser slash completion"
    );

    let mut app = TuiApp::new();
    let res = app.handle_slash_command(
        "/browser https://sharbh.dev",
        srx_kernel::PathRedactionContext::default(),
    );
    assert_eq!(
        res,
        srx_tui::SlashCommandResult::BrowserCmd("https://sharbh.dev".to_owned())
    );
    let screen = draw_text(&app, 120, 40);
    assert!(!screen.trim().is_empty());
    emit_receipt("J10", "j10_tui_voice");
}

#[test]
fn j14_failover_tui_airgap_local_banner() {
    let mut app = TuiApp::new();
    app.set_airgap_posture(
        srx_proto::EgressTier::AirgapLocal,
        srx_proto::HostRadioAdvisory::Clear,
    );
    let screen = draw_text(&app, 120, 40);
    assert!(
        screen.contains("[AIRGAP:LOCAL]"),
        "expected [AIRGAP:LOCAL] banner in TUI render, got:\n{screen}"
    );
    assert!(app.proximity_disclosure_line().is_none());
    emit_receipt("J14", "j14_tui_failover");
}

#[test]
fn j13_eval_tui_overlay_and_slash() {
    assert!(
        srx_tui::slash_completions("/eval")
            .iter()
            .any(|s| s.command == "/eval"),
        "expected /eval slash completion"
    );
    let mut app = TuiApp::new();
    app.eval_gate
        .record_case("c1", "OutputV1", false, "schema mismatch");
    assert!(!app.eval_gate.can_promote());
    let res = app.handle_slash_command("/eval", srx_kernel::PathRedactionContext::default());
    assert_eq!(res, srx_tui::SlashCommandResult::OpenedEvalGate);
    let screen = draw_text(&app, 120, 40);
    assert!(
        screen.contains("Eval Gate"),
        "expected Eval Gate overlay title in TUI render, got:\n{screen}"
    );
    assert!(
        screen.contains("EVAL:BLOCKED"),
        "expected EVAL:BLOCKED badge in TUI render, got:\n{screen}"
    );
    emit_receipt("J13", "j13_tui_eval");
}

#[test]
fn j15_mesh_tui_banner_and_airgap_override() {
    let mut app = TuiApp::new();
    app.set_airgap_posture(
        srx_proto::EgressTier::LanVpnMesh,
        srx_proto::HostRadioAdvisory::Partial,
    );
    let active = srx_kit::MeshBannerState {
        enabled: true,
        paused_until_ns: None,
        hold_reason: None,
        peers: vec![srx_kit::MeshPeerBadge {
            peer_short_id: "deadbeef".to_owned(),
            trust_tier: srx_proto::MeshTrustTier::PersonalFleet,
            online: true,
            active_device: Some("mesh".to_owned()),
        }],
    };
    app.set_mesh_banner(active.clone());
    let mesh_screen = draw_text(&app, 140, 40);
    assert!(
        mesh_screen.contains("MESH:1P"),
        "expected MESH:1P badge in TUI header, got:\n{mesh_screen}"
    );

    app.set_airgap_posture(
        srx_proto::EgressTier::AirgapLocal,
        srx_proto::HostRadioAdvisory::Clear,
    );
    assert!(!app.mesh_banner.enabled);
    app.set_mesh_banner(active);
    assert!(
        !app.mesh_banner.enabled,
        "INV-AIRGAP-01: AirgapLocal must override active mesh banner"
    );
    emit_receipt("J15", "j15_tui_mesh");
}

#[test]
fn j16_wedge_tui_secret_scrub_and_trust_posture() {
    let mut app = TuiApp::new();
    app.chat_lines
        .push("token sk-proj-secret1234567890".to_owned());
    app.set_airgap_posture(
        srx_proto::EgressTier::AirgapLocal,
        srx_proto::HostRadioAdvisory::Clear,
    );
    let screen = draw_text(&app, 120, 40);
    assert!(screen.contains("[REDACTED:SRX]"));
    assert!(screen.contains("[AIRGAP:LOCAL]"));
    assert!(!screen.contains("sk-proj-secret1234567890"));
    emit_receipt("J16", "j16_tui_wedge");
}

#[test]
fn j17_identity_tui_overlay_and_airgap_override() {
    let mut app = TuiApp::new();
    let status = srx_proto::IdStatusResp {
        active: true,
        srx_id: Some("srx:id:1122334455667788".to_owned()),
        egress_tier: srx_proto::EgressTier::LanVpnMesh,
        device_count: 2,
        revoked_count: 0,
        vault_epochs: vec![srx_proto::VaultEpochSummary {
            vault_id: srx_proto::VaultId::Secrets,
            current_epoch: 3,
            envelope_ver: 2,
        }],
    };
    let fed = srx_proto::IdFederationListResp {
        bindings: vec![srx_proto::FederatedAttestationRecord {
            attestation_id_hex: "0123456789abcdef".to_owned(),
            kind: srx_proto::FederationKind::OidcJwks,
            issuer: "https://idp.example.com".to_owned(),
            subject: "SRX-RK1-LEAK".to_owned(),
            audience: "sharbh".to_owned(),
            jwks_kid: "kid-1".to_owned(),
            did_web: None,
            issued_ns: 1,
            expires_ns: 2,
            revoked: false,
        }],
    };
    let detail = srx_kit::IdentityDetailView::from_responses(
        &status,
        Some(srx_proto::EgressTier::LanVpnMesh),
        None,
        Some(&fed),
        None,
    );
    app.set_identity_detail(detail);
    let _ = app.handle_slash_command("/id", srx_kernel::PathRedactionContext::default());
    let screen = draw_text(&app, 140, 32);
    assert!(screen.contains("PQC X-Wing: Active (v2)"));
    assert!(screen.contains("[REDACTED]"));
    assert!(!screen.contains("SRX-RK1-"));

    app.set_airgap_posture(
        srx_proto::EgressTier::AirgapLocal,
        srx_proto::HostRadioAdvisory::Clear,
    );
    let airgap_screen = draw_text(&app, 140, 32);
    assert!(airgap_screen.contains("ID:LOCAL-ONLY"));
    assert!(airgap_screen.contains("Airgap Local-Only"));
    emit_receipt("J17", "j17_tui_identity");
}
