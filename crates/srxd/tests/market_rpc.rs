#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srxd` marketplace RPCs (`0x0F81` `MARKET_SEARCH`, `0x0F82` `MARKET_SHARD_LIST`).

use ed25519_dalek::SigningKey;
use srx_policy::hub::{
    HubSnapshotSigningKeys, HubSnapshotVersions, build_signed_hub_snapshot, mirror_locator,
    sha256_hex_lower, sign_dsse_envelope,
};
use srx_proto::{
    HUB_DISPLAY_SHARD_SCHEMA_VERSION, HUB_DSSE_MANIFEST_PAYLOAD_TYPE,
    HUB_DSSE_REVOCATION_PAYLOAD_TYPE, HUB_DSSE_ROOT_PAYLOAD_TYPE, HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE,
    HUB_DSSE_TARGETS_PAYLOAD_TYPE, HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE, HUB_SNAPSHOT_SCHEMA_VERSION,
    HubArtifactClass, HubDisplayRow, HubDisplayShard, HubDisplayShardDigest, HubListingStatus,
    HubManifest, HubTargetDigest, HubTrustTier, MarketSearchReq, MarketSearchResp,
    MarketShardListResp, ProtoVersion, RpcEnvelope, SocketPlane, StaticHubSnapshot,
    TufRevocationMetadata, TufRoleDelegation, TufRootMetadata, TufSnapshotMetadata,
    TufTargetFileMeta, TufTargetsMetadata, TufTimestampMetadata, rpc_kind,
};
use srxd::{DaemonConfig, DaemonError, DaemonRuntime};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srxd-market-{tag}-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);
    dir
}

fn now_secs() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    )
    .unwrap_or(1_700_000_000)
}

fn key_hex(sk: &SigningKey) -> String {
    sk.verifying_key()
        .to_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn make_env<T: serde::Serialize>(kind: u16, body: &T) -> Result<RpcEnvelope, serde_json::Error> {
    Ok(RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind,
        ext_bytes: Vec::new(),
        body_bytes: serde_json::to_vec(body)?,
    })
}

struct TestPki {
    root_a: SigningKey,
    root_b: SigningKey,
    ts: SigningKey,
    snap: SigningKey,
    rev: SigningKey,
    skills: SigningKey,
    themes: SigningKey,
}

impl TestPki {
    fn new() -> Self {
        Self {
            root_a: SigningKey::from_bytes(&[21u8; 32]),
            root_b: SigningKey::from_bytes(&[22u8; 32]),
            ts: SigningKey::from_bytes(&[23u8; 32]),
            snap: SigningKey::from_bytes(&[24u8; 32]),
            rev: SigningKey::from_bytes(&[25u8; 32]),
            skills: SigningKey::from_bytes(&[26u8; 32]),
            themes: SigningKey::from_bytes(&[27u8; 32]),
        }
    }

    fn root(&self, expires_utc_secs: i64) -> TufRootMetadata {
        let mut keys = BTreeMap::new();
        keys.insert("root-a".to_owned(), key_hex(&self.root_a));
        keys.insert("root-b".to_owned(), key_hex(&self.root_b));
        keys.insert("ts-1".to_owned(), key_hex(&self.ts));
        keys.insert("snap-1".to_owned(), key_hex(&self.snap));
        keys.insert("rev-1".to_owned(), key_hex(&self.rev));
        keys.insert("skills-1".to_owned(), key_hex(&self.skills));
        keys.insert("themes-1".to_owned(), key_hex(&self.themes));

        let mut targets = BTreeMap::new();
        targets.insert(
            HubArtifactClass::Skill,
            TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["skills-1".to_owned()],
            },
        );
        targets.insert(
            HubArtifactClass::Theme,
            TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["themes-1".to_owned()],
            },
        );

        TufRootMetadata {
            schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
            version: 1,
            expires_utc_secs,
            keys,
            root: TufRoleDelegation {
                threshold: 2,
                key_ids: vec!["root-a".to_owned(), "root-b".to_owned()],
            },
            timestamp: TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["ts-1".to_owned()],
            },
            snapshot: TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["snap-1".to_owned()],
            },
            revocation: TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["rev-1".to_owned()],
            },
            targets,
        }
    }

    fn signing_keys(&self) -> HubSnapshotSigningKeys<'_> {
        let mut targets = BTreeMap::new();
        targets.insert(HubArtifactClass::Skill, vec![("skills-1", &self.skills)]);
        targets.insert(HubArtifactClass::Theme, vec![("themes-1", &self.themes)]);
        HubSnapshotSigningKeys {
            root: vec![("root-a", &self.root_a), ("root-b", &self.root_b)],
            timestamp: vec![("ts-1", &self.ts)],
            snapshot: vec![("snap-1", &self.snap)],
            revocation: vec![("rev-1", &self.rev)],
            targets,
        }
    }
}

