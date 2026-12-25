#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `v4 -> v5` plugin trust migration, `HolisticCheckpoint`
//! reconciliation, `run_orphan_gc` digest protection, 5-fault/60s quarantine, and
//! `AuditCategory::PluginEvent` outbox relay into frozen `srx-audit.db`.

use rusqlite::Connection;
use srx_kernel::{
    AuditCategory, AuditLedger, BreakerConfig, CheckpointCoordinator, ContentDigest, OutboxRelay,
};
use srx_proto::{PluginCrlState, PluginLifecycleState, PluginRevocationTargetKind, TrustRank};
use srx_store::{
    AuditStore, HYPERPLAN_CAS_PIN_TTL_NS, KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL,
    KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL, KERNEL_V3_DDL, KERNEL_V4_DDL, KERNEL_V4_USER_VERSION,
    KERNEL_V11_TABLE_COUNT, KERNEL_V11_USER_VERSION, KernelStore, MIGRATION_BACKUP_HOLD_NS,
    PluginInstalledRecord, PluginRepoApprovalRecord, PluginRevocationRecord, PluginTapRecord,
    SqliteOutboxRelay, migration_backup_path, migration_backup_path_for,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir =
        std::env::temp_dir().join(format!("srx-store-v5-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn seed_v4_db(db_path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(&format!(
        "{KERNEL_V1_DDL}\n{KERNEL_V2_DDL}\n{KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL}\n{KERNEL_V3_DDL}\n{KERNEL_V4_DDL}\nPRAGMA user_version = {KERNEL_V4_USER_VERSION};"
    ))?;
    conn.execute(
        "INSERT INTO schema_meta (key, value) VALUES ('v4_marker', 'keep-v4')",
        [],
    )?;
    Ok(())
}

