#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security hardening tests for `srx-cluster` serde, bus, cache, SPIFFE, and K8s checks.

use serde_json::json;
use sha2::{Digest, Sha256};
use srx_cluster::bus::MAX_BUS_PAYLOAD_BYTES;
use srx_cluster::cache::MAX_CACHE_TOTAL_BYTES;
use srx_cluster::{
    BusEnvelope, CACHE_OWNER_MARKER, CachePartitionKey, ClusterEventBus, ClusterOfflineFsm,
    FencedEventBus, HOLD_EXIT_CODE, HoldReason, K8sJobSpec, K8sJobTarget, SpiffeId,
    SpiffePinRegistry, TenantCacheStore, TenantId,
};
use srx_proto::{ContentDigest, IdempotencyKey, PlatformTag, TrustRank};

fn digest(b: u8) -> [u8; 32] {
    [b; 32]
}

fn sha256(bytes: &[u8]) -> ContentDigest {
    ContentDigest(Sha256::digest(bytes).into())
}

fn base_spec(tenant: TenantId, spiffe_id: &str, svid_digest: [u8; 32]) -> K8sJobSpec {
    K8sJobSpec {
        job_name: "job-1".to_owned(),
        namespace: "srx-workers".to_owned(),
        image: format!("ghcr.io/sharbhdev/worker@sha256:{}", "b".repeat(64)),
        runtime_class: "gvisor".to_owned(),
        active_deadline_seconds: 300,
        tenant,
        trust_rank: TrustRank::ToolOutput,
        cache_key: "cargo-cache-1".to_owned(),
        platform: PlatformTag {
            os: "linux".to_owned(),
            arch: "amd64".to_owned(),
        },
        requires_macos_xcode: false,
        peer_spiffe_id: spiffe_id.to_owned(),
        peer_svid_digest: svid_digest,
        cpu_limit: "1".to_owned(),
        memory_limit: "2Gi".to_owned(),
    }
}

#[test]
fn serde_deserialization_validates_tenant_spiffe_and_denies_unknown_fields()
-> Result<(), Box<dyn std::error::Error>> {
    for bad_tenant in ["../escape", "ACME", "bad tenant", ""] {
        let j = serde_json::to_string(&bad_tenant)?;
        assert!(serde_json::from_str::<TenantId>(&j).is_err());
    }
    for bad_spiffe in [
        "spiffe://sharbh.internal/*",
        "spiffe://sharbh.internal/../root",
        "spiffe://sharbh.internal/...",
    ] {
        let j = serde_json::to_string(&bad_spiffe)?;
        assert!(serde_json::from_str::<SpiffeId>(&j).is_err());
    }

    let bad_env = json!({
        "idempotency_key": vec![1u8; 16],
        "fence_token": 1,
        "topic": "srx.jobs",
        "payload_digest": vec![0u8; 32],
        "payload_bytes": [],
        "extra": true
    });
    assert!(serde_json::from_value::<BusEnvelope>(bad_env).is_err());

    let bad_cache_key = json!({
        "tenant": "acme",
        "trust_rank": "ToolOutput",
        "cache_key": "k1",
        "extra": 1
    });
    assert!(serde_json::from_value::<CachePartitionKey>(bad_cache_key).is_err());
    Ok(())
}

