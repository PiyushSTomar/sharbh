//! Migration, backup, session-binding, diff-comment filter, and downgrade tests for
//! `KERNEL_V10_USER_VERSION = 10` (`OPENCODE_SYNC_V1`).

use rusqlite::{Connection, params};
use srx_store::{
    DiffAnnotationRow, KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL,
    KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL, KERNEL_V3_DDL, KERNEL_V4_DDL, KERNEL_V5_DDL,
    KERNEL_V6_DDL, KERNEL_V7_DDL, KERNEL_V8_DDL, KERNEL_V9_DDL, KERNEL_V9_USER_VERSION,
    KERNEL_V11_TABLE_COUNT, KERNEL_V11_USER_VERSION, KernelStore, migration_backup_path_for,
};
use std::fs;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn v9_to_v10_migration_creates_backup_and_supports_bindings_and_filters() -> TestResult {
    let dir = std::env::temp_dir().join(format!("srx-store-v10-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir)?;
    let db_path = dir.join("srx-kernel.db");

    let sid_a = [0xA1u8; 16];
    let sid_b = [0xB2u8; 16];
    {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch(&format!(
            "{KERNEL_V1_DDL}\n{KERNEL_V2_DDL}\n{KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL}\n{KERNEL_V3_DDL}\n{KERNEL_V4_DDL}\n{KERNEL_V5_DDL}\n{KERNEL_V6_DDL}\n{KERNEL_V7_DDL}\n{KERNEL_V8_DDL}\n{KERNEL_V9_DDL}\nPRAGMA user_version = {KERNEL_V9_USER_VERSION};"
        ))?;
        conn.execute(
            "INSERT INTO sessions (session_id, parent_session_id, project_id, repo_id, title, autonomy_mode, agent_mode, sandbox_tier, egress_tier, tainted, archived_ns, created_ns, updated_ns)
             VALUES (?1, NULL, NULL, 'sharbh', 'legacy', 'PairXp', 'Build', 'Tier2OsSandbox', 'AirgapLocal', 0, NULL, 100, 100)",
            params![sid_a.as_slice()],
        )?;
    }

    let store = KernelStore::open(&db_path)?;
    assert_eq!(KERNEL_SCHEMA_VERSION, KERNEL_V11_USER_VERSION);
    assert_eq!(store.user_version()?, KERNEL_V11_USER_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V11_TABLE_COUNT);
    let bak = migration_backup_path_for(&db_path, KERNEL_V11_USER_VERSION);
    assert!(bak.is_file(), "missing v10 backup: {}", bak.display());

    // Pre-existing session has NULL bindings after upgrade.
    let legacy = store
        .get_chat_session(sid_a)?
        .ok_or("missing upgraded session")?;
    assert_eq!(legacy.worktree_id, None);
    assert_eq!(legacy.terminal_session_id, None);
    assert_eq!(legacy.browser_profile_id, None);

    // Binding updates persist cleanly.
    assert!(store.update_session_bindings(
        &sid_a,
        Some("wt-alpha"),
        Some("pty-1"),
        Some("browser-1"),
    )?);
    let updated = store
        .get_chat_session(sid_a)?
        .ok_or("missing bound session")?;
    assert_eq!(updated.worktree_id.as_deref(), Some("wt-alpha"));
    assert_eq!(updated.terminal_session_id.as_deref(), Some("pty-1"));
    assert_eq!(updated.browser_profile_id.as_deref(), Some("browser-1"));

    // Filtered diff annotation queries isolate (session_id, worktree_id).
    store.insert_diff_annotation(&DiffAnnotationRow {
        annotation_id: [0x01u8; 16],
        file_path: "src/lib.rs".to_owned(),
        base_oid: [0x22u8; 32],
        line_start: 10,
        line_end: 12,
        line_blake3_prefix: [0x33u8; 8],
        trust_rank: 2,
        body: "comment A".to_owned(),
        resolved: false,
        created_ns: 200,
        session_id: Some(sid_a),
        worktree_id: Some("wt-alpha".to_owned()),
    })?;
    store.insert_diff_annotation(&DiffAnnotationRow {
        annotation_id: [0x02u8; 16],
        file_path: "src/lib.rs".to_owned(),
        base_oid: [0x22u8; 32],
        line_start: 20,
        line_end: 21,
        line_blake3_prefix: [0x44u8; 8],
        trust_rank: 2,
        body: "comment B".to_owned(),
        resolved: false,
        created_ns: 201,
        session_id: Some(sid_b),
        worktree_id: Some("wt-beta".to_owned()),
    })?;

    let all = store.list_diff_annotations(Some("src/lib.rs"))?;
    assert_eq!(all.len(), 2);
    let by_sess = store.list_diff_annotations_filtered(Some("src/lib.rs"), Some(&sid_a), None)?;
    assert_eq!(by_sess.len(), 1);
    assert_eq!(by_sess[0].body, "comment A");
    let by_wt = store.list_diff_annotations_filtered(None, None, Some("wt-beta"))?;
    assert_eq!(by_wt.len(), 1);
    assert_eq!(by_wt[0].body, "comment B");

    // Reopening a future schema version fails closed.
    drop(store);
    for future_ver in [KERNEL_SCHEMA_VERSION + 1, 99u32] {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch(&format!("PRAGMA user_version = {future_ver};"))?;
        drop(conn);
        assert!(KernelStore::open(&db_path).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