fn write_signed_cache(
    state_dir: &Path,
    expires_utc_secs: i64,
    with_shard: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let pki = TestPki::new();
    let root = pki.root(expires_utc_secs);
    let rev = TufRevocationMetadata {
        epoch: 5,
        expires_utc_secs,
        revoked_key_ids: vec![],
        revoked_manifest_sha256s: vec![],
    };
    let manifests = vec![
        HubManifest {
            schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
            id: "skills/lint-fast".to_owned(),
            class: HubArtifactClass::Skill,
            version: "1.2.0".to_owned(),
            license_spdx: "MIT".to_owned(),
            sha256: sha256_hex_lower(b"lint-fast"),
            byte_size: 1024,
            chunk_size: 0,
            chunk_sha256s: vec![],
            mirrors: vec![mirror_locator(
                "https://hub.sharbh.dev/skills/lint-fast.tar",
                None,
                "r2",
            )],
            canonical_chat_template: None,
            is_blind_holdout: false,
            wasi_capability_proof: None,
        },
        HubManifest {
            schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
            id: "skills/alpha-lint".to_owned(),
            class: HubArtifactClass::Skill,
            version: "0.9.0".to_owned(),
            license_spdx: "Apache-2.0".to_owned(),
            sha256: sha256_hex_lower(b"alpha-lint"),
            byte_size: 2048,
            chunk_size: 0,
            chunk_sha256s: vec![],
            mirrors: vec![mirror_locator(
                "https://hub.sharbh.dev/skills/alpha-lint.tar",
                None,
                "r2",
            )],
            canonical_chat_template: None,
            is_blind_holdout: false,
            wasi_capability_proof: None,
        },
    ];
    let hub_dir = state_dir.join("hub");
    fs::create_dir_all(&hub_dir)?;

    let snap_pkg = if !with_shard {
        let mut targets_versions = BTreeMap::new();
        targets_versions.insert(HubArtifactClass::Skill, 1);
        build_signed_hub_snapshot(
            &root,
            &rev,
            &manifests,
            &HubSnapshotVersions {
                generated_utc_secs: now_secs(),
                expires_utc_secs,
                timestamp_version: 2,
                snapshot_version: 4,
                targets_versions,
            },
            &pki.signing_keys(),
        )?
    } else {
        let shard = HubDisplayShard {
            schema_version: HUB_DISPLAY_SHARD_SCHEMA_VERSION,
            shard_id: "skills-p0".to_owned(),
            facet: "skill".to_owned(),
            page: 0,
            total_pages: 1,
            rows: vec![
                HubDisplayRow {
                    coordinate: "hub/skills/lint-fast@1.2.0".to_owned(),
                    id: "skills/lint-fast".to_owned(),
                    class: HubArtifactClass::Skill,
                    version: "1.2.0".to_owned(),
                    summary: "Fast linter".to_owned(),
                    license_spdx: "MIT".to_owned(),
                    trust_tier: HubTrustTier::SignedManifest,
                    status: HubListingStatus::Active,
                    byte_size: 1024,
                    sha256: sha256_hex_lower(b"lint-fast"),
                },
                HubDisplayRow {
                    coordinate: "hub/skills/old-lint@0.1.0".to_owned(),
                    id: "skills/old-lint".to_owned(),
                    class: HubArtifactClass::Skill,
                    version: "0.1.0".to_owned(),
                    summary: "Deprecated release".to_owned(),
                    license_spdx: "MIT".to_owned(),
                    trust_tier: HubTrustTier::SignedManifest,
                    status: HubListingStatus::Yanked,
                    byte_size: 256,
                    sha256: sha256_hex_lower(b"old-lint"),
                },
                HubDisplayRow {
                    coordinate: "hub/skills/blocked-lint@0.2.0".to_owned(),
                    id: "skills/blocked-lint".to_owned(),
                    class: HubArtifactClass::Skill,
                    version: "0.2.0".to_owned(),
                    summary: "Blocked listing".to_owned(),
                    license_spdx: "MIT".to_owned(),
                    trust_tier: HubTrustTier::Blocked,
                    status: HubListingStatus::Active,
                    byte_size: 128,
                    sha256: sha256_hex_lower(b"blocked-lint"),
                },
                HubDisplayRow {
                    coordinate: "hub/skills/gone-lint@0.3.0".to_owned(),
                    id: "skills/gone-lint".to_owned(),
                    class: HubArtifactClass::Skill,
                    version: "0.3.0".to_owned(),
                    summary: "Tombstoned takedown".to_owned(),
                    license_spdx: "MIT".to_owned(),
                    trust_tier: HubTrustTier::SignedManifest,
                    status: HubListingStatus::Tombstone,
                    byte_size: 64,
                    sha256: sha256_hex_lower(b"gone-lint"),
                },
            ],
        };
        let shard_bytes = serde_json::to_vec(&shard)?;
        let shards_dir = hub_dir.join("shards");
        fs::create_dir_all(&shards_dir)?;
        fs::write(shards_dir.join("skills-p0.json"), &shard_bytes)?;

        let shard_digest = HubDisplayShardDigest {
            shard_id: shard.shard_id.clone(),
            facet: shard.facet.clone(),
            page: shard.page,
            sha256: sha256_hex_lower(&shard_bytes),
            gzip_bytes: 512,
            row_count: u16::try_from(shard.rows.len()).unwrap_or(0),
        };

        let root_bytes = serde_json::to_vec(&root)?;
        let root_envelope = sign_dsse_envelope(
            HUB_DSSE_ROOT_PAYLOAD_TYPE,
            &root_bytes,
            &[("root-a", &pki.root_a), ("root-b", &pki.root_b)],
        )?;
        let rev_bytes = serde_json::to_vec(&rev)?;
        let revocation_envelope = sign_dsse_envelope(
            HUB_DSSE_REVOCATION_PAYLOAD_TYPE,
            &rev_bytes,
            &[("rev-1", &pki.rev)],
        )?;
        let mut target_map = BTreeMap::new();
        let mut manifest_envelopes = BTreeMap::new();
        for m in &manifests {
            let m_bytes = serde_json::to_vec(m)?;
            target_map.insert(
                m.id.clone(),
                HubTargetDigest {
                    sha256: sha256_hex_lower(&m_bytes),
                    byte_size: m.byte_size,
                    license_spdx: m.license_spdx.clone(),
                },
            );
            manifest_envelopes.insert(
                m.id.clone(),
                sign_dsse_envelope(
                    HUB_DSSE_MANIFEST_PAYLOAD_TYPE,
                    &m_bytes,
                    &[("skills-1", &pki.skills)],
                )?,
            );
        }
        let targets = TufTargetsMetadata {
            class: HubArtifactClass::Skill,
            version: 1,
            expires_utc_secs,
            manifests: target_map,
        };
        let t_bytes = serde_json::to_vec(&targets)?;
        let mut targets_envelopes = BTreeMap::new();
        targets_envelopes.insert(
            HubArtifactClass::Skill,
            sign_dsse_envelope(
                HUB_DSSE_TARGETS_PAYLOAD_TYPE,
                &t_bytes,
                &[("skills-1", &pki.skills)],
            )?,
        );
        let mut targets_versions = BTreeMap::new();
        targets_versions.insert(
            HubArtifactClass::Skill,
            TufTargetFileMeta {
                version: 1,
                sha256: sha256_hex_lower(&t_bytes),
                bytes: t_bytes.len() as u64,
            },
        );
        let snapshot = TufSnapshotMetadata {
            version: 4,
            expires_utc_secs,
            targets_versions,
            revocation_epoch: rev.epoch,
            revocation_sha256: sha256_hex_lower(&rev_bytes),
            display_shards: vec![shard_digest],
        };
        let snap_bytes = serde_json::to_vec(&snapshot)?;
        let snapshot_envelope = sign_dsse_envelope(
            HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE,
            &snap_bytes,
            &[("snap-1", &pki.snap)],
        )?;
        let timestamp = TufTimestampMetadata {
            version: 2,
            expires_utc_secs,
            snapshot_version: snapshot.version,
            snapshot_sha256: sha256_hex_lower(&snap_bytes),
            revocation_epoch: rev.epoch,
        };
        let ts_bytes = serde_json::to_vec(&timestamp)?;
        let timestamp_envelope = sign_dsse_envelope(
            HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE,
            &ts_bytes,
            &[("ts-1", &pki.ts)],
        )?;
        StaticHubSnapshot {
            schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
            generated_utc_secs: now_secs(),
            root_envelope,
            timestamp_envelope,
            snapshot_envelope,
            revocation_envelope,
            targets_envelopes,
            manifest_envelopes,
        }
    };

    fs::write(hub_dir.join("root.json"), serde_json::to_vec(&root)?)?;
    fs::write(
        hub_dir.join("snapshot.json"),
        serde_json::to_vec(&snap_pkg)?,
    )?;
    Ok(())
}

