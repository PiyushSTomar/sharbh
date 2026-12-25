#![cfg(feature = "collab-live")]
//! Integration tests for clean-room `srx-collab-worker` (`collab-live`, `FF-105`, `FF-163`).

use ed25519_dalek::SigningKey;
use srx_collab::worker::{
    CollabLiveEngine, CollabPeerOrigin, MAX_WORKER_SNAPSHOT_BYTES, SignedDeltaEnvelope,
    authorize_local_exec, filter_ice_candidates, sign_delta_frame,
};
use srx_collab::{
    CollabError, CollabSurfaceKind, CrdtDeltaFrame, CrdtOp, PeerCursorState, PeerIdentity,
};
use srx_policy::ActorPrincipal;
use srx_proto::EgressTier;
use std::process::Command;
use std::time::{Duration, Instant};

fn peer_from_key(sk: &SigningKey, label: &str) -> PeerIdentity {
    PeerIdentity {
        node_id: sk.verifying_key().to_bytes(),
        device_label: label.to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    }
}

#[test]
fn signed_crdt_deltas_converge_and_reject_tamper_or_oversized() -> Result<(), CollabError> {
    let sk_a = SigningKey::from_bytes(&[0x11; 32]);
    let sk_b = SigningKey::from_bytes(&[0x22; 32]);
    let id_a = peer_from_key(&sk_a, "alice");
    let id_b = peer_from_key(&sk_b, "bob");

    let mut eng_a = CollabLiveEngine::new(id_a.node_id, EgressTier::InternetRelay);
    let mut eng_b = CollabLiveEngine::new(id_b.node_id, EgressTier::InternetRelay);
    eng_a.register_peer(id_a.clone());
    eng_a.register_peer(id_b.clone());
    eng_b.register_peer(id_a.clone());
    eng_b.register_peer(id_b.clone());

    let frame_a = CrdtDeltaFrame {
        version: 1,
        declared_uncompressed_bytes: 128,
        ops: vec![CrdtOp {
            op_id: [0xA1; 32],
            lamport: 1,
            peer_id: id_a.node_id,
            key: "doc.line1".to_owned(),
            value: Some("fn alpha() {}".to_owned()),
            inverse_of: None,
            deleted: false,
        }],
    };
    let frame_b = CrdtDeltaFrame {
        version: 1,
        declared_uncompressed_bytes: 128,
        ops: vec![CrdtOp {
            op_id: [0xB1; 32],
            lamport: 2,
            peer_id: id_b.node_id,
            key: "doc.line2".to_owned(),
            value: Some("fn beta() {}".to_owned()),
            inverse_of: None,
            deleted: false,
        }],
    };

    let env_a = sign_delta_frame("thread:main", &frame_a, &sk_a)?;
    let env_b = sign_delta_frame("thread:main", &frame_b, &sk_b)?;

    // Merge in opposite orders across peers.
    eng_a.verify_and_merge_delta(&env_a)?;
    eng_a.verify_and_merge_delta(&env_b)?;
    eng_b.verify_and_merge_delta(&env_b)?;
    eng_b.verify_and_merge_delta(&env_a)?;

    assert_eq!(
        eng_a.crdt.snapshot_map("thread:main")?,
        eng_b.crdt.snapshot_map("thread:main")?
    );
    assert_eq!(
        eng_a.export_bounded_snapshot("thread:main")?,
        eng_b.export_bounded_snapshot("thread:main")?
    );

    // Tampered signature rejected.
    let mut tampered = env_a.clone();
    tampered.signature[0] ^= 0xff;
    assert!(matches!(
        eng_b.verify_and_merge_delta(&tampered),
        Err(CollabError::SignatureInvalid { .. })
    ));

    // Oversized snapshot (> 8 MiB) rejected before signature verification.
    let oversized = SignedDeltaEnvelope {
        doc_id: "thread:main".to_owned(),
        author_pubkey: id_a.node_id,
        frame_bytes: vec![0u8; MAX_WORKER_SNAPSHOT_BYTES + 1],
        signature: vec![0u8; 64],
    };
    assert!(matches!(
        eng_b.verify_and_merge_delta(&oversized),
        Err(CollabError::CrdtRssBudgetExceeded { .. })
    ));
    Ok(())
}

