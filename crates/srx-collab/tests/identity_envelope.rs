#![forbid(unsafe_code)]

use ed25519_dalek::SigningKey;
use srx_collab::{
    CrdtOp, DeviceAddPayload, DeviceRevokePayload, IdentityError, LocalCrdtStore,
    MAX_DELTA_FRAME_BYTES, RecoveryKeySetPayload, VAULT_DISPLAY_DOC_ID, decode_recovery_kit,
    derive_recovery_x25519_keypair, derive_recovery_xwing_seed, derive_root_ed25519_seed,
    derive_srx_id, encode_recovery_kit, format_srx_id, merge_id_log_dag, parse_srx_id,
    sign_bind_intent, sign_id_log_entry, sign_vault_header, verify_bind_intent,
    verify_vault_writer_sig,
};
use srx_proto::{
    DeviceCert, IdLogKind, IdentityFailureCode, SignerRole, SurfaceKind, VAULT_MASK_ALL_V020,
    VAULT_MASK_DISPLAY, VaultEpochHeader, VaultId,
};

#[test]
fn srx_id_and_recovery_kit_round_trip_and_tamper_checks() -> Result<(), IdentityError> {
    let composite_pk = [0x42u8; 1984];
    let srx_id = derive_srx_id(&composite_pk);
    let formatted = format_srx_id(&srx_id);
    assert!(formatted.starts_with("srx:id:"));
    assert_eq!(formatted.len(), 7 + 64);
    assert_eq!(parse_srx_id(&formatted)?, srx_id);
    assert!(parse_srx_id("bad:prefix").is_err());

    let seed = [0x5Au8; 32];
    let kit = encode_recovery_kit(&seed);
    assert!(kit.starts_with("SRX-RK1-"));
    let decoded = decode_recovery_kit(&kit)?;
    assert_eq!(*decoded, seed);

    // Flipping the last character breaks CRC32C.
    let mut bad = (*kit).clone();
    let last = bad.pop().unwrap_or('A');
    bad.push(if last == 'A' { 'B' } else { 'A' });
    assert!(decode_recovery_kit(&bad).is_err());

    let x25519_a = derive_recovery_x25519_keypair(&seed);
    let x25519_b = derive_recovery_x25519_keypair(&decoded);
    assert_eq!(x25519_a.public_key(), x25519_b.public_key());
    assert_eq!(
        *derive_recovery_xwing_seed(&seed),
        *derive_recovery_xwing_seed(&decoded)
    );

    let host_sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let intent = sign_bind_intent(srx_id, &host_sk);
    verify_bind_intent(&intent)?;
    let mut bad_intent = intent;
    bad_intent.srx_id[0] ^= 0xFF;
    assert!(verify_bind_intent(&bad_intent).is_err());
    Ok(())
}

#[test]
fn causal_dag_revocation_dominates_concurrent_add_and_detects_equivocation()
-> Result<(), IdentityError> {
    let root_seed = derive_root_ed25519_seed(&[0x10u8; 32]);
    let root_sk = SigningKey::from_bytes(&root_seed);
    let admin_sk = SigningKey::from_bytes(&[0x20u8; 32]);
    let rogue_sk = SigningKey::from_bytes(&[0x30u8; 32]);

    let genesis = sign_id_log_entry(
        &root_sk,
        vec![],
        IdLogKind::Genesis,
        SignerRole::OfflineRoot,
        "{\"v\":1}".to_owned(),
    )?;
    // Concurrent offline fork: root revokes admin_sk while admin_sk adds rogue_sk.
    let revoke_admin = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceRevoke,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceRevokePayload {
            node_id_hex: hex_32(&admin_sk.verifying_key().to_bytes()),
            reason: Some("lost laptop".to_owned()),
        })
        .unwrap_or_default(),
    )?;
    let rogue_add = sign_id_log_entry(
        &admin_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::DeviceAdmin,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&rogue_sk.verifying_key().to_bytes()),
            device_label: "Rogue".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::Operational,
        })
        .unwrap_or_default(),
    )?;
    let merged = merge_id_log_dag(&[genesis.clone(), revoke_admin.clone(), rogue_add])?;
    assert!(
        !merged
            .devices
            .contains_key(&rogue_sk.verifying_key().to_bytes())
    );
    assert!(
        merged
            .revoked_nodes
            .contains(&admin_sk.verifying_key().to_bytes())
    );
    assert_eq!(merged.head_hashes.len(), 2);

    // Concurrent conflicting RecoveryKeySet triggers KeyEquivocationDetected.
    let rec_a = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: hex_32(&[0xAA; 32]),
            min_envelope_ver: 1,
        })
        .unwrap_or_default(),
    )?;
    let rec_b = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: hex_32(&[0xBB; 32]),
            min_envelope_ver: 1,
        })
        .unwrap_or_default(),
    )?;
    let err = merge_id_log_dag(&[genesis.clone(), rec_a.clone(), rec_b.clone()]);
    assert_eq!(
        err.err().and_then(|e| e.failure_code()),
        Some(IdentityFailureCode::KeyEquivocationDetected)
    );

    // Resolving OfflineRoot descendant clears equivocation.
    let rec_resolve = sign_id_log_entry(
        &root_sk,
        vec![rec_a.entry_hash, rec_b.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: hex_32(&[0xCC; 32]),
            min_envelope_ver: 1,
        })
        .unwrap_or_default(),
    )?;
    let resolved = merge_id_log_dag(&[genesis, rec_a, rec_b, rec_resolve])?;
    assert_eq!(resolved.recovery_key_hex, Some(hex_32(&[0xCC; 32])));
    Ok(())
}

