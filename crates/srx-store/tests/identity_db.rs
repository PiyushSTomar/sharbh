#![forbid(unsafe_code)]

use srx_kernel::{
    AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, ByteOffset, CampaignId, ChangeId,
    CheckpointCoordinator, CheckpointId, CheckpointPhase, EffectClass, HolisticCheckpoint, Oid,
    OutboxSeq,
};
use srx_proto::{IdLogEntry, IdLogKind, RepoHashAlgo, SignerRole, VaultId};
use srx_store::{
    AuditStore, IDENTITY_V1_USER_VERSION, IdentityRootRow, IdentityStore, KernelStore,
};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir =
        std::env::temp_dir().join(format!("srx-id-store-{tag}-{nanos}-{}", std::process::id()));
    let _ = fs::create_dir_all(&dir);
    dir
}

fn sample_entry(hash_byte: u8) -> IdLogEntry {
    IdLogEntry {
        entry_hash: [hash_byte; 32],
        parent_hashes: Vec::new(),
        kind: IdLogKind::Genesis,
        signer_role: SignerRole::OfflineRoot,
        signer_pk: vec![0xAA; 32],
        payload_jcs: "{\"kind\":\"genesis\"}".to_owned(),
        sig: vec![0xBB; 64],
    }
}

#[test]
fn identity_db_creates_0600_mode_and_enforces_abort_triggers() {
    let dir = temp_dir("triggers");
    let path = dir.join("srx-identity.db");
    let store = IdentityStore::open(&path).unwrap_or_else(|e| panic!("open identity db: {e}"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&path)
            .unwrap_or_else(|e| panic!("stat db: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    let root = IdentityRootRow {
        srx_id: [1u8; 32],
        genesis_pk: vec![2u8; 64],
        pk_rec_x25519: [3u8; 32],
        min_envelope_ver: IDENTITY_V1_USER_VERSION as u16,
        created_ns: 42,
    };
    store
        .init_root(&root)
        .unwrap_or_else(|e| panic!("init root: {e}"));
    store
        .init_root(&root)
        .unwrap_or_else(|e| panic!("idempotent init root: {e}"));

    let mut conflict = root.clone();
    conflict.srx_id = [9u8; 32];
    assert!(store.init_root(&conflict).is_err());

    let entry = sample_entry(0x11);
    store
        .append_id_log(&entry)
        .unwrap_or_else(|e| panic!("append entry: {e}"));
    store
        .append_id_log(&entry)
        .unwrap_or_else(|e| panic!("idempotent append: {e}"));

    let mut conflicting_entry = entry.clone();
    conflicting_entry.payload_jcs = "{\"tampered\":true}".to_owned();
    assert!(store.append_id_log(&conflicting_entry).is_err());

    assert!(
        store
            .raw_exec_for_test("UPDATE id_log_entries SET payload_jcs = '{}'")
            .is_err()
    );
    assert!(
        store
            .raw_exec_for_test("DELETE FROM id_log_entries")
            .is_err()
    );

    let listed = store
        .list_id_log()
        .unwrap_or_else(|e| panic!("list id log: {e}"));
    assert_eq!(listed, vec![entry]);

    drop(store);
    IdentityStore::clear_unlink(&path).unwrap_or_else(|e| panic!("unlink: {e}"));
    assert!(!path.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn identity_db_rejects_symlink_leaf_path() {
    let dir = temp_dir("symlink");
    let real = dir.join("real.db");
    let link = dir.join("srx-identity.db");
    let _ = fs::write(&real, b"");
    std::os::unix::fs::symlink(&real, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
    assert!(IdentityStore::open(&link).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn vault_epochs_reject_rollback_and_isolate_from_kernel_checkpoint() {
    let dir = temp_dir("isolation");
    let id_path = dir.join("srx-identity.db");
    let kernel_path = dir.join("srx-kernel.db");
    let audit_path = dir.join("srx-audit.db");

    let id_store = IdentityStore::open(&id_path).unwrap_or_else(|e| panic!("open id: {e}"));
    let kernel_store =
        KernelStore::open(&kernel_path).unwrap_or_else(|e| panic!("open kernel: {e}"));
    let audit_store = AuditStore::open(&audit_path, BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit: {e}"));

    id_store
        .rotate_vault_epoch(
            VaultId::AppearanceWallboard,
            2,
            1,
            [0x22; 32],
            200,
            &[([0x33; 32], vec![1, 2, 3])],
        )
        .unwrap_or_else(|e| panic!("rotate v0 epoch 2: {e}"));

    assert!(
        id_store
            .rotate_vault_epoch(VaultId::AppearanceWallboard, 2, 1, [0x23; 32], 201, &[])
            .is_err()
    );
    assert!(
        id_store
            .rotate_vault_epoch(VaultId::AppearanceWallboard, 1, 1, [0x24; 32], 202, &[])
            .is_err()
    );
    assert_eq!(
        id_store
            .get_dek_wrap(VaultId::AppearanceWallboard, 2, [0x33; 32])
            .unwrap_or_else(|e| panic!("get dek wrap: {e}")),
        Some(vec![1, 2, 3])
    );

    let entry = AuditOutboxEntry {
        outbox_seq: OutboxSeq(1),
        event_id: Uuid::from_u128(101),
        category: AuditCategory::IdentityEvent,
        actor: "srx-id".to_owned(),
        payload_jcs: "{\"op\":\"vault_rotate\",\"vault_id\":0,\"epoch\":2}".to_owned(),
        created_ns: 200,
    };
    let ev = audit_store
        .append_idempotent(&entry)
        .unwrap_or_else(|e| panic!("append audit: {e}"));
    assert_eq!(ev.category, AuditCategory::IdentityEvent);
    let recent = audit_store
        .recent_events(10, Some(AuditCategory::IdentityEvent))
        .unwrap_or_else(|e| panic!("recent audit: {e}"));
    assert_eq!(recent.len(), 1);

    let ckpt_id = CheckpointId(Uuid::from_u128(9));
    let ckpt = HolisticCheckpoint {
        checkpoint_id: ckpt_id,
        parent_checkpoint_id: None,
        campaign_id: CampaignId(Uuid::from_u128(1)),
        change_id: ChangeId([0x44; 16]),
        worktree_oid: Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [0u8; 32],
        },
        session_log_offset: ByteOffset(0),
        sqlite_snapshot_id: "snap-1".to_owned(),
        db_branch: None,
        effect_class: EffectClass::Reversible,
        phase: CheckpointPhase::Preparing,
        created_ns: 199,
        updated_ns: 199,
    };
    let _ = kernel_store.begin_checkpoint(&ckpt, 199);
    let _ = kernel_store.commit_checkpoint(ckpt_id, 200);
    let _ = kernel_store.revert_to_checkpoint(ckpt_id, "test", 201);
    let _ = kernel_store;

    let still_there = id_store
        .vault_epoch(VaultId::AppearanceWallboard)
        .unwrap_or_else(|e| panic!("read epoch: {e}"))
        .unwrap_or_else(|| panic!("expected epoch row"));
    assert_eq!(still_there.current_epoch, 2);

    let _ = fs::remove_dir_all(&dir);
}
