#![forbid(unsafe_code)]

use srx_proto::{
    CapFlags, ClientHello, EXT_TAG_MESH_JOB_CTX, EXT_TLV_MUST_UNDERSTAND, EgressTier, ExtTlvEntry,
    HandshakeAuth, RpcEnvelope, SocketPlane, decode_ext_tlv, encode_ext_tlv, rpc_kind,
};
use srxd::{DAEMON_PROTO_VERSION, DaemonRuntime};

fn sample_hello(client_caps: u64) -> ClientHello {
    ClientHello {
        plane: SocketPlane::Client,
        min_ver: DAEMON_PROTO_VERSION,
        max_ver: DAEMON_PROTO_VERSION,
        client_caps,
        client_nonce: [0x11; 32],
        auth: HandshakeAuth::OsPeerCredOnly,
    }
}

#[test]
fn handshake_intersects_client_caps_with_daemon_supported_caps() {
    let unknown_bit = 1u64 << 60;
    let requested = CapFlags::EXT_TLV_V1.bits()
        | CapFlags::PROXIMITY_V1.bits()
        | CapFlags::COMPUTE_MESH_V1.bits()
        | unknown_bit;
    let hello = sample_hello(requested);

    let (server_hello, _ready) = DaemonRuntime::handshake(&hello)
        .unwrap_or_else(|e| panic!("handshake failed unexpectedly: {e}"));

    assert_eq!(
        server_hello.session_caps,
        requested & DaemonRuntime::DAEMON_SUPPORTED_CAPS.bits()
    );
    assert_ne!(server_hello.session_caps & CapFlags::EXT_TLV_V1.bits(), 0);
    assert_eq!(
        server_hello.session_caps & CapFlags::COMPUTE_MESH_V1.bits(),
        0
    );
    assert_eq!(server_hello.session_caps & unknown_bit, 0);
}

#[test]
fn handshake_with_caps_negotiates_compute_mesh_when_enabled() {
    let requested = CapFlags::EXT_TLV_V1.bits() | CapFlags::COMPUTE_MESH_V1.bits();
    let hello = sample_hello(requested);
    let enabled = DaemonRuntime::DAEMON_SUPPORTED_CAPS | CapFlags::COMPUTE_MESH_V1;

    let (server_hello, _ready) = DaemonRuntime::handshake_with_caps(&hello, enabled)
        .unwrap_or_else(|e| panic!("handshake_with_caps failed: {e}"));

    assert_eq!(server_hello.session_caps, requested);
}

#[test]
fn decode_ext_tlv_rejects_unknown_must_understand_and_accepts_mesh_job_ctx() {
    let known = encode_ext_tlv(&[ExtTlvEntry {
        tag: EXT_TAG_MESH_JOB_CTX,
        flags: EXT_TLV_MUST_UNDERSTAND,
        value: vec![1, 2, 3, 4],
    }])
    .unwrap_or_else(|e| panic!("encode known tlv: {e}"));

    let decoded = decode_ext_tlv(&known, &[EXT_TAG_MESH_JOB_CTX])
        .unwrap_or_else(|e| panic!("decode known tlv: {e}"));
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].tag, EXT_TAG_MESH_JOB_CTX);
    assert_eq!(decoded[0].value, vec![1, 2, 3, 4]);

    let unknown = encode_ext_tlv(&[ExtTlvEntry {
        tag: 0x00FF,
        flags: EXT_TLV_MUST_UNDERSTAND,
        value: vec![9],
    }])
    .unwrap_or_else(|e| panic!("encode unknown tlv: {e}"));
    assert!(decode_ext_tlv(&unknown, &[EXT_TAG_MESH_JOB_CTX]).is_err());
}

#[test]
fn preempt_and_admit_local_kills_guest_pid_releases_row_and_starts_60s_cooldown()
-> Result<(), String> {
    use srx_kernel::{
        LeaseOrigin, ResourceLeaseBroker, ResourcePriority, ResourceRequest, SlotDecision, WorkerId,
    };
    use srx_store::KernelStore;
    use srxd::mesh::MeshSupervisor;
    use srxd::sup::{
        MESH_DONOR_COOLDOWN_SECS, MESH_PREEMPT_REAP_TIMEOUT_MS, kill_and_reap_pid_bounded,
    };
    use std::time::{Duration, Instant};

    let store = KernelStore::open_in_memory().map_err(|e| e.to_string())?;
    let gib = 1024 * 1024 * 1024u64;
    store.set_host_budget_bytes(32 * gib);
    let now_mono = Instant::now();
    let now_ns = 1_000_000_000_000i64;

    // Spawn a real harmless sleep process representing a guest srx-llm-local worker.
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .map_err(|e| format!("spawn sleep victim: {e}"))?;
    let victim_pid = child.id();

    let guest_req = ResourceRequest {
        holder_id: WorkerId(uuid::Uuid::from_bytes([0xA1; 16])),
        task_id: None,
        priority: ResourcePriority::BackgroundIo,
        cpu_rss_bytes: gib,
        gpu_vram_bytes: 8 * gib,
        codec_slots: 0,
        parent_grant_id: None,
        ttl_ns: 60_000_000_000,
        enqueued_ns: now_ns,
        pid: Some(victim_pid),
        single_gpu_cap: true,
    };
    let guest_grant = match store
        .request_slot_or_preempt(&guest_req, LeaseOrigin::PersonalMesh, now_ns)
        .map_err(|e| e.to_string())?
    {
        SlotDecision::Granted(g) => g,
        other => return Err(format!("expected guest grant, got {other:?}")),
    };

    let local_req = ResourceRequest {
        holder_id: WorkerId(uuid::Uuid::from_bytes([0xB2; 16])),
        task_id: None,
        priority: ResourcePriority::Interactive,
        cpu_rss_bytes: gib,
        gpu_vram_bytes: 8 * gib,
        codec_slots: 0,
        parent_grant_id: None,
        ttl_ns: 60_000_000_000,
        enqueued_ns: now_ns,
        pid: Some(std::process::id()),
        single_gpu_cap: true,
    };

    let mut msup = MeshSupervisor::new();
    let start = Instant::now();
    let decision = msup
        .preempt_and_admit_local(&store, &local_req, now_mono, now_ns, |victim| {
            let _ = child.kill();
            let _ = child.wait();
            victim
                .pid
                .is_some_and(|p| kill_and_reap_pid_bounded(p, MESH_PREEMPT_REAP_TIMEOUT_MS))
        })
        .map_err(|e| e.to_string())?;
    assert!(
        start.elapsed() <= Duration::from_millis(MESH_PREEMPT_REAP_TIMEOUT_MS),
        "preemption exceeded 500 ms reap budget"
    );
    assert!(matches!(decision, SlotDecision::Granted(_)));

    let active = store
        .list_active_grants(now_ns)
        .map_err(|e| e.to_string())?;
    assert!(
        active.iter().all(|g| g.grant_id != guest_grant.grant_id),
        "guest grant must be released after preemption"
    );

    assert!(msup.is_in_cooldown(now_mono, now_ns));
    assert!(msup.is_in_cooldown(
        now_mono + Duration::from_secs(MESH_DONOR_COOLDOWN_SECS - 1),
        now_ns + ((MESH_DONOR_COOLDOWN_SECS as i64 - 1) * 1_000_000_000),
    ));
    assert!(!msup.is_in_cooldown(
        now_mono + Duration::from_secs(MESH_DONOR_COOLDOWN_SECS + 1),
        now_ns + ((MESH_DONOR_COOLDOWN_SECS as i64 + 1) * 1_000_000_000),
    ));
    Ok(())
}