#[test]
fn enforces_follow_cycles_airgap_ice_ssrf_and_remote_peer_denial() -> Result<(), CollabError> {
    let a = [1u8; 32];
    let b = [2u8; 32];
    let c = [3u8; 32];
    let mut engine = CollabLiveEngine::new(a, EgressTier::AirgapLocal);

    // Follow cycle rejection (B -> C -> A).
    engine.follow.set_peer_follow(b, Some(c));
    engine.follow.set_peer_follow(c, Some(a));
    assert!(engine.follow.start_following(b).is_err());
    engine.follow.set_peer_follow(c, None);
    engine.follow.start_following(b)?;
    engine.follow.update_cursor(PeerCursorState {
        node_id: b,
        device_label: "bob".to_owned(),
        doc_id: "src/lib.rs".to_owned(),
        line: 9,
        col: 2,
        selection_end: None,
        updated_lamport: 3,
    })?;
    assert_eq!(engine.follow.synced_viewport(), Some(("src/lib.rs", 9, 2)));

    // AirgapLocal hard-blocks join.
    assert!(matches!(
        engine.join_room(
            "r1",
            Some("https://relay.example.org/p2p"),
            EgressTier::AirgapLocal
        ),
        Err(CollabError::RelayDeniedByEgress { .. })
    ));

    // Cloud hosts and SSRF relays refused.
    for bad in [
        "https://collab.zed.dev/ws",
        "https://delta.dev/thread",
        "wss://sub.zed.industries/api",
        "https://169.254.169.254/latest/meta-data",
        "https://127.0.0.1:8443/relay",
        "https://[::ffff:127.0.0.1]/relay",
    ] {
        assert!(
            engine
                .join_room("r1", Some(bad), EgressTier::InternetRelay)
                .is_err(),
            "expected refusal for {bad}"
        );
    }

    // Valid self-hosted HTTPS relay succeeds.
    engine.join_room(
        "r1",
        Some("https://relay.example.org/p2p"),
        EgressTier::InternetRelay,
    )?;

    // ICE candidate suppression.
    let cands = vec![
        "candidate:1 1 UDP 2130706431 192.168.1.4 51000 typ host".to_owned(),
        "candidate:2 1 UDP 2130706431 10.0.0.2 51001 typ srflx".to_owned(),
        "candidate:3 1 UDP 1694498815 198.51.100.12 3478 typ relay".to_owned(),
    ];
    assert!(filter_ice_candidates(EgressTier::AirgapLocal, &cands).is_empty());
    let filtered = filter_ice_candidates(EgressTier::InternetRelay, &cands);
    assert_eq!(filtered.len(), 1);
    assert!(filtered[0].contains("198.51.100.12"));

    // RemotePeer denied local privileged execution.
    assert!(authorize_local_exec(CollabPeerOrigin::RemotePeer).is_err());
    assert!(
        authorize_local_exec(CollabPeerOrigin::Local(ActorPrincipal::HumanExplicitCli)).is_ok()
    );
    Ok(())
}

#[test]
fn binary_exits_after_idle_ttl_and_refuses_zed_cloud() {
    let bin = env!("CARGO_BIN_EXE_srx-collab-worker");

    let cloud = Command::new(bin)
        .args([
            "--egress",
            "internet-relay",
            "--relay-url",
            "https://collab.zed.dev/ws",
            "--idle-timeout-s",
            "1",
        ])
        .output();
    let cloud_out = match cloud {
        Ok(o) => o,
        Err(e) => panic!("failed to spawn srx-collab-worker: {e}"),
    };
    assert!(!cloud_out.status.success());

    let start = Instant::now();
    let ok = Command::new(bin)
        .args([
            "--egress",
            "internet-relay",
            "--relay-url",
            "https://relay.example.org/p2p",
            "--room-id",
            "pair-ttl",
            "--idle-timeout-s",
            "1",
        ])
        .output();
    let ok_out = match ok {
        Ok(o) => o,
        Err(e) => panic!("failed to spawn srx-collab-worker: {e}"),
    };
    assert!(ok_out.status.success());
    assert!(start.elapsed() < Duration::from_secs(10));
}
