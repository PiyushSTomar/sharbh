#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `DesktopShell` air-gap and proximity posture badges (`ADR-0017`/`ADR-0018`).

use srx_icons::theme::ThemeId;
use srx_kit::{
    AIRGAP_BADGE_LOCAL, PROXIMITY_BADGE_ACTIVE, ProximitySurfaceView, sanitize_lane_b_display,
};
use srx_proto::{EgressTier, HostRadioAdvisory};
use srx_ui::{DesktopShell, HeadlessDesktopBackend};

#[test]
fn desktop_shell_enforces_posture_badges_and_airgap_override() {
    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        false,
        ThemeId::SharbhDark,
    );
    assert_eq!(shell.posture_badges(), vec![AIRGAP_BADGE_LOCAL.to_owned()]);

    // Proximity cannot activate under default AirgapLocal.
    shell.set_proximity_view(ProximitySurfaceView::active(1_200, None));
    assert!(!shell.proximity_view.radio_active);
    assert_eq!(shell.posture_badges(), vec![AIRGAP_BADGE_LOCAL.to_owned()]);
    assert!(shell.proximity_disclosures().is_empty());

    // Switching to LanVpnMesh allows active BLE:ACTIVE badge.
    shell.set_airgap_posture(EgressTier::LanVpnMesh, HostRadioAdvisory::Clear);
    assert!(shell.posture_badges().is_empty());
    assert!(shell.proximity_disclosures().is_empty());
    shell.set_proximity_view(ProximitySurfaceView::active(1_200, None));
    assert_eq!(
        shell.posture_badges(),
        vec![PROXIMITY_BADGE_ACTIVE.to_owned()]
    );
    let disclosures = shell.proximity_disclosures();
    assert_eq!(disclosures.len(), 4);
    assert!(disclosures[0].contains("0x2A00"));
    assert!(disclosures[1].contains("Bluetooth controller"));
    assert!(disclosures[2].contains("1200s"));
    assert!(disclosures[3].contains("srx bundle export --change <id>"));

    shell.set_proximity_view(
        ProximitySurfaceView::active(1_200, None).with_dtn_telemetry(
            Some("l2cap_coc".to_owned()),
            4,
            1,
            3,
            2,
        ),
    );
    assert_eq!(
        shell.dtn_spool_summary().as_deref(),
        Some("[BLE:L2CAP] q=4 ctrl=1 bulk=3 tomb=2")
    );
    let tel_disclosures = shell.proximity_disclosures();
    assert_eq!(tel_disclosures.len(), 5);
    assert_eq!(tel_disclosures[4], "[BLE:L2CAP] q=4 ctrl=1 bulk=3 tomb=2");

    // Reverting to AirgapLocal clears proximity immediately.
    shell.set_airgap_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Active);
    assert!(!shell.proximity_view.radio_active);
    assert_eq!(shell.dtn_spool_summary(), None);
    assert!(shell.proximity_disclosures().is_empty());
    assert_eq!(shell.posture_badges(), vec![AIRGAP_BADGE_LOCAL.to_owned()]);

    // Lane B diff sanitization strips ANSI escapes and BiDi overrides.
    let raw = "\x1b[31m-secret\x1b[0m\u{202E}rlo\n+ok";
    assert_eq!(sanitize_lane_b_display(raw), "-secretrlo\n+ok");
}

#[cfg(unix)]
#[test]
fn ui_daemon_bridge_polls_egress_and_proximity_status_live()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        CMD_PING, FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope,
        SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use srx_ui::UiDaemonBridge;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = PathBuf::from(format!(
        "/tmp/sui-{}-{}",
        std::process::id(),
        nanos % 1_000_000
    ));
    std::fs::create_dir_all(&dir)?;
    let sock = dir.join("client.sock");
    let listener = UnixListener::bind(&sock)?;

    let server = std::thread::spawn(move || {
        let Ok((mut s, _)) = listener.accept() else {
            return;
        };
        let mut rx = StreamSeqTracker::new();
        let Ok((_h, hello)) = read_wire_frame(&mut s, true, &mut rx) else {
            return;
        };
        if hello.kind != KIND_CLIENT_HELLO {
            return;
        }
        let mut sh_bytes = Vec::with_capacity(36);
        sh_bytes.extend_from_slice(&[1u8, 0u8]);
        sh_bytes.extend_from_slice(&[4u8; 32]);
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
            return;
        }
        if read_wire_frame(&mut s, true, &mut rx).is_err() {
            return;
        }
        let mut tx_seq = 1u64;
        while let Ok((_hdr, req)) = read_wire_frame(&mut s, false, &mut rx) {
            let body_bytes = match req.kind {
                CMD_PING => br#"{"egress_tier":1}"#.to_vec(),
                k if k == rpc_kind::CMD_PROXIMITY_STATUS => {
                    br#"{"active":true,"remaining_ttl_secs":450}"#.to_vec()
                }
                k if k == rpc_kind::PLUGIN_LIST => br#"{"safe_mode":false,"plugins":[]}"#.to_vec(),
                k if k == rpc_kind::PLUGIN_UI_SLOT_LIST => br#"{"slots":[]}"#.to_vec(),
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
    });

    let snap = UiDaemonBridge::new(dir.clone()).poll();
    let _ = server.join();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(snap.connected);
    assert_eq!(snap.egress_tier, Some(EgressTier::LanVpnMesh));
    assert!(snap.proximity_view.radio_active);
    assert_eq!(snap.proximity_view.ttl_remaining_secs, 450);
    assert_eq!(snap.proximity_view.badge_label, PROXIMITY_BADGE_ACTIVE);

    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        false,
        ThemeId::SharbhDark,
    );
    shell.set_airgap_posture(
        snap.egress_tier.unwrap_or(EgressTier::AirgapLocal),
        HostRadioAdvisory::Partial,
    );
    shell.set_proximity_view(snap.proximity_view);
    assert_eq!(
        shell.posture_badges(),
        vec![PROXIMITY_BADGE_ACTIVE.to_owned()]
    );
    Ok(())
}
