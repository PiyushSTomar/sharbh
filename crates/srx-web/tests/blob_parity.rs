#![forbid(unsafe_code)]

//! Integration tests for `srx-web` Shared Artifacts (`BlobSwarm`) routes:
//! auth, RBAC, kiosk gating, input bounds, and live UDS round-trip against `srxd` RPC opcodes.

use srx_proto::EgressTier;
use srx_web::{WebSecurityConfig, WebServer};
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
) -> Result<(u16, String), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(addr)?;
    let auth = bearer
        .map(|t| format!("Authorization: Bearer {t}\r\n"))
        .unwrap_or_default();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(req.as_bytes())?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw)?;
    let (head, body_part) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let status = head
        .lines()
        .next()
        .unwrap_or("HTTP/1.1 0")
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    Ok((status, body_part.to_owned()))
}

fn call_once(
    server: &Arc<WebServer>,
    method: &str,
    path: &str,
    body: &str,
    bearer: Option<&str>,
) -> Result<(u16, String), Box<dyn std::error::Error>> {
    let srv = Arc::clone(server);
    let h = thread::spawn(move || {
        let _ = srv.serve_once();
    });
    let resp = send_http(server.local_addr(), method, path, body, bearer)?;
    let _ = h.join();
    Ok(resp)
}

fn mint_operator_token(server: &Arc<WebServer>) -> Result<String, Box<dyn std::error::Error>> {
    let (ms, mb) = call_once(server, "POST", "/api/v1/pair/mint", "{}", None)?;
    assert_eq!(ms, 200, "mint body: {mb}");
    let mj: serde_json::Value = serde_json::from_str(&mb)?;
    let (cs, cb) = call_once(
        server,
        "POST",
        "/api/v1/pair/claim",
        &serde_json::json!({ "ticket": mj["ticket"] }).to_string(),
        None,
    )?;
    assert_eq!(cs, 200, "claim body: {cb}");
    let cj: serde_json::Value = serde_json::from_str(&cb)?;
    let tok = cj["session_token"]
        .as_str()
        .ok_or("missing session_token")?;
    Ok(tok.to_owned())
}

fn mint_observer_token(
    server: &Arc<WebServer>,
    op_tok: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let (is, ib) = call_once(
        server,
        "POST",
        "/api/v1/workspace/invite",
        r#"{"role":"Observer","ttl_secs":60}"#,
        Some(op_tok),
    )?;
    assert_eq!(is, 200, "invite body: {ib}");
    let ij: serde_json::Value = serde_json::from_str(&ib)?;
    let handoff = ij["handoff_path"].as_str().ok_or("missing handoff_path")?;
    let (hs, hb) = call_once(server, "POST", handoff, "", None)?;
    assert_eq!(hs, 200, "handoff status={hs}");
    let needle = "name=\"session_token\" value=\"";
    let start = hb
        .find(needle)
        .ok_or("missing session_token input in handoff HTML")?
        + needle.len();
    let end = hb[start..]
        .find('"')
        .ok_or("unterminated session_token value")?;
    Ok(hb[start..start + end].to_owned())
}

