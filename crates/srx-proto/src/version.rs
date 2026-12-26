//! Protocol constants, versions, capability bits, RPC kind ranges, and errors.

use alloc::string::String;
use bitflags::bitflags;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Current wire protocol major version.
pub const PROTO_MAJOR: u16 = 1;

/// Current wire protocol minor version.
pub const PROTO_MINOR: u16 = 0;

/// Frame magic bytes (`"SRX\x01"`).
pub const FRAME_MAGIC: [u8; 4] = [b'S', b'R', b'X', 0x01];

/// Threshold above which payloads move to an `SCM_RIGHTS` ring.
pub const INLINE_PAYLOAD_CAP: usize = 64 * 1024;

/// Hard cap for any unauthenticated handshake frame.
pub const MAX_HANDSHAKE_FRAME_BYTES: usize = 4 * 1024;

/// Absolute cap for any single authenticated framed control message.
pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

/// Hard envelope ceiling for E2E-encrypted mobile push boxes.
pub const MAX_PUSH_BOX_BYTES: usize = 2_600;

/// Socket plane selector.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum SocketPlane {
    Client = 1,
    Worker = 2,
    Admin = 3,
}

impl SocketPlane {
    /// Decodes a raw wire plane byte.
    pub const fn from_wire(raw: u8) -> Option<Self> {
        match raw {
            1 => Some(Self::Client),
            2 => Some(Self::Worker),
            3 => Some(Self::Admin),
            _ => None,
        }
    }
}

/// Wire protocol version tuple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtoVersion {
    pub major: u16,
    pub minor: u16,
}

impl ProtoVersion {
    /// Returns the current workspace wire version.
    pub const CURRENT: Self = Self {
        major: PROTO_MAJOR,
        minor: PROTO_MINOR,
    };

    /// Negotiates a local worker or CLI session using the `N-1` minor skew rule.
    pub fn negotiate_local_n1(self, peer_min: Self, peer_max: Self) -> Result<Self, ProtoError> {
        Self::negotiate_with_skew(self, peer_min, peer_max, 1)
    }

    /// Negotiates a remote App Store or MDM surface using the `N-4` minor skew rule.
    pub fn negotiate_compat_n4(self, peer_min: Self, peer_max: Self) -> Result<Self, ProtoError> {
        Self::negotiate_with_skew(self, peer_min, peer_max, 4)
    }

    fn negotiate_with_skew(
        local: Self,
        peer_min: Self,
        peer_max: Self,
        max_minor_skew: u16,
    ) -> Result<Self, ProtoError> {
        if peer_min > peer_max || peer_min.major != local.major || peer_max.major != local.major {
            return Err(ProtoError::VersionMismatch {
                peer: peer_max,
                local,
            });
        }
        let lower_bound = local.minor.saturating_sub(max_minor_skew);
        let upper_bound = local.minor.saturating_add(max_minor_skew);
        let high = peer_max.minor.min(upper_bound);
        let low = peer_min.minor.max(lower_bound);
        if low > high || high > local.minor.saturating_add(max_minor_skew) {
            return Err(ProtoError::VersionMismatch {
                peer: peer_max,
                local,
            });
        }
        let chosen_minor = high.min(local.minor);
        if chosen_minor < peer_min.minor {
            return Err(ProtoError::VersionMismatch {
                peer: peer_min,
                local,
            });
        }
        Ok(Self {
            major: local.major,
            minor: chosen_minor,
        })
    }
}

