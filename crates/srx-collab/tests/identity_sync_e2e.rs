#![forbid(unsafe_code)]
#![cfg(feature = "identity-sync")]

use ed25519_dalek::SigningKey;
use srx_collab::{
    CrdtOp, DeviceAddPayload, DeviceRevokePayload, LocalCrdtStore, VAULT_DISPLAY_DOC_ID,
    VAULT_WORKSPACE_DOC_ID, VaultCipherEnvelope, X25519Key, decode_recovery_kit,
    derive_recovery_x25519_keypair, derive_root_ed25519_seed, derive_srx_id, encode_recovery_kit,
    merge_id_log_dag, open_vault_snapshot, seal_vault_snapshot, sign_id_log_entry,
    sign_vault_header, verify_vault_writer_sig,
};
use srx_proto::{
    DeviceCert, IdLogKind, IdentityFailureCode, MAX_PUSH_BOX_BYTES, SignerRole, SurfaceKind,
    VAULT_MASK_ALL_V020, VAULT_MASK_DISPLAY, VaultEpochHeader, VaultId,
};
use srx_relay::push::{
    BlindMailbox, BlindMailboxEnvelope, MAILBOX_PAD_LARGE_BYTES, MAILBOX_PAD_SMALL_BYTES,
    seal_identity_sync_push_box, unpad_mailbox_ciphertext, verify_push_box_envelope,
};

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
fn multi_host_two_vault_blind_mailbox_sync_revocation_and_recovery()
-> Result<(), Box<dyn std::error::Error>> {
    // 1. Setup: Root + Recovery Kit + Host A (Desktop Admin), Host B (Laptop), Host C (TvKiosk), Host D (New Desk).
    let master_seed = [0x91u8; 32];
    let recovery_kit = encode_recovery_kit(&master_seed);
    let root_seed = derive_root_ed25519_seed(&master_seed);
    let root_sk = SigningKey::from_bytes(&root_seed);
    let srx_id = derive_srx_id(&root_sk.verifying_key().to_bytes());
    let rec_key = derive_recovery_x25519_keypair(&master_seed);
    let rec_id = [0xFEu8; 32];

    let desk_a_sk = SigningKey::from_bytes(&[0x11u8; 32]);
    let desk_a_x = X25519Key::from_secret_bytes([0x12u8; 32]);
    let desk_a_id = desk_a_sk.verifying_key().to_bytes();

    let laptop_b_sk = SigningKey::from_bytes(&[0x21u8; 32]);
    let laptop_b_x = X25519Key::from_secret_bytes([0x22u8; 32]);
    let laptop_b_id = laptop_b_sk.verifying_key().to_bytes();

    let tv_c_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let tv_c_x = X25519Key::from_secret_bytes([0x32u8; 32]);
    let tv_c_id = tv_c_sk.verifying_key().to_bytes();

    let desk_d_sk = SigningKey::from_bytes(&[0x41u8; 32]);
    let desk_d_x = X25519Key::from_secret_bytes([0x42u8; 32]);
    let desk_d_id = desk_d_sk.verifying_key().to_bytes();

    let genesis = sign_id_log_entry(
        &root_sk,
        vec![],
        IdLogKind::Genesis,
        SignerRole::OfflineRoot,
        "{\"v\":1}".to_owned(),
    )?;
    let add_a = sign_id_log_entry(
        &root_sk,
        vec![genesis.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&desk_a_id),
            device_label: "Host A Desktop".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::DeviceAdmin,
        })?,
    )?;
    let add_b = sign_id_log_entry(
        &desk_a_sk,
        vec![add_a.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::DeviceAdmin,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&laptop_b_id),
            device_label: "Host B Laptop".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::Operational,
        })?,
    )?;
    let add_c = sign_id_log_entry(
        &desk_a_sk,
        vec![add_b.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::DeviceAdmin,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&tv_c_id),
            device_label: "Host C Lobby TV".to_owned(),
            surface_kind: SurfaceKind::TvKiosk,
            vault_mask: VAULT_MASK_DISPLAY,
            role: SignerRole::Operational,
        })?,
    )?;

    let initial_log = [genesis.clone(), add_a.clone(), add_b.clone(), add_c.clone()];
    let merged_initial = merge_id_log_dag(&initial_log)?;
    assert_eq!(merged_initial.devices.len(), 3);
    assert!(merged_initial.revoked_nodes.is_empty());

    let desk_a_cert = DeviceCert {
        srx_id,
        node_id: desk_a_id,
        device_label: "Host A Desktop".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: VAULT_MASK_ALL_V020,
        role: SignerRole::DeviceAdmin,
        issued_entry_hash: add_a.entry_hash,
    };
    let tv_c_cert = DeviceCert {
        srx_id,
        node_id: tv_c_id,
        device_label: "Host C Lobby TV".to_owned(),
        surface_kind: SurfaceKind::TvKiosk,
        vault_mask: VAULT_MASK_DISPLAY,
        role: SignerRole::Operational,
        issued_entry_hash: add_c.entry_hash,
    };

    // 2. Host A writes Vault 0 (Display) & Vault 1 (Workspace), seals, pads, and deposits in BlindMailbox.
    let store_a = LocalCrdtStore::new();
    store_a.apply_op(
        VAULT_DISPLAY_DOC_ID,
        CrdtOp {
            op_id: [1u8; 32],
            lamport: 1,
            peer_id: desk_a_id,
            key: "theme".to_owned(),
            value: Some("aranya-dark".to_owned()),
            inverse_of: None,
            deleted: false,
        },
    )?;
    store_a.apply_op(
        VAULT_WORKSPACE_DOC_ID,
        CrdtOp {
            op_id: [2u8; 32],
            lamport: 1,
            peer_id: desk_a_id,
            key: "pinned_repo".to_owned(),
            value: Some("sharbh".to_owned()),
            inverse_of: None,
            deleted: false,
        },
    )?;
    let frame_v0_e1 = store_a.export_shallow_snapshot_frame(VAULT_DISPLAY_DOC_ID)?;
    let frame_v1_e1 = store_a.export_shallow_snapshot_frame(VAULT_WORKSPACE_DOC_ID)?;

    let v0_recipients_e1 = [
        (desk_a_id, desk_a_x.public_key()),
        (laptop_b_id, laptop_b_x.public_key()),
        (tv_c_id, tv_c_x.public_key()),
        (rec_id, rec_key.public_key()),
    ];
    let v1_recipients_e1 = [
        (desk_a_id, desk_a_x.public_key()),
        (laptop_b_id, laptop_b_x.public_key()),
        (rec_id, rec_key.public_key()),
    ];
    let env_v0_e1 = seal_vault_snapshot(
        srx_id,
        VaultId::AppearanceWallboard,
        1,
        &desk_a_cert,
        &desk_a_sk,
        &v0_recipients_e1,
        &frame_v0_e1,
    )?;
    let env_v1_e1 = seal_vault_snapshot(
        srx_id,
        VaultId::Workspace,
        1,
        &desk_a_cert,
        &desk_a_sk,
        &v1_recipients_e1,
        &frame_v1_e1,
    )?;

    let bytes_v0_e1 = serde_json::to_vec(&env_v0_e1)?;
    let bytes_v1_e1 = serde_json::to_vec(&env_v1_e1)?;

    let mut mailbox = BlindMailbox::new();
    let v0_box_id = [0xA0u8; 32];
    let v1_box_id = [0xA1u8; 32];
    let mb_v0_e1 =
        BlindMailboxEnvelope::new_padded([1u8; 16], v0_box_id, desk_a_id, 10_000, &bytes_v0_e1)?;
    let mb_v1_e1 =
        BlindMailboxEnvelope::new_padded([2u8; 16], v1_box_id, desk_a_id, 10_000, &bytes_v1_e1)?;
    assert!(matches!(
        mb_v0_e1.mls_ciphertext.len(),
        MAILBOX_PAD_SMALL_BYTES | MAILBOX_PAD_LARGE_BYTES
    ));
    assert!(matches!(
        mb_v1_e1.mls_ciphertext.len(),
        MAILBOX_PAD_SMALL_BYTES | MAILBOX_PAD_LARGE_BYTES
    ));
    mailbox.deposit(mb_v0_e1, 100)?;
    mailbox.deposit(mb_v1_e1, 100)?;

    // Zero-metadata wakeup push box hides vault names and epochs.
    let push_box = seal_identity_sync_push_box(
        [0x11u8; 16],
        [0x22u8; 16],
        &desk_a_sk,
        &laptop_b_x.public_key(),
        10_000,
        b"opaque-ptr:srx:vault:workspace:v1:epoch=1",
    )?;
    verify_push_box_envelope(&push_box, 200)?;
    assert!(postcard::to_allocvec(&push_box)?.len() <= MAX_PUSH_BOX_BYTES);
    assert!(!push_box.ciphertext.windows(9).any(|w| w == b"workspace"));
    assert!(!push_box.ciphertext.windows(5).any(|w| w == b"epoch"));

    // Host B (Laptop) drains, unpads, verifies writer sig, opens both vaults, and converges.
    let drained_v0 = mailbox.fetch_and_drain(v0_box_id, 200);
    let drained_v1 = mailbox.fetch_and_drain(v1_box_id, 200);
    assert_eq!(drained_v0.len(), 1);
    assert_eq!(drained_v1.len(), 1);

    let rx_v0_e1: VaultCipherEnvelope =
        serde_json::from_slice(&unpad_mailbox_ciphertext(&drained_v0[0].mls_ciphertext)?)?;
    let rx_v1_e1: VaultCipherEnvelope =
        serde_json::from_slice(&unpad_mailbox_ciphertext(&drained_v1[0].mls_ciphertext)?)?;
    verify_vault_writer_sig(&rx_v0_e1.header, &desk_a_cert)?;
    verify_vault_writer_sig(&rx_v1_e1.header, &desk_a_cert)?;

    let store_b = LocalCrdtStore::new();
    let plain_b_v0 = open_vault_snapshot(&rx_v0_e1, &desk_a_cert, laptop_b_id, &laptop_b_x, 1)?;
    let plain_b_v1 = open_vault_snapshot(&rx_v1_e1, &desk_a_cert, laptop_b_id, &laptop_b_x, 1)?;
    store_b.import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, &plain_b_v0)?;
    store_b.import_shallow_snapshot(VAULT_WORKSPACE_DOC_ID, &plain_b_v1)?;
    assert_eq!(
        store_b.snapshot_map(VAULT_DISPLAY_DOC_ID)?,
        store_a.snapshot_map(VAULT_DISPLAY_DOC_ID)?
    );
    assert_eq!(
        store_b.snapshot_map(VAULT_WORKSPACE_DOC_ID)?,
        store_a.snapshot_map(VAULT_WORKSPACE_DOC_ID)?
    );

    // Host C (TvKiosk) reads Vault 0, fails Vault 1, and cannot sign vault updates.
    let store_c = LocalCrdtStore::new();
    let plain_c_v0 = open_vault_snapshot(&rx_v0_e1, &desk_a_cert, tv_c_id, &tv_c_x, 1)?;
    store_c.import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, &plain_c_v0)?;
    assert_eq!(
        store_c.snapshot_map(VAULT_DISPLAY_DOC_ID)?,
        store_a.snapshot_map(VAULT_DISPLAY_DOC_ID)?
    );
    assert!(open_vault_snapshot(&rx_v1_e1, &desk_a_cert, tv_c_id, &tv_c_x, 1).is_err());

    let mut tv_forged_hdr = VaultEpochHeader {
        srx_id,
        vault_id: VaultId::AppearanceWallboard,
        vault_epoch: 1,
        envelope_ver: 1,
        writer_node_id: [0u8; 32],
        writer_sig: [0u8; 64],
        stanzas: Vec::new(),
    };
    sign_vault_header(&mut tv_forged_hdr, &tv_c_sk);
    assert_eq!(
        verify_vault_writer_sig(&tv_forged_hdr, &tv_c_cert)
            .err()
            .and_then(|e| e.failure_code()),
        Some(IdentityFailureCode::TvWriteRejected)
    );

    // 3. Concurrent offline DAG fork: add Host D and revoke Host B from the same parent.
    let add_d = sign_id_log_entry(
        &desk_a_sk,
        vec![add_c.entry_hash],
        IdLogKind::DeviceAdd,
        SignerRole::DeviceAdmin,
        serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&desk_d_id),
            device_label: "Host D Workstation".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::Operational,
        })?,
    )?;
    let revoke_b = sign_id_log_entry(
        &root_sk,
        vec![add_c.entry_hash],
        IdLogKind::DeviceRevoke,
        SignerRole::OfflineRoot,
        serde_json::to_string(&DeviceRevokePayload {
            node_id_hex: hex_32(&laptop_b_id),
            reason: Some("lost in transit".to_owned()),
        })?,
    )?;

    let forward = [
        genesis.clone(),
        add_a.clone(),
        add_b.clone(),
        add_c.clone(),
        add_d.clone(),
        revoke_b.clone(),
    ];
    let reverse = [revoke_b, add_d, add_c, add_b, add_a, genesis];
    let merged_fwd = merge_id_log_dag(&forward)?;
    let merged_rev = merge_id_log_dag(&reverse)?;
    assert_eq!(merged_fwd.head_hashes, merged_rev.head_hashes);
    assert!(merged_fwd.devices.contains_key(&desk_d_id));
    assert!(merged_fwd.revoked_nodes.contains(&laptop_b_id));

    // Rotate Vault 0 and Vault 1 to epoch 2, excluding revoked Host B.
    store_a.apply_op(
        VAULT_DISPLAY_DOC_ID,
        CrdtOp {
            op_id: [3u8; 32],
            lamport: 2,
            peer_id: desk_a_id,
            key: "theme".to_owned(),
            value: Some("yantra-light".to_owned()),
            inverse_of: None,
            deleted: false,
        },
    )?;
    store_a.apply_op(
        VAULT_WORKSPACE_DOC_ID,
        CrdtOp {
            op_id: [4u8; 32],
            lamport: 2,
            peer_id: desk_a_id,
            key: "pinned_repo".to_owned(),
            value: Some("prangri".to_owned()),
            inverse_of: None,
            deleted: false,
        },
    )?;
    let frame_v0_e2 = store_a.export_shallow_snapshot_frame(VAULT_DISPLAY_DOC_ID)?;
    let frame_v1_e2 = store_a.export_shallow_snapshot_frame(VAULT_WORKSPACE_DOC_ID)?;

    let env_v0_e2 = seal_vault_snapshot(
        srx_id,
        VaultId::AppearanceWallboard,
        2,
        &desk_a_cert,
        &desk_a_sk,
        &[
            (desk_a_id, desk_a_x.public_key()),
            (tv_c_id, tv_c_x.public_key()),
            (desk_d_id, desk_d_x.public_key()),
            (rec_id, rec_key.public_key()),
        ],
        &frame_v0_e2,
    )?;
    let env_v1_e2 = seal_vault_snapshot(
        srx_id,
        VaultId::Workspace,
        2,
        &desk_a_cert,
        &desk_a_sk,
        &[
            (desk_a_id, desk_a_x.public_key()),
            (desk_d_id, desk_d_x.public_key()),
            (rec_id, rec_key.public_key()),
        ],
        &frame_v1_e2,
    )?;

    mailbox.deposit(
        BlindMailboxEnvelope::new_padded(
            [3u8; 16],
            v0_box_id,
            desk_a_id,
            10_000,
            &serde_json::to_vec(&env_v0_e2)?,
        )?,
        300,
    )?;
    mailbox.deposit(
        BlindMailboxEnvelope::new_padded(
            [4u8; 16],
            v1_box_id,
            desk_a_id,
            10_000,
            &serde_json::to_vec(&env_v1_e2)?,
        )?,
        300,
    )?;

    let drained_v0_e2 = mailbox.fetch_and_drain(v0_box_id, 400);
    let drained_v1_e2 = mailbox.fetch_and_drain(v1_box_id, 400);
    let rx_v0_e2: VaultCipherEnvelope =
        serde_json::from_slice(&unpad_mailbox_ciphertext(&drained_v0_e2[0].mls_ciphertext)?)?;
    let rx_v1_e2: VaultCipherEnvelope =
        serde_json::from_slice(&unpad_mailbox_ciphertext(&drained_v1_e2[0].mls_ciphertext)?)?;

    // Revoked Host B fails epoch 2; Host D and Host C (Vault 0) succeed.
    assert!(open_vault_snapshot(&rx_v0_e2, &desk_a_cert, laptop_b_id, &laptop_b_x, 2).is_err());
    assert!(open_vault_snapshot(&rx_v1_e2, &desk_a_cert, laptop_b_id, &laptop_b_x, 2).is_err());
    let plain_d_v1 = open_vault_snapshot(&rx_v1_e2, &desk_a_cert, desk_d_id, &desk_d_x, 2)?;
    let store_d = LocalCrdtStore::new();
    store_d.import_shallow_snapshot(VAULT_WORKSPACE_DOC_ID, &plain_d_v1)?;
    assert_eq!(
        store_d.snapshot_map(VAULT_WORKSPACE_DOC_ID)?,
        store_a.snapshot_map(VAULT_WORKSPACE_DOC_ID)?
    );
    let plain_c_v0_e2 = open_vault_snapshot(&rx_v0_e2, &desk_a_cert, tv_c_id, &tv_c_x, 2)?;
    let store_c_e2 = LocalCrdtStore::new();
    store_c_e2.import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, &plain_c_v0_e2)?;
    assert_eq!(
        store_c_e2.snapshot_map(VAULT_DISPLAY_DOC_ID)?,
        store_a.snapshot_map(VAULT_DISPLAY_DOC_ID)?
    );

    // 4. Total-loss Recovery Host E restores identical SrxId and both epoch 2 vaults via SRX-RK1-.
    let rec_seed = decode_recovery_kit(&recovery_kit)?;
    let rec_root_sk = SigningKey::from_bytes(&derive_root_ed25519_seed(&rec_seed));
    assert_eq!(
        derive_srx_id(&rec_root_sk.verifying_key().to_bytes()),
        srx_id
    );
    let rec_x_e = derive_recovery_x25519_keypair(&rec_seed);
    let store_e = LocalCrdtStore::new();
    let plain_e_v0 = open_vault_snapshot(&rx_v0_e2, &desk_a_cert, rec_id, &rec_x_e, 2)?;
    let plain_e_v1 = open_vault_snapshot(&rx_v1_e2, &desk_a_cert, rec_id, &rec_x_e, 2)?;
    store_e.import_shallow_snapshot(VAULT_DISPLAY_DOC_ID, &plain_e_v0)?;
    store_e.import_shallow_snapshot(VAULT_WORKSPACE_DOC_ID, &plain_e_v1)?;
    assert_eq!(
        store_e.snapshot_map(VAULT_DISPLAY_DOC_ID)?,
        store_a.snapshot_map(VAULT_DISPLAY_DOC_ID)?
    );
    assert_eq!(
        store_e.snapshot_map(VAULT_WORKSPACE_DOC_ID)?,
        store_a.snapshot_map(VAULT_WORKSPACE_DOC_ID)?
    );
    Ok(())
}
