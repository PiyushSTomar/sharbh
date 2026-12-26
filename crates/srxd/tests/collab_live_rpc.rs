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

#[test]
fn collab_worker_jail_plan_and_idle_reap_guards() {
    use std::path::Path;
    use std::time::{Duration, Instant};

    let airgap_plan = srxd::collab::build_collab_worker_jail_plan(
        Path::new("/usr/local/bin/srx-collab-worker"),
        Path::new("/tmp/srx-state"),
        "room-1",
        Some("https://relay.example.org/p2p"),
        EgressTier::AirgapLocal,
        60,
    );
    assert!(airgap_plan.deny_network);
    assert!(!airgap_plan.allow_udp);
    assert!(airgap_plan.clean_env.is_empty());

    let relay_plan = srxd::collab::build_collab_worker_jail_plan(
        Path::new("/usr/local/bin/srx-collab-worker"),
        Path::new("/tmp/srx-state"),
        "room-1",
        Some("https://relay.example.org/p2p"),
        EgressTier::InternetRelay,
        60,
    );
    assert!(!relay_plan.deny_network);
    assert!(relay_plan.allow_udp);
    assert!(relay_plan.command.iter().any(|a| a == "--relay-url"));

    let mut state = CollabDaemonState::default();
    state.set_idle_ttl_secs(1);
    assert!(
        state
            .join(&CollabJoinReq {
                thread_id: "room-ttl".to_owned(),
                relay_url: Some("https://relay.example.org/p2p".to_owned()),
                egress: EgressTier::InternetRelay,
                plane: SocketPlane::Client,
                proto_version: ProtoVersion::CURRENT,
            })
            .is_ok()
    );
    assert!(
        state
            .leave(&CollabLeaveReq {
                room_id: "room-ttl".to_owned(),
            })
            .is_ok()
    );
    assert!(!state.reap_if_idle(Instant::now()));
    assert!(state.reap_if_idle(Instant::now() + Duration::from_secs(2)));
    assert!(!state.reap_if_idle(Instant::now() + Duration::from_secs(10)));

    // ensure_worker_spawned fails closed on AirgapLocal, bad room_id, SSRF relay, and symlink state_dir.
    let base = std::env::temp_dir().join(format!(
        "srxd-collab-guard-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let _ = std::fs::create_dir_all(&base);
    assert!(
        state
            .ensure_worker_spawned(&base, "room-1", None, EgressTier::AirgapLocal)
            .is_none()
    );
    assert!(
        state
            .ensure_worker_spawned(&base, "../bad", None, EgressTier::InternetRelay)
            .is_none()
    );
    assert!(
        state
            .ensure_worker_spawned(
                &base,
                "room-1",
                Some("https://127.0.0.1/relay"),
                EgressTier::InternetRelay,
            )
            .is_none()
    );
    #[cfg(unix)]
    {
        let sym_state = base.join("sym-state");
        std::os::unix::fs::symlink(&base, &sym_state)
            .unwrap_or_else(|e| panic!("symlink state_dir: {e}"));
        assert!(
            state
                .ensure_worker_spawned(&sym_state, "room-1", None, EgressTier::InternetRelay)
                .is_none()
        );
    }

    // join rejects whitespace-padded and Unicode-tag relay URLs.
    for bad_relay in [
        " https://relay.example.org/p2p",
        "https://relay.example.org/\u{E0041}",
    ] {
        assert!(
            state
                .join(&CollabJoinReq {
                    thread_id: "room-ok".to_owned(),
                    relay_url: Some(bad_relay.to_owned()),
                    egress: EgressTier::InternetRelay,
                    plane: SocketPlane::Client,
                    proto_version: ProtoVersion::CURRENT,
                })
                .is_err()
        );
    }

    // leave rejects mismatched room_id without tearing down the active room.
    assert!(
        state
            .join(&CollabJoinReq {
                thread_id: "active-room".to_owned(),
                relay_url: Some("https://relay.example.org/p2p".to_owned()),
                egress: EgressTier::InternetRelay,
                plane: SocketPlane::Client,
                proto_version: ProtoVersion::CURRENT,
            })
            .is_ok()
    );
    assert!(
        state
            .leave(&CollabLeaveReq {
                room_id: "other-room".to_owned(),
            })
            .is_err()
    );
    assert_eq!(state.active_room(), Some("active-room"));

    // peer_cursors rejects invalid room_id and Unicode-tag doc_id.
    assert!(
        state
            .peer_cursors(&CollabPeerCursorsReq {
                room_id: "../bad".to_owned(),
                doc_id: None,
            })
            .is_err()
    );
    assert!(
        state
            .peer_cursors(&CollabPeerCursorsReq {
                room_id: "active-room".to_owned(),
                doc_id: Some("doc\u{E0041}".to_owned()),
            })
            .is_err()
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[tokio::test]
async fn live_uds_collab_rpc_roundtrip_and_plane_enforcement() {
    use srx_proto::{
        CMD_COLLAB_FOLLOW, CMD_COLLAB_JOIN, CMD_COLLAB_LEAVE, CMD_COLLAB_PEER_CURSORS,
        CMD_COLLAB_VOICE_STATE, CollabFollowResp, CollabJoinResp, CollabLeaveResp,
        CollabPeerCursorsResp, CollabVoiceStateResp, LocalRpcClient,
    };
    use srxd::{DaemonConfig, server::serve_daemon};
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::sync::Notify;

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("srxd-collab-uds-{nanos}"));
    let state_dir = base.join("state");
    let work_dir = base.join("work");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir state: {e}"));
    std::fs::create_dir_all(&work_dir).unwrap_or_else(|e| panic!("mkdir work: {e}"));

    let rt = Arc::new(
        DaemonRuntime::open(DaemonConfig::zero_config(state_dir, work_dir))
            .unwrap_or_else(|e| panic!("open runtime: {e}")),
    );
    let client_sock = rt.client_sock.clone();
    let worker_sock = rt.worker_sock.clone();
    let shutdown = Arc::new(Notify::new());
    let server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));

    for _ in 0..40 {
        if client_sock.exists() && worker_sock.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    // Worker plane may read cursors, but cannot mutate room/follow/voice state.
    let join_bytes = serde_json::to_vec(&CollabJoinReq {
        thread_id: "uds-room".to_owned(),
        relay_url: Some("https://relay.example.org/p2p".to_owned()),
        egress: EgressTier::InternetRelay,
        plane: SocketPlane::Client,
        proto_version: ProtoVersion::CURRENT,
    })
    .unwrap_or_default();
    for (op, body) in [
        (CMD_COLLAB_JOIN, join_bytes.clone()),
        (
            CMD_COLLAB_LEAVE,
            serde_json::to_vec(&CollabLeaveReq {
                room_id: "uds-room".to_owned(),
            })
            .unwrap_or_default(),
        ),
        (
            CMD_COLLAB_FOLLOW,
            serde_json::to_vec(&CollabFollowReq {
                target_node_id: Some([2u8; 32]),
            })
            .unwrap_or_default(),
        ),
        (
            CMD_COLLAB_VOICE_STATE,
            serde_json::to_vec(&CollabVoiceStateReq {
                room_id: "uds-room".to_owned(),
                muted: true,
                deafened: false,
            })
            .unwrap_or_default(),
        ),
    ] {
        let env = srx_proto::RpcEnvelope {
            proto_version: srxd::DAEMON_PROTO_VERSION,
            kind: op,
            body_bytes: body,
            ext_bytes: Vec::new(),
        };
        assert!(matches!(
            rt.handle_rpc(SocketPlane::Worker, &env),
            Err(srxd::DaemonError::UnauthorizedPlane(got)) if got == op
        ));
    }
    let w_env = srx_proto::RpcEnvelope {
        proto_version: srxd::DAEMON_PROTO_VERSION,
        kind: CMD_COLLAB_PEER_CURSORS,
        body_bytes: serde_json::to_vec(&CollabPeerCursorsReq {
            room_id: "uds-room".to_owned(),
            doc_id: None,
        })
        .unwrap_or_default(),
        ext_bytes: Vec::new(),
    };
    let (w_cursors, _) = rt
        .handle_rpc(SocketPlane::Worker, &w_env)
        .unwrap_or_else(|e| panic!("worker peer cursors: {e}"));
    let _: CollabPeerCursorsResp =
        serde_json::from_slice(&w_cursors).unwrap_or_else(|e| panic!("decode cursors: {e}"));

    let c_sock = client_sock.clone();
    tokio::task::spawn_blocking(move || {
        // Client plane enforces AirgapLocal and SSRF refusals, then completes full lifecycle.
        let mut client = LocalRpcClient::connect(&c_sock, SocketPlane::Client)
            .unwrap_or_else(|e| panic!("connect client: {e}"));
        assert!(
            client
                .call_raw(
                    CMD_COLLAB_JOIN,
                    serde_json::to_vec(&CollabJoinReq {
                        thread_id: "uds-room".to_owned(),
                        relay_url: Some("https://relay.example.org/p2p".to_owned()),
                        egress: EgressTier::AirgapLocal,
                        plane: SocketPlane::Client,
                        proto_version: ProtoVersion::CURRENT,
                    })
                    .unwrap_or_default(),
                )
                .is_err()
        );
        assert!(
            client
                .call_raw(
                    CMD_COLLAB_JOIN,
                    serde_json::to_vec(&CollabJoinReq {
                        thread_id: "uds-room".to_owned(),
                        relay_url: Some("https://collab.zed.dev/ws".to_owned()),
                        egress: EgressTier::InternetRelay,
                        plane: SocketPlane::Client,
                        proto_version: ProtoVersion::CURRENT,
                    })
                    .unwrap_or_default(),
                )
                .is_err()
        );

        let joined_raw = client
            .call_raw(CMD_COLLAB_JOIN, join_bytes)
            .unwrap_or_else(|e| panic!("client join: {e}"));
        let joined: CollabJoinResp =
            serde_json::from_slice(&joined_raw).unwrap_or_else(|e| panic!("decode join: {e}"));
        assert!(joined.joined);
        assert_eq!(joined.room_id, "uds-room");

        let followed_raw = client
            .call_raw(
                CMD_COLLAB_FOLLOW,
                serde_json::to_vec(&CollabFollowReq {
                    target_node_id: Some([2u8; 32]),
                })
                .unwrap_or_default(),
            )
            .unwrap_or_else(|e| panic!("client follow: {e}"));
        let followed: CollabFollowResp =
            serde_json::from_slice(&followed_raw).unwrap_or_else(|e| panic!("decode follow: {e}"));
        assert_eq!(followed.following_node_id, Some([2u8; 32]));

        let voice_raw = client
            .call_raw(
                CMD_COLLAB_VOICE_STATE,
                serde_json::to_vec(&CollabVoiceStateReq {
                    room_id: "uds-room".to_owned(),
                    muted: false,
                    deafened: true,
                })
                .unwrap_or_default(),
            )
            .unwrap_or_else(|e| panic!("client voice: {e}"));
        let voice: CollabVoiceStateResp =
            serde_json::from_slice(&voice_raw).unwrap_or_else(|e| panic!("decode voice: {e}"));
        assert!(voice.deafened && voice.muted);

        let left_raw = client
            .call_raw(
                CMD_COLLAB_LEAVE,
                serde_json::to_vec(&CollabLeaveReq {
                    room_id: "uds-room".to_owned(),
                })
                .unwrap_or_default(),
            )
            .unwrap_or_else(|e| panic!("client leave: {e}"));
        let left: CollabLeaveResp =
            serde_json::from_slice(&left_raw).unwrap_or_else(|e| panic!("decode leave: {e}"));
        assert!(left.left && left.idle_reap_started);
    })
    .await
    .unwrap_or_else(|e| panic!("blocking task panicked: {e}"));

    shutdown.notify_one();
    let _ = tokio::time::timeout(Duration::from_secs(5), server_task).await;
    let _ = std::fs::remove_dir_all(&base);
}
