#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `v2 -> v3` `VACUUM INTO` backup, `10 s` boot gate,
//! failed-migration rollback restore, downgrade refusal, `STRICT` checks, and `sync_queue` CRUD.

use rusqlite::{Connection, params};
use srx_kernel::{
    ConflictPolicy, ContentDigest, IdempotencyKey, KernelError, MAX_SYNC_QUEUE_LIST_LIMIT,
    MAX_SYNC_QUEUE_PAYLOAD_BYTES, SyncQueueEnqueueOutcome, SyncQueueEntry, SyncQueueState,
    SyncQueueStore,
};
use srx_store::{
    KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL, KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL,
    KERNEL_V2_USER_VERSION, KERNEL_V10_TABLE_COUNT, KERNEL_V10_USER_VERSION, KernelStore,
    MIGRATION_BACKUP_HOLD_NS, migration_backup_path, migration_backup_path_for,
};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir =
        std::env::temp_dir().join(format!("srx-store-v3-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn seed_v2_db(db_path: &std::path::Path) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(&format!(
        "{KERNEL_V1_DDL}\n{KERNEL_V2_DDL}\n{KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL}\nPRAGMA user_version = {KERNEL_V2_USER_VERSION};"
    ))?;
    conn.execute(
        "INSERT INTO schema_meta (key, value) VALUES ('v1_marker', 'keep-v1')",
        [],
    )?;
    let trigger_id = Uuid::now_v7();
    conn.execute(
        "INSERT INTO bot_triggers (trigger_id, bot_id, source_kind, filter_expr, autonomy_mode, enabled, created_ns)
         VALUES (?1, 'triage', 'github', 'label:bug', 1, 1, 10)",
        params![trigger_id.as_bytes().as_slice()],
    )?;
    conn.execute(
        "INSERT INTO unified_loop_runs (task_key, snapshot_json, generation, terminal, updated_ns)
         VALUES ('t-loop', '{\"ok\":true}', 3, 0, 20)",
        [],
    )?;
    let intent_id = Uuid::now_v7();
    let wt = [0x11u8; 16];
    let sess = [0x22u8; 16];
    conn.execute(
        "INSERT INTO file_edit_intents (intent_id, worktree_id, rel_path, holder_session_id, intent_kind, expires_ns, created_ns)
         VALUES (?1, ?2, 'src/lib.rs', ?3, 'Edit', 9999, 30)",
        params![
            intent_id.as_bytes().as_slice(),
            wt.as_slice(),
            sess.as_slice()
        ],
    )?;
    Ok((trigger_id, intent_id))
}

fn make_entry(
    idem_byte: u8,
    digest_byte: u8,
    created_ns: i64,
    target_kind: &str,
    payload_json: &str,
) -> SyncQueueEntry {
    SyncQueueEntry {
        queue_id: Uuid::now_v7(),
        idempotency_key: IdempotencyKey([idem_byte; 16]),
        target_kind: target_kind.to_owned(),
        payload_digest: ContentDigest([digest_byte; 32]),
        payload_json: payload_json.to_owned(),
        conflict_policy: ConflictPolicy::PromptHuman,
        state: SyncQueueState::Pending,
        created_ns,
        synced_ns: None,
    }
}

