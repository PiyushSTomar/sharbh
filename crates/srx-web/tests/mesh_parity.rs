#![forbid(unsafe_code)]

//! Integration tests for `srx-web` compute-mesh status badges, fail-closed `AirgapLocal`
//! gating, RBAC, and authenticated `/api/v1/daemon/mesh` endpoints.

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
fn web_mesh_routes_enforce_auth_airgap_rbac_and_bounds() -> Result<(), Box<dyn std::error::Error>> {
    let airgap_srv = Arc::new(WebServer::bind(WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    })?);

    // 1. Unauthenticated access rejected with 401.
    let (s, _) = call_once(&airgap_srv, "GET", "/api/v1/daemon/mesh", "", None)?;
    assert_eq!(s, 401);
    let (s, _) = call_once(
        &airgap_srv,
        "POST",
        "/api/v1/daemon/mesh/intent",
        r#""EnableMesh""#,
        None,
    )?;
    assert_eq!(s, 401);

    // 2. AirgapLocal returns disabled banner and forbids mutating intent.
    let ag_tok = mint_operator_token(&airgap_srv)?;
    let (s, body) = call_once(&airgap_srv, "GET", "/api/v1/daemon/mesh", "", Some(&ag_tok))?;
    assert_eq!(s, 200);
    let val: serde_json::Value = serde_json::from_str(&body)?;
    assert_eq!(val["enabled"], false);
    assert_eq!(val["peers"].as_array().map(Vec::len), Some(0));

    let (s, _) = call_once(
        &airgap_srv,
        "POST",
        "/api/v1/daemon/mesh/intent",
        r#""EnableMesh""#,
        Some(&ag_tok),
    )?;
    assert_eq!(s, 403);

    // 3. Observer cannot mutate mesh state; invalid pause durations return 400.
    let lan_srv = Arc::new(WebServer::bind(WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::LanVpnMesh,
        ..WebSecurityConfig::default()
    })?);
    let op_tok = mint_operator_token(&lan_srv)?;
    let obs_tok = mint_observer_token(&lan_srv, &op_tok)?;
    let (s, _) = call_once(&lan_srv, "GET", "/api/v1/daemon/mesh", "", Some(&obs_tok))?;
    assert_eq!(s, 200);
    let (s, _) = call_once(
        &lan_srv,
        "POST",
        "/api/v1/daemon/mesh/intent",
        r#""EnableMesh""#,
        Some(&obs_tok),
    )?;
    assert_eq!(s, 403);

    for bad in [
        r#"{"PauseDonor":{"duration_secs":0}}"#,
        r#"{"PauseDonor":{"duration_secs":86401}}"#,
    ] {
        let (s, _) = call_once(
            &lan_srv,
            "POST",
            "/api/v1/daemon/mesh/intent",
            bad,
            Some(&op_tok),
        )?;
        assert_eq!(s, 400, "expected 400 for {bad}");
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn web_mesh_routes_round_trip_live_daemon_uds() -> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope, SocketPlane,
        StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let state_dir = std::path::PathBuf::from(format!("/tmp/srx-wm-{}-{nanos}", std::process::id()));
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
                rpc_kind::CMD_MESH_ENABLE => {
                    serde_json::json!({ "enabled": true, "donor_profile": "opportunistic" })
                }
                rpc_kind::CMD_MESH_PAUSE => {
                    serde_json::json!({ "paused_until_ns": 9_000, "duration_secs": 1800 })
                }
                rpc_kind::CMD_MESH_EVICT => {
                    serde_json::json!({ "evicted": true, "released_leases": 0, "cooldown_secs": 60 })
                }
                rpc_kind::CMD_MESH_STATUS => serde_json::json!({
                    "enabled": true,
                    "donor_profile": "opportunistic",
                    "paused_until_ns": null,
                    "relay_utc_day": "2026-12-24",
                    "relay_bytes_today": 0,
                    "active_leases": 0,
                    "paired_peers": 1,
                }),
                rpc_kind::CMD_MESH_LIST_PEERS => serde_json::json!({
                    "peers": [{
                        "peer_short_id": "cafebabe",
                        "device_id": "cafebabecafebabecafebabecafebabe",
                        "trust_tier": 1,
                        "allow_compute": true,
                        "allow_infer": true,
                        "max_cache_mib": 8192,
                        "online": true,
                        "active_device": "mesh",
                    }]
                }),
                _ => serde_json::json!({}),
            };
            let resp = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: req.kind,
                body_bytes: serde_json::to_vec(&body).unwrap_or_default(),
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

    let (s, body) = call_once(
        &srv,
        "POST",
        "/api/v1/daemon/mesh/intent",
        r#""EnableMesh""#,
        Some(&tok),
    )?;
    assert_eq!(s, 200, "enable body: {body}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body)?["enabled"],
        true
    );

    let (s, body) = call_once(
        &srv,
        "POST",
        "/api/v1/daemon/mesh/intent",
        r#"{"PauseDonor":{"duration_secs":1800}}"#,
        Some(&tok),
    )?;
    assert_eq!(s, 200, "pause body: {body}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body)?["duration_secs"].as_u64(),
        Some(1800)
    );

    let (s, body) = call_once(
        &srv,
        "POST",
        "/api/v1/daemon/mesh/intent",
        r#""CancelHold""#,
        Some(&tok),
    )?;
    assert_eq!(s, 200, "evict body: {body}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body)?["evicted"],
        true
    );

    let (s, body) = call_once(&srv, "GET", "/api/v1/daemon/mesh", "", Some(&tok))?;
    assert_eq!(s, 200, "status body: {body}");
    let banner: srx_kit::MeshBannerState = serde_json::from_str(&body)?;
    assert!(banner.enabled);
    assert_eq!(banner.peers.len(), 1);
    assert_eq!(banner.peers[0].peer_short_id, "cafebabe");

    stop.store(true, Ordering::Release);
    let _ = std::os::unix::net::UnixStream::connect(&sock);
    let _ = bg.join();
    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}
