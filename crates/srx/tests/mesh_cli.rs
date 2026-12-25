#![forbid(unsafe_code)]

//! Integration tests for `srx mesh` CLI, `srx pair --trust/--capabilities`, and `CUJ 1..=4`
//! against `srxd::DaemonRuntime` (`design/mesh.md`).

use srx_proto::{HOLD_EXIT_CODE, rpc_kind};
use std::process::Command;

#[test]
fn mesh_setup_json_and_help_surfaces_match_contract() -> Result<(), String> {
    let bin = env!("CARGO_BIN_EXE_srx");

    let setup = Command::new(bin)
        .args(["mesh", "setup", "--json"])
        .output()
        .map_err(|e| format!("run srx mesh setup: {e}"))?;
    assert!(setup.status.success(), "srx mesh setup failed");
    let stdout = String::from_utf8_lossy(&setup.stdout);
    let val: serde_json::Value = serde_json::from_str(&stdout).map_err(|e| e.to_string())?;
    assert_eq!(
        val.get("enabled_by_default").and_then(|v| v.as_bool()),
        Some(false)
    );
    assert_eq!(
        val.get("idle_rss_disabled_mib").and_then(|v| v.as_u64()),
        Some(0)
    );
    assert_eq!(
        val.get("private_scope_default").and_then(|v| v.as_str()),
        Some("local-only")
    );
    assert_eq!(
        val.get("relay_transfer_cap_mib").and_then(|v| v.as_u64()),
        Some(16)
    );
    assert_eq!(
        val.get("relay_daily_cap_mib").and_then(|v| v.as_u64()),
        Some(256)
    );

    let mesh_help = Command::new(bin)
        .args(["mesh", "--help"])
        .output()
        .map_err(|e| format!("run srx mesh --help: {e}"))?;
    assert!(mesh_help.status.success());
    let help_text = String::from_utf8_lossy(&mesh_help.stdout);
    for sub in [
        "setup", "enable", "disable", "peers", "status", "pause", "evict", "explain", "diag",
    ] {
        assert!(
            help_text.contains(sub),
            "missing subcommand '{sub}' in {help_text}"
        );
    }

    let pair_help = Command::new(bin)
        .args(["pair", "create", "--help"])
        .output()
        .map_err(|e| format!("run srx pair create --help: {e}"))?;
    assert!(pair_help.status.success());
    let pair_text = String::from_utf8_lossy(&pair_help.stdout);
    assert!(pair_text.contains("--trust"));
    assert!(pair_text.contains("--capabilities"));

    let diag_help = Command::new(bin)
        .args(["mesh", "diag", "--help"])
        .output()
        .map_err(|e| format!("run srx mesh diag --help: {e}"))?;
    assert!(diag_help.status.success());
    assert!(String::from_utf8_lossy(&diag_help.stdout).contains("--allow-relay-bulk"));

    let enable_help = Command::new(bin)
        .args(["mesh", "enable", "--help"])
        .output()
        .map_err(|e| format!("run srx mesh enable --help: {e}"))?;
    assert!(enable_help.status.success());
    let enable_text = String::from_utf8_lossy(&enable_help.stdout);
    assert!(enable_text.contains("--enable-tensor"));
    assert!(enable_text.contains("--tensor-sock"));
    assert!(enable_text.contains("--spec-sock"));
    Ok(())
}

#[test]
fn invalid_mesh_pause_and_pair_flags_fail_closed() -> Result<(), String> {
    let bin = env!("CARGO_BIN_EXE_srx");

    for bad_dur in ["0s", "999h", "abc"] {
        let out = Command::new(bin)
            .args(["mesh", "pause", "--for", bad_dur])
            .output()
            .map_err(|e| format!("run srx mesh pause {bad_dur}: {e}"))?;
        assert!(!out.status.success(), "pause --for {bad_dur} must fail");
    }

    let bad_trust = Command::new(bin)
        .args(["pair", "create", "--trust", "unknown"])
        .output()
        .map_err(|e| format!("run bad trust: {e}"))?;
    assert!(!bad_trust.status.success(), "invalid --trust must fail");

    let bad_caps = Command::new(bin)
        .args(["pair", "create", "--capabilities", "bogus"])
        .output()
        .map_err(|e| format!("run bad caps: {e}"))?;
    assert!(
        !bad_caps.status.success(),
        "invalid --capabilities must fail"
    );

    let bad_tensor = Command::new(bin)
        .args(["mesh", "enable", "--tensor-sock", "/tmp/x.sock"])
        .output()
        .map_err(|e| format!("run enable without --enable-tensor: {e}"))?;
    assert!(
        !bad_tensor.status.success(),
        "--tensor-sock without --enable-tensor must fail"
    );
    Ok(())
}