#[test]
fn tv_kiosk_writer_sig_rejected_and_shallow_snapshot_round_trips()
-> Result<(), Box<dyn std::error::Error>> {
    let tv_sk = SigningKey::from_bytes(&[0x55u8; 32]);
    let srx_id = [0x01u8; 32];
    let mut header = VaultEpochHeader {
        srx_id,
        vault_id: VaultId::AppearanceWallboard,
        vault_epoch: 1,
        envelope_ver: 1,
        writer_node_id: [0u8; 32],
        writer_sig: [0u8; 64],
        stanzas: Vec::new(),
    };
    sign_vault_header(&mut header, &tv_sk);
    let tv_cert = DeviceCert {
        srx_id,
        node_id: tv_sk.verifying_key().to_bytes(),
        device_label: "Lobby TV".to_owned(),
        surface_kind: SurfaceKind::TvKiosk,
        vault_mask: VAULT_MASK_DISPLAY,
        role: SignerRole::Operational,
        issued_entry_hash: [0u8; 32],
    };
    assert_eq!(
        verify_vault_writer_sig(&header, &tv_cert)
            .err()
            .and_then(|e| e.failure_code()),
        Some(IdentityFailureCode::TvWriteRejected)
    );

    let src = LocalCrdtStore::new();
    src.apply_op(
        VAULT_DISPLAY_DOC_ID,
        CrdtOp {
            op_id: [1u8; 32],
            lamport: 1,
            peer_id: [2u8; 32],
            key: "theme".to_owned(),
            value: Some("aranya-dark".to_owned()),
            inverse_of: None,
            deleted: false,
        },
    )?;
    let frame = src.export_shallow_snapshot_frame(VAULT_DISPLAY_DOC_ID)?;
    let dst = LocalCrdtStore::new();
    assert_eq!(
        dst.import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, &frame)?,
        1
    );
    assert_eq!(
        dst.snapshot_map(VAULT_DISPLAY_DOC_ID)?
            .get("theme")
            .map(String::as_str),
        Some("aranya-dark")
    );

    let oversized = vec![b' '; MAX_DELTA_FRAME_BYTES + 1];
    assert!(
        dst.import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, &oversized)
            .is_err()
    );
    Ok(())
}

