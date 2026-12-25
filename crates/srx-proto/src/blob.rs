//! Shared `#![no_std]` content-verified blob and torrent distribution DTOs (`ADR-0016`).

use crate::EgressTier;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Deterministic `WorkerId` bytes for `srx-blob --mode iroh-private` (`..._0004`).
pub const WORKER_ID_BLOB_IROH_BYTES: [u8; 16] =
    0x0194_0000_0000_7000_8000_0000_0000_0004u128.to_be_bytes();

/// Deterministic `WorkerId` bytes for `srx-blob --mode bt-public` (`..._0005`).
pub const WORKER_ID_BLOB_BT_BYTES: [u8; 16] =
    0x0194_0000_0000_7000_8000_0000_0000_0005u128.to_be_bytes();

/// ALPN identifier negotiated over `iroh` QUIC for authenticated `HaveBlob(root)` discovery.
pub const HAVE_BLOB_ALPN: &[u8] = b"sharbh/have-blob/1";

/// Binary frame magic prefix for `sharbh/have-blob/1`.
pub const HAVE_BLOB_FRAME_MAGIC: [u8; 4] = *b"SRHB";

/// Current `sharbh/have-blob/1` binary frame format version.
pub const HAVE_BLOB_FRAME_VERSION: u8 = 1;

/// Maximum serialized `HaveBlobQuery` or `HaveBlobReply` payload size (`16 KiB`).
pub const MAX_HAVE_BLOB_FRAME_BYTES: usize = 16 * 1024;

/// Maximum candidate room peers queried per `HaveBlob` discovery pass.
pub const MAX_HAVE_BLOB_CANDIDATE_PEERS: usize = 64;

/// Current `.srx/blobs/<name>.toml` pointer manifest schema version.
pub const BLOB_POINTER_SCHEMA_VERSION: u32 = 1;

/// Maximum `.srx/blobs/<name>.toml` pointer manifest size in bytes (`4 KiB`).
pub const MAX_BLOB_POINTER_BYTES: usize = 4096;

/// Minimum permitted `BEP 52` piece length (`16 KiB`).
pub const MIN_BLOB_PIECE_LENGTH: u32 = 16 * 1024;

/// Maximum permitted `BEP 52` piece length (`16 MiB`).
pub const MAX_BLOB_PIECE_LENGTH: u32 = 16 * 1024 * 1024;

/// Maximum permitted piece count per manifest (`262_144`).
pub const MAX_BLOB_PIECE_COUNT: u32 = 262_144;

/// Maximum permitted file count per manifest (`10_000`).
pub const MAX_BLOB_FILE_COUNT: u32 = 10_000;

/// Kind of artifact referenced by a `.srx/blobs/<name>.toml` pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlobArtifactKind {
    Dataset,
    ModelGguf,
    Cache,
    Archive,
}

/// Content-verified root digest set (named `BlobDigestSet` to avoid colliding with `llm::BlobDigest`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobDigestSet {
    pub btmh_sha256: String,
    pub iroh_blake3: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub btih_sha1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_sha256: Option<String>,
}

/// Advisory tracker and WebSeed hints (never hold policy authority; stripped unless allowlisted).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobHints {
    #[serde(default)]
    pub trackers: Vec<String>,
    #[serde(default)]
    pub webseeds: Vec<String>,
}

/// Canonical `.srx/blobs/<name>.toml` pointer manifest (`<= 4 KiB`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobPointerManifest {
    pub schema_version: u32,
    pub name: String,
    pub private: bool,
    pub total_bytes: u64,
    pub piece_length: u32,
    pub file_count: u32,
    pub artifact_kind: BlobArtifactKind,
    pub digests: BlobDigestSet,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent_meta_blake3: Option<String>,
    #[serde(default)]
    pub hints: BlobHints,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sshsig: Option<String>,
}

/// Worker execution mode isolating private `iroh` and public BitTorrent trust domains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BlobWorkerMode {
    IrohPrivate,
    BtPublic,
}

