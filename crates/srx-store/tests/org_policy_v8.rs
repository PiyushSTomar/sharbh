//! Migration, trigger, monotonic epoch, and elapsed-wall persistence tests for
//! `KERNEL_V8_USER_VERSION = 8` (`org_policy_state`, `SEAM-03`).

use rusqlite::Connection;
use srx_store::{
    KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL, KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL,
    KERNEL_V3_DDL, KERNEL_V4_DDL, KERNEL_V5_DDL, KERNEL_V6_DDL, KERNEL_V7_DDL,
    KERNEL_V7_USER_VERSION, KERNEL_V8_TABLE_COUNT, KERNEL_V8_USER_VERSION, KernelStore,
    OrgPolicyStateRow, migration_backup_path_for,
};
use std::fs;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn v7_to_v8_migration_creates_backup_and_enforces_org_policy_invariants() -> TestResult {
    let dir = std::env::temp_dir().join(format!("srx-store-v8-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir)?;
    let db_path = dir.join("srx-kernel.db");

    {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch(&format!(
            "{KERNEL_V1_DDL}\n{KERNEL_V2_DDL}\n{KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL}\n{KERNEL_V3_DDL}\n{KERNEL_V4_DDL}\n{KERNEL_V5_DDL}\n{KERNEL_V6_DDL}\n{KERNEL_V7_DDL}\nPRAGMA user_version = {KERNEL_V7_USER_VERSION};"
        ))?;
    }

    let store = KernelStore::open(&db_path)?;
    assert_eq!(KERNEL_SCHEMA_VERSION, KERNEL_V8_USER_VERSION);
    assert_eq!(store.user_version()?, KERNEL_V8_USER_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V8_TABLE_COUNT);

    let backup = migration_backup_path_for(&db_path, KERNEL_V8_USER_VERSION);
    assert!(backup.is_file(), "missing v8 backup: {}", backup.display());

    let row = OrgPolicyStateRow {
        org_scope: "acme".to_owned(),
        signer_set_epoch: 1,
        policy_epoch: 5,
        not_after_ns: 10_000,
        max_wall_ns: 5_000,
        elapsed_wall_ns: 100,
        freeze_active: false,
        freeze_epoch: 0,
        updated_ns: 1_000,
    };
    store.upsert_org_policy_state(&row)?;
    assert_eq!(store.get_org_policy_state("acme")?, Some(row.clone()));

    let row_alpha = OrgPolicyStateRow {
        org_scope: "alpha".to_owned(),
        ..row.clone()
    };
    let row_zeta = OrgPolicyStateRow {
        org_scope: "zeta".to_owned(),
        ..row.clone()
    };
    store.upsert_org_policy_state(&row_zeta)?;
    store.upsert_org_policy_state(&row_alpha)?;
    let listed = store.list_org_policy_states()?;
    let scopes: Vec<&str> = listed.iter().map(|r| r.org_scope.as_str()).collect();
    assert_eq!(scopes, vec!["acme", "alpha", "zeta"]);

    // Rollback of policy_epoch and signer_set_epoch must fail closed.
    let rollback_policy = OrgPolicyStateRow {
        policy_epoch: 4,
        ..row.clone()
    };
    assert!(store.upsert_org_policy_state(&rollback_policy).is_err());

    let rollback_signer = OrgPolicyStateRow {
        signer_set_epoch: 0,
        ..row.clone()
    };
    assert!(store.upsert_org_policy_state(&rollback_signer).is_err());

    // Sticky freeze cannot be cleared below freeze_epoch.
    let frozen = OrgPolicyStateRow {
        policy_epoch: 7,
        freeze_active: true,
        freeze_epoch: 7,
        ..row.clone()
    };
    store.upsert_org_policy_state(&frozen)?;
    let bad_clear = OrgPolicyStateRow {
        policy_epoch: 6,
        freeze_active: false,
        freeze_epoch: 7,
        ..frozen.clone()
    };
    assert!(store.upsert_org_policy_state(&bad_clear).is_err());

    // Elapsed wall nanoseconds accumulate monotonically and survive reopen.
    let updated = store
        .record_org_elapsed_wall("acme", 450, 2_000)?
        .ok_or("expected org_policy_state row")?;
    assert_eq!(updated.elapsed_wall_ns, 550);
    drop(store);

    let reopened = KernelStore::open(&db_path)?;
    let persisted = reopened
        .get_org_policy_state("acme")?
        .ok_or("expected persisted row")?;
    assert_eq!(persisted.elapsed_wall_ns, 550);
    assert!(persisted.freeze_active);
    drop(reopened);

    // BEFORE DELETE abort trigger prevents row deletion.
    let raw = Connection::open(&db_path)?;
    assert!(
        raw.execute("DELETE FROM org_policy_state WHERE org_scope = 'acme'", [])
            .is_err()
    );

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