#[cfg(feature = "identity-sync")]
#[test]
fn multi_recipient_envelope_revocation_rollback_and_recovery() -> Result<(), IdentityError> {
    use srx_collab::{X25519Key, open_vault_snapshot, seal_vault_snapshot};

    let srx_id = [0x77u8; 32];
    let master_seed = [0x88u8; 32];
    let rec_key = derive_recovery_x25519_keypair(&master_seed);
    let rec_id = [0xFF; 32];

    let desk_sk = SigningKey::from_bytes(&[0x11u8; 32]);
    let desk_cert = DeviceCert {
        srx_id,
        node_id: desk_sk.verifying_key().to_bytes(),
        device_label: "Desk".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: VAULT_MASK_ALL_V020,
        role: SignerRole::Operational,
        issued_entry_hash: [0u8; 32],
    };
    let dev_keys: Vec<([u8; 32], X25519Key)> = (1u8..=5)
        .map(|i| ([i; 32], X25519Key::from_secret_bytes([i + 10; 32])))
        .collect();
    let mut recipients: Vec<([u8; 32], [u8; 32])> = dev_keys
        .iter()
        .map(|(id, k)| (*id, k.public_key()))
        .collect();
    recipients.push((rec_id, rec_key.public_key()));

    let env_v0 = seal_vault_snapshot(
        srx_id,
        VaultId::AppearanceWallboard,
        2,
        &desk_cert,
        &desk_sk,
        &recipients[..4], // exclude revoked device 5 at epoch 2
        b"{\"theme\":\"aranya-dark\"}",
    )?;
    // Device 1 decrypts epoch 2.
    let plain = open_vault_snapshot(&env_v0, &desk_cert, dev_keys[0].0, &dev_keys[0].1, 2)?;
    assert_eq!(plain, b"{\"theme\":\"aranya-dark\"}");

    // Revoked device 5 (not in stanzas) cannot unwrap epoch 2.
    assert_eq!(
        open_vault_snapshot(&env_v0, &desk_cert, dev_keys[4].0, &dev_keys[4].1, 2)
            .err()
            .and_then(|e| e.failure_code()),
        Some(IdentityFailureCode::AeadTagMismatch)
    );

    // Epoch rollback rejected when min_expected_epoch = 3.
    assert_eq!(
        open_vault_snapshot(&env_v0, &desk_cert, dev_keys[0].0, &dev_keys[0].1, 3)
            .err()
            .and_then(|e| e.failure_code()),
        Some(IdentityFailureCode::EpochRollbackRejected)
    );

    // Tampered ciphertext rejected with AeadTagMismatch.
    let mut tampered = env_v0.clone();
    tampered.ciphertext[0] ^= 0x01;
    assert_eq!(
        open_vault_snapshot(&tampered, &desk_cert, dev_keys[0].0, &dev_keys[0].1, 2)
            .err()
            .and_then(|e| e.failure_code()),
        Some(IdentityFailureCode::AeadTagMismatch)
    );

    // CUJ 4 total loss recovery via SRX-RK1-.
    let kit = encode_recovery_kit(&master_seed);
    let recovered_seed = decode_recovery_kit(&kit)?;
    let recovered_key = derive_recovery_x25519_keypair(&recovered_seed);
    let env_v1 = seal_vault_snapshot(
        srx_id,
        VaultId::Workspace,
        3,
        &desk_cert,
        &desk_sk,
        &recipients,
        b"{\"pins\":[\"sharbh\"]}",
    )?;
    let recovered_plain = open_vault_snapshot(&env_v1, &desk_cert, rec_id, &recovered_key, 3)?;
    assert_eq!(recovered_plain, b"{\"pins\":[\"sharbh\"]}");
    Ok(())
}

