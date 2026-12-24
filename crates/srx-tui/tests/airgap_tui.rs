#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for persistent `[AIRGAP:LOCAL]` and `[BLE:ACTIVE]` header badges in `srx-tui`.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use srx_kit::ProximitySurfaceView;
use srx_proto::{EgressTier, HostRadioAdvisory};
use srx_tui::{TuiApp, render_app};

fn render_header_text(app: &TuiApp) -> Result<String, Box<dyn std::error::Error>> {
    let backend = TestBackend::new(140, 32);
    let mut terminal = Terminal::new(backend)?;
    terminal.draw(|frame| render_app(frame, app))?;
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..3u16 {
        for x in 0..140u16 {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }
    Ok(text)
}

#[test]
fn tui_header_shows_airgap_and_ble_badges_with_airgap_override()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TuiApp::new();
    let initial = render_header_text(&app)?;
    assert!(initial.contains("[AIRGAP:LOCAL]"), "header was:\n{initial}");
    assert!(!initial.contains("[BLE:ACTIVE]"), "header was:\n{initial}");

    // Under AirgapLocal, attempting to activate proximity stays overridden.
    app.set_proximity_view(ProximitySurfaceView::active(600, None));
    assert!(!app.proximity_view.radio_active);
    let still_airgap = render_header_text(&app)?;
    assert!(still_airgap.contains("[AIRGAP:LOCAL]"));
    assert!(!still_airgap.contains("[BLE:ACTIVE]"));

    // Transition to LanVpnMesh and activate proximity badge.
    app.set_airgap_posture(EgressTier::LanVpnMesh, HostRadioAdvisory::Clear);
    app.set_proximity_view(ProximitySurfaceView::active(600, None));
    let active_ble = render_header_text(&app)?;
    assert!(!active_ble.contains("[AIRGAP:LOCAL]"));
    assert!(
        active_ble.contains("[BLE:ACTIVE]"),
        "header was:\n{active_ble}"
    );

    // Returning to AirgapLocal immediately suppresses [BLE:ACTIVE].
    app.set_airgap_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Partial);
    assert!(!app.proximity_view.radio_active);
    let reverted = render_header_text(&app)?;
    assert!(reverted.contains("[AIRGAP:LOCAL]"));
    assert!(!reverted.contains("[BLE:ACTIVE]"));
    Ok(())
}

#[test]
fn tui_proximity_disclosure_line_respects_airgap_override() {
    let mut app = TuiApp::new();
    assert_eq!(app.proximity_disclosure_line(), None);

    app.set_proximity_view(ProximitySurfaceView::active(900, None));
    assert_eq!(app.proximity_disclosure_line(), None);

    app.set_airgap_posture(EgressTier::LanVpnMesh, HostRadioAdvisory::Clear);
    app.set_proximity_view(ProximitySurfaceView::active(900, None));
    let line = app.proximity_disclosure_line();
    let Some(text) = line else {
        panic!("expected proximity disclosure line when active under LanVpnMesh");
    };
    assert!(text.contains("0x2A00"), "disclosure was: {text}");
    assert!(
        text.contains("Bluetooth controller"),
        "disclosure was: {text}"
    );
    assert!(text.contains("900s"), "disclosure was: {text}");
    assert!(
        text.contains("srx bundle export --change <id>"),
        "disclosure was: {text}"
    );

    app.set_proximity_view(ProximitySurfaceView::active(900, None).with_dtn_telemetry(
        Some("l2cap_coc".to_owned()),
        5,
        2,
        3,
        1,
    ));
    let tel_line = app.proximity_disclosure_line();
    let Some(tel_text) = tel_line else {
        panic!("expected DTN telemetry disclosure line");
    };
    assert!(
        tel_text.contains("[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1"),
        "disclosure was: {tel_text}"
    );

    app.set_airgap_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Partial);
    assert_eq!(app.proximity_disclosure_line(), None);
}

