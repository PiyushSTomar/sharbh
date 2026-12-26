//! Integration tests for Wave 3 (`FF-174`) read-only Sharbh Marketplace browse in `srx-web`.

use ed25519_dalek::SigningKey;
use serde_json::Value;
use srx_policy::hub::{
    HubSnapshotSigningKeys, HubSnapshotVersions, build_signed_hub_snapshot, mirror_locator,
    sha256_hex_lower, sign_dsse_envelope,
};
use srx_proto::{
    EgressTier, HUB_DISPLAY_SHARD_SCHEMA_VERSION, HUB_DSSE_REVOCATION_PAYLOAD_TYPE,
    HUB_DSSE_ROOT_PAYLOAD_TYPE, HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE, HUB_DSSE_TARGETS_PAYLOAD_TYPE,
    HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE, HUB_SNAPSHOT_SCHEMA_VERSION, HubArtifactClass, HubDisplayRow,
    HubDisplayShard, HubDisplayShardDigest, HubListingStatus, HubManifest, HubTargetDigest,
    HubTrustTier, StaticHubSnapshot, TufRevocationMetadata, TufRoleDelegation, TufRootMetadata,
    TufSnapshotMetadata, TufTargetFileMeta, TufTargetsMetadata, TufTimestampMetadata,
};
use srx_web::{
    DOCUMENT_CSP, MarketQuery, WebSecurityConfig, WebServer, sanitize_catalog_text,
    validate_shard_id,
};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static DIR_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "srx-web-market-{label}-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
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
            root_a: SigningKey::from_bytes(&[11u8; 32]),
            root_b: SigningKey::from_bytes(&[12u8; 32]),
            ts: SigningKey::from_bytes(&[13u8; 32]),
            snap: SigningKey::from_bytes(&[14u8; 32]),
            rev: SigningKey::from_bytes(&[15u8; 32]),
            skills: SigningKey::from_bytes(&[16u8; 32]),
            themes: SigningKey::from_bytes(&[17u8; 32]),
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

fn sample_manifests() -> Vec<HubManifest> {
    vec![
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
        HubManifest {
            schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
            id: "themes/patra-dark".to_owned(),
            class: HubArtifactClass::Theme,
            version: "2.0.0".to_owned(),
            license_spdx: "MIT".to_owned(),
            sha256: sha256_hex_lower(b"patra-dark"),
            byte_size: 512,
            chunk_size: 0,
            chunk_sha256s: vec![],
            mirrors: vec![mirror_locator(
                "https://hub.sharbh.dev/themes/patra-dark.tar",
                None,
                "r2",
            )],
            canonical_chat_template: None,
            is_blind_holdout: false,
            wasi_capability_proof: None,
        },
    ]
}

