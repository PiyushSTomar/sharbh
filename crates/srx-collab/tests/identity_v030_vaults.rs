#![forbid(unsafe_code)]

use ed25519_dalek::{Signer, SigningKey};
use srx_collab::{
    IdentityError, build_recovery_rotation_entry, canonical_approval_receipt_digest,
    compute_history_chunk_hash, merge_id_log_dag, sign_id_log_entry, sign_vault_purge_chunk,
    validate_and_scrub_history_chunk, validate_byok_secret_entry, verify_policy_vault_apply,
    verify_secrets_jit_unwrap, verify_vault_purge_chunk,
};
use srx_proto::{
    ApprovalDecision, ApprovalReceipt, ByokSecretEntry, ByokSecretKind, ContentDigest,
    DeviceAttestationTier, DeviceCert, HardwareSig, HistoryMemoryChunk, IdLogKind,
    IdentityFailureCode, MemoryFactQuarantineState, PolicyVaultApplyReq, SecretsVaultUnwrapPolicy,
    SessionId, Sha256Digest, SignerRole, SurfaceKind, VAULT_MASK_ALL_V030, VAULT_MASK_DISPLAY,
};
use std::collections::BTreeSet;

fn hex_32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn signed_receipt(
    approver_sk: &SigningKey,
    policy_digest: [u8; 32],
    decision: ApprovalDecision,
    expires_ns: i64,
) -> ApprovalReceipt {
    let mut receipt = ApprovalReceipt {
        receipt_id: [1u8; 16],
        host_node_id: approver_sk.verifying_key().to_bytes(),
        device_id: [2u8; 16],
        session_id: SessionId([3u8; 16]),
        request_id: [4u8; 16],
        challenge_nonce: [5u8; 32],
        card_display_digest: Sha256Digest([6u8; 32]),
        action_digest: ContentDigest(policy_digest),
        decision,
        expires_ns,
        signature: HardwareSig::Ed25519([0u8; 64]),
    };
    let digest = canonical_approval_receipt_digest(&receipt);
    let sig = approver_sk.sign(&digest).to_bytes();
    receipt.signature = HardwareSig::Ed25519(sig);
    receipt
}

