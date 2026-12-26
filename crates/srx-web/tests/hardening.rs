//! Security hardening regression tests for `srx-web` static asset confinement and origin checks.

use srx_web::{WebSecurityConfig, WebServer};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static DIR_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "srx-web-harden-{label}-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn send_raw_http(addr: std::net::SocketAddr, request: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect {addr}: {e}"));
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    stream
        .write_all(request.as_bytes())
        .unwrap_or_else(|e| panic!("write request: {e}"));
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    let status = resp
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(0);
    (status, resp)
}

#[cfg(unix)]
#[test]
fn static_asset_server_rejects_intermediate_symlink_dir_and_direct_symlink() {
    use std::os::unix::fs::symlink;

    let root = temp_dir("symlinks");
    let assets_real = root.join("assets").join("real");
    fs::create_dir_all(&assets_real).unwrap_or_else(|e| panic!("mkdir assets/real: {e}"));
    let ok_css = assets_real.join("ok.css");
    fs::write(&ok_css, b"body { color: black; }").unwrap_or_else(|e| panic!("write ok.css: {e}"));
    symlink(&assets_real, root.join("assets").join("symdir"))
        .unwrap_or_else(|e| panic!("symlink symdir: {e}"));
    symlink(&ok_css, root.join("assets").join("direct.css"))
        .unwrap_or_else(|e| panic!("symlink direct.css: {e}"));

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: Some(root.clone()),
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind web server: {e}")));
    let addr = server.local_addr();

    let srv = Arc::clone(&server);
    let handle = thread::spawn(move || {
        for _ in 0..3 {
            let _ = srv.serve_once();
        }
    });

    let (status_ok, _) = send_raw_http(
        addr,
        &format!("GET /assets/real/ok.css HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(status_ok, 200);

    let (status_dir_sym, _) = send_raw_http(
        addr,
        &format!("GET /assets/symdir/ok.css HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(status_dir_sym, 403);

    let (status_file_sym, _) = send_raw_http(
        addr,
        &format!("GET /assets/direct.css HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(status_file_sym, 403);

    let _ = handle.join();
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn static_asset_server_rejects_oversize_and_cross_origin_post() {
    let root = temp_dir("oversize-csrf");
    let assets = root.join("assets");
    fs::create_dir_all(&assets).unwrap_or_else(|e| panic!("mkdir assets: {e}"));
    let huge = assets.join("huge.bin");
    let file = File::create(&huge).unwrap_or_else(|e| panic!("create huge.bin: {e}"));
    file.set_len(16 * 1024 * 1024 + 1)
        .unwrap_or_else(|e| panic!("set_len huge.bin: {e}"));
    drop(file);

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: Some(root.clone()),
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind web server: {e}")));
    let addr = server.local_addr();

    let srv = Arc::clone(&server);
    let handle = thread::spawn(move || {
        for _ in 0..2 {
            let _ = srv.serve_once();
        }
    });

    let (status_huge, _) = send_raw_http(
        addr,
        &format!("GET /assets/huge.bin HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(status_huge, 413);

    let body = "{}";
    let (status_csrf, _) = send_raw_http(
        addr,
        &format!(
            "POST /api/pair/claim HTTP/1.1\r\nHost: {addr}\r\nOrigin: https://evil.example\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    );
    assert_eq!(status_csrf, 403);

    let _ = handle.join();
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn http_parser_rejects_duplicate_security_headers_and_cross_origin_referer_and_sandboxes_svg() {
    let root = temp_dir("hdr-svg");
    let assets = root.join("assets");
    fs::create_dir_all(&assets).unwrap_or_else(|e| panic!("mkdir assets: {e}"));
    fs::write(
        assets.join("icon.svg"),
        b"<svg xmlns='http://www.w3.org/2000/svg'></svg>",
    )
    .unwrap_or_else(|e| panic!("write icon.svg: {e}"));

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: Some(root.clone()),
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind web server: {e}")));
    let addr = server.local_addr();

    let srv = Arc::clone(&server);
    let handle = thread::spawn(move || {
        for _ in 0..5 {
            let _ = srv.serve_once();
        }
    });

    let (dup_host, _) = send_raw_http(
        addr,
        &format!(
            "GET / HTTP/1.1\r\nHost: {addr}\r\nHost: evil.example\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(dup_host, 400);

    let (dup_origin, _) = send_raw_http(
        addr,
        &format!(
            "POST /api/pair/claim HTTP/1.1\r\nHost: {addr}\r\nOrigin: http://{addr}\r\nOrigin: https://evil.example\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
        ),
    );
    assert_eq!(dup_origin, 400);

    let (bad_referer, _) = send_raw_http(
        addr,
        &format!(
            "POST /api/pair/claim HTTP/1.1\r\nHost: {addr}\r\nReferer: https://evil.example/x\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
        ),
    );
    assert_eq!(bad_referer, 403);

    let (svg_status, svg_resp) = send_raw_http(
        addr,
        &format!("GET /assets/icon.svg HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(svg_status, 200);
    let lower = svg_resp.to_ascii_lowercase();
    assert!(lower.contains("content-type: image/svg+xml"));
    assert!(lower.contains(
        "content-security-policy: default-src 'none'; style-src 'unsafe-inline'; sandbox"
    ));

    let long_slug = "a".repeat(80);
    let (slug_status, _) = send_raw_http(
        addr,
        &format!("GET /r/{long_slug} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(slug_status, 401);

    let _ = handle.join();
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn relay_url_wasm_endpoint_and_audit_hardening() {
    use srx_proto::EgressTier;
    use srx_web::security::{WebAuthState, validate_relay_url};
    use srx_web::wasm_client::{WebEndpointTarget, WebTransportKind, validate_web_endpoint};
    use srx_web::workspace::is_sensitive_path;

    for bad_relay in [
        "https://foo:bar:443",
        "https://evil(1).com",
        "https://..evil.com",
    ] {
        assert!(
            validate_relay_url(bad_relay, EgressTier::InternetRelay).is_err(),
            "expected relay rejection for {bad_relay}"
        );
    }
    assert!(
        validate_relay_url(
            "https://relay.sharbh.dev:8443/v1",
            EgressTier::InternetRelay
        )
        .is_ok()
    );
    assert!(validate_relay_url("https://[::1]:8443/relay", EgressTier::InternetRelay).is_ok());

    let pinned = vec!["https://relay.example.com".to_owned()];
    for (transport, bad_url) in [
        (WebTransportKind::WebSocket, "ws://127.0.0.1:0"),
        (WebTransportKind::WebSocket, "ws://localhost:abc"),
        (WebTransportKind::WebSocket, "ws://[127.0.0.1]:8080"),
        (
            WebTransportKind::WebTransport,
            "https://relay.example.com/../../admin",
        ),
    ] {
        let target = WebEndpointTarget {
            transport,
            url: bad_url.to_owned(),
            cert_validity_days: Some(7),
            authenticated_session: true,
            register_service_worker: false,
        };
        assert!(
            validate_web_endpoint(&target, EgressTier::InternetRelay, &pinned).is_err(),
            "expected endpoint rejection for {bad_url}"
        );
    }

    let ok_ws = WebEndpointTarget {
        transport: WebTransportKind::WebSocket,
        url: "ws://127.0.0.1:8443/ws".to_owned(),
        cert_validity_days: None,
        authenticated_session: true,
        register_service_worker: false,
    };
    assert!(validate_web_endpoint(&ok_ws, EgressTier::AirgapLocal, &pinned).is_ok());

    let ok_wt = WebEndpointTarget {
        transport: WebTransportKind::WebTransport,
        url: "https://relay.example.com/v1".to_owned(),
        cert_validity_days: Some(7),
        authenticated_session: true,
        register_service_worker: false,
    };
    assert!(validate_web_endpoint(&ok_wt, EgressTier::InternetRelay, &pinned).is_ok());

    let mut auth = WebAuthState::new();
    auth.record_audit(
        1,
        "kind\u{202E}\x07",
        "Operator\u{202E}\n",
        "target\u{202E}\x1b",
        "OK\u{202E}\r",
    );
    let events = auth.recent_audit(1);
    assert_eq!(events.len(), 1);
    assert!(!events[0].kind.contains('\u{202E}') && !events[0].kind.contains('\x07'));
    assert!(!events[0].actor_role.contains('\u{202E}') && !events[0].actor_role.contains('\n'));
    assert!(!events[0].target.contains('\u{202E}') && !events[0].target.contains('\x1b'));
    assert!(!events[0].verdict.contains('\u{202E}') && !events[0].verdict.contains('\r'));

    for sensitive in [
        ".kube/config",
        ".docker/config.json",
        "service-account.json",
        ".zsh_history",
    ] {
        assert!(
            is_sensitive_path(sensitive),
            "expected sensitive path block for {sensitive}"
        );
    }
}

#[cfg(unix)]
#[test]
fn workspace_fifo_does_not_block_and_is_rejected() {
    use srx_proto::EgressTier;
    use srx_web::workspace::read_workspace_file;
    use std::process::Command;

    let root = temp_dir("fifo");
    let fifo = root.join("pipe.txt");
    let status = Command::new("mkfifo").arg(&fifo).status();
    if !matches!(status, Ok(s) if s.success()) {
        let _ = fs::remove_dir_all(&root);
        return;
    }
    let res = read_workspace_file(&root, "pipe.txt", EgressTier::AirgapLocal);
    assert!(res.is_err());
    let _ = fs::remove_dir_all(&root);
}

// Phase 1 CiTier 1 deterministic HTML/CSS/SVG structural harness helpers (`design/reliability.md`).

fn extract_html_classes(html: &str) -> std::collections::BTreeSet<String> {
    let mut classes = std::collections::BTreeSet::new();
    for needle in ["class=\"", "class='"] {
        let quote = needle.chars().last().unwrap_or('"');
        let mut rest = html;
        while let Some(pos) = rest.find(needle) {
            let after = &rest[pos + needle.len()..];
            if let Some(end) = after.find(quote) {
                for token in after[..end].split_whitespace() {
                    if !token.is_empty() {
                        classes.insert(token.to_owned());
                    }
                }
                rest = &after[end + 1..];
            } else {
                break;
            }
        }
    }
    classes
}

fn css_defines_class(css: &str, class_name: &str) -> bool {
    let target = format!(".{class_name}");
    let bytes = css.as_bytes();
    let tbytes = target.as_bytes();
    let mut start = 0;
    while let Some(rel) = css[start..].find(&target) {
        let idx = start + rel;
        let end = idx + tbytes.len();
        let next_ok = match bytes.get(end) {
            None => true,
            Some(b) => !(b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_'),
        };
        if next_ok {
            return true;
        }
        start = end;
    }
    false
}

fn has_svg_clip_path(svg: &str) -> bool {
    svg.contains("<clipPath") && svg.contains("clip-path=")
}

#[test]
fn phase1_web_structural_harness_baseline() {
    let css = srx_web::ui::build_app_css();
    for class_name in [
        "site-header",
        "ws-nav",
        "code-table",
        "code-txt",
        "mode-switch",
        "audit-row",
    ] {
        assert!(
            css_defines_class(&css, class_name),
            "expected CSS definition for .{class_name}"
        );
    }
    assert!(
        !css_defines_class(&css, "nonexistent-srx-class"),
        "must not match absent class"
    );

    let sample_html = "<div class=\"site-header ws-nav\"><span class='mode-switch'></span></div>";
    let classes = extract_html_classes(sample_html);
    assert!(classes.contains("site-header"));
    assert!(classes.contains("ws-nav"));
    assert!(classes.contains("mode-switch"));
    assert_eq!(classes.len(), 3);

    assert!(has_svg_clip_path(
        "<svg><defs><clipPath id=\"c1\"/></defs><g clip-path=\"url(#c1)\"/></svg>"
    ));
    assert!(!has_svg_clip_path(
        "<svg><rect width=\"10\" height=\"10\"/></svg>"
    ));
}