#[test]
fn market_rpc_rejects_worker_plane_and_validates_query_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("bounds");
    let workspace = temp_dir("ws-bounds");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    let search_env = make_env(rpc_kind::MARKET_SEARCH, &MarketSearchReq::default())?;
    assert!(matches!(
        rt.handle_rpc(SocketPlane::Worker, &search_env),
        Err(DaemonError::UnauthorizedPlane(rpc_kind::MARKET_SEARCH))
    ));

    let list_env = RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind: rpc_kind::MARKET_SHARD_LIST,
        ext_bytes: Vec::new(),
        body_bytes: Vec::new(),
    };
    assert!(matches!(
        rt.handle_rpc(SocketPlane::Worker, &list_env),
        Err(DaemonError::UnauthorizedPlane(rpc_kind::MARKET_SHARD_LIST))
    ));

    for bad in [
        MarketSearchReq {
            limit: Some(0),
            ..MarketSearchReq::default()
        },
        MarketSearchReq {
            limit: Some(101),
            ..MarketSearchReq::default()
        },
        MarketSearchReq {
            query: "a".repeat(257),
            ..MarketSearchReq::default()
        },
        MarketSearchReq {
            tap: Some("../bad".to_owned()),
            ..MarketSearchReq::default()
        },
        MarketSearchReq {
            shard_id: Some("../root".to_owned()),
            ..MarketSearchReq::default()
        },
    ] {
        let env = make_env(rpc_kind::MARKET_SEARCH, &bad)?;
        assert!(
            matches!(
                rt.handle_rpc(SocketPlane::Client, &env),
                Err(DaemonError::BadRequest(_))
            ),
            "expected BadRequest for {bad:?}"
        );
    }

    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn market_rpc_serves_verified_snapshot_and_committed_display_shard()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("shard");
    let workspace = temp_dir("ws-shard");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    write_signed_cache(&state_dir, now_secs() + 3600, true)?;

    let list_env = RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind: rpc_kind::MARKET_SHARD_LIST,
        ext_bytes: Vec::new(),
        body_bytes: Vec::new(),
    };
    let (list_bytes, _) = rt.handle_rpc(SocketPlane::Client, &list_env)?;
    let list: MarketShardListResp = serde_json::from_slice(&list_bytes)?;
    assert_eq!(list.snapshot_version, 4);
    assert_eq!(list.revocation_epoch, 5);
    assert_eq!(list.shards.len(), 1);
    assert_eq!(list.shards[0].shard_id, "skills-p0");

    let snap_req = MarketSearchReq {
        query: "lint".to_owned(),
        class: Some("skill".to_owned()),
        ..MarketSearchReq::default()
    };
    let (snap_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::MARKET_SEARCH, &snap_req)?,
    )?;
    let snap_resp: MarketSearchResp = serde_json::from_slice(&snap_bytes)?;
    assert_eq!(snap_resp.source, "verified_snapshot");
    assert_eq!(snap_resp.total_matched, 2);
    assert_eq!(snap_resp.rows[0].id, "skills/alpha-lint");
    assert_eq!(snap_resp.rows[0].trust_tier, "signed_manifest");
    assert_eq!(
        snap_resp.rows[0].install_command.as_deref(),
        Some("srx plugin add hub/skills/alpha-lint@0.9.0")
    );

    let shard_req = MarketSearchReq {
        shard_id: Some("skills-p0".to_owned()),
        ..MarketSearchReq::default()
    };
    let (shard_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::MARKET_SEARCH, &shard_req)?,
    )?;
    let shard_resp: MarketSearchResp = serde_json::from_slice(&shard_bytes)?;
    assert_eq!(shard_resp.source, "verified_display_shard");
    assert_eq!(shard_resp.rows.len(), 3);
    assert!(shard_resp.rows.iter().all(|r| r.status != "tombstone"));
    assert!(
        shard_resp
            .rows
            .iter()
            .find(|r| r.id == "skills/old-lint")
            .is_some_and(|r| r.status == "yanked" && r.install_command.is_some())
    );
    assert!(
        shard_resp
            .rows
            .iter()
            .find(|r| r.id == "skills/blocked-lint")
            .is_some_and(|r| r.install_command.is_none())
    );

    let tomb_req = MarketSearchReq {
        shard_id: Some("skills-p0".to_owned()),
        include_tombstone: true,
        ..MarketSearchReq::default()
    };
    let (tomb_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::MARKET_SEARCH, &tomb_req)?,
    )?;
    let tomb_resp: MarketSearchResp = serde_json::from_slice(&tomb_bytes)?;
    assert_eq!(tomb_resp.rows.len(), 4);
    assert!(
        tomb_resp
            .rows
            .iter()
            .find(|r| r.status == "tombstone")
            .is_some_and(|r| r.install_command.is_none())
    );

    // Tamper 1 byte of shard JSON -> Policy error.
    let shard_path = state_dir.join("hub").join("shards").join("skills-p0.json");
    let mut raw = fs::read(&shard_path)?;
    raw.push(b' ');
    fs::write(&shard_path, raw)?;
    assert!(matches!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::MARKET_SEARCH, &shard_req)?
        ),
        Err(DaemonError::Policy(_))
    ));

    // Expired snapshot -> Policy error.
    write_signed_cache(&state_dir, now_secs() - 60, false)?;
    assert!(matches!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::MARKET_SEARCH, &snap_req)?
        ),
        Err(DaemonError::Policy(_))
    ));

    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn market_rpc_resolves_per_tap_cache_and_rejects_symlinks() -> Result<(), Box<dyn std::error::Error>>
{
    let state_dir = temp_dir("per-tap");
    let workspace = temp_dir("per-tap-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    // Write valid hub cache at <state_dir>/hub, then copy into <state_dir>/hub/taps/shulni.
    write_signed_cache(&state_dir, now_secs() + 3600, false)?;
    let hub_dir = state_dir.join("hub");
    let shulni_dir = hub_dir.join("taps").join("shulni");
    fs::create_dir_all(&shulni_dir)?;
    fs::copy(
        hub_dir.join("snapshot.json"),
        shulni_dir.join("snapshot.json"),
    )?;
    fs::copy(hub_dir.join("root.json"), shulni_dir.join("root.json"))?;

    let req = MarketSearchReq {
        query: "lint".to_owned(),
        tap: Some("shulni".to_owned()),
        ..MarketSearchReq::default()
    };
    let (bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::MARKET_SEARCH, &req)?,
    )?;
    let resp: MarketSearchResp = serde_json::from_slice(&bytes)?;
    assert_eq!(resp.tap, "shulni");
    assert!(
        resp.rows
            .iter()
            .any(|r| r.coordinate.starts_with("shulni/skills/"))
    );

    // Replace root.json with a symlink -> Policy error (fail closed).
    #[cfg(unix)]
    {
        let root_path = shulni_dir.join("root.json");
        let backup = shulni_dir.join("root.real.json");
        fs::rename(&root_path, &backup)?;
        std::os::unix::fs::symlink(&backup, &root_path)?;
        assert!(matches!(
            rt.handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::MARKET_SEARCH, &req)?
            ),
            Err(DaemonError::Policy(_))
        ));
    }

    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&workspace);
    Ok(())
}