/// Canonical wire, handshake, and IPC errors.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProtoError {
    #[error("invalid frame magic")]
    InvalidMagic,
    #[error("unsupported frame header version: {0}")]
    UnsupportedHeaderVersion(u8),
    #[error("invalid socket plane byte: {0}")]
    InvalidPlane(u8),
    #[error("reserved frame flag bits set: {0:#06x}")]
    ReservedFlagsSet(u16),
    #[error("header checksum mismatch")]
    HeaderChecksumMismatch,
    #[error("payload checksum mismatch")]
    PayloadChecksumMismatch,
    #[error("frame payload length {len} exceeds cap {cap}")]
    FrameTooLarge { len: usize, cap: usize },
    #[error("inline payload length {len} requires SHM_REF above {cap}")]
    InlineCapExceeded { len: usize, cap: usize },
    #[error("truncated frame: need {needed} bytes, have {available}")]
    TruncatedFrame { needed: usize, available: usize },
    #[error("protocol version mismatch: peer {peer:?}, local {local:?}")]
    VersionMismatch {
        peer: ProtoVersion,
        local: ProtoVersion,
    },
    #[error("peer authentication failed: {reason}")]
    PeerAuthFailed { reason: &'static str },
    #[error("capability token invalid or expired")]
    InvalidToken,
    #[error("token plane mismatch: expected {expected:?}, got {actual:?}")]
    PlaneMismatch {
        expected: SocketPlane,
        actual: SocketPlane,
    },
    #[error("fd count {count} exceeds limit {limit}")]
    TooManyFds { count: usize, limit: usize },
    #[error("postcard codec failure: {0}")]
    Codec(String),
    #[error("idempotency key conflict for request digest")]
    IdempotencyConflict,
    #[error("unknown field rejected by strict schema")]
    UnknownField,
    #[error("unsupported required extension tag: {0}")]
    UnsupportedExtension(u16),
    #[error("stream or ring would block due to back-pressure")]
    WouldBlock,
    #[error("non-canonical OID padding bytes rejected")]
    NonCanonicalOid,
    #[error("sequence violation: expected {expected}, got {actual}")]
    SequenceViolation { expected: u64, actual: u64 },
    #[error("PQC envelope downgrade rejected: pinned min v{pinned_min}, offered v{offered}")]
    EnvelopeDowngradeRejected { pinned_min: u16, offered: u16 },
    #[error("io failure: {0}")]
    Io(String),
}

bitflags! {
    /// Capability negotiation bitfield carried in `ClientHello` and `ServerHello`.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
    pub struct CapFlags: u64 {
        const EXT_TLV_V1            = 1 << 0;
        const SHM_VIEWPORT_V1       = 1 << 1;
        const THREAD_RAIL_V1        = 1 << 2;
        const PROVENANCE_V1         = 1 << 3;
        const MULTIBUFFER_DIFF_V1   = 1 << 4;
        const MCP_APPS_HOST_V1      = 1 << 5;
        const DRIVE_CONTROL_V1      = 1 << 6;
        const COLLAB_PRESENCE_V1    = 1 << 7;
        const VOICE_DRAFT_V1        = 1 << 8;
        const MOBILE_APPROVAL_V1    = 1 << 9;
        const STYLUS_MARKUP_V1      = 1 << 10;
        const WEB_SHARE_READONLY_V1 = 1 << 11;
        const TV_WALLBOARD_V1       = 1 << 12;
        const PIN_ORDER_V1          = 1 << 13;
        const WEB_TRANSPORT_V1      = 1 << 14;
        const PLAN_V1               = 1 << 15;
        const SWARM_V1              = 1 << 16;
        const PQC_ENVELOPE_V2       = 1 << 17;
        const PLUGIN_V1             = 1 << 18;
        const BLOB_SWARM_V1         = 1 << 19;
        const MARKET_V1             = 1 << 20;
        const AIRGAP_BUNDLE_V1      = 1 << 21;
        const PROXIMITY_V1          = 1 << 22;
        const MORPH_FIDELITY_V1     = 1 << 23;
        const COMPUTE_MESH_V1       = 1 << 24;
        const PIPELINE_INFER_V1     = 1 << 25;
        const IDENTITY_V1           = 1 << 26;
        const PTC_V1                = 1 << 27;
        const QUOTA_POOL_V1         = 1 << 28;
        const SHELL_DRAWER_V1       = 1 << 29;
        const OPENCODE_SYNC_V1      = 1 << 30;
        const COLLAB_LIVE_V1        = 1 << 31;
        const OUTLINER_GRAPH_V1     = 1 << 32;
        const PTC_V2                = 1 << 33;
        const INLINE_EDIT_V1        = 1 << 34;
        const MORPH_FIDELITY_V2     = 1 << 35;
        const OUTLINER_V4_EXT       = 1 << 36;
    }
}