fn hex_32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[test]
fn recovery_kit_and_idlog_strict_bounds_reject_malformed_inputs() -> Result<(), IdentityError> {
    use srx_collab::{MAX_IDLOG_PARENTS, MAX_IDLOG_PAYLOAD_BYTES, verify_id_log_entry};

    let seed = [0x44u8; 32];
    let kit = encode_recovery_kit(&seed);
    assert_eq!(kit.len(), "SRX-RK1-".len() + 58);

    // Oversized body rejected before decoding.
    let mut too_long = (*kit).clone();
    too_long.push('A');
    assert!(decode_recovery_kit(&too_long).is_err());

    // Non-canonical trailing bits rejected (36 bytes = 288 bits -> 58 Base32 chars = 290 bits,
    // so the lowest 2 bits of the 58th char must be zero).
    let alpha = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut non_canonical = (*kit).clone();
    let last_ch = non_canonical.pop().unwrap_or('A') as u8;
    let idx = alpha.iter().position(|&c| c == last_ch).unwrap_or(0);
    let flipped = alpha[idx ^ 0x01] as char;
    non_canonical.push(flipped);
    assert!(decode_recovery_kit(&non_canonical).is_err());

    let root_sk = SigningKey::from_bytes(&derive_root_ed25519_seed(&[0x19u8; 32]));
    let genesis = sign_id_log_entry(
        &root_sk,
        vec![],
        IdLogKind::Genesis,
        SignerRole::OfflineRoot,
        "{\"v\":1}".to_owned(),
    )?;

    // Duplicate parent hash rejected.
    let mut dup_parent = genesis.clone();
    dup_parent.parent_hashes = vec![[0xAA; 32], [0xAA; 32]];
    assert!(verify_id_log_entry(&dup_parent).is_err());

    // Self-parent rejected.
    let mut self_parent = genesis.clone();
    self_parent.parent_hashes = vec![self_parent.entry_hash];
    assert!(verify_id_log_entry(&self_parent).is_err());

    // Too many parents rejected.
    let mut many_parents = genesis.clone();
    many_parents.parent_hashes = (0..=MAX_IDLOG_PARENTS).map(|i| [i as u8; 32]).collect();
    assert!(verify_id_log_entry(&many_parents).is_err());

    // Oversized payload rejected.
    let mut big_payload = genesis.clone();
    big_payload.payload_jcs = "x".repeat(MAX_IDLOG_PAYLOAD_BYTES + 1);
    assert!(verify_id_log_entry(&big_payload).is_err());

    // DeviceAdd attempting OfflineRoot privilege escalation rejected.
    let esc = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&[0x71; 32]),
            device_label: "Evil Root".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::OfflineRoot,
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), esc]).is_err());

    // BiDi / control characters in device_label rejected.
    let bidi_add = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&[0x72; 32]),
            device_label: "Desk\u{202E}tv".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::Operational,
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), bidi_add]).is_err());

    // Invalid hex and min_envelope_ver == 0 in RecoveryKeySet rejected.
    let bad_hex_rec = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: "not-hex".to_owned(),
            min_envelope_ver: 1,
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), bad_hex_rec]).is_err());

    let bad_ver_rec = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: hex_32(&[0xAA; 32]),
            min_envelope_ver: 0,
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), bad_ver_rec]).is_err());

    // Monotonic max min_envelope_ver preserved across RecoveryKeySet history.
    let rec_v3 = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: hex_32(&[0xAA; 32]),
            min_envelope_ver: 3,
        })
        .unwrap_or_default(),
    )?;
    let rec_v2 = sign_id_log_entry(
        &root_sk,
        vec![rec_v3.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: hex_32(&[0xBB; 32]),
            min_envelope_ver: 2,
        })
        .unwrap_or_default(),
    )?;
    let merged = merge_id_log_dag(&[genesis, rec_v3, rec_v2])?;
    assert_eq!(merged.min_envelope_ver, 3);
    assert_eq!(merged.recovery_key_hex, Some(hex_32(&[0xBB; 32])));
    Ok(())
}

#[cfg(feature = "identity-sync")]
#[test]
fn envelope_rejects_duplicate_zero_recipients_bad_version_and_empty_stanzas()
-> Result<(), IdentityError> {
    use srx_collab::{
        X25519Key, open_vault_snapshot, seal_vault_snapshot, wrap_dek_for_recipients,
    };

    let srx_id = [0x33u8; 32];
    let dek = [0x44u8; 32];
    let pk = X25519Key::from_secret_bytes([0x55u8; 32]).public_key();

    // All-zero recipient_id rejected.
    assert!(
        wrap_dek_for_recipients(srx_id, VaultId::Workspace, 1, &dek, &[([0u8; 32], pk)]).is_err()
    );
    // Duplicate recipient_id rejected.
    assert!(
        wrap_dek_for_recipients(
            srx_id,
            VaultId::Workspace,
            1,
            &dek,
            &[([1u8; 32], pk), ([1u8; 32], pk)]
        )
        .is_err()
    );

    let desk_sk = SigningKey::from_bytes(&[0x66u8; 32]);
    let desk_cert = DeviceCert {
        srx_id,
        node_id: desk_sk.verifying_key().to_bytes(),
        device_label: "Desk".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: VAULT_MASK_ALL_V020,
        role: SignerRole::Operational,
        issued_entry_hash: [0u8; 32],
    };
    let dev_key = X25519Key::from_secret_bytes([0x77u8; 32]);
    let env = seal_vault_snapshot(
        srx_id,
        VaultId::Workspace,
        1,
        &desk_cert,
        &desk_sk,
        &[([2u8; 32], dev_key.public_key())],
        b"{}",
    )?;

    let mut bad_ver = env.clone();
    bad_ver.header.envelope_ver = 0;
    assert!(open_vault_snapshot(&bad_ver, &desk_cert, [2u8; 32], &dev_key, 1).is_err());

    let mut empty_stanzas = env;
    empty_stanzas.header.stanzas.clear();
    assert!(open_vault_snapshot(&empty_stanzas, &desk_cert, [2u8; 32], &dev_key, 1).is_err());
    Ok(())
}