fn write_signed_cache(state_dir: &Path, expires_utc_secs: i64, with_shard: bool) {
    let pki = TestPki::new();
    let root = pki.root(expires_utc_secs);
    let rev = TufRevocationMetadata {
        epoch: 3,
        expires_utc_secs,
        revoked_key_ids: vec![],
        revoked_manifest_sha256s: vec![],
    };
    let manifests = sample_manifests();
    let hub_dir = state_dir.join("hub");
    fs::create_dir_all(&hub_dir).unwrap_or_else(|e| panic!("mkdir hub: {e}"));

    let snap_pkg = if !with_shard {
        let mut targets_versions = BTreeMap::new();
        targets_versions.insert(HubArtifactClass::Skill, 1);
        targets_versions.insert(HubArtifactClass::Theme, 1);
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
        )
        .unwrap_or_else(|e| panic!("build snapshot: {e}"))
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
                    summary: "Fast linter <script>alert(1)</script> safe".to_owned(),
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
        let shard_bytes = serde_json::to_vec(&shard).unwrap_or_else(|e| panic!("shard json: {e}"));
        let shards_dir = hub_dir.join("shards");
        fs::create_dir_all(&shards_dir).unwrap_or_else(|e| panic!("mkdir shards: {e}"));
        fs::write(shards_dir.join("skills-p0.json"), &shard_bytes)
            .unwrap_or_else(|e| panic!("write shard: {e}"));

        let shard_digest = HubDisplayShardDigest {
            shard_id: shard.shard_id.clone(),
            facet: shard.facet.clone(),
            page: shard.page,
            sha256: sha256_hex_lower(&shard_bytes),
            gzip_bytes: 512,
            row_count: u16::try_from(shard.rows.len()).unwrap_or(0),
        };

        let root_bytes = serde_json::to_vec(&root).unwrap_or_else(|e| panic!("root json: {e}"));
        let root_envelope = sign_dsse_envelope(
            HUB_DSSE_ROOT_PAYLOAD_TYPE,
            &root_bytes,
            &[("root-a", &pki.root_a), ("root-b", &pki.root_b)],
        )
        .unwrap_or_else(|e| panic!("sign root: {e}"));

        let rev_bytes = serde_json::to_vec(&rev).unwrap_or_else(|e| panic!("rev json: {e}"));
        let revocation_envelope = sign_dsse_envelope(
            HUB_DSSE_REVOCATION_PAYLOAD_TYPE,
            &rev_bytes,
            &[("rev-1", &pki.rev)],
        )
        .unwrap_or_else(|e| panic!("sign rev: {e}"));

        let m_bytes =
            serde_json::to_vec(&manifests[0]).unwrap_or_else(|e| panic!("manifest json: {e}"));
        let mut target_map = BTreeMap::new();
        target_map.insert(
            manifests[0].id.clone(),
            HubTargetDigest {
                sha256: sha256_hex_lower(&m_bytes),
                byte_size: manifests[0].byte_size,
                license_spdx: manifests[0].license_spdx.clone(),
            },
        );
        let targets = TufTargetsMetadata {
            class: HubArtifactClass::Skill,
            version: 1,
            expires_utc_secs,
            manifests: target_map,
        };
        let t_bytes = serde_json::to_vec(&targets).unwrap_or_else(|e| panic!("targets json: {e}"));
        let t_env = sign_dsse_envelope(
            HUB_DSSE_TARGETS_PAYLOAD_TYPE,
            &t_bytes,
            &[("skills-1", &pki.skills)],
        )
        .unwrap_or_else(|e| panic!("sign targets: {e}"));
        let mut targets_envelopes = BTreeMap::new();
        targets_envelopes.insert(HubArtifactClass::Skill, t_env);
        let mut targets_versions = BTreeMap::new();
        targets_versions.insert(
            HubArtifactClass::Skill,
            TufTargetFileMeta {
                version: 1,
                sha256: sha256_hex_lower(&t_bytes),
                bytes: t_bytes.len() as u64,
            },
        );
        let mut manifest_envelopes = BTreeMap::new();
        let m_env = sign_dsse_envelope(
            "application/vnd.sharbh.hub.manifest.v1+json",
            &m_bytes,
            &[("skills-1", &pki.skills)],
        )
        .unwrap_or_else(|e| panic!("sign manifest: {e}"));
        manifest_envelopes.insert(manifests[0].id.clone(), m_env);

        let snapshot = TufSnapshotMetadata {
            version: 4,
            expires_utc_secs,
            targets_versions,
            revocation_epoch: rev.epoch,
            revocation_sha256: sha256_hex_lower(&rev_bytes),
            display_shards: vec![shard_digest],
        };
        let snap_bytes = serde_json::to_vec(&snapshot).unwrap_or_else(|e| panic!("snap json: {e}"));
        let snapshot_envelope = sign_dsse_envelope(
            HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE,
            &snap_bytes,
            &[("snap-1", &pki.snap)],
        )
        .unwrap_or_else(|e| panic!("sign snap: {e}"));

        let timestamp = TufTimestampMetadata {
            version: 2,
            expires_utc_secs,
            snapshot_version: snapshot.version,
            snapshot_sha256: sha256_hex_lower(&snap_bytes),
            revocation_epoch: rev.epoch,
        };
        let ts_bytes = serde_json::to_vec(&timestamp).unwrap_or_else(|e| panic!("ts json: {e}"));
        let timestamp_envelope = sign_dsse_envelope(
            HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE,
            &ts_bytes,
            &[("ts-1", &pki.ts)],
        )
        .unwrap_or_else(|e| panic!("sign ts: {e}"));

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

    let root_json = serde_json::to_vec(&root).unwrap_or_else(|e| panic!("root json: {e}"));
    let snap_json = serde_json::to_vec(&snap_pkg).unwrap_or_else(|e| panic!("snap json: {e}"));
    fs::write(hub_dir.join("root.json"), root_json).unwrap_or_else(|e| panic!("write root: {e}"));
    fs::write(hub_dir.join("snapshot.json"), snap_json)
        .unwrap_or_else(|e| panic!("write snap: {e}"));
}

