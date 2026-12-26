#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Migration, backup, single-use nonce coupling, TTL reaping, and CRL revocation tests for
//! `KERNEL_V11_USER_VERSION = 11` (`ptc_checkpoints`, `CapFlags::PTC_V2`).

use rusqlite::{Connection, params};
use srx_store::{
    KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL, KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL,
    KERNEL_V3_DDL, KERNEL_V4_DDL, KERNEL_V5_DDL, KERNEL_V6_DDL, KERNEL_V7_DDL, KERNEL_V8_DDL,
    KERNEL_V9_DDL, KERNEL_V10_DDL, KERNEL_V10_USER_VERSION, KERNEL_V11_TABLE_COUNT,
    KERNEL_V11_USER_VERSION, KernelStore, PTC_CHECKPOINT_CAS_OWNER_KIND, PtcCheckpointRow,
    migration_backup_path_for,
};
use std::fs;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn sample_row(
    ckpt_byte: u8,
    sess_byte: u8,
    exec_id: u64,
    created_ns: i64,
    expires_ns: i64,
) -> PtcCheckpointRow {
    PtcCheckpointRow {
        checkpoint_id: [ckpt_byte; 16],
        session_id: [sess_byte; 16],
        exec_id,
        resume_seq: 1,
        cas_digest: [ckpt_byte.wrapping_add(0x40); 32],
        aead_nonce: [ckpt_byte; 12],
        approval_nonce: [ckpt_byte.wrapping_add(0x80); 32],
        head_oid: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        touched_digests_json: r#"{"src/lib.rs":"aa"}"#.to_owned(),
        created_ns,
        expires_ns,
        consumed_ns: None,
    }
}

fn cas_pin_exists(db_path: &std::path::Path, ckpt_id: &[u8; 16]) -> TestResult {
    let conn = Connection::open(db_path)?;
    let count: i64 = conn.query_row(
        "SELECT count(*) FROM cas_pins WHERE owner_kind = ?1 AND owner_id = ?2",
        params![PTC_CHECKPOINT_CAS_OWNER_KIND, ckpt_id.as_slice()],
        |r| r.get(0),
    )?;
    if count != 1 {
        return Err("expected cas_pin to exist".into());
    }
    Ok(())
}

fn cas_pin_count(
    db_path: &std::path::Path,
    ckpt_id: &[u8; 16],
) -> Result<i64, Box<dyn std::error::Error>> {
    let conn = Connection::open(db_path)?;
    let count: i64 = conn.query_row(
        "SELECT count(*) FROM cas_pins WHERE owner_kind = ?1 AND owner_id = ?2",
        params![PTC_CHECKPOINT_CAS_OWNER_KIND, ckpt_id.as_slice()],
        |r| r.get(0),
    )?;
    Ok(count)
}

