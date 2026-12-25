#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `ADR-0017` `v5 -> v6` air-gap replay/quarantine ledger,
//! `ABORT` triggers, `AuditCategory::OfflineTransfer`, and `AirgapExportReceipt::validate_timing`.

use rusqlite::Connection;
use srx_kernel::{AuditCategory, BreakerConfig, CheckpointCoordinator, OutboxRelay};
use srx_proto::AirgapExportReceipt;
use srx_store::{
    AuditStore, ConsumedReceiptRecord, KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL,
    KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL, KERNEL_V3_DDL, KERNEL_V4_DDL, KERNEL_V5_DDL,
    KERNEL_V5_USER_VERSION, KERNEL_V11_TABLE_COUNT, KERNEL_V11_USER_VERSION, KernelStore,
    MIGRATION_BACKUP_HOLD_NS, QuarantineImportRecord, STAGING_ORPHAN_TTL_NS, SqliteOutboxRelay,
    migration_backup_path, migration_backup_path_for,
};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir =
        std::env::temp_dir().join(format!("srx-store-v6-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn seed_v5_db(db_path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(&format!(
        "{KERNEL_V1_DDL}\n{KERNEL_V2_DDL}\n{KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL}\n{KERNEL_V3_DDL}\n{KERNEL_V4_DDL}\n{KERNEL_V5_DDL}\nPRAGMA user_version = {KERNEL_V5_USER_VERSION};"
    ))?;
    conn.execute(
        "INSERT INTO schema_meta (key, value) VALUES ('v5_marker', 'keep-v5')",
        [],
    )?;
    Ok(())
}

#[test]
fn v5_to_v6_migration_backup_and_rollback() -> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("migration")?;
    let db_path = dir.join("srx-kernel.db");
    let bak_path = migration_backup_path(&db_path);
    assert_eq!(
        bak_path,
        migration_backup_path_for(&db_path, KERNEL_V11_USER_VERSION)
    );
    seed_v5_db(&db_path)?;

    let t0 = 9_000_000_000_000i64;
    let store = KernelStore::open_at(&db_path, t0)?;
    assert_eq!(store.user_version()?, KERNEL_SCHEMA_VERSION);
    assert_eq!(store.user_version()?, KERNEL_V11_USER_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V11_TABLE_COUNT);
    assert!(bak_path.is_file());
    assert!(!store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS - 1)?);
    assert!(store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS)?);
    assert!(!bak_path.exists());

    // Conflicting table forces rollback to intact v5 backup.
    let bad_db = dir.join("srx-kernel-bad.db");
    seed_v5_db(&bad_db)?;
    {
        let conn = Connection::open(&bad_db)?;
        conn.execute_batch("CREATE TABLE consumed_receipts (bad INTEGER) STRICT;")?;
    }
    assert!(KernelStore::open_at(&bad_db, t0).is_err());
    let conn = Connection::open(&bad_db)?;
    let ver: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    assert_eq!(ver, KERNEL_V5_USER_VERSION);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn consumed_receipts_replay_and_abort_triggers_plus_quarantine_crud()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("crud")?;
    let db_path = dir.join("srx-kernel.db");
    let audit_path = dir.join("srx-audit.db");
    let kernel = KernelStore::open(&db_path)?;
    let audit = AuditStore::open(&audit_path, BreakerConfig::default())?;
    assert_eq!(audit.table_count()?, 7);
    assert_eq!(audit.trigger_count()?, 14);

    let commitment = "ab".repeat(48);
    let rec = ConsumedReceiptRecord {
        receipt_id: "rcpt-001".to_owned(),
        manifest_commitment_hex: commitment.clone(),
        issuer_key_id: "org-mdm-key-1".to_owned(),
        consumed_unix_ns: 1_000,
    };
    assert!(!kernel.is_export_receipt_consumed("rcpt-001")?);
    kernel.consume_export_receipt(&rec)?;
    assert!(kernel.is_export_receipt_consumed("rcpt-001")?);

    // Duplicate replay must fail.
    assert!(kernel.consume_export_receipt(&rec).is_err());

    // Invalid commitment length must fail.
    assert!(
        kernel
            .consume_export_receipt(&ConsumedReceiptRecord {
                receipt_id: "rcpt-002".to_owned(),
                manifest_commitment_hex: "deadbeef".to_owned(),
                issuer_key_id: "org-mdm-key-1".to_owned(),
                consumed_unix_ns: 1_000,
            })
            .is_err()
    );

    // Raw UPDATE / DELETE must be aborted by triggers.
    {
        let conn = Connection::open(&db_path)?;
        assert!(
            conn.execute(
                "UPDATE consumed_receipts SET issuer_key_id = 'tampered' WHERE receipt_id = 'rcpt-001'",
                []
            )
            .is_err()
        );
        assert!(
            conn.execute(
                "DELETE FROM consumed_receipts WHERE receipt_id = 'rcpt-001'",
                []
            )
            .is_err()
        );
    }

    // quarantine_imports CRUD + CHECK validation.
    let q = QuarantineImportRecord {
        import_id: "imp-001".to_owned(),
        bundle_id: "bnd-001".to_owned(),
        lane: 2,
        state: "Staged".to_owned(),
        crl_epoch: 4,
        byte_size: 4096,
        created_unix_ns: 2_000,
        updated_unix_ns: 2_000,
    };
    kernel.upsert_quarantine_import(&q)?;
    assert_eq!(kernel.get_quarantine_import("imp-001")?, Some(q.clone()));
    assert!(
        kernel
            .upsert_quarantine_import(&QuarantineImportRecord {
                lane: 4,
                ..q.clone()
            })
            .is_err()
    );
    assert!(
        kernel
            .upsert_quarantine_import(&QuarantineImportRecord {
                state: "Unknown".to_owned(),
                ..q
            })
            .is_err()
    );
    assert_eq!(kernel.list_quarantine_imports(Some("Staged"))?.len(), 1);
    assert_eq!(kernel.list_quarantine_imports(Some("Promoted"))?.len(), 0);

    // Drain outbox into frozen srx-audit.db and confirm OfflineTransfer category round-trip.
    let relay = SqliteOutboxRelay::new(&kernel, &audit);
    assert!(relay.drain_batch(50, 3_000)? >= 2);
    let events = audit.recent_events(20, Some(AuditCategory::OfflineTransfer))?;
    assert_eq!(events.len(), 2);
    assert_eq!(audit.table_count()?, 7);
    assert_eq!(audit.trigger_count()?, 14);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn airgap_export_receipt_validate_timing_bounds() {
    let base = AirgapExportReceipt {
        receipt_id: "rcpt-timing".to_owned(),
        manifest_commitment_xof48: [0u8; 48],
        issuer_key_id: "key-1".to_owned(),
        org_mdm_authorized: true,
        created_unix_ns: 1_000,
        export_ttl_ns: 500,
    };
    assert!(base.validate_timing(1_000));
    assert!(base.validate_timing(1_500));
    assert!(!base.validate_timing(999));
    assert!(!base.validate_timing(1_501));

    let zero_ttl = AirgapExportReceipt {
        export_ttl_ns: 0,
        ..base.clone()
    };
    assert!(!zero_ttl.validate_timing(1_000));

    let neg_ttl = AirgapExportReceipt {
        export_ttl_ns: -10,
        ..base.clone()
    };
    assert!(!neg_ttl.validate_timing(1_000));

    let overflow = AirgapExportReceipt {
        created_unix_ns: i64::MAX - 5,
        export_ttl_ns: 100,
        ..base
    };
    assert!(!overflow.validate_timing(i64::MAX));
}

