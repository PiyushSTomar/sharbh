#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` Antigravity E2E suite for `srx-relay` HTTP Gateway.

#[cfg(unix)]
mod unix_antigravity_relay_tests {
    use serde_json::{Value, json};
    use srx_relay::{GatewayConfig, serve_gateway};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::sync::Arc;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::Notify;

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            % 1_000_000_000;
        let dir = std::env::temp_dir().join(format!("srx-ag-rel-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        dir
    }

    fn find_srxd() -> PathBuf {
        let relay_bin = Path::new(env!("CARGO_BIN_EXE_srx-relay"));
        if let Some(dir) = relay_bin.parent() {
            for cand in [
                dir.join("srxd"),
                dir.parent().map(|p| p.join("srxd")).unwrap_or_default(),
            ] {
                if cand.is_file() {
                    return cand;
                }
            }
        }
        panic!("missing sibling srxd binary (run `cargo build -p srxd --bin srxd`)");
    }

    async fn http_raw(port: u16, raw: &str) -> (String, String) {
        let mut s = TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap_or_else(|e| panic!("connect: {e}"));
        s.write_all(raw.as_bytes())
            .await
            .unwrap_or_else(|e| panic!("write: {e}"));
        let mut out = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(5), s.read_to_end(&mut out))
            .await
            .unwrap_or_else(|_| panic!("http read timeout for: {raw}"));
        let text = String::from_utf8_lossy(&out).into_owned();
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        (head.to_owned(), body.to_owned())
    }

    async fn http_get(port: u16, path: &str, token: &str) -> (String, String) {
        let raw = format!(
            "GET {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\n\r\n"
        );
        http_raw(port, &raw).await
    }