#[test]
fn idlog_canonical_parents_genesis_cycle_and_two_phase_revocation() -> Result<(), IdentityError> {
    use srx_collab::verify_id_log_entry;

    let root_sk = SigningKey::from_bytes(&derive_root_ed25519_seed(&[0x15u8; 32]));
    let foreign_root_sk = SigningKey::from_bytes(&derive_root_ed25519_seed(&[0x16u8; 32]));
    let admin_sk = SigningKey::from_bytes(&[0x25u8; 32]);
    let peer_sk = SigningKey::from_bytes(&[0x35u8; 32]);
    let root_pk = root_sk.verifying_key().to_bytes();
    let admin_pk = admin_sk.verifying_key().to_bytes();
    let peer_pk = peer_sk.verifying_key().to_bytes();

    // Zero srx_id in BindIntent rejected.
    let zero_bind = sign_bind_intent([0u8; 32], &admin_sk);
    assert!(verify_bind_intent(&zero_bind).is_err());

    // Genesis with parents rejected at sign time.
    assert!(
        sign_id_log_entry(
            &root_sk,
            vec![[0x11; 32]],
            IdLogKind::Genesis,
            SignerRole::OfflineRoot,
            "{\"v\":1}".to_owned(),
        )
        .is_err()
    );
    // All-zero parent rejected at sign time.
    assert!(
        sign_id_log_entry(
            &root_sk,
            vec![[0u8; 32]],
            IdLogKind::DeviceAdd,
            SignerRole::OfflineRoot,
            "{\"v\":1}".to_owned(),
        )
        .is_err()
    );
    // Empty payload_jcs rejected at sign time.
    assert!(
        sign_id_log_entry(
            &root_sk,
            vec![],
            IdLogKind::Genesis,
            SignerRole::OfflineRoot,
            "   ".to_owned(),
        )
        .is_err()
    );

    let genesis = sign_id_log_entry(
        &root_sk,
        vec![],
        IdLogKind::Genesis,
        SignerRole::OfflineRoot,
        "{\"v\":1}".to_owned(),
    )?;

    // Unsorted parent_hashes rejected at verify time.
    let mut unsorted = sign_id_log_entry(
        &root_sk,
        vec![[0x10; 32], [0x20; 32]],
        IdLogKind::DeviceAdd,
        SignerRole::OfflineRoot,
        "{\"v\":1}".to_owned(),
    )?;
    unsorted.parent_hashes.reverse();
    assert!(verify_id_log_entry(&unsorted).is_err());

    // Multiple distinct Genesis entries rejected as KeyEquivocationDetected.
    let genesis_alt = sign_id_log_entry(
        &root_sk,
        vec![],
        IdLogKind::Genesis,
        SignerRole::OfflineRoot,
        "{\"v\":2}".to_owned(),
    )?;
    assert!(matches!(
        merge_id_log_dag(&[genesis.clone(), genesis_alt]),
        Err(IdentityError::Failure(
            IdentityFailureCode::KeyEquivocationDetected,
            _
        ))
    ));

    // Foreign OfflineRoot signer rejected.
    let foreign_rec = sign_id_log_entry(
        &foreign_root_sk,
        vec![genesis.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: hex_32(&[0xAB; 32]),
            min_envelope_ver: 1,
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), foreign_rec]).is_err());

    // All-zero pk_rec_x25519 rejected.
    let zero_rec = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::RecoveryKeySet,
        SignerRole::OfflineRoot,
        serde_json::to_string(&RecoveryKeySetPayload {
            pk_rec_x25519_hex: hex_32(&[0u8; 32]),
            min_envelope_ver: 1,
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), zero_rec]).is_err());

    // All-zero DeviceRevoke target rejected.
    let zero_rev = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceRevoke,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceRevokePayload {
            node_id_hex: hex_32(&[0u8; 32]),
            reason: None,
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), zero_rev]).is_err());

    // All-zero / weak DeviceAdd node_id rejected.
    let bad_node_add = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&[0u8; 32]),
            device_label: "Zero Key".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::Operational,
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), bad_node_add]).is_err());

    // DeviceAdmin cannot revoke OfflineRoot key.
    let revoke_root = sign_id_log_entry(
        &admin_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceRevoke,
        SignerRole::DeviceAdmin,
        serde_json::to_string(&DeviceRevokePayload {
            node_id_hex: hex_32(&root_pk),
            reason: Some("coup".to_owned()),
        })
        .unwrap_or_default(),
    )?;
    assert!(merge_id_log_dag(&[genesis.clone(), revoke_root]).is_err());

    // Two-phase revocation: revoked DeviceAdmin cannot revoke peer_sk.
    let root_rev_admin = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceRevoke,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceRevokePayload {
            node_id_hex: hex_32(&admin_pk),
            reason: Some("compromised".to_owned()),
        })
        .unwrap_or_default(),
    )?;
    let admin_rev_peer = sign_id_log_entry(
        &admin_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceRevoke,
        SignerRole::DeviceAdmin,
        serde_json::to_string(&DeviceRevokePayload {
            node_id_hex: hex_32(&peer_pk),
            reason: Some("retaliation".to_owned()),
        })
        .unwrap_or_default(),
    )?;
    let add_peer = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&peer_pk),
            device_label: "Peer".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::Operational,
        })
        .unwrap_or_default(),
    )?;
    let merged = merge_id_log_dag(&[genesis, root_rev_admin, admin_rev_peer, add_peer])?;
    assert!(merged.revoked_nodes.contains(&admin_pk));
    assert!(!merged.revoked_nodes.contains(&peer_pk));
    assert!(merged.devices.get(&peer_pk).is_some_and(|d| !d.revoked));
    Ok(())
}