#[test]
fn verify_staged_blob_atomic_renames_before_hash_and_airgap_blocks_enable() -> Result<(), String> {
    use srx_proto::EgressTier;
    use srxd::mesh::{MeshSupervisor, verify_staged_blob_atomic};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let mut msup = MeshSupervisor::new();
    assert!(msup.enable(EgressTier::AirgapLocal, 1_000, None).is_err());
    assert!(!msup.enabled);
    assert!(msup.enable(EgressTier::LanVpnMesh, 2_000, None).is_ok());
    assert!(msup.enabled);
    msup.on_egress_change(EgressTier::AirgapLocal, 3_000, None);
    assert!(!msup.enabled);

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("srxd-mesh-stage-{}-{nanos}", std::process::id()));
    let staging = root.join("staging");
    let verified = root.join("verified");
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let payload = b"verified-mesh-blob-bytes";
    let expected = blake3::hash(payload).to_hex().to_string();
    let staged_ok = staging.join("ok.part");
    fs::write(&staged_ok, payload).map_err(|e| e.to_string())?;
    let dest = verify_staged_blob_atomic(&staged_ok, &verified, &expected)?;
    assert!(
        !staged_ok.exists(),
        "staged file must be renamed out before verification"
    );
    assert!(dest.exists());

    let staged_bad = staging.join("bad.part");
    fs::write(&staged_bad, b"tampered").map_err(|e| e.to_string())?;
    let bad_hex = "a".repeat(64);
    assert!(verify_staged_blob_atomic(&staged_bad, &verified, &bad_hex).is_err());
    assert!(!verified.join(format!("{bad_hex}.blob")).exists());

    let _ = fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn cuj_1_to_4_supervisor_lifecycle_and_exit_75_contract() -> Result<(), String> {
    use srx_proto::{
        DonorProfile, EgressTier, HOLD_EXIT_CODE, HoldReason, MeshHopTrailer, PressureLevel,
        rpc_kind,
    };
    use srxd::mesh::MeshSupervisor;
    use std::time::Instant;

    assert_eq!(HOLD_EXIT_CODE, 75);
    assert_eq!(rpc_kind::CMD_MESH_ENABLE, 0x0B00);
    assert_eq!(rpc_kind::CMD_MESH_HEARTBEAT, 0x0B0F);

    let mut msup = MeshSupervisor::new();
    // CUJ 4: AirgapLocal fails closed with 0 MiB RSS.
    assert!(msup.enable(EgressTier::AirgapLocal, 100, None).is_err());
    assert!(!msup.enabled);

    // CUJ 1: Enable under LanVpnMesh, inspect status, record hop trailer, explain job.
    assert!(msup.enable(EgressTier::LanVpnMesh, 200, None).is_ok());
    let status = msup.status_json(Instant::now(), 200, 1, 2);
    assert_eq!(status.get("enabled").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(
        status
            .get("donor_profile")
            .and_then(|v| serde_json::from_value::<DonorProfile>(v.clone()).ok()),
        Some(DonorProfile::Opportunistic)
    );
    msup.record_job_hop(
        "job-42",
        MeshHopTrailer {
            peer_short_id: "dsk01".to_owned(),
            transport_path: "DirectQuic".to_owned(),
            active_device: "metal".to_owned(),
            grammar_mode: "constrained".to_owned(),
            cas_sync_ms: 8,
            queue_ms: 1,
            net_rtt_us: 450,
            compute_ms: 120,
            pressure_level: PressureLevel::Nominal,
            abort_reason: Some(HoldReason::DonorPreempted),
        },
    );
    let explained = msup.explain_job("job-42");
    assert_eq!(
        explained
            .get("hops")
            .and_then(|v| v.as_array())
            .map(Vec::len),
        Some(1)
    );

    // CUJ 2: Pause and cooldown.
    let now_mono = Instant::now();
    assert!(msup.pause(7_200, now_mono, 300, None).is_ok());
    msup.start_cooldown(now_mono, 300);
    assert!(msup.is_in_cooldown(now_mono, 300));

    // Disable cleanly.
    let off = msup.disable(400, None);
    assert_eq!(off.get("enabled").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(off.get("iroh_rss_mib").and_then(|v| v.as_u64()), Some(0));
    Ok(())
}

#[test]
fn mesh_all_16_rpc_opcodes_end_to_end() -> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        CapacityProbeReq, LeaseOrigin, MeshPeerTrustUpdateReq, MeshTrustTier, TryReserveReq,
    };

    let state_dir = std::env::temp_dir().join(format!(
        "srxd-mesh-16-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let ws = state_dir.join("ws");
    std::fs::create_dir_all(&ws)?;

    // Default DaemonRuntime uses AirgapLocal -> verify fail-closed enable rejection.
    let cfg = srxd::DaemonConfig::zero_config(state_dir.clone(), ws.clone());
    let mut airgap_rt = DaemonRuntime::open(cfg)?;
    airgap_rt.axes.egress = EgressTier::AirgapLocal;
    let enable_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: rpc_kind::CMD_MESH_ENABLE,
        body_bytes: Vec::new(),
        ext_bytes: Vec::new(),
    };
    assert!(
        airgap_rt
            .handle_rpc(SocketPlane::Client, &enable_env)
            .is_err()
    );

    // Open a LanVpnMesh runtime and exercise all 16 opcodes (0x0B00..=0x0B0F).
    let state_dir2 = std::env::temp_dir().join(format!(
        "srxd-mesh-16-lan-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let ws2 = state_dir2.join("ws");
    std::fs::create_dir_all(&ws2)?;
    let cfg2 = srxd::DaemonConfig::zero_config(state_dir2.clone(), ws2);
    let mut rt = DaemonRuntime::open(cfg2)?;
    rt.axes.egress = EgressTier::LanVpnMesh;

    let call = |plane: SocketPlane, kind: u16, body: Vec<u8>| -> Result<serde_json::Value, _> {
        let env = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind,
            body_bytes: body,
            ext_bytes: Vec::new(),
        };
        let (bytes, _) = rt.handle_rpc(plane, &env)?;
        serde_json::from_slice::<serde_json::Value>(&bytes)
            .map_err(|e| srxd::DaemonError::Io(e.to_string()))
    };

    // 0x0B00 ENABLE + 0x0B02 STATUS
    assert_eq!(
        call(SocketPlane::Client, rpc_kind::CMD_MESH_ENABLE, vec![])?["enabled"],
        true
    );
    assert_eq!(
        call(SocketPlane::Client, rpc_kind::CMD_MESH_STATUS, vec![])?["enabled"],
        true
    );

    // 0x0B0E UPDATE_PEER_TRUST + 0x0B0D LIST_PEERS
    let peer_id = [0xAAu8; 16];
    let trust = MeshPeerTrustUpdateReq {
        device_id: peer_id,
        trust_tier: MeshTrustTier::PersonalFleet,
        allow_compute: true,
        allow_infer: true,
        max_cache_mib: 8192,
    };
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_UPDATE_PEER_TRUST,
            serde_json::to_vec(&trust)?
        )?["updated"],
        true
    );
    let peers = call(SocketPlane::Client, rpc_kind::CMD_MESH_LIST_PEERS, vec![])?;
    assert_eq!(peers["peers"].as_array().map(Vec::len), Some(1));
    assert_eq!(peers["peers"][0]["peer_short_id"], "aaaaaaaa");

    // 0x0B07 PROBE_PEERS
    let probe = CapacityProbeReq {
        probe_id: [0x11u8; 16],
        want_compute: true,
        want_infer: true,
        model_id: None,
        prefix_hash: None,
    };
    let probe_resp = call(
        SocketPlane::Client,
        rpc_kind::CMD_MESH_PROBE_PEERS,
        serde_json::to_vec(&probe)?,
    )?;
    assert_eq!(
        probe_resp["selected_peers"].as_array().map(Vec::len),
        Some(1)
    );

    // 0x0B08 TRY_RESERVE + 0x0B0F HEARTBEAT (Worker plane allowed)
    let lease_id = [0x22u8; 16];
    let res_req = TryReserveReq {
        lease_id,
        peer_device_id: peer_id,
        origin: LeaseOrigin::PersonalMesh,
        cpu_rss_bytes: 64 * 1024 * 1024,
        gpu_vram_bytes: 0,
        ttl_ms: 15_000,
        model_id: None,
    };
    let res_resp = call(
        SocketPlane::Worker,
        rpc_kind::CMD_MESH_TRY_RESERVE,
        serde_json::to_vec(&res_req)?,
    )?;
    assert_eq!(res_resp["granted"], true);
    let hb_resp = call(
        SocketPlane::Worker,
        rpc_kind::CMD_MESH_HEARTBEAT,
        serde_json::to_vec(&serde_json::json!({ "lease_id": lease_id }))?,
    )?;
    assert_eq!(hb_resp["acked"], true);

    // 0x0B0A SUBMIT_JOB + 0x0B0B STREAM_INFER + 0x0B05 EXPLAIN + 0x0B06 DIAG
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({ "job_id": "j-1" }))?
        )?["accepted"],
        true
    );
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({ "request_id": "r-1" }))?
        )?["accepted"],
        true
    );
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_EXPLAIN,
            serde_json::to_vec(&serde_json::json!({ "job_id": "j-1" }))?
        )?["hops"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_DIAG,
            serde_json::to_vec(&serde_json::json!({ "trace_id": "r-1" }))?
        )?["hops"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );

    // 0x0B0C VERIFY_STAGED_BLOB (Worker plane only)
    let staged = state_dir2.join("staged.bin");
    let payload = b"mesh-verified-payload";
    std::fs::write(&staged, payload)?;
    let expected = blake3::hash(payload).to_hex().to_string();
    let v_resp = call(
        SocketPlane::Worker,
        rpc_kind::CMD_MESH_VERIFY_STAGED_BLOB,
        serde_json::to_vec(&serde_json::json!({
            "staged_path": staged.to_string_lossy(),
            "expected_blake3_hex": expected,
        }))?,
    )?;
    assert!(v_resp["verified_path"].as_str().is_some());

    // 0x0B03 PAUSE + 0x0B04 EVICT + 0x0B09 CANCEL_LEASE + 0x0B01 DISABLE
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_PAUSE,
            serde_json::to_vec(&serde_json::json!({ "duration_secs": 30 }))?
        )?["paused_until_ns"]
            .as_i64()
            .is_some()
    );
    let evict_resp = call(SocketPlane::Client, rpc_kind::CMD_MESH_EVICT, vec![])?;
    assert_eq!(evict_resp["evicted"], true);
    assert_eq!(evict_resp["released_leases"].as_u64(), Some(1));
    assert_eq!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_CANCEL_LEASE,
            serde_json::to_vec(&serde_json::json!({ "lease_id": lease_id }))?
        )?["cancelled"],
        true
    );
    assert_eq!(
        call(SocketPlane::Client, rpc_kind::CMD_MESH_DISABLE, vec![])?["enabled"],
        false
    );

    // Worker plane rejected on Client-only mesh opcodes.
    assert!(call(SocketPlane::Worker, rpc_kind::CMD_MESH_LIST_PEERS, vec![]).is_err());
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_PROBE_PEERS,
            serde_json::to_vec(&probe)?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({ "job_id": "j-2" }))?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({ "request_id": "r-2" }))?
        )
        .is_err()
    );

    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&state_dir2);
    Ok(())
}

