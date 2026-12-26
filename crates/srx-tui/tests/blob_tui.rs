#![forbid(unsafe_code)]

//! Integration tests for `srx-tui` `/blobs` slash commands, validation, and live `srxd` IPC.

use srx_tui::{TuiApp, dispatch_blobs_command};

#[test]
fn tui_blobs_command_handles_standalone_mode() {
    let mut app = TuiApp::new();
    dispatch_blobs_command(&mut app, "", None);
    assert!(
        app.chat_lines
            .iter()
            .any(|l| l.contains("[blobs] Standalone mode"))
    );
}

#[cfg(unix)]
#[test]
fn tui_blobs_command_roundtrips_live_uds_daemon() -> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        BlobExplainRequest, BlobExplainResponse, BlobStageState, BlobStatusRequest,
        BlobStatusResponse, BlobStopRequest, BlobSwarmSummary, BlobWorkerMode, EgressTier,
        FrameFlags, HostRadioAdvisory, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion,
        RpcEnvelope, SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use srx_tui::DaemonBridge;
    use std::os::unix::net::UnixListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let state_dir = std::path::PathBuf::from(format!("/tmp/srx-tb-{}-{nanos}", std::process::id()));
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

    let bridge = DaemonBridge::new(state_dir.clone());
    let mut app = TuiApp::new();
    app.set_airgap_posture(EgressTier::LanVpnMesh, HostRadioAdvisory::Partial);

    // 1. Default `/blobs` updates badge and sanitizes names.
    dispatch_blobs_command(&mut app, "", Some(&bridge));
    assert_eq!(app.blob_view.active_count, 2);
    assert_eq!(app.blob_view.badge_label().as_deref(), Some("BLOB:1D/1S"));
    assert_eq!(app.blob_view.entries[0].name, "weights");
    assert!(
        app.chat_lines
            .iter()
            .any(|l| l.contains("[blobs] active=2 downloading=1 seeding=1 tier=LanVpnMesh"))
    );
    assert!(
        app.chat_lines
            .iter()
            .any(|l| l.contains("weights (IrohPrivate/Staging) 25% peers=2"))
    );

    // 2. Filtered `/blobs status weights`.
    dispatch_blobs_command(&mut app, "status weights", Some(&bridge));
    assert_eq!(app.blob_view.active_count, 1);
    assert_eq!(app.blob_view.entries[0].name, "weights");

    // 3. `/blobs stop weights` stops and refreshes status.
    dispatch_blobs_command(&mut app, "stop weights", Some(&bridge));
    assert!(
        app.chat_lines
            .iter()
            .any(|l| l.contains("[blobs] stopped weights"))
    );

    // 4. `/blobs explain .srx/blobs/model.toml` returns sanitized explanation.
    dispatch_blobs_command(&mut app, "explain .srx/blobs/model.toml", Some(&bridge));
    assert!(app.chat_lines.iter().any(|l| l.contains(
        "[blobs] explain .srx/blobs/model.toml: allowed=false tier=LanVpnMesh stripped_hints=3 reason=public tracker stripped"
    )));

    // 5. Validation and usage errors.
    for bad_filter in [
        "../etc",
        "bad\u{3164}name",
        "bad\u{202E}name",
        "bad\u{009B}name",
        "bad\u{E0001}name",
    ] {
        let before = app.chat_lines.len();
        dispatch_blobs_command(&mut app, &format!("status {bad_filter}"), Some(&bridge));
        assert!(
            app.chat_lines[before..]
                .iter()
                .any(|l| l.contains("invalid filter name")),
            "status must reject `{bad_filter}`"
        );
    }
    for bad_stop in [
        "bad id",
        "bad\u{3164}id",
        "bad\u{202E}id",
        "bad\u{009B}id",
        "bad\u{E0001}id",
        "../x",
        "a/b",
    ] {
        let before = app.chat_lines.len();
        dispatch_blobs_command(&mut app, &format!("stop {bad_stop}"), Some(&bridge));
        assert!(
            app.chat_lines[before..]
                .iter()
                .any(|l| l.contains("invalid stop id")),
            "stop must reject `{bad_stop}`"
        );
    }
    for bad_target in [
        "bad\u{3164}target",
        "bad\u{202E}target",
        "bad\u{009B}target",
        "bad\u{E0001}target",
    ] {
        let before = app.chat_lines.len();
        dispatch_blobs_command(&mut app, &format!("explain {bad_target}"), Some(&bridge));
        assert!(
            app.chat_lines[before..]
                .iter()
                .any(|l| l.contains("invalid explain target")),
            "explain must reject `{bad_target}`"
        );
    }
    dispatch_blobs_command(&mut app, "foo", Some(&bridge));
    assert!(app.chat_lines.iter().any(|l| {
        l.contains("[blobs] usage: /blobs [status [name] | stop <id> | explain <target>]")
    }));

    // 6. AirgapLocal fails closed without attempting daemon IPC.
    let mut airgap_app = TuiApp::new();
    airgap_app.set_airgap_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Partial);
    let airgap_bridge = DaemonBridge::new(std::path::PathBuf::from("/nonexistent/srx-airgap-tui"));
    dispatch_blobs_command(&mut airgap_app, "", Some(&airgap_bridge));
    assert!(
        airgap_app
            .chat_lines
            .iter()
            .any(|l| l.contains("active=0") && l.contains("tier=AirgapLocal"))
    );

    stop.store(true, Ordering::Release);
    let _ = std::os::unix::net::UnixStream::connect(&sock);
    let _ = bg.join();
    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}
