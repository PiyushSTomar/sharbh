#![forbid(unsafe_code)]

//! Live `srxd` + `srx-relay` gateway E2E test for `/api/v1/identity/*` routes.

#[cfg(unix)]
mod unix_identity_gateway_tests {
    use serde_json::{Value, json};
    use srx_relay::{GatewayConfig, serve_gateway};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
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

    fn short_temp_dir(tag: &str) -> Result<PathBuf, std::io::Error> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
            % 1_000_000;
        let dir = std::env::temp_dir().join(format!("rg-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn find_srxd() -> Option<PathBuf> {
        let relay_bin = Path::new(env!("CARGO_BIN_EXE_srx-relay"));
        let dir = relay_bin.parent()?;
        let candidate = dir.join("srxd");
        if candidate.is_file() {
            return Some(candidate);
        }
        let parent_candidate = dir.parent()?.join("srxd");
        if parent_candidate.is_file() {
            return Some(parent_candidate);
        }
        None
    }

    async fn http_raw(
        port: u16,
        raw: &str,
    ) -> Result<(String, String), Box<dyn std::error::Error>> {
        let mut s = TcpStream::connect(("127.0.0.1", port)).await?;
        s.write_all(raw.as_bytes()).await?;
        let mut out = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(5), s.read_to_end(&mut out)).await?;
        let text = String::from_utf8_lossy(&out).into_owned();
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        Ok((head.to_owned(), body.to_owned()))
    }

    async fn http_get(
        port: u16,
        path: &str,
        token: Option<&str>,
    ) -> Result<(String, String), Box<dyn std::error::Error>> {
        let auth = token
            .map(|t| format!("Authorization: Bearer {t}\r\n"))
            .unwrap_or_default();
        let raw = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n{auth}\r\n");
        http_raw(port, &raw).await
    }

    async fn http_post(
        port: u16,
        path: &str,
        token: &str,
        body: &str,
    ) -> Result<(String, String), Box<dyn std::error::Error>> {
        let raw = format!(
            "POST {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        http_raw(port, &raw).await
    }

    #[tokio::test]
    async fn identity_gateway_routes_end_to_end() -> Result<(), Box<dyn std::error::Error>> {
        let srxd_bin = find_srxd().ok_or("sibling srxd binary not built")?;
        let state_dir = short_temp_dir("s")?;
        let work_dir = short_temp_dir("w")?;

        let child = Command::new(&srxd_bin)
            .arg("--state-dir")
            .arg(&state_dir)
            .arg("--workspace")
            .arg(&work_dir)
            .spawn()?;
        let _guard = ChildGuard(child);

        let sock = state_dir.join("client.sock");
        for _ in 0..80 {
            if sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(sock.exists(), "srxd client.sock did not appear");

        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();

        let token = "gw-id-test-token";
        let shutdown = Arc::new(Notify::new());
        let mut cfg = GatewayConfig::loopback(state_dir.clone());
        cfg.listen_addr = format!("127.0.0.1:{port}");
        cfg.bearer_token = Some(token.to_owned());
        let gw_task = tokio::spawn(serve_gateway(cfg, listener, Arc::clone(&shutdown)));

        for _ in 0..40 {
            if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }

        // Unauthenticated request returns 401.
        let (unauth_head, _) = http_get(port, "/api/v1/identity/status", None).await?;
        assert!(unauth_head.contains("401 Unauthorized"));

        // 1. Initially inactive.
        let (head, body) = http_get(port, "/api/v1/identity/status", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let v: Value = serde_json::from_str(&body)?;
        assert_eq!(v["active"], json!(false));

        // 2. Init SrxId with offline Recovery Kit export.
        let (head, body) = http_post(
            port,
            "/api/v1/identity/init",
            token,
            &json!({
                "device_label": "GatewayDesk",
                "export_recovery_kit": true,
                "source_trust_rank": 4,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let init: Value = serde_json::from_str(&body)?;
        let srx_id = init["srx_id"].as_str().ok_or("missing srx_id")?;
        let kit = init["recovery_kit"]
            .as_str()
            .ok_or("missing recovery_kit")?;
        assert!(srx_id.starts_with("srx:id:"));
        assert!(kit.starts_with("SRX-RK1-"));

        // 3. Status active with 1 device.
        let (head, body) = http_get(port, "/api/v1/identity/status", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let st: Value = serde_json::from_str(&body)?;
        assert_eq!(st["active"], json!(true));
        assert_eq!(st["device_count"], json!(1));

        // 4. Add Laptop (vault_mask == 3).
        let laptop_hex = "55".repeat(32);
        let (head, body) = http_post(
            port,
            "/api/v1/identity/devices/add",
            token,
            &json!({
                "node_id_hex": laptop_hex,
                "device_label": "Laptop",
                "surface_kind": 2,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let added: Value = serde_json::from_str(&body)?;
        assert_eq!(added["device"]["vault_mask"], json!(3));

        // 5. Link read-only TV (vault_mask == 1).
        let (head, body) = http_post(
            port,
            "/api/v1/identity/link-tv",
            token,
            &json!({
                "pairing_code": "ABCD-1234",
                "device_label": "TV",
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let tv: Value = serde_json::from_str(&body)?;
        assert_eq!(tv["vault_mask"], json!(1));
        assert_eq!(tv["read_only"], json!(true));

        // 6. List 3 devices.
        let (head, body) = http_get(port, "/api/v1/identity/devices", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let list: Value = serde_json::from_str(&body)?;
        assert_eq!(list["devices"].as_array().map(Vec::len), Some(3));

        // 7. Revoke Laptop rotates both vaults.
        let (head, body) = http_post(
            port,
            "/api/v1/identity/devices/revoke",
            token,
            &json!({
                "node_id_hex": laptop_hex,
                "reason": "lost",
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let rev: Value = serde_json::from_str(&body)?;
        assert_eq!(rev["rotated_vaults"].as_array().map(Vec::len), Some(2));

        // 8. Recovery export hides raw SRX-RK1- secret.
        let (head, body) = http_get(port, "/api/v1/identity/recovery/export", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let rec: Value = serde_json::from_str(&body)?;
        assert_eq!(rec["key_prefix"], json!("SRX-RK1-"));
        assert!(!body.contains(kit));

        // 9. Vault sync blocked under default AirgapLocal (failure_code == 5).
        let (head, body) = http_post(
            port,
            "/api/v1/identity/sync",
            token,
            &json!({ "write_intent": false }).to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let sync: Value = serde_json::from_str(&body)?;
        assert_eq!(sync["ok"], json!(false));
        assert_eq!(sync["failure_code"], json!(5));

        // 10. Unlink & confirm inactive.
        let (head, body) = http_post(port, "/api/v1/identity/unlink", token, "{}").await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let unlink: Value = serde_json::from_str(&body)?;
        assert_eq!(unlink["unlinked"], json!(true));

        let (head, body) = http_get(port, "/api/v1/identity/status", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let st_after: Value = serde_json::from_str(&body)?;
        assert_eq!(st_after["active"], json!(false));

        shutdown.notify_waiters();
        let _ = gw_task.await;
        drop(_guard);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        Ok(())
    }
}