#[test]
fn mesh_supervisor_hydrates_persisted_peer_trust_across_daemon_restart()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{MeshPeerTrustUpdateReq, MeshTrustTier};
    let state_dir = std::env::temp_dir().join(format!(
        "srxd-mesh-hydrate-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let ws = state_dir.join("ws");
    std::fs::create_dir_all(&ws)?;
    let device_id = [0xCCu8; 16];
    let node_id = [0xDDu8; 32];

    {
        let cfg = srxd::DaemonConfig::zero_config(state_dir.clone(), ws.clone());
        let rt = DaemonRuntime::open(cfg)?;
        let conn = rusqlite::Connection::open(state_dir.join("srx-kernel.db"))?;
        conn.execute(
            "INSERT INTO paired_devices (device_id, node_id, surface_kind, role, paired_ns)
             VALUES (?1, ?2, 3, 1, 100)",
            rusqlite::params![&device_id[..], &node_id[..]],
        )?;
        let trust = MeshPeerTrustUpdateReq {
            device_id,
            trust_tier: MeshTrustTier::PersonalFleet,
            allow_compute: true,
            allow_infer: true,
            max_cache_mib: 8192,
        };
        let env = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind: rpc_kind::CMD_MESH_UPDATE_PEER_TRUST,
            body_bytes: serde_json::to_vec(&trust)?,
            ext_bytes: Vec::new(),
        };
        let (bytes, _) = rt.handle_rpc(SocketPlane::Client, &env)?;
        let resp: serde_json::Value = serde_json::from_slice(&bytes)?;
        assert_eq!(resp["updated"], true);
    }

    // Re-open daemon and confirm persisted peer trust is hydrated automatically.
    {
        let cfg = srxd::DaemonConfig::zero_config(state_dir.clone(), ws);
        let rt = DaemonRuntime::open(cfg)?;
        let list_env = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind: rpc_kind::CMD_MESH_LIST_PEERS,
            body_bytes: Vec::new(),
            ext_bytes: Vec::new(),
        };
        let (bytes, _) = rt.handle_rpc(SocketPlane::Client, &list_env)?;
        let resp: serde_json::Value = serde_json::from_slice(&bytes)?;
        let peers = resp["peers"]
            .as_array()
            .ok_or("missing peers array in CMD_MESH_LIST_PEERS response")?;
        assert_eq!(peers.len(), 1);
        assert_eq!(peers[0]["trust_tier"].as_u64(), Some(1));
        assert_eq!(peers[0]["max_cache_mib"].as_u64(), Some(8192));
    }

    let mut sup = srxd::mesh::MeshSupervisor::new();
    let res = sup.spawn_worker_if_present(
        std::path::Path::new("/nonexistent/srx-mesh"),
        &state_dir.join("store"),
        &state_dir.join("data"),
        &state_dir.join("staging"),
        &state_dir.join("worker.sock"),
        EgressTier::AirgapLocal,
        &[],
        false,
        None,
    );
    assert!(res.is_err());
    assert!(!sup.has_active_worker());

    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}