#[test]
fn fenced_bus_rejects_oversize_zero_key_zero_fence_wildcards_reuse_and_bad_ack()
-> Result<(), Box<dyn std::error::Error>> {
    let bus = FencedEventBus::new(0); // clamped to 1
    assert!(matches!(
        bus.advance_fence(0),
        Err(HoldReason::StaleFenceToken { .. })
    ));

    for bad_topic in [
        "srx.jobs.#",
        "srx.jobs.+",
        ".srx.jobs",
        "srx.jobs.",
        "srx..jobs",
        "srx.jobs\u{202E}",
        "",
    ] {
        let env = BusEnvelope {
            idempotency_key: IdempotencyKey([1u8; 16]),
            fence_token: 1,
            topic: bad_topic.to_owned(),
            payload_digest: sha256(b"x"),
            payload_bytes: b"x".to_vec(),
        };
        assert!(
            matches!(bus.publish(&env), Err(HoldReason::WildcardTopicRejected(_))),
            "expected WildcardTopicRejected for {bad_topic:?}"
        );
    }

    // Oversized payload rejected.
    let huge_payload = vec![0x41u8; MAX_BUS_PAYLOAD_BYTES + 1];
    let huge_env = BusEnvelope {
        idempotency_key: IdempotencyKey([2u8; 16]),
        fence_token: 1,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest: sha256(&huge_payload),
        payload_bytes: huge_payload,
    };
    assert!(matches!(
        bus.publish(&huge_env),
        Err(HoldReason::InvalidJobSpec(_))
    ));

    // All-zero idempotency key rejected.
    let zero_key_env = BusEnvelope {
        idempotency_key: IdempotencyKey([0u8; 16]),
        fence_token: 1,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest: sha256(b"ok"),
        payload_bytes: b"ok".to_vec(),
    };
    assert!(matches!(
        bus.publish(&zero_key_env),
        Err(HoldReason::InvalidJobSpec(_))
    ));

    // Fence token 0 rejected.
    let zero_fence_env = BusEnvelope {
        idempotency_key: IdempotencyKey([3u8; 16]),
        fence_token: 0,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest: sha256(b"ok"),
        payload_bytes: b"ok".to_vec(),
    };
    assert!(matches!(
        bus.publish(&zero_fence_env),
        Err(HoldReason::StaleFenceToken { .. })
    ));

    // Ack unpublished seq or 0 rejected.
    assert!(matches!(
        bus.ack("srx.cluster.jobs", 0, 1),
        Err(HoldReason::InvalidJobSpec(_))
    ));
    assert!(matches!(
        bus.ack("srx.cluster.jobs", 1, 1),
        Err(HoldReason::InvalidJobSpec(_))
    ));

    // Publish valid, replay identical succeeds, reuse key with different payload or topic fails.
    let valid = BusEnvelope {
        idempotency_key: IdempotencyKey([9u8; 16]),
        fence_token: 1,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest: sha256(b"payload-a"),
        payload_bytes: b"payload-a".to_vec(),
    };
    let seq = bus.publish(&valid)?;
    assert_eq!(bus.publish(&valid)?, seq);
    bus.ack("srx.cluster.jobs", seq, 1)?;

    let mut diff_payload = valid.clone();
    diff_payload.payload_bytes = b"payload-b".to_vec();
    diff_payload.payload_digest = sha256(b"payload-b");
    assert!(matches!(
        bus.publish(&diff_payload),
        Err(HoldReason::InvalidJobSpec(_))
    ));

    let mut diff_topic = valid;
    diff_topic.topic = "srx.cluster.other".to_owned();
    assert!(matches!(
        bus.publish(&diff_topic),
        Err(HoldReason::InvalidJobSpec(_))
    ));
    Ok(())
}

#[test]
fn tenant_cache_enforces_total_byte_cap_and_strict_keys() -> Result<(), Box<dyn std::error::Error>>
{
    let tenant = TenantId::parse("acme")?;
    for bad_key in [".", "..", "a?b", "a#b", "a:b", "a b", "a\u{202E}b"] {
        assert!(
            matches!(
                CachePartitionKey::new(tenant.clone(), TrustRank::ToolOutput, bad_key),
                Err(HoldReason::TenantCacheViolation(_))
            ),
            "expected TenantCacheViolation for {bad_key:?}"
        );
    }

    let mut store = TenantCacheStore::new();
    let chunk = vec![0x55u8; 16 * 1024 * 1024]; // 16 MiB
    let count = MAX_CACHE_TOTAL_BYTES / chunk.len();
    for i in 0..count {
        let key =
            CachePartitionKey::new(tenant.clone(), TrustRank::ToolOutput, format!("chunk-{i}"))?;
        let _ = store.put(key, chunk.clone(), CACHE_OWNER_MARKER)?;
    }

    // One more byte exceeds total 64 MiB cap.
    let overflow_key = CachePartitionKey::new(tenant.clone(), TrustRank::ToolOutput, "overflow")?;
    assert!(matches!(
        store.put(overflow_key.clone(), vec![1u8], CACHE_OWNER_MARKER),
        Err(HoldReason::TenantCacheViolation(_))
    ));

    // Overwriting an existing entry with same size still succeeds.
    let k0 = CachePartitionKey::new(tenant.clone(), TrustRank::ToolOutput, "chunk-0")?;
    let _ = store.put(k0, chunk, CACHE_OWNER_MARKER)?;

    // Pruning frees capacity.
    assert_eq!(store.prune_tenant(&tenant), count);
    let _ = store.put(overflow_key, vec![1u8], CACHE_OWNER_MARKER)?;
    Ok(())
}