#[test]
fn v2_to_v3_creates_backup_preserves_data_and_honors_boot_gate()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("boot-gate")?;
    let db_path = dir.join("srx-kernel.db");
    let bak_path = migration_backup_path(&db_path);
    assert_eq!(
        bak_path,
        migration_backup_path_for(&db_path, KERNEL_V10_USER_VERSION)
    );
    let t0 = 5_000_000_000_000i64;
    let (trigger_id, intent_id) = seed_v2_db(&db_path)?;

    let store = KernelStore::open_at(&db_path, t0)?;
    assert_eq!(store.user_version()?, KERNEL_SCHEMA_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V10_TABLE_COUNT);
    assert!(bak_path.is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::symlink_metadata(&bak_path)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    // Verify backup is the intact v2 database.
    {
        let bak_conn = Connection::open(&bak_path)?;
        let bak_ver: u32 = bak_conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        assert_eq!(bak_ver, KERNEL_V2_USER_VERSION);
    }

    // Verify existing v1 and v2 rows survived intact.
    assert_eq!(store.list_bot_triggers(Some("triage"))?.len(), 1);
    assert_eq!(
        store.list_bot_triggers(Some("triage"))?[0].trigger_id,
        trigger_id
    );
    let loop_run = store
        .load_unified_loop_run("t-loop")?
        .ok_or("missing loop")?;
    assert_eq!(loop_run.generation, 3);
    assert_eq!(
        store.list_active_file_edit_intents([0x11u8; 16], 100)?[0].intent_id,
        intent_id
    );
    {
        let live_conn = Connection::open(&db_path)?;
        let marker: String = live_conn.query_row(
            "SELECT value FROM schema_meta WHERE key = 'v1_marker'",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(marker, "keep-v1");
    }

    // Backup retained until 10 s boot gate elapses.
    assert!(store.pending_migration_backup()?.is_some());
    assert!(!store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS - 1)?);
    assert!(bak_path.is_file());

    assert!(store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS)?);
    assert!(!bak_path.exists());
    assert!(store.pending_migration_backup()?.is_none());

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn failed_v2_to_v3_migration_restores_original_v2_backup() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = temp_dir("rollback")?;
    let db_path = dir.join("srx-kernel.db");
    seed_v2_db(&db_path)?;
    {
        let conn = Connection::open(&db_path)?;
        // Pre-seed a conflicting sync_queue table so KERNEL_V3_DDL fails inside the v2->v3 tx.
        conn.execute_batch("CREATE TABLE sync_queue (bad INTEGER) STRICT;")?;
    }

    assert!(KernelStore::open_at(&db_path, 900_000).is_err());

    let conn = Connection::open(&db_path)?;
    let ver: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    assert_eq!(ver, KERNEL_V2_USER_VERSION);
    let marker: String = conn.query_row(
        "SELECT value FROM schema_meta WHERE key = 'v1_marker'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(marker, "keep-v1");
    let loop_count: i64 =
        conn.query_row("SELECT count(*) FROM unified_loop_runs", [], |r| r.get(0))?;
    assert_eq!(loop_count, 1);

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
        let conn = Connection::open(&db_path)?;
        let ver: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        assert_eq!(ver, future_ver);
        let _ = std::fs::remove_dir_all(&dir);
    }
    Ok(())
}

