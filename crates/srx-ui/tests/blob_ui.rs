#![forbid(unsafe_code)]

//! Live mock-UDS integration tests for `srx-ui` Shared Artifacts (`BlobSwarm`) actions.

#[cfg(unix)]
#[test]
fn desktop_shell_blob_actions_roundtrip_live_uds_daemon() -> Result<(), Box<dyn std::error::Error>>
{
    use srx_icons::theme::ThemeId;
    use srx_proto::{
        BlobExplainRequest, BlobExplainResponse, BlobStageState, BlobStatusRequest,
        BlobStatusResponse, BlobStopRequest, BlobSwarmSummary, BlobWorkerMode, CMD_PING,
        EgressTier, FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope,
        SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use srx_ui::backend::HeadlessDesktopBackend;
    use srx_ui::daemon::{DesktopLiveAction, DesktopLiveResult};
    use srx_ui::shell::DesktopShell;
    use std::os::unix::net::UnixListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let state_dir = std::path::PathBuf::from(format!("/tmp/srx-ub-{}-{nanos}", std::process::id()));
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
            let mut tx_seq = 1u64;
            while !stop_bg.load(Ordering::Acquire) {
                let Ok((_, req)) = read_wire_frame(&mut stream, false, &mut rx) else {
                    break;
                };
                let body = match req.kind {
                    CMD_PING => serde_json::to_vec(&serde_json::json!({
                        "egress_tier": EgressTier::LanVpnMesh,
                    }))
                    .unwrap_or_default(),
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
                        serde_json::to_vec(&serde_json::json!({ "stopped": ok }))
                            .unwrap_or_default()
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
                if write_wire_frame(
                    &mut stream,
                    SocketPlane::Client,
                    FrameFlags::empty(),
                    tx_seq,
                    &resp,
                    false,
                )
                .is_err()
                {
                    break;
                }
                tx_seq += 1;
            }
        }
    });

    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        false,
        ThemeId::ShunyaDark,
    );
    shell.attach_daemon(state_dir.clone());
    shell.set_airgap_posture(
        EgressTier::LanVpnMesh,
        srx_proto::HostRadioAdvisory::Partial,
    );

    // 1. Unfiltered status updates shell.blob_view and posture_badges().
    let res = shell.dispatch_live_action(DesktopLiveAction::BlobStatus(None))?;
    assert!(matches!(
        res,
        DesktopLiveResult::BlobSurface(ref v)
            if v.active_count == 2 && v.egress_tier == EgressTier::LanVpnMesh
    ));
    assert_eq!(shell.blob_view.active_count, 2);
    assert_eq!(shell.blob_view.entries[0].name, "weights");
    assert!(shell.posture_badges().iter().any(|b| b == "BLOB:1D/1S"));

    // 2. Filtered status forwards name filter.
    let res =
        shell.dispatch_live_action(DesktopLiveAction::BlobStatus(Some("weights".to_owned())))?;
    assert!(matches!(res, DesktopLiveResult::BlobSurface(ref v) if v.active_count == 1));
    assert_eq!(shell.blob_view.active_count, 1);

    // 3. Stop returns stopped=true.
    let res = shell.dispatch_live_action(DesktopLiveAction::BlobStop("weights".to_owned()))?;
    assert!(matches!(
        res,
        DesktopLiveResult::BlobStopped { ref id, stopped: true } if id == "weights"
    ));

    // 4. Explain returns sanitized explanation.
    let res = shell.dispatch_live_action(DesktopLiveAction::BlobExplain(
        ".srx/blobs/model.toml".to_owned(),
    ))?;
    assert!(matches!(
        res,
        DesktopLiveResult::BlobExplain(ref v)
            if v.target == ".srx/blobs/model.toml"
                && v.reason == "public tracker stripped"
                && v.stripped_hints == 3
                && !v.allowed
    ));

    // 5. Reject invalid inputs fail-closed.
    for bad_filter in [
        "../etc",
        "bad\u{3164}name",
        "bad\u{202E}name",
        "bad\u{009B}name",
        "bad\u{E0001}name",
    ] {
        assert!(
            shell
                .dispatch_live_action(DesktopLiveAction::BlobStatus(Some(bad_filter.to_owned())))
                .is_err(),
            "BlobStatus must reject `{bad_filter}`"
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
        assert!(
            shell
                .dispatch_live_action(DesktopLiveAction::BlobStop(bad_stop.to_owned()))
                .is_err(),
            "BlobStop must reject `{bad_stop}`"
        );
    }
    for bad_target in [
        "bad\u{0000}target",
        "bad\u{3164}target",
        "bad\u{202E}target",
        "bad\u{009B}target",
        "bad\u{E0001}target",
    ] {
        assert!(
            shell
                .dispatch_live_action(DesktopLiveAction::BlobExplain(bad_target.to_owned()))
                .is_err(),
            "BlobExplain must reject `{bad_target}`"
        );
    }

    // Close persistent client before waking listener loop to exit cleanly.
    drop(shell);
    stop.store(true, Ordering::Release);
    let _ = std::os::unix::net::UnixStream::connect(&sock);
    let _ = bg.join();
    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}