/// Non-critical extension TLV tag carrying 24 raw bytes (`TraceId(16)` then `SpanId(8)`).
pub const EXT_TAG_TRACE_CTX: u16 = 0x0001;

/// Non-critical extension TLV tag carrying 8 raw little-endian bytes (`u64` request correlation ID).
pub const EXT_TAG_REQ_ID: u16 = 0x0002;

/// Non-critical extension TLV tag identifying an offline `.srx-depot/` bundle session (`ADR-0017`).
pub const EXT_TAG_OFFLINE_DEPOT_ID: u16 = 0x0003;

/// Non-critical extension TLV tag identifying an orthogonal BLE 5 proximity session (`ADR-0018`).
pub const EXT_TAG_PROXIMITY_SESSION: u16 = 0x0004;

/// Non-critical extension TLV tag identifying a compute-mesh job context (`design/mesh.md`).
pub const EXT_TAG_MESH_JOB_CTX: u16 = 0x0005;

/// Non-critical extension TLV tag carrying 40 raw bytes (`srx_id[32]` then `vault_epoch: u64` LE).
pub const EXT_TAG_IDENTITY_CTX: u16 = 0x0006;

/// Typed exit code emitted when a job or turn ends in `AvailabilityHold` (`specs/compute.md`).
pub const HOLD_EXIT_CODE: i32 = 75;

/// Maximum grammar constraint payload size in bytes (`4 KiB`).
pub const MAX_GRAMMAR_BYTES: usize = 4096;

/// Maximum raw UTF-8 prompt payload size accepted on local worker IPC (`4 MiB`).
pub const MAX_WORKER_PROMPT_BYTES: usize = 4 * 1024 * 1024;

