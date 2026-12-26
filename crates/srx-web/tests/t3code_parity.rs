//! RBAC and fail-closed HTTP tests for Checkpoint `0J` T3 Code parity HTML form routes.

use serde_json::Value;
use srx_proto::EgressTier;
use srx_web::{WebSecurityConfig, WebServer};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::thread;

fn send_http(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: &str,
) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect failed: {e}"));
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (k, v) in extra_headers {
        req.push_str(k);
        req.push_str(": ");
        req.push_str(v);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    req.push_str(body);
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write failed: {e}"));
    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .unwrap_or_else(|e| panic!("read failed: {e}"));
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

fn spawn_one_shot(server: Arc<WebServer>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let _ = server.serve_once();
    })
}

fn extract_hidden_token(html: &str) -> String {
    let marker = "name=\"session_token\" value=\"";
    let start = html
        .find(marker)
        .map(|i| i + marker.len())
        .unwrap_or_else(|| panic!("missing session_token input"));
    let end = html[start..].find('"').map(|i| start + i).unwrap_or(start);
    html[start..end].to_owned()
}

fn url_encode_simple(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[test]
fn t3code_html_form_routes_enforce_auth_and_operator_rbac() {
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: None,
        workspace_dir: None,
        state_dir: None,
        relay_urls: Vec::new(),
        egress: EgressTier::AirgapLocal,
        allow_remote: false,
        surface_config_path: None,
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind failed: {e}")));
    let addr = server.local_addr();

    let routes = [
        "/workspace/daemon/thread/queue",
        "/workspace/daemon/thread/handoff",
        "/workspace/daemon/thread/checkpoint",
        "/workspace/daemon/thread/revert",
        "/workspace/daemon/thread/archive",
        "/workspace/daemon/worktree/commit",
        "/workspace/daemon/worktree/push",
        "/workspace/daemon/worktree/pr-draft",
    ];

    // Missing session_token -> 401 SRX-WEB-E03.
    for route in routes {
        let h = spawn_one_shot(Arc::clone(&server));
        let (status, body) = send_http(
            addr,
            "POST",
            route,
            &[("Content-Type", "application/x-www-form-urlencoded")],
            "thread_id=thr-1",
        );
        let _ = h.join();
        assert_eq!(status, 401, "expected 401 for missing token on {route}");
        assert!(
            body.contains("SRX-WEB-E03"),
            "expected SRX-WEB-E03 on {route}"
        );
    }

    // Mint an Operator session, invite an Observer session, and claim it.
    let h = spawn_one_shot(Arc::clone(&server));
    let (_, op_html) = send_http(addr, "POST", "/pair/local", &[], "");
    let _ = h.join();
    let op_tok = extract_hidden_token(&op_html);
    let op_bearer = format!("Bearer {op_tok}");

    let h = spawn_one_shot(Arc::clone(&server));
    let (inv_status, inv_body) = send_http(
        addr,
        "POST",
        "/api/v1/workspace/invite",
        &[
            ("Content-Type", "application/json"),
            ("Authorization", &op_bearer),
        ],
        r#"{"role":"Observer","ttl_secs":60}"#,
    );
    let _ = h.join();
    assert_eq!(inv_status, 200);
    let iv: Value = serde_json::from_str(&inv_body).unwrap_or_else(|e| panic!("{e}"));
    let handoff = iv["handoff_path"].as_str().unwrap_or("").to_owned();

    let h = spawn_one_shot(Arc::clone(&server));
    let (_, obs_html) = send_http(addr, "POST", &handoff, &[], "");
    let _ = h.join();
    let obs_tok = extract_hidden_token(&obs_html);
    let obs_form = format!(
        "session_token={}&thread_id=thr-1&worktree_id=wt-1&checkpoint_id=cp-1&prompt=hi&message=msg",
        url_encode_simple(&obs_tok)
    );

    // Observer session -> 403 SRX-WEB-E05 on every mutating T3 HTML POST route.
    for route in routes {
        let h = spawn_one_shot(Arc::clone(&server));
        let (status, body) = send_http(
            addr,
            "POST",
            route,
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &obs_form,
        );
        let _ = h.join();
        assert_eq!(status, 403, "expected 403 for Observer on {route}");
        assert!(
            body.contains("SRX-WEB-E05"),
            "expected SRX-WEB-E05 on {route}"
        );
    }
}

#[cfg(unix)]
#[test]
fn t3code_web_operator_html_forms_round_trip_live_srxd() {
    use std::path::PathBuf;
    use std::process::{Child, Command};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    struct ChildGuard(Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
    let srxd_bin = exe
        .ancestors()
        .map(|p| p.join("srxd"))
        .find(|p| p.is_file())
        .unwrap_or_else(|| panic!("missing sibling srxd binary (build srxd first)"));

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root: PathBuf = std::env::temp_dir().join(format!("srx-web-t3-live-{nanos}"));
    let state_dir = root.join("state");
    let work_dir = root.join("work");
    let _ = std::fs::create_dir_all(&state_dir);
    let _ = std::fs::create_dir_all(&work_dir);
    let _ = std::fs::write(work_dir.join("README.md"), "# live test\n");
    for args in [
        &["init", "-q"][..],
        &["config", "user.name", "Sharbh Test"][..],
        &["config", "user.email", "test@sharbh.dev"][..],
        &["config", "commit.gpgsign", "false"][..],
        &["add", "README.md"][..],
        &["commit", "-q", "-m", "init"][..],
    ] {
        let status = Command::new("git")
            .current_dir(&work_dir)
            .args(args)
            .status()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(status.success(), "git {args:?} failed");
    }

    let _srxd = ChildGuard(
        Command::new(&srxd_bin)
            .args([
                "--state-dir",
                &state_dir.to_string_lossy(),
                "--workspace",
                &work_dir.to_string_lossy(),
            ])
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
    );
    let sock_path = state_dir.join("client.sock");
    let deadline = Instant::now() + Duration::from_secs(5);
    while !sock_path.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
    assert!(sock_path.exists(), "srxd client.sock did not appear");

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: None,
        workspace_dir: Some(work_dir.clone()),
        state_dir: Some(state_dir.clone()),
        relay_urls: Vec::new(),
        egress: EgressTier::AirgapLocal,
        allow_remote: false,
        surface_config_path: None,
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));
    let addr = server.local_addr();

    let h = spawn_one_shot(Arc::clone(&server));
    let (pair_status, op_html) = send_http(addr, "POST", "/pair/local", &[], "");
    let _ = h.join();
    assert_eq!(pair_status, 200);
    let op_tok = extract_hidden_token(&op_html);
    let tok_enc = url_encode_simple(&op_tok);

    // 1. Create thread via HTML POST form.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, body) = send_http(
        addr,
        "POST",
        "/workspace/daemon/thread/create",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        &format!("session_token={tok_enc}&title=Live+T3+Thread&provider=claude&model=default"),
    );
    let _ = h.join();
    assert_eq!(st, 200);
    assert!(body.contains("alert-ok"), "create failed: {body}");
    assert!(body.contains("Live T3 Thread"));
    assert!(!body.to_ascii_lowercase().contains("<script"));
    assert!(!body.contains("style=\""));

    let marker = "name=\"thread_id\" value=\"";
    let t_start = body
        .find(marker)
        .map(|i| i + marker.len())
        .unwrap_or_else(|| panic!("missing thread_id input"));
    let t_end = body[t_start..]
        .find('"')
        .map(|i| t_start + i)
        .unwrap_or(t_start);
    let tid = url_encode_simple(&body[t_start..t_end]);

    // 2. Swap provider/model.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, body) = send_http(
        addr,
        "POST",
        "/workspace/daemon/thread/model",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        &format!("session_token={tok_enc}&thread_id={tid}&provider=codex&model=o4-mini"),
    );
    let _ = h.join();
    assert_eq!(st, 200);
    assert!(body.contains("codex/o4-mini"));

    // 3. Steer prompt.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, body) = send_http(
        addr,
        "POST",
        "/workspace/daemon/thread/queue",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        &format!("session_token={tok_enc}&thread_id={tid}&mode=steer&prompt=Keep+APIs"),
    );
    let _ = h.join();
    assert_eq!(st, 200);
    assert!(body.contains("Queued steer prompt"));

    // 4. Save checkpoint.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, body) = send_http(
        addr,
        "POST",
        "/workspace/daemon/thread/checkpoint",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        &format!("session_token={tok_enc}&thread_id={tid}&turn_index=1&label=pre-edit"),
    );
    let _ = h.join();
    assert_eq!(st, 200);
    assert!(body.contains("Saved checkpoint"));

    // 5. Handoff to opencode.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, body) = send_http(
        addr,
        "POST",
        "/workspace/daemon/thread/handoff",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        &format!(
            "session_token={tok_enc}&thread_id={tid}&target_provider=opencode&target_model=default"
        ),
    );
    let _ = h.join();
    assert_eq!(st, 200);
    assert!(body.contains("Handed off"));

    // 6. Persist T3 Code settings via HTML POST form against live srxd.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, body) = send_http(
        addr,
        "POST",
        "/workspace/daemon/settings",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        &format!(
            "session_token={tok_enc}&default_thread_provider=codex&default_thread_env_mode=local&default_prompt_delivery=queue&default_pr_base_branch=develop&control_plane_port_offset=10"
        ),
    );
    let _ = h.join();
    assert_eq!(st, 200);
    assert!(body.contains("alert-ok"), "settings save failed: {body}");
    assert!(body.contains("Control-Plane: 127.0.0.1:3783"));
    assert!(body.contains("Default Provider: codex"));
    assert!(body.contains("Default Env: local"));
    assert!(body.contains("Prompt Mode: queue"));
    assert!(body.contains("PR Base: develop"));
    assert!(body.contains("<option value=\"codex\" selected>codex</option>"));
    assert!(body.contains("<option value=\"local\" selected>local</option>"));
    assert!(body.contains("<option value=\"queue\" selected>queue</option>"));

    // 6b. Create a thread using env_mode=local via HTML POST form.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, body) = send_http(
        addr,
        "POST",
        "/workspace/daemon/thread/create",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        &format!(
            "session_token={tok_enc}&title=Local+Env+Thread&provider=codex&model=default&env_mode=local"
        ),
    );
    let _ = h.join();
    assert_eq!(st, 200);
    assert!(body.contains("Local Env Thread"));
    assert!(body.contains("env=Local"));
    assert!(body.contains("id=\"t3-pf-all\""));
    assert!(body.contains("id=\"t3-pf-codex\""));
    assert!(body.contains("class=\"t3-thread-item\" data-provider=\"codex\""));

    // 7. Archive thread.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, body) = send_http(
        addr,
        "POST",
        "/workspace/daemon/thread/archive",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        &format!("session_token={tok_enc}&thread_id={tid}"),
    );
    let _ = h.join();
    assert_eq!(st, 200);
    assert!(body.contains("Archived thread"));
    assert!(!body.to_ascii_lowercase().contains("<script"));
    assert!(!body.contains("style=\""));

    let _ = std::fs::remove_dir_all(&root);
}