#[test]
fn web_blob_routes_enforce_auth_rbac_kiosk_and_bounds() -> Result<(), Box<dyn std::error::Error>> {
    let srv = Arc::new(WebServer::bind(WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::LanVpnMesh,
        ..WebSecurityConfig::default()
    })?);

    // 1. Unauthenticated requests return 401.
    let (s, _) = call_once(&srv, "GET", "/api/v1/daemon/blobs", "", None)?;
    assert_eq!(s, 401);
    let (s, _) = call_once(
        &srv,
        "POST",
        "/api/v1/daemon/blobs/stop",
        r#"{"id":"abc"}"#,
        None,
    )?;
    assert_eq!(s, 401);
    let (s, _) = call_once(
        &srv,
        "POST",
        "/api/v1/daemon/blobs/explain",
        r#"{"target":"model.toml"}"#,
        None,
    )?;
    assert_eq!(s, 401);

    let op_tok = mint_operator_token(&srv)?;
    let obs_tok = mint_observer_token(&srv, &op_tok)?;

    // 2. Empty state_dir returns empty BlobSurfaceView with server egress tier.
    let (s, body) = call_once(&srv, "GET", "/api/v1/daemon/blobs", "", Some(&op_tok))?;
    assert_eq!(s, 200, "blobs empty body: {body}");
    let view: srx_kit::BlobSurfaceView = serde_json::from_str(&body)?;
    assert_eq!(view.egress_tier, EgressTier::LanVpnMesh);
    assert_eq!(view.active_count, 0);
    assert!(view.entries.is_empty());

    // 3. Invalid filter query rejected even without state_dir.
    for bad_name in [
        "../etc",
        "weights%E3%85%A4",
        "weights%E2%80%AE",
        "weights%C2%9B",
    ] {
        let path = format!("/api/v1/daemon/blobs?name={bad_name}");
        let (s, body) = call_once(&srv, "GET", &path, "", Some(&op_tok))?;
        assert_eq!(s, 400, "bad filter body for {bad_name}: {body}");
    }

    // 4. Observer can read status, cannot stop transfers.
    let (s, _) = call_once(&srv, "GET", "/api/v1/daemon/blobs", "", Some(&obs_tok))?;
    assert_eq!(s, 200);
    let (s, _) = call_once(
        &srv,
        "POST",
        "/api/v1/daemon/blobs/stop",
        r#"{"id":"weights"}"#,
        Some(&obs_tok),
    )?;
    assert_eq!(s, 403);

    // 5. Reject unknown JSON fields, bad IDs/targets, and oversized payloads.
    for bad_stop in [
        r#"{"id":"abc","extra":1}"#.to_owned(),
        r#"{"id":""}"#.to_owned(),
        r#"{"id":"has space"}"#.to_owned(),
        r#"{"id":"bad\u0007id"}"#.to_owned(),
        r#"{"id":"bad\u009Bid"}"#.to_owned(),
        r#"{"id":"bad\u3164id"}"#.to_owned(),
        r#"{"id":"bad\u202Eid"}"#.to_owned(),
        "{\"id\":\"bad\u{E0001}id\"}".to_owned(),
        r#"{"id":"../x"}"#.to_owned(),
        r#"{"id":"a/b"}"#.to_owned(),
        format!(r#"{{"id":"{}"}}"#, "a".repeat(5000)),
    ] {
        let (s, body) = call_once(
            &srv,
            "POST",
            "/api/v1/daemon/blobs/stop",
            &bad_stop,
            Some(&op_tok),
        )?;
        assert_eq!(s, 400, "expected 400 for {bad_stop}: {body}");
    }

    for bad_explain in [
        r#"{"target":""}"#.to_owned(),
        r#"{"target":"ok","extra":true}"#.to_owned(),
        r#"{"target":"bad\u0000target"}"#.to_owned(),
        r#"{"target":"bad\u009Btarget"}"#.to_owned(),
        r#"{"target":"bad\u3164target"}"#.to_owned(),
        r#"{"target":"bad\u202Etarget"}"#.to_owned(),
        "{\"target\":\"bad\u{E0001}target\"}".to_owned(),
        format!(r#"{{"target":"{}"}}"#, "t".repeat(5000)),
    ] {
        let (s, body) = call_once(
            &srv,
            "POST",
            "/api/v1/daemon/blobs/explain",
            &bad_explain,
            Some(&op_tok),
        )?;
        assert_eq!(s, 400, "expected 400 for {bad_explain}: {body}");
    }

    // 6. AirgapLocal fails closed without attempting daemon IPC.
    let airgap_srv = Arc::new(WebServer::bind(WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        state_dir: Some(std::path::PathBuf::from(
            "/nonexistent/srx-airgap-blob-state",
        )),
        ..WebSecurityConfig::default()
    })?);
    let airgap_tok = mint_operator_token(&airgap_srv)?;
    let (s, body) = call_once(
        &airgap_srv,
        "GET",
        "/api/v1/daemon/blobs",
        "",
        Some(&airgap_tok),
    )?;
    assert_eq!(s, 200, "airgap blobs body: {body}");
    let airgap_view: srx_kit::BlobSurfaceView = serde_json::from_str(&body)?;
    assert_eq!(airgap_view.egress_tier, EgressTier::AirgapLocal);
    assert_eq!(airgap_view.active_count, 0);
    assert!(airgap_view.entries.is_empty());

    Ok(())
}