#[test]
fn spiffe_and_k8s_enforce_derived_dns_image_colons_quantities_and_host_isolation()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(matches!(
        SpiffeId::parse("spiffe://sharbh.internal/ns/.../sa/w"),
        Err(HoldReason::SpiffeIdentityMismatch(_))
    ));
    let id_str = "spiffe://sharbh.internal/ns/srx/sa/worker";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(id_str)?, digest(0xAB))?;
    assert!(matches!(
        pins.verify_exact(id_str, &[0u8; 32]),
        Err(HoldReason::SpiffeIdentityMismatch(_))
    ));

    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();

    // Derived netpol name (`<job>-default-deny`) > 63 chars rejected.
    let mut long_job = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
    long_job.job_name = "a".repeat(55);
    assert!(matches!(
        target.prepare_dispatch(&mut fsm, true, true, &long_job),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // Tenant containing `_` fails derived ResourceQuota DNS label check.
    let mut under_tenant = base_spec(TenantId::parse("tenant_a")?, id_str, digest(0xAB));
    under_tenant.job_name = "ok-job".to_owned();
    assert!(matches!(
        target.prepare_dispatch(&mut fsm, true, true, &under_tenant),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // Malformed image repo colon forms and dot quantities rejected.
    let hex = "c".repeat(64);
    for bad_img in [
        format!(":5000/worker@sha256:{hex}"),
        format!("ghcr.io/worker:@sha256:{hex}"),
        format!("ghcr.io::5000/worker@sha256:{hex}"),
    ] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.image = bad_img;
        assert!(matches!(
            target.prepare_dispatch(&mut fsm, true, true, &s),
            Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
        ));
    }
    for bad_qty in [".5", "5."] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.cpu_limit = bad_qty.to_owned();
        assert!(matches!(
            target.prepare_dispatch(&mut fsm, true, true, &s),
            Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
        ));
    }

    // Valid manifest sets hostNetwork/hostPID/hostIPC to false.
    let ok = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
    let manifest = target
        .prepare_dispatch(&mut fsm, true, true, &ok)
        .map_err(|(code, r)| format!("exit {code}: {r}"))?;
    let pod_spec = &manifest.job_json["spec"]["template"]["spec"];
    assert_eq!(pod_spec["hostNetwork"], json!(false));
    assert_eq!(pod_spec["hostPID"], json!(false));
    assert_eq!(pod_spec["hostIPC"], json!(false));
    assert_eq!(pod_spec["enableServiceLinks"], json!(false));
    Ok(())
}

#[test]
fn bus_ack_topic_cache_serde_image_pins_and_system_namespaces_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    let bus = FencedEventBus::new(1);
    let env = BusEnvelope {
        idempotency_key: IdempotencyKey([0x42u8; 16]),
        fence_token: 1,
        topic: "srx.cluster.alpha".to_owned(),
        payload_digest: sha256(b"msg"),
        payload_bytes: b"msg".to_vec(),
    };
    let seq = bus.publish(&env)?;
    assert!(matches!(
        bus.ack("srx.cluster.beta", seq, 1),
        Err(HoldReason::InvalidJobSpec(_))
    ));
    bus.ack("srx.cluster.alpha", seq, 1)?;

    for bad_key in ["../../etc/passwd", "...", "trailing."] {
        let j = json!({
            "tenant": "acme",
            "trust_rank": "ToolOutput",
            "cache_key": bad_key
        });
        assert!(
            serde_json::from_value::<CachePartitionKey>(j).is_err(),
            "expected rejected CachePartitionKey: {bad_key}"
        );
    }
    let store = TenantCacheStore::new();
    let tenant = TenantId::parse("acme")?;
    let manual_bad = CachePartitionKey {
        tenant: tenant.clone(),
        trust_rank: TrustRank::ToolOutput,
        cache_key: "../bad".to_owned(),
    };
    assert!(matches!(
        store.get(&tenant, TrustRank::ToolOutput, &manual_bad),
        Err(HoldReason::TenantCacheViolation(_))
    ));

    let id_str = "spiffe://sharbh.internal/ns/srx/sa/worker";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(id_str)?, digest(0xAB))?;
    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();
    let hex = "d".repeat(64);
    for bad_img in [
        format!("ghcr.io/sharbhdev/worker:latest@sha256:{hex}"),
        format!("ghcr.io:0/worker@sha256:{hex}"),
        format!("ghcr.io:99999/worker@sha256:{hex}"),
        format!("ghcr.io/Sharbh/Worker@sha256:{hex}"),
        format!("ghcr.io/./worker@sha256:{hex}"),
    ] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.image = bad_img.clone();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for {bad_img}"
        );
    }
    let mut good_port = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
    good_port.image = format!("registry.local:5000/sharbh/worker@sha256:{hex}");
    assert!(
        target
            .prepare_dispatch(&mut fsm, true, true, &good_port)
            .is_ok()
    );

    for sys_ns in ["kube-system", "kube-public", "kube-node-lease"] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.namespace = sys_ns.to_owned();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for namespace {sys_ns}"
        );
    }
    Ok(())
}