#[test]
fn legacy_shallow_snapshot_enforces_strict_schema_and_text_bounds() {
    let store = LocalCrdtStore::new();

    // Valid legacy snapshot succeeds.
    let valid = serde_json::json!({
        "doc_id": VAULT_DISPLAY_DOC_ID,
        "change_id": "chg-1",
        "entries": { "theme": "aranya-dark" }
    })
    .to_string();
    assert_eq!(
        store.import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, valid.as_bytes()),
        Ok(1)
    );

    // Unknown field rejected.
    let extra = serde_json::json!({
        "doc_id": VAULT_DISPLAY_DOC_ID,
        "change_id": "chg-2",
        "entries": { "theme": "light" },
        "extra": true
    })
    .to_string();
    assert!(
        store
            .import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, extra.as_bytes())
            .is_err()
    );

    // Oversized change_id rejected.
    let big_change = serde_json::json!({
        "doc_id": VAULT_DISPLAY_DOC_ID,
        "change_id": "c".repeat(257),
        "entries": { "k": "v" }
    })
    .to_string();
    assert!(
        store
            .import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, big_change.as_bytes())
            .is_err()
    );

    // Control character in change_id rejected.
    let ctrl_change = serde_json::json!({
        "doc_id": VAULT_DISPLAY_DOC_ID,
        "change_id": "chg\n1",
        "entries": { "k": "v" }
    })
    .to_string();
    assert!(
        store
            .import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, ctrl_change.as_bytes())
            .is_err()
    );

    // Empty and invisible-char entry keys rejected.
    let empty_key = serde_json::json!({
        "doc_id": VAULT_DISPLAY_DOC_ID,
        "change_id": "chg-3",
        "entries": { "   ": "v" }
    })
    .to_string();
    assert!(
        store
            .import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, empty_key.as_bytes())
            .is_err()
    );
    let bidi_key = serde_json::json!({
        "doc_id": VAULT_DISPLAY_DOC_ID,
        "change_id": "chg-4",
        "entries": { "key\u{202E}x": "v" }
    })
    .to_string();
    assert!(
        store
            .import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, bidi_key.as_bytes())
            .is_err()
    );
}