#[test]
fn orphan_gc_cleans_unlocked_stale_staging_dirs_and_preserves_locked()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("staging-gc")?;
    let db_path = dir.join("srx-kernel.db");
    let staging = dir.join(".staging");
    let fresh_unlocked = staging.join("fresh-unlocked");
    let stale_locked = staging.join("stale-locked");
    std::fs::create_dir_all(&fresh_unlocked)?;
    std::fs::create_dir_all(&stale_locked)?;
    std::fs::write(stale_locked.join(".lock"), b"held")?;

    let fresh_now_ns = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos())?;
    let kernel = KernelStore::open_at(&db_path, fresh_now_ns)?;

    // Fresh unlocked directory stays intact; locked directory counts as skipped_active.
    let first = kernel.run_orphan_gc(fresh_now_ns)?;
    assert!(fresh_unlocked.is_dir());
    assert!(stale_locked.is_dir());
    assert_eq!(first.removed_shadow_trees, 0);
    assert!(first.skipped_active >= 1);

    // Once past STAGING_ORPHAN_TTL_NS, unlocked dir is removed while locked dir remains.
    let stale_unlocked = staging.join("stale-unlocked");
    std::fs::create_dir_all(&stale_unlocked)?;
    let future_now_ns = fresh_now_ns
        .saturating_add(STAGING_ORPHAN_TTL_NS)
        .saturating_add(1_000_000_000);
    let second = kernel.run_orphan_gc(future_now_ns)?;
    assert!(!fresh_unlocked.exists());
    assert!(!stale_unlocked.exists());
    assert!(stale_locked.is_dir());
    assert!(second.removed_shadow_trees >= 2);
    assert!(second.skipped_active >= 1);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