#[test]
fn mesh_supervisor_blocks_local_origin_spoofed_hb_flag_injection_and_hardlinks()
-> Result<(), String> {
    use srx_kernel::LeaseOrigin;
    use srx_proto::{EgressTier, HoldReason, TryReserveReq};
    use srx_store::KernelStore;
    use srxd::mesh::{MeshSupervisor, verify_staged_blob_atomic};
    use std::fs;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    let store = KernelStore::open_in_memory().map_err(|e| e.to_string())?;
    let policy = srx_policy::CedarPolicyEngine::new([0u8; 32]).map_err(|e| e.to_string())?;
    let mut sup = MeshSupervisor::new();
    let now_mono = Instant::now();
    let now_ns = 1_000_000_000_000i64;
    let _ = sup.enable(EgressTier::LanVpnMesh, now_ns, None)?;

    // try_reserve denies LeaseOrigin::Local, zero lease_id, and ttl_ms == 0.
    for bad_req in [
        TryReserveReq {
            lease_id: [0x11u8; 16],
            peer_device_id: [0x22u8; 16],
            origin: LeaseOrigin::Local,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 0,
            ttl_ms: 10_000,
            model_id: None,
        },
        TryReserveReq {
            lease_id: [0u8; 16],
            peer_device_id: [0x22u8; 16],
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 0,
            ttl_ms: 10_000,
            model_id: None,
        },
        TryReserveReq {
            lease_id: [0x11u8; 16],
            peer_device_id: [0x22u8; 16],
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 0,
            ttl_ms: 0,
            model_id: None,
        },
    ] {
        let resp = sup.try_reserve(
            &store,
            EgressTier::LanVpnMesh,
            srx_proto::SandboxTier::Tier2OsSandbox,
            &policy,
            bad_req,
            now_mono,
            now_ns,
            None,
        )?;
        assert!(!resp.granted);
        assert_eq!(resp.hold_reason, Some(HoldReason::PolicyDenied));
    }

    // record_heartbeat returns acked=false for unknown/zero lease IDs; cancel_lease rejects zero.
    assert_eq!(sup.record_heartbeat([0u8; 16], now_ns)["acked"], false);
    assert_eq!(sup.record_heartbeat([0x99u8; 16], now_ns)["acked"], false);
    assert!(sup.cancel_lease(&store, [0u8; 16], now_ns, None).is_err());

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("srxd-mesh-hard-{}-{nanos}", std::process::id()));
    let store_dir = root.join("store");
    let data_dir = root.join("data");
    let staging = root.join("staging");
    let verified = root.join("verified");
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let fake_bin = root.join("srx-mesh");
    fs::write(&fake_bin, b"stub").map_err(|e| e.to_string())?;

    // Flag injection, all-zero peer hex, and tensor_sock without enable_tensor rejected.
    assert!(
        sup.spawn_worker_if_present(
            &fake_bin,
            &store_dir,
            &data_dir,
            &staging,
            &root.join("w.sock"),
            EgressTier::LanVpnMesh,
            &["--enable-tensor".to_owned()],
            false,
            None,
        )
        .is_err()
    );
    assert!(
        sup.spawn_worker_if_present(
            &fake_bin,
            &store_dir,
            &data_dir,
            &staging,
            &root.join("w.sock"),
            EgressTier::LanVpnMesh,
            &["00".repeat(32)],
            false,
            None,
        )
        .is_err()
    );
    assert!(
        sup.spawn_worker_if_present(
            &fake_bin,
            &store_dir,
            &data_dir,
            &staging,
            &root.join("w.sock"),
            EgressTier::LanVpnMesh,
            &[],
            false,
            Some(&root.join("t.sock")),
        )
        .is_err()
    );

    // All-zero digest and pre-existing destination blob rejected.
    let staged_ok = staging.join("ok.part");
    let payload = b"mesh-hardening-blob";
    fs::write(&staged_ok, payload).map_err(|e| e.to_string())?;
    assert!(verify_staged_blob_atomic(&staged_ok, &verified, &"00".repeat(32)).is_err());

    let expected = blake3::hash(payload).to_hex().to_string();
    fs::create_dir_all(&verified).map_err(|e| e.to_string())?;
    fs::write(verified.join(format!("{expected}.blob")), b"existing").map_err(|e| e.to_string())?;
    assert!(verify_staged_blob_atomic(&staged_ok, &verified, &expected).is_err());
    assert!(staged_ok.exists());

    #[cfg(unix)]
    {
        // Symlink bin_path and staging_dir rejected.
        let sym_bin = root.join("sym-mesh");
        std::os::unix::fs::symlink(&fake_bin, &sym_bin).map_err(|e| e.to_string())?;
        assert!(
            sup.spawn_worker_if_present(
                &sym_bin,
                &store_dir,
                &data_dir,
                &staging,
                &root.join("w.sock"),
                EgressTier::LanVpnMesh,
                &[],
                false,
                None,
            )
            .is_err()
        );
        let sym_staging = root.join("sym-staging");
        std::os::unix::fs::symlink(&staging, &sym_staging).map_err(|e| e.to_string())?;
        assert!(
            sup.spawn_worker_if_present(
                &fake_bin,
                &store_dir,
                &data_dir,
                &sym_staging,
                &root.join("w.sock"),
                EgressTier::LanVpnMesh,
                &[],
                false,
                None,
            )
            .is_err()
        );
        let sym_tensor = root.join("sym-tensor.sock");
        std::os::unix::fs::symlink(root.join("target.sock"), &sym_tensor)
            .map_err(|e| e.to_string())?;
        assert!(
            sup.spawn_worker_if_present(
                &fake_bin,
                &store_dir,
                &data_dir,
                &staging,
                &root.join("w.sock"),
                EgressTier::LanVpnMesh,
                &[],
                true,
                Some(&sym_tensor),
            )
            .is_err()
        );
        let sym_spec = root.join("sym-spec.sock");
        std::os::unix::fs::symlink(root.join("target-spec.sock"), &sym_spec)
            .map_err(|e| e.to_string())?;
        assert!(srxd::mesh::validate_spec_sock_path(&sym_spec).is_err());
        assert!(
            srxd::mesh::validate_spec_sock_path(std::path::Path::new("../escape.sock")).is_err()
        );
        assert!(
            sup.spawn_worker_with_sockets(
                &fake_bin,
                &store_dir,
                &data_dir,
                &staging,
                &root.join("w.sock"),
                EgressTier::LanVpnMesh,
                &[],
                false,
                None,
                Some(&sym_spec),
            )
            .is_err()
        );

        // Hardlinked staged blob (nlink > 1) rejected before entering verified_dir.
        let hl_payload = b"hardlinked-blob-bytes";
        let hl_expected = blake3::hash(hl_payload).to_hex().to_string();
        let hl_src = staging.join("hl.part");
        let hl_alias = staging.join("hl.alias");
        fs::write(&hl_src, hl_payload).map_err(|e| e.to_string())?;
        fs::hard_link(&hl_src, &hl_alias).map_err(|e| e.to_string())?;
        assert!(verify_staged_blob_atomic(&hl_src, &verified, &hl_expected).is_err());
        assert!(!verified.join(format!("{hl_expected}.blob")).exists());
    }

    let _ = fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn mesh_worker_plane_bridges_capacity_probe_and_lease_gated_job_and_infer()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_kernel::LeaseOrigin;
    use srx_proto::{CapacityProbeReq, CapacityProbeResp, DonorProfile, TryReserveReq};

    let state_dir = std::env::temp_dir().join(format!(
        "srxd-mesh-worker-bridge-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let ws = state_dir.join("ws");
    std::fs::create_dir_all(&ws)?;
    let cfg = srxd::DaemonConfig::zero_config(state_dir.clone(), ws);
    let mut rt = DaemonRuntime::open(cfg)?;
    rt.axes.egress = EgressTier::LanVpnMesh;

    let call = |plane: SocketPlane, kind: u16, body: Vec<u8>| -> Result<serde_json::Value, _> {
        let env = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind,
            body_bytes: body,
            ext_bytes: Vec::new(),
        };
        let (bytes, _) = rt.handle_rpc(plane, &env)?;
        serde_json::from_slice::<serde_json::Value>(&bytes)
            .map_err(|e| srxd::DaemonError::Io(e.to_string()))
    };

    let probe = CapacityProbeReq {
        probe_id: [0x51u8; 16],
        want_compute: true,
        want_infer: true,
        model_id: None,
        prefix_hash: None,
    };
    let probe_body = serde_json::to_vec(&probe)?;

    // 1. Disabled mesh rejects worker CapacityProbe.
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_PROBE_PEERS,
            probe_body.clone()
        )
        .is_err()
    );

    // 2. Enable mesh validates optional tensor_sock against enable_tensor and symlinks.
    let clean_tensor_sock = state_dir.join("tensor.sock");
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_ENABLE,
            serde_json::to_vec(&serde_json::json!({
                "enable_tensor": false,
                "tensor_sock": clean_tensor_sock.to_string_lossy(),
            }))?
        )
        .is_err()
    );
    #[cfg(unix)]
    {
        let sym_tensor_sock = state_dir.join("sym-tensor.sock");
        std::os::unix::fs::symlink(&clean_tensor_sock, &sym_tensor_sock)?;
        assert!(
            call(
                SocketPlane::Client,
                rpc_kind::CMD_MESH_ENABLE,
                serde_json::to_vec(&serde_json::json!({
                    "enable_tensor": true,
                    "tensor_sock": sym_tensor_sock.to_string_lossy(),
                }))?
            )
            .is_err()
        );
    }
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_ENABLE,
            serde_json::to_vec(&serde_json::json!({
                "enable_tensor": true,
                "tensor_sock": clean_tensor_sock.to_string_lossy(),
            }))?
        )?["enabled"],
        true
    );

    // 3. Worker CapacityProbe returns live CapacityProbeResp respecting battery/pressure posture.
    let probe_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: rpc_kind::CMD_MESH_PROBE_PEERS,
        body_bytes: probe_body.clone(),
        ext_bytes: Vec::new(),
    };
    let (probe_bytes, _) = rt.handle_rpc(SocketPlane::Worker, &probe_env)?;
    let probe_resp: CapacityProbeResp = serde_json::from_slice(&probe_bytes)?;
    assert_eq!(probe_resp.probe_id, probe.probe_id);
    let host_health = srxd::mesh::probe_donor_health();
    if host_health.memory_pressure_elevated || host_health.on_battery == Some(true) {
        assert_eq!(probe_resp.donor_profile, DonorProfile::Off);
        assert_eq!(probe_resp.free_ram_mib, 0);
    } else {
        assert_ne!(probe_resp.donor_profile, DonorProfile::Off);
        if host_health.total_ram_mib.is_some() {
            assert!(probe_resp.free_ram_mib > 0);
        } else {
            assert_eq!(probe_resp.free_ram_mib, 0);
        }
    }

    // 4. Worker JobSubmit and StreamInfer fail without active lease_id.
    let lease_id = [0x62u8; 16];
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({ "job_id": "wb-job-1" }))?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({ "job_id": "wb-job-1", "lease_id": lease_id }))?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({ "request_id": "wb-req-1" }))?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(
                &serde_json::json!({ "request_id": "wb-req-1", "lease_id": lease_id })
            )?
        )
        .is_err()
    );

    // 5. Unregistered peer is denied; register paired peer trust, reserve lease, then JobSubmit and StreamInfer succeed.
    let unreg_reserve = TryReserveReq {
        lease_id: [0x63u8; 16],
        peer_device_id: [0x74u8; 16],
        origin: LeaseOrigin::PersonalMesh,
        cpu_rss_bytes: 1024,
        gpu_vram_bytes: 0,
        ttl_ms: 15_000,
        model_id: None,
    };
    let unreg_resp = call(
        SocketPlane::Worker,
        rpc_kind::CMD_MESH_TRY_RESERVE,
        serde_json::to_vec(&unreg_reserve)?,
    )?;
    assert_eq!(unreg_resp["granted"], false);
    assert_eq!(unreg_resp["hold_reason"], "PolicyDenied");

    let peer_trust = srx_proto::MeshPeerTrustUpdateReq {
        device_id: [0x73u8; 16],
        trust_tier: srx_proto::MeshTrustTier::PersonalFleet,
        allow_compute: true,
        allow_infer: true,
        max_cache_mib: 4096,
    };
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_UPDATE_PEER_TRUST,
            serde_json::to_vec(&peer_trust)?
        )?["updated"],
        true
    );
    let reserve = TryReserveReq {
        lease_id,
        peer_device_id: [0x73u8; 16],
        origin: LeaseOrigin::PersonalMesh,
        cpu_rss_bytes: 1024,
        gpu_vram_bytes: 0,
        ttl_ms: 15_000,
        model_id: None,
    };
    assert_eq!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_TRY_RESERVE,
            serde_json::to_vec(&reserve)?
        )?["granted"],
        true
    );
    assert_eq!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({ "job_id": "wb-job-1", "lease_id": lease_id }))?
        )?["accepted"],
        true
    );
    assert_eq!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(
                &serde_json::json!({ "request_id": "wb-req-1", "lease_id": lease_id })
            )?
        )?["accepted"],
        true
    );
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_EXPLAIN,
            serde_json::to_vec(&serde_json::json!({ "job_id": "wb-job-1" }))?
        )?["hops"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_EXPLAIN,
            serde_json::to_vec(&serde_json::json!({ "job_id": "wb-req-1" }))?
        )?["hops"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );

    // 6. Pause donor -> worker CapacityProbe reports 0 MiB and DonorProfile::Off.
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_PAUSE,
            serde_json::to_vec(&serde_json::json!({ "duration_secs": 60 }))?
        )
        .is_ok()
    );
    let (paused_bytes, _) = rt.handle_rpc(SocketPlane::Worker, &probe_env)?;
    let paused_resp: CapacityProbeResp = serde_json::from_slice(&paused_bytes)?;
    assert_eq!(paused_resp.free_ram_mib, 0);
    assert_eq!(paused_resp.donor_profile, DonorProfile::Off);

    // 7. Cancel lease -> subsequent worker JobSubmit and StreamInfer fail closed.
    assert_eq!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_CANCEL_LEASE,
            serde_json::to_vec(&serde_json::json!({ "lease_id": lease_id }))?
        )?["cancelled"],
        true
    );
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({ "job_id": "wb-job-2", "lease_id": lease_id }))?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(
                &serde_json::json!({ "request_id": "wb-req-2", "lease_id": lease_id })
            )?
        )
        .is_err()
    );

    // 8. CMD_MESH_LIST_PEERS remains strictly Client-only.
    let list_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: rpc_kind::CMD_MESH_LIST_PEERS,
        body_bytes: Vec::new(),
        ext_bytes: Vec::new(),
    };
    assert!(matches!(
        rt.handle_rpc(SocketPlane::Worker, &list_env),
        Err(srxd::DaemonError::UnauthorizedPlane(
            rpc_kind::CMD_MESH_LIST_PEERS
        ))
    ));

    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}

