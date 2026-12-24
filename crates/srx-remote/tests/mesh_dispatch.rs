#![forbid(unsafe_code)]

//! Integration tests for `srx-remote` mesh dispatch ranking, `DeterministicTarArchive`,
//! `cache_ledger` LRU eviction, `TeamPeer` verify guards, retry bounds, and hop trailers.

use srx_proto::{
    CapacityProbeReq, CapacityProbeResp, DEFAULT_MESH_PROBE_TIMEOUT_MS, DonorProfile, HoldReason,
    MeshHopTrailer, MeshTrustTier, PressureLevel, SandboxTier, ToolchainCapabilityManifest,
    TransferCaps,
};
use srx_remote::{
    ArchiveEntry, CargoOffloadPlan, DEFAULT_MESH_CACHE_QUOTA_BYTES, DeterministicTarArchive,
    FederatedDispatchRouter, MESH_CACHE_OWNER_MARKER, MeshRetryTracker, PeerProbeCandidate,
    PeerRateLimiter, RemoteError, check_donor_ram_prefilter, compute_mesh_cache_key,
    encode_hop_trailer, plan_mesh_cache_lru_eviction, prepare_team_verify_payload,
    verify_toolchain_parity,
};
use srx_store::{CacheLedgerRecord, KernelStore};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn sample_toolchain(os: &str, arch: &str, target: &str) -> ToolchainCapabilityManifest {
    ToolchainCapabilityManifest {
        target_triple: target.to_owned(),
        os: os.to_owned(),
        arch: arch.to_owned(),
        rustc_semver: "1.100.0".to_owned(),
        installed_targets: vec![target.to_owned()],
        xcode_sdk: None,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
    }
}

fn sample_candidate(
    peer_id: &str,
    free_ram_mib: u32,
    free_vram_mib: u32,
    trust_tier: MeshTrustTier,
    prefix_warm: bool,
    rtt_ms: u32,
    cooldown_remaining_ms: u32,
) -> PeerProbeCandidate {
    PeerProbeCandidate {
        peer_id: peer_id.to_owned(),
        probe_resp: CapacityProbeResp {
            probe_id: [1u8; 16],
            free_ram_mib,
            free_vram_mib,
            gpu_backend: "metal".to_owned(),
            donor_profile: DonorProfile::Dedicated,
            pressure_level: PressureLevel::Nominal,
            cooldown_remaining_ms,
            prefix_warm,
        },
        toolchain: Some(sample_toolchain("macos", "aarch64", "aarch64-apple-darwin")),
        trust_tier,
        rtt_ms,
        last_used_ns: 100,
    }
}

fn compute_tar_checksum(hdr: &[u8; 512]) -> u32 {
    hdr.iter()
        .enumerate()
        .map(|(idx, &b)| {
            if (148..156).contains(&idx) {
                u32::from(b' ')
            } else {
                u32::from(b)
            }
        })
        .sum()
}

fn build_raw_tar_with_typeflag(name: &str, typeflag: u8) -> Vec<u8> {
    let mut hdr = [0u8; 512];
    hdr[..name.len()].copy_from_slice(name.as_bytes());
    hdr[100..108].copy_from_slice(b"0000644\0");
    hdr[108..116].copy_from_slice(b"0000000\0");
    hdr[116..124].copy_from_slice(b"0000000\0");
    hdr[124..136].copy_from_slice(b"00000000000\0");
    hdr[136..148].copy_from_slice(b"00000000000\0");
    hdr[148..156].fill(b' ');
    hdr[156] = typeflag;
    hdr[257..263].copy_from_slice(b"ustar\0");
    hdr[263..265].copy_from_slice(b"00");
    let cksum = compute_tar_checksum(&hdr);
    let cksum_bytes = format!("{cksum:06o}\0 ");
    hdr[148..156].copy_from_slice(cksum_bytes.as_bytes());
    let mut out = hdr.to_vec();
    out.resize(1536, 0);
    out
}

