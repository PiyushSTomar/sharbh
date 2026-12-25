//! Migration, trigger, monotonic epoch, and elapsed-wall persistence tests for
//! `KERNEL_V8_USER_VERSION = 8` (`org_policy_state`, `SEAM-03`).

use rusqlite::Connection;
use srx_store::{
    KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL, KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL,
    KERNEL_V3_DDL, KERNEL_V4_DDL, KERNEL_V5_DDL, KERNEL_V6_DDL, KERNEL_V7_DDL,
    KERNEL_V7_USER_VERSION, KERNEL_V11_TABLE_COUNT, KERNEL_V11_USER_VERSION, KernelStore,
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
    assert_eq!(KERNEL_SCHEMA_VERSION, KERNEL_V11_USER_VERSION);
    assert_eq!(store.user_version()?, KERNEL_V11_USER_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V11_TABLE_COUNT);

    let backup = migration_backup_path_for(&db_path, KERNEL_V11_USER_VERSION);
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

#[test]
fn spend_reservation_release_target_sum_and_stale_expiry() -> TestResult {
    use srx_kernel::MicroUsd;

    let dir = std::env::temp_dir().join(format!("srx-store-spend-lease-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir)?;
    let db_path = dir.join("srx-kernel.db");
    let store = KernelStore::open(&db_path)?;
    let target = "spend-lease:01950000-0000-7000-8000-000000000001";

    // Reserve -> sum_target_spend_micro_usd -> release_spend (row retained as 'released').
    store.reserve_spend(
        "leg-release",
        "llm",
        None,
        None,
        None,
        "req-1",
        target,
        MicroUsd(500),
        10_000,
        1_000,
    )?;
    assert_eq!(store.sum_target_spend_micro_usd(target)?, MicroUsd(500));
    store.release_spend("leg-release", 2_000)?;
    assert_eq!(store.sum_target_spend_micro_usd(target)?, MicroUsd(0));
    assert!(store.release_spend("leg-release", 3_000).is_err());

    // Reserve -> settle_spend (sum reflects settled amount).
    store.reserve_spend(
        "leg-settle",
        "llm",
        None,
        None,
        None,
        "req-2",
        target,
        MicroUsd(1_000),
        2_000,
        1_000,
    )?;
    store.settle_spend("leg-settle", MicroUsd(420), false, 1_500)?;
    assert_eq!(store.sum_target_spend_micro_usd(target)?, MicroUsd(420));

    // Expire stale reservations releases only expired 'reserved' legs, not 'settled' or live ones.
    store.reserve_spend(
        "leg-expired",
        "llm",
        None,
        None,
        None,
        "req-3",
        target,
        MicroUsd(300),
        5_000,
        1_000,
    )?;
    store.reserve_spend(
        "leg-live",
        "llm",
        None,
        None,
        None,
        "req-4",
        target,
        MicroUsd(200),
        20_000,
        1_000,
    )?;
    assert_eq!(store.sum_target_spend_micro_usd(target)?, MicroUsd(920));
    let expired_count = store.expire_stale_spend_reservations(6_000)?;
    assert_eq!(expired_count, 1);
    assert_eq!(store.sum_target_spend_micro_usd(target)?, MicroUsd(620));

    drop(store);
    let raw = Connection::open(&db_path)?;
    let state_rel: String = raw.query_row(
        "SELECT state FROM spend_reservations WHERE leg_id = 'leg-release'",
        [],
        |r| r.get(0),
    )?;
    let state_set: String = raw.query_row(
        "SELECT state FROM spend_reservations WHERE leg_id = 'leg-settle'",
        [],
        |r| r.get(0),
    )?;
    let state_exp: String = raw.query_row(
        "SELECT state FROM spend_reservations WHERE leg_id = 'leg-expired'",
        [],
        |r| r.get(0),
    )?;
    let state_live: String = raw.query_row(
        "SELECT state FROM spend_reservations WHERE leg_id = 'leg-live'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(state_rel, "released");
    assert_eq!(state_set, "settled");
    assert_eq!(state_exp, "released");
    assert_eq!(state_live, "reserved");

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