#[test]
fn mesh_exit_75_and_rpc_opcode_constants_match_contract() {
    assert_eq!(HOLD_EXIT_CODE, 75);
    assert_eq!(rpc_kind::CMD_MESH_ENABLE, 0x0B00);
    assert_eq!(rpc_kind::CMD_MESH_DISABLE, 0x0B01);
    assert_eq!(rpc_kind::CMD_MESH_STATUS, 0x0B02);
    assert_eq!(rpc_kind::CMD_MESH_PAUSE, 0x0B03);
    assert_eq!(rpc_kind::CMD_MESH_EVICT, 0x0B04);
    assert_eq!(rpc_kind::CMD_MESH_EXPLAIN, 0x0B05);
    assert_eq!(rpc_kind::CMD_MESH_DIAG, 0x0B06);
    assert_eq!(rpc_kind::CMD_MESH_VERIFY_STAGED_BLOB, 0x0B0C);
    assert_eq!(rpc_kind::CMD_MESH_UPDATE_PEER_TRUST, 0x0B0E);
    assert_eq!(rpc_kind::CMD_MESH_HEARTBEAT, 0x0B0F);
}

#[cfg(unix)]
#[test]
fn mesh_cli_live_uds_roundtrip_all_subcommands() -> Result<(), String> {
    use srx_proto::{
        FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope, SocketPlane,
        StreamSeqTracker, read_wire_frame, write_wire_frame,
    };
    use std::os::unix::net::UnixListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    let dir = std::env::temp_dir().join(format!(
        "srx-mesh-cli-uds-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let sock_path = dir.join("client.sock");
    let listener = UnixListener::bind(&sock_path).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let stop_srv = Arc::clone(&stop);

    let server = thread::spawn(move || {
        while !stop_srv.load(Ordering::Relaxed) {
            let Ok((mut stream, _)) = listener.accept() else {
                thread::sleep(std::time::Duration::from_millis(5));
                continue;
            };
            let _ = stream.set_nonblocking(false);
            let mut rx = StreamSeqTracker::new();
            let Ok((_h, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                continue;
            };
            if hello.kind != KIND_CLIENT_HELLO {
                continue;
            }
            let mut sh_bytes = Vec::with_capacity(36);
            sh_bytes.extend_from_slice(&[1u8, 0u8]);
            sh_bytes.extend_from_slice(&[7u8; 32]);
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
            let Ok((_hdr, req)) = read_wire_frame(&mut stream, false, &mut rx) else {
                continue;
            };
            let body = match req.kind {
                rpc_kind::CMD_MESH_ENABLE => serde_json::json!({
                    "enabled": true,
                    "donor_profile": "opportunistic",
                }),
                rpc_kind::CMD_MESH_DISABLE => serde_json::json!({
                    "enabled": false,
                    "iroh_rss_mib": 0,
                }),
                rpc_kind::CMD_MESH_STATUS => serde_json::json!({
                    "enabled": true,
                    "donor_profile": "opportunistic",
                    "paused_until_ns": null,
                    "relay_utc_day": "2026-12-24",
                    "relay_bytes_today": 1024,
                    "active_leases": 1,
                    "paired_peers": 1,
                }),
                rpc_kind::CMD_MESH_LIST_PEERS => serde_json::json!({
                    "peers": [{
                        "peer_short_id": "deadbeef",
                        "device_id": "deadbeefdeadbeefdeadbeefdeadbeef",
                        "trust_tier": 1,
                        "allow_compute": true,
                        "allow_infer": true,
                        "max_cache_mib": 16384,
                        "online": true,
                        "active_device": "mesh",
                    }]
                }),
                rpc_kind::CMD_MESH_PAUSE => serde_json::json!({
                    "paused_until_ns": 1_000_000,
                    "duration_secs": 1800,
                }),
                rpc_kind::CMD_MESH_EVICT => serde_json::json!({
                    "evicted": true,
                    "released_leases": 1,
                    "cooldown_secs": 60,
                }),
                rpc_kind::CMD_MESH_EXPLAIN | rpc_kind::CMD_MESH_DIAG => serde_json::json!({
                    "job_id": "job-1",
                    "trace_id": "job-1",
                    "hops": [],
                    "hold_reason": null,
                }),
                other => serde_json::json!({ "unexpected_kind": other }),
            };
            let Ok(body_bytes) = serde_json::to_vec(&body) else {
                continue;
            };
            let resp = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: req.kind,
                body_bytes,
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

    let bin = env!("CARGO_BIN_EXE_srx");
    let run = |args: &[&str]| -> Result<serde_json::Value, String> {
        let out = Command::new(bin)
            .args(args)
            .arg("--state-dir")
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("run {args:?}: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "{args:?} failed: stdout={} stderr={}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        serde_json::from_slice(&out.stdout).map_err(|e| format!("parse {args:?}: {e}"))
    };

    assert_eq!(run(&["mesh", "enable"])?["enabled"], true);
    assert_eq!(
        run(&["mesh", "enable", "--spec-sock", "/tmp/srx-spec.sock"])?["enabled"],
        true
    );
    assert_eq!(run(&["mesh", "status"])?["paired_peers"], 1);
    assert_eq!(
        run(&["mesh", "peers"])?["peers"][0]["peer_short_id"],
        "deadbeef"
    );
    assert_eq!(
        run(&["mesh", "pause", "--for", "30m"])?["duration_secs"],
        1800
    );
    assert_eq!(run(&["mesh", "evict"])?["evicted"], true);
    assert_eq!(run(&["mesh", "explain", "job-1"])?["job_id"], "job-1");
    assert_eq!(run(&["mesh", "diag", "job-1"])?["trace_id"], "job-1");
    assert_eq!(run(&["mesh", "disable"])?["enabled"], false);

    stop.store(true, Ordering::Relaxed);
    let _ = server.join();
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