#[test]
fn probe_selection_caps_at_16_enforces_250ms_and_tie_breaks_by_prefix_hash() -> Result<(), String> {
    let router = FederatedDispatchRouter::new();
    let peers: Vec<String> = (0..25).map(|i| format!("peer-{i:02}")).collect();
    let selected = router.select_mesh_probe_peers(&peers);
    assert_eq!(selected.len(), 16);
    assert_eq!(selected[0], "peer-00");
    assert_eq!(selected[15], "peer-15");

    let req = CapacityProbeReq {
        probe_id: [7u8; 16],
        want_compute: false,
        want_infer: true,
        model_id: Some("qwen3-30b".to_owned()),
        prefix_hash: Some([0xAA; 32]),
    };
    let candidates = vec![
        sample_candidate(
            "slow-peer",
            32_000,
            24_000,
            MeshTrustTier::PersonalFleet,
            true,
            300,
            0,
        ),
        sample_candidate(
            "cold-personal",
            32_000,
            24_000,
            MeshTrustTier::PersonalFleet,
            false,
            10,
            0,
        ),
        sample_candidate(
            "warm-team",
            32_000,
            16_000,
            MeshTrustTier::TeamPeer,
            true,
            12,
            0,
        ),
        sample_candidate(
            "warm-personal",
            32_000,
            16_000,
            MeshTrustTier::PersonalFleet,
            true,
            15,
            0,
        ),
        sample_candidate(
            "cooling-peer",
            32_000,
            24_000,
            MeshTrustTier::PersonalFleet,
            true,
            5,
            5_000,
        ),
    ];
    let ranked = router
        .rank_mesh_candidates(
            &req,
            &candidates,
            None,
            0,
            8_000,
            DEFAULT_MESH_PROBE_TIMEOUT_MS,
        )
        .map_err(|e| e.to_string())?;
    let ids: Vec<&str> = ranked.iter().map(|c| c.peer_id.as_str()).collect();
    assert_eq!(ids, vec!["warm-personal", "warm-team", "cold-personal"]);
    Ok(())
}

#[test]
fn rate_limiter_enforces_10_probes_and_4_reserves_per_sec_and_ram_prefilter() -> Result<(), String>
{
    let mut limiter = PeerRateLimiter::default();
    for _ in 0..10 {
        limiter
            .check_probe("peer-a", 1_000)
            .map_err(|e| e.to_string())?;
    }
    let probe_err = limiter
        .check_probe("peer-a", 1_000)
        .err()
        .ok_or_else(|| "expected probe rate limit".to_owned())?;
    assert!(matches!(
        probe_err,
        RemoteError::Hold {
            reason: HoldReason::QuotaExhausted,
            ..
        }
    ));
    // After 100 ms, 1 probe token refills.
    limiter
        .check_probe("peer-a", 1_100)
        .map_err(|e| e.to_string())?;

    for _ in 0..4 {
        limiter
            .check_reserve("peer-a", 2_000)
            .map_err(|e| e.to_string())?;
    }
    assert!(matches!(
        limiter.check_reserve("peer-a", 2_000),
        Err(RemoteError::Hold {
            reason: HoldReason::QuotaExhausted,
            ..
        })
    ));

    // RAM pre-filter requires >= 1024 MiB remaining after admission.
    check_donor_ram_prefilter(2_048, 1_024 * 1024 * 1024).map_err(|e| e.to_string())?;
    assert!(matches!(
        check_donor_ram_prefilter(2_047, 1_024 * 1024 * 1024),
        Err(RemoteError::Hold {
            reason: HoldReason::PoolSaturated,
            ..
        })
    ));
    Ok(())
}

#[test]
fn toolchain_parity_rejects_os_or_arch_mismatch_with_platform_unavailable() {
    let req = sample_toolchain("macos", "aarch64", "aarch64-apple-darwin");
    let linux = sample_toolchain("linux", "aarch64", "aarch64-unknown-linux-gnu");
    let x86 = sample_toolchain("macos", "x86_64", "x86_64-apple-darwin");
    assert!(verify_toolchain_parity(&req, &req).is_ok());
    assert!(matches!(
        verify_toolchain_parity(&req, &linux),
        Err(RemoteError::Hold {
            reason: HoldReason::PlatformUnavailable,
            ..
        })
    ));
    assert!(matches!(
        verify_toolchain_parity(&req, &x86),
        Err(RemoteError::Hold {
            reason: HoldReason::PlatformUnavailable,
            ..
        })
    ));

    let plan = CargoOffloadPlan::new(vec!["test".to_owned()], "/tmp/srx-target".to_owned());
    assert_eq!(plan.phase1_fetch_args, vec!["fetch", "--locked"]);
    assert!(plan.phase2_offline_args.contains(&"--offline".to_owned()));
    assert_eq!(plan.sandbox_tier, SandboxTier::Tier2OsSandbox);
    assert!(plan.clear_ambient_secrets);
}