#[test]
fn mesh_rpcs_enforce_cedar_inv_15a_to_15e_and_fail_closed_tier1()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_kernel::LeaseOrigin;
    use srx_proto::{MeshPeerTrustUpdateReq, MeshTrustTier, SandboxTier, TryReserveReq};
    use srxd::mesh::enforceable_donor_sandbox_tier;

    assert_eq!(
        enforceable_donor_sandbox_tier(SandboxTier::Tier1MicroVm),
        SandboxTier::Tier2OsSandbox
    );
    assert_eq!(
        enforceable_donor_sandbox_tier(SandboxTier::Tier2OsSandbox),
        SandboxTier::Tier2OsSandbox
    );
    assert_eq!(
        enforceable_donor_sandbox_tier(SandboxTier::Tier3WorktreeOnly),
        SandboxTier::Tier3WorktreeOnly
    );

    let state_dir = std::env::temp_dir().join(format!(
        "srxd-mesh-cedar-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let ws = state_dir.join("ws");
    std::fs::create_dir_all(&ws)?;

    // Configure LanVpnMesh + Tier1MicroVm; runtime must still fail closed on TeamPeer compute.
    let mut cfg = srxd::DaemonConfig::zero_config(state_dir.clone(), ws.clone());
    cfg.cli_overrides_jcs = Some(r#"{"egress":"LanVpnMesh","sandbox":"Tier1MicroVm"}"#.to_owned());
    let rt = DaemonRuntime::open(cfg)?;

    let call = |plane: SocketPlane, kind: u16, body: Vec<u8>| {
        let env = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind,
            body_bytes: body,
            ext_bytes: Vec::new(),
        };
        let (bytes, _) = rt.handle_rpc(plane, &env)?;
        serde_json::from_slice::<serde_json::Value>(&bytes)
            .map_err(|e| srxd::DaemonError::Io(e.to_string()))
    };

    assert_eq!(
        call(SocketPlane::Client, rpc_kind::CMD_MESH_ENABLE, vec![])?["enabled"],
        true
    );

    // inv-15e: unregistered peer denied on try_reserve, submit_job, and stream_infer.
    let unknown_peer = [0x99u8; 16];
    let unknown_reserve = TryReserveReq {
        lease_id: [0x01u8; 16],
        peer_device_id: unknown_peer,
        origin: LeaseOrigin::PersonalMesh,
        cpu_rss_bytes: 1024,
        gpu_vram_bytes: 0,
        ttl_ms: 15_000,
        model_id: None,
    };
    let unknown_resp = call(
        SocketPlane::Worker,
        rpc_kind::CMD_MESH_TRY_RESERVE,
        serde_json::to_vec(&unknown_reserve)?,
    )?;
    assert_eq!(unknown_resp["granted"], false);
    assert_eq!(unknown_resp["hold_reason"], "PolicyDenied");
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({
                "job_id": "cedar-unknown-job",
                "peer_device_id": unknown_peer,
            }))?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({
                "request_id": "cedar-unknown-infer",
                "peer_device_id": unknown_peer,
            }))?
        )
        .is_err()
    );

    // Register TeamPeer with allow_compute=true and allow_infer=true.
    let team_peer = [0xB1u8; 16];
    call(
        SocketPlane::Client,
        rpc_kind::CMD_MESH_UPDATE_PEER_TRUST,
        serde_json::to_vec(&MeshPeerTrustUpdateReq {
            device_id: team_peer,
            trust_tier: MeshTrustTier::TeamPeer,
            allow_compute: true,
            allow_infer: true,
            max_cache_mib: 1024,
        })?,
    )?;

    // Origin-tier spoofing denied (TeamPeer claiming PersonalMesh).
    let spoof_resp = call(
        SocketPlane::Worker,
        rpc_kind::CMD_MESH_TRY_RESERVE,
        serde_json::to_vec(&TryReserveReq {
            lease_id: [0x02u8; 16],
            peer_device_id: team_peer,
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 0,
            ttl_ms: 15_000,
            model_id: None,
        })?,
    )?;
    assert_eq!(spoof_resp["granted"], false);
    assert_eq!(spoof_resp["hold_reason"], "PolicyDenied");

    // inv-15b + fail-closed Tier1MicroVm: TeamPeer may reserve TeamMesh & infer, NOT compute.
    let team_lease = [0x03u8; 16];
    let team_reserve = call(
        SocketPlane::Worker,
        rpc_kind::CMD_MESH_TRY_RESERVE,
        serde_json::to_vec(&TryReserveReq {
            lease_id: team_lease,
            peer_device_id: team_peer,
            origin: LeaseOrigin::TeamMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 0,
            ttl_ms: 15_000,
            model_id: None,
        })?,
    )?;
    assert_eq!(team_reserve["granted"], true);
    assert_eq!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({
                "request_id": "cedar-team-infer",
                "lease_id": team_lease,
            }))?
        )?["accepted"],
        true
    );
    assert!(
        call(
            SocketPlane::Worker,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({
                "job_id": "cedar-team-job-w",
                "lease_id": team_lease,
            }))?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({
                "job_id": "cedar-team-job-c",
                "peer_device_id": team_peer,
            }))?
        )
        .is_err()
    );

    // Register PersonalFleet peer for inv-15c tests.
    let personal_peer = [0xA1u8; 16];
    call(
        SocketPlane::Client,
        rpc_kind::CMD_MESH_UPDATE_PEER_TRUST,
        serde_json::to_vec(&MeshPeerTrustUpdateReq {
            device_id: personal_peer,
            trust_tier: MeshTrustTier::PersonalFleet,
            allow_compute: true,
            allow_infer: true,
            max_cache_mib: 4096,
        })?,
    )?;

    // inv-15c: LocalPrivate denied by default, allowed with personal-fleet + PersonalMeshSupervised,
    // and still denied for TeamPeer even with opt-in fields set.
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({
                "request_id": "cedar-priv-default",
                "peer_device_id": personal_peer,
                "is_local_private": true,
            }))?
        )
        .is_err()
    );
    assert_eq!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({
                "request_id": "cedar-priv-ok",
                "peer_device_id": personal_peer,
                "is_local_private": true,
                "private_scope": "personal-fleet",
                "runtime_class": "PersonalMeshSupervised",
            }))?
        )?["accepted"],
        true
    );
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({
                "request_id": "cedar-priv-team",
                "peer_device_id": team_peer,
                "is_local_private": true,
                "private_scope": "personal-fleet",
                "runtime_class": "PersonalMeshSupervised",
            }))?
        )
        .is_err()
    );

    // inv-15d: PersonalFleet with allow_compute=false and allow_infer=false denied everywhere.
    let disabled_peer = [0xA2u8; 16];
    call(
        SocketPlane::Client,
        rpc_kind::CMD_MESH_UPDATE_PEER_TRUST,
        serde_json::to_vec(&MeshPeerTrustUpdateReq {
            device_id: disabled_peer,
            trust_tier: MeshTrustTier::PersonalFleet,
            allow_compute: false,
            allow_infer: false,
            max_cache_mib: 0,
        })?,
    )?;
    let disabled_resp = call(
        SocketPlane::Worker,
        rpc_kind::CMD_MESH_TRY_RESERVE,
        serde_json::to_vec(&TryReserveReq {
            lease_id: [0x04u8; 16],
            peer_device_id: disabled_peer,
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 0,
            ttl_ms: 15_000,
            model_id: None,
        })?,
    )?;
    assert_eq!(disabled_resp["granted"], false);
    assert_eq!(disabled_resp["hold_reason"], "PolicyDenied");
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_SUBMIT_JOB,
            serde_json::to_vec(&serde_json::json!({
                "job_id": "cedar-disabled-job",
                "peer_device_id": disabled_peer,
            }))?
        )
        .is_err()
    );
    assert!(
        call(
            SocketPlane::Client,
            rpc_kind::CMD_MESH_STREAM_INFER,
            serde_json::to_vec(&serde_json::json!({
                "request_id": "cedar-disabled-infer",
                "peer_device_id": disabled_peer,
            }))?
        )
        .is_err()
    );

    drop(rt);

    // inv-15a: AirgapLocal denies try_reserve even with a trusted peer.
    let airgap_dir = state_dir.join("airgap");
    let airgap_ws = airgap_dir.join("ws");
    std::fs::create_dir_all(&airgap_ws)?;
    let mut airgap_cfg = srxd::DaemonConfig::zero_config(airgap_dir, airgap_ws);
    airgap_cfg.cli_overrides_jcs = Some(r#"{"egress":"AirgapLocal"}"#.to_owned());
    let airgap_rt = DaemonRuntime::open(airgap_cfg)?;
    let airgap_reserve_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: rpc_kind::CMD_MESH_TRY_RESERVE,
        body_bytes: serde_json::to_vec(&TryReserveReq {
            lease_id: [0x05u8; 16],
            peer_device_id: personal_peer,
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 0,
            ttl_ms: 15_000,
            model_id: None,
        })?,
        ext_bytes: Vec::new(),
    };
    let (bytes, _) = airgap_rt.handle_rpc(SocketPlane::Worker, &airgap_reserve_env)?;
    let airgap_resp: serde_json::Value = serde_json::from_slice(&bytes)?;
    assert_eq!(airgap_resp["granted"], false);
    assert_eq!(airgap_resp["hold_reason"], "PolicyDenied");

    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}