#[test]
fn v4_to_v5_backup_boot_gate_and_rollback() -> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("boot-gate")?;
    let db_path = dir.join("srx-kernel.db");
    let bak_path = migration_backup_path(&db_path);
    assert_eq!(
        bak_path,
        migration_backup_path_for(&db_path, KERNEL_V11_USER_VERSION)
    );
    seed_v4_db(&db_path)?;

    let t0 = 7_000_000_000_000i64;
    let store = KernelStore::open_at(&db_path, t0)?;
    assert_eq!(store.user_version()?, KERNEL_SCHEMA_VERSION);
    assert_eq!(store.table_count()?, KERNEL_V11_TABLE_COUNT);
    assert!(bak_path.is_file());
    assert!(!store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS - 1)?);
    assert!(store.finalize_migration_backup(t0 + MIGRATION_BACKUP_HOLD_NS)?);
    assert!(!bak_path.exists());

    // Conflicting table forces v4->v5 rollback and restores v4 backup intact.
    let bad_db = dir.join("srx-kernel-bad.db");
    seed_v4_db(&bad_db)?;
    {
        let conn = Connection::open(&bad_db)?;
        conn.execute_batch("CREATE TABLE plugins_installed (bad INTEGER) STRICT;")?;
    }
    assert!(KernelStore::open_at(&bad_db, t0).is_err());
    let conn = Connection::open(&bad_db)?;
    let ver: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    assert_eq!(ver, KERNEL_V4_USER_VERSION);
    let marker: String = conn.query_row(
        "SELECT value FROM schema_meta WHERE key = 'v4_marker'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(marker, "keep-v4");

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn v5_plugin_lifecycle_revocation_quarantine_gc_and_audit_relay()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("plugin-ops")?;
    let kernel_path = dir.join("srx-kernel.db");
    let audit_path = dir.join("srx-audit.db");
    let store = KernelStore::open(&kernel_path)?;
    let audit = AuditStore::open(&audit_path, BreakerConfig::default())?;
    let t0 = 10_000_000_000_000i64;
    let digest_hex = "aa".repeat(32);
    let digest_str = format!("blake3:{digest_hex}");
    let digest_bytes = [0xaau8; 32];
    let other_digest_bytes = [0xbbu8; 32];
    let repo_hash = [0x11u8; 32];

    // Tap CRL evaluation: None -> UnboundLocal, missing -> Stale, fresh -> Fresh, expired -> Stale.
    assert_eq!(
        store.evaluate_plugin_crl_state(None, t0)?,
        PluginCrlState::UnboundLocal
    );
    assert_eq!(
        store.evaluate_plugin_crl_state(Some("sharbh-hub"), t0)?,
        PluginCrlState::Stale
    );
    store.upsert_plugin_tap(&PluginTapRecord {
        tap_id: "sharbh-hub".to_owned(),
        root_version: 1,
        snapshot_version: 2,
        timestamp_version: 3,
        crl_epoch: 10,
        last_verified_ns: t0,
        crl_expires_ns: t0 + 100,
        trust_root_sha256: "sha256:cc".to_owned(),
    })?;
    assert_eq!(
        store.evaluate_plugin_crl_state(Some("sharbh-hub"), t0 + 50)?,
        PluginCrlState::Fresh
    );
    assert_eq!(
        store.evaluate_plugin_crl_state(Some("sharbh-hub"), t0 + 101)?,
        PluginCrlState::Stale
    );

    // Install repo plugin + approval + CAS pins.
    store.upsert_plugin_installed(
        &PluginInstalledRecord {
            plugin_id: "acme/lint".to_owned(),
            bundle_cas_digest: digest_str.clone(),
            manifest_jcs_sha256: "sha256:12".to_owned(),
            scope: "TrustedRepoHead".to_owned(),
            state: PluginLifecycleState::Active,
            trust_rank: TrustRank::VerifiedArtifact,
            license_spdx: "MIT".to_owned(),
            source_uri: "https://example.invalid/lint".to_owned(),
            tap_id: Some("sharbh-hub".to_owned()),
            signer_key_pin: Some("ed25519:pin1".to_owned()),
            transpiler_meta_jcs: None,
            installed_ns: t0,
            updated_ns: t0,
        },
        "operator",
        t0,
    )?;
    store.upsert_plugin_repo_approval(
        &PluginRepoApprovalRecord {
            repo_root_hash: repo_hash,
            plugin_id: "acme/lint".to_owned(),
            bundle_cas_digest: digest_str.clone(),
            capability_set_sha256: "sha256:34".to_owned(),
            signer_key_pin: Some("ed25519:pin1".to_owned()),
            approval_surface: "Cli".to_owned(),
            approved_by: "operator".to_owned(),
            approved_ns: t0,
        },
        t0,
    )?;

    // run_orphan_gc protects active plugin digest but removes unrelated stale pin.
    let stale_ts = t0;
    let gc_now = t0 + HYPERPLAN_CAS_PIN_TTL_NS + 1;
    store.pin_cas_owner(
        ContentDigest(digest_bytes),
        "hyperplan_run",
        Uuid::now_v7(),
        stale_ts,
    )?;
    store.pin_cas_owner(
        ContentDigest(other_digest_bytes),
        "hyperplan_run",
        Uuid::now_v7(),
        stale_ts,
    )?;
    let gc = store.run_orphan_gc(gc_now)?;
    assert_eq!(gc.removed_cas_blobs, 1);
    assert_eq!(gc.skipped_active, 1);

    // 5 faults within 60s quarantines plugin; clear_plugin_quarantine restores Active.
    for i in 0..4 {
        let (_h, q) =
            store.record_plugin_fault("acme/lint", &digest_str, "crash", t0 + i * 1_000_000_000)?;
        assert!(!q);
    }
    let (h5, q5) =
        store.record_plugin_fault("acme/lint", &digest_str, "crash-5", t0 + 59_000_000_000)?;
    assert!(q5);
    assert_eq!(h5.crash_count, 5);
    assert_eq!(
        store.get_plugin_installed("acme/lint")?.map(|r| r.state),
        Some(PluginLifecycleState::Quarantined)
    );
    store.clear_plugin_quarantine("acme/lint", "operator", t0 + 60_000_000_000)?;
    assert_eq!(
        store.get_plugin_installed("acme/lint")?.map(|r| r.state),
        Some(PluginLifecycleState::Active)
    );

    // Checkpoint restore reconcile demotes mismatched lock digest to Dormant.
    let mut head_lock = BTreeMap::new();
    head_lock.insert(
        "acme/lint".to_owned(),
        format!("blake3:{}", "ff".repeat(32)),
    );
    let rec =
        store.reconcile_plugins_after_checkpoint_restore(repo_hash, &head_lock, t0 + 70_000_000)?;
    assert_eq!(rec.demoted_dormant_count, 1);
    assert_eq!(
        store.get_plugin_installed("acme/lint")?.map(|r| r.state),
        Some(PluginLifecycleState::Dormant)
    );

    // BundleDigest revocation rejects expires_ns and rejects epoch regression.
    assert!(
        store
            .upsert_plugin_revocation(
                &PluginRevocationRecord {
                    target_kind: PluginRevocationTargetKind::BundleDigest,
                    target_value: digest_str.clone(),
                    epoch: 5,
                    reason: "bad".to_owned(),
                    tap_id: "sharbh-hub".to_owned(),
                    revoked_at_ns: t0,
                    expires_ns: Some(t0 + 10),
                },
                "operator",
                t0,
            )
            .is_err()
    );
    let rev_count = store.upsert_plugin_revocation(
        &PluginRevocationRecord {
            target_kind: PluginRevocationTargetKind::BundleDigest,
            target_value: digest_str.clone(),
            epoch: 5,
            reason: "compromised".to_owned(),
            tap_id: "sharbh-hub".to_owned(),
            revoked_at_ns: t0,
            expires_ns: None,
        },
        "operator",
        t0,
    )?;
    assert_eq!(rev_count, 1);
    assert!(
        store
            .upsert_plugin_revocation(
                &PluginRevocationRecord {
                    target_kind: PluginRevocationTargetKind::BundleDigest,
                    target_value: digest_str.clone(),
                    epoch: 4,
                    reason: "rollback".to_owned(),
                    tap_id: "sharbh-hub".to_owned(),
                    revoked_at_ns: t0,
                    expires_ns: None,
                },
                "operator",
                t0,
            )
            .is_err()
    );
    assert!(store.is_plugin_revoked("acme/lint", &digest_str, None, t0)?);
    assert_eq!(
        store.get_plugin_installed("acme/lint")?.map(|r| r.state),
        Some(PluginLifecycleState::Revoked)
    );
    assert!(
        store
            .transition_plugin_state("acme/lint", PluginLifecycleState::Active, "operator", t0)
            .is_err()
    );

    // Outbox relay mirrors PluginEvent rows into frozen srx-audit.db (7 tables, 14 triggers).
    let relay = SqliteOutboxRelay::new(&store, &audit);
    let drained = relay.drain_batch(100, t0)?;
    assert!(drained >= 1);
    let plugin_events = audit.recent_events(50, Some(AuditCategory::PluginEvent))?;
    assert!(!plugin_events.is_empty());
    assert_eq!(audit.table_count()?, 7);
    assert_eq!(audit.trigger_count()?, 14);
    assert!(audit.verify_chain(1, None)? >= drained);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn sync_verified_hub_tap_revokes_matching_plugins_and_blocks_rollback()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        TufRevocationMetadata, TufRoleDelegation, TufRootMetadata, TufSnapshotMetadata,
        TufTimestampMetadata,
    };

    let dir = temp_dir("tap-sync")?;
    let store = KernelStore::open(&dir.join("srx-kernel.db"))?;
    let t0 = 1_800_000_000_000_000_000i64;
    let rev_digest = "ab".repeat(32);

    store.upsert_plugin_installed(
        &PluginInstalledRecord {
            plugin_id: "acme/by-signer".to_owned(),
            bundle_cas_digest: format!("blake3:{}", "11".repeat(32)),
            manifest_jcs_sha256: format!("sha256:{}", "22".repeat(32)),
            scope: "UserGlobal".to_owned(),
            state: PluginLifecycleState::Active,
            trust_rank: TrustRank::VerifiedArtifact,
            license_spdx: "MIT".to_owned(),
            source_uri: "https://hub.sharbh.dev/p1".to_owned(),
            tap_id: Some("sharbh-hub".to_owned()),
            signer_key_pin: Some("bad-key-1".to_owned()),
            transpiler_meta_jcs: None,
            installed_ns: t0,
            updated_ns: t0,
        },
        "operator",
        t0,
    )?;
    store.upsert_plugin_installed(
        &PluginInstalledRecord {
            plugin_id: "acme/by-digest".to_owned(),
            bundle_cas_digest: format!("blake3:{}", "33".repeat(32)),
            manifest_jcs_sha256: format!("sha256:{rev_digest}"),
            scope: "UserGlobal".to_owned(),
            state: PluginLifecycleState::Active,
            trust_rank: TrustRank::VerifiedArtifact,
            license_spdx: "MIT".to_owned(),
            source_uri: "https://hub.sharbh.dev/p2".to_owned(),
            tap_id: Some("sharbh-hub".to_owned()),
            signer_key_pin: None,
            transpiler_meta_jcs: None,
            installed_ns: t0,
            updated_ns: t0,
        },
        "operator",
        t0,
    )?;

    let role = TufRoleDelegation {
        threshold: 1,
        key_ids: vec!["k1".to_owned()],
    };
    let root = TufRootMetadata {
        schema_version: 1,
        version: 2,
        expires_utc_secs: 2_000_000_000,
        keys: BTreeMap::new(),
        root: role.clone(),
        timestamp: role.clone(),
        snapshot: role.clone(),
        revocation: role,
        targets: BTreeMap::new(),
    };
    let ts = TufTimestampMetadata {
        version: 3,
        expires_utc_secs: 2_000_000_000,
        snapshot_version: 4,
        snapshot_sha256: "cc".repeat(32),
        revocation_epoch: 5,
    };
    let snap = TufSnapshotMetadata {
        version: 4,
        expires_utc_secs: 2_000_000_000,
        targets_versions: BTreeMap::new(),
        revocation_epoch: 5,
        revocation_sha256: "dd".repeat(32),
        display_shards: Vec::new(),
    };
    let rev = TufRevocationMetadata {
        epoch: 5,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: vec!["bad-key-1".to_owned()],
        revoked_manifest_sha256s: vec![rev_digest],
    };

    let report = store.sync_verified_hub_tap(
        "sharbh-hub",
        "sha256:root",
        &root,
        &ts,
        &snap,
        &rev,
        "operator",
        t0,
    )?;
    assert_eq!(report.revocations_applied, 2);
    assert_eq!(report.plugins_revoked, 2);
    assert_eq!(
        store.evaluate_plugin_crl_state(Some("sharbh-hub"), t0)?,
        PluginCrlState::Fresh
    );
    assert_eq!(
        store
            .get_plugin_installed("acme/by-signer")?
            .map(|r| r.state),
        Some(PluginLifecycleState::Revoked)
    );
    assert_eq!(
        store
            .get_plugin_installed("acme/by-digest")?
            .map(|r| r.state),
        Some(PluginLifecycleState::Revoked)
    );

    // Lower crl_epoch must fail closed.
    let mut older_rev = rev;
    older_rev.epoch = 4;
    assert!(
        store
            .sync_verified_hub_tap(
                "sharbh-hub",
                "sha256:root",
                &root,
                &ts,
                &snap,
                &older_rev,
                "operator",
                t0 + 1,
            )
            .is_err()
    );

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn plugin_store_rejects_bidi_control_and_oversized_fields() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = temp_dir("hardening")?;
    let store = KernelStore::open(&dir.join("srx-kernel.db"))?;
    let t0 = 1_800_000_000_000_000_000i64;
    let base_rec = PluginInstalledRecord {
        plugin_id: "acme/clean".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "aa".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "bb".repeat(32)),
        scope: "UserGlobal".to_owned(),
        state: PluginLifecycleState::Dormant,
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "https://hub.sharbh.dev/acme/clean".to_owned(),
        tap_id: None,
        signer_key_pin: None,
        transpiler_meta_jcs: None,
        installed_ns: t0,
        updated_ns: t0,
    };

    for bad_id in ["acme/\u{202E}evil", "acme/bad\nname", "acme/bad\0null"] {
        let mut r = base_rec.clone();
        r.plugin_id = bad_id.to_owned();
        assert!(store.upsert_plugin_installed(&r, "operator", t0).is_err());
    }
    let mut long_uri = base_rec;
    long_uri.source_uri = format!("https://hub.sharbh.dev/{}", "a".repeat(2048));
    assert!(
        store
            .upsert_plugin_installed(&long_uri, "operator", t0)
            .is_err()
    );

    let bad_approval = PluginRepoApprovalRecord {
        repo_root_hash: [7u8; 32],
        plugin_id: "acme/clean".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "aa".repeat(32)),
        capability_set_sha256: format!("sha256:{}", "cc".repeat(32)),
        signer_key_pin: None,
        approval_surface: "Cli\nSpoof".to_owned(),
        approved_by: "operator".to_owned(),
        approved_ns: t0,
    };
    assert!(
        store
            .upsert_plugin_repo_approval(&bad_approval, t0)
            .is_err()
    );

    let bad_rev = PluginRevocationRecord {
        target_kind: PluginRevocationTargetKind::PluginId,
        target_value: "acme/clean".to_owned(),
        epoch: 1,
        reason: "bad\u{202E}reason".to_owned(),
        tap_id: "sharbh-hub".to_owned(),
        revoked_at_ns: t0,
        expires_ns: None,
    };
    assert!(
        store
            .upsert_plugin_revocation(&bad_rev, "operator", t0)
            .is_err()
    );

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
