#![cfg(feature = "proximity-ble")]
#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `ADR-0018` Phase 2 DTN sealing, `bao-tree` SACK resume,
//! TTL guard, ATT fragment caps, and `srx-proximity` worker CLI.

use ed25519_dalek::SigningKey;
use srx_collab::dtn::{
    BleAttFragment, LeafChunkSize, MockFaultRadioAdapter, PROXIMITY_DEFAULT_MAX_BYTES,
    PROXIMITY_HARD_MAX_BYTES, PROXIMITY_MAX_ATT_PAYLOAD_BYTES, PROXIMITY_MAX_FRAME_PAYLOAD_BYTES,
    PROXIMITY_MAX_LEAF_BYTES, PROXIMITY_MAX_LEAVES, PROXIMITY_MAX_MOCK_QUEUE, ProximityAuditRollup,
    ProximitySackReceiver, ProximitySealedBox, ProximityX25519Key, RadioAdapter, SessionTtlGuard,
    build_chunked_transfer, fragment_leaf, open_proximity_mailbox, seal_proximity_mailbox,
    validate_payload_size,
};
use srx_collab::{CollabSurfaceKind, MailboxEntry, PeerIdentity, PeerRegistry, WanFrame};
use std::process::Command;
use std::time::{Duration, Instant};

const PROX_BIN: &str = env!("CARGO_BIN_EXE_srx-proximity");

fn make_peer_pair() -> (SigningKey, PeerRegistry, ProximityX25519Key, [u8; 32]) {
    let sender_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let sender_id = sender_sk.verifying_key().to_bytes();
    let mut registry = PeerRegistry::new();
    registry.register(PeerIdentity {
        node_id: sender_id,
        device_label: "dev-laptop".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    });
    let recipient_key = ProximityX25519Key::from_secret_bytes([0x44u8; 32]);
    (sender_sk, registry, recipient_key, sender_id)
}