#[test]
fn mesh_heartbeat_ttl_reaps_stale_leases_and_releases_kernel_grants()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_kernel::{LeaseOrigin, ResourceLeaseBroker};
    use srx_proto::{MeshPeerTrustUpdateReq, MeshTrustTier, SandboxTier, TryReserveReq};
    use srx_store::KernelStore;
    use srxd::mesh::{MESH_HEARTBEAT_TTL_MS, MeshSupervisor};
    use std::time::Instant;

    let store = KernelStore::open_in_memory().map_err(|e| e.to_string())?;
    store.set_host_budget_bytes(32 * 1024 * 1024 * 1024);
    let policy = srx_policy::CedarPolicyEngine::new([0u8; 32]).map_err(|e| e.to_string())?;
    let mut sup = MeshSupervisor::new();
    let t0_mono = Instant::now();
    let t0_ns = 1_000_000_000_000i64;
    let peer = [0xD1u8; 16];
    let _ = sup.enable(EgressTier::LanVpnMesh, t0_ns, None)?;
    sup.update_peer_trust(
        MeshPeerTrustUpdateReq {
            device_id: peer,
            trust_tier: MeshTrustTier::PersonalFleet,
            allow_compute: true,
            allow_infer: true,
            max_cache_mib: 4096,
        },
        t0_ns,
        None,
    );

    let lease1 = [0xE1u8; 16];
    let r1 = sup.try_reserve(
        &store,
        EgressTier::LanVpnMesh,
        SandboxTier::Tier2OsSandbox,
        &policy,
        TryReserveReq {
            lease_id: lease1,
            peer_device_id: peer,
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 1024,
            ttl_ms: 60_000,
            model_id: None,
        },
        t0_mono,
        t0_ns,
        None,
    )?;
    assert!(r1.granted);

    // Within TTL: lease active and heartbeat refreshes deadline.
    let t10 = t0_ns + 10_000_000_000;
    assert!(sup.has_active_lease_at(lease1, t10));
    let hb_ok = sup.record_heartbeat(lease1, t10);
    assert_eq!(hb_ok["acked"], true);
    assert_eq!(hb_ok["ttl_ms"], MESH_HEARTBEAT_TTL_MS);

    // Past 15 s since t10: lease inactive and heartbeat reports expired=true.
    let t26 = t10 + 16_000_000_000;
    assert!(!sup.has_active_lease_at(lease1, t26));
    let hb_exp = sup.record_heartbeat(lease1, t26);
    assert_eq!(hb_exp["acked"], false);
    assert_eq!(hb_exp["expired"], true);

    // Cancel or reap releases the actual KernelStore grant_id row.
    let t30 = t0_ns + 30_000_000_000;
    let store2 = KernelStore::open_in_memory().map_err(|e| e.to_string())?;
    store2.set_host_budget_bytes(32 * 1024 * 1024 * 1024);
    let lease2 = [0xE2u8; 16];
    let r2 = sup.try_reserve(
        &store2,
        EgressTier::LanVpnMesh,
        SandboxTier::Tier2OsSandbox,
        &policy,
        TryReserveReq {
            lease_id: lease2,
            peer_device_id: peer,
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 1024,
            ttl_ms: 60_000,
            model_id: None,
        },
        t0_mono,
        t30,
        None,
    )?;
    assert!(r2.granted);
    let t46 = t30 + 16_000_000_000;
    assert_eq!(store2.list_active_grants(t46)?.len(), 1);
    assert_eq!(sup.reap_expired_leases(Some(&store2), t46, None), 1);
    assert!(sup.lease_peer(lease2).is_none());
    assert_eq!(store2.list_active_grants(t46)?.len(), 0);

    // Freed GPU capacity can be immediately reserved again.
    let lease3 = [0xE3u8; 16];
    let r3 = sup.try_reserve(
        &store2,
        EgressTier::LanVpnMesh,
        SandboxTier::Tier2OsSandbox,
        &policy,
        TryReserveReq {
            lease_id: lease3,
            peer_device_id: peer,
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 1024,
            ttl_ms: 60_000,
            model_id: None,
        },
        t0_mono,
        t46,
        None,
    )?;
    assert!(r3.granted);

    // Storeless reap enqueues the grant ID so the next reap with Some(store) releases it.
    let t62 = t46 + 16_000_000_000;
    assert_eq!(store2.list_active_grants(t62)?.len(), 1);
    assert_eq!(sup.reap_expired_leases(None, t62, None), 1);
    assert_eq!(store2.list_active_grants(t62)?.len(), 1);
    assert_eq!(sup.reap_expired_leases(Some(&store2), t62, None), 0);
    assert_eq!(store2.list_active_grants(t62)?.len(), 0);
    Ok(())
}

