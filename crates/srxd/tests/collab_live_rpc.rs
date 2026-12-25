//! Integration tests for resident `srxd` live collaboration RPCs (`CMD_COLLAB_*`, `0x00D0..=0x00D4`).

use srx_proto::{
    CapFlags, CollabFollowReq, CollabJoinReq, CollabLeaveReq, CollabPeerCursorDto,
    CollabPeerCursorsReq, CollabVoiceStateReq, EgressTier, ProtoVersion, SocketPlane,
};
use srxd::DaemonRuntime;
use srxd::collab::{CollabDaemonState, MAX_DAEMON_FOLLOW_PEERS};

#[test]
fn daemon_advertises_collab_live_v1_capability() {
    assert!(DaemonRuntime::DAEMON_SUPPORTED_CAPS.contains(CapFlags::COLLAB_LIVE_V1));
}

#[test]
fn collab_join_enforces_plane_airgap_bidi_and_ssrf_guards() {
    let mut state = CollabDaemonState::default();

    // Worker plane rejected.
    assert!(
        state
            .join(&CollabJoinReq {
                thread_id: "thread-1".to_owned(),
                relay_url: Some("https://relay.example.org/p2p".to_owned()),
                egress: EgressTier::InternetRelay,
                plane: SocketPlane::Worker,
                proto_version: ProtoVersion::CURRENT,
            })
            .is_err()
    );

    // AirgapLocal hard-blocked.
    assert!(
        state
            .join(&CollabJoinReq {
                thread_id: "thread-1".to_owned(),
                relay_url: Some("https://relay.example.org/p2p".to_owned()),
                egress: EgressTier::AirgapLocal,
                plane: SocketPlane::Client,
                proto_version: ProtoVersion::CURRENT,
            })
            .is_err()
    );

    // BiDi / invalid thread IDs rejected.
    for bad_id in ["bad\u{202E}id", "../escape", ""] {
        assert!(
            state
                .join(&CollabJoinReq {
                    thread_id: bad_id.to_owned(),
                    relay_url: None,
                    egress: EgressTier::InternetRelay,
                    plane: SocketPlane::Client,
                    proto_version: ProtoVersion::CURRENT,
                })
                .is_err(),
            "expected refusal for thread_id {bad_id:?}"
        );
    }

    // Zed/Delta clouds and SSRF relay URLs refused.
    for bad_url in [
        "https://collab.zed.dev/ws",
        "https://delta.dev/thread",
        "wss://sub.zed.industries/api",
        "https://127.0.0.1:8443/relay",
        "https://169.254.169.254/latest/meta-data",
        "https://[::ffff:127.0.0.1]/relay",
    ] {
        assert!(
            state
                .join(&CollabJoinReq {
                    thread_id: "thread-1".to_owned(),
                    relay_url: Some(bad_url.to_owned()),
                    egress: EgressTier::InternetRelay,
                    plane: SocketPlane::Client,
                    proto_version: ProtoVersion::CURRENT,
                })
                .is_err(),
            "expected refusal for relay {bad_url}"
        );
    }

    // Valid self-hosted HTTPS relay succeeds.
    let resp = match state.join(&CollabJoinReq {
        thread_id: "thread-42".to_owned(),
        relay_url: Some("https://relay.example.org/p2p".to_owned()),
        egress: EgressTier::InternetRelay,
        plane: SocketPlane::Client,
        proto_version: ProtoVersion::CURRENT,
    }) {
        Ok(r) => r,
        Err(e) => panic!("expected valid join to succeed: {e}"),
    };
    assert!(resp.joined);
    assert_eq!(resp.room_id, "thread-42");
    assert_eq!(state.active_room(), Some("thread-42"));
    assert!(!state.idle_reap_started());
}