#[test]
fn sealed_mailbox_round_trip_and_reject_counters() -> Result<(), Box<dyn std::error::Error>> {
    let (sender_sk, mut registry, recipient_key, sender_id) = make_peer_pair();
    let now_ns = 1_000_000_000_000i64;
    let entry = MailboxEntry {
        recipient_node_id: [0x55u8; 32],
        sender_node_id: sender_id,
        epoch: 3,
        seq: 42,
        mls_ciphertext: b"convergent-plan-delta".to_vec(),
        expires_ns: now_ns + 60_000_000_000,
    };
    let frame = seal_proximity_mailbox(
        &entry,
        &sender_sk,
        &recipient_key.public_key(),
        false,
        "chg-001",
    )?;
    let mut rollup = ProximityAuditRollup::default();

    // Valid round-trip.
    let opened = open_proximity_mailbox(&frame, &recipient_key, &registry, now_ns, &mut rollup)?;
    assert_eq!(opened, entry);
    assert_eq!(rollup.frames_completed, 1);
    assert!(rollup.bytes_synced > 0);

    // Wrong channel dropped.
    let mut wrong_ch = frame.clone();
    wrong_ch.channel = 0x0A01;
    assert!(
        open_proximity_mailbox(&wrong_ch, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert_eq!(rollup.dropped_invalid_packets, 1);

    // Expired entry rejected.
    assert!(
        open_proximity_mailbox(
            &frame,
            &recipient_key,
            &registry,
            entry.expires_ns + 1,
            &mut rollup,
        )
        .is_err()
    );
    assert_eq!(rollup.dropped_invalid_packets, 2);

    // Tampered payload rejected by SSHSIG.
    let mut tampered = frame.clone();
    if let Some(b) = tampered.payload.last_mut() {
        *b ^= 0x01;
    }
    assert!(
        open_proximity_mailbox(&tampered, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert!(rollup.handshake_rejects >= 1 || rollup.dropped_invalid_packets >= 3);

    // Revoked peer rejected.
    let before = rollup.handshake_rejects;
    registry.revoke_peer(sender_id);
    assert!(
        open_proximity_mailbox(&frame, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert_eq!(rollup.handshake_rejects, before + 1);

    // Unknown peer rejected.
    let empty_registry = PeerRegistry::new();
    assert!(
        open_proximity_mailbox(&frame, &recipient_key, &empty_registry, now_ns, &mut rollup)
            .is_err()
    );
    assert_eq!(rollup.handshake_rejects, before + 2);

    let json = rollup.to_rollup_json()?;
    assert!(json.contains("proximity_rollup"));
    Ok(())
}

#[test]
fn bao_tree_leaf_sizes_corrupt_rejection_and_sack_resume() -> Result<(), Box<dyn std::error::Error>>
{
    let payload: Vec<u8> = (0..10_000usize).map(|i| (i % 251) as u8).collect();
    for leaf_size in [
        LeafChunkSize::Kib1,
        LeafChunkSize::Kib2,
        LeafChunkSize::Kib4,
    ] {
        let xfer = build_chunked_transfer([0x07u8; 16], &payload, leaf_size)?;
        let mut rx = ProximitySackReceiver::new(xfer.manifest.clone())?;
        let mut rollup = ProximityAuditRollup::default();

        // Corrupt leaf 0 must be rejected and counted.
        let mut bad_leaf = xfer.leaves[0].clone();
        bad_leaf[0] ^= 0xAA;
        assert!(rx.accept_leaf(0, &bad_leaf, &mut rollup).is_err());
        assert_eq!(rollup.chunks_corrupted, 1);

        // Deliver all leaves except leaf 0 (simulating dropped packet).
        for (idx, leaf) in xfer.leaves.iter().enumerate().skip(1) {
            assert!(rx.accept_leaf(idx as u16, leaf, &mut rollup)?);
        }
        assert_eq!(rx.missing_indices(), vec![0]);
        assert!(rx.finalize().is_err());

        // Duplicate delivery is harmless.
        if xfer.leaves.len() > 1 {
            assert!(!rx.accept_leaf(1, &xfer.leaves[1], &mut rollup)?);
        }

        // Resume missing leaf 0 and verify full bao-tree root.
        assert!(rx.accept_leaf(0, &xfer.leaves[0], &mut rollup)?);
        assert!(rx.is_complete());
        let recovered = rx.finalize()?;
        assert_eq!(recovered, payload);
    }
    Ok(())
}

#[test]
fn payload_caps_and_bundle_fallback_guidance() {
    assert!(validate_payload_size(PROXIMITY_DEFAULT_MAX_BYTES, false, "chg-77").is_ok());
    assert!(validate_payload_size(PROXIMITY_DEFAULT_MAX_BYTES + 1, false, "chg-77").is_err());
    assert!(validate_payload_size(PROXIMITY_DEFAULT_MAX_BYTES + 1, true, "chg-77").is_ok());
    assert!(validate_payload_size(PROXIMITY_HARD_MAX_BYTES, true, "chg-77").is_ok());

    let err = validate_payload_size(PROXIMITY_HARD_MAX_BYTES + 1, true, "chg-77")
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(
        err.contains("srx bundle export --change chg-77"),
        "expected bundle export hint, got: {err}"
    );
}

#[test]
fn session_ttl_guard_catches_monotonic_and_wall_clock_wake()
-> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    assert!(SessionTtlGuard::new(start, 100, 0).is_err());
    assert!(SessionTtlGuard::new(start, 100, 86_401).is_err());

    let guard = SessionTtlGuard::new(start, 1_000_000_000, 10)?;
    assert!(!guard.is_expired(start + Duration::from_secs(9), 10_000_000_000));
    assert!(guard.is_expired(start + Duration::from_secs(10), 1_000_000_000));
    // Wall clock jumped past TTL (host suspend/wake).
    assert!(guard.is_expired(start + Duration::from_secs(1), 11_000_000_000));
    Ok(())
}

#[test]
fn att_fragment_limit_and_mock_fault_adapter() -> Result<(), Box<dyn std::error::Error>> {
    let mut adapter = MockFaultRadioAdapter::new();
    let big = srx_collab::dtn::BleAttFragment {
        leaf_index: 0,
        offset: 0,
        payload: vec![0u8; PROXIMITY_MAX_ATT_PAYLOAD_BYTES + 1],
    };
    assert!(adapter.send_fragment(big).is_err());

    let leaf = vec![0x33u8; 1_024];
    let frags = fragment_leaf(0, &leaf);
    assert_eq!(frags.len(), 2);
    assert!(
        frags
            .iter()
            .all(|f| f.payload.len() <= PROXIMITY_MAX_ATT_PAYLOAD_BYTES)
    );

    adapter.drop_transmission(0);
    adapter.tamper_transmission(1);
    for f in frags {
        adapter.send_fragment(f)?;
    }
    assert!(adapter.recv_fragment()?.is_some());
    assert!(adapter.recv_fragment()?.is_none());
    Ok(())
}

#[test]
fn srx_proximity_binary_cli_checks() -> Result<(), Box<dyn std::error::Error>> {
    let help = Command::new(PROX_BIN).arg("--help").output()?;
    assert!(help.status.success());
    let htext = String::from_utf8_lossy(&help.stdout);
    assert!(htext.contains("0x2A00"));
    assert!(htext.contains("controller power"));

    let ver = Command::new(PROX_BIN).arg("--version").output()?;
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("srx-proximity"));

    let bad_ttl = Command::new(PROX_BIN).args(["--ttl", "90000"]).output()?;
    assert!(!bad_ttl.status.success());

    let st = Command::new(PROX_BIN)
        .args(["--self-test", "--json"])
        .output()?;
    assert!(
        st.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&st.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&st.stdout)?;
    assert_eq!(parsed["status"], "ok");
    assert!(parsed["rollup"]["chunks_verified"].as_u64().unwrap_or(0) >= 1);

    let live_bluez = Command::new(PROX_BIN)
        .args(["--adapter", "bluez"])
        .output()?;
    assert!(!live_bluez.status.success());

    // Confirm WanFrame re-export compiles cleanly alongside worker output.
    let _ = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: Vec::new(),
    };
    Ok(())
}

#[test]
fn hardening_seal_open_sack_ttl_radio_and_cli_bounds() -> Result<(), Box<dyn std::error::Error>> {
    let (sender_sk, registry, recipient_key, sender_id) = make_peer_pair();
    let now_ns = 1_000_000_000_000i64;
    let valid_entry = MailboxEntry {
        recipient_node_id: [0x55u8; 32],
        sender_node_id: sender_id,
        epoch: 1,
        seq: 1,
        mls_ciphertext: b"ok".to_vec(),
        expires_ns: now_ns + 60_000_000_000,
    };

    // seal_proximity_mailbox rejects mismatched sender_node_id, zero node IDs, and expires_ns <= 0.
    let mut bad_sender = valid_entry.clone();
    bad_sender.sender_node_id = [0x99u8; 32];
    assert!(
        seal_proximity_mailbox(
            &bad_sender,
            &sender_sk,
            &recipient_key.public_key(),
            false,
            "chg-1"
        )
        .is_err()
    );
    let mut zero_sender = valid_entry.clone();
    zero_sender.sender_node_id = [0u8; 32];
    assert!(
        seal_proximity_mailbox(
            &zero_sender,
            &sender_sk,
            &recipient_key.public_key(),
            false,
            "chg-1"
        )
        .is_err()
    );
    let mut zero_recipient = valid_entry.clone();
    zero_recipient.recipient_node_id = [0u8; 32];
    assert!(
        seal_proximity_mailbox(
            &zero_recipient,
            &sender_sk,
            &recipient_key.public_key(),
            false,
            "chg-1"
        )
        .is_err()
    );
    let mut bad_exp = valid_entry.clone();
    bad_exp.expires_ns = 0;
    assert!(
        seal_proximity_mailbox(
            &bad_exp,
            &sender_sk,
            &recipient_key.public_key(),
            false,
            "chg-1"
        )
        .is_err()
    );

    // Hint sanitization removes shell metacharacters and control characters.
    let hint_err = validate_payload_size(PROXIMITY_HARD_MAX_BYTES + 1, true, "chg;id\n\u{202E}")
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(
        hint_err.contains("run `srx bundle export --change chgid`"),
        "expected sanitized hint, got: {hint_err}"
    );
    assert!(!hint_err.contains('\u{202E}'));

    // open_proximity_mailbox rejects non-zero flags, oversized frame payload, oversized armor,
    // zero nonce/node IDs, truncated ciphertext, and wrong recipient X25519 key.
    let frame = seal_proximity_mailbox(
        &valid_entry,
        &sender_sk,
        &recipient_key.public_key(),
        false,
        "chg-1",
    )?;
    let mut rollup = ProximityAuditRollup::default();

    let mut flagged = frame.clone();
    flagged.flags = 1;
    assert!(
        open_proximity_mailbox(&flagged, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert_eq!(rollup.dropped_invalid_packets, 1);

    let oversized = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: vec![0u8; PROXIMITY_MAX_FRAME_PAYLOAD_BYTES + 1],
    };
    assert!(
        open_proximity_mailbox(&oversized, &recipient_key, &registry, now_ns, &mut rollup).is_err()
    );
    assert_eq!(rollup.size_limit_rejects, 1);

    let mut sealed: ProximitySealedBox = postcard::from_bytes(&frame.payload)?;
    sealed.nonce = [0u8; 12];
    let zero_nonce_frame = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: postcard::to_allocvec(&sealed)?,
    };
    assert!(
        open_proximity_mailbox(
            &zero_nonce_frame,
            &recipient_key,
            &registry,
            now_ns,
            &mut rollup
        )
        .is_err()
    );

    let mut short_ct: ProximitySealedBox = postcard::from_bytes(&frame.payload)?;
    short_ct.ciphertext = vec![1u8; 15];
    let short_ct_frame = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: postcard::to_allocvec(&short_ct)?,
    };
    assert!(
        open_proximity_mailbox(
            &short_ct_frame,
            &recipient_key,
            &registry,
            now_ns,
            &mut rollup
        )
        .is_err()
    );

    let mut big_armor: ProximitySealedBox = postcard::from_bytes(&frame.payload)?;
    big_armor.sshsig_armor = "A".repeat(2_049);
    let big_armor_frame = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: postcard::to_allocvec(&big_armor)?,
    };
    assert!(
        open_proximity_mailbox(
            &big_armor_frame,
            &recipient_key,
            &registry,
            now_ns,
            &mut rollup
        )
        .is_err()
    );

    let mut zero_id_box: ProximitySealedBox = postcard::from_bytes(&frame.payload)?;
    zero_id_box.sender_node_id = [0u8; 32];
    let zero_id_frame = WanFrame {
        channel: srx_collab::dtn::PROXIMITY_WAN_CHANNEL,
        flags: 0,
        payload: postcard::to_allocvec(&zero_id_box)?,
    };
    assert!(
        open_proximity_mailbox(
            &zero_id_frame,
            &recipient_key,
            &registry,
            now_ns,
            &mut rollup
        )
        .is_err()
    );

    let wrong_recipient = ProximityX25519Key::from_secret_bytes([0x88u8; 32]);
    assert!(
        open_proximity_mailbox(&frame, &wrong_recipient, &registry, now_ns, &mut rollup).is_err()
    );

    // SACK manifest validation rejects zero transfer_id, zero bao_root, zero leaf hash,
    // padded extra leaves, and short leaf lists.
    assert!(build_chunked_transfer([0u8; 16], b"abc", LeafChunkSize::Kib1).is_err());
    let valid_xfer = build_chunked_transfer([0x05u8; 16], b"abc", LeafChunkSize::Kib1)?;

    let mut bad_m = valid_xfer.manifest.clone();
    bad_m.transfer_id = [0u8; 16];
    assert!(ProximitySackReceiver::new(bad_m).is_err());

    let mut bad_root = valid_xfer.manifest.clone();
    bad_root.bao_root = [0u8; 32];
    assert!(ProximitySackReceiver::new(bad_root).is_err());

    let mut zero_leaf = valid_xfer.manifest.clone();
    zero_leaf.leaf_hashes[0] = [0u8; 32];
    assert!(ProximitySackReceiver::new(zero_leaf).is_err());

    let mut padded = valid_xfer.manifest.clone();
    padded.leaf_hashes.push([0xAAu8; 32]);
    assert!(ProximitySackReceiver::new(padded).is_err());

    let mut short = valid_xfer.manifest.clone();
    short.leaf_hashes.clear();
    assert!(ProximitySackReceiver::new(short).is_err());

    // SessionTtlGuard fails closed on non-positive wall timestamps.
    let start = Instant::now();
    assert!(SessionTtlGuard::new(start, 0, 10).is_err());
    assert!(SessionTtlGuard::new(start, -1, 10).is_err());
    let guard = SessionTtlGuard::new(start, 1_000_000_000, 60)?;
    assert!(guard.is_expired(start, 0));
    assert!(guard.is_expired(start, -5));

    // MockFaultRadioAdapter enforces empty, leaf_index, offset+len, and queue caps.
    let mut adapter = MockFaultRadioAdapter::new();
    assert!(
        adapter
            .send_fragment(BleAttFragment {
                leaf_index: 0,
                offset: 0,
                payload: Vec::new(),
            })
            .is_err()
    );
    assert!(
        adapter
            .send_fragment(BleAttFragment {
                leaf_index: PROXIMITY_MAX_LEAVES as u16,
                offset: 0,
                payload: vec![1u8; 4],
            })
            .is_err()
    );
    assert!(
        adapter
            .send_fragment(BleAttFragment {
                leaf_index: 0,
                offset: PROXIMITY_MAX_LEAF_BYTES as u16,
                payload: vec![1u8; 1],
            })
            .is_err()
    );
    for _ in 0..PROXIMITY_MAX_MOCK_QUEUE {
        adapter.send_fragment(BleAttFragment {
            leaf_index: 0,
            offset: 0,
            payload: vec![1u8; 1],
        })?;
    }
    assert!(
        adapter
            .send_fragment(BleAttFragment {
                leaf_index: 0,
                offset: 0,
                payload: vec![1u8; 1],
            })
            .is_err()
    );

    // srx-proximity CLI rejects +10, duplicate --ttl, --adapter bluez --self-test,
    // control/invisible chars, and excessive argument count.
    assert!(
        !Command::new(PROX_BIN)
            .args(["--ttl", "+10", "--self-test"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(PROX_BIN)
            .args(["--ttl", "10", "--ttl", "20", "--self-test"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(PROX_BIN)
            .args(["--adapter", "bluez", "--self-test"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(PROX_BIN)
            .args(["--adapter", "mock\u{202E}", "--self-test"])
            .output()?
            .status
            .success()
    );
    let too_many: Vec<&str> = std::iter::repeat_n("--json", 33).collect();
    assert!(
        !Command::new(PROX_BIN)
            .args(too_many)
            .output()?
            .status
            .success()
    );

    Ok(())
}

#[test]
fn proximity_worker_probe_and_self_test_json_contract() -> Result<(), Box<dyn std::error::Error>> {
    let probe_bin = env!("CARGO_BIN_EXE_srx-proximity");
    let probe_out = Command::new(probe_bin)
        .args(["--probe", "--json"])
        .output()?;
    assert!(
        probe_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&probe_out.stderr)
    );
    let probe_json: serde_json::Value = serde_json::from_slice(&probe_out.stdout)?;
    assert_eq!(probe_json["max_att_bytes"], 512);
    assert_eq!(probe_json["controller_stays_powered_on_stop"], true);
    assert_eq!(probe_json["live_session_ready"], false);
    assert_eq!(
        probe_json["requires_tcc_usage_description"],
        cfg!(target_os = "macos")
    );
    assert!(
        probe_json["disclosure"]
            .as_str()
            .is_some_and(|s| s.contains("0x2A00"))
    );

    // Combining --probe and --self-test must fail closed.
    assert!(
        !Command::new(probe_bin)
            .args(["--probe", "--self-test"])
            .output()?
            .status
            .success()
    );

    let selftest_out = Command::new(probe_bin)
        .args(["--self-test", "--json"])
        .output()?;
    assert!(
        selftest_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&selftest_out.stderr)
    );
    let selftest_json: serde_json::Value = serde_json::from_slice(&selftest_out.stdout)?;
    assert_eq!(selftest_json["status"], "ok");
    assert!(
        selftest_json["disclosure"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn bluez_profile1_adapter_transfers_encrypted_wan_frame_over_unix_fd()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::bluez::{BluezProfile1Adapter, BluezProfileConfig};
    use std::os::unix::net::UnixStream;

    let now_ns = 1_700_000_000_000_000_000i64;
    let sender_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let sender_node_id = sender_sk.verifying_key().to_bytes();
    let recipient_key = ProximityX25519Key::from_secret_bytes([0x42u8; 32]);
    let recipient_node_id = [0x53u8; 32];

    let mut registry = PeerRegistry::new();
    registry.register(PeerIdentity {
        node_id: sender_node_id,
        device_label: "bluez-peer".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    });

    let entry = MailboxEntry {
        recipient_node_id,
        sender_node_id,
        epoch: 2,
        seq: 9,
        mls_ciphertext: vec![0x7Eu8; 1_800],
        expires_ns: now_ns + 120_000_000_000,
    };
    let frame = seal_proximity_mailbox(
        &entry,
        &sender_sk,
        &recipient_key.public_key(),
        false,
        "bluez-fd",
    )?;
    let wire = frame.encode()?;
    let xfer = build_chunked_transfer([0x09u8; 16], &wire, LeafChunkSize::Kib1)?;

    let (tx_sock, rx_sock) = UnixStream::pair()?;
    let mut tx =
        BluezProfile1Adapter::from_connected_stream(BluezProfileConfig::default(), tx_sock)?;
    let mut rx =
        BluezProfile1Adapter::from_connected_stream(BluezProfileConfig::default(), rx_sock)?;

    let tx_leaves = xfer.leaves.clone();
    let sender_thread = std::thread::spawn(move || -> Result<(), String> {
        for (idx, leaf) in tx_leaves.iter().enumerate() {
            for frag in fragment_leaf(idx as u16, leaf) {
                tx.send_fragment(frag).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    });

    let mut reassembled = vec![Vec::<u8>::new(); xfer.leaves.len()];
    while let Some(frag) = rx.recv_fragment()? {
        let slot = reassembled
            .get_mut(usize::from(frag.leaf_index))
            .ok_or_else(|| "leaf index out of bounds".to_owned())?;
        if usize::from(frag.offset) == slot.len() {
            slot.extend_from_slice(&frag.payload);
        }
    }
    sender_thread
        .join()
        .map_err(|_| "sender thread panicked".to_owned())??;

    let mut receiver = ProximitySackReceiver::new(xfer.manifest)?;
    let mut rollup = ProximityAuditRollup::default();
    for (idx, buf) in reassembled.iter().enumerate() {
        let _ = receiver.accept_leaf(idx as u16, buf, &mut rollup)?;
    }
    let decoded_wire = receiver.finalize()?;
    let decoded_frame = WanFrame::decode(&decoded_wire)?;
    let opened = open_proximity_mailbox(
        &decoded_frame,
        &recipient_key,
        &registry,
        now_ns,
        &mut rollup,
    )?;
    assert_eq!(opened, entry);
    Ok(())
}

#[cfg(unix)]
#[test]
fn proximity_worker_sync_once_talks_to_worker_socket() -> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        CapFlags, ClientHello, FRAME_HEADER_LEN, FrameFlags, MAX_HANDSHAKE_FRAME_BYTES,
        ProtoVersion, Ready, RpcEnvelope, ServerHandshakeReply, ServerHello, SocketPlane,
        StreamSeqTracker, decode_handshake_msg, decode_worker_frame, decode_worker_frame_header,
        encode_handshake_msg, encode_worker_frame, rpc_kind,
    };
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = PathBuf::from(format!(
        "/tmp/spw-{}-{}",
        std::process::id(),
        nanos % 1_000_000
    ));
    std::fs::create_dir_all(&dir)?;
    let sock = dir.join("worker.sock");
    let listener = UnixListener::bind(&sock)?;

    let server = std::thread::spawn(move || -> Result<serde_json::Value, String> {
        let (mut stream, _) = listener.accept().map_err(|e| format!("accept: {e}"))?;
        let read_hs = |s: &mut std::os::unix::net::UnixStream| -> Result<Vec<u8>, String> {
            let mut lb = [0u8; 4];
            s.read_exact(&mut lb).map_err(|e| format!("hs len: {e}"))?;
            let n = u32::from_le_bytes(lb) as usize;
            if n > MAX_HANDSHAKE_FRAME_BYTES {
                return Err("hs too big".to_owned());
            }
            let mut b = vec![0u8; 4 + n];
            b[..4].copy_from_slice(&lb);
            s.read_exact(&mut b[4..])
                .map_err(|e| format!("hs body: {e}"))?;
            Ok(b)
        };
        let hello_raw = read_hs(&mut stream)?;
        let hello: ClientHello =
            decode_handshake_msg(&hello_raw).map_err(|e| format!("hello: {e}"))?;
        if hello.plane != SocketPlane::Worker {
            return Err("expected Worker plane".to_owned());
        }
        let sh = ServerHandshakeReply::Ok(ServerHello {
            negotiated: ProtoVersion::CURRENT,
            daemon_nonce: [5u8; 32],
            requires_reconnect_mac: false,
            session_caps: CapFlags::PROXIMITY_V1.bits(),
        });
        let sh_raw = encode_handshake_msg(&sh).map_err(|e| format!("enc sh: {e}"))?;
        stream
            .write_all(&sh_raw)
            .and_then(|()| stream.flush())
            .map_err(|e| format!("write sh: {e}"))?;
        let ready_raw = read_hs(&mut stream)?;
        let _ready: Ready = decode_handshake_msg(&ready_raw).map_err(|e| format!("ready: {e}"))?;

        let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
        stream
            .read_exact(&mut hdr_buf)
            .map_err(|e| format!("read hdr: {e}"))?;
        let hdr = decode_worker_frame_header(&hdr_buf).map_err(|e| format!("dec hdr: {e}"))?;
        let mut frame = vec![0u8; FRAME_HEADER_LEN + hdr.payload_len as usize];
        frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
        stream
            .read_exact(&mut frame[FRAME_HEADER_LEN..])
            .map_err(|e| format!("read body: {e}"))?;
        let mut rx = StreamSeqTracker::new();
        let (_hdr, req) =
            decode_worker_frame(&frame, &mut rx).map_err(|e| format!("dec frame: {e}"))?;
        if req.kind != rpc_kind::CMD_PROXIMITY_WORKER_SYNC {
            return Err(format!("unexpected opcode {}", req.kind));
        }
        let parsed: serde_json::Value =
            serde_json::from_slice(&req.body_bytes).map_err(|e| format!("json: {e}"))?;
        let resp_body = serde_json::to_vec(&serde_json::json!({
            "accepted": true,
            "remaining_ttl_secs": 3599,
            "should_stop": false,
        }))
        .map_err(|e| e.to_string())?;
        let resp = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: rpc_kind::CMD_PROXIMITY_WORKER_SYNC,
            body_bytes: resp_body,
            ext_bytes: Vec::new(),
        };
        let wire = encode_worker_frame(FrameFlags::RESPONSE, 0, &resp)
            .map_err(|e| format!("enc resp: {e}"))?;
        stream
            .write_all(&wire)
            .and_then(|()| stream.flush())
            .map_err(|e| format!("write resp: {e}"))?;
        Ok(parsed)
    });

    let bin = env!("CARGO_BIN_EXE_srx-proximity");
    let out = Command::new(bin)
        .args(["--adapter", "mock", "--worker-sock"])
        .arg(&sock)
        .args(["--session-id", "sess-e2e-1", "--sync-once", "--json"])
        .output()?;
    let seen = server
        .join()
        .map_err(|_| "mock server panicked".to_owned())??;
    let _ = std::fs::remove_dir_all(&dir);

    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(seen["session_id"], "sess-e2e-1");
    assert!(seen["bytes_synced"].as_u64().unwrap_or(0) > 0);
    assert!(seen["leaves_verified"].as_u64().unwrap_or(0) > 0);
    let reply: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(reply["accepted"], true);
    assert_eq!(reply["should_stop"], false);
    Ok(())
}

#[test]
fn proximity_worker_cli_rejects_bad_worker_flags_and_symlink_sock()
-> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx-proximity");
    // Traversal in --worker-sock.
    assert!(
        !Command::new(bin)
            .args([
                "--adapter",
                "mock",
                "--worker-sock",
                "/tmp/sub/../worker.sock",
                "--session-id",
                "sess-1",
                "--sync-once",
            ])
            .output()?
            .status
            .success()
    );
    // Invalid --session-id.
    assert!(
        !Command::new(bin)
            .args([
                "--adapter",
                "mock",
                "--worker-sock",
                "/tmp/worker.sock",
                "--session-id",
                "bad;id",
                "--sync-once",
            ])
            .output()?
            .status
            .success()
    );
    // Partial/conflicting flags.
    assert!(
        !Command::new(bin)
            .args(["--adapter", "mock", "--worker-sock", "/tmp/worker.sock"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(bin)
            .args(["--adapter", "mock", "--sync-once"])
            .output()?
            .status
            .success()
    );
    assert!(
        !Command::new(bin)
            .args([
                "--adapter",
                "mock",
                "--self-test",
                "--worker-sock",
                "/tmp/worker.sock",
                "--session-id",
                "sess-1",
            ])
            .output()?
            .status
            .success()
    );
    #[cfg(unix)]
    {
        let dir = std::env::temp_dir().join(format!(
            "srx-prox-sym-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir)?;
        let real = dir.join("real.file");
        std::fs::write(&real, b"not-a-sock")?;
        let sym = dir.join("sym.sock");
        std::os::unix::fs::symlink(&real, &sym)?;
        let status = Command::new(bin)
            .args(["--adapter", "mock", "--worker-sock"])
            .arg(&sym)
            .args(["--session-id", "sess-1", "--sync-once"])
            .output()?
            .status;
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!status.success());
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn multi_hop_blind_carrier_dtn_spool_padding_and_anti_entropy_sync()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::dtn::{
        DTN_MAX_HOPS, DTN_SPOOL_LOCAL_RESERVED_SLOTS, DTN_SPOOL_MAX_ENTRIES, DtnSpoolBundle,
        PROXIMITY_PAD_BUCKETS, ProximityDtnSpool, compute_dtn_bundle_id, pad_proximity_envelope,
        unpad_proximity_envelope,
    };
    use srx_collab::os_leaf::OsProximityLeafAdapter;
    use srx_sandbox_sys::proximity::{
        MacOsCoreBluetoothConfig, MacOsCoreBluetoothLeaf, ProximityOsAuthorization,
    };
    use std::os::unix::net::UnixStream;

    let now_ns = 9_000_000_000_000i64;
    let alice_sk = SigningKey::from_bytes(&[0x11u8; 32]);
    let alice_id = alice_sk.verifying_key().to_bytes();
    let bob_key = ProximityX25519Key::from_secret_bytes([0x22u8; 32]);
    let charlie_key = ProximityX25519Key::from_secret_bytes([0x33u8; 32]);
    let charlie_id = [0x44u8; 32];

    let mut registry = PeerRegistry::new();
    registry.register(PeerIdentity {
        node_id: alice_id,
        device_label: "alice".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    });

    // 1. Alice seals mailbox for Charlie and pads to a canonical traffic-analysis bucket.
    let entry = MailboxEntry {
        recipient_node_id: charlie_id,
        sender_node_id: alice_id,
        epoch: 7,
        seq: 42,
        mls_ciphertext: vec![0x9Au8; 1_700],
        expires_ns: now_ns + 600_000_000_000,
    };
    let frame = seal_proximity_mailbox(
        &entry,
        &alice_sk,
        &charlie_key.public_key(),
        false,
        "multi-hop",
    )?;
    let raw_wire = frame.encode()?;
    let padded = pad_proximity_envelope(&raw_wire)?;
    assert!(PROXIMITY_PAD_BUCKETS.contains(&padded.len()));
    assert!(padded.len() >= 4 + raw_wire.len());

    // Tampered trailing pad byte must be rejected.
    let mut bad_pad = padded.clone();
    if let Some(last) = bad_pad.last_mut() {
        *last = 0x01;
    }
    assert!(unpad_proximity_envelope(&bad_pad).is_err());

    // 2. Transfer Alice -> blind carrier Bob via MockFaultRadioAdapter with drop + SACK resume.
    let xfer1 = build_chunked_transfer([0xA1u8; 16], &padded, LeafChunkSize::Kib1)?;
    let mut rx_bob = ProximitySackReceiver::new(xfer1.manifest.clone())?;
    let mut radio = MockFaultRadioAdapter::new();
    radio.drop_transmission(0);
    let mut bob_rollup = ProximityAuditRollup::default();
    for (idx, leaf) in xfer1.leaves.iter().enumerate() {
        for frag in fragment_leaf(idx as u16, leaf) {
            radio.send_fragment(frag)?;
        }
    }
    let mut bob_bufs = vec![Vec::<u8>::new(); xfer1.leaves.len()];
    while let Some(frag) = radio.recv_fragment()? {
        if let Some(slot) = bob_bufs.get_mut(usize::from(frag.leaf_index))
            && usize::from(frag.offset) == slot.len()
        {
            slot.extend_from_slice(&frag.payload);
        }
    }
    for (idx, buf) in bob_bufs.iter().enumerate() {
        if buf.len() == xfer1.leaves[idx].len() {
            let _ = rx_bob.accept_leaf(idx as u16, buf, &mut bob_rollup);
        }
    }
    for missing in rx_bob.missing_indices() {
        let _ = rx_bob.accept_leaf(
            missing,
            &xfer1.leaves[usize::from(missing)],
            &mut bob_rollup,
        )?;
    }
    let bob_padded = rx_bob.finalize()?;
    assert_eq!(bob_padded, padded);

    // Blind carrier Bob CANNOT decrypt Alice's payload for Charlie.
    let bob_unpadded = unpad_proximity_envelope(&bob_padded)?;
    let bob_frame = WanFrame::decode(&bob_unpadded)?;
    assert!(
        open_proximity_mailbox(&bob_frame, &bob_key, &registry, now_ns, &mut bob_rollup).is_err()
    );

    // 3. Bob spools the bundle and performs anti-entropy have-summary sync with Charlie.
    let mut bob_spool = ProximityDtnSpool::new();
    let bundle_id = compute_dtn_bundle_id(&bob_padded);
    let bob_bundle = DtnSpoolBundle {
        bundle_id,
        hop_count: 0,
        max_hops: DTN_MAX_HOPS,
        expires_ns: entry.expires_ns,
        local_origin: false,
        padded_wire: bob_padded.clone(),
    };
    assert!(bob_spool.insert(bob_bundle.clone(), now_ns)?);
    // Replay suppression drops duplicate insert.
    assert!(!bob_spool.insert(bob_bundle, now_ns)?);

    let charlie_spool = ProximityDtnSpool::new();
    let charlie_have = charlie_spool.have_summary(now_ns);
    let to_forward = bob_spool.missing_for_peer(&charlie_have, now_ns);
    assert_eq!(to_forward.len(), 1);
    assert_eq!(to_forward[0].hop_count, 1);
    assert!(!to_forward[0].local_origin);

    // Bob forwards incremented-hop bundle to Charlie over OsProximityLeafAdapter<MacOsCoreBluetoothLeaf>.
    let fwd_wire = &to_forward[0].padded_wire;
    let xfer2 = build_chunked_transfer([0xB2u8; 16], fwd_wire, LeafChunkSize::Kib1)?;
    let (tx_s, rx_s) = UnixStream::pair()?;
    let mut tx_adapter =
        OsProximityLeafAdapter::new(MacOsCoreBluetoothLeaf::from_session_stream_with_auth(
            MacOsCoreBluetoothConfig::default(),
            ProximityOsAuthorization::Allowed,
            tx_s,
        )?);
    let mut rx_adapter =
        OsProximityLeafAdapter::new(MacOsCoreBluetoothLeaf::from_session_stream_with_auth(
            MacOsCoreBluetoothConfig::default(),
            ProximityOsAuthorization::Allowed,
            rx_s,
        )?);
    let tx_leaves = xfer2.leaves.clone();
    let sender = std::thread::spawn(move || -> Result<(), String> {
        for (idx, leaf) in tx_leaves.iter().enumerate() {
            for chunk in leaf.chunks(srx_collab::os_leaf::OS_LEAF_MAX_CHUNK_BYTES) {
                let offset = chunk.as_ptr() as usize - leaf.as_ptr() as usize;
                tx_adapter
                    .send_fragment(BleAttFragment {
                        leaf_index: idx as u16,
                        offset: offset as u16,
                        payload: chunk.to_vec(),
                    })
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    });
    let mut ch_bufs = vec![Vec::<u8>::new(); xfer2.leaves.len()];
    while let Some(frag) = rx_adapter.recv_fragment()? {
        if let Some(slot) = ch_bufs.get_mut(usize::from(frag.leaf_index))
            && usize::from(frag.offset) == slot.len()
        {
            slot.extend_from_slice(&frag.payload);
        }
    }
    sender.join().map_err(|_| "sender panicked".to_owned())??;

    let mut rx_ch = ProximitySackReceiver::new(xfer2.manifest)?;
    let mut ch_rollup = ProximityAuditRollup::default();
    for (idx, buf) in ch_bufs.iter().enumerate() {
        let _ = rx_ch.accept_leaf(idx as u16, buf, &mut ch_rollup)?;
    }
    let ch_padded = rx_ch.finalize()?;
    let ch_unpadded = unpad_proximity_envelope(&ch_padded)?;
    let ch_frame = WanFrame::decode(&ch_unpadded)?;
    let opened =
        open_proximity_mailbox(&ch_frame, &charlie_key, &registry, now_ns, &mut ch_rollup)?;
    assert_eq!(opened, entry);

    // 4. Hop limit halts forwarding when hop_count == max_hops.
    let mut hop_spool = ProximityDtnSpool::new();
    let max_hop_bundle = DtnSpoolBundle {
        bundle_id,
        hop_count: DTN_MAX_HOPS,
        max_hops: DTN_MAX_HOPS,
        expires_ns: entry.expires_ns,
        local_origin: false,
        padded_wire: padded,
    };
    assert!(hop_spool.insert(max_hop_bundle, now_ns)?);
    assert!(hop_spool.missing_for_peer(&charlie_have, now_ns).is_empty());

    // 5. Local-origin reserved slots survive RF-flooding eviction pressure.
    let mut dos_spool = ProximityDtnSpool::new();
    let mut local_ids = Vec::new();
    for i in 0..DTN_SPOOL_LOCAL_RESERVED_SLOTS {
        let mut payload = vec![0x10u8; 64];
        payload[0..8].copy_from_slice(&(i as u64).to_le_bytes());
        let p = pad_proximity_envelope(&payload)?;
        let id = compute_dtn_bundle_id(&p);
        local_ids.push(id);
        assert!(dos_spool.insert(
            DtnSpoolBundle {
                bundle_id: id,
                hop_count: 0,
                max_hops: DTN_MAX_HOPS,
                expires_ns: now_ns + 500_000_000_000,
                local_origin: true,
                padded_wire: p,
            },
            now_ns,
        )?);
    }
    for i in 0..(DTN_SPOOL_MAX_ENTRIES + 40) {
        let mut payload = vec![0xF0u8; 64];
        payload[0..8].copy_from_slice(&(i as u64).to_le_bytes());
        let p = pad_proximity_envelope(&payload)?;
        let id = compute_dtn_bundle_id(&p);
        let _ = dos_spool.insert(
            DtnSpoolBundle {
                bundle_id: id,
                hop_count: 1,
                max_hops: DTN_MAX_HOPS,
                expires_ns: now_ns + 100_000_000_000,
                local_origin: false,
                padded_wire: p,
            },
            now_ns,
        )?;
    }
    let summary = dos_spool.have_summary(now_ns);
    for lid in local_ids {
        let mut prefix = [0u8; 8];
        prefix.copy_from_slice(&lid[..8]);
        assert!(
            summary.prefixes.contains(&prefix),
            "local-origin bundle evicted by RF flood"
        );
    }
    Ok(())
}

#[test]
fn xwing_hybrid_proximity_mailbox_roundtrip_or_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    use ed25519_dalek::SigningKey;
    use srx_collab::dtn::{
        XWingRecipientSecretKey, open_xwing_proximity_mailbox, seal_xwing_proximity_mailbox,
    };
    use std::collections::BTreeSet;

    let mlkem_seed64 = [0x42u8; srx_sandbox_sys::pqc::PQC_MLKEM768_KEYGEN_SEED_BYTES];
    let encap_seed32 = [0x77u8; srx_sandbox_sys::pqc::PQC_MLKEM768_ENCAP_SEED_BYTES];
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        let res = XWingRecipientSecretKey::generate_from_seeds(&mlkem_seed64, [0x24u8; 32]);
        assert!(
            matches!(res, Err(ref e) if e.to_string().contains("srx-pqc-sys")),
            "expected fail-closed srx-pqc-sys error when archive absent"
        );
        return Ok(());
    }

    let recipient = XWingRecipientSecretKey::generate_from_seeds(&mlkem_seed64, [0x24u8; 32])?;
    let recipient_pk = recipient.public_key();
    let sender_sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let now_ns = 1_700_000_000_000_000_000i64;
    let ttl_ns = 60_000_000_000i64;

    let short = seal_xwing_proximity_mailbox(
        b"tiny-delta",
        false,
        &recipient_pk,
        &sender_sk,
        [1u8; 16],
        now_ns,
        now_ns + ttl_ns,
        &encap_seed32,
    )?;
    let medium = seal_xwing_proximity_mailbox(
        &vec![b'x'; 300],
        false,
        &recipient_pk,
        &sender_sk,
        [2u8; 16],
        now_ns,
        now_ns + ttl_ns,
        &encap_seed32,
    )?;
    // Both fit in the 512-byte bucket (+ 16-byte AEAD tag).
    assert_eq!(short.ciphertext.len(), 512 + 16);
    assert_eq!(medium.ciphertext.len(), 512 + 16);

    let mut seen = BTreeSet::new();
    let opened = open_xwing_proximity_mailbox(&short, &recipient, now_ns + 1_000, &mut seen)?;
    assert_eq!(opened, b"tiny-delta");

    // Replay rejected.
    assert!(open_xwing_proximity_mailbox(&short, &recipient, now_ns + 1_000, &mut seen).is_err());

    // Expired TTL rejected.
    assert!(
        open_xwing_proximity_mailbox(&medium, &recipient, now_ns + ttl_ns + 1, &mut seen).is_err()
    );

    // 1-bit ML-KEM ciphertext tamper rejected.
    let mut ct_tamper = medium.clone();
    ct_tamper.envelope_id = [3u8; 16];
    ct_tamper.mlkem768_ct[0] ^= 0x01;
    assert!(
        open_xwing_proximity_mailbox(&ct_tamper, &recipient, now_ns + 1_000, &mut seen).is_err()
    );

    // 1-bit X25519 ephemeral key tamper rejected.
    let mut x_tamper = medium;
    x_tamper.envelope_id = [4u8; 16];
    x_tamper.sender_ephemeral_x25519[0] ^= 0x01;
    assert!(
        open_xwing_proximity_mailbox(&x_tamper, &recipient, now_ns + 1_000, &mut seen).is_err()
    );
    Ok(())
}

#[test]
fn dtn_compression_control_preemption_kdisc_rotation_and_tombstones()
-> Result<(), Box<dyn std::error::Error>> {
    use ed25519_dalek::SigningKey;
    use srx_collab::dtn::{
        DTN_CONTROL_PREEMPT_BYTES, DTN_MAX_HOPS, DiscoveryEpochState, DtnHaveSummary,
        DtnPriorityPool, DtnSpoolBundle, ProximityDtnSpool, classify_bundle_priority,
        compress_dtn_payload, compute_dtn_bundle_id, decompress_dtn_payload,
        pad_proximity_envelope, sign_delivery_tombstone,
    };

    // 1. Compressible delta (~4x) shrinks and roundtrips; incompressible falls back to raw 0x00.
    let mut repetitive = Vec::with_capacity(400);
    for i in 0..40u8 {
        repetitive.extend_from_slice(&[i; 8]);
        repetitive.push(i.wrapping_mul(7));
        repetitive.push(i.wrapping_add(13));
    }
    let compressed = compress_dtn_payload(&repetitive)?;
    assert_eq!(compressed[0], 0x01);
    assert!(compressed.len() < repetitive.len());
    assert_eq!(decompress_dtn_payload(&compressed)?, repetitive);

    let high_entropy: Vec<u8> = (0u8..=255).collect();
    let raw_framed = compress_dtn_payload(&high_entropy)?;
    assert_eq!(raw_framed[0], 0x00);
    assert_eq!(decompress_dtn_payload(&raw_framed)?, high_entropy);

    // Crafted > 8x RLE bomb rejected fail-closed.
    let mut bomb = vec![0x01u8];
    bomb.extend_from_slice(&(10_000u32).to_le_bytes());
    bomb.extend_from_slice(&[0xFF, b'Z']);
    assert!(decompress_dtn_payload(&bomb).is_err());

    // 2. Control (<= 4 KiB) preempts Bulk (16 KiB) in prioritized forwarding order.
    let now_ns = 1_700_000_000_000_000_000i64;
    let bulk_padded = pad_proximity_envelope(&vec![0xBBu8; 8_192])?;
    let ctrl_padded = pad_proximity_envelope(b"ctrl-ack")?;
    assert!(ctrl_padded.len() <= DTN_CONTROL_PREEMPT_BYTES);
    assert!(bulk_padded.len() > DTN_CONTROL_PREEMPT_BYTES);
    let bulk_id = compute_dtn_bundle_id(&bulk_padded);
    let ctrl_id = compute_dtn_bundle_id(&ctrl_padded);
    let bulk_bundle = DtnSpoolBundle {
        bundle_id: bulk_id,
        hop_count: 0,
        max_hops: DTN_MAX_HOPS,
        expires_ns: now_ns + 60_000_000_000,
        local_origin: true,
        padded_wire: bulk_padded,
    };
    let ctrl_bundle = DtnSpoolBundle {
        bundle_id: ctrl_id,
        hop_count: 0,
        max_hops: DTN_MAX_HOPS,
        expires_ns: now_ns + 60_000_000_000,
        local_origin: true,
        padded_wire: ctrl_padded,
    };
    assert_eq!(
        classify_bundle_priority(&bulk_bundle),
        DtnPriorityPool::Bulk
    );
    assert_eq!(
        classify_bundle_priority(&ctrl_bundle),
        DtnPriorityPool::Control
    );

    let mut spool = ProximityDtnSpool::new();
    assert!(spool.insert(bulk_bundle.clone(), now_ns)?);
    assert!(spool.insert(ctrl_bundle, now_ns)?);
    let prioritized = spool.missing_for_peer_prioritized(&DtnHaveSummary::default(), now_ns);
    assert_eq!(prioritized.len(), 2);
    assert_eq!(prioritized[0].bundle_id, ctrl_id);
    assert_eq!(prioritized[1].bundle_id, bulk_id);

    // 3. Revocation-driven K_disc epoch rotation invalidates prior-epoch beacons.
    let mut kdisc = DiscoveryEpochState::new([0x11u8; 32]);
    let old_tag = kdisc.beacon_tag(42);
    assert!(kdisc.verify_beacon_tag(1, 42, &old_tag));
    let next_epoch = kdisc.rotate_on_revocation([0x99u8; 32], [0x22u8; 32]);
    assert_eq!(next_epoch, 2);
    assert!(!kdisc.verify_beacon_tag(1, 42, &old_tag));
    let new_tag = kdisc.beacon_tag(42);
    assert!(kdisc.verify_beacon_tag(2, 42, &new_tag));

    // 4. One-time DeliveryTombstone rejects forged keys and purges/suppresses valid ones.
    let good_sk = SigningKey::from_bytes(&[0x44u8; 32]);
    let bad_sk = SigningKey::from_bytes(&[0x55u8; 32]);
    spool.register_tombstone_key(bulk_id, good_sk.verifying_key().to_bytes());
    let forged = sign_delivery_tombstone(bulk_id, now_ns + 1_000, &bad_sk);
    assert!(spool.apply_tombstone(&forged).is_err());
    assert_eq!(spool.len(), 2);

    let valid = sign_delivery_tombstone(bulk_id, now_ns + 1_000, &good_sk);
    assert!(spool.apply_tombstone(&valid)?);
    assert_eq!(spool.len(), 1);
    assert!(!spool.insert(bulk_bundle, now_ns + 2_000)?);
    Ok(())
}

#[test]
fn l2cap_coc_negotiation_and_fallback_to_gatt() -> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::dtn::{
        L2capPeerCaps, PROXIMITY_L2CAP_MAX_BYTES, PROXIMITY_L2CAP_PSM_MIN, ProximityTransportMode,
        negotiate_proximity_transport,
    };

    let mac_cap = L2capPeerCaps {
        supports_l2cap_coc: true,
        psm: PROXIMITY_L2CAP_PSM_MIN,
        mtu: 2_048,
        max_payload_bytes: PROXIMITY_L2CAP_MAX_BYTES,
    };
    let linux_cap = L2capPeerCaps {
        supports_l2cap_coc: true,
        psm: 0x0081,
        mtu: 1_536,
        max_payload_bytes: 2 * PROXIMITY_L2CAP_MAX_BYTES,
    };
    let fast = negotiate_proximity_transport(&mac_cap, &linux_cap)?;
    assert_eq!(fast.mode, ProximityTransportMode::L2capCoc);
    assert_eq!(fast.effective_mtu, 1_536);
    assert_eq!(fast.max_payload_bytes, PROXIMITY_L2CAP_MAX_BYTES);

    // Windows WinRT peer without L2CAP CoC automatically falls back to GATT <= 256 KiB.
    let win_cap = L2capPeerCaps {
        supports_l2cap_coc: false,
        psm: 0,
        mtu: 512,
        max_payload_bytes: PROXIMITY_HARD_MAX_BYTES,
    };
    let gatt = negotiate_proximity_transport(&mac_cap, &win_cap)?;
    assert_eq!(gatt.mode, ProximityTransportMode::Gatt);
    assert_eq!(gatt.effective_mtu, PROXIMITY_MAX_ATT_PAYLOAD_BYTES as u16);
    assert_eq!(gatt.max_payload_bytes, PROXIMITY_HARD_MAX_BYTES);

    // Out-of-range PSM also falls back cleanly to GATT.
    let bad_psm = L2capPeerCaps {
        psm: 0x0100,
        ..linux_cap
    };
    let gatt_psm = negotiate_proximity_transport(&mac_cap, &bad_psm)?;
    assert_eq!(gatt_psm.mode, ProximityTransportMode::Gatt);
    Ok(())
}

#[test]
fn dtn_spool_persists_atomically_0600_prunes_expired_and_rejects_symlinks()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::dtn::{
        DTN_MAX_HOPS, DtnSpoolBundle, PROXIMITY_SPOOL_FILE_NAME, ProximityDtnSpool,
        compute_dtn_bundle_id, pad_proximity_envelope, sign_delivery_tombstone,
    };
    let now_ns = 2_000_000_000_000i64;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base =
        std::env::temp_dir().join(format!("srx-dtn-spool-test-{}-{nanos}", std::process::id()));
    let spool_dir = base.join("spool");

    let live_wire = pad_proximity_envelope(b"live-ctrl")?;
    let live_id = compute_dtn_bundle_id(&live_wire);
    let expired_wire = pad_proximity_envelope(b"expired-ctrl")?;
    let expired_id = compute_dtn_bundle_id(&expired_wire);
    let tomb_wire = pad_proximity_envelope(b"tombstoned-bundle")?;
    let tomb_id = compute_dtn_bundle_id(&tomb_wire);

    let mut spool = ProximityDtnSpool::new();
    spool.insert(
        DtnSpoolBundle {
            bundle_id: live_id,
            hop_count: 0,
            max_hops: DTN_MAX_HOPS,
            expires_ns: now_ns + 60_000_000_000,
            local_origin: true,
            padded_wire: live_wire,
        },
        now_ns,
    )?;
    spool.insert(
        DtnSpoolBundle {
            bundle_id: expired_id,
            hop_count: 0,
            max_hops: DTN_MAX_HOPS,
            expires_ns: now_ns + 1_000,
            local_origin: false,
            padded_wire: expired_wire,
        },
        now_ns,
    )?;
    let tomb_sk = SigningKey::from_bytes(&[0x77u8; 32]);
    spool.register_tombstone_key(tomb_id, tomb_sk.verifying_key().to_bytes());
    let tomb = sign_delivery_tombstone(tomb_id, now_ns + 500, &tomb_sk);
    assert!(spool.apply_tombstone(&tomb)?);

    let saved = spool.save_to_dir(&spool_dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::symlink_metadata(&saved)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "spool file must have mode 0600, got {mode:o}");
    }

    // Reloading after expired_id expires prunes expired_id while retaining live_id & tombstone.
    let mut reloaded = ProximityDtnSpool::load_from_dir(&spool_dir, now_ns + 5_000)?;
    assert_eq!(reloaded.len(), 1);
    assert!(reloaded.is_tombstoned(&tomb_id));
    assert!(reloaded.has_seen(&live_id));
    assert!(!reloaded.insert(
        DtnSpoolBundle {
            bundle_id: tomb_id,
            hop_count: 0,
            max_hops: DTN_MAX_HOPS,
            expires_ns: now_ns + 60_000_000_000,
            local_origin: false,
            padded_wire: tomb_wire,
        },
        now_ns + 5_000
    )?);

    let reloaded_tel = reloaded.telemetry();
    assert_eq!(reloaded_tel.queued_bundles, 1);
    assert_eq!(reloaded_tel.control_bundles, 1);
    assert_eq!(reloaded_tel.bulk_bundles, 0);
    assert_eq!(reloaded_tel.tombstones, 1);

    // Reject symlinked spool file and symlinked spool directory on Unix.
    #[cfg(unix)]
    {
        let sym_dir = base.join("sym_dir");
        std::os::unix::fs::symlink(&spool_dir, &sym_dir)?;
        assert!(ProximityDtnSpool::load_from_dir(&sym_dir, now_ns).is_err());
        assert!(reloaded.save_to_dir(&sym_dir).is_err());

        let sym_file_dir = base.join("sym_file_dir");
        std::fs::create_dir_all(&sym_file_dir)?;
        std::os::unix::fs::symlink(&saved, sym_file_dir.join(PROXIMITY_SPOOL_FILE_NAME))?;
        assert!(ProximityDtnSpool::load_from_dir(&sym_file_dir, now_ns).is_err());
        assert!(reloaded.save_to_dir(&sym_file_dir).is_err());
    }

    // Verify srx-proximity --self-test --spool-dir creates a 0600 file and reports spool_entries.
    let cli_spool = base.join("cli_spool");
    let out = Command::new(PROX_BIN)
        .args(["--self-test", "--spool-dir"])
        .arg(&cli_spool)
        .arg("--json")
        .output()?;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(parsed["spool_entries"], 0);
    assert!(cli_spool.join(PROXIMITY_SPOOL_FILE_NAME).is_file());

    // Parent traversal in --spool-dir must fail closed.
    let trav = Command::new(PROX_BIN)
        .args(["--self-test", "--spool-dir", "../escape"])
        .output()?;
    assert!(!trav.status.success());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bluez_os_leaf_l2cap_caps_and_three_hop_prioritized_exchange()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::bluez::BluezProfileConfig;
    use srx_collab::dtn::{
        DTN_MAX_HOPS, DtnSpoolBundle, PROXIMITY_L2CAP_MAX_BYTES, PROXIMITY_L2CAP_PSM_MIN,
        ProximityDtnSpool, ProximityTransportMode, compute_dtn_bundle_id,
        exchange_dtn_spools_prioritized, negotiate_proximity_transport, pad_proximity_envelope,
        sign_delivery_tombstone,
    };
    use srx_collab::os_leaf::OsProximityLeafAdapter;
    use srx_sandbox_sys::proximity::FailClosedOsProximityLeaf;

    // 1. BlueZ partial L2CAP config fails closed.
    let partial = BluezProfileConfig {
        l2cap_psm: Some(PROXIMITY_L2CAP_PSM_MIN),
        l2cap_mtu: None,
        ..BluezProfileConfig::default()
    };
    assert!(partial.to_l2cap_caps().is_err());

    // Dual-L2CAP BlueZ peers negotiate L2CAP CoC up to 1 MiB.
    let bluez_a = BluezProfileConfig {
        l2cap_psm: Some(PROXIMITY_L2CAP_PSM_MIN),
        l2cap_mtu: Some(2_048),
        ..BluezProfileConfig::default()
    }
    .to_l2cap_caps()?;
    let bluez_b = BluezProfileConfig {
        l2cap_psm: Some(0x0082),
        l2cap_mtu: Some(1_024),
        ..BluezProfileConfig::default()
    }
    .to_l2cap_caps()?;
    let fast = negotiate_proximity_transport(&bluez_a, &bluez_b)?;
    assert_eq!(fast.mode, ProximityTransportMode::L2capCoc);
    assert_eq!(fast.effective_mtu, 1_024);
    assert_eq!(fast.max_payload_bytes, PROXIMITY_L2CAP_MAX_BYTES);

    // BlueZ L2CAP + OS-leaf GATT peer automatically falls back to GATT <= 256 KiB.
    let leaf_adapter = OsProximityLeafAdapter::new(FailClosedOsProximityLeaf);
    let fallback = negotiate_proximity_transport(&bluez_a, &leaf_adapter.l2cap_caps())?;
    assert_eq!(fallback.mode, ProximityTransportMode::Gatt);
    assert_eq!(fallback.max_payload_bytes, PROXIMITY_HARD_MAX_BYTES);

    // 2. Three-hop exchange (A -> Carrier B -> C) with max_bundles=1 delivers Control first.
    let now_ns = 3_000_000_000_000i64;
    let bulk_wire = pad_proximity_envelope(&vec![0xCCu8; 8_192])?;
    let ctrl_wire = pad_proximity_envelope(b"ctrl-first")?;
    let bulk_id = compute_dtn_bundle_id(&bulk_wire);
    let ctrl_id = compute_dtn_bundle_id(&ctrl_wire);

    let mut peer_a = ProximityDtnSpool::new();
    let mut carrier_b = ProximityDtnSpool::new();
    let mut peer_c = ProximityDtnSpool::new();

    assert!(peer_a.insert(
        DtnSpoolBundle {
            bundle_id: bulk_id,
            hop_count: 0,
            max_hops: DTN_MAX_HOPS,
            expires_ns: now_ns + 60_000_000_000,
            local_origin: true,
            padded_wire: bulk_wire,
        },
        now_ns
    )?);
    assert!(peer_a.insert(
        DtnSpoolBundle {
            bundle_id: ctrl_id,
            hop_count: 0,
            max_hops: DTN_MAX_HOPS,
            expires_ns: now_ns + 60_000_000_000,
            local_origin: true,
            padded_wire: ctrl_wire,
        },
        now_ns
    )?);

    assert_eq!(
        exchange_dtn_spools_prioritized(&peer_a, &mut carrier_b, now_ns, 1)?,
        1
    );
    assert!(carrier_b.has_seen(&ctrl_id));
    assert!(!carrier_b.has_seen(&bulk_id));
    assert_eq!(
        exchange_dtn_spools_prioritized(&peer_a, &mut carrier_b, now_ns, 1)?,
        1
    );
    assert!(carrier_b.has_seen(&bulk_id));

    // Tombstone ctrl_id on peer_c so carrier_b skips ctrl_id and delivers bulk_id.
    let sk = SigningKey::from_bytes(&[0x66u8; 32]);
    peer_c.register_tombstone_key(ctrl_id, sk.verifying_key().to_bytes());
    let tomb = sign_delivery_tombstone(ctrl_id, now_ns + 100, &sk);
    assert!(peer_c.apply_tombstone(&tomb)?);
    assert_eq!(
        exchange_dtn_spools_prioritized(&carrier_b, &mut peer_c, now_ns + 200, 2)?,
        1
    );
    assert!(peer_c.has_seen(&bulk_id));
    assert!(peer_c.is_tombstoned(&ctrl_id));
    Ok(())
}

#[test]
fn dtn_spool_enforces_ttl_bounds_dedup_pre_eviction_and_strict_serde()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::dtn::{
        DTN_HAVE_PREFIX_BYTES, DTN_MAX_HOPS, DTN_MAX_SEEN_IDS, DTN_MAX_TTL_NS,
        DTN_SPOOL_LOCAL_RESERVED_SLOTS, DTN_SPOOL_MAX_ENTRIES, DtnHaveSummary, DtnSpoolBundle,
        ProximityDtnSpool, XWingRecipientPublicKey, compute_dtn_bundle_id, pad_proximity_envelope,
    };

    let now_ns = 1_700_000_000_000_000_000i64;
    let mut spool = ProximityDtnSpool::new();
    let sample_padded = pad_proximity_envelope(b"local-anchor")?;
    let sample_id = compute_dtn_bundle_id(&sample_padded);
    let anchor = DtnSpoolBundle {
        bundle_id: sample_id,
        hop_count: 0,
        max_hops: DTN_MAX_HOPS,
        expires_ns: now_ns + 60_000_000_000,
        local_origin: true,
        padded_wire: sample_padded.clone(),
    };

    // Non-positive now_ns and eternal TTL rejected.
    assert!(spool.insert(anchor.clone(), 0).is_err());
    let eternal = DtnSpoolBundle {
        expires_ns: now_ns + DTN_MAX_TTL_NS + 1,
        ..anchor.clone()
    };
    assert!(spool.insert(eternal, now_ns).is_err());

    // Still-present bundle cannot be duplicated even after seen ring wraps past DTN_MAX_SEEN_IDS.
    assert!(spool.insert(anchor.clone(), now_ns)?);
    for i in 0..(DTN_MAX_SEEN_IDS + 10) {
        let mut p = vec![0x5Au8; 64];
        p[0..8].copy_from_slice(&(i as u64).to_le_bytes());
        let wire = pad_proximity_envelope(&p)?;
        let id = compute_dtn_bundle_id(&wire);
        let _ = spool.insert(
            DtnSpoolBundle {
                bundle_id: id,
                hop_count: 1,
                max_hops: DTN_MAX_HOPS,
                expires_ns: now_ns + 30_000_000_000,
                local_origin: false,
                padded_wire: wire,
            },
            now_ns,
        )?;
    }
    assert!(!spool.insert(anchor, now_ns)?);

    // Pre-eviction admission check: when 32 protected 256 KiB local bundles already fill 8 MiB
    // plus 1 extra local bundle, incoming non-local RF bundle is dropped without evicting any local bundle.
    let mut full_spool = ProximityDtnSpool::new();
    let extra_wire = pad_proximity_envelope(&[0x33u8; 64])?;
    let extra_id = compute_dtn_bundle_id(&extra_wire);
    assert!(full_spool.insert(
        DtnSpoolBundle {
            bundle_id: extra_id,
            hop_count: 0,
            max_hops: DTN_MAX_HOPS,
            expires_ns: now_ns + 10_000_000_000,
            local_origin: true,
            padded_wire: extra_wire,
        },
        now_ns,
    )?);
    for i in 0..DTN_SPOOL_LOCAL_RESERVED_SLOTS {
        let mut big = vec![0x44u8; 200_000];
        big[0..8].copy_from_slice(&(i as u64).to_le_bytes());
        let wire = pad_proximity_envelope(&big)?;
        assert_eq!(wire.len(), 262_144);
        let id = compute_dtn_bundle_id(&wire);
        let _ = full_spool.insert(
            DtnSpoolBundle {
                bundle_id: id,
                hop_count: 0,
                max_hops: DTN_MAX_HOPS,
                expires_ns: now_ns + 60_000_000_000 + i as i64,
                local_origin: true,
                padded_wire: wire,
            },
            now_ns,
        )?;
    }
    let before_count = full_spool.len();
    let rf_wire = pad_proximity_envelope(b"rf-flood-probe")?;
    let rf_id = compute_dtn_bundle_id(&rf_wire);
    let admitted = full_spool.insert(
        DtnSpoolBundle {
            bundle_id: rf_id,
            hop_count: 1,
            max_hops: DTN_MAX_HOPS,
            expires_ns: now_ns + 60_000_000_000,
            local_origin: false,
            padded_wire: rf_wire,
        },
        now_ns,
    )?;
    assert!(!admitted);
    assert_eq!(full_spool.len(), before_count);

    // Oversized peer summary is handled cleanly; now_ns <= 0 yields empty summary/missing.
    let huge_have = DtnHaveSummary {
        prefixes: vec![[0xAAu8; DTN_HAVE_PREFIX_BYTES]; DTN_SPOOL_MAX_ENTRIES + 500],
    };
    assert!(spool.missing_for_peer(&huge_have, 0).is_empty());
    assert!(spool.have_summary(0).prefixes.is_empty());
    assert!(!spool.missing_for_peer(&huge_have, now_ns).is_empty());

    // Strict deny_unknown_fields on serialized structs.
    assert!(serde_json::from_str::<DtnHaveSummary>(r#"{"prefixes":[],"extra":1}"#).is_err());
    assert!(
        serde_json::from_str::<XWingRecipientPublicKey>(
            r#"{"mlkem768_ek":[],"x25519_pk":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"extra":true}"#
        )
        .is_err()
    );
    assert!(
        serde_json::from_str::<DtnSpoolBundle>(
            r#"{"bundle_id":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"hop_count":0,"max_hops":1,"expires_ns":1,"local_origin":false,"padded_wire":[],"extra":1}"#
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn dtn_persistence_tombstones_rle_l2cap_and_kdisc_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::dtn::{
        DTN_MAX_COMPRESSED_FRAME_BYTES, DTN_MAX_HOPS, DTN_MAX_REVOKED_PEERS,
        DTN_MAX_TOMBSTONE_KEYS, DeliveryTombstone, DiscoveryEpochState, DtnSpoolBundle,
        DtnSpoolTelemetry, L2capPeerCaps, NegotiatedProximityTransport, PROXIMITY_HARD_MAX_BYTES,
        PROXIMITY_L2CAP_MAX_BYTES, PROXIMITY_L2CAP_PSM_MIN, ProximityDtnSpool,
        ProximityTransportMode, compute_dtn_bundle_id, decompress_dtn_payload,
        exchange_dtn_spools_prioritized, negotiate_proximity_transport, pad_proximity_envelope,
        sign_delivery_tombstone,
    };

    let now_ns = 4_000_000_000_000i64;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!(
        "srx-dtn-hardening-test-{}-{nanos}",
        std::process::id()
    ));
    let spool_dir = base.join("spool");
    std::fs::create_dir_all(&spool_dir)?;

    // 1. load_from_dir rejects non-positive now_ns and parent traversal.
    assert!(ProximityDtnSpool::load_from_dir(&spool_dir, 0).is_err());
    assert!(ProximityDtnSpool::load_from_dir(&spool_dir, -10).is_err());
    assert!(ProximityDtnSpool::load_from_dir(&spool_dir.join(".."), now_ns).is_err());

    // 2. Hardlinked dtn-spool.bin rejected on both load_from_dir and save_to_dir.
    #[cfg(unix)]
    {
        let s = ProximityDtnSpool::new();
        let saved = s.save_to_dir(&spool_dir)?;
        let link = base.join("spool-hardlink.bin");
        std::fs::hard_link(&saved, &link)?;
        assert!(ProximityDtnSpool::load_from_dir(&spool_dir, now_ns).is_err());
        assert!(s.save_to_dir(&spool_dir).is_err());
        let _ = std::fs::remove_file(&link);
        assert!(ProximityDtnSpool::load_from_dir(&spool_dir, now_ns).is_ok());
    }

    // 3. register_tombstone_key ignores zero/weak keys and FIFO-caps at DTN_MAX_TOMBSTONE_KEYS;
    // apply_tombstone rejects delivered_ns <= 0 and consumes one-time key to block replay.
    let mut spool = ProximityDtnSpool::new();
    let sk = SigningKey::from_bytes(&[0x51u8; 32]);
    let vk = sk.verifying_key().to_bytes();
    let mut weak_vk = [0u8; 32];
    weak_vk[0] = 1;
    spool.register_tombstone_key([0x10u8; 32], [0u8; 32]);
    spool.register_tombstone_key([0x11u8; 32], weak_vk);
    assert!(
        spool
            .apply_tombstone(&sign_delivery_tombstone([0x10u8; 32], now_ns, &sk))
            .is_err()
    );
    assert!(
        spool
            .apply_tombstone(&sign_delivery_tombstone([0x11u8; 32], now_ns, &sk))
            .is_err()
    );

    let wire = pad_proximity_envelope(b"one-time-tomb")?;
    let id = compute_dtn_bundle_id(&wire);
    assert!(spool.insert(
        DtnSpoolBundle {
            bundle_id: id,
            hop_count: 0,
            max_hops: DTN_MAX_HOPS,
            expires_ns: now_ns + 60_000_000_000,
            local_origin: true,
            padded_wire: wire,
        },
        now_ns
    )?);
    spool.register_tombstone_key(id, vk);
    assert!(
        spool
            .apply_tombstone(&sign_delivery_tombstone(id, 0, &sk))
            .is_err()
    );
    let valid_tomb = sign_delivery_tombstone(id, now_ns + 1, &sk);
    assert!(spool.apply_tombstone(&valid_tomb)?);
    assert!(spool.is_tombstoned(&id));
    // Replay fails because the one-time key was consumed.
    assert!(spool.apply_tombstone(&valid_tomb).is_err());

    // FIFO cap evicts oldest registered key after DTN_MAX_TOMBSTONE_KEYS.
    let mut cap_spool = ProximityDtnSpool::new();
    let mut first_id = [0u8; 32];
    first_id[0] = 1;
    cap_spool.register_tombstone_key(first_id, vk);
    for i in 1..=(DTN_MAX_TOMBSTONE_KEYS as u32) {
        let mut bid = [0u8; 32];
        bid[0..4].copy_from_slice(&(i + 1).to_le_bytes());
        cap_spool.register_tombstone_key(bid, vk);
    }
    assert!(
        cap_spool
            .apply_tombstone(&sign_delivery_tombstone(first_id, now_ns, &sk))
            .is_err()
    );
    let mut newest_id = [0u8; 32];
    newest_id[0..4].copy_from_slice(&((DTN_MAX_TOMBSTONE_KEYS as u32) + 1).to_le_bytes());
    assert!(cap_spool.apply_tombstone(&sign_delivery_tombstone(newest_id, now_ns, &sk))?);

    // 4. exchange_dtn_spools_prioritized rejects now_ns <= 0.
    let mut rx = ProximityDtnSpool::new();
    assert!(exchange_dtn_spools_prioritized(&spool, &mut rx, 0, 1).is_err());
    assert!(exchange_dtn_spools_prioritized(&spool, &mut rx, -5, 1).is_err());

    // 5. decompress_dtn_payload rejects frames exceeding DTN_MAX_COMPRESSED_FRAME_BYTES.
    let mut oversized = vec![0x00u8; DTN_MAX_COMPRESSED_FRAME_BYTES + 1];
    oversized[1..5].copy_from_slice(&(PROXIMITY_HARD_MAX_BYTES as u32).to_le_bytes());
    assert!(decompress_dtn_payload(&oversized).is_err());

    // 6. DiscoveryEpochState rejects zero seed, refuses zero-key verification, and caps revoked_peers.
    assert!(DiscoveryEpochState::try_new([0u8; 32]).is_err());
    let zero_state = DiscoveryEpochState::new([0u8; 32]);
    let zero_tag = zero_state.beacon_tag(7);
    assert!(!zero_state.verify_beacon_tag(1, 7, &zero_tag));

    let mut epoch_state = DiscoveryEpochState::try_new([0x99u8; 32])?;
    let mut first_peer = [0u8; 32];
    first_peer[0..4].copy_from_slice(&1u32.to_le_bytes());
    let _ = epoch_state.rotate_on_revocation(first_peer, [0x01u8; 32]);
    assert!(epoch_state.is_peer_revoked(&first_peer));
    for i in 1..=(DTN_MAX_REVOKED_PEERS as u32) {
        let mut peer = [0u8; 32];
        peer[0..4].copy_from_slice(&(i + 1).to_le_bytes());
        let mut ent = [0u8; 32];
        ent[0..4].copy_from_slice(&i.to_le_bytes());
        let _ = epoch_state.rotate_on_revocation(peer, ent);
    }
    assert!(!epoch_state.is_peer_revoked(&first_peer));
    let mut last_peer = [0u8; 32];
    last_peer[0..4].copy_from_slice(&((DTN_MAX_REVOKED_PEERS as u32) + 1).to_le_bytes());
    assert!(epoch_state.is_peer_revoked(&last_peer));

    // 7. negotiate_proximity_transport rejects zero MTU/payload and clamps GATT fallback.
    let valid_l2cap = L2capPeerCaps {
        supports_l2cap_coc: true,
        psm: PROXIMITY_L2CAP_PSM_MIN,
        mtu: 2_048,
        max_payload_bytes: PROXIMITY_L2CAP_MAX_BYTES,
    };
    let zero_mtu = L2capPeerCaps {
        mtu: 0,
        ..valid_l2cap
    };
    let zero_payload = L2capPeerCaps {
        max_payload_bytes: 0,
        ..valid_l2cap
    };
    assert!(negotiate_proximity_transport(&valid_l2cap, &zero_mtu).is_err());
    assert!(negotiate_proximity_transport(&valid_l2cap, &zero_payload).is_err());
    let small_gatt = L2capPeerCaps {
        supports_l2cap_coc: false,
        psm: 0,
        mtu: 247,
        max_payload_bytes: 65_536,
    };
    let clamped = negotiate_proximity_transport(&valid_l2cap, &small_gatt)?;
    assert_eq!(clamped.mode, ProximityTransportMode::Gatt);
    assert_eq!(clamped.effective_mtu, 247);
    assert_eq!(clamped.max_payload_bytes, 65_536);

    // 8. Strict deny_unknown_fields on DeliveryTombstone, L2capPeerCaps,
    // NegotiatedProximityTransport, and DtnSpoolTelemetry.
    assert!(
        serde_json::from_str::<DtnSpoolTelemetry>(
            r#"{"queued_bundles":0,"control_bundles":0,"bulk_bundles":0,"tombstones":0,"extra":1}"#
        )
        .is_err()
    );
    assert!(
        serde_json::from_str::<L2capPeerCaps>(
            r#"{"supports_l2cap_coc":false,"psm":0,"mtu":512,"max_payload_bytes":65536,"extra":true}"#
        )
        .is_err()
    );
    assert!(
        serde_json::from_str::<NegotiatedProximityTransport>(
            r#"{"mode":"Gatt","effective_mtu":512,"max_payload_bytes":65536,"extra":1}"#
        )
        .is_err()
    );
    assert!(
        serde_json::from_str::<DeliveryTombstone>(
            r#"{"bundle_id":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"delivered_ns":1,"tombstone_vk":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"signature":[],"extra":1}"#
        )
        .is_err()
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[cfg(unix)]
#[test]
fn srx_proximity_cli_transport_l2cap_self_test_and_worker_sync_with_spool()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::dtn::{
        DTN_MAX_HOPS, DtnSpoolBundle, ProximityDtnSpool, compute_dtn_bundle_id,
        pad_proximity_envelope, sign_delivery_tombstone,
    };
    use srx_proto::{
        CapFlags, ClientHello, FRAME_HEADER_LEN, FrameFlags, ProtoVersion, Ready, RpcEnvelope,
        ServerHandshakeReply, ServerHello, StreamSeqTracker, decode_handshake_msg,
        decode_worker_frame, decode_worker_frame_header, encode_handshake_msg, encode_worker_frame,
        rpc_kind,
    };
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    let bin = env!("CARGO_BIN_EXE_srx-proximity");

    // 1. --self-test --transport l2cap --json emits l2cap_coc.
    let self_out = Command::new(bin)
        .args(["--self-test", "--transport", "l2cap", "--json"])
        .output()?;
    assert!(
        self_out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&self_out.stderr)
    );
    let self_json: serde_json::Value = serde_json::from_slice(&self_out.stdout)?;
    assert_eq!(self_json["transport_mode"], "l2cap_coc");

    // 2. --transport invalid fails closed.
    let bad_out = Command::new(bin)
        .args(["--self-test", "--transport", "invalid"])
        .output()?;
    assert!(!bad_out.status.success());

    // 3. Populate spool dir (1 control + 1 bulk + 1 tombstone) and stream via worker sync.
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::path::PathBuf::from(format!(
        "/tmp/sp-w10-{}-{}",
        std::process::id(),
        nanos % 1_000_000
    ));
    let spool_dir = dir.join("spool");
    std::fs::create_dir_all(&spool_dir)?;
    let now_ns = i64::try_from(nanos)?;
    let ctrl_wire = pad_proximity_envelope(b"w10-ctrl")?;
    let bulk_wire = pad_proximity_envelope(&vec![0xABu8; 8_192])?;
    let tomb_wire = pad_proximity_envelope(b"w10-tomb")?;
    let ctrl_id = compute_dtn_bundle_id(&ctrl_wire);
    let bulk_id = compute_dtn_bundle_id(&bulk_wire);
    let tomb_id = compute_dtn_bundle_id(&tomb_wire);
    let mut spool = ProximityDtnSpool::new();
    for (id, wire) in [
        (ctrl_id, ctrl_wire),
        (bulk_id, bulk_wire),
        (tomb_id, tomb_wire),
    ] {
        assert!(spool.insert(
            DtnSpoolBundle {
                bundle_id: id,
                hop_count: 0,
                max_hops: DTN_MAX_HOPS,
                expires_ns: now_ns + 60_000_000_000,
                local_origin: true,
                padded_wire: wire,
            },
            now_ns
        )?);
    }
    let sk = SigningKey::from_bytes(&[0x71u8; 32]);
    spool.register_tombstone_key(tomb_id, sk.verifying_key().to_bytes());
    let tomb = sign_delivery_tombstone(tomb_id, now_ns + 100, &sk);
    assert!(spool.apply_tombstone(&tomb)?);
    let _ = spool.save_to_dir(&spool_dir)?;

    let sock = dir.join("worker.sock");
    let listener = UnixListener::bind(&sock)?;
    let server = std::thread::spawn(move || -> Result<serde_json::Value, String> {
        let (mut stream, _) = listener.accept().map_err(|e| format!("accept: {e}"))?;
        let read_hs = |s: &mut std::os::unix::net::UnixStream| -> Result<Vec<u8>, String> {
            let mut len_buf = [0u8; 4];
            s.read_exact(&mut len_buf)
                .map_err(|e| format!("hs len: {e}"))?;
            let len = u32::from_le_bytes(len_buf) as usize;
            let mut buf = vec![0u8; 4 + len];
            buf[..4].copy_from_slice(&len_buf);
            s.read_exact(&mut buf[4..])
                .map_err(|e| format!("hs body: {e}"))?;
            Ok(buf)
        };
        let hello_raw = read_hs(&mut stream)?;
        let _hello: ClientHello =
            decode_handshake_msg(&hello_raw).map_err(|e| format!("hello: {e}"))?;
        let sh = ServerHandshakeReply::Ok(ServerHello {
            negotiated: ProtoVersion::CURRENT,
            daemon_nonce: [9u8; 32],
            requires_reconnect_mac: false,
            session_caps: CapFlags::PROXIMITY_V1.bits(),
        });
        let sh_raw = encode_handshake_msg(&sh).map_err(|e| format!("enc sh: {e}"))?;
        stream
            .write_all(&sh_raw)
            .and_then(|()| stream.flush())
            .map_err(|e| format!("write sh: {e}"))?;
        let ready_raw = read_hs(&mut stream)?;
        let _ready: Ready = decode_handshake_msg(&ready_raw).map_err(|e| format!("ready: {e}"))?;

        let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
        stream
            .read_exact(&mut hdr_buf)
            .map_err(|e| format!("read hdr: {e}"))?;
        let hdr = decode_worker_frame_header(&hdr_buf).map_err(|e| format!("dec hdr: {e}"))?;
        let mut frame = vec![0u8; FRAME_HEADER_LEN + hdr.payload_len as usize];
        frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
        stream
            .read_exact(&mut frame[FRAME_HEADER_LEN..])
            .map_err(|e| format!("read body: {e}"))?;
        let mut rx = StreamSeqTracker::new();
        let (_hdr, req) =
            decode_worker_frame(&frame, &mut rx).map_err(|e| format!("dec frame: {e}"))?;
        if req.kind != rpc_kind::CMD_PROXIMITY_WORKER_SYNC {
            return Err(format!("unexpected opcode {}", req.kind));
        }
        let parsed: serde_json::Value =
            serde_json::from_slice(&req.body_bytes).map_err(|e| format!("json: {e}"))?;
        let resp_body = serde_json::to_vec(&serde_json::json!({
            "accepted": true,
            "remaining_ttl_secs": 3599,
            "should_stop": false,
        }))
        .map_err(|e| e.to_string())?;
        let resp = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: rpc_kind::CMD_PROXIMITY_WORKER_SYNC,
            body_bytes: resp_body,
            ext_bytes: Vec::new(),
        };
        let wire = encode_worker_frame(FrameFlags::RESPONSE, 0, &resp)
            .map_err(|e| format!("enc resp: {e}"))?;
        stream
            .write_all(&wire)
            .and_then(|()| stream.flush())
            .map_err(|e| format!("write resp: {e}"))?;
        Ok(parsed)
    });

    let sync_out = Command::new(bin)
        .args([
            "--worker-sock",
            &sock.to_string_lossy(),
            "--session-id",
            "sess-l2cap-1",
            "--spool-dir",
            &spool_dir.to_string_lossy(),
            "--transport",
            "l2cap",
            "--sync-once",
            "--json",
        ])
        .output()?;
    assert!(
        sync_out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&sync_out.stderr)
    );
    let cli_json: serde_json::Value = serde_json::from_slice(&sync_out.stdout)?;
    assert_eq!(cli_json["transport_mode"], "l2cap_coc");
    assert_eq!(cli_json["spool_entries"], 2);

    let received = server
        .join()
        .map_err(|_| "mock worker server panicked")?
        .map_err(std::io::Error::other)?;
    assert_eq!(received["session_id"], "sess-l2cap-1");
    assert_eq!(received["transport_mode"], "l2cap_coc");
    assert_eq!(received["spool_queued"], 2);
    assert_eq!(received["spool_control"], 1);
    assert_eq!(received["spool_bulk"], 1);
    assert_eq!(received["spool_tombstones"], 1);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn delivery_tombstone_fixed_wire_codec_matches_nostd_contract_and_fails_closed()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::dtn::{
        DTN_MAX_HOPS, DTN_TOMBSTONE_WIRE_BYTES, DTN_TOMBSTONE_WIRE_VERSION, DeliveryTombstone,
        DtnSpoolBundle, ProximityDtnSpool, compute_dtn_bundle_id, pad_proximity_envelope,
        sign_delivery_tombstone,
    };

    assert_eq!(DTN_TOMBSTONE_WIRE_BYTES, 137);
    let sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let vk = sk.verifying_key().to_bytes();
    let padded = pad_proximity_envelope(b"tombstone-wire-parity")?;
    let bundle_id = compute_dtn_bundle_id(&padded);
    let delivered_ns = 1_700_000_000_000i64;

    let tomb = sign_delivery_tombstone(bundle_id, delivered_ns, &sk);
    let wire = tomb.encode_wire()?;
    assert_eq!(wire[0], DTN_TOMBSTONE_WIRE_VERSION);
    let decoded = DeliveryTombstone::decode_wire(&wire)?;
    assert_eq!(decoded, tomb);

    // Decoded tombstone purges matching spool bundle.
    let mut spool = ProximityDtnSpool::new();
    assert!(spool.insert(
        DtnSpoolBundle {
            bundle_id,
            hop_count: 0,
            max_hops: DTN_MAX_HOPS,
            expires_ns: delivered_ns + 60_000_000_000,
            local_origin: true,
            padded_wire: padded,
        },
        delivered_ns
    )?);
    spool.register_tombstone_key(bundle_id, vk);
    assert!(spool.apply_tombstone(&decoded)?);
    assert!(spool.is_empty());
    assert!(spool.is_tombstoned(&bundle_id));

    // Fail-closed wire checks.
    assert!(DeliveryTombstone::decode_wire(&wire[..136]).is_err());
    let mut trailing = wire.to_vec();
    trailing.push(0x00);
    assert!(DeliveryTombstone::decode_wire(&trailing).is_err());
    let mut bad_ver = wire;
    bad_ver[0] = DTN_TOMBSTONE_WIRE_VERSION + 1;
    assert!(DeliveryTombstone::decode_wire(&bad_ver).is_err());
    assert!(
        DeliveryTombstone {
            bundle_id: [0u8; 32],
            ..tomb.clone()
        }
        .encode_wire()
        .is_err()
    );
    assert!(
        DeliveryTombstone {
            delivered_ns: 0,
            ..tomb.clone()
        }
        .encode_wire()
        .is_err()
    );
    assert!(
        DeliveryTombstone {
            signature: vec![0u8; 63],
            ..tomb
        }
        .encode_wire()
        .is_err()
    );
    Ok(())
}

#[test]
fn discovery_beacon_frame_wire_codec_and_fail_closed_revocation_rotation()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::dtn::{
        DTN_BEACON_WIRE_BYTES, DTN_BEACON_WIRE_VERSION, DiscoveryBeaconFrame, DiscoveryEpochState,
    };

    assert_eq!(DTN_BEACON_WIRE_BYTES, 33);
    assert!(DiscoveryEpochState::try_new([0u8; 32]).is_err());

    let mut state = DiscoveryEpochState::try_new([0x55u8; 32])?;
    assert_eq!(state.epoch(), 1);
    let b1 = state.emit_beacon(42);
    assert!(state.verify_beacon(&b1));

    let wire = b1.encode_wire()?;
    assert_eq!(wire[0], DTN_BEACON_WIRE_VERSION);
    let decoded = DiscoveryBeaconFrame::decode_wire(&wire)?;
    assert_eq!(decoded, b1);
    assert!(state.verify_beacon(&decoded));

    // Fail-closed wire checks.
    assert!(DiscoveryBeaconFrame::decode_wire(&wire[..32]).is_err());
    let mut trailing = wire.to_vec();
    trailing.push(0);
    assert!(DiscoveryBeaconFrame::decode_wire(&trailing).is_err());
    let mut bad_ver = wire;
    bad_ver[0] = DTN_BEACON_WIRE_VERSION + 1;
    assert!(DiscoveryBeaconFrame::decode_wire(&bad_ver).is_err());
    assert!(
        DiscoveryBeaconFrame { epoch: 0, ..b1 }
            .encode_wire()
            .is_err()
    );
    assert!(
        DiscoveryBeaconFrame {
            tag: [0u8; 16],
            ..b1
        }
        .encode_wire()
        .is_err()
    );

    // Revocation rotation rejects zero inputs, dependent entropy, zeroized key, and invalidates prior-epoch beacons.
    let revoked = [0xAAu8; 32];
    let entropy = [0x77u8; 32];
    assert!(state.try_rotate_on_revocation([0u8; 32], entropy).is_err());
    assert!(state.try_rotate_on_revocation(revoked, [0u8; 32]).is_err());
    assert!(state.try_rotate_on_revocation(revoked, revoked).is_err());
    let mut zeroed_state = DiscoveryEpochState::new([0u8; 32]);
    assert!(
        zeroed_state
            .try_rotate_on_revocation(revoked, entropy)
            .is_err()
    );
    assert_eq!(state.try_rotate_on_revocation(revoked, entropy)?, 2);
    assert!(state.is_peer_revoked(&revoked));
    assert!(!state.verify_beacon(&b1));
    let b2 = state.emit_beacon(42);
    assert_eq!(b2.epoch, 2);
    assert!(state.verify_beacon(&b2));
    Ok(())
}
