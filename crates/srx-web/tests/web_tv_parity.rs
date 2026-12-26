//! Integration tests for `t-v03-web-tv-parity`:
//! `srx-web` `wasm32`-clean client runtime, WebGPU `GlyphGrid`, `Canvas2D` fallback,
//! CSP & endpoint policy, `W5` gzip cap, and 10-foot TV directional focus parity.

use srx_kit::{
    BreakpointClass, DpadDir, SurfaceError, TvFocusProfile, WEB_GPU_REINIT_BUDGET_MS,
    WebRenderBackend, canonical_wallboard_grid,
};
use srx_proto::EgressTier;
use srx_web::ui::{PolicyProbeInput, WorkspaceView, render_workspace_page};
use srx_web::{
    Canvas2dDrawOp, DOCUMENT_CSP, DaemonSnapshot, GLYPH_FLAG_BOLD, GLYPH_INSTANCE_STRIDE_BYTES,
    GlyphCell, GlyphGrid, MAX_WEB_BUNDLE_GZIP_BYTES, MAX_WEBTRANSPORT_CERT_DAYS,
    TARGET_WEB_BUNDLE_GZIP_BYTES, TvWallboardView, WebClientRuntime, WebEndpointTarget,
    WebSecurityConfig, WebServer, WebSessionSummary, WebTransportKind, WorkspacePlanBoard,
    build_app_css, render_tv_wallboard, validate_bundle_hygiene, validate_web_endpoint,
    worker_headers,
};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;

struct RawHttpResp {
    status: u16,
    headers: BTreeMap<String, String>,
    body: String,
}

fn send_http(addr: SocketAddr, method: &str, path: &str, body: &str) -> RawHttpResp {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect failed: {e}"));
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write failed: {e}"));
    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    let (head, body_part) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let mut lines = head.lines();
    let status = lines
        .next()
        .unwrap_or("HTTP/1.1 0")
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let mut headers = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
        }
    }
    RawHttpResp {
        status,
        headers,
        body: body_part.to_owned(),
    }
}

fn spawn_one_shot(server: Arc<WebServer>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let _ = server.serve_once();
    })
}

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
    let writer = thread::spawn(move || stdin.write_all(&owned));
    let output = child
        .wait_with_output()
        .unwrap_or_else(|e| panic!("wait gzip: {e}"));
    writer
        .join()
        .unwrap_or_else(|_| panic!("gzip writer thread panicked"))
        .unwrap_or_else(|e| panic!("gzip write failed: {e}"));
    assert!(output.status.success(), "gzip failed");
    output.stdout.len()
}