#[cfg(unix)]
#[test]
fn web_blob_routes_roundtrip_live_uds_daemon() -> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        BlobExplainRequest, BlobExplainResponse, BlobStageState, BlobStatusRequest,
        BlobStatusResponse, BlobStopRequest, BlobSwarmSummary, BlobWorkerMode, FrameFlags,
        KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope, SocketPlane,
        StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let state_dir = std::path::PathBuf::from(format!("/tmp/srx-wb-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&state_dir)?;
    let sock = state_dir.join("client.sock");
    let listener = UnixListener::bind(&sock)?;

    let stop = Arc::new(AtomicBool::new(false));
    let stop_bg = Arc::clone(&stop);
    let bg = thread::spawn(move || {
        for incoming in listener.incoming() {
            if stop_bg.load(Ordering::Acquire) {
                break;
            }
            let Ok(mut stream) = incoming else {
                break;
            };
            let mut rx = StreamSeqTracker::new();
            let Ok((_, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                continue;
            };
            if hello.kind != KIND_CLIENT_HELLO {
                continue;
            }
            let mut sh_bytes = Vec::with_capacity(36);
            sh_bytes.extend_from_slice(&[1u8, 0u8]);
            sh_bytes.extend_from_slice(&[5u8; 32]);
            sh_bytes.extend_from_slice(&[0u8, 0u8]);
            let sh = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: KIND_SERVER_HELLO,
                body_bytes: sh_bytes,
                ext_bytes: Vec::new(),
            };
            if write_wire_frame(
                &mut stream,
                SocketPlane::Client,
                FrameFlags::empty(),
                0,
                &sh,
                true,
            )
            .is_err()
            {
                continue;
            }
            if read_wire_frame(&mut stream, true, &mut rx).is_err() {
                continue;
            }
            let Ok((_, req)) = read_wire_frame(&mut stream, false, &mut rx) else {
                continue;
            };
            let body = match req.kind {
                rpc_kind::CMD_BLOB_STATUS => {
                    let parsed: Result<BlobStatusRequest, _> =
                        serde_json::from_slice(&req.body_bytes);
                    let active = match parsed.ok().and_then(|r| r.name) {
                        Some(ref n) if n == "weights" => vec![BlobSwarmSummary {
                            name: "weights".to_owned(),
                            root_digest: "abcdef0123456789abcdef0123456789".to_owned(),
                            mode: BlobWorkerMode::IrohPrivate,
                            state: BlobStageState::Staging,
                            bytes_done: 250,
                            total_bytes: 1000,
                            peers: 2,
                        }],
                        Some(_) => Vec::new(),
                        None => vec![
                            BlobSwarmSummary {
                                name: "weights\u{202E}\u{0007}".to_owned(),
                                root_digest: "abcdef0123456789abcdef0123456789".to_owned(),
                                mode: BlobWorkerMode::IrohPrivate,
                                state: BlobStageState::Staging,
                                bytes_done: 250,
                                total_bytes: 1000,
                                peers: 2,
                            },
                            BlobSwarmSummary {
                                name: "dataset".to_owned(),
                                root_digest: "0123456789abcdef0123456789abcdef".to_owned(),
                                mode: BlobWorkerMode::BtPublic,
                                state: BlobStageState::Seeding,
                                bytes_done: 500,
                                total_bytes: 500,
                                peers: 4,
                            },
                        ],
                    };
                    serde_json::to_vec(&BlobStatusResponse { active }).unwrap_or_default()
                }
                rpc_kind::CMD_BLOB_STOP => {
                    let parsed: Result<BlobStopRequest, _> =
                        serde_json::from_slice(&req.body_bytes);
                    let ok = parsed.is_ok_and(|r| r.id == "weights");
                    serde_json::to_vec(&serde_json::json!({ "stopped": ok })).unwrap_or_default()
                }
                rpc_kind::CMD_BLOB_EXPLAIN => {
                    let parsed: Result<BlobExplainRequest, _> =
                        serde_json::from_slice(&req.body_bytes);
                    let target = parsed.map(|r| r.target).unwrap_or_default();
                    let resp = BlobExplainResponse {
                        target: format!("{target}\u{202E}"),
                        egress_tier: EgressTier::LanVpnMesh,
                        allowed: false,
                        reason: "public tracker\u{0000} stripped".to_owned(),
                        stripped_hints: 3,
                    };
                    serde_json::to_vec(&resp).unwrap_or_default()
                }
                _ => serde_json::to_vec(&serde_json::json!({})).unwrap_or_default(),
            };
            let resp = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: req.kind,
                body_bytes: body,
                ext_bytes: Vec::new(),
            };
            let _ = write_wire_frame(
                &mut stream,
                SocketPlane::Client,
                FrameFlags::empty(),
                1,
                &resp,
                false,
            );
        }
    });

    let srv = Arc::new(WebServer::bind(WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::LanVpnMesh,
        state_dir: Some(state_dir.clone()),
        ..WebSecurityConfig::default()
    })?);
    let tok = mint_operator_token(&srv)?;

    // 1. Unfiltered status sanitizes BiDi/control chars and summarizes counts.
    let (s, body) = call_once(&srv, "GET", "/api/v1/daemon/blobs", "", Some(&tok))?;
    assert_eq!(s, 200, "status body: {body}");
    let view: srx_kit::BlobSurfaceView = serde_json::from_str(&body)?;
    assert_eq!(view.active_count, 2);
    assert_eq!(view.transferring_count, 1);
    assert_eq!(view.seeding_count, 1);
    assert!(!view.truncated);
    assert_eq!(view.badge_label().as_deref(), Some("BLOB:1D/1S"));
    assert_eq!(view.entries[0].name, "weights");
    assert_eq!(view.entries[0].progress_bps, 2500);
    assert!(view.entries[0].can_stop);
    assert_eq!(view.entries[1].progress_bps, 10_000);
    assert!(view.entries[1].can_stop);

    // 2. Filtered status forwards ?name=weights to CMD_BLOB_STATUS.
    let (s, body) = call_once(
        &srv,
        "GET",
        "/api/v1/daemon/blobs?name=weights",
        "",
        Some(&tok),
    )?;
    assert_eq!(s, 200, "filtered status body: {body}");
    let filtered: srx_kit::BlobSurfaceView = serde_json::from_str(&body)?;
    assert_eq!(filtered.active_count, 1);
    assert_eq!(filtered.entries[0].name, "weights");

    // 3. Stop forwards BlobStopRequest { id: "weights" }.
    let (s, body) = call_once(
        &srv,
        "POST",
        "/api/v1/daemon/blobs/stop",
        r#"{"id":"weights"}"#,
        Some(&tok),
    )?;
    assert_eq!(s, 200, "stop body: {body}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body)?["stopped"],
        true
    );

    // 4. Explain forwards BlobExplainRequest and returns sanitized BlobExplainView.
    let (s, body) = call_once(
        &srv,
        "POST",
        "/api/v1/daemon/blobs/explain",
        r#"{"target":".srx/blobs/model.toml"}"#,
        Some(&tok),
    )?;
    assert_eq!(s, 200, "explain body: {body}");
    let explain: srx_kit::BlobExplainView = serde_json::from_str(&body)?;
    assert_eq!(explain.target, ".srx/blobs/model.toml");
    assert_eq!(explain.reason, "public tracker stripped");
    assert_eq!(explain.stripped_hints, 3);
    assert!(!explain.allowed);

    stop.store(true, Ordering::Release);
    let _ = std::os::unix::net::UnixStream::connect(&sock);
    let _ = bg.join();
    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}
