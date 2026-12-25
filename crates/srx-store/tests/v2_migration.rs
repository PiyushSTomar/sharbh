#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `v1 -> v2` `VACUUM INTO` backup, `10 s` boot gate,
//! failed-migration rollback restore, downgrade refusal, and `v0.2.0` CRUD tables.

use rusqlite::{Connection, params};
use srx_store::{
    BotMemoryIndexRecord, BotTriggerRecord, FileEditIntentRecord, KERNEL_SCHEMA_VERSION,
    KERNEL_V1_DDL, KERNEL_V1_USER_VERSION, KERNEL_V11_TABLE_COUNT, KernelStore,
    LocalAutomationRecord, LocalUsageEventRecord, MIGRATION_BACKUP_HOLD_NS, UnifiedLoopRunRecord,
    migration_backup_path,
};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir =
        std::env::temp_dir().join(format!("srx-store-v2-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn v1_to_v2_creates_vacuum_backup_and_holds_through_10s_boot_gate()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("boot-gate")?;
    let db_path = dir.join("srx-kernel.db");
    let bak_path = migration_backup_path(&db_path);
    let t0 = 1_000_000_000_000i64;

    {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch(&format!(
            "{KERNEL_V1_DDL}\nPRAGMA user_version = {KERNEL_V1_USER_VERSION};"
        ))?;
        conn.execute(
            "INSERT INTO schema_meta (key, value) VALUES ('origin_marker', 'v1-preserved')",
            [],
        )?;
    }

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

    // Verify backup opens cleanly as the original v1 database.
    {
        let bak_conn = Connection::open(&bak_path)?;
        let bak_ver: u32 = bak_conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        assert_eq!(bak_ver, 1);
        let marker: String = bak_conn.query_row(
            "SELECT value FROM schema_meta WHERE key = 'origin_marker'",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(marker, "v1-preserved");
    }

    // Before 10 s boot gate elapses, backup stays on disk.
    assert!(store.pending_migration_backup()?.is_some());
    assert!(!store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS - 1)?);
    assert!(bak_path.is_file());

    // Once 10 s elapse, backup is deleted and metadata cleared.
    assert!(store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS)?);
    assert!(!bak_path.exists());
    assert!(store.pending_migration_backup()?.is_none());

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn failed_v1_to_v2_migration_restores_original_v1_backup() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = temp_dir("rollback")?;
    let db_path = dir.join("srx-kernel.db");

    {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch(&format!(
            "{KERNEL_V1_DDL}\n\
             ALTER TABLE resource_grants ADD COLUMN granted_ns INTEGER NOT NULL DEFAULT 0;\n\
             PRAGMA user_version = {KERNEL_V1_USER_VERSION};"
        ))?;
        conn.execute(
            "INSERT INTO schema_meta (key, value) VALUES ('pre_mig', 'intact')",
            [],
        )?;
    }

    let res = KernelStore::open_at(&db_path, 500_000);
    assert!(res.is_err());

    // Reopen raw DB and verify original v1 schema and row remain intact.
    let conn = Connection::open(&db_path)?;
    let ver: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    assert_eq!(ver, 1);
    let val: String = conn.query_row(
        "SELECT value FROM schema_meta WHERE key = 'pre_mig'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(val, "intact");

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn refuses_downgrade_when_user_version_exceeds_binary_max() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = temp_dir("downgrade")?;
    let db_path = dir.join("srx-kernel.db");
    {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch("PRAGMA user_version = 99;")?;
    }
    assert!(KernelStore::open(&db_path).is_err());
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn v2_crud_file_edit_intents_automations_loop_and_usage() -> Result<(), Box<dyn std::error::Error>>
{
    let store = KernelStore::open_in_memory()?;
    let wt = [0x11u8; 16];
    let sess = [0x22u8; 16];
    let intent_id = Uuid::now_v7();

    // Reject traversal path.
    assert!(
        store
            .upsert_file_edit_intent(&FileEditIntentRecord {
                intent_id,
                worktree_id: wt,
                rel_path: "../secret".to_owned(),
                holder_session_id: sess,
                intent_kind: "Edit".to_owned(),
                expires_ns: 200,
                created_ns: 100,
            })
            .is_err()
    );

    store.upsert_file_edit_intent(&FileEditIntentRecord {
        intent_id,
        worktree_id: wt,
        rel_path: "src/lib.rs".to_owned(),
        holder_session_id: sess,
        intent_kind: "Edit".to_owned(),
        expires_ns: 500,
        created_ns: 100,
    })?;
    assert_eq!(store.list_active_file_edit_intents(wt, 200)?.len(), 1);
    assert_eq!(store.list_active_file_edit_intents(wt, 500)?.len(), 0);
    assert_eq!(store.prune_expired_file_edit_intents(500)?, 1);

    let i2 = Uuid::now_v7();
    store.upsert_file_edit_intent(&FileEditIntentRecord {
        intent_id: i2,
        worktree_id: wt,
        rel_path: "src/main.rs".to_owned(),
        holder_session_id: sess,
        intent_kind: "Read".to_owned(),
        expires_ns: 900,
        created_ns: 100,
    })?;
    assert_eq!(store.release_file_edit_intent(i2)?, 1);

    // Local automations CRUD.
    let auto_id = [0x33u8; 16];
    store.upsert_local_automation(&LocalAutomationRecord {
        automation_id: auto_id,
        repo_root: "/repo".to_owned(),
        cron_expr: "0 * * * *".to_owned(),
        prompt_text: "check tests".to_owned(),
        autonomy_mode: 1,
        egress_tier: 0,
        enabled: true,
        last_run_ns: None,
        created_ns: 10,
    })?;
    assert_eq!(store.mark_local_automation_run(auto_id, 55)?, 1);
    let autos = store.list_local_automations()?;
    assert_eq!(autos.len(), 1);
    assert_eq!(autos[0].last_run_ns, Some(55));

    // Unified loop runs CRUD + generation cap 1..=50.
    assert!(
        store
            .save_unified_loop_run(&UnifiedLoopRunRecord {
                task_key: "t-bad".to_owned(),
                snapshot_json: "{}".to_owned(),
                generation: 51,
                terminal: false,
                updated_ns: 1,
            })
            .is_err()
    );
    store.save_unified_loop_run(&UnifiedLoopRunRecord {
        task_key: "t-ok".to_owned(),
        snapshot_json: "{\"gen\":15}".to_owned(),
        generation: 15,
        terminal: false,
        updated_ns: 99,
    })?;
    let loaded = store.load_unified_loop_run("t-ok")?.ok_or("missing loop")?;
    assert_eq!(loaded.generation, 15);
    assert_eq!(store.list_unified_loop_runs()?.len(), 1);

    // Idempotent local usage events and totals.
    let u1 = LocalUsageEventRecord {
        event_id: Uuid::now_v7(),
        source_tool: "claude".to_owned(),
        session_key: "s1".to_owned(),
        model_id: "claude-sonnet".to_owned(),
        input_tokens: 100,
        output_tokens: 50,
        cache_read_tokens: 20,
        estimated_usd_micros: 1_500,
        redacted_summary: "[REDACTED:SRX] ok".to_owned(),
        recorded_ns: 10,
    };
    assert!(store.record_local_usage_event(&u1)?);
    // Duplicate (source_tool, session_key, recorded_ns) ignored.
    let mut dup = u1.clone();
    dup.event_id = Uuid::now_v7();
    assert!(!store.record_local_usage_event(&dup)?);
    let totals = store.query_local_usage_totals()?;
    assert_eq!(totals.len(), 1);
    assert_eq!(totals[0].event_count, 1);
    assert_eq!(totals[0].input_tokens, 100);
    assert_eq!(totals[0].estimated_usd_micros, 1_500);

    let _ = params![0];
    Ok(())
}

#[test]
fn v2_crud_bot_triggers_and_memory_index() -> Result<(), Box<dyn std::error::Error>> {
    let store = KernelStore::open_in_memory()?;
    let trigger_id = Uuid::now_v7();

    // Reject invalid source_kind, autonomy_mode, and control characters.
    assert!(
        store
            .upsert_bot_trigger(&BotTriggerRecord {
                trigger_id,
                bot_id: "triage".to_owned(),
                source_kind: "irc".to_owned(),
                filter_expr: "channel:ops".to_owned(),
                autonomy_mode: 1,
                enabled: true,
                created_ns: 1,
            })
            .is_err()
    );
    assert!(
        store
            .upsert_bot_trigger(&BotTriggerRecord {
                trigger_id,
                bot_id: "triage\n".to_owned(),
                source_kind: "webhook".to_owned(),
                filter_expr: "event:push".to_owned(),
                autonomy_mode: 1,
                enabled: true,
                created_ns: 1,
            })
            .is_err()
    );
    assert!(
        store
            .upsert_bot_trigger(&BotTriggerRecord {
                trigger_id,
                bot_id: "triage".to_owned(),
                source_kind: "webhook".to_owned(),
                filter_expr: "event:push".to_owned(),
                autonomy_mode: 4,
                enabled: true,
                created_ns: 1,
            })
            .is_err()
    );

    store.upsert_bot_trigger(&BotTriggerRecord {
        trigger_id,
        bot_id: "triage".to_owned(),
        source_kind: "slack".to_owned(),
        filter_expr: "channel:#alerts".to_owned(),
        autonomy_mode: 1,
        enabled: true,
        created_ns: 10,
    })?;
    assert_eq!(store.list_bot_triggers(Some("triage"))?.len(), 1);
    assert_eq!(store.list_bot_triggers(Some("other"))?.len(), 0);
    assert_eq!(store.set_bot_trigger_enabled(trigger_id, false)?, 1);
    let listed = store.list_bot_triggers(None)?;
    assert_eq!(listed.len(), 1);
    assert!(!listed[0].enabled);

    // Memory index validation and round trip.
    let entry_id = Uuid::now_v7();
    assert!(
        store
            .upsert_bot_memory_index(&BotMemoryIndexRecord {
                entry_id,
                bot_id: "triage".to_owned(),
                file_path: "../SOUL.md".to_owned(),
                trust_rank: 3,
                content_sha256: [0xaa; 32],
                updated_ns: 20,
            })
            .is_err()
    );
    assert!(
        store
            .upsert_bot_memory_index(&BotMemoryIndexRecord {
                entry_id,
                bot_id: "triage".to_owned(),
                file_path: "bots/triage/MEMORY.md".to_owned(),
                trust_rank: 5,
                content_sha256: [0xaa; 32],
                updated_ns: 20,
            })
            .is_err()
    );
    store.upsert_bot_memory_index(&BotMemoryIndexRecord {
        entry_id,
        bot_id: "triage".to_owned(),
        file_path: "bots/triage/MEMORY.md".to_owned(),
        trust_rank: 1,
        content_sha256: [0xab; 32],
        updated_ns: 20,
    })?;
    let mems = store.list_bot_memory_index("triage")?;
    assert_eq!(mems.len(), 1);
    assert_eq!(mems[0].trust_rank, 1);
    assert_eq!(mems[0].content_sha256, [0xab; 32]);
    Ok(())
}
