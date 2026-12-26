//! Integration tests for Orca parity daemon routes and 0 B JS SSR panel inside `srx-web`.

use srx_proto::EgressTier;
use srx_web::ui::{PolicyProbeInput, WorkspaceView, render_workspace_page};
use srx_web::{
    DaemonSnapshot, WebSecurityConfig, WebServer, WebSessionSummary, WorkspacePlanBoard,
};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::thread;

fn send_http(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: &str,
    bearer: Option<&str>,
) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect: {e}"));
    let auth = bearer
        .map(|t| format!("Authorization: Bearer {t}\r\n"))
        .unwrap_or_default();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write: {e}"));
    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .unwrap_or_else(|e| panic!("read: {e}"));
    let (head, body_part) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let status = head
        .lines()
        .next()
        .unwrap_or("HTTP/1.1 0")
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    (status, body_part.to_owned())
}

fn call_once(
    server: &Arc<WebServer>,
    method: &str,
    path: &str,
    body: &str,
    bearer: Option<&str>,
) -> (u16, String) {
    let srv = Arc::clone(server);
    let h = thread::spawn(move || {
        let _ = srv.serve_once();
    });
    let resp = send_http(server.local_addr(), method, path, body, bearer);
    let _ = h.join();
    resp
}

#[test]
fn orca_routes_enforce_auth_kiosk_readonly_and_zero_js_panel() {
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));

    // Unauthenticated callers fail closed with 401.
    let (st, _) = call_once(&server, "GET", "/api/v1/daemon/tasks?run_id=r1", "", None);
    assert_eq!(st, 401);
    let (st, _) = call_once(&server, "POST", "/api/v1/daemon/workers/start", "{}", None);
    assert_eq!(st, 401);

    // Mint + claim Operator token via single-use handoff path.
    let (mint_st, mint_body) = call_once(
        &server,
        "POST",
        "/api/v1/pair/mint",
        "{\"role\":\"Operator\"}",
        None,
    );
    assert_eq!(mint_st, 200, "mint body: {mint_body}");
    let mint_json: serde_json::Value =
        serde_json::from_str(&mint_body).unwrap_or_else(|e| panic!("mint json: {e}"));
    let op_handoff = mint_json["handoff_path"]
        .as_str()
        .unwrap_or_else(|| panic!("missing handoff_path: {mint_body}"));
    let (claim_st, claim_html) = call_once(&server, "POST", op_handoff, "", None);
    assert_eq!(claim_st, 200, "claim status: {claim_st}");
    let marker = "name=\"session_token\" value=\"";
    let op_start = claim_html
        .find(marker)
        .unwrap_or_else(|| panic!("missing session_token in operator HTML"))
        + marker.len();
    let op_end = claim_html[op_start..]
        .find('"')
        .unwrap_or_else(|| panic!("unterminated session_token in operator HTML"))
        + op_start;
    let op_tok = &claim_html[op_start..op_end];

    // Missing run_id query parameter fails closed with 400.
    let (st, body) = call_once(&server, "GET", "/api/v1/daemon/tasks", "", Some(op_tok));
    assert_eq!(st, 400, "tasks missing run_id: {body}");

    // Mint + claim KioskViewer token via single-use invite handoff.
    let (inv_st, inv_body) = call_once(
        &server,
        "POST",
        "/api/v1/workspace/invite",
        "{\"role\":\"KioskViewer\",\"ttl_secs\":60}",
        Some(op_tok),
    );
    assert_eq!(inv_st, 200, "kiosk invite body: {inv_body}");
    let inv_json: serde_json::Value = serde_json::from_str(&inv_body)
        .unwrap_or_else(|e| panic!("kiosk invite json: {e}: {inv_body}"));
    let handoff = inv_json["handoff_path"]
        .as_str()
        .unwrap_or_else(|| panic!("missing handoff_path: {inv_body}"));
    let (k_claim_st, k_claim_html) = call_once(&server, "POST", handoff, "", None);
    assert_eq!(k_claim_st, 200, "kiosk claim status: {k_claim_st}");
    let start = k_claim_html
        .find(marker)
        .unwrap_or_else(|| panic!("missing session_token in kiosk HTML"))
        + marker.len();
    let end = k_claim_html[start..]
        .find('"')
        .unwrap_or_else(|| panic!("unterminated session_token in kiosk HTML"))
        + start;
    let kiosk_tok = &k_claim_html[start..end];

    // KioskViewer is forbidden (403) on every Orca mutating route.
    for (path, body) in [
        ("/api/v1/daemon/tasks", "{}"),
        ("/api/v1/daemon/tasks/update", "{}"),
        ("/api/v1/daemon/workers/start", "{}"),
        ("/api/v1/daemon/workers/done", "{}"),
        ("/api/v1/daemon/inbox/send", "{}"),
        (
            "/api/v1/daemon/inbox/check",
            "{\"run_id\":\"r1\",\"recipient\":\"@all\",\"mark_read\":true}",
        ),
        ("/api/v1/daemon/gates", "{}"),
    ] {
        let (st, resp) = call_once(&server, "POST", path, body, Some(kiosk_tok));
        assert_eq!(st, 403, "expected 403 for KioskViewer on {path}: {resp}");
    }

    // Read-only inbox check (mark_read: false) passes role gate and hits missing state_dir (400).
    let (st, resp) = call_once(
        &server,
        "POST",
        "/api/v1/daemon/inbox/check",
        "{\"run_id\":\"r1\",\"recipient\":\"@all\",\"mark_read\":false}",
        Some(kiosk_tok),
    );
    assert_eq!(st, 400, "read-only inbox check: {resp}");

    // Workspace SSR HTML contains Orca Parity summary strip with zero <script tags.
    let session = WebSessionSummary {
        session_token: "tok".to_owned(),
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
    let board = WorkspacePlanBoard::default();
    let daemon = DaemonSnapshot::default();
    let probe = PolicyProbeInput::default();
    let html = render_workspace_page(&WorkspaceView {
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
        plan_board: &board,
        daemon: &daemon,
        active_session_output: None,
        worktree_diff: None,
        audit_events: &[],
        probe_form: &probe,
        decision: None,
        minted_invite: None,
        notice: None,
        browser_snapshot: None,
    });
    assert!(html.contains("Orca Parity"));
    assert!(html.contains("srx worktree create"));
    assert!(html.contains("@worktree:"));
    assert!(html.contains("srx import orca"));
    assert!(!html.to_ascii_lowercase().contains("<script"));
}