fn send_http_with_headers(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
) -> (u16, std::collections::BTreeMap<String, String>, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect failed: {e}"));
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
    for (k, v) in extra_headers {
        req.push_str(k);
        req.push_str(": ");
        req.push_str(v);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write failed: {e}"));
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or(raw.len());
    let head = String::from_utf8_lossy(&raw[..split]).into_owned();
    let body = if split + 4 <= raw.len() {
        raw[split + 4..].to_vec()
    } else {
        Vec::new()
    };
    let mut lines = head.lines();
    let status = lines
        .next()
        .unwrap_or("HTTP/1.1 0")
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let mut headers = std::collections::BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
        }
    }
    (status, headers, body)
}

#[test]
fn editor_island_uses_live_routes_and_split_csp() {
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: None,
        workspace_dir: None,
        state_dir: None,
        relay_urls: Vec::new(),
        egress: EgressTier::AirgapLocal,
        allow_remote: false,
        surface_config_path: None,
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind failed: {e}")));
    let addr = server.local_addr();

    let h = spawn_one_shot(Arc::clone(&server));
    let (st_home, h_home, _) = send_http_with_headers(addr, "GET", "/", &[]);
    let _ = h.join();
    assert_eq!(st_home, 200);
    assert_eq!(
        h_home.get("content-security-policy").map(String::as_str),
        Some(srx_web::DOCUMENT_CSP)
    );
    assert!(srx_web::DOCUMENT_CSP.contains("script-src 'none'"));
    assert!(srx_web::DOCUMENT_CSP.contains("img-src 'self'"));

    let h = spawn_one_shot(Arc::clone(&server));
    let (st_ed, h_ed, b_ed) = send_http_with_headers(addr, "GET", "/editor?path=src/lib.rs", &[]);
    let _ = h.join();
    assert_eq!(st_ed, 200);
    assert_eq!(
        h_ed.get("content-security-policy").map(String::as_str),
        Some(srx_web::EDITOR_DOCUMENT_CSP)
    );
    let html = String::from_utf8_lossy(&b_ed);
    assert!(html.contains("/assets/app.css"));
    assert!(!html.contains("href=\"/app.css\""));
    assert!(!html.contains("href=\"/diff\""));
    assert!(!html.contains("href=\"/plan\""));
}