/// Lifecycle state for a content-verified blob transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlobStageState {
    Queued,
    Staging,
    Staged,
    Verifying,
    Committed,
    Seeding,
    Stopped,
    Failed,
}

/// Wire error returned by blob distribution RPCs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlobError {
    PointerOversized,
    UnsupportedSchemaVersion(u32),
    PointerEquivocation,
    V2WirePeersUnsupported,
    PolicyDenied(String),
    QuotaExceeded {
        requested_bytes: u64,
        cap_bytes: u64,
    },
    SsrfBlocked(String),
    InvalidPath(String),
    WorkerQuarantined,
    SoftUnloadTimeout,
    Io(String),
}

/// Request DTO for `CMD_BLOB_IMPORT` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobImportRequest {
    pub source_path: String,
    pub name: String,
    pub private: bool,
    pub artifact_kind: BlobArtifactKind,
    pub sign_sshsig: bool,
}

/// Request DTO for `CMD_BLOB_EXPORT` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobExportRequest {
    pub name: String,
    pub out_path: String,
    #[serde(default)]
    pub public: bool,
}

/// Response DTO for `CMD_BLOB_EXPORT` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobExportResponse {
    pub out_path: String,
    pub bytes: u64,
    pub btmh_sha256: String,
}

/// Request DTO for `CMD_BLOB_FETCH` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobFetchRequest {
    pub target: String,
    pub to_model: bool,
    pub seed_after: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_receipt_id: Option<[u8; 16]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer_addr_json: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<BlobPointerManifest>,
}

/// One promoted CAS file entry returned by `CMD_BLOB_FETCH` for local checkout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobCheckoutFile {
    pub rel_path: String,
    pub cas_digest: String,
    pub byte_len: u64,
}

/// Response DTO for `CMD_BLOB_FETCH` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobFetchResponse {
    pub manifest: BlobPointerManifest,
    pub cas_dir: String,
    pub files: Vec<BlobCheckoutFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staged_model_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_ctx_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_session: Option<BlobSeedResponse>,
}

/// Request DTO for `CMD_BLOB_SEED` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobSeedRequest {
    pub name: String,
    pub oneshot: bool,
    pub idle_timeout_s: u32,
    #[serde(default)]
    pub public: bool,
}

/// Response DTO for `CMD_BLOB_SEED` (`ClientPlane` and `WorkerPipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobSeedResponse {
    pub root_digest: String,
    pub iroh_blake3: String,
    pub endpoint_addr_json: String,
    pub pid: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_ctx_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats: Option<SeedSessionStats>,
}

/// Request DTO for `CMD_BLOB_WORKER_FETCH` (`WorkerPipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobWorkerFetchRequest {
    pub transfer_id: [u8; 16],
    pub manifest: BlobPointerManifest,
    pub peer_addr_json: String,
    pub staging_dir: String,
    pub rel_path: String,
    #[serde(default)]
    pub fetch_metadata_via_ut_metadata: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_fetch_bytes: Option<u64>,
}

/// One file entry inside a multi-file `CMD_BLOB_WORKER_SEED` request (`WorkerPipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobWorkerSeedFile {
    pub rel_path: String,
    pub byte_len: u64,
    pub cas_file_path: String,
}

/// Request DTO for `CMD_BLOB_WORKER_SEED` (`WorkerPipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobWorkerSeedRequest {
    pub root_digest: String,
    pub iroh_blake3: String,
    pub cas_file_path: String,
    pub oneshot: bool,
    pub idle_timeout_s: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<BlobWorkerSeedFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent_meta_cas_path: Option<String>,
}

/// Request DTO for `CMD_BLOB_STATUS` (`ClientPlane`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobStatusRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Summary row for one active or recent blob swarm transfer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobSwarmSummary {
    pub name: String,
    pub root_digest: String,
    pub mode: BlobWorkerMode,
    pub state: BlobStageState,
    pub bytes_done: u64,
    pub total_bytes: u64,
    pub peers: u32,
}