#[test]
fn mesh_serve_inference_shard_gate_enforces_cedar_inv_15f() -> Result<(), Box<dyn std::error::Error>>
{
    use srx_proto::{DonorProfile, MeshPeerTrustUpdateReq, MeshTrustTier, SandboxTier};
    use srxd::mesh::{MeshShardPolicyOpts, MeshSupervisor};
    use std::time::Instant;

    let policy = srx_policy::CedarPolicyEngine::new([0u8; 32]).map_err(|e| e.to_string())?;
    let mut sup = MeshSupervisor::new();
    let now_mono = Instant::now();
    let now_ns = 1_000_000_000_000i64;
    let _ = sup.enable(EgressTier::LanVpnMesh, now_ns, None)?;
    sup.donor_profile = DonorProfile::Dedicated;

    let personal_ok = [0xF1u8; 16];
    let personal_no_infer = [0xF2u8; 16];
    let team_peer = [0xF3u8; 16];
    let unknown_peer = [0xF4u8; 16];
    for entry in [
        MeshPeerTrustUpdateReq {
            device_id: personal_ok,
            trust_tier: MeshTrustTier::PersonalFleet,
            allow_compute: true,
            allow_infer: true,
            max_cache_mib: 8192,
        },
        MeshPeerTrustUpdateReq {
            device_id: personal_no_infer,
            trust_tier: MeshTrustTier::PersonalFleet,
            allow_compute: true,
            allow_infer: false,
            max_cache_mib: 8192,
        },
        MeshPeerTrustUpdateReq {
            device_id: team_peer,
            trust_tier: MeshTrustTier::TeamPeer,
            allow_compute: true,
            allow_infer: true,
            max_cache_mib: 4096,
        },
    ] {
        sup.update_peer_trust(entry, now_ns, None);
    }

    let ok_opts = MeshShardPolicyOpts {
        shard_id: "shard-0-16",
        link_wired: true,
        rtt_us: 1_200,
        bandwidth_mbps: 10_000,
    };
    assert_eq!(
        sup.serve_inference_shard_gate(
            EgressTier::LanVpnMesh,
            SandboxTier::Tier2OsSandbox,
            &policy,
            true,
            Some(personal_ok),
            ok_opts,
            now_mono,
            now_ns,
            None,
        )?["accepted"],
        true
    );
    assert_eq!(
        sup.serve_inference_shard_gate(
            EgressTier::LanVpnMesh,
            SandboxTier::Tier2OsSandbox,
            &policy,
            false,
            Some(personal_ok),
            ok_opts,
            now_mono,
            now_ns,
            None,
        )?["accepted"],
        true
    );

    // Denied cases: TeamPeer, wifi, rtt 2001, bw 4999, allow_infer=false, unknown peer.
    for (peer, opts) in [
        (team_peer, ok_opts),
        (
            personal_ok,
            MeshShardPolicyOpts {
                link_wired: false,
                ..ok_opts
            },
        ),
        (
            personal_ok,
            MeshShardPolicyOpts {
                rtt_us: 2_001,
                ..ok_opts
            },
        ),
        (
            personal_ok,
            MeshShardPolicyOpts {
                bandwidth_mbps: 4_999,
                ..ok_opts
            },
        ),
        (personal_no_infer, ok_opts),
        (unknown_peer, ok_opts),
        (
            personal_ok,
            MeshShardPolicyOpts {
                rtt_us: -1,
                ..ok_opts
            },
        ),
        (
            personal_ok,
            MeshShardPolicyOpts {
                bandwidth_mbps: 0,
                ..ok_opts
            },
        ),
        (
            personal_ok,
            MeshShardPolicyOpts {
                shard_id: "",
                ..ok_opts
            },
        ),
        (
            personal_ok,
            MeshShardPolicyOpts {
                shard_id: "shard\u{202E}0",
                ..ok_opts
            },
        ),
        (
            personal_ok,
            MeshShardPolicyOpts {
                shard_id: "shard\u{E0041}0",
                ..ok_opts
            },
        ),
    ] {
        assert!(
            sup.serve_inference_shard_gate(
                EgressTier::LanVpnMesh,
                SandboxTier::Tier2OsSandbox,
                &policy,
                true,
                Some(peer),
                opts,
                now_mono,
                now_ns,
                None,
            )
            .is_err()
        );
    }

    // Denied when donor profile is Opportunistic.
    sup.donor_profile = DonorProfile::Opportunistic;
    assert!(
        sup.serve_inference_shard_gate(
            EgressTier::LanVpnMesh,
            SandboxTier::Tier2OsSandbox,
            &policy,
            true,
            Some(personal_ok),
            ok_opts,
            now_mono,
            now_ns,
            None,
        )
        .is_err()
    );

    // Denied under AirgapLocal (which also disables supervisor).
    sup.donor_profile = DonorProfile::Dedicated;
    assert!(
        sup.serve_inference_shard_gate(
            EgressTier::AirgapLocal,
            SandboxTier::Tier2OsSandbox,
            &policy,
            true,
            Some(personal_ok),
            ok_opts,
            now_mono,
            now_ns,
            None,
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn mesh_enable_and_spawn_forbid_tensor_under_internet_relay()
-> Result<(), Box<dyn std::error::Error>> {
    use srxd::mesh::MeshSupervisor;

    let state_dir = std::env::temp_dir().join(format!(
        "srxd-mesh-wan-tensor-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let ws = state_dir.join("ws");
    std::fs::create_dir_all(&ws)?;

    let mut cfg = srxd::DaemonConfig::zero_config(state_dir.clone(), ws);
    cfg.cli_overrides_jcs = Some(r#"{"egress":"InternetRelay"}"#.to_owned());
    let rt = DaemonRuntime::open(cfg)?;

    let tensor_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: rpc_kind::CMD_MESH_ENABLE,
        body_bytes: serde_json::to_vec(&serde_json::json!({ "enable_tensor": true }))?,
        ext_bytes: Vec::new(),
    };
    assert!(matches!(
        rt.handle_rpc(SocketPlane::Client, &tensor_env),
        Err(srxd::DaemonError::BadRequest(_))
    ));

    let non_tensor_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: rpc_kind::CMD_MESH_ENABLE,
        body_bytes: serde_json::to_vec(&serde_json::json!({ "enable_tensor": false }))?,
        ext_bytes: Vec::new(),
    };
    let (bytes, _) = rt.handle_rpc(SocketPlane::Client, &non_tensor_env)?;
    let resp: serde_json::Value = serde_json::from_slice(&bytes)?;
    assert_eq!(resp["enabled"], true);

    let mut sup = MeshSupervisor::new();
    let spawn_res = sup.spawn_worker_with_sockets(
        std::path::Path::new("/nonexistent/srx-mesh"),
        &state_dir.join("store"),
        &state_dir.join("data"),
        &state_dir.join("staging"),
        &state_dir.join("worker.sock"),
        EgressTier::InternetRelay,
        &[],
        true,
        None,
        None,
    );
    assert!(spawn_res.is_err());

    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}