#[test]
fn collab_follow_voice_cursors_and_leave_enforce_invariants() {
    let local = [1u8; 32];
    let b = [2u8; 32];
    let c = [3u8; 32];
    let mut state = CollabDaemonState::new(local);

    // Voice fails closed before joining any room.
    assert!(
        state
            .voice_state(&CollabVoiceStateReq {
                room_id: "thread-42".to_owned(),
                muted: true,
                deafened: false,
            })
            .is_err()
    );

    // Follow rejects zero ID, self, and cycle B -> C -> local.
    assert!(
        state
            .follow(&CollabFollowReq {
                target_node_id: Some([0u8; 32]),
            })
            .is_err()
    );
    assert!(
        state
            .follow(&CollabFollowReq {
                target_node_id: Some(local),
            })
            .is_err()
    );
    assert!(state.set_peer_follow(b, Some(c)).is_ok());
    assert!(state.set_peer_follow(c, Some(local)).is_ok());
    assert!(
        state
            .follow(&CollabFollowReq {
                target_node_id: Some(b),
            })
            .is_err()
    );
    assert!(state.set_peer_follow(c, None).is_ok());
    assert!(
        state
            .follow(&CollabFollowReq {
                target_node_id: Some(b),
            })
            .is_ok()
    );

    // Enforce MAX_DAEMON_FOLLOW_PEERS cap.
    let mut capped = CollabDaemonState::new(local);
    for i in 1..=MAX_DAEMON_FOLLOW_PEERS {
        let mut follower = [0u8; 32];
        let idx = i as u16;
        follower[0] = (idx & 0xff) as u8;
        follower[1] = (idx >> 8) as u8;
        let target = [0xffu8; 32];
        assert!(capped.set_peer_follow(follower, Some(target)).is_ok());
    }
    let mut extra = [0xeeu8; 32];
    extra[31] = 1;
    assert!(capped.set_peer_follow(extra, Some([0xffu8; 32])).is_err());

    // Join, toggle voice (deafen implies mute), query filtered cursors, and leave.
    assert!(
        state
            .join(&CollabJoinReq {
                thread_id: "thread-42".to_owned(),
                relay_url: Some("https://relay.example.org/p2p".to_owned()),
                egress: EgressTier::InternetRelay,
                plane: SocketPlane::Client,
                proto_version: ProtoVersion::CURRENT,
            })
            .is_ok()
    );
    let voice = match state.voice_state(&CollabVoiceStateReq {
        room_id: "thread-42".to_owned(),
        muted: false,
        deafened: true,
    }) {
        Ok(v) => v,
        Err(e) => panic!("voice_state failed: {e}"),
    };
    assert!(voice.deafened);
    assert!(voice.muted);

    assert!(
        state
            .upsert_cursor(CollabPeerCursorDto {
                node_id: b,
                device_label: "bob".to_owned(),
                doc_id: "src/lib.rs".to_owned(),
                line: 10,
                col: 4,
                updated_lamport: 5,
            })
            .is_ok()
    );
    assert!(
        state
            .upsert_cursor(CollabPeerCursorDto {
                node_id: c,
                device_label: "carol".to_owned(),
                doc_id: "src/main.rs".to_owned(),
                line: 20,
                col: 1,
                updated_lamport: 6,
            })
            .is_ok()
    );
    let filtered = match state.peer_cursors(&CollabPeerCursorsReq {
        room_id: "thread-42".to_owned(),
        doc_id: Some("src/lib.rs".to_owned()),
    }) {
        Ok(r) => r,
        Err(e) => panic!("peer_cursors failed: {e}"),
    };
    assert_eq!(filtered.cursors.len(), 1);
    assert_eq!(filtered.cursors[0].device_label, "bob");

    let left = match state.leave(&CollabLeaveReq {
        room_id: "thread-42".to_owned(),
    }) {
        Ok(r) => r,
        Err(e) => panic!("leave failed: {e}"),
    };
    assert!(left.left);
    assert!(left.idle_reap_started);
    assert!(state.active_room().is_none());
    assert!(state.following().is_none());
    assert!(state.idle_reap_started());

    // Voice fails closed again after leaving.
    assert!(
        state
            .voice_state(&CollabVoiceStateReq {
                room_id: "thread-42".to_owned(),
                muted: true,
                deafened: false,
            })
            .is_err()
    );
}