#[test]
fn deterministic_tar_archive_reproducible_hash_and_rejects_special_entries_and_caps()
-> Result<(), String> {
    let caps = TransferCaps::default();
    let long_path = format!("crates/deep/{}/file.rs", "segment_".repeat(14));
    let entries_a = vec![
        ArchiveEntry {
            rel_path: long_path.clone(),
            contents: b"pub fn long() {}\n".to_vec(),
            executable: false,
        },
        ArchiveEntry {
            rel_path: "src/main.rs".to_owned(),
            contents: b"fn main() {}\n".to_vec(),
            executable: true,
        },
    ];
    let mut entries_b = entries_a.clone();
    entries_b.reverse();

    let arch_a =
        DeterministicTarArchive::from_entries(entries_a, caps).map_err(|e| e.to_string())?;
    let arch_b =
        DeterministicTarArchive::from_entries(entries_b, caps).map_err(|e| e.to_string())?;
    assert_eq!(arch_a.sha256_digest(), arch_b.sha256_digest());
    assert_eq!(arch_a.bytes(), arch_b.bytes());

    let parsed = DeterministicTarArchive::parse_and_validate(arch_a.bytes(), caps)
        .map_err(|e| e.to_string())?;
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].rel_path, long_path);
    assert!(parsed[1].executable);

    // Reject traversal, symlink, hardlink, char-dev, block-dev, and FIFO entries.
    assert!(
        DeterministicTarArchive::from_entries(
            vec![ArchiveEntry {
                rel_path: "../escape.rs".to_owned(),
                contents: Vec::new(),
                executable: false,
            }],
            caps,
        )
        .is_err()
    );
    for typeflag in *b"12346" {
        let bad = build_raw_tar_with_typeflag("evil", typeflag);
        assert!(
            DeterministicTarArchive::parse_and_validate(&bad, caps).is_err(),
            "typeflag {typeflag} must be rejected"
        );
    }

    // TransferCaps overflow returns TransferCapExceeded hold.
    let tiny_caps = TransferCaps {
        max_archive_bytes: 2048,
        max_file_count: 1,
        max_single_file_bytes: 16,
        max_artifact_bytes: 16,
    };
    assert!(matches!(
        DeterministicTarArchive::from_entries(
            vec![ArchiveEntry {
                rel_path: "big.bin".to_owned(),
                contents: vec![0u8; 32],
                executable: false,
            }],
            tiny_caps,
        ),
        Err(RemoteError::Hold {
            reason: HoldReason::TransferCapExceeded,
            ..
        })
    ));

    // Real symlink in directory walk is rejected on Unix.
    #[cfg(unix)]
    {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("srx-remote-tar-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let target = dir.join("real.txt");
        fs::write(&target, b"hello").map_err(|e| e.to_string())?;
        std::os::unix::fs::symlink(&target, dir.join("link.txt")).map_err(|e| e.to_string())?;
        assert!(DeterministicTarArchive::from_directory(&dir, caps).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
    Ok(())
}

#[test]
fn cache_ledger_key_owner_marker_and_lru_eviction_above_90_pct_of_16_gib() -> Result<(), String> {
    let key_a = compute_mesh_cache_key(&[0x11; 32], "repo-1", "tc-hash-1");
    let key_b = compute_mesh_cache_key(&[0x11; 32], "repo-1", "tc-hash-2");
    assert_eq!(key_a.len(), 64);
    assert_ne!(key_a, key_b);

    let gib = 1024 * 1024 * 1024u64;
    let store = KernelStore::open_in_memory().map_err(|e| e.to_string())?;
    for (k, bytes, ts) in [
        ("oldest", 5 * gib, 100i64),
        ("middle", 5 * gib, 200i64),
        ("newest", 5 * gib, 300i64),
    ] {
        store
            .upsert_cache_ledger(&CacheLedgerRecord {
                target_id: "peer-1".to_owned(),
                cache_key: k.to_owned(),
                owner_marker: MESH_CACHE_OWNER_MARKER.to_owned(),
                bytes,
                last_used_ns: ts,
            })
            .map_err(|e| e.to_string())?;
    }
    // SQLite CHECK constraint rejects non-srx-compute-v1 owner markers.
    assert!(
        store
            .upsert_cache_ledger(&CacheLedgerRecord {
                target_id: "peer-1".to_owned(),
                cache_key: "foreign".to_owned(),
                owner_marker: "other-owner".to_owned(),
                bytes: 8 * gib,
                last_used_ns: 1,
            })
            .is_err()
    );
    let mut rows = store
        .list_cache_ledger("peer-1")
        .map_err(|e| e.to_string())?;
    rows.push(CacheLedgerRecord {
        target_id: "peer-1".to_owned(),
        cache_key: "foreign".to_owned(),
        owner_marker: "other-owner".to_owned(),
        bytes: 8 * gib,
        last_used_ns: 1,
    });
    // 15 GiB > 90% of 16 GiB (14.4 GiB) => evict "oldest" only; ignore "foreign".
    let evicted = plan_mesh_cache_lru_eviction(&rows, DEFAULT_MESH_CACHE_QUOTA_BYTES);
    assert_eq!(evicted, vec!["oldest".to_owned()]);
    Ok(())
}

#[test]
fn team_verify_blocks_secrets_and_dirty_roots_with_dirty_worktree_hold() -> Result<(), String> {
    let dirty_err = prepare_team_verify_payload(
        &[".".to_owned(), "shulni".to_owned()],
        "review this diff",
        "diff --git a/x b/x",
    )
    .err()
    .ok_or_else(|| "expected DirtyWorktree hold".to_owned())?;
    match dirty_err {
        RemoteError::Hold {
            reason: HoldReason::DirtyWorktree,
            detail,
        } => {
            assert!(detail.contains("shulni"), "missing dirty root: {detail}");
        }
        other => return Err(format!("unexpected error: {other}")),
    }

    assert!(matches!(
        prepare_team_verify_payload(&[], "token sk-ant-secret12345", "clean diff"),
        Err(RemoteError::SecretRejected(_))
    ));
    assert!(matches!(
        prepare_team_verify_payload(&[], "clean prompt", "+let k = \"ghp_abcdef123456\";"),
        Err(RemoteError::SecretRejected(_))
    ));

    let clean = prepare_team_verify_payload(&[], "clean prompt", "+let x = 1;")
        .map_err(|e| e.to_string())?;
    assert_eq!(clean.scrubbed_prompt, "clean prompt");
    Ok(())
}

#[test]
fn retry_tracker_caps_at_2_and_hop_trailer_enforces_256_bytes() -> Result<(), String> {
    let mut retries = MeshRetryTracker::default();
    assert!(retries.can_try("peer-x"));
    assert!(retries.record_failure("peer-x"));
    assert!(retries.can_try("peer-x"));
    assert!(!retries.record_failure("peer-x"));
    assert!(!retries.can_try("peer-x"));

    let ok_trailer = MeshHopTrailer {
        peer_short_id: "p1a2b3".to_owned(),
        transport_path: "DirectQuic".to_owned(),
        active_device: "metal".to_owned(),
        grammar_mode: "constrained".to_owned(),
        cas_sync_ms: 12,
        queue_ms: 3,
        net_rtt_us: 840,
        compute_ms: 95,
        pressure_level: PressureLevel::Nominal,
        abort_reason: None,
    };
    let encoded = encode_hop_trailer(&ok_trailer).map_err(|e| e.to_string())?;
    assert!(encoded.len() <= 256, "len={} > 256", encoded.len());

    let mut huge_trailer = ok_trailer;
    huge_trailer.active_device = "x".repeat(300);
    assert!(encode_hop_trailer(&huge_trailer).is_err());
    Ok(())
}

#[test]
fn headroom_hint_cache_enforces_24b_wire_ttl_bounds_and_ranking() {
    use srx_proto::{DonorProfile, HEADROOM_HINT_WIRE_BYTES, HeadroomHint, PressureLevel};
    use srx_remote::{HeadroomHintCache, MAX_MESH_PROBE_PEERS};

    let mut cache = HeadroomHintCache::new(5_000);
    let base_ts = 10_000u64;

    // 1. 24-byte wire record and stale out-of-order rejection.
    let newer = HeadroomHint {
        peer_short_id: [1, 0, 0, 0],
        free_ram_mib: 16_000,
        free_vram_mib: 8_000,
        cooldown_remaining_secs: 0,
        donor_profile: DonorProfile::Dedicated,
        pressure_level: PressureLevel::Nominal,
        observed_unix_ms: base_ts + 200,
    };
    let wire = newer.encode_fixed();
    assert_eq!(wire.len(), HEADROOM_HINT_WIRE_BYTES);
    assert!(cache.record_wire(&wire));
    assert!(!cache.record_wire(&wire[..23]));

    let older = HeadroomHint {
        free_ram_mib: 1_000,
        observed_unix_ms: base_ts + 100,
        ..newer
    };
    cache.record(older);
    let ranked = cache.eligible_peers_ranked(base_ts + 250, 0, 0, None);
    assert_eq!(ranked.len(), 1);
    assert_eq!(ranked[0].free_ram_mib, 16_000);

    // 2. Cap-16 eviction drops oldest peer.
    let mut bounded = HeadroomHintCache::new(60_000);
    for i in 0..(MAX_MESH_PROBE_PEERS + 2) {
        bounded.record(HeadroomHint {
            peer_short_id: (i as u32).to_le_bytes(),
            free_ram_mib: 8_192,
            free_vram_mib: 4_096,
            cooldown_remaining_secs: 0,
            donor_profile: DonorProfile::Opportunistic,
            pressure_level: PressureLevel::Nominal,
            observed_unix_ms: base_ts + (i as u64) * 10,
        });
    }
    assert_eq!(bounded.len(), MAX_MESH_PROBE_PEERS);
    let kept = bounded.eligible_peers_ranked(base_ts + 500, 0, 0, None);
    assert!(kept.iter().all(|h| h.peer_short_id != 0u32.to_le_bytes()));
    assert!(kept.iter().all(|h| h.peer_short_id != 1u32.to_le_bytes()));

    // 3. Dedicated before Opportunistic, then VRAM desc, then prefix-affinity tie-break.
    let mut rank_cache = HeadroomHintCache::new(5_000);
    let prefix = [0x0A, 0x00, 0x00, 0x00];
    let mut prefix_hash = [0u8; 32];
    prefix_hash[..4].copy_from_slice(&prefix);
    let opp_huge = HeadroomHint {
        peer_short_id: [0x0D, 0, 0, 0],
        free_ram_mib: 64_000,
        free_vram_mib: 32_000,
        cooldown_remaining_secs: 0,
        donor_profile: DonorProfile::Opportunistic,
        pressure_level: PressureLevel::Nominal,
        observed_unix_ms: base_ts,
    };
    let ded_far = HeadroomHint {
        peer_short_id: [0xFF, 0, 0, 0],
        free_ram_mib: 32_000,
        free_vram_mib: 16_000,
        cooldown_remaining_secs: 0,
        donor_profile: DonorProfile::Dedicated,
        pressure_level: PressureLevel::Nominal,
        observed_unix_ms: base_ts,
    };
    let ded_near = HeadroomHint {
        peer_short_id: [0x0A, 0, 0, 0],
        free_ram_mib: 32_000,
        free_vram_mib: 16_000,
        cooldown_remaining_secs: 0,
        donor_profile: DonorProfile::Dedicated,
        pressure_level: PressureLevel::Nominal,
        observed_unix_ms: base_ts,
    };
    let future_skewed = HeadroomHint {
        peer_short_id: [0x0B, 0, 0, 0],
        observed_unix_ms: base_ts + 50,
        ..ded_near
    };
    let cooled = HeadroomHint {
        peer_short_id: [0x0C, 0, 0, 0],
        cooldown_remaining_secs: 15,
        ..ded_near
    };
    rank_cache.record(opp_huge);
    rank_cache.record(ded_far);
    rank_cache.record(ded_near);
    rank_cache.record(future_skewed);
    rank_cache.record(cooled);

    let ordered = rank_cache.eligible_peers_ranked(base_ts + 10, 4_096, 4_096, Some(prefix_hash));
    assert_eq!(ordered.len(), 3);
    assert_eq!(ordered[0].peer_short_id, [0x0A, 0, 0, 0]);
    assert_eq!(ordered[0].donor_profile, DonorProfile::Dedicated);
    assert_eq!(ordered[1].peer_short_id, [0xFF, 0, 0, 0]);
    assert_eq!(ordered[2].donor_profile, DonorProfile::Opportunistic);

    // 4. TTL expiry clears cache cleanly (3 eligible + 1 cooled entry remaining).
    assert_eq!(rank_cache.prune_expired(base_ts + 6_000), 4);
    assert!(rank_cache.is_empty());
}

#[test]
fn pipeline_gang_coordinator_commits_or_aborts_and_lists_granted_peers_to_cancel()
-> Result<(), String> {
    use srx_proto::{HoldReason, PipelineStagePlan};
    use srx_remote::{DEFAULT_TENTATIVE_HOLD_TTL_MS, GangLeaseState, PipelineGangCoordinator};

    let plans = vec![
        PipelineStagePlan {
            stage_index: 0,
            stage_count: 3,
            start_layer: 0,
            end_layer: 8,
            owns_embedding: true,
            owns_lm_head: false,
        },
        PipelineStagePlan {
            stage_index: 1,
            stage_count: 3,
            start_layer: 8,
            end_layer: 16,
            owns_embedding: false,
            owns_lm_head: false,
        },
        PipelineStagePlan {
            stage_index: 2,
            stage_count: 3,
            start_layer: 16,
            end_layer: 24,
            owns_embedding: false,
            owns_lm_head: true,
        },
    ];
    let peers = vec!["p0".to_owned(), "p1".to_owned(), "p2".to_owned()];
    let leases = [[1u8; 16], [2u8; 16], [3u8; 16]];

    // 1. Full commit path.
    let mut ok_gang = PipelineGangCoordinator::begin_tentative_hold(
        [0xAAu8; 16],
        &plans,
        &peers,
        &leases,
        1_000,
        DEFAULT_TENTATIVE_HOLD_TTL_MS,
    )
    .map_err(|r| format!("{r:?}"))?;
    assert_eq!(ok_gang.state(), GangLeaseState::Pending);
    assert_eq!(
        ok_gang.record_stage_reply(0, true, None, 1_100),
        GangLeaseState::Pending
    );
    assert_eq!(
        ok_gang.record_stage_reply(1, true, None, 1_200),
        GangLeaseState::Pending
    );
    assert_eq!(
        ok_gang.record_stage_reply(2, true, None, 1_300),
        GangLeaseState::Committed
    );
    assert!(ok_gang.peers_to_cancel().is_empty());

    // 2. Partial-grant abort returns exact granted peers to cancel.
    let mut abort_gang = PipelineGangCoordinator::begin_tentative_hold(
        [0xBBu8; 16],
        &plans,
        &peers,
        &leases,
        1_000,
        DEFAULT_TENTATIVE_HOLD_TTL_MS,
    )
    .map_err(|r| format!("{r:?}"))?;
    let _ = abort_gang.record_stage_reply(0, true, None, 1_100);
    let _ = abort_gang.record_stage_reply(1, false, Some(HoldReason::DonorCooldown), 1_200);
    assert_eq!(
        abort_gang.state(),
        GangLeaseState::Aborted {
            reason: HoldReason::DonorCooldown
        }
    );
    assert_eq!(
        abort_gang.peers_to_cancel(),
        vec![("p0".to_owned(), [1u8; 16])]
    );

    // 3. TTL expiry aborts and lists already-granted slots.
    let mut exp_gang = PipelineGangCoordinator::begin_tentative_hold(
        [0xCCu8; 16],
        &plans,
        &peers,
        &leases,
        1_000,
        500,
    )
    .map_err(|r| format!("{r:?}"))?;
    let _ = exp_gang.record_stage_reply(0, true, None, 1_100);
    assert_eq!(
        exp_gang.check_expiry(1_501),
        GangLeaseState::Aborted {
            reason: HoldReason::PoolSaturated
        }
    );
    assert_eq!(
        exp_gang.peers_to_cancel(),
        vec![("p0".to_owned(), [1u8; 16])]
    );

    // 4. Fail-closed validation rejects zero gang_id, duplicate peers, zero leases, and gaps.
    assert!(matches!(
        PipelineGangCoordinator::begin_tentative_hold(
            [0u8; 16], &plans, &peers, &leases, 1_000, 500
        ),
        Err(HoldReason::PolicyDenied)
    ));
    let dup_peers = vec!["p0".to_owned(), "p0".to_owned(), "p2".to_owned()];
    assert!(matches!(
        PipelineGangCoordinator::begin_tentative_hold(
            [0xDDu8; 16],
            &plans,
            &dup_peers,
            &leases,
            1_000,
            500
        ),
        Err(HoldReason::PolicyDenied)
    ));
    let mut gap_plans = plans;
    gap_plans[1].start_layer = 9;
    assert!(matches!(
        PipelineGangCoordinator::begin_tentative_hold(
            [0xEEu8; 16],
            &gap_plans,
            &peers,
            &leases,
            1_000,
            500
        ),
        Err(HoldReason::PolicyDenied)
    ));
    Ok(())
}
