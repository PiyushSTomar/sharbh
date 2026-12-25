//! Primary SQLite schema freeze and downgrade/future-version refusal tests for `srx-kernel.db`
//! and `srx-audit.db` (`t-v10-schema-wire-freeze`).

use rusqlite::{Connection, OpenFlags};
use srx_kernel::BreakerConfig;
use srx_store::{
    AuditStore, KERNEL_V1_USER_VERSION, KERNEL_V2_USER_VERSION, KERNEL_V3_USER_VERSION,
    KERNEL_V4_USER_VERSION, KERNEL_V5_USER_VERSION, KERNEL_V6_USER_VERSION, KERNEL_V7_USER_VERSION,
    KERNEL_V8_USER_VERSION, KERNEL_V9_USER_VERSION, KERNEL_V10_USER_VERSION,
    KERNEL_V11_TABLE_COUNT, KERNEL_V11_USER_VERSION, KernelStore,
};
use std::collections::BTreeSet;
use std::fs;
use uuid::Uuid;

fn list_user_tables(path: &std::path::Path) -> BTreeSet<String> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap_or_else(|e| panic!("ro open {}: {e}", path.display()));
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap_or_else(|e| panic!("prepare failed: {e}"));
    stmt.query_map([], |r| r.get::<_, String>(0))
        .unwrap_or_else(|e| panic!("query failed: {e}"))
        .filter_map(Result::ok)
        .collect()
}

#[test]
fn srx_kernel_db_v6_schema_frozen_and_rejects_future_version() {
    assert_eq!(KERNEL_V1_USER_VERSION, 1);
    assert_eq!(KERNEL_V2_USER_VERSION, 2);
    assert_eq!(KERNEL_V3_USER_VERSION, 3);
    assert_eq!(KERNEL_V4_USER_VERSION, 4);
    assert_eq!(KERNEL_V5_USER_VERSION, 5);
    assert_eq!(KERNEL_V6_USER_VERSION, 6);
    assert_eq!(KERNEL_V7_USER_VERSION, 7);
    assert_eq!(KERNEL_V8_USER_VERSION, 8);
    assert_eq!(KERNEL_V9_USER_VERSION, 9);
    assert_eq!(KERNEL_V10_USER_VERSION, 10);
    assert_eq!(KERNEL_V11_USER_VERSION, 11);

    let dir = std::env::temp_dir().join(format!("srx-kernel-freeze-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);
    let db_path = dir.join("srx-kernel.db");

    let kernel = KernelStore::open(&db_path).unwrap_or_else(|e| panic!("open kernel: {e}"));
    assert_eq!(kernel.user_version(), Ok(KERNEL_V11_USER_VERSION));
    assert_eq!(kernel.table_count(), Ok(KERNEL_V11_TABLE_COUNT));
    drop(kernel);

    let conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap_or_else(|e| panic!("ro open: {e}"));
    let disk_ver: u32 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap_or_else(|e| panic!("user_version: {e}"));
    assert_eq!(disk_ver, KERNEL_V11_USER_VERSION);
    drop(conn);

    let tables = list_user_tables(&db_path);
    assert_eq!(tables.len(), KERNEL_V11_TABLE_COUNT);
    for required in [
        "sessions",
        "task_leases",
        "cas_pins",
        "plan_exec_links",
        "local_automations",
        "unified_loop_runs",
        "sync_queue",
        "cache_ledger",
        "cloud_leases",
        "debug_probes",
        "debug_hypotheses",
        "plugins_installed",
        "plugin_repo_approvals",
        "plugin_revocations",
        "plugin_health",
        "plugin_taps",
        "consumed_receipts",
        "quarantine_imports",
        "mesh_peer_trust",
        "org_policy_state",
        "llm_account_quota_state",
        "ptc_checkpoints",
    ] {
        assert!(
            tables.contains(required),
            "missing frozen table {required} in srx-kernel.db"
        );
    }

    // Future user_version = 99 must fail closed on reopen.
    let future_path = dir.join("srx-kernel-future.db");
    {
        let rw = Connection::open(&future_path).unwrap_or_else(|e| panic!("rw open: {e}"));
        rw.execute_batch("PRAGMA user_version = 99;")
            .unwrap_or_else(|e| panic!("bump user_version: {e}"));
    }
    assert!(KernelStore::open(&future_path).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn srx_audit_db_v1_schema_and_abort_triggers_frozen() {
    let dir = std::env::temp_dir().join(format!("srx-audit-freeze-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);
    let audit_path = dir.join("srx-audit.db");

    let audit = AuditStore::open(&audit_path, BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit: {e}"));
    assert_eq!(audit.table_count(), Ok(7));
    assert_eq!(audit.trigger_count(), Ok(14));
    drop(audit);

    let tables = list_user_tables(&audit_path);
    let expected: BTreeSet<String> = [
        "audit_events",
        "breaker_events",
        "oracle_receipts",
        "attestations",
        "tombstones",
        "compute_receipts",
        "verify_receipts",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(tables, expected);

    let conn = Connection::open_with_flags(&audit_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap_or_else(|e| panic!("ro open: {e}"));
    let trigger_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|e| panic!("trigger count: {e}"));
    assert!(trigger_count >= 14);

    let _ = fs::remove_dir_all(&dir);
}