/// Partitioned `RpcEnvelope::kind` constants (`0x0000..=0x0FFF`).
pub mod rpc_kind {
    pub const CMD_OPEN_VIEWPORT_SHM: u16 = 0x000A;
    pub const CMD_REBIND_VIEWPORT_SHM: u16 = 0x000B;
    pub const CMD_ADOPT_HANDOVER: u16 = 0x000C;
    // Note: `daemon_rpc.rs` reserves `0x0010..=0x005F` for core daemon, worktree, orchestration, PTY, and pairing RPCs.
    // Note: `daemon_rpc.rs` reserves `0x0060..=0x006F` for schedule, browser, usage, customization, and session-fork RPCs.
    // Note: `daemon_rpc.rs` reserves `0x0070..=0x007F` for subagent, `/learn`, audit export, and diag bundle RPCs.
    // Note: `daemon_rpc.rs` reserves `0x0080..=0x009F` for OpenCode chat, session, inbox, revert, pin-sync, diff-comment, signed-approval, push, voice, auth-ref, and remote-machine RPCs.
    // Note: `daemon_rpc.rs` reserves `0x00A0..=0x00AF` for T3-parity Thread Hub, prompt queue, handoff, and turn checkpoint RPCs.
    // Note: `daemon_rpc.rs` reserves `0x00B0..=0x00B2` for stateless editor open broker and protected-save audit RPCs.
    // Note: `daemon_rpc.rs` reserves `0x00B3..=0x00B6` for OrgMdm quorum overlay, freeze, and rotation RPCs.
    // Note: `daemon_rpc.rs` reserves `0x00B8..=0x00BF` for Zed Delta provenance RPCs (`0x00B7` free).
    // Note: `daemon_rpc.rs` reserves `0x00C0..=0x00C1` for IDE state and passive VS Code import preview.
    // Note: `daemon_rpc.rs` reserves `0x00C2..=0x00CD` for Wave 3 shell drawer, file, diff, media, task, and webview RPCs (`0x00B7` free).
    // Note: `daemon_rpc.rs` reserves `0x00CE..=0x00CF` for OpenCode push subscription and P-256 device-approval checks.
    // Note: `daemon_rpc.rs` reserves `0x00D0..=0x00D4` for live collaboration worker RPCs (`CapFlags::COLLAB_LIVE_V1 = 1 << 31`).
    // Note: `daemon_rpc.rs` reserves `0x00D5..=0x00D7` for Cedar-gated inline edit RPCs (`CapFlags::INLINE_EDIT_V1 = 1 << 34`).
    pub const CMD_EDITOR_OPEN: u16 = crate::daemon_rpc::CMD_EDITOR_OPEN;
    pub const CMD_EDITOR_WAIT_EVENT: u16 = crate::daemon_rpc::CMD_EDITOR_WAIT_EVENT;
    pub const CMD_EDITOR_AUDIT_SAVE: u16 = crate::daemon_rpc::CMD_EDITOR_AUDIT_SAVE;
    pub const CMD_ORG_MDM_RELOAD: u16 = crate::daemon_rpc::CMD_ORG_MDM_RELOAD;
    pub const CMD_ORG_FREEZE: u16 = crate::daemon_rpc::CMD_ORG_FREEZE;
    pub const CMD_ORG_FREEZE_CLEAR: u16 = crate::daemon_rpc::CMD_ORG_FREEZE_CLEAR;
    pub const CMD_ORG_QUORUM_ROTATE: u16 = crate::daemon_rpc::CMD_ORG_QUORUM_ROTATE;
    pub const CMD_IDE_STATE: u16 = crate::daemon_rpc::CMD_IDE_STATE;
    pub const CMD_IDE_IMPORT_VSCODE: u16 = crate::daemon_rpc::CMD_IDE_IMPORT_VSCODE;
    pub const CMD_WORKSPACE_FILE_LIST: u16 = crate::daemon_rpc::CMD_WORKSPACE_FILE_LIST;
    pub const CMD_WORKSPACE_FILE_READ: u16 = crate::daemon_rpc::CMD_WORKSPACE_FILE_READ;
    pub const CMD_WORKTREE_DIFF_SUMMARY: u16 = crate::daemon_rpc::CMD_WORKTREE_DIFF_SUMMARY;
    pub const CMD_WORKTREE_DIFF_FILE: u16 = crate::daemon_rpc::CMD_WORKTREE_DIFF_FILE;
    pub const CMD_BROWSER_RESIZE: u16 = crate::daemon_rpc::CMD_BROWSER_RESIZE;
    pub const CMD_BROWSER_INPUT: u16 = crate::daemon_rpc::CMD_BROWSER_INPUT;
    pub const CMD_BROWSER_HISTORY: u16 = crate::daemon_rpc::CMD_BROWSER_HISTORY;
    pub const CMD_BROWSER_CLOSE: u16 = crate::daemon_rpc::CMD_BROWSER_CLOSE;
    pub const CMD_MEDIA_STAT_RANGE: u16 = crate::daemon_rpc::CMD_MEDIA_STAT_RANGE;
    pub const CMD_BG_TASKS_SUMMARY: u16 = crate::daemon_rpc::CMD_BG_TASKS_SUMMARY;
    pub const CMD_WEBVIEW_HEALTH: u16 = crate::daemon_rpc::CMD_WEBVIEW_HEALTH;
    pub const CMD_WEBVIEW_RESTART: u16 = crate::daemon_rpc::CMD_WEBVIEW_RESTART;
    pub const CMD_COLLAB_JOIN: u16 = crate::daemon_rpc::CMD_COLLAB_JOIN;
    pub const CMD_COLLAB_LEAVE: u16 = crate::daemon_rpc::CMD_COLLAB_LEAVE;
    pub const CMD_COLLAB_FOLLOW: u16 = crate::daemon_rpc::CMD_COLLAB_FOLLOW;
    pub const CMD_COLLAB_VOICE_STATE: u16 = crate::daemon_rpc::CMD_COLLAB_VOICE_STATE;
    pub const CMD_COLLAB_PEER_CURSORS: u16 = crate::daemon_rpc::CMD_COLLAB_PEER_CURSORS;
    pub const CMD_INLINE_EDIT_START: u16 = crate::daemon_rpc::CMD_INLINE_EDIT_START;
    pub const CMD_INLINE_EDIT_CHUNK: u16 = crate::daemon_rpc::CMD_INLINE_EDIT_CHUNK;
    pub const CMD_INLINE_EDIT_CANCEL: u16 = crate::daemon_rpc::CMD_INLINE_EDIT_CANCEL;