#[test]
fn tui_header_keeps_airgap_and_approval_beacons_visible_at_80_cols()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{ApprovalCard, ContentDigest, SessionId, Sha256Digest};
    use srx_tui::ApprovalModal;

    let mut app = TuiApp::new();
    let mut modal = ApprovalModal::new(ApprovalCard {
        request_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        worktree_label: "wt-main".to_owned(),
        agent_label: "agent-1".to_owned(),
        action_digest: ContentDigest([3u8; 32]),
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        determining_policy_ids: vec!["inv-5-egress-require-approval".to_owned()],
        scope_summary: "egress call".to_owned(),
        command_preview: "curl https://example.com".to_owned(),
        diff_hunks: Vec::new(),
        impacted_file_count: 1,
        impacted_symbol_count: 1,
        top_impacted_paths: vec!["src/lib.rs".to_owned()],
        action_risk: 2,
        reversible: true,
        tainted: false,
        session_scope_eligible: true,
        prompt_options: vec!["Allow once".to_owned(), "Deny".to_owned()],
        arming_deadzone_ms: 400,
        expires_ns: 9_999_999_999,
    });
    modal.minimized = true;
    app.approval_modal = Some(modal);

    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend)?;
    terminal.draw(|frame| render_app(frame, &app))?;
    let buf = terminal.backend().buffer();
    let mut header = String::new();
    for y in 0..3u16 {
        for x in 0..80u16 {
            header.push_str(buf[(x, y)].symbol());
        }
        header.push('\n');
    }
    assert!(header.contains("[AIRGAP:LOCAL]"), "header was:\n{header}");
    assert!(
        header.contains("[APPROVAL PENDING (Alt+A)]"),
        "header was:\n{header}"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn tui_daemon_bridge_syncs_egress_and_proximity_badges_live()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        CMD_PING, FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope,
        SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use srx_tui::DaemonBridge;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = PathBuf::from(format!(
        "/tmp/stui-{}-{}",
        std::process::id(),
        nanos % 1_000_000
    ));
    std::fs::create_dir_all(&dir)?;
    let sock = dir.join("client.sock");
    let listener = UnixListener::bind(&sock)?;
    listener.set_nonblocking(true)?;
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_srv = std::sync::Arc::clone(&stop);

    let server = std::thread::spawn(move || {
        let mut accepted = 0usize;
        while accepted < 2 && !stop_srv.load(std::sync::atomic::Ordering::Relaxed) {
            let Ok((mut s, _)) = listener.accept() else {
                std::thread::sleep(std::time::Duration::from_millis(5));
                continue;
            };
            accepted += 1;
            let _ = s.set_nonblocking(false);
            let mut rx = StreamSeqTracker::new();
            let Ok((_h, hello)) = read_wire_frame(&mut s, true, &mut rx) else {
                continue;
            };
            if hello.kind != KIND_CLIENT_HELLO {
                continue;
            }
            let mut sh_bytes = Vec::with_capacity(36);
            sh_bytes.extend_from_slice(&[1u8, 0u8]);
            sh_bytes.extend_from_slice(&[3u8; 32]);
            sh_bytes.extend_from_slice(&[0u8, 0u8]);
            let sh = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: KIND_SERVER_HELLO,
                body_bytes: sh_bytes,
                ext_bytes: Vec::new(),
            };
            if write_wire_frame(
                &mut s,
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
            if read_wire_frame(&mut s, true, &mut rx).is_err() {
                continue;
            }
            let mut tx_seq = 1u64;
            while let Ok((_hdr, req)) = read_wire_frame(&mut s, false, &mut rx) {
                let body_bytes = match req.kind {
                    CMD_PING => br#"{"egress_tier":1}"#.to_vec(),
                    k if k == rpc_kind::CMD_PROXIMITY_STATUS => {
                        br#"{"active":true,"remaining_ttl_secs":900}"#.to_vec()
                    }
                    _ => b"[]".to_vec(),
                };
                let resp = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: req.kind,
                    body_bytes,
                    ext_bytes: Vec::new(),
                };
                if write_wire_frame(
                    &mut s,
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

    let mut bridge = DaemonBridge::new(dir.clone());
    let mut app = TuiApp::new();
    assert!(bridge.sync_into(&mut app));
    assert_eq!(app.airgap_view.egress_tier, EgressTier::LanVpnMesh);
    assert!(app.proximity_view.radio_active);
    assert_eq!(app.proximity_view.ttl_remaining_secs, 900);
    let header = render_header_text(&app)?;
    assert!(!header.contains("[AIRGAP:LOCAL]"), "header was:\n{header}");
    assert!(header.contains("[BLE:ACTIVE]"), "header was:\n{header}");

    let prox = bridge
        .query_proximity_status()
        .map_err(|e| format!("query_proximity_status: {e}"))?;
    assert!(prox.radio_active);
    assert_eq!(prox.ttl_remaining_secs, 900);

    drop(bridge);
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = server.join();
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
