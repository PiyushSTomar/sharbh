#![forbid(unsafe_code)]

use rusqlite::Connection;
use srx_kernel::{
    AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, ConfigLayer,
    DefaultConfigResolver, DonorProfile, LeaseOrigin, MeshConfig, MeshPrivateScope, OutboxSeq,
    ResourceLeaseBroker, ResourcePriority, ResourceRequest, SlotDecision, WorkerId,
};
use srx_store::{
    AuditStore, KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V2_DDL,
    KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL, KERNEL_V3_DDL, KERNEL_V4_DDL, KERNEL_V5_DDL,
    KERNEL_V5_USER_VERSION, KERNEL_V6_DDL, KERNEL_V6_USER_VERSION, KERNEL_V11_TABLE_COUNT,
    KERNEL_V11_USER_VERSION, KernelStore, migration_backup_path_for,
};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn tmp_dir(label: &str) -> Result<std::path::PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-mesh-v7-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).map_err(|e| format!("create tmp dir: {e}"))?;
    Ok(dir)
}

fn gpu_req(holder_byte: u8, prio: ResourcePriority, gpu_bytes: u64, pid: u32) -> ResourceRequest {
    ResourceRequest {
        holder_id: WorkerId(Uuid::from_bytes([holder_byte; 16])),
        task_id: None,
        priority: prio,
        cpu_rss_bytes: 0,
        gpu_vram_bytes: gpu_bytes,
        codec_slots: 0,
        ttl_ns: 60_000_000_000,
        parent_grant_id: None,
        enqueued_ns: 1_000,
        pid: Some(pid),
        single_gpu_cap: true,
    }
}

#[test]
fn fresh_init_uses_v8_and_66_tables() -> Result<(), String> {
    let store = KernelStore::open_in_memory().map_err(|e| e.to_string())?;
    assert_eq!(KERNEL_SCHEMA_VERSION, KERNEL_V11_USER_VERSION);
    assert_eq!(
        store.user_version().map_err(|e| e.to_string())?,
        KERNEL_V11_USER_VERSION
    );
    assert_eq!(
        store.table_count().map_err(|e| e.to_string())?,
        KERNEL_V11_TABLE_COUNT
    );
    Ok(())
}

