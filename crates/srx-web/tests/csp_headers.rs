//! Fast (< 1 s) integration tests for `STATIC_NO_JS_CSP`, `DOCUMENT_CSP`, and `EDITOR_DOCUMENT_CSP`.

use srx_proto::EgressTier;
use srx_web::{
    DOCUMENT_CSP, EDITOR_DOCUMENT_CSP, STATIC_NO_JS_CSP, WebSecurityConfig, WebServer,
    document_headers, editor_document_headers, worker_headers,
};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::thread;

fn send_get(addr: std::net::SocketAddr, path: &str) -> (u16, BTreeMap<String, String>) {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect failed: {e}"));
    let req = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write failed: {e}"));
    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    let (head, _) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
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
    (status, headers)
}

#[test]
fn static_no_js_and_editor_csp_constants_and_header_builders() {
    assert_eq!(DOCUMENT_CSP, STATIC_NO_JS_CSP);
    assert!(STATIC_NO_JS_CSP.contains("default-src 'none'"));
    assert!(STATIC_NO_JS_CSP.contains("script-src 'none'"));
    assert!(STATIC_NO_JS_CSP.contains("frame-ancestors 'none'"));
    assert!(STATIC_NO_JS_CSP.contains("object-src 'none'"));
    assert!(!STATIC_NO_JS_CSP.contains("'wasm-unsafe-eval'"));

    assert!(EDITOR_DOCUMENT_CSP.contains("script-src 'self' 'wasm-unsafe-eval'"));
    assert!(EDITOR_DOCUMENT_CSP.contains("frame-ancestors 'none'"));

    let doc_csp = document_headers()
        .into_iter()
        .find(|(k, _)| *k == "Content-Security-Policy")
        .map(|(_, v)| v);
    assert_eq!(doc_csp.as_deref(), Some(STATIC_NO_JS_CSP));

    let editor_csp = editor_document_headers()
        .into_iter()
        .find(|(k, _)| *k == "Content-Security-Policy")
        .map(|(_, v)| v);
    assert_eq!(editor_csp.as_deref(), Some(EDITOR_DOCUMENT_CSP));

    let airgap = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: None,
        workspace_dir: None,
        state_dir: None,
        relay_urls: vec!["https://relay.example.com".to_owned()],
        egress: EgressTier::AirgapLocal,
        allow_remote: false,
        surface_config_path: None,
    };
    assert!(worker_headers(&airgap).is_err());

    let relay = WebSecurityConfig {
        egress: EgressTier::InternetRelay,
        relay_urls: vec!["wss://relay.example.com:443/ws".to_owned()],
        ..airgap
    };
    let w_hdrs = worker_headers(&relay).unwrap_or_else(|e| panic!("worker_headers failed: {e}"));
    let w_csp = w_hdrs
        .into_iter()
        .find(|(k, _)| *k == "Content-Security-Policy")
        .map(|(_, v)| v);
    assert!(
        w_csp
            .as_deref()
            .is_some_and(|c| c.contains("connect-src 'self' wss://relay.example.com:443/ws"))
    );
}

#[test]
fn live_routes_serve_static_no_js_csp_and_editor_csp() {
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

    let h1 = {
        let srv = Arc::clone(&server);
        thread::spawn(move || {
            let _ = srv.serve_once();
        })
    };
    let (status_root, hdrs_root) = send_get(addr, "/");
    let _ = h1.join();
    assert_eq!(status_root, 200);
    assert_eq!(
        hdrs_root.get("content-security-policy").map(String::as_str),
        Some(STATIC_NO_JS_CSP)
    );

    let h2 = {
        let srv = Arc::clone(&server);
        thread::spawn(move || {
            let _ = srv.serve_once();
        })
    };
    let (status_editor, hdrs_editor) = send_get(addr, "/editor");
    let _ = h2.join();
    assert_eq!(status_editor, 200);
    assert_eq!(
        hdrs_editor
            .get("content-security-policy")
            .map(String::as_str),
        Some(EDITOR_DOCUMENT_CSP)
    );
}