fn send_http(addr: SocketAddr, request: &str) -> (u16, String, String) {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect {addr}: {e}"));
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    stream
        .write_all(request.as_bytes())
        .unwrap_or_else(|e| panic!("write request: {e}"));
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    let (head, body) = resp.split_once("\r\n\r\n").unwrap_or((resp.as_str(), ""));
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(0);
    (status, head.to_owned(), body.to_owned())
}

fn spawn_server(state_dir: PathBuf, n_reqs: usize) -> (SocketAddr, thread::JoinHandle<()>) {
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        state_dir: Some(state_dir),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));
    let addr = server.local_addr();
    let srv = Arc::clone(&server);
    let handle = thread::spawn(move || {
        for _ in 0..n_reqs {
            let _ = srv.serve_once();
        }
    });
    (addr, handle)
}

fn pair_bearer_token(addr: SocketAddr) -> String {
    let (st_mint, _, mint_body) = send_http(
        addr,
        &format!(
            "POST /api/v1/pair/mint HTTP/1.1\r\nHost: {addr}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_mint, 200);
    let mint_json: Value =
        serde_json::from_str(&mint_body).unwrap_or_else(|e| panic!("mint json: {e}"));
    let claim_payload = serde_json::json!({ "ticket": mint_json["ticket"] }).to_string();
    let (st_claim, _, claim_body) = send_http(
        addr,
        &format!(
            "POST /api/v1/pair/claim HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{claim_payload}",
            claim_payload.len()
        ),
    );
    assert_eq!(st_claim, 200);
    let claim_json: Value =
        serde_json::from_str(&claim_body).unwrap_or_else(|e| panic!("claim json: {e}"));
    claim_json["session_token"]
        .as_str()
        .unwrap_or_else(|| panic!("missing bearer token in {claim_json}"))
        .to_owned()
}

#[test]
fn marketplace_api_requires_bearer_session_and_rejects_post_mutations() {
    let state_dir = temp_dir("auth");
    let (addr, handle) = spawn_server(state_dir.clone(), 4);

    let (st_search, _, _) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/search HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_search, 401);

    let (st_shards, _, _) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/shards HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_shards, 401);

    let (st_post_html, _, _) = send_http(
        addr,
        &format!(
            "POST /marketplace HTTP/1.1\r\nHost: {addr}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_post_html, 403);

    let (st_post_api, _, _) = send_http(
        addr,
        &format!(
            "POST /api/v1/marketplace/search HTTP/1.1\r\nHost: {addr}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_post_api, 403);

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn marketplace_api_serves_verified_snapshot_under_airgap_local() {
    let state_dir = temp_dir("snapshot");
    write_signed_cache(&state_dir, now_secs() + 3600, false);
    let (addr, handle) = spawn_server(state_dir.clone(), 3);
    let token = pair_bearer_token(addr);

    let (st, _, body) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/search?q=lint&class=skill&tap=hub HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st, 200, "body={body}");
    let json: Value = serde_json::from_str(&body).unwrap_or_else(|e| panic!("json: {e}"));
    assert_eq!(json["source"], "verified_snapshot");
    assert_eq!(json["snapshot_version"], 4);
    assert_eq!(json["revocation_epoch"], 3);
    assert_eq!(json["total_matched"], 2);
    let rows = json["rows"].as_array().unwrap_or_else(|| panic!("rows"));
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["id"], "skills/alpha-lint");
    assert_eq!(rows[0]["trust_tier"], "signed_manifest");
    assert_eq!(
        rows[0]["install_command"],
        "srx plugin add hub/skills/alpha-lint@0.9.0"
    );
    assert_eq!(rows[1]["id"], "skills/lint-fast");

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn marketplace_display_shard_verifies_digest_and_enforces_visibility_rules() {
    let state_dir = temp_dir("shard");
    write_signed_cache(&state_dir, now_secs() + 3600, true);
    let (addr, handle) = spawn_server(state_dir.clone(), 5);
    let token = pair_bearer_token(addr);

    let (st_shards, _, shards_body) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/shards HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_shards, 200, "body={shards_body}");
    let shards_json: Value =
        serde_json::from_str(&shards_body).unwrap_or_else(|e| panic!("shards json: {e}"));
    assert_eq!(shards_json["shards"][0]["shard_id"], "skills-p0");

    let (st_def, _, def_body) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/search?shard=skills-p0 HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_def, 200, "body={def_body}");
    let def_json: Value =
        serde_json::from_str(&def_body).unwrap_or_else(|e| panic!("def json: {e}"));
    assert_eq!(def_json["source"], "verified_display_shard");
    let def_rows = def_json["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("rows"));
    assert_eq!(def_rows.len(), 3);
    assert!(def_rows.iter().all(|r| r["status"] != "tombstone"));
    let yanked = def_rows
        .iter()
        .find(|r| r["id"] == "skills/old-lint")
        .unwrap_or_else(|| panic!("missing yanked"));
    assert_eq!(yanked["status"], "yanked");
    assert_eq!(
        yanked["install_command"],
        "srx plugin add hub/skills/old-lint@0.1.0"
    );
    let blocked = def_rows
        .iter()
        .find(|r| r["id"] == "skills/blocked-lint")
        .unwrap_or_else(|| panic!("missing blocked"));
    assert!(blocked["install_command"].is_null());

    let (st_all, _, all_body) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/search?shard=skills-p0&include_tombstone=1 HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_all, 200, "body={all_body}");
    let all_json: Value =
        serde_json::from_str(&all_body).unwrap_or_else(|e| panic!("all json: {e}"));
    let all_rows = all_json["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("rows"));
    assert_eq!(all_rows.len(), 4);
    let tomb = all_rows
        .iter()
        .find(|r| r["status"] == "tombstone")
        .unwrap_or_else(|| panic!("missing tombstone"));
    assert!(tomb["install_command"].is_null());

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn marketplace_rejects_tampered_shard_traversal_and_symlink() {
    let state_dir = temp_dir("tamper");
    write_signed_cache(&state_dir, now_secs() + 3600, true);
    let shard_path = state_dir.join("hub").join("shards").join("skills-p0.json");
    let orig = fs::read(&shard_path).unwrap_or_else(|e| panic!("read shard: {e}"));
    let mut tampered = orig.clone();
    tampered.push(b' ');
    fs::write(&shard_path, &tampered).unwrap_or_else(|e| panic!("write tampered: {e}"));

    #[cfg(unix)]
    let req_count = 5;
    #[cfg(not(unix))]
    let req_count = 4;

    let (addr, handle) = spawn_server(state_dir.clone(), req_count);
    let token = pair_bearer_token(addr);

    let (st_trav, _, _) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/search?shard=../root HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_trav, 400);

    let (st_tamper, _, _) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/search?shard=skills-p0 HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_tamper, 403);

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let real_copy = state_dir.join("real-shard.json");
        fs::write(&real_copy, &orig).unwrap_or_else(|e| panic!("write real copy: {e}"));
        fs::remove_file(&shard_path).unwrap_or_else(|e| panic!("remove shard: {e}"));
        symlink(&real_copy, &shard_path).unwrap_or_else(|e| panic!("symlink shard: {e}"));
        let (st_sym, _, _) = send_http(
            addr,
            &format!(
                "GET /api/v1/marketplace/search?shard=skills-p0 HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
            ),
        );
        assert_eq!(st_sym, 403);
    }

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn marketplace_html_escapes_xss_strips_bidi_and_preserves_security_headers() {
    assert_eq!(
        sanitize_catalog_text("\x1b[31mhi\x1b[0m\u{202E}safe"),
        "hisafe"
    );
    assert!(validate_shard_id("../evil").is_err());

    let state_dir = temp_dir("html");
    write_signed_cache(&state_dir, now_secs() + 3600, true);
    let (addr, handle) = spawn_server(state_dir.clone(), 2);

    let (st, head, body) = send_http(
        addr,
        &format!(
            "GET /marketplace?shard=skills-p0 HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st, 200, "body={body}");
    assert!(head.contains("Cross-Origin-Opener-Policy: same-origin"));
    assert!(head.contains("Cross-Origin-Embedder-Policy: require-corp"));
    assert!(head.contains(&format!("Content-Security-Policy: {DOCUMENT_CSP}")));
    assert!(body.contains("class=\"catalog-bar\""));
    assert!(!body.contains("<section class=\"hero\">"));
    assert!(body.contains("class=\"sha-cell\""));
    let (st_css, _, css_body) = send_http(
        addr,
        &format!("GET /assets/app.css HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(st_css, 200);
    assert!(css_body.contains("Sharbh Mono Nerd Font"));
    assert!(css_body.contains(".catalog-bar"));
    assert!(css_body.contains(".sha-cell"));
    let bar_pos = body
        .find("class=\"catalog-bar\"")
        .unwrap_or_else(|| panic!("missing catalog-bar"));
    let row_pos = body
        .find("<details class=\"card\" id=\"pkg-")
        .unwrap_or_else(|| panic!("missing catalog row"));
    assert!(bar_pos < row_pos, "catalog-bar must precede catalog rows");
    assert!(body.contains("<details class=\"card\" id=\"pkg-"));
    assert!(body.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!body.contains("<script"));
    assert!(!body.contains('\u{202E}'));
    assert!(!body.contains("type=\"search\""));
    assert!(!body.contains("srx plugin add hub/skills/blocked-lint@0.2.0"));
    assert!(body.contains("srx plugin add hub/skills/lint-fast@1.2.0"));

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn marketplace_query_validation_and_row_limit_bounds() {
    let state_dir = temp_dir("bounds");
    write_signed_cache(&state_dir, now_secs() - 60, false);
    let (addr, handle) = spawn_server(state_dir.clone(), 7);
    let token = pair_bearer_token(addr);

    let long_q = "a".repeat(257);
    for qs in [
        "limit=101".to_owned(),
        "limit=0".to_owned(),
        format!("q={long_q}"),
        "tap=Bad/Tap".to_owned(),
    ] {
        let (st, _, _) = send_http(
            addr,
            &format!(
                "GET /api/v1/marketplace/search?{qs} HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
            ),
        );
        assert_eq!(st, 400, "expected 400 for {qs}");
    }

    let (st_exp, _, _) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/search HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_exp, 403);

    let default_q = MarketQuery::default();
    assert_eq!(default_q.tap, "hub");
    assert!(!default_q.include_tombstone);

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn marketplace_missing_cache_renders_200_empty_state_while_tamper_fails_closed() {
    let state_dir = temp_dir("empty-cache");
    let (addr, handle) = spawn_server(state_dir.clone(), 2);

    let (st_empty, _, body_empty) = send_http(
        addr,
        &format!("GET /marketplace HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(st_empty, 200, "body={body_empty}");
    assert!(
        body_empty.contains("No verified Sharbh Hub snapshot cached yet"),
        "expected empty-cache message, got: {body_empty}"
    );
    assert!(!body_empty.to_ascii_lowercase().contains("<script"));
    assert!(!body_empty.to_ascii_lowercase().contains("style=\""));

    let (st_shard, _, _) = send_http(
        addr,
        &format!(
            "GET /marketplace?shard=missing-shard HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_shard, 400);

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn marketplace_api_resolves_per_tap_snapshot_cache() {
    let state_dir = temp_dir("per-tap-web");
    write_signed_cache(&state_dir, now_secs() + 3600, false);
    let hub_dir = state_dir.join("hub");
    let shulni_dir = hub_dir.join("taps").join("shulni");
    fs::create_dir_all(&shulni_dir).unwrap_or_else(|e| panic!("mkdir shulni: {e}"));
    fs::copy(
        hub_dir.join("snapshot.json"),
        shulni_dir.join("snapshot.json"),
    )
    .unwrap_or_else(|e| panic!("copy snap: {e}"));
    fs::copy(hub_dir.join("root.json"), shulni_dir.join("root.json"))
        .unwrap_or_else(|e| panic!("copy root: {e}"));

    let (addr, handle) = spawn_server(state_dir.clone(), 3);
    let token = pair_bearer_token(addr);
    let (status, _, body) = send_http(
        addr,
        &format!(
            "GET /api/v1/marketplace/search?tap=shulni&q=lint HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(status, 200, "body={body}");
    let json: serde_json::Value =
        serde_json::from_str(&body).unwrap_or_else(|e| panic!("parse json: {e}"));
    assert_eq!(json["tap"], "shulni");
    let rows = json["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("rows array"));
    assert!(rows.iter().any(|r| {
        r["coordinate"]
            .as_str()
            .unwrap_or("")
            .starts_with("shulni/")
    }));

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn marketplace_html_renders_trinity_tap_switcher_and_preserves_tap_links() {
    let state_dir = temp_dir("per-tap-html");
    write_signed_cache(&state_dir, now_secs() + 3600, true);
    let hub_dir = state_dir.join("hub");
    let shulni_dir = hub_dir.join("taps").join("shulni");
    let shulni_shards = shulni_dir.join("shards");
    fs::create_dir_all(&shulni_shards).unwrap_or_else(|e| panic!("mkdir shulni shards: {e}"));
    fs::copy(
        hub_dir.join("snapshot.json"),
        shulni_dir.join("snapshot.json"),
    )
    .unwrap_or_else(|e| panic!("copy snap: {e}"));
    fs::copy(hub_dir.join("root.json"), shulni_dir.join("root.json"))
        .unwrap_or_else(|e| panic!("copy root: {e}"));
    fs::copy(
        hub_dir.join("shards").join("skills-p0.json"),
        shulni_shards.join("skills-p0.json"),
    )
    .unwrap_or_else(|e| panic!("copy shard: {e}"));

    let (addr, handle) = spawn_server(state_dir.clone(), 1);
    let (status, _, body) = send_http(
        addr,
        &format!(
            "GET /marketplace?tap=shulni HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(status, 200, "body={body}");
    assert!(body.contains("aria-label=\"Trinity taps\""));
    assert!(body.contains("href=\"/marketplace?tap=shulni\""));
    assert!(body.contains("href=\"/marketplace?tap=prangri\""));
    assert!(body.contains("<input type=\"hidden\" name=\"tap\" value=\"shulni\">"));
    assert!(body.contains("href=\"/marketplace?tap=shulni&amp;shard=skills-p0\""));
    assert!(body.contains("shulni/skills/lint-fast"));
    assert!(!body.contains("<script"));
    assert!(!body.contains("style="));

    let _ = handle.join();
    let _ = fs::remove_dir_all(&state_dir);
}

#[test]
fn web_serves_confined_woff_webfonts_and_emits_font_face_in_app_css() {
    let base = temp_dir("webfonts");
    let root_dir = base.join("site");
    let fonts_dir = root_dir.join("assets").join("fonts");
    fs::create_dir_all(&fonts_dir).unwrap_or_else(|e| panic!("mkdir fonts: {e}"));
    let font_name = "SharbhMonoNerdFont-Regular-latin-25a32d6a.woff";
    fs::write(fonts_dir.join(font_name), b"wOFF\x00\x01\x00\x00dummy")
        .unwrap_or_else(|e| panic!("write woff: {e}"));

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        root_dir: Some(root_dir),
        state_dir: Some(base.clone()),
        workspace_dir: None,
        relay_urls: vec![],
        allow_remote: false,
        surface_config_path: None,
    };
    let server = WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}"));
    let addr = server.local_addr();
    let handle = thread::spawn(move || {
        for _ in 0..3 {
            let _ = server.serve_once();
        }
    });

    let (st_font, head_font, body_font) = send_http(
        addr,
        &format!(
            "GET /assets/fonts/{font_name} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_font, 200, "head={head_font} body={body_font}");
    assert!(head_font.contains("Content-Type: font/woff"));
    assert!(head_font.contains("Cache-Control: public, max-age=31536000, immutable"));
    assert!(head_font.contains("X-Content-Type-Options: nosniff"));
    assert!(body_font.starts_with("wOFF"));

    let (st_css, _, css_body) = send_http(
        addr,
        &format!("GET /assets/app.css HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(st_css, 200);
    assert!(css_body.contains("@font-face"));
    assert!(css_body.contains("Sharbh Mono Nerd Font"));
    assert!(css_body.contains(&format!("/assets/fonts/{font_name}")));

    let (st_trav, _, _) = send_http(
        addr,
        &format!(
            "GET /assets/fonts/../evil.woff HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(st_trav, 403);
    assert!(DOCUMENT_CSP.contains("font-src 'self'"));

    let _ = handle.join();
    let _ = fs::remove_dir_all(&base);
}