    pub const PROJECT_ACTIVITY_START: u16 = 0x0110;
    pub const PROJECT_ACTIVITY_END: u16 = 0x0113;
    pub const TAB_REF_RESOLVE: u16 = 0x0120;
    pub const PLAN_LIST: u16 = 0x0130;
    pub const PLAN_GET: u16 = 0x0131;
    pub const PLAN_MUTATE: u16 = 0x0132;
    pub const PLAN_PROPOSE: u16 = 0x0133;
    pub const PLAN_DISPATCH: u16 = 0x0134;
    pub const PLAN_SYNC: u16 = 0x0135;
    pub const PLAN_DELTA: u16 = 0x0136;
    pub const PLAN_PROPOSE_APPLY: u16 = 0x0137;
    pub const SWARM_WORK_DISPATCH: u16 = 0x0138;
    pub const SWARM_LOOP_START: u16 = 0x0139;
    pub const SWARM_EVENT_SUBSCRIBE: u16 = 0x013A;
    pub const SWARM_EVENT_PUSH: u16 = 0x013B;

    pub const POLICY_RANGE_START: u16 = 0x0200;
    pub const PREVIEW_PROXY_START: u16 = 0x0210;
    pub const PREVIEW_PROXY_END: u16 = 0x0217;

    pub const AGENT_RANGE_START: u16 = 0x0300;
    // Local-first inference, resource leases, and worker supervision (`0x0310..=0x0328`).
    pub const CMD_LEASE_REQUEST: u16 = 0x0310;
    pub const CMD_LEASE_RELEASE: u16 = 0x0311;
    pub const CMD_LEASE_STATUS: u16 = 0x0312;
    pub const CMD_PRESSURE_UPDATE: u16 = 0x0313;
    pub const CMD_LLM_POOL_SYNC: u16 = 0x0314;
    pub const CMD_AUDIT_ENVELOPE: u16 = 0x0315;
    pub const CMD_BUILD_STATE: u16 = 0x0316;
    pub const CMD_LLM_INFER: u16 = 0x0317;
    pub const CMD_LLM_STATUS: u16 = 0x0318;
    pub const CMD_LLM_ROUTE_EXPLAIN: u16 = 0x0319;
    pub const CMD_LLM_MODEL_IMPORT: u16 = 0x031A;
    pub const CMD_LLM_RESET_QUARANTINE: u16 = 0x031B;
    pub const CMD_LLM_ROLLBACK: u16 = 0x031C;
    pub const CMD_LLM_DOCTOR_LOCAL: u16 = 0x031D;
    pub const CMD_LLM_REGISTER: u16 = 0x031E;
    // Phase 2 worker pipe commands (`srxd::sup` <-> `srx-llm-local`).
    pub const CMD_WORKER_INFER: u16 = 0x031F;
    pub const CMD_WORKER_CANCEL: u16 = 0x0320;
    pub const CMD_WORKER_LEASE_REVOKE: u16 = 0x0321;
    pub const CMD_WORKER_HEADROOM: u16 = 0x0322;
    pub const CMD_WORKER_LOAD: u16 = 0x0323;
    // `srxd` supervision commands (`SocketPlane::Worker` only) and stream cancel.
    pub const CMD_SUP_SPAWN_LLAMA: u16 = 0x0324;
    pub const CMD_SUP_STOP_WORKER: u16 = 0x0325;
    pub const CMD_SUP_VERIFY_PORT: u16 = 0x0326;
    pub const CMD_SUP_SPAWN_LOCAL: u16 = 0x0327;
    pub const CMD_LLM_CANCEL: u16 = 0x0328;
    // UI adaptive fidelity pressure push and Phase-B effects yield (`0x0329..=0x032B`).
    pub const CMD_UI_PRESSURE_SUBSCRIBE: u16 = 0x0329;
    pub const CMD_UI_PRESSURE_PUSH: u16 = 0x032A;
    pub const CMD_UI_EFFECTS_YIELD: u16 = 0x032B;
    // Quota tracking and multi-account pool RPCs (`CapFlags::QUOTA_POOL_V1`, `0x032C..=0x032F`).
    pub const CMD_QUOTA_SUMMARY: u16 = 0x032C;
    pub const CMD_POOL_STATUS: u16 = 0x032D;
    pub const CMD_POOL_ACTION: u16 = 0x032E;
    pub const CMD_LLM_POOL_HYDRATE: u16 = 0x032F;
    // Programmatic Tool Calling (`Code Mode`, `FF-039`, `0x0330..=0x0339`).
    pub const CMD_PTC_RUN: u16 = crate::ptc::CMD_PTC_RUN;
    pub const CMD_PTC_RESUME: u16 = crate::ptc::CMD_PTC_RESUME;
    pub const CMD_PTC_CANCEL: u16 = crate::ptc::CMD_PTC_CANCEL;
    pub const CMD_PTC_STATUS: u16 = crate::ptc::CMD_PTC_STATUS;
    pub const CMD_PTC_WORKER_START: u16 = crate::ptc::CMD_PTC_WORKER_START;
    pub const CMD_PTC_WORKER_BATCH_REQ: u16 = crate::ptc::CMD_PTC_WORKER_BATCH_REQ;
    pub const CMD_PTC_WORKER_BATCH_REP: u16 = crate::ptc::CMD_PTC_WORKER_BATCH_REP;
    pub const CMD_PTC_WORKER_DONE: u16 = crate::ptc::CMD_PTC_WORKER_DONE;
    pub const CMD_PTC_WORKER_CANCEL: u16 = crate::ptc::CMD_PTC_WORKER_CANCEL;
    pub const CMD_MCP_SEARCH: u16 = crate::ptc::CMD_MCP_SEARCH;
    pub const CMD_MCP_STATUS: u16 = crate::daemon_rpc::CMD_MCP_STATUS;
    pub const CMD_MCP_PROBE: u16 = crate::daemon_rpc::CMD_MCP_PROBE;
    pub const CMD_MCP_GRANT: u16 = crate::daemon_rpc::CMD_MCP_GRANT;
    pub const CMD_MCP_REVOKE: u16 = crate::daemon_rpc::CMD_MCP_REVOKE;
    pub const CMD_MCP_GRANTS_LIST: u16 = crate::daemon_rpc::CMD_MCP_GRANTS_LIST;
    pub const CMD_MCP_CALL: u16 = crate::daemon_rpc::CMD_MCP_CALL;
    pub const PROVENANCE_START: u16 = 0x0410;
    pub const VCS_TIMELINE_START: u16 = 0x0412;
    pub const VCS_STACK_START: u16 = 0x0420;
    pub const REFINERY_START: u16 = 0x0430;
    pub const DIFF_START: u16 = 0x0501;
    pub const THREAD_START: u16 = 0x0601;
    pub const PTY_START: u16 = 0x0701;
    pub const INDEX_RANGE_START: u16 = 0x0800;
    pub const CMD_INDEX_STATUS: u16 = crate::daemon_rpc::CMD_INDEX_STATUS;
    // Outliner Core and lazy `srx-index serve` graph RPCs (`CapFlags::OUTLINER_GRAPH_V1`, `0x0810..=0x0817`; `CapFlags::OUTLINER_V4_EXT`, `0x0818..=0x081F`; `0x0820..=0x082F` reserved).
    pub const CMD_GRAPH_STATUS: u16 = crate::daemon_rpc::CMD_GRAPH_STATUS;
    pub const CMD_GRAPH_REINDEX_PATH: u16 = crate::daemon_rpc::CMD_GRAPH_REINDEX_PATH;
    pub const CMD_GRAPH_PAGE_LIST: u16 = crate::daemon_rpc::CMD_GRAPH_PAGE_LIST;
    pub const CMD_GRAPH_BACKLINKS: u16 = crate::daemon_rpc::CMD_GRAPH_BACKLINKS;
    pub const CMD_GRAPH_RESOLVE_REF: u16 = crate::daemon_rpc::CMD_GRAPH_RESOLVE_REF;
    pub const CMD_GRAPH_QUERY: u16 = crate::daemon_rpc::CMD_GRAPH_QUERY;
    pub const CMD_GRAPH_NEIGHBORS: u16 = crate::daemon_rpc::CMD_GRAPH_NEIGHBORS;
    pub const CMD_OUTLINER_PATCH_FILE: u16 = crate::daemon_rpc::CMD_OUTLINER_PATCH_FILE;
    pub const CMD_GRAPH_DATALOG_QUERY: u16 = crate::daemon_rpc::CMD_GRAPH_DATALOG_QUERY;
    pub const CMD_SRS_DUE_LIST: u16 = crate::daemon_rpc::CMD_SRS_DUE_LIST;
    pub const CMD_SRS_RECORD_REVIEW: u16 = crate::daemon_rpc::CMD_SRS_RECORD_REVIEW;
    pub const CMD_GRAPH_FORCE_LAYOUT: u16 = crate::daemon_rpc::CMD_GRAPH_FORCE_LAYOUT;
    pub const CMD_WHITEBOARD_LOAD: u16 = crate::daemon_rpc::CMD_WHITEBOARD_LOAD;
    pub const CMD_WHITEBOARD_PATCH: u16 = crate::daemon_rpc::CMD_WHITEBOARD_PATCH;
    pub const CMD_PDF_ANNOTATION_LIST: u16 = crate::daemon_rpc::CMD_PDF_ANNOTATION_LIST;
    pub const CMD_PDF_ANNOTATION_UPSERT: u16 = crate::daemon_rpc::CMD_PDF_ANNOTATION_UPSERT;
    pub const VERIFY_RANGE_START: u16 = 0x0900;
    pub const CMD_VERIFY_SELF_TEST: u16 = crate::daemon_rpc::CMD_VERIFY_SELF_TEST;
    pub const CMD_VERIFY_STATUS: u16 = crate::daemon_rpc::CMD_VERIFY_STATUS;
    pub const COLLAB_START: u16 = 0x0A01;
    // Zero-RF air-gap offline bundle operations (`ADR-0017`, `0x0A02..=0x0A08`).
    pub const CMD_BUNDLE_EXPORT: u16 = 0x0A02;
    pub const CMD_BUNDLE_IMPORT: u16 = 0x0A03;
    pub const CMD_BUNDLE_INSPECT: u16 = 0x0A04;
    pub const CMD_BUNDLE_PROMOTE: u16 = 0x0A05;
    pub const CMD_BUNDLE_DISCARD: u16 = 0x0A06;
    pub const CMD_DEPOT_SYNC: u16 = 0x0A07;
    pub const CMD_DOCTOR_AIRGAP: u16 = 0x0A08;
    // Orthogonal BLE 5 proximity mesh operations (`ADR-0018`, `0x0A09..=0x0A0E`).
    pub const CMD_PROXIMITY_ENABLE: u16 = 0x0A09;
    pub const CMD_PROXIMITY_DISABLE: u16 = 0x0A0A;
    pub const CMD_PROXIMITY_STATUS: u16 = 0x0A0B;
    pub const CMD_PROXIMITY_ENQUEUE: u16 = 0x0A0C;
    pub const CMD_PROXIMITY_PAIR: u16 = 0x0A0D;
    pub const CMD_PROXIMITY_WORKER_SYNC: u16 = 0x0A0E;
    // Content-verified blob and torrent distribution (`ADR-0016`, `0x0A10..=0x0A1A`).
    pub const CMD_BLOB_IMPORT: u16 = 0x0A10;
    pub const CMD_BLOB_EXPORT: u16 = 0x0A11;
    pub const CMD_BLOB_FETCH: u16 = 0x0A12;
    pub const CMD_BLOB_SEED: u16 = 0x0A13;
    pub const CMD_BLOB_STATUS: u16 = 0x0A14;
    pub const CMD_BLOB_STOP: u16 = 0x0A15;
    pub const CMD_BLOB_EXPLAIN: u16 = 0x0A16;
    pub const CMD_BLOB_WORKER_FETCH: u16 = 0x0A17;
    pub const CMD_BLOB_WORKER_SEED: u16 = 0x0A18;
    pub const CMD_BLOB_WORKER_PROGRESS: u16 = 0x0A19;
    pub const CMD_BLOB_WORKER_SOFT_UNLOAD: u16 = 0x0A1A;
    pub const VOICE_START: u16 = 0x0A20;
    // Decentralized compute and inference mesh (`design/mesh.md`, `0x0B00..=0x0B0F`).
    pub const CMD_MESH_ENABLE: u16 = 0x0B00;
    pub const CMD_MESH_DISABLE: u16 = 0x0B01;
    pub const CMD_MESH_STATUS: u16 = 0x0B02;
    pub const CMD_MESH_PAUSE: u16 = 0x0B03;
    pub const CMD_MESH_EVICT: u16 = 0x0B04;
    pub const CMD_MESH_EXPLAIN: u16 = 0x0B05;
    pub const CMD_MESH_DIAG: u16 = 0x0B06;
    pub const CMD_MESH_PROBE_PEERS: u16 = 0x0B07;
    pub const CMD_MESH_TRY_RESERVE: u16 = 0x0B08;
    pub const CMD_MESH_CANCEL_LEASE: u16 = 0x0B09;
    pub const CMD_MESH_SUBMIT_JOB: u16 = 0x0B0A;
    pub const CMD_MESH_STREAM_INFER: u16 = 0x0B0B;
    pub const CMD_MESH_VERIFY_STAGED_BLOB: u16 = 0x0B0C;
    pub const CMD_MESH_LIST_PEERS: u16 = 0x0B0D;
    pub const CMD_MESH_UPDATE_PEER_TRUST: u16 = 0x0B0E;
    pub const CMD_MESH_HEARTBEAT: u16 = 0x0B0F;
    pub const DREAM_START: u16 = 0x0BE0;
    pub const DESIGN_RANGE_START: u16 = 0x0C00;
    pub const PAIR_START: u16 = 0x0D01;
    pub const APPROVAL_START: u16 = 0x0D10;
    pub const HANDOFF_START: u16 = 0x0D20;
    pub const STYLUS_START: u16 = 0x0D30;
    pub const WEB_SHARE_START: u16 = 0x0D40;
    pub const TV_START: u16 = 0x0D50;
    pub const PUSH_START: u16 = 0x0D60;
    pub const CMD_RELAY_STATUS: u16 = crate::daemon_rpc::CMD_RELAY_STATUS;
    pub const CMD_RELAY_PROBE: u16 = crate::daemon_rpc::CMD_RELAY_PROBE;
    pub const DRIVE_RANGE_START: u16 = 0x0E00;
    pub const DRIVE_RANGE_END: u16 = 0x0EFF;
    // Unified plugin ecosystem (`ADR-0015`, `FF-169`, `0x0F00..=0x0FFF`).
    pub const PLUGIN_RANGE_START: u16 = 0x0F00;
    pub const PLUGIN_LIST: u16 = 0x0F01;
    pub const PLUGIN_INSTALL: u16 = 0x0F02;
    pub const PLUGIN_ENABLE: u16 = 0x0F03;
    pub const PLUGIN_DISABLE: u16 = 0x0F04;
    pub const PLUGIN_REMOVE: u16 = 0x0F05;
    pub const PLUGIN_APPROVE: u16 = 0x0F06;
    pub const PLUGIN_REVOKE: u16 = 0x0F07;
    pub const PLUGIN_EXPLAIN: u16 = 0x0F08;
    pub const PLUGIN_STATE_PUSH: u16 = 0x0F09;
    pub const PLUGIN_UI_SLOT_PATCH: u16 = 0x0F0A;
    pub const PLUGIN_UI_SLOT_LIST: u16 = 0x0F0B;
    pub const PLUGIN_CRL_GOSSIP_INGEST: u16 = 0x0F0C;
    pub const PLUGIN_UI_SLOT_ACTION: u16 = 0x0F0D;
    // Federated marketplace catalog RPCs (`FF-173`, subrange `0x0F80..=0x0F9F`).
    pub const MARKET_RANGE_START: u16 = 0x0F80;
    pub const MARKET_SEARCH: u16 = 0x0F81;
    pub const MARKET_SHARD_LIST: u16 = 0x0F82;
    pub const MARKET_RANGE_END: u16 = 0x0F9F;
    pub const PLUGIN_RANGE_END: u16 = 0x0FFF;
}