#[test]
fn cluster_pass2_wasi_world_spiffe_quantity_bus_fence_and_cache_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_cluster::k8s::WasiPluginBurstSpec;

    let id_str = "spiffe://sharbh.internal/ns/srx/sa/worker";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(id_str)?, digest(0xAB))?;
    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();
    let hex = "e".repeat(64);

    // WASI burst rejects bad wit_world, leading/trailing -/_ plugin_id, and unaligned linear memory.
    let base_burst = |rt: &str, plugin_id: &str, world: &str, mem: u64| {
        let mut job = base_spec(
            TenantId::parse("tenant-a").unwrap_or_else(|e| panic!("{e}")),
            id_str,
            digest(0xAB),
        );
        job.runtime_class = rt.to_owned();
        WasiPluginBurstSpec {
            job,
            plugin_id: plugin_id.to_owned(),
            wit_world: world.to_owned(),
            max_fuel_budget: 1_000_000,
            max_linear_memory_bytes: mem,
        }
    };
    for bad_world in [
        "sharbh:core/@2.0.0",
        "sharbh:core/../evil@2.0.0",
        "sharbh:core/tool--a@2.0.0",
        "sharbh:core/1bad@2.0.0",
        "sharbh:core/bad-@2.0.0",
    ] {
        assert!(
            target
                .prepare_wasi_plugin_burst(
                    &mut fsm,
                    true,
                    true,
                    &base_burst("wasmtime", "acme/lint", bad_world, 131_072)
                )
                .is_err(),
            "expected reject for wit_world {bad_world:?}"
        );
    }
    for bad_pid in ["-acme/lint", "acme_/lint", "acme/-lint", "acme/lint_"] {
        assert!(
            target
                .prepare_wasi_plugin_burst(
                    &mut fsm,
                    true,
                    true,
                    &base_burst("wasmtime", bad_pid, "sharbh:core/tool@2.0.0", 131_072)
                )
                .is_err(),
            "expected reject for plugin_id {bad_pid:?}"
        );
    }
    assert!(
        target
            .prepare_wasi_plugin_burst(
                &mut fsm,
                true,
                true,
                &base_burst("wasmtime", "acme/lint", "sharbh:core/tool@2.0.0", 65_537)
            )
            .is_err()
    );

    // Registry host rejects leading-zero port, unspecified IP, and numeric TLD.
    for bad_img in [
        format!("registry.local:05000/worker@sha256:{hex}"),
        format!("0.0.0.0/worker@sha256:{hex}"),
        format!("registry.123/worker@sha256:{hex}"),
    ] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.image = bad_img.clone();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for {bad_img}"
        );
    }

    // Quantities reject leading-zero ints and >12-digit ints while keeping 0.5 valid.
    for bad_cpu in ["01", "00.5", "1234567890123", "1.1234567"] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.cpu_limit = bad_cpu.to_owned();
        assert!(matches!(
            target.prepare_dispatch(&mut fsm, true, true, &s),
            Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
        ));
    }
    let mut ok_frac = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
    ok_frac.cpu_limit = "0.5".to_owned();
    assert!(
        target
            .prepare_dispatch(&mut fsm, true, true, &ok_frac)
            .is_ok()
    );

    // SPIFFE rejects raw IPv4/unspecified and numeric-TLD trust domains.
    for bad_spiffe in ["spiffe://0.0.0.0/ns/a", "spiffe://evil.123/ns/a"] {
        assert!(matches!(
            SpiffeId::parse(bad_spiffe),
            Err(HoldReason::SpiffeIdentityMismatch(_))
        ));
    }

    // FencedEventBus advances active_fence on higher-epoch publish so older epochs fail.
    let bus = FencedEventBus::new(1);
    let hi = BusEnvelope {
        idempotency_key: IdempotencyKey([0x51u8; 16]),
        fence_token: 5,
        topic: "srx.cluster.epoch".to_owned(),
        payload_digest: sha256(b"hi"),
        payload_bytes: b"hi".to_vec(),
    };
    let _ = bus.publish(&hi)?;
    let stale = BusEnvelope {
        idempotency_key: IdempotencyKey([0x52u8; 16]),
        fence_token: 4,
        topic: "srx.cluster.epoch".to_owned(),
        payload_digest: sha256(b"old"),
        payload_bytes: b"old".to_vec(),
    };
    assert!(matches!(
        bus.publish(&stale),
        Err(HoldReason::StaleFenceToken {
            active: 5,
            received: 4
        })
    ));

    // CachePartitionKey rejects leading-dot keys.
    assert!(matches!(
        CachePartitionKey::new(TenantId::parse("acme")?, TrustRank::ToolOutput, ".env"),
        Err(HoldReason::TenantCacheViolation(_))
    ));
    Ok(())
}