/// Response DTO for `CMD_BLOB_STATUS` (`ClientPlane`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobStatusResponse {
    pub active: Vec<BlobSwarmSummary>,
}

/// Request DTO for `CMD_BLOB_STOP` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobStopRequest {
    pub id: String,
}

/// Request DTO for `CMD_BLOB_EXPLAIN` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobExplainRequest {
    pub target: String,
}

/// Response DTO for `CMD_BLOB_EXPLAIN` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobExplainResponse {
    pub target: String,
    pub egress_tier: EgressTier,
    pub allowed: bool,
    pub reason: String,
    pub stripped_hints: u32,
}

/// Authenticated `HaveBlob(root)` room discovery request sent over `sharbh/have-blob/1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HaveBlobQuery {
    pub root_blake3: [u8; 32],
    pub sender_node_id: [u8; 32],
    pub sent_ns: i64,
}

/// Status returned by a `HaveBlobProtocolHandler` responder over `sharbh/have-blob/1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HaveBlobReplyStatus {
    Have,
    NotFound,
    RateLimited,
    Unauthorized,
    InvalidRequest,
}

/// Authenticated `HaveBlob(root)` room discovery reply sent over `sharbh/have-blob/1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HaveBlobReply {
    pub status: HaveBlobReplyStatus,
    pub root_blake3: [u8; 32],
    pub total_bytes: u64,
    pub responder_node_id: [u8; 32],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_index_blake3: Option<[u8; 32]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent_meta_blake3: Option<[u8; 32]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_count: Option<u32>,
}

/// Progress event push DTO for `CMD_BLOB_WORKER_PROGRESS` (`WorkerPipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobWorkerProgress {
    pub transfer_id: [u8; 16],
    pub state: BlobStageState,
    pub bytes_done: u64,
    pub total_bytes: u64,
    pub peers: u32,
}

/// One flat staging slot emitted by `srx-blob` before exit-before-verify promotion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StagedBlobFile {
    pub file_idx: u32,
    pub rel_path: String,
    pub byte_len: u64,
    pub staging_slot: String,
}

/// Privacy-invariant audit counters appended to `srx-audit.db` (`ext_jcs`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobAuditCounters {
    pub dht_packets_sent: u64,
    pub pex_peers_exchanged: u64,
    pub lsd_packets_sent: u64,
    pub ssrf_tracker_blocks: u64,
    pub byzantine_pieces_dropped: u64,
    pub egress_enforcement: String,
    pub tracker_hosts_sanitized: Vec<String>,
}

/// Completion report returned by `srx-blob` before exit and `srxd` verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StagedBlobReport {
    pub transfer_id: [u8; 16],
    pub manifest: BlobPointerManifest,
    pub staging_dir: String,
    pub files: Vec<StagedBlobFile>,
    pub audit: BlobAuditCounters,
}

/// Statistics returned when a seeding session exits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedSessionStats {
    pub root_digest: String,
    pub bytes_uploaded: u64,
    pub peers_served: u32,
    pub duration_ms: u64,
}