#[test]
fn sync_queue_strict_constraints_reject_invalid_rows() -> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("strict")?;
    let db_path = dir.join("srx-kernel.db");
    let _store = KernelStore::open(&db_path)?;
    let conn = Connection::open(&db_path)?;

    let qid = Uuid::now_v7();
    let ikey = [0x01u8; 16];
    let digest = [0x02u8; 32];
    let too_big = format!("\"{}\"", "x".repeat(MAX_SYNC_QUEUE_PAYLOAD_BYTES));

    // Oversized payload_json.
    assert!(
        conn.execute(
            "INSERT INTO sync_queue (queue_id, idempotency_key, target_kind, payload_digest, payload_json, conflict_policy, state, created_ns)
             VALUES (?1, ?2, 'Issue', ?3, ?4, 'Ours', 'Pending', 1)",
            params![qid.as_bytes().as_slice(), ikey.as_slice(), digest.as_slice(), too_big],
        )
        .is_err()
    );
    // Invalid state.
    assert!(
        conn.execute(
            "INSERT INTO sync_queue (queue_id, idempotency_key, target_kind, payload_digest, payload_json, conflict_policy, state, created_ns)
             VALUES (?1, ?2, 'Issue', ?3, '{}', 'Ours', 'Dropped', 1)",
            params![qid.as_bytes().as_slice(), ikey.as_slice(), digest.as_slice()],
        )
        .is_err()
    );
    // Invalid conflict_policy.
    assert!(
        conn.execute(
            "INSERT INTO sync_queue (queue_id, idempotency_key, target_kind, payload_digest, payload_json, conflict_policy, state, created_ns)
             VALUES (?1, ?2, 'Issue', ?3, '{}', 'Force', 'Pending', 1)",
            params![qid.as_bytes().as_slice(), ikey.as_slice(), digest.as_slice()],
        )
        .is_err()
    );
    // Short payload_digest blob.
    let short_digest = [0x02u8; 16];
    assert!(
        conn.execute(
            "INSERT INTO sync_queue (queue_id, idempotency_key, target_kind, payload_digest, payload_json, conflict_policy, state, created_ns)
             VALUES (?1, ?2, 'Issue', ?3, '{}', 'Ours', 'Pending', 1)",
            params![qid.as_bytes().as_slice(), ikey.as_slice(), short_digest.as_slice()],
        )
        .is_err()
    );

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn sync_queue_crud_idempotency_secret_rejection_ordering_and_purge()
-> Result<(), Box<dyn std::error::Error>> {
    let store = KernelStore::open_in_memory()?;

    // Reject oversized, invalid JSON, and plaintext secrets.
    let oversized = format!("\"{}\"", "z".repeat(MAX_SYNC_QUEUE_PAYLOAD_BYTES));
    assert!(
        store
            .enqueue_sync_item(&make_entry(1, 1, 10, "Issue", &oversized))
            .is_err()
    );
    assert!(
        store
            .enqueue_sync_item(&make_entry(2, 2, 10, "Issue", "{bad"))
            .is_err()
    );
    let fake_gh = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let fake_sk = format!("{}{}", "sk-", "proj-1234567890abcdefghij1234567890");
    assert!(
        store
            .enqueue_sync_item(&make_entry(
                3,
                3,
                10,
                "Issue",
                &format!("{{\"token\":\"{fake_gh}\"}}")
            ))
            .is_err()
    );
    assert!(
        store
            .enqueue_sync_item(&make_entry(4, 4, 10, &fake_sk, "{}"))
            .is_err()
    );

    // Enqueue, idempotent replay, and digest conflict.
    let e1 = make_entry(10, 0xAA, 200, "IssueComment", "{\"id\":1}");
    assert_eq!(
        store.enqueue_sync_item(&e1)?,
        SyncQueueEnqueueOutcome::Enqueued
    );
    let mut replay = e1.clone();
    replay.queue_id = Uuid::now_v7();
    assert_eq!(
        store.enqueue_sync_item(&replay)?,
        SyncQueueEnqueueOutcome::IdempotentReplay
    );
    let mut conflict = e1.clone();
    conflict.queue_id = Uuid::now_v7();
    conflict.payload_digest = ContentDigest([0xBB; 32]);
    assert_eq!(
        store.enqueue_sync_item(&conflict),
        Err(KernelError::IdempotencyConflict(e1.idempotency_key))
    );

    // Ordering by (created_ns ASC, queue_id ASC) and limit clamping.
    let e2 = make_entry(11, 0xCC, 100, "DocPatch", "{\"id\":2}");
    let e3 = make_entry(12, 0xDD, 100, "ForgeMetadata", "{\"id\":3}");
    let e4 = make_entry(13, 0xEE, 300, "ReviewComment", "{\"id\":4}");
    store.enqueue_sync_item(&e2)?;
    store.enqueue_sync_item(&e3)?;
    store.enqueue_sync_item(&e4)?;

    let mut expected_100 = [e2.queue_id, e3.queue_id];
    expected_100.sort_by_key(|u| *u.as_bytes());
    let listed = store.list_sync_items(None, MAX_SYNC_QUEUE_LIST_LIMIT + 50)?;
    assert_eq!(listed.len(), 4);
    assert_eq!(listed[0].queue_id, expected_100[0]);
    assert_eq!(listed[1].queue_id, expected_100[1]);
    assert_eq!(listed[2].queue_id, e1.queue_id);
    assert_eq!(listed[3].queue_id, e4.queue_id);
    assert!(store.list_sync_items(None, 0)?.is_empty());

    // State transitions and conflict resolution.
    assert!(store.transition_sync_item(e1.queue_id, SyncQueueState::Conflict, 500)?);
    let got_conflict = store.get_sync_item(e1.queue_id)?.ok_or("missing e1")?;
    assert_eq!(got_conflict.state, SyncQueueState::Conflict);
    assert_eq!(got_conflict.synced_ns, None);

    assert!(store.resolve_sync_item(
        e1.queue_id,
        ConflictPolicy::Ours,
        SyncQueueState::Synced,
        600
    )?);
    let got_synced = store.get_sync_item(e1.queue_id)?.ok_or("missing e1")?;
    assert_eq!(got_synced.state, SyncQueueState::Synced);
    assert_eq!(got_synced.conflict_policy, ConflictPolicy::Ours);
    assert_eq!(got_synced.synced_ns, Some(600));

    assert!(store.transition_sync_item(e2.queue_id, SyncQueueState::Quarantined, 700)?);
    assert!(store.transition_sync_item(e3.queue_id, SyncQueueState::Conflict, 700)?);

    // Purge removes only Synced rows with synced_ns < before_ns.
    assert_eq!(store.purge_synced_items_before(600)?, 0);
    assert_eq!(store.purge_synced_items_before(601)?, 1);
    assert!(store.get_sync_item(e1.queue_id)?.is_none());
    assert!(store.get_sync_item(e2.queue_id)?.is_some()); // Quarantined kept
    assert!(store.get_sync_item(e3.queue_id)?.is_some()); // Conflict kept
    assert!(store.get_sync_item(e4.queue_id)?.is_some()); // Pending kept

    Ok(())
}
