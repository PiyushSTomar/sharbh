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

        // 9a. Unauthenticated recovery rotate fails closed with 401.
        let raw_unauth_rot = "POST /api/v1/identity/recovery/rotate HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}";
        let (unauth_rot_head, _) = http_raw(port, raw_unauth_rot).await?;
        assert!(unauth_rot_head.contains("401 Unauthorized"));

        // 9b. Recovery rotation updates pk_rec_x25519_hex, min_envelope_ver, and sorted BYOK checklist.
        let new_pk_hex = "ab".repeat(32);
        let (head, body) = http_post(
            port,
            "/api/v1/identity/recovery/rotate",
            token,
            &json!({
                "new_pk_rec_x25519_hex": new_pk_hex,
                "min_envelope_ver": 2,
                "active_secret_providers": ["openai", "anthropic", "openai"],
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let rot: Value = serde_json::from_str(&body)?;
        assert_eq!(rot["new_pk_rec_x25519_hex"], json!(new_pk_hex));
        assert_eq!(rot["min_envelope_ver"], json!(2));
        assert_eq!(
            rot["rotation_checklist"],
            json!([
                "Rotate BYOK static API key for provider `anthropic`",
                "Rotate BYOK static API key for provider `openai`",
            ])
        );
        let (head, body) = http_get(port, "/api/v1/identity/recovery/export", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let rec_after: Value = serde_json::from_str(&body)?;
        assert_eq!(rec_after["pk_rec_x25519_hex"], json!(new_pk_hex));
        assert_eq!(rec_after["min_envelope_ver"], json!(2));

        // 9c. Vault 4 chunk purge records an immutable tombstone.
        let chunk_hex = "ef".repeat(32);
        let (head, body) = http_post(
            port,
            "/api/v1/identity/vault/purge",
            token,
            &json!({
                "vault_epoch": 1,
                "chunk_hash_hex": chunk_hex,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let purge: Value = serde_json::from_str(&body)?;
        assert_eq!(purge["purged"], json!(true));
        assert_eq!(purge["chunk_hash_hex"], json!(chunk_hex));
        assert_eq!(purge["vault_epoch"], json!(1));

        // 9d. Vault 2 policy apply without ApprovalReceipt fails closed (failure_code == 6).
        let (head, body) = http_post(
            port,
            "/api/v1/identity/policy/apply",
            token,
            &json!({
                "vault_epoch": 1,
                "policy_digest_hex": "55".repeat(32),
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let policy: Value = serde_json::from_str(&body)?;
        assert_eq!(policy["applied"], json!(false));
        assert_eq!(policy["failure_code"], json!(6));

        // 9e. ADR-0028 v0.4.0 profiles & federation routes.
        let (unauth_prof, _) = http_get(port, "/api/v1/identity/profiles", None).await?;
        assert!(unauth_prof.contains("401 Unauthorized"));
        let (head, body) = http_get(port, "/api/v1/identity/profiles", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let profs: Value = serde_json::from_str(&body)?;
        assert_eq!(profs["profiles"][0]["slug"], json!("default"));
        assert_eq!(profs["profiles"][0]["active"], json!(true));

        let (head, body) = http_get(port, "/api/v1/identity/federation/list", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let fed_list: Value = serde_json::from_str(&body)?;
        assert_eq!(fed_list["bindings"].as_array().map(Vec::len), Some(0));

        let (head, body) = http_post(
            port,
            "/api/v1/identity/federation/bind",
            token,
            &json!({
                "jwt": "a.b.c",
                "jwks_json": "{\"keys\":[]}",
                "expected_issuer": "https://idp.example.com",
                "expected_audience": "sharbh-cli",
                "source_trust_rank": 4,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let fed_bind: Value = serde_json::from_str(&body)?;
        assert_eq!(fed_bind["bound"], json!(false));
        assert_eq!(fed_bind["failure_code"], json!(5));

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

    fn hex_bytes(bytes: &[u8]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
        out
    }

    #[tokio::test]
    async fn blind_mailbox_http_deposit_drain_replay_padding_and_auth()
    -> Result<(), Box<dyn std::error::Error>> {
        let state_dir = short_temp_dir("mb")?;
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        let token = "tok-mailbox-e2e";
        let shutdown = Arc::new(Notify::new());
        let cfg = GatewayConfig {
            listen_addr: format!("127.0.0.1:{port}"),
            state_dir: state_dir.clone(),
            bearer_token: Some(token.to_owned()),
            allow_lan: false,
            allowed_origin: None,
        };
        let gw_task = tokio::spawn(serve_gateway(cfg, listener, Arc::clone(&shutdown)));

        // 1. Unauthenticated requests fail closed with 401.
        let (head, _) = http_get(port, "/api/v1/identity/mailbox/status", None).await?;
        assert!(head.contains("401"), "{head}");
        let raw_unauth_dep = "POST /api/v1/identity/mailbox/deposit HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}";
        let (head, _) = http_raw(port, raw_unauth_dep).await?;
        assert!(head.contains("401"), "{head}");
        let raw_unauth_drain = "POST /api/v1/identity/mailbox/drain HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}";
        let (head, _) = http_raw(port, raw_unauth_drain).await?;
        assert!(head.contains("401"), "{head}");

        let recipient = hex_bytes(&[0x22u8; 32]);
        let sender = hex_bytes(&[0x11u8; 32]);
        let env1_id = hex_bytes(&[0x01u8; 16]);
        let env2_id = hex_bytes(&[0x02u8; 16]);
        let small_padded = srx_relay::push::pad_mailbox_ciphertext(&[0xABu8; 128])?;
        let large_padded = srx_relay::push::pad_mailbox_ciphertext(&[0xCDu8; 5_000])?;
        let small_hex = hex_bytes(&small_padded);
        let large_hex = hex_bytes(&large_padded);

        // 2. Reject unpadded ciphertext, zero envelope_id, ttl_secs=0, and unknown field.
        let (head, _) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &json!({
                "envelope_id_hex": env1_id,
                "recipient_node_id_hex": recipient,
                "sender_node_id_hex": sender,
                "ttl_secs": 300,
                "ciphertext_hex": hex_bytes(&[0xABu8; 128]),
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("400"), "unpadded must fail 400: {head}");

        let (head, _) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &json!({
                "envelope_id_hex": hex_bytes(&[0u8; 16]),
                "recipient_node_id_hex": recipient,
                "sender_node_id_hex": sender,
                "ttl_secs": 300,
                "ciphertext_hex": small_hex,
            })
            .to_string(),
        )
        .await?;
        assert!(
            head.contains("400"),
            "zero envelope_id must fail 400: {head}"
        );

        let (head, _) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &json!({
                "envelope_id_hex": env1_id,
                "recipient_node_id_hex": recipient,
                "sender_node_id_hex": sender,
                "ttl_secs": 0,
                "ciphertext_hex": small_hex,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("400"), "ttl=0 must fail 400: {head}");

        let (head, _) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &json!({
                "envelope_id_hex": env1_id,
                "recipient_node_id_hex": recipient,
                "sender_node_id_hex": sender,
                "ttl_secs": 300,
                "ciphertext_hex": small_hex,
                "extra_field": true,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("400"), "unknown field must fail 400: {head}");

        // 3. Oversized > 160 KiB deposit rejected with 413.
        let oversized_body = "x".repeat(161 * 1024);
        let (head, _) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &oversized_body,
        )
        .await?;
        assert!(
            head.contains("413"),
            "oversized deposit must fail 413: {head}"
        );

        // 4. Deposit 4 KiB and 64 KiB padded envelopes, then confirm 409 on replay.
        let (head, body) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &json!({
                "envelope_id_hex": env1_id,
                "recipient_node_id_hex": recipient,
                "sender_node_id_hex": sender,
                "ttl_secs": 300,
                "ciphertext_hex": small_hex,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let dep1: Value = serde_json::from_str(&body)?;
        assert_eq!(dep1["accepted"], json!(true));
        assert_eq!(
            dep1["padded_bytes"],
            json!(srx_relay::push::MAILBOX_PAD_SMALL_BYTES)
        );

        let (head, _) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &json!({
                "envelope_id_hex": env1_id,
                "recipient_node_id_hex": recipient,
                "sender_node_id_hex": sender,
                "ttl_secs": 300,
                "ciphertext_hex": small_hex,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("409"), "replay must fail 409: {head}");

        let (head, body) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &json!({
                "envelope_id_hex": env2_id,
                "recipient_node_id_hex": recipient,
                "sender_node_id_hex": sender,
                "ttl_secs": 300,
                "ciphertext_hex": large_hex,
            })
            .to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let dep2: Value = serde_json::from_str(&body)?;
        assert_eq!(
            dep2["padded_bytes"],
            json!(srx_relay::push::MAILBOX_PAD_LARGE_BYTES)
        );

        // 5. Status reports aggregate count only (no node IDs, no ciphertext).
        let (head, body) = http_get(port, "/api/v1/identity/mailbox/status", Some(token)).await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let status: Value = serde_json::from_str(&body)?;
        assert_eq!(status["pending_envelopes"], json!(2));
        assert!(!body.contains(&recipient));
        assert!(!body.contains(&sender));
        assert!(!body.contains("abababab"));

        // 6. Drain returns both exact padded envelopes once, then empty.
        let (head, body) = http_post(
            port,
            "/api/v1/identity/mailbox/drain",
            token,
            &json!({ "recipient_node_id_hex": recipient }).to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let drain1: Value = serde_json::from_str(&body)?;
        let envs = drain1["envelopes"].as_array().ok_or("missing envelopes")?;
        assert_eq!(envs.len(), 2);
        assert_eq!(envs[0]["ciphertext_hex"], json!(small_hex));
        assert_eq!(envs[1]["ciphertext_hex"], json!(large_hex));

        let (head, body) = http_post(
            port,
            "/api/v1/identity/mailbox/drain",
            token,
            &json!({ "recipient_node_id_hex": recipient }).to_string(),
        )
        .await?;
        assert!(head.contains("200 OK"), "{head} {body}");
        let drain2: Value = serde_json::from_str(&body)?;
        assert_eq!(drain2["envelopes"].as_array().map(Vec::len), Some(0));

        // 7. Reject all-zero ciphertext, oversized deposit body (>160 KiB), bad drain recipient, and GET status body.
        let zero_ct = hex_bytes(&[0u8; srx_relay::push::MAILBOX_PAD_SMALL_BYTES]);
        let (head, _) = http_post(
            port,
            "/api/v1/identity/mailbox/deposit",
            token,
            &json!({
                "envelope_id_hex": hex_bytes(&[0x03u8; 16]),
                "recipient_node_id_hex": recipient,
                "sender_node_id_hex": sender,
                "ttl_secs": 300,
                "ciphertext_hex": zero_ct,
            })
            .to_string(),
        )
        .await?;
        assert!(
            head.contains("400"),
            "all-zero ciphertext must fail 400: {head}"
        );

        let oversized_body = "x".repeat(160 * 1024 + 1);
        let raw_big = format!(
            "POST /api/v1/identity/mailbox/deposit HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{oversized_body}",
            oversized_body.len()
        );
        let (head, _) = http_raw(port, &raw_big).await?;
        assert!(
            head.contains("413"),
            "oversized deposit body must fail 413: {head}"
        );

        let (head, _) = http_post(
            port,
            "/api/v1/identity/mailbox/drain",
            token,
            &json!({ "recipient_node_id_hex": hex_bytes(&[0u8; 32]) }).to_string(),
        )
        .await?;
        assert!(head.contains("400"), "zero recipient must fail 400: {head}");

        let raw_status_body = format!(
            "GET /api/v1/identity/mailbox/status HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
        );
        let (head, _) = http_raw(port, &raw_status_body).await?;
        assert!(
            head.contains("400"),
            "non-empty GET status body must fail 400: {head}"
        );

        shutdown.notify_waiters();
        let _ = gw_task.await;
        let _ = std::fs::remove_dir_all(&state_dir);
        Ok(())
    }
}