/// Request DTO for `CMD_BLOB_WORKER_SOFT_UNLOAD` (`WorkerPipe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoftUnloadRequest {
    pub deadline_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::{
        WORKER_ID_LLAMA_SERVER_BYTES, WORKER_ID_LLM_LOCAL_BYTES, WORKER_ID_LLM_SERVE_BYTES,
    };
    use crate::version::CapFlags;
    use alloc::vec;

    #[test]
    fn worker_ids_are_distinct_from_llm_workers() {
        let all = [
            WORKER_ID_LLM_LOCAL_BYTES,
            WORKER_ID_LLAMA_SERVER_BYTES,
            WORKER_ID_LLM_SERVE_BYTES,
            WORKER_ID_BLOB_IROH_BYTES,
            WORKER_ID_BLOB_BT_BYTES,
        ];
        for i in 0..all.len() {
            for j in (i + 1)..all.len() {
                assert_ne!(all[i], all[j]);
            }
        }
        assert_eq!(CapFlags::BLOB_SWARM_V1.bits(), 1 << 19);
    }

    #[test]
    fn blob_pointer_manifest_round_trips_and_denies_unknown_fields() {
        let manifest = BlobPointerManifest {
            schema_version: BLOB_POINTER_SCHEMA_VERSION,
            name: String::from("eval-corpus"),
            private: true,
            total_bytes: 4096,
            piece_length: MIN_BLOB_PIECE_LENGTH,
            file_count: 1,
            artifact_kind: BlobArtifactKind::Dataset,
            digests: BlobDigestSet {
                btmh_sha256: String::from("aa"),
                iroh_blake3: String::from("bb"),
                btih_sha1: None,
                file_sha256: None,
            },
            torrent_meta_blake3: Some(String::from("cc")),
            hints: BlobHints {
                trackers: vec![],
                webseeds: vec![],
            },
            sshsig: None,
        };
        let encoded = match serde_json::to_vec(&manifest) {
            Ok(b) => b,
            Err(e) => panic!("encode manifest: {e}"),
        };
        let decoded: BlobPointerManifest = match serde_json::from_slice(&encoded) {
            Ok(m) => m,
            Err(e) => panic!("decode manifest: {e}"),
        };
        assert_eq!(decoded, manifest);

        let unknown = br#"{"schema_version":1,"name":"x","private":true,"total_bytes":1,"piece_length":16384,"file_count":1,"artifact_kind":"dataset","digests":{"btmh_sha256":"a","iroh_blake3":"b"},"evil":true}"#;
        assert!(serde_json::from_slice::<BlobPointerManifest>(unknown).is_err());
    }

    #[test]
    fn phase4b_worker_and_client_dtos_round_trip_and_deny_unknown_fields() {
        let manifest = BlobPointerManifest {
            schema_version: BLOB_POINTER_SCHEMA_VERSION,
            name: String::from("weights.gguf"),
            private: true,
            total_bytes: 128,
            piece_length: MIN_BLOB_PIECE_LENGTH,
            file_count: 1,
            artifact_kind: BlobArtifactKind::ModelGguf,
            digests: BlobDigestSet {
                btmh_sha256: String::from("aa"),
                iroh_blake3: String::from("bb"),
                btih_sha1: None,
                file_sha256: None,
            },
            torrent_meta_blake3: None,
            hints: BlobHints::default(),
            sshsig: None,
        };
        let fetch_req = BlobFetchRequest {
            target: String::from("weights.gguf"),
            to_model: true,
            seed_after: false,
            approval_receipt_id: None,
            peer_addr_json: Some(String::from("{}")),
            manifest: Some(manifest.clone()),
        };
        let raw = serde_json::to_vec(&fetch_req).unwrap_or_else(|e| panic!("enc fetch_req: {e}"));
        let dec: BlobFetchRequest =
            serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec fetch_req: {e}"));
        assert_eq!(dec, fetch_req);

        let seed_resp = BlobSeedResponse {
            root_digest: String::from("aa"),
            iroh_blake3: String::from("bb"),
            endpoint_addr_json: String::from("{}"),
            pid: 42,
            trace_ctx_hex: Some(String::from("0304")),
            stats: None,
        };
        let raw = serde_json::to_vec(&seed_resp).unwrap_or_else(|e| panic!("enc seed_resp: {e}"));
        let dec: BlobSeedResponse =
            serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec seed_resp: {e}"));
        assert_eq!(dec, seed_resp);
        assert!(serde_json::from_slice::<BlobSeedResponse>(br#"{"root_digest":"a","iroh_blake3":"b","endpoint_addr_json":"{}","pid":1,"evil":true}"#).is_err());

        let fetch_resp = BlobFetchResponse {
            manifest: manifest.clone(),
            cas_dir: String::from("/tmp/cas"),
            files: vec![BlobCheckoutFile {
                rel_path: String::from("weights.gguf"),
                cas_digest: String::from("bb"),
                byte_len: 128,
            }],
            staged_model_path: Some(String::from("/tmp/staged.gguf")),
            trace_ctx_hex: Some(String::from("0102")),
            seed_session: Some(seed_resp.clone()),
        };
        let raw = serde_json::to_vec(&fetch_resp).unwrap_or_else(|e| panic!("enc fetch_resp: {e}"));
        let dec: BlobFetchResponse =
            serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec fetch_resp: {e}"));
        assert_eq!(dec, fetch_resp);
        assert!(
            serde_json::from_slice::<BlobFetchResponse>(br#"{"manifest":null,"extra":1}"#).is_err()
        );

        let w_fetch = BlobWorkerFetchRequest {
            transfer_id: [1u8; 16],
            manifest,
            peer_addr_json: String::from("{}"),
            staging_dir: String::from("/tmp/stage"),
            rel_path: String::from("weights.gguf"),
            fetch_metadata_via_ut_metadata: true,
            max_fetch_bytes: Some(16 * 1024 * 1024),
        };
        let raw = serde_json::to_vec(&w_fetch).unwrap_or_else(|e| panic!("enc w_fetch: {e}"));
        let dec: BlobWorkerFetchRequest =
            serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec w_fetch: {e}"));
        assert_eq!(dec, w_fetch);
        assert!(serde_json::from_slice::<BlobWorkerFetchRequest>(br#"{"bad":true}"#).is_err());

        let w_seed = BlobWorkerSeedRequest {
            root_digest: String::from("aa"),
            iroh_blake3: String::from("bb"),
            cas_file_path: String::from("/tmp/cas/bb"),
            oneshot: true,
            idle_timeout_s: 30,
            files: Vec::new(),
            torrent_meta_cas_path: Some(String::from("/tmp/cas/meta")),
        };
        let raw = serde_json::to_vec(&w_seed).unwrap_or_else(|e| panic!("enc w_seed: {e}"));
        let dec: BlobWorkerSeedRequest =
            serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec w_seed: {e}"));
        assert_eq!(dec, w_seed);
        assert!(serde_json::from_slice::<BlobWorkerSeedRequest>(br#"{"root_digest":"a","iroh_blake3":"b","cas_file_path":"/x","oneshot":false,"idle_timeout_s":10,"extra":1}"#).is_err());

        let hb_query = HaveBlobQuery {
            root_blake3: [0x11u8; 32],
            sender_node_id: [0x22u8; 32],
            sent_ns: 123_456,
        };
        let raw = serde_json::to_vec(&hb_query).unwrap_or_else(|e| panic!("enc hb_query: {e}"));
        let dec: HaveBlobQuery =
            serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec hb_query: {e}"));
        assert_eq!(dec, hb_query);
        assert!(serde_json::from_slice::<HaveBlobQuery>(br#"{"extra":true}"#).is_err());

        let hb_reply = HaveBlobReply {
            status: HaveBlobReplyStatus::Have,
            root_blake3: [0x11u8; 32],
            total_bytes: 4096,
            responder_node_id: [0x33u8; 32],
            bundle_index_blake3: Some([0x44u8; 32]),
            torrent_meta_blake3: Some([0x55u8; 32]),
            file_count: Some(2),
        };
        let raw = serde_json::to_vec(&hb_reply).unwrap_or_else(|e| panic!("enc hb_reply: {e}"));
        let dec: HaveBlobReply =
            serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec hb_reply: {e}"));
        assert_eq!(dec, hb_reply);
        assert!(serde_json::from_slice::<HaveBlobReply>(br#"{"extra":true}"#).is_err());
    }
}