#[test]
fn media_blob_route_enforces_auth_raster_allowlist_and_sandbox_headers() {
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("srx-web-media-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let png_bytes: Vec<u8> = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01".to_vec();
    std::fs::write(root.join("ok.png"), &png_bytes).unwrap_or_else(|e| panic!("write png: {e}"));
    std::fs::write(
        root.join("bad.svg"),
        b"<svg xmlns='http://www.w3.org/2000/svg'></svg>",
    )
    .unwrap_or_else(|e| panic!("write svg: {e}"));
    std::fs::write(root.join("fake.png"), b"<svg></svg>")
        .unwrap_or_else(|e| panic!("write fake: {e}"));

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: None,
        workspace_dir: Some(root.clone()),
        state_dir: None,
        relay_urls: Vec::new(),
        egress: EgressTier::AirgapLocal,
        allow_remote: false,
        surface_config_path: None,
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind failed: {e}")));
    let addr = server.local_addr();

    // Missing Bearer token -> 401.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, _, _) = send_http_with_headers(addr, "GET", "/api/v1/media/blob?path=ok.png", &[]);
    let _ = h.join();
    assert_eq!(st, 401);

    // Mint an Operator session token via local loopback pairing.
    let h = spawn_one_shot(Arc::clone(&server));
    let (_, op_html) = send_http(addr, "POST", "/pair/local", &[], "");
    let _ = h.join();
    let op_tok = extract_hidden_token(&op_html);
    let op_bearer = format!("Bearer {op_tok}");
    let auth_hdr = [("Authorization", op_bearer.as_str())];

    // Valid PNG -> 200 with sandbox CSP and nosniff.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, hdrs, body) =
        send_http_with_headers(addr, "GET", "/api/v1/media/blob?path=ok.png", &auth_hdr);
    let _ = h.join();
    assert_eq!(st, 200);
    assert_eq!(
        hdrs.get("content-type").map(String::as_str),
        Some("image/png")
    );
    assert_eq!(
        hdrs.get("content-security-policy").map(String::as_str),
        Some("sandbox")
    );
    assert_eq!(
        hdrs.get("x-content-type-options").map(String::as_str),
        Some("nosniff")
    );
    assert_eq!(body, png_bytes);

    // SVG extension -> 403.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, _, _) =
        send_http_with_headers(addr, "GET", "/api/v1/media/blob?path=bad.svg", &auth_hdr);
    let _ = h.join();
    assert_eq!(st, 403);

    // Fake .png containing SVG bytes -> 403.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, _, _) =
        send_http_with_headers(addr, "GET", "/api/v1/media/blob?path=fake.png", &auth_hdr);
    let _ = h.join();
    assert_eq!(st, 403);

    // Traversal -> 403.
    let h = spawn_one_shot(Arc::clone(&server));
    let (st, _, _) = send_http_with_headers(
        addr,
        "GET",
        "/api/v1/media/blob?path=../escape.png",
        &auth_hdr,
    );
    let _ = h.join();
    assert_eq!(st, 403);

    let _ = std::fs::remove_dir_all(&root);
}