#[test]
fn v10_to_v11_migration_creates_backup_and_enforces_checkpoint_lifecycle() -> TestResult {
    let dir = std::env::temp_dir().join(format!("srx-store-v11-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir)?;
    let db_path = dir.join("srx-kernel.db");

    {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch(&format!(
            "{KERNEL_V1_DDL}\n{KERNEL_V2_DDL}\n{KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL}\n{KERNEL_V3_DDL}\n{KERNEL_V4_DDL}\n{KERNEL_V5_DDL}\n{KERNEL_V6_DDL}\n{KERNEL_V7_DDL}\n{KERNEL_V8_DDL}\n{KERNEL_V9_DDL}\n{KERNEL_V10_DDL}\nPRAGMA user_version = {KERNEL_V10_USER_VERSION};"
        ))?;
        conn.execute(
            "INSERT INTO schema_meta (key, value) VALUES ('v10_marker', 'keep-v10')",
            [],
        )?;
    }

    let store = KernelStore::open(&db_path)?;
    assert_eq!(KERNEL_SCHEMA_VERSION, KERNEL_V11_USER_VERSION);
    assert_eq!(store.user_version()?, KERNEL_V11_USER_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V11_TABLE_COUNT);
    let bak = migration_backup_path_for(&db_path, KERNEL_V11_USER_VERSION);
    assert!(bak.is_file(), "missing v11 backup: {}", bak.display());

    // Insert high-bit u64 exec_id to confirm lossless roundtrip.
    let high_exec = u64::MAX - 7;
    let r1 = sample_row(0x11, 0xAA, high_exec, 1_000, 10_000);
    store.insert_ptc_checkpoint(&r1, 2, 1_000)?;
    cas_pin_exists(&db_path, &r1.checkpoint_id)?;
    assert_eq!(store.count_active_ptc_checkpoints(r1.session_id, 1_500)?, 1);

    let loaded = store
        .get_ptc_checkpoint(r1.checkpoint_id)?
        .ok_or("missing inserted checkpoint")?;
    assert_eq!(loaded, r1);

    // Per-session cap enforcement.
    let r2 = sample_row(0x12, 0xAA, 2, 1_100, 10_000);
    store.insert_ptc_checkpoint(&r2, 2, 1_100)?;
    let r3 = sample_row(0x13, 0xAA, 3, 1_200, 10_000);
    assert!(store.insert_ptc_checkpoint(&r3, 2, 1_200).is_err());

    // Wrong session or wrong nonce must fail closed without consuming.
    assert!(
        store
            .consume_ptc_checkpoint(r1.checkpoint_id, [0xBB; 16], r1.approval_nonce, 2_000)?
            .is_none()
    );
    assert!(
        store
            .consume_ptc_checkpoint(r1.checkpoint_id, r1.session_id, [0xCC; 32], 2_000)?
            .is_none()
    );
    // Expired consume fails closed.
    assert!(
        store
            .consume_ptc_checkpoint(r1.checkpoint_id, r1.session_id, r1.approval_nonce, 10_000)?
            .is_none()
    );

    // Valid consume succeeds once, records consumed_ns, and unpins CAS.
    let consumed = store
        .consume_ptc_checkpoint(r1.checkpoint_id, r1.session_id, r1.approval_nonce, 2_000)?
        .ok_or("expected valid consume")?;
    assert_eq!(consumed.consumed_ns, Some(2_000));
    assert_eq!(cas_pin_count(&db_path, &r1.checkpoint_id)?, 0);

    // Replay is rejected.
    assert!(
        store
            .consume_ptc_checkpoint(r1.checkpoint_id, r1.session_id, r1.approval_nonce, 2_001)?
            .is_none()
    );

    // Session revocation expires active checkpoints and returns their CAS digests.
    let revoked_digests = store.expire_session_ptc_checkpoints(r2.session_id, 3_000)?;
    assert_eq!(revoked_digests, vec![r2.cas_digest]);
    assert_eq!(store.count_active_ptc_checkpoints(r2.session_id, 3_000)?, 0);
    assert_eq!(cas_pin_count(&db_path, &r2.checkpoint_id)?, 0);

    // TTL reaper cleans up expired unconsumed checkpoints.
    let r_exp = sample_row(0x14, 0xDD, 4, 1_000, 2_500);
    let r_live = sample_row(0x15, 0xDD, 5, 1_000, 9_000);
    store.insert_ptc_checkpoint(&r_exp, 4, 1_000)?;
    store.insert_ptc_checkpoint(&r_live, 4, 1_000)?;
    assert_eq!(store.reap_expired_ptc_checkpoints(3_000)?, 1);
    assert_eq!(cas_pin_count(&db_path, &r_exp.checkpoint_id)?, 0);
    assert_eq!(cas_pin_count(&db_path, &r_live.checkpoint_id)?, 1);
    assert_eq!(
        store.count_active_ptc_checkpoints(r_live.session_id, 3_000)?,
        1
    );

    // Global CRL revocation expires remaining active checkpoints across sessions.
    let global_revoked = store.expire_all_ptc_checkpoints(3_500)?;
    assert_eq!(global_revoked, vec![r_live.cas_digest]);
    assert_eq!(
        store.count_active_ptc_checkpoints(r_live.session_id, 3_500)?,
        0
    );
    assert_eq!(cas_pin_count(&db_path, &r_live.checkpoint_id)?, 0);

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

#[test]
fn ptc_checkpoint_store_rejects_zero_negative_and_oversized_fields() -> TestResult {
    let dir = std::env::temp_dir().join(format!("srx-store-v11-val-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir)?;
    let store = KernelStore::open(&dir.join("srx-kernel.db"))?;
    let valid = sample_row(0x21, 0x22, 10, 1_000, 10_000);

    // Zero IDs, digests, and nonces.
    let mut bad_rows = Vec::new();
    let mut r = valid.clone();
    r.checkpoint_id = [0u8; 16];
    bad_rows.push(r);
    let mut r = valid.clone();
    r.session_id = [0u8; 16];
    bad_rows.push(r);
    let mut r = valid.clone();
    r.cas_digest = [0u8; 32];
    bad_rows.push(r);
    let mut r = valid.clone();
    r.aead_nonce = [0u8; 12];
    bad_rows.push(r);
    let mut r = valid.clone();
    r.approval_nonce = [0u8; 32];
    bad_rows.push(r);
    for bad in &bad_rows {
        assert!(store.insert_ptc_checkpoint(bad, 4, 1_000).is_err());
    }

    // Negative timestamps.
    assert!(store.insert_ptc_checkpoint(&valid, 4, -1).is_err());
    let mut neg_created = valid.clone();
    neg_created.created_ns = -5;
    assert!(store.insert_ptc_checkpoint(&neg_created, 4, 0).is_err());

    // Empty and oversized head_oid.
    let mut empty_head = valid.clone();
    empty_head.head_oid.clear();
    assert!(store.insert_ptc_checkpoint(&empty_head, 4, 1_000).is_err());
    let mut huge_head = valid.clone();
    huge_head.head_oid = "a".repeat(129);
    assert!(store.insert_ptc_checkpoint(&huge_head, 4, 1_000).is_err());

    // Oversized touched_digests_json.
    let mut huge_json = valid.clone();
    huge_json.touched_digests_json = "x".repeat(65 * 1024);
    assert!(store.insert_ptc_checkpoint(&huge_json, 4, 1_000).is_err());

    // Zero/negative args on consume fail closed.
    store.insert_ptc_checkpoint(&valid, 4, 1_000)?;
    assert!(
        store
            .consume_ptc_checkpoint([0u8; 16], valid.session_id, valid.approval_nonce, 2_000)?
            .is_none()
    );
    assert!(
        store
            .consume_ptc_checkpoint(valid.checkpoint_id, [0u8; 16], valid.approval_nonce, 2_000)?
            .is_none()
    );
    assert!(
        store
            .consume_ptc_checkpoint(valid.checkpoint_id, valid.session_id, [0u8; 32], 2_000)?
            .is_none()
    );
    assert!(
        store
            .consume_ptc_checkpoint(
                valid.checkpoint_id,
                valid.session_id,
                valid.approval_nonce,
                -1
            )?
            .is_none()
    );

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