#[cfg(feature = "identity-sync")]
#[test]
fn envelope_binds_writer_node_id_in_aad_and_rejects_zero_or_truncated_inputs()
-> Result<(), IdentityError> {
    use srx_collab::{
        X25519Key, open_vault_snapshot, seal_vault_snapshot, unwrap_dek_for_recipient,
        wrap_dek_for_recipients,
    };

    let srx_id = [0x33u8; 32];
    let dek = [0x44u8; 32];
    let dev_key = X25519Key::from_secret_bytes([0x55u8; 32]);
    let pk = dev_key.public_key();

    // Zero srx_id, vault_epoch, dek, recipient_pk rejected on wrap.
    assert!(
        wrap_dek_for_recipients([0u8; 32], VaultId::Workspace, 1, &dek, &[([1u8; 32], pk)])
            .is_err()
    );
    assert!(
        wrap_dek_for_recipients(srx_id, VaultId::Workspace, 0, &dek, &[([1u8; 32], pk)]).is_err()
    );
    assert!(
        wrap_dek_for_recipients(
            srx_id,
            VaultId::Workspace,
            1,
            &[0u8; 32],
            &[([1u8; 32], pk)]
        )
        .is_err()
    );
    assert!(
        wrap_dek_for_recipients(
            srx_id,
            VaultId::Workspace,
            1,
            &dek,
            &[([1u8; 32], [0u8; 32])]
        )
        .is_err()
    );

    let stanzas = wrap_dek_for_recipients(srx_id, VaultId::Workspace, 1, &dek, &[([1u8; 32], pk)])?;
    let mut dup_stanzas = stanzas.clone();
    dup_stanzas.push(stanzas[0].clone());
    assert!(
        unwrap_dek_for_recipient(
            srx_id,
            VaultId::Workspace,
            1,
            [1u8; 32],
            &dev_key,
            &dup_stanzas
        )
        .is_err()
    );

    let writer_a = SigningKey::from_bytes(&[0x66u8; 32]);
    let writer_b = SigningKey::from_bytes(&[0x67u8; 32]);
    let cert_a = DeviceCert {
        srx_id,
        node_id: writer_a.verifying_key().to_bytes(),
        device_label: "Writer A".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: VAULT_MASK_ALL_V020,
        role: SignerRole::Operational,
        issued_entry_hash: [0u8; 32],
    };
    let cert_b = DeviceCert {
        srx_id,
        node_id: writer_b.verifying_key().to_bytes(),
        device_label: "Writer B".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: VAULT_MASK_ALL_V020,
        role: SignerRole::Operational,
        issued_entry_hash: [0u8; 32],
    };

    let env = seal_vault_snapshot(
        srx_id,
        VaultId::Workspace,
        1,
        &cert_a,
        &writer_a,
        &[([2u8; 32], pk)],
        b"{\"ok\":true}",
    )?;

    // Splicing writer_b's valid signature onto writer_a's ciphertext fails AEAD open
    // because writer_node_id is bound inside vault_payload_aad.
    let mut spliced = env.clone();
    sign_vault_header(&mut spliced.header, &writer_b);
    assert!(matches!(
        open_vault_snapshot(&spliced, &cert_b, [2u8; 32], &dev_key, 1),
        Err(IdentityError::Failure(
            IdentityFailureCode::AeadTagMismatch,
            _
        ))
    ));

    // Truncated ciphertext shorter than 16-byte Poly1305 tag rejected.
    let mut truncated = env.clone();
    truncated.ciphertext.truncate(15);
    assert!(open_vault_snapshot(&truncated, &cert_a, [2u8; 32], &dev_key, 1).is_err());

    // Zero vault_epoch rejected.
    let mut zero_epoch = env;
    zero_epoch.header.vault_epoch = 0;
    assert!(open_vault_snapshot(&zero_epoch, &cert_a, [2u8; 32], &dev_key, 0).is_err());
    Ok(())
}