fn sample_workspace_html() -> String {
    let session = WebSessionSummary {
        session_token: "test-token".to_owned(),
        sas_code: "123-456".to_owned(),
        role: "Operator".to_owned(),
        expires_ns: 1_000_000_000,
        gpu_backend: "webgpu-glyph-grid".to_owned(),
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
    render_workspace_page(&view)
}

#[test]
fn endpoint_policy_enforces_auth_csp_cert_cap_airgap_and_service_worker_ban() {
    let relay = vec![
        "https://relay.sharbh.dev".to_owned(),
        "wss://relay.sharbh.dev".to_owned(),
    ];

    // Document CSP locks connect-src to 'self' and forbids frame ancestors/objects.
    assert!(DOCUMENT_CSP.contains("connect-src 'self'"));
    assert!(DOCUMENT_CSP.contains("frame-ancestors 'none'"));
    assert!(DOCUMENT_CSP.contains("object-src 'none'"));

    let wh_cfg = WebSecurityConfig {
        egress: EgressTier::InternetRelay,
        relay_urls: vec!["wss://relay.sharbh.dev".to_owned()],
        ..WebSecurityConfig::default()
    };
    let wh = worker_headers(&wh_cfg).unwrap_or_else(|e| panic!("worker_headers failed: {e}"));
    assert!(
        wh.iter()
            .any(|(k, v)| k.eq_ignore_ascii_case("content-security-policy")
                && v.contains("wss://relay.sharbh.dev"))
    );

    // ServiceWorker registration is rejected.
    let sw = WebEndpointTarget {
        transport: WebTransportKind::WebTransport,
        url: "https://relay.sharbh.dev/wt".to_owned(),
        cert_validity_days: Some(MAX_WEBTRANSPORT_CERT_DAYS),
        authenticated_session: true,
        register_service_worker: true,
    };
    assert!(validate_web_endpoint(&sw, EgressTier::InternetRelay, &relay).is_err());

    // Unauthenticated endpoints are rejected.
    let unauth = WebEndpointTarget {
        transport: WebTransportKind::WebSocket,
        url: "ws://127.0.0.1:8443/ws".to_owned(),
        cert_validity_days: None,
        authenticated_session: false,
        register_service_worker: false,
    };
    assert!(validate_web_endpoint(&unauth, EgressTier::AirgapLocal, &relay).is_err());

    // WebTransport certificate validity > 14 d or missing is rejected.
    let long_cert = WebEndpointTarget {
        transport: WebTransportKind::WebTransport,
        url: "https://relay.sharbh.dev/wt".to_owned(),
        cert_validity_days: Some(MAX_WEBTRANSPORT_CERT_DAYS + 1),
        authenticated_session: true,
        register_service_worker: false,
    };
    assert!(validate_web_endpoint(&long_cert, EgressTier::InternetRelay, &relay).is_err());

    let missing_cert = WebEndpointTarget {
        cert_validity_days: None,
        ..long_cert.clone()
    };
    assert!(validate_web_endpoint(&missing_cert, EgressTier::InternetRelay, &relay).is_err());

    // AirgapLocal blocks external relays while permitting authenticated loopback WebSocket.
    let valid_wt = WebEndpointTarget {
        transport: WebTransportKind::WebTransport,
        url: "https://relay.sharbh.dev/wt".to_owned(),
        cert_validity_days: Some(14),
        authenticated_session: true,
        register_service_worker: false,
    };
    assert!(validate_web_endpoint(&valid_wt, EgressTier::AirgapLocal, &relay).is_err());
    assert!(validate_web_endpoint(&valid_wt, EgressTier::InternetRelay, &relay).is_ok());

    let unpinned_wt = WebEndpointTarget {
        url: "https://evil.example/wt".to_owned(),
        ..valid_wt.clone()
    };
    assert!(validate_web_endpoint(&unpinned_wt, EgressTier::InternetRelay, &relay).is_err());

    let valid_loopback_ws = WebEndpointTarget {
        transport: WebTransportKind::WebSocket,
        url: "ws://127.0.0.1:8443/ws".to_owned(),
        cert_validity_days: None,
        authenticated_session: true,
        register_service_worker: false,
    };
    assert!(validate_web_endpoint(&valid_loopback_ws, EgressTier::AirgapLocal, &relay).is_ok());

    let remote_insecure_ws = WebEndpointTarget {
        url: "ws://relay.sharbh.dev/ws".to_owned(),
        ..valid_loopback_ws
    };
    assert!(validate_web_endpoint(&remote_insecure_ws, EgressTier::InternetRelay, &relay).is_err());
}

#[test]
fn glyph_grid_packs_webgpu_instances_and_emits_canvas2d_and_dom_fallbacks() {
    let mut grid = GlyphGrid::new(40, 10);
    assert_eq!(grid.cols(), 40);
    assert_eq!(grid.rows(), 10);
    assert_eq!(grid.dirty_row_count(), 0);

    let bold_cell = GlyphCell {
        ch: 'S',
        fg_rgba: [255, 200, 120, 255],
        bg_rgba: [10, 12, 16, 255],
        bold: true,
        italic: false,
        underline: false,
    };
    assert!(grid.set_cell(0, 0, bold_cell));
    assert!(!grid.set_cell(40, 0, bold_cell));
    let wrote = grid.write_str_at(2, 1, "OK!", [48, 209, 88, 255]);
    assert_eq!(wrote, 3);
    assert_eq!(grid.dirty_row_count(), 2);

    let packed = grid.pack_webgpu_glyph_instances();
    assert_eq!(packed.len(), 4 * GLYPH_INSTANCE_STRIDE_BYTES);
    let col0 = u16::from_le_bytes([packed[0], packed[1]]);
    let row0 = u16::from_le_bytes([packed[2], packed[3]]);
    let cp0 = u32::from_le_bytes([packed[4], packed[5], packed[6], packed[7]]);
    let flags0 = u32::from_le_bytes([packed[16], packed[17], packed[18], packed[19]]);
    assert_eq!(
        (col0, row0, cp0, flags0),
        (0, 0, 'S' as u32, GLYPH_FLAG_BOLD)
    );

    let ops = grid.build_canvas2d_commands();
    assert!(ops.contains(&Canvas2dDrawOp::DrawGlyphRun {
        col: 2,
        row: 1,
        text: "OK!".to_owned(),
        fg_rgba: [48, 209, 88, 255],
    }));

    let lines = grid.render_dom_accessibility_lines();
    assert_eq!(lines, vec!["S".to_owned(), "  OK!".to_owned()]);

    grid.clear_dirty();
    assert_eq!(grid.dirty_row_count(), 0);
}

#[test]
fn w5_bundle_hygiene_breakpoints_and_webgpu_failover_pass() {
    let mut rt = WebClientRuntime::new(390, 844, true, false);
    assert_eq!(rt.breakpoint, BreakpointClass::Compact);
    assert!(rt.authorize_mutation().is_ok());

    rt.resize(768, 1024);
    assert_eq!(rt.breakpoint, BreakpointClass::Medium);

    rt.resize(1440, 900);
    assert_eq!(rt.breakpoint, BreakpointClass::Expanded);

    assert_eq!(
        rt.on_gpu_device_lost(WEB_GPU_REINIT_BUDGET_MS),
        WebRenderBackend::WebGpu
    );
    assert_eq!(
        rt.on_gpu_device_lost(WEB_GPU_REINIT_BUDGET_MS),
        WebRenderBackend::Canvas2dFallback
    );
    assert!(rt.failover.session_auth_intact);
    assert!(rt.failover.manifest_intact);

    let ws_html = sample_workspace_html();
    let plan_board = WorkspacePlanBoard::default();
    let daemon = DaemonSnapshot::default();
    let tv_html = render_tv_wallboard(&TvWallboardView {
        egress: EgressTier::AirgapLocal,
        workspace_label: "sharbh",
        active_sessions: 1,
        plan_board: &plan_board,
        daemon: &daemon,
        disconnected_secs: 0,
        refresh_secs: Some(10),
        focus_tile: 1,
        oled_minute_tick: 0,
    });
    let css = build_app_css();
    let combined = format!("{ws_html}\n{tv_html}\n{css}");

    validate_bundle_hygiene(&combined).unwrap_or_else(|e| panic!("hygiene failed: {e}"));
    for forbidden in [
        "localStorage",
        "sessionStorage",
        "IndexedDB",
        "document.cookie",
        "ServiceWorker",
        "wgpu",
        "naga",
        "vello",
    ] {
        assert!(
            validate_bundle_hygiene(&format!("console.log({forbidden})")).is_err(),
            "expected hygiene failure for {forbidden}"
        );
    }

    let lower = combined.to_ascii_lowercase();
    assert!(lower.contains("<header"));
    assert!(lower.contains("<main"));
    assert!(lower.contains("<footer"));
    assert!(lower.contains("data-srx-render-fallback=\"canvas2d-dom\""));

    let gz = gzip_len(combined.as_bytes());
    assert!(gz > 0);
    assert!(gz <= MAX_WEB_BUNDLE_GZIP_BYTES);
    assert!(gz <= TARGET_WEB_BUNDLE_GZIP_BYTES);
}

#[test]
fn ten_foot_tv_focus_parity_matches_live_web_server_and_rejects_mutations() {
    let grid = canonical_wallboard_grid();
    assert!(grid.verify_dpad_reachability());

    let mut rt = WebClientRuntime::new(1920, 1080, true, true);
    assert_eq!(rt.authorize_mutation(), Err(SurfaceError::TvKioskReadOnly));
    assert_eq!(rt.step_tv_focus(DpadDir::Right), Some(2));
    assert_eq!(rt.step_tv_focus(DpadDir::Down), Some(4));
    assert_eq!(rt.step_tv_focus(DpadDir::Left), Some(3));
    assert_eq!(rt.step_tv_focus(DpadDir::Up), Some(1));

    // Verify stale > 60 s badge escalation and zero-JS/zero-form SSR on render_tv_wallboard.
    let plan_board = WorkspacePlanBoard::default();
    let daemon = DaemonSnapshot::default();
    let stale_html = render_tv_wallboard(&TvWallboardView {
        egress: EgressTier::AirgapLocal,
        workspace_label: "sharbh",
        active_sessions: 0,
        plan_board: &plan_board,
        daemon: &daemon,
        disconnected_secs: 61,
        refresh_secs: None,
        focus_tile: 2,
        oled_minute_tick: 5,
    });
    assert!(stale_html.contains("STALE"));
    assert!(stale_html.contains("data-tv-active-tile=\"2\""));
    assert!(stale_html.contains("data-tv-overscan-rect=\"96,54,1728,972\""));
    assert!(stale_html.contains("data-dpad-left=\"1\""));
    assert!(stale_html.contains("data-dpad-down=\"4\""));
    assert!(!stale_html.to_ascii_lowercase().contains("<script"));
    assert!(!stale_html.to_ascii_lowercase().contains("<form"));

    // Verify live HTTP /tv and /?mode=tv directional navigation + read-only POST rejection.
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind failed: {e}")));
    let addr = server.local_addr();

    let h = spawn_one_shot(Arc::clone(&server));
    let tv_step = send_http(addr, "GET", "/tv?focus=1&dir=right&refresh=15", "");
    let _ = h.join();
    assert_eq!(tv_step.status, 200);
    assert!(tv_step.headers.contains_key("content-security-policy"));
    assert!(tv_step.body.contains("data-tv-active-tile=\"2\""));
    assert!(tv_step.body.contains("href=\"/tv?focus=4&refresh=15\""));
    assert!(
        tv_step
            .body
            .contains("data-tv-overscan-rect=\"96,54,1728,972\"")
    );

    let h = spawn_one_shot(Arc::clone(&server));
    let mode_tv_step = send_http(addr, "GET", "/?mode=tv&focus=2&dir=down", "");
    let _ = h.join();
    assert_eq!(mode_tv_step.status, 200);
    assert!(mode_tv_step.body.contains("data-tv-active-tile=\"4\""));
    assert!(mode_tv_step.body.contains("data-dpad-up=\"2\""));
    assert!(mode_tv_step.body.contains("data-dpad-left=\"3\""));

    let mut expected = TvFocusProfile::wallboard_1080p();
    assert!(expected.focus_tile(2));
    assert_eq!(expected.step(DpadDir::Down), Some(4));
    assert!(
        mode_tv_step
            .body
            .contains(&format!("data-tv-active-tile=\"{}\"", expected.active_tile))
    );

    // Both POST /tv and POST /?mode=tv fail closed with 403 Forbidden (INV-SURF-10).
    let h = spawn_one_shot(Arc::clone(&server));
    let post_tv = send_http(addr, "POST", "/tv", "action=mutate");
    let _ = h.join();
    assert_eq!(post_tv.status, 403);

    let h = spawn_one_shot(Arc::clone(&server));
    let post_mode_tv = send_http(addr, "POST", "/?mode=tv", "action=mutate");
    let _ = h.join();
    assert_eq!(post_mode_tv.status, 403);
}