#[test]
fn v5_and_v6_migrations_create_pre_v8_bak_and_reject_downgrade() -> Result<(), String> {
    for (label, from_ver, ddl_extra) in [
        ("v5", KERNEL_V5_USER_VERSION, ""),
        ("v6", KERNEL_V6_USER_VERSION, KERNEL_V6_DDL),
    ] {
        let dir = tmp_dir(label)?;
        let db = dir.join("srx-kernel.db");
        {
            let conn = Connection::open(&db).map_err(|e| e.to_string())?;
            conn.execute_batch(&format!(
                "{KERNEL_V1_DDL}\n{KERNEL_V2_DDL}\n{KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL}\n{KERNEL_V3_DDL}\n{KERNEL_V4_DDL}\n{KERNEL_V5_DDL}\n{ddl_extra}\nPRAGMA user_version = {from_ver};"
            ))
            .map_err(|e| e.to_string())?;
        }
        let store = KernelStore::open(&db).map_err(|e| e.to_string())?;
        assert_eq!(
            store.user_version().map_err(|e| e.to_string())?,
            KERNEL_V11_USER_VERSION
        );
        assert_eq!(
            store.table_count().map_err(|e| e.to_string())?,
            KERNEL_V11_TABLE_COUNT
        );
        let bak = migration_backup_path_for(&db, KERNEL_V11_USER_VERSION);
        assert!(bak.exists(), "missing expected backup {}", bak.display());
        let _ = fs::remove_dir_all(&dir);
    }

    // Online downgrade (opening user_version = 12) must fail closed.
    let dir = tmp_dir("future")?;
    let db = dir.join("srx-kernel.db");
    {
        let _store = KernelStore::open(&db).map_err(|e| e.to_string())?;
        let conn = Connection::open(&db).map_err(|e| e.to_string())?;
        conn.execute_batch("PRAGMA user_version = 12;")
            .map_err(|e| e.to_string())?;
    }
    assert!(KernelStore::open(&db).is_err());
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn mesh_peer_trust_enforces_length_check_and_fk_restrict() -> Result<(), String> {
    let dir = tmp_dir("fk")?;
    let db = dir.join("srx-kernel.db");
    {
        let _store = KernelStore::open(&db).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(&db).map_err(|e| e.to_string())?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO paired_devices (device_id, node_id, surface_kind, role, paired_ns)
         VALUES (?1, ?2, 3, 1, 100)",
        rusqlite::params![&[1u8; 16][..], &[2u8; 32][..]],
    )
    .map_err(|e| e.to_string())?;

    // 15-byte device_id fails CHECK constraint.
    assert!(
        conn.execute(
            "INSERT INTO mesh_peer_trust (device_id, trust_tier, updated_ns) VALUES (?1, 1, 100)",
            rusqlite::params![&[1u8; 15][..]],
        )
        .is_err()
    );

    // Valid 16-byte row succeeds and blocks deleting paired_devices parent (ON DELETE RESTRICT).
    conn.execute(
        "INSERT INTO mesh_peer_trust (device_id, trust_tier, allow_compute, allow_infer, updated_ns)
         VALUES (?1, 1, 1, 1, 100)",
        rusqlite::params![&[1u8; 16][..]],
    )
    .map_err(|e| e.to_string())?;
    assert!(
        conn.execute(
            "DELETE FROM paired_devices WHERE device_id = ?1",
            rusqlite::params![&[1u8; 16][..]],
        )
        .is_err()
    );
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn request_slot_or_preempt_and_laptop_idle_gate_and_audit_mesh_event() -> Result<(), String> {
    let store = KernelStore::open_in_memory().map_err(|e| e.to_string())?;
    store.set_host_budget_bytes(32 * 1024 * 1024 * 1024);

    // Guest BackgroundIo GPU grant enters at lease_origin = PersonalMesh.
    let guest = match store
        .request_slot_or_preempt(
            &gpu_req(
                1,
                ResourcePriority::BackgroundIo,
                4 * 1024 * 1024 * 1024,
                4242,
            ),
            LeaseOrigin::PersonalMesh,
            1_000,
        )
        .map_err(|e| e.to_string())?
    {
        SlotDecision::Granted(g) => g,
        other => return Err(format!("expected Granted, got {other:?}")),
    };
    assert_eq!(guest.pid, Some(4242));

    // promote_aged_batch must NOT promote BackgroundIo (0) after 30s+.
    let promoted = store
        .promote_aged_batch(60_000_000_000)
        .map_err(|e| e.to_string())?;
    assert_eq!(promoted, 0);

    // Local heavy GPU request collides with guest row -> returns PreemptRequired without SIGKILL.
    match store
        .request_slot_or_preempt(
            &gpu_req(
                2,
                ResourcePriority::Foreground,
                4 * 1024 * 1024 * 1024,
                5151,
            ),
            LeaseOrigin::Local,
            2_000,
        )
        .map_err(|e| e.to_string())?
    {
        SlotDecision::PreemptRequired { victims } => {
            assert_eq!(victims.len(), 1);
            assert_eq!(victims[0].grant_id, guest.grant_id);
            assert_eq!(victims[0].pid, Some(4242));
        }
        other => return Err(format!("expected PreemptRequired, got {other:?}")),
    }

    // Release victim, switch budget to <= 16 GiB, grant local lease, verify guest GPU is denied.
    store
        .release_slot(guest.grant_id, 3_000)
        .map_err(|e| e.to_string())?;
    store.set_host_budget_bytes(16 * 1024 * 1024 * 1024);
    let local = store
        .request_slot_or_preempt(
            &gpu_req(
                3,
                ResourcePriority::Foreground,
                2 * 1024 * 1024 * 1024,
                6000,
            ),
            LeaseOrigin::Local,
            3_000,
        )
        .map_err(|e| e.to_string())?;
    assert!(matches!(local, SlotDecision::Granted(_)));
    let denied = store
        .request_slot_or_preempt(
            &gpu_req(
                4,
                ResourcePriority::BackgroundIo,
                2 * 1024 * 1024 * 1024,
                7000,
            ),
            LeaseOrigin::PersonalMesh,
            4_000,
        )
        .map_err(|e| e.to_string())?;
    assert!(matches!(denied, SlotDecision::Denied));

    // AuditCategory::MeshEvent round-trips in AuditStore (user_version = 1).
    let audit = AuditStore::open_in_memory(BreakerConfig::default()).map_err(|e| e.to_string())?;
    audit
        .append_idempotent(&AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::MeshEvent,
            actor: "srxd".to_owned(),
            payload_jcs: r#"{"bytes_transferred":0,"duration_ms":12,"event_kind":"preempt","hold_reason":"DonorPreempted","lease_origin":1,"peer_short_id":"peer1","transport_path":"lan"}"#.to_owned(),
            created_ns: 5_000,
        })
        .map_err(|e| e.to_string())?;
    let recent = audit
        .recent_events(10, Some(AuditCategory::MeshEvent))
        .map_err(|e| e.to_string())?;
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].category, AuditCategory::MeshEvent);

    // MeshConfig defaults and tighten-only merge rules.
    let defaults = MeshConfig::default();
    assert!(!defaults.enabled);
    assert_eq!(defaults.donor_profile, DonorProfile::Off);
    assert_eq!(defaults.private_scope, MeshPrivateScope::LocalOnly);
    assert!(
        DefaultConfigResolver::resolve_mesh_config(
            None,
            Some(r#"{"enabled":true}"#),
            true,
            None,
            None,
        )
        .is_err()
    );
    assert!(
        DefaultConfigResolver::resolve_mesh_config(
            None,
            Some(r#"{"private_scope":"personal-fleet"}"#),
            true,
            None,
            None,
        )
        .is_err()
    );
    let _ = ConfigLayer::UserGlobal;
    Ok(())
}

#[test]
fn guest_lease_hardening_guards_priority_spoof_ttl_revoking_and_preempt_scope() -> Result<(), String>
{
    let dir = tmp_dir("hardening")?;
    let db = dir.join("srx-kernel.db");
    let store = KernelStore::open(&db).map_err(|e| e.to_string())?;
    store.set_host_budget_bytes(16 * 1024 * 1024 * 1024);

    // Non-positive ttl_ns is denied.
    for bad_ttl in [0, -1] {
        let mut r = gpu_req(10, ResourcePriority::Foreground, 1024, 100);
        r.ttl_ns = bad_ttl;
        assert!(matches!(
            store
                .request_slot_or_preempt(&r, LeaseOrigin::Local, 1_000)
                .map_err(|e| e.to_string())?,
            SlotDecision::Denied
        ));
    }

    // Guest requesting Batch or Foreground priority is denied.
    for bad_prio in [ResourcePriority::Batch, ResourcePriority::Foreground] {
        let r = gpu_req(11, bad_prio, 1024, 101);
        assert!(matches!(
            store
                .request_slot_or_preempt(&r, LeaseOrigin::PersonalMesh, 1_000)
                .map_err(|e| e.to_string())?,
            SlotDecision::Denied
        ));
    }

    // Guest spoofing WORKER_ID_UI_EFFECTS cannot bypass single_gpu_cap mutex on heavy GPU (>512 MiB).
    let local_gpu = match store
        .request_slot_or_preempt(
            &gpu_req(12, ResourcePriority::Foreground, 1024 * 1024 * 1024, 200),
            LeaseOrigin::Local,
            1_000,
        )
        .map_err(|e| e.to_string())?
    {
        SlotDecision::Granted(g) => g,
        other => return Err(format!("expected local GPU grant, got {other:?}")),
    };
    let mut spoofed_guest = ResourceRequest {
        holder_id: srx_kernel::WORKER_ID_UI_EFFECTS,
        ..gpu_req(13, ResourcePriority::BackgroundIo, 1024 * 1024 * 1024, 201)
    };
    spoofed_guest.single_gpu_cap = true;
    store.set_host_budget_bytes(32 * 1024 * 1024 * 1024);
    assert!(matches!(
        store
            .request_slot_or_preempt(&spoofed_guest, LeaseOrigin::PersonalMesh, 1_000)
            .map_err(|e| e.to_string())?,
        SlotDecision::Denied
    ));

    // Laptop <= 16 GiB gate blocks guest GPU lease when local lease is in Revoking state.
    store.set_host_budget_bytes(16 * 1024 * 1024 * 1024);
    let _ = store
        .update_pressure(srx_kernel::PressureLevel::Critical, 1_500)
        .map_err(|e| e.to_string())?;
    assert!(matches!(
        store
            .request_slot_or_preempt(
                &gpu_req(14, ResourcePriority::BackgroundIo, 1024, 202),
                LeaseOrigin::PersonalMesh,
                1_600,
            )
            .map_err(|e| e.to_string())?,
        SlotDecision::Denied
    ));
    store
        .release_slot(local_gpu.grant_id, 2_000)
        .map_err(|e| e.to_string())?;

    // Local heavy GPU collision with another local heavy GPU lease must not evict CPU-only guest.
    store.set_host_budget_bytes(32 * 1024 * 1024 * 1024);
    let cpu_guest = ResourceRequest {
        holder_id: WorkerId(Uuid::from_bytes([15; 16])),
        task_id: None,
        priority: ResourcePriority::BackgroundIo,
        cpu_rss_bytes: 2 * 1024 * 1024 * 1024,
        gpu_vram_bytes: 0,
        codec_slots: 0,
        ttl_ns: 60_000_000_000,
        parent_grant_id: None,
        enqueued_ns: 2_000,
        pid: Some(300),
        single_gpu_cap: false,
    };
    let cpu_guest_grant = match store
        .request_slot_or_preempt(&cpu_guest, LeaseOrigin::PersonalMesh, 2_000)
        .map_err(|e| e.to_string())?
    {
        SlotDecision::Granted(g) => g,
        other => return Err(format!("expected CPU guest grant, got {other:?}")),
    };
    let local_heavy_1 = store
        .request_slot_or_preempt(
            &gpu_req(16, ResourcePriority::Foreground, 1024 * 1024 * 1024, 301),
            LeaseOrigin::Local,
            2_100,
        )
        .map_err(|e| e.to_string())?;
    assert!(matches!(local_heavy_1, SlotDecision::Granted(_)));
    let local_heavy_2 = store
        .request_slot_or_preempt(
            &gpu_req(17, ResourcePriority::Foreground, 1024 * 1024 * 1024, 302),
            LeaseOrigin::Local,
            2_200,
        )
        .map_err(|e| e.to_string())?;
    assert!(matches!(local_heavy_2, SlotDecision::Denied));

    // Local request exceeding total budget even after evicting all guests returns Denied.
    let huge_local = store
        .request_slot_or_preempt(
            &gpu_req(
                18,
                ResourcePriority::Foreground,
                32 * 1024 * 1024 * 1024,
                303,
            ),
            LeaseOrigin::Local,
            2_300,
        )
        .map_err(|e| e.to_string())?;
    assert!(matches!(huge_local, SlotDecision::Denied));

    // Guest row injected directly at Batch priority must never be promoted by promote_aged_batch.
    drop(store);
    {
        let conn = Connection::open(&db).map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE resource_grants SET effective_priority = 1 WHERE grant_id = ?1",
            rusqlite::params![cpu_guest_grant.grant_id.as_bytes().as_slice()],
        )
        .map_err(|e| e.to_string())?;
    }
    let reopened = KernelStore::open(&db).map_err(|e| e.to_string())?;
    assert_eq!(
        reopened
            .promote_aged_batch(90_000_000_000)
            .map_err(|e| e.to_string())?,
        0
    );
    drop(reopened);
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