#[test]
fn vault2_policy_apply_requires_valid_ed25519_approval_receipt() {
    let sk = SigningKey::from_bytes(&[0x11u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let policy_digest = [0xAAu8; 32];

    // Missing receipt denied.
    let missing = PolicyVaultApplyReq {
        vault_epoch: 1,
        policy_digest_hex: hex_32(&policy_digest),
        approval_receipt: None,
    };
    assert!(matches!(
        verify_policy_vault_apply(&missing, &policy_digest, &pk, 100),
        Err(IdentityError::Failure(
            IdentityFailureCode::ApprovalReceiptRequired,
            _
        ))
    ));

    // Expired receipt denied.
    let expired = PolicyVaultApplyReq {
        vault_epoch: 1,
        policy_digest_hex: hex_32(&policy_digest),
        approval_receipt: Some(signed_receipt(
            &sk,
            policy_digest,
            ApprovalDecision::ApproveOnce,
            99,
        )),
    };
    assert!(matches!(
        verify_policy_vault_apply(&expired, &policy_digest, &pk, 100),
        Err(IdentityError::Failure(
            IdentityFailureCode::ApprovalReceiptRequired,
            _
        ))
    ));

    // Deny decision denied.
    let denied_decision = PolicyVaultApplyReq {
        vault_epoch: 1,
        policy_digest_hex: hex_32(&policy_digest),
        approval_receipt: Some(signed_receipt(
            &sk,
            policy_digest,
            ApprovalDecision::Deny,
            500,
        )),
    };
    assert!(verify_policy_vault_apply(&denied_decision, &policy_digest, &pk, 100).is_err());

    // Wrong digest denied.
    let wrong_digest = PolicyVaultApplyReq {
        vault_epoch: 1,
        policy_digest_hex: hex_32(&policy_digest),
        approval_receipt: Some(signed_receipt(
            &sk,
            [0xBBu8; 32],
            ApprovalDecision::ApproveOnce,
            500,
        )),
    };
    assert!(verify_policy_vault_apply(&wrong_digest, &policy_digest, &pk, 100).is_err());

    // Valid receipt accepted.
    let valid = PolicyVaultApplyReq {
        vault_epoch: 1,
        policy_digest_hex: hex_32(&policy_digest),
        approval_receipt: Some(signed_receipt(
            &sk,
            policy_digest,
            ApprovalDecision::ApproveOnce,
            500,
        )),
    };
    assert!(verify_policy_vault_apply(&valid, &policy_digest, &pk, 100).is_ok());

    // Wrong approver key rejected.
    let other_pk = SigningKey::from_bytes(&[0x22u8; 32])
        .verifying_key()
        .to_bytes();
    assert!(verify_policy_vault_apply(&valid, &policy_digest, &other_pk, 100).is_err());
}

#[test]
fn vault3_byok_validation_jit_policy_and_recovery_rotation_checklist()
-> Result<(), Box<dyn std::error::Error>> {
    let ok_entry = ByokSecretEntry {
        provider: "openai".to_owned(),
        key_label: "work-api-key".to_owned(),
        kind: ByokSecretKind::StaticApiKey,
        secret_utf8: "sk-proj-synthetic-static-key-value".to_owned(),
    };
    validate_byok_secret_entry(&ok_entry)?;

    let bad_oauth = ByokSecretEntry {
        secret_utf8: "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.bad".to_owned(),
        ..ok_entry.clone()
    };
    assert!(validate_byok_secret_entry(&bad_oauth).is_err());

    let bad_cookie = ByokSecretEntry {
        secret_utf8: "Cookie: session=abc".to_owned(),
        ..ok_entry
    };
    assert!(validate_byok_secret_entry(&bad_cookie).is_err());

    // Software-only tier rejected with AttestationRequired.
    assert!(matches!(
        verify_secrets_jit_unwrap(&SecretsVaultUnwrapPolicy {
            attestation_tier: DeviceAttestationTier::SoftwareLocal,
            lease_ttl_secs: 60,
            disk_persist: false,
        }),
        Err(IdentityError::Failure(
            IdentityFailureCode::AttestationRequired,
            _
        ))
    ));
    // Excessive TTL and disk_persist rejected.
    assert!(
        verify_secrets_jit_unwrap(&SecretsVaultUnwrapPolicy {
            attestation_tier: DeviceAttestationTier::OsKeychainBiometric,
            lease_ttl_secs: 301,
            disk_persist: false,
        })
        .is_err()
    );
    assert!(
        verify_secrets_jit_unwrap(&SecretsVaultUnwrapPolicy {
            attestation_tier: DeviceAttestationTier::HardwareEnclaveStrongBox,
            lease_ttl_secs: 60,
            disk_persist: true,
        })
        .is_err()
    );
    verify_secrets_jit_unwrap(&SecretsVaultUnwrapPolicy {
        attestation_tier: DeviceAttestationTier::OsKeychainBiometric,
        lease_ttl_secs: 300,
        disk_persist: false,
    })?;

    // RecoveryKeySet rotation signs valid IdLog entry and merges cleanly.
    let root_sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let genesis = sign_id_log_entry(
        &root_sk,
        Vec::new(),
        IdLogKind::Genesis,
        SignerRole::OfflineRoot,
        "{\"v\":1}".to_owned(),
    )?;
    let (rot_entry, checklist) = build_recovery_rotation_entry(
        &root_sk,
        vec![genesis.entry_hash],
        [0x77u8; 32],
        2,
        &[
            "openai".to_owned(),
            "anthropic".to_owned(),
            "openai".to_owned(),
        ],
    )?;
    assert_eq!(checklist.len(), 2);
    assert!(checklist[0].contains("anthropic"));
    assert!(checklist[1].contains("openai"));

    let merged = merge_id_log_dag(&[genesis, rot_entry])?;
    assert_eq!(merged.recovery_key_hex, Some(hex_32(&[0x77u8; 32])));
    assert_eq!(merged.min_envelope_ver, 2);
    Ok(())
}

#[test]
fn vault4_merkle_quarantine_scrub_and_purge_tombstones() -> Result<(), Box<dyn std::error::Error>> {
    let clean_text = "User prefers Rust Edition 2024 and concise tests.";
    let h = compute_history_chunk_hash(None, clean_text);
    let chunk = HistoryMemoryChunk {
        chunk_hash: h,
        merkle_parent: None,
        scrubbed_utf8: clean_text.to_owned(),
        quarantine: MemoryFactQuarantineState::Quarantined,
    };
    let empty = BTreeSet::new();
    validate_and_scrub_history_chunk(&chunk, &empty, true)?;

    // Tampered hash rejected.
    let mut tampered = chunk.clone();
    tampered.chunk_hash[0] ^= 0xFF;
    assert!(validate_and_scrub_history_chunk(&tampered, &empty, true).is_err());

    // Remote PromotedLocal rejected.
    let mut promoted = chunk.clone();
    promoted.quarantine = MemoryFactQuarantineState::PromotedLocal;
    assert!(validate_and_scrub_history_chunk(&promoted, &empty, true).is_err());
    validate_and_scrub_history_chunk(&promoted, &empty, false)?;

    // Plaintext secret rejected with SecretLeakBlocked.
    let leaky_text = "backup key SRX-RK1-MFRGGZDFMZTWQ2LKNNWG23TPOBYXE43UOV3HO6DZPI";
    let leaky_chunk = HistoryMemoryChunk {
        chunk_hash: compute_history_chunk_hash(Some(h), leaky_text),
        merkle_parent: Some(h),
        scrubbed_utf8: leaky_text.to_owned(),
        quarantine: MemoryFactQuarantineState::Quarantined,
    };
    assert!(matches!(
        validate_and_scrub_history_chunk(&leaky_chunk, &empty, true),
        Err(IdentityError::Failure(
            IdentityFailureCode::SecretLeakBlocked,
            _
        ))
    ));

    // Signed VaultPurgeChunk blocks chunk resurrection and rejects TvKiosk signers.
    let desk_sk = SigningKey::from_bytes(&[0x44u8; 32]);
    let desk_cert = DeviceCert {
        srx_id: [0x55u8; 32],
        node_id: desk_sk.verifying_key().to_bytes(),
        device_label: "Desk".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: VAULT_MASK_ALL_V030,
        role: SignerRole::Operational,
        issued_entry_hash: [1u8; 32],
    };
    let purge = sign_vault_purge_chunk([0x55u8; 32], 1, h, 999, &desk_cert, &desk_sk)?;
    verify_vault_purge_chunk(&purge, &desk_cert)?;

    let mut purged = BTreeSet::new();
    purged.insert(purge.chunk_hash);
    assert!(matches!(
        validate_and_scrub_history_chunk(&chunk, &purged, true),
        Err(IdentityError::Failure(
            IdentityFailureCode::PurgedChunkRejected,
            _
        ))
    ));

    let tv_sk = SigningKey::from_bytes(&[0x66u8; 32]);
    let tv_cert = DeviceCert {
        srx_id: [0x55u8; 32],
        node_id: tv_sk.verifying_key().to_bytes(),
        device_label: "TV".to_owned(),
        surface_kind: SurfaceKind::TvKiosk,
        vault_mask: VAULT_MASK_DISPLAY,
        role: SignerRole::Operational,
        issued_entry_hash: [2u8; 32],
    };
    assert!(matches!(
        sign_vault_purge_chunk([0x55u8; 32], 1, h, 999, &tv_cert, &tv_sk),
        Err(IdentityError::Failure(
            IdentityFailureCode::TvWriteRejected,
            _
        ))
    ));
    Ok(())
}

#[cfg(feature = "vault-history-scrub")]
#[test]
fn vault4_streaming_scrubber_catches_url_encoded_secret() {
    let encoded = "note: api_key%3Dsk-1234567890abcdefghijklmnop";
    let chunk = HistoryMemoryChunk {
        chunk_hash: compute_history_chunk_hash(None, encoded),
        merkle_parent: None,
        scrubbed_utf8: encoded.to_owned(),
        quarantine: MemoryFactQuarantineState::Quarantined,
    };
    assert!(matches!(
        validate_and_scrub_history_chunk(&chunk, &BTreeSet::new(), true),
        Err(IdentityError::Failure(
            IdentityFailureCode::SecretLeakBlocked,
            _
        ))
    ));
}

#[cfg(feature = "identity-sync")]
#[test]
fn vault3_old_recovery_key_cannot_decrypt_post_rotation_epoch()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_collab::{derive_recovery_x25519_keypair, open_vault_snapshot, seal_vault_snapshot};
    use srx_proto::VaultId;

    let writer_sk = SigningKey::from_bytes(&[0x11u8; 32]);
    let writer_x = srx_collab::X25519Key::from_secret_bytes([0x12u8; 32]);
    let writer_id = writer_sk.verifying_key().to_bytes();
    let writer_cert = DeviceCert {
        srx_id: [0x99u8; 32],
        node_id: writer_id,
        device_label: "Admin".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: VAULT_MASK_ALL_V030,
        role: SignerRole::DeviceAdmin,
        issued_entry_hash: [1u8; 32],
    };
    let old_rec = derive_recovery_x25519_keypair(&[0xA1u8; 32]);
    let new_rec = derive_recovery_x25519_keypair(&[0xB2u8; 32]);
    let rec_id = [0xFEu8; 32];

    let env_e2 = seal_vault_snapshot(
        [0x99u8; 32],
        VaultId::Secrets,
        2,
        &writer_cert,
        &writer_sk,
        &[
            (writer_id, writer_x.public_key()),
            (rec_id, new_rec.public_key()),
        ],
        b"{\"provider\":\"openai\"}",
    )?;
    assert!(open_vault_snapshot(&env_e2, &writer_cert, rec_id, &old_rec, 2).is_err());
    let plain = open_vault_snapshot(&env_e2, &writer_cert, rec_id, &new_rec, 2)?;
    assert_eq!(plain, b"{\"provider\":\"openai\"}");
    Ok(())
}