    async fn http_post(port: u16, path: &str, token: &str, body: &str) -> (String, String) {
        let raw = format!(
            "POST {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        http_raw(port, &raw).await
    }

    #[tokio::test]
    async fn live_relay_antigravity_routes_clamping_vault_block_and_kiosk_deny() {
        let srxd_bin = find_srxd();
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");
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
        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(10);
        while !sock.exists() && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(sock.exists(), "srxd client.sock did not appear");

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap_or_else(|e| panic!("bind: {e}"));
        let port = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("local_addr: {e}"))
            .port();
        let root_token = "relay-antigravity-root-token";
        let cfg = GatewayConfig {
            listen_addr: format!("127.0.0.1:{port}"),
            state_dir: state_dir.clone(),
            bearer_token: Some(root_token.to_owned()),
            allow_lan: false,
            allowed_origin: None,
        };
        let shutdown = Arc::new(Notify::new());
        let srv = tokio::spawn(serve_gateway(cfg, listener, Arc::clone(&shutdown)));

        // 1. Settings GET/POST + untrusted tighten-only clamping
        let (h, b) = http_get(port, "/api/v1/settings/antigravity", root_token).await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let sj: Value = serde_json::from_str(&b).unwrap_or_default();
        assert_eq!(sj["preset"], "request_review");

        let (h, b) = http_post(
            port,
            "/api/v1/settings/antigravity",
            root_token,
            r#"{"preset":"auto","sandbox_enabled":false,"project_scoped":true,"trusted_workspace":false}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let sj: Value = serde_json::from_str(&b).unwrap_or_default();
        assert_eq!(sj["preset"], "request_review");
        assert_eq!(sj["sandbox_enabled"], true);

        // 2. Subagents spawn -> list -> message -> kill
        let (h, b) = http_post(
            port,
            "/api/v1/subagents/spawn",
            root_token,
            r#"{"type_name":"research","role":"Relay Probe","prompt":"Inspect docs","workspace_mode":"inherit"}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let sa: Value = serde_json::from_str(&b).unwrap_or_default();
        let sa_id = sa["conversation_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(!sa_id.is_empty());

        let (h, b) = http_get(port, "/api/v1/subagents", root_token).await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains(&sa_id),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/subagents/message",
            root_token,
            &json!({ "conversation_id": sa_id, "message": "Status check" }).to_string(),
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"inbox_len\":2"),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/subagents/kill",
            root_token,
            &json!({ "conversation_id": sa_id, "kill_all": false }).to_string(),
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"killed_count\":1"),
            "{h} {b}"
        );

        // 3. Schedules create -> list -> toggle -> run-now -> delete
        let (h, b) = http_post(
            port,
            "/api/v1/schedules",
            root_token,
            r#"{"repo_root":".","cron_expr":"0 * * * *","prompt_text":"Relay audit","enabled":true}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let sc: Value = serde_json::from_str(&b).unwrap_or_default();
        let sc_id = sc["automation_id"].as_str().unwrap_or_default().to_owned();
        assert!(!sc_id.is_empty());

        let (h, b) = http_get(port, "/api/v1/schedules", root_token).await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains(&sc_id),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/schedules/toggle",
            root_token,
            &json!({ "automation_id": sc_id, "enabled": false }).to_string(),
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"enabled\":false"),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/schedules/run-now",
            root_token,
            &json!({ "automation_id": sc_id }).to_string(),
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");

        let (h, b) = http_post(
            port,
            "/api/v1/schedules/delete",
            root_token,
            &json!({ "automation_id": sc_id }).to_string(),
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");

        // 4. Customizations + /learn draft -> bad digest rejected -> confirmed apply
        let (h, b) = http_get(port, "/api/v1/customizations", root_token).await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"rules\""),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/learn/draft",
            root_token,
            r#"{"kind":"rule","slug":"relay-note","title":"Relay Note","body":"Keep relay safe."}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let dj: Value = serde_json::from_str(&b).unwrap_or_default();
        let md = dj["markdown"].as_str().unwrap_or_default().to_owned();
        let sha = dj["content_sha256_hex"]
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let (h, _b) = http_post(
            port,
            "/api/v1/learn/apply",
            root_token,
            &json!({
                "kind": "rule",
                "slug": "relay-note",
                "markdown": md,
                "confirmed_sha256_hex": "0".repeat(64)
            })
            .to_string(),
        )
        .await;
        assert!(
            !h.starts_with("HTTP/1.1 200 OK"),
            "bad digest must fail: {h}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/learn/apply",
            root_token,
            &json!({
                "kind": "rule",
                "slug": "relay-note",
                "markdown": md,
                "confirmed_sha256_hex": sha
            })
            .to_string(),
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        assert!(work_dir.join(".agents/rules/relay-note.md").is_file());

        // 5. Browser open -> navigate (vault domain blocked) -> snapshot
        let (h, b) = http_post(
            port,
            "/api/v1/browser/open",
            root_token,
            r#"{"profile":"default","preview_proxy_only":true,"allow_downloads":false}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");

        let (h, b) = http_post(
            port,
            "/api/v1/browser/navigate",
            root_token,
            r#"{"profile":"default","url":"https://1password.com/login","elements":[]}"#,
        )
        .await;
        assert!(
            !h.starts_with("HTTP/1.1 200 OK"),
            "vault domain must block: {h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/browser/snapshot",
            root_token,
            r#"{"profile":"default","max_tokens":1500}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"elements\""),
            "{h} {b}"
        );

        // 6. Usage summary
        let (h, b) = http_get(port, "/api/v1/usage", root_token).await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"active_model\""),
            "{h} {b}"
        );

        // 7. TV kiosk paired device is read-only and denied on mutations
        let (tv_h, tv_b) = http_post(
            port,
            "/api/v1/pairs",
            root_token,
            r#"{"surface":"tv","ttl_secs":120}"#,
        )
        .await;
        assert!(tv_h.starts_with("HTTP/1.1 200 OK"), "{tv_h} {tv_b}");
        let tv_j: Value = serde_json::from_str(&tv_b).unwrap_or_default();
        let dev_id = tv_j["id"].as_str().unwrap_or_default().to_owned();
        let tv_tok = tv_j["ticket_code"].as_str().unwrap_or_default().to_owned();
        let (ap_h, ap_b) = http_post(
            port,
            "/api/v1/pairs/approve",
            root_token,
            &json!({ "device_id": dev_id, "approve": true, "actor": "test" }).to_string(),
        )
        .await;
        assert!(ap_h.starts_with("HTTP/1.1 200 OK"), "{ap_h} {ap_b}");

        let (k_get, _kb) = http_get(port, "/api/v1/settings/antigravity", &tv_tok).await;
        assert!(k_get.starts_with("HTTP/1.1 200 OK"), "{k_get}");
        let (k_post, _kb) = http_post(
            port,
            "/api/v1/subagents/spawn",
            &tv_tok,
            r#"{"type_name":"research","role":"Blocked","prompt":"Denied","workspace_mode":"inherit"}"#,
        )
        .await;
        assert!(
            k_post.starts_with("HTTP/1.1 403"),
            "tv kiosk must be 403: {k_post}"
        );
        let (k_set, _kb) = http_post(
            port,
            "/api/v1/settings/antigravity",
            &tv_tok,
            r#"{"preset":"strict"}"#,
        )
        .await;
        assert!(
            k_set.starts_with("HTTP/1.1 403"),
            "tv kiosk must be 403: {k_set}"
        );

        shutdown.notify_waiters();
        let _ = srv.await;
        drop(_srxd);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
