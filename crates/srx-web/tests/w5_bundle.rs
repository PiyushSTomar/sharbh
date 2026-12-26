//! Integration tests for `DEF-005` `W5` Web bundle gzip cap, DOM/`Canvas2D` fallback, and failover.

use srx_kit::{WEB_GPU_REINIT_BUDGET_MS, WebGpuFailoverState, WebRenderBackend};
use srx_proto::EgressTier;
use srx_web::ui::{PolicyProbeInput, WorkspaceView, build_app_css, render_workspace_page};
use srx_web::{DaemonSnapshot, WebSessionSummary, WorkspacePlanBoard};
use std::io::Write;
use std::process::{Command, Stdio};

const W5_GZIP_HARD_CAP_BYTES: usize = 2_097_152;
const W5_GZIP_TARGET_BYTES: usize = 1_572_864;

fn gzip_len(bytes: &[u8]) -> usize {
    let mut child = Command::new("gzip")
        .arg("-c")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn gzip: {e}"));
    let mut stdin = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("gzip stdin unavailable"));
    let owned = bytes.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&owned));
    let output = child
        .wait_with_output()
        .unwrap_or_else(|e| panic!("wait gzip: {e}"));
    writer
        .join()
        .unwrap_or_else(|_| panic!("gzip writer thread panicked"))
        .unwrap_or_else(|e| panic!("gzip write failed: {e}"));
    assert!(
        output.status.success(),
        "gzip failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout.len()
}

#[test]
fn w5_web_bundle_respects_gzip_cap_dom_canvas2d_markers_and_failover() {
    let session = WebSessionSummary {
        session_token: "test-token".to_owned(),
        sas_code: "123-456".to_owned(),
        role: "Operator".to_owned(),
        expires_ns: 1_000_000_000,
        gpu_backend: "canvas2d-fallback".to_owned(),
        theme_family: "sharbh".to_owned(),
        theme_slug: "sharbh-dark".to_owned(),
        cvd_safe: false,
        ui_density: srx_kit::UiDensity::Normal,
        morph_profile: "f2".to_owned(),
    };
    let plan_board = WorkspacePlanBoard::default();
    let daemon = DaemonSnapshot::default();
    let probe = PolicyProbeInput::default();
    let view = WorkspaceView {
        egress: EgressTier::AirgapLocal,
        session: &session,
        active_sessions: 1,
        workspace_label: "sharbh",
        current_dir: "",
        entries: &[],
        open_file: None,
        highlight_line: None,
        diff_view: None,
        search_query: "",
        search_scope_dir: false,
        search_hits: &[],
        plan_board: &plan_board,
        daemon: &daemon,
        active_session_output: None,
        worktree_diff: None,
        audit_events: &[],
        probe_form: &probe,
        decision: None,
        minted_invite: None,
        notice: None,
        browser_snapshot: None,
    };

    let html = render_workspace_page(&view);
    let css = build_app_css();
    let combined = format!("{html}\n{css}");
    let gz = gzip_len(combined.as_bytes());
    assert!(gz > 0);
    assert!(
        gz <= W5_GZIP_HARD_CAP_BYTES,
        "W5 gzip payload {gz} exceeds hard cap {W5_GZIP_HARD_CAP_BYTES}"
    );
    assert!(
        gz <= W5_GZIP_TARGET_BYTES,
        "W5 gzip payload {gz} exceeds target {W5_GZIP_TARGET_BYTES}"
    );

    let lower = combined.to_ascii_lowercase();
    assert!(lower.contains("<header"), "missing <header> landmark");
    assert!(lower.contains("<main"), "missing <main> landmark");
    assert!(lower.contains("<footer"), "missing <footer> landmark");
    assert!(
        lower.contains("role=\"group\""),
        "missing accessible group role"
    );
    assert!(
        lower.contains("data-srx-render-fallback=\"canvas2d-dom\""),
        "missing explicit Canvas2D/DOM fallback marker"
    );
    for banned in ["wgpu", "naga", "vello", "tree_sitter_"] {
        assert!(
            !lower.contains(banned),
            "W5 bundle must not embed forbidden token {banned}"
        );
    }

    // Verify double GPUDevice.lost transitions cleanly to Canvas2dFallback within budget.
    let mut failover = WebGpuFailoverState::new(true);
    assert!(failover.on_device_lost(WEB_GPU_REINIT_BUDGET_MS));
    assert_eq!(failover.backend, WebRenderBackend::WebGpu);
    assert!(!failover.on_device_lost(WEB_GPU_REINIT_BUDGET_MS));
    assert_eq!(failover.backend, WebRenderBackend::Canvas2dFallback);
    assert!(failover.session_auth_intact);
    assert!(failover.manifest_intact);
}
