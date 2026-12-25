#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `v3 -> v4` `VACUUM INTO` backup, `10 s` boot gate,
//! failed-migration rollback restore, downgrade refusal, `STRICT` checks, and `v0.4.0` CRUD.

use rusqlite::{Connection, params};
use srx_store::{
    CacheLedgerRecord, CloudLeaseRecord, DebugHypothesisRecord, DebugProbeRecord,
    KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL, KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL,
    KERNEL_V3_DDL, KERNEL_V3_USER_VERSION, KERNEL_V11_TABLE_COUNT, KERNEL_V11_USER_VERSION,
    KernelStore, MIGRATION_BACKUP_HOLD_NS, migration_backup_path, migration_backup_path_for,
};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir =
        std::env::temp_dir().join(format!("srx-store-v4-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn seed_v3_db(db_path: &std::path::Path) -> Result<Uuid, Box<dyn std::error::Error>> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(&format!(
        "{KERNEL_V1_DDL}\n{KERNEL_V2_DDL}\n{KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL}\n{KERNEL_V3_DDL}\nPRAGMA user_version = {KERNEL_V3_USER_VERSION};"
    ))?;
    conn.execute(
        "INSERT INTO schema_meta (key, value) VALUES ('v3_marker', 'keep-v3')",
        [],
    )?;
    let qid = Uuid::now_v7();
    let idem = [0x44u8; 16];
    let dig = [0x55u8; 32];
    conn.execute(
        "INSERT INTO sync_queue (queue_id, idempotency_key, target_kind, payload_digest, payload_json, conflict_policy, state, created_ns)
         VALUES (?1, ?2, 'plan', ?3, '{}', 'PromptHuman', 'Pending', 10)",
        params![qid.as_bytes().as_slice(), idem.as_slice(), dig.as_slice()],
    )?;
    Ok(qid)
}

#[test]
fn v3_to_v4_creates_backup_preserves_data_and_honors_boot_gate()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("boot-gate")?;
    let db_path = dir.join("srx-kernel.db");
    let bak_path = migration_backup_path(&db_path);
    assert_eq!(
        bak_path,
        migration_backup_path_for(&db_path, KERNEL_V11_USER_VERSION)
    );
    let t0 = 6_000_000_000_000i64;
    let _qid = seed_v3_db(&db_path)?;

    let store = KernelStore::open_at(&db_path, t0)?;
    assert_eq!(store.user_version()?, KERNEL_SCHEMA_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V11_TABLE_COUNT);
    assert!(bak_path.is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::symlink_metadata(&bak_path)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    {
        let bak_conn = Connection::open(&bak_path)?;
        let bak_ver: u32 = bak_conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        assert_eq!(bak_ver, KERNEL_V3_USER_VERSION);
    }

    {
        let live_conn = Connection::open(&db_path)?;
        let marker: String = live_conn.query_row(
            "SELECT value FROM schema_meta WHERE key = 'v3_marker'",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(marker, "keep-v3");
        let sq: i64 = live_conn.query_row("SELECT count(*) FROM sync_queue", [], |r| r.get(0))?;
        assert_eq!(sq, 1);
    }

    assert!(store.pending_migration_backup()?.is_some());
    assert!(!store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS - 1)?);
    assert!(bak_path.is_file());
    assert!(store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS)?);
    assert!(!bak_path.exists());

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn failed_v3_to_v4_migration_restores_original_v3_backup() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = temp_dir("rollback")?;
    let db_path = dir.join("srx-kernel.db");
    seed_v3_db(&db_path)?;
    {
        let conn = Connection::open(&db_path)?;
        // Conflicting cache_ledger table forces v3->v4 DDL failure and backup restore.
        conn.execute_batch("CREATE TABLE cache_ledger (bad INTEGER) STRICT;")?;
    }

    assert!(KernelStore::open_at(&db_path, 900_000).is_err());

    let conn = Connection::open(&db_path)?;
    let ver: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    assert_eq!(ver, KERNEL_V3_USER_VERSION);
    let marker: String = conn.query_row(
        "SELECT value FROM schema_meta WHERE key = 'v3_marker'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(marker, "keep-v3");

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn v4_tables_crud_and_strict_checks() -> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("crud")?;
    let db_path = dir.join("srx-kernel.db");
    let store = KernelStore::open(&db_path)?;
    assert_eq!(store.user_version()?, KERNEL_V11_USER_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V11_TABLE_COUNT);

    // cache_ledger CRUD + owner_marker CHECK enforcement.
    store.upsert_cache_ledger(&CacheLedgerRecord {
        target_id: "runner-1".to_owned(),
        cache_key: "cargo-v1".to_owned(),
        owner_marker: "srx-compute-v1".to_owned(),
        bytes: 4096,
        last_used_ns: 100,
    })?;
    let bad_marker = store.upsert_cache_ledger(&CacheLedgerRecord {
        target_id: "runner-1".to_owned(),
        cache_key: "bad".to_owned(),
        owner_marker: "unowned".to_owned(),
        bytes: 1,
        last_used_ns: 100,
    });
    assert!(bad_marker.is_err());
    assert_eq!(store.list_cache_ledger("runner-1")?.len(), 1);

    // cloud_leases CRUD + state transition.
    let lease_id = Uuid::now_v7();
    store.insert_cloud_lease(&CloudLeaseRecord {
        lease_id,
        client_token: "tok-1".to_owned(),
        provider: "hetzner".to_owned(),
        instance_id: None,
        region: "fsn1".to_owned(),
        spend_cap_micro_usd: 500_000,
        state: "provisioning".to_owned(),
        reap_attempts: 0,
        started_ns: 10,
        expires_ns: 200,
    })?;
    assert_eq!(store.list_active_cloud_leases()?.len(), 1);
    assert!(store.update_cloud_lease_state(lease_id, "terminated", 1, Some("i-123"))?);
    assert!(store.list_active_cloud_leases()?.is_empty());

    // debug_hypotheses + debug_probes CRUD.
    let sess = Uuid::now_v7();
    let hyp_id = Uuid::now_v7();
    store.upsert_debug_hypothesis(&DebugHypothesisRecord {
        hypothesis_id: hyp_id,
        session_id: sess,
        statement: "off-by-one in ring wrap".to_owned(),
        status: "open".to_owned(),
        updated_ns: 50,
    })?;
    assert_eq!(store.list_debug_hypotheses(sess)?.len(), 1);

    let probe_id = Uuid::now_v7();
    store.insert_debug_probe(&DebugProbeRecord {
        probe_id,
        session_id: sess,
        file_id: "crates/srx-pty/src/actor.rs".to_owned(),
        line_no: 42,
        is_source_marker: true,
        marker_digest: Some([0x77; 32]),
        removed: false,
        created_ns: 60,
    })?;
    assert!(!store.list_debug_probes(sess)?[0].removed);
    assert!(store.mark_debug_probe_removed(probe_id)?);
    assert!(store.list_debug_probes(sess)?[0].removed);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn refuses_downgrade_for_user_version_9_and_99() -> Result<(), Box<dyn std::error::Error>> {
    for future_ver in [KERNEL_SCHEMA_VERSION + 1, 99u32] {
        let dir = temp_dir(&format!("downgrade-{future_ver}"))?;
        let db_path = dir.join("srx-kernel.db");
        {
            let conn = Connection::open(&db_path)?;
            conn.execute_batch(&format!("PRAGMA user_version = {future_ver};"))?;
        }
        assert!(KernelStore::open(&db_path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
    Ok(())
}
