#![deny(rust_2018_idioms)]

//! Phone, tablet, and TV companion core that exports the frozen 8-symbol C-ABI (`srx-mobile`).

pub mod companion;
pub mod ffi;
pub mod frames;
pub mod security;
pub mod types;
pub mod x25519;

pub use companion::{
    ANTIGRAVITY_MOBILE_WORKFLOWS, AntigravityMobileSettings, MAX_DRAFT_BODY_BYTES, MAX_DRAFT_KEYS,
    MAX_ENCRYPTED_DRAFT_STORE_BYTES, MAX_MOBILE_DELTA_COMMENTS, MAX_MOBILE_DELTA_OPS,
    MAX_MOBILE_DELTA_WORKTREES, MAX_MOBILE_DIFF_LINES_PER_SECTION, MAX_MOBILE_DIFF_SECTIONS,
    MAX_MOBILE_IDE_LABEL_BYTES, MAX_MOBILE_IDE_SUMMARY_BYTES, MAX_MOBILE_MARKET_QUERY_BYTES,
    MAX_MOBILE_MARKET_ROWS, MAX_MOBILE_MESH_PEERS, MAX_MOBILE_PLAN_STEPS, MAX_MOBILE_PLUGIN_SLOTS,
    MAX_MOBILE_PLUGINS, MAX_MOBILE_SLOT_LINES, MAX_MOBILE_THREADS, MAX_PINNED_SESSIONS,
    MAX_PREDICTIVE_CONFIRMED_BYTES, MAX_PREDICTIVE_SPECULATIVE_BYTES, MAX_SEEN_PUSH_BOXES,
    MAX_SSE_BUFFER_BYTES, MAX_SSE_LINE_BYTES, MAX_STYLUS_DOC_REF_BYTES,
    MAX_STYLUS_POINTS_PER_STROKE, MAX_STYLUS_STROKES, MAX_TERMINAL_GRID_ROW_BYTES,
    MAX_TERMINAL_GRID_ROWS, MAX_TOTAL_DRAFT_BYTES, MOBILE_DTN_MAX_ITEM_BYTES, MOBILE_DTN_MAX_ITEMS,
    MOBILE_DTN_MAX_TOTAL_BYTES, MobileAmbientUsageState, MobileAppearanceState,
    MobileAskQuestionCard, MobileBrowserGuard, MobileCustomizationCard, MobileDeltaComment,
    MobileDeltaHubState, MobileDeltaOp, MobileDeltaWorktree, MobileDiffSection,
    MobileDiffTriageState, MobileDtnSpoolItem, MobileDtnSpoolQueue, MobileEvalGateState,
    MobileIdeSummary, MobileLearnDraftCard, MobileMarketplaceCatalog, MobileMorphState,
    MobilePlanChecklistState, MobilePlanStep, MobilePluginState, MobilePostureState,
    MobilePtcTraceState, MobileScheduleCard, MobileSettingsProfile, MobileSubagentCard,
    MobileThreadHubState, MobileThreadSummary, OfflineDraft, OfflineDraftQueue, ParsedSseFrame,
    PinOrderState, PredictiveTerminalState, PushBoxDecryptor, SseV2ChunkParser, StylusQueue,
    TvFocusController, sanitize_terminal_grid_rows, strip_osc52_and_sanitize,
};
pub use ffi::{
    MAX_MOBILE_SESSIONS, SRX_MOBILE_ERR_DECODE, SRX_MOBILE_ERR_INTERNAL,
    SRX_MOBILE_ERR_INVALID_ARG, SRX_MOBILE_ERR_INVALID_HANDLE, SRX_MOBILE_ERR_PANIC, SRX_MOBILE_OK,
    srx_abi_version, srx_mobile_create, srx_mobile_destroy, srx_mobile_free_buf,
    srx_mobile_last_error, srx_mobile_lifecycle, srx_mobile_poll_event, srx_mobile_send_frame,
    verify_dual_lane_approval_retention,
};
pub use frames::{
    EDITOR_ERR_CAPACITY, EDITOR_ERR_INVALID_ARG, EDITOR_ERR_REV_MISMATCH,
    EDITOR_ERR_SECRET_BLOCKED, EDITOR_ERR_UNKNOWN_DOC, EditorFrameRequest, EditorFrameResponse,
    EditorViewportDiff, MAX_EDITOR_FRAME_DOC_ID_BYTES, MAX_EDITOR_FRAME_MACRO_NAME_BYTES,
    MAX_EDITOR_FRAME_OP_BYTES, MAX_EDITOR_FRAME_PATH_BYTES, MAX_EDITOR_FRAME_QUERY_BYTES,
    MAX_EDITOR_OPEN_DOCS, MAX_EDITOR_VIEWPORT_LINES, MobileEditorFrameState,
};
pub use security::{
    ApprovalVerifier, EXT_TLV_MUST_UNDERSTAND, ExtTlvEntry, MAX_APPROVAL_TTL_NS,
    MAX_EXT_TLV_ENTRIES, MAX_PAIRING_TTL_NS, MAX_SESSION_GRANT_TTL_SECS, MAX_TRACKED_NONCES,
    PairingGuard, approval_receipt_digest, biometric_assertion_digest, decode_ext_tlv,
    encode_ext_tlv, pairing_ticket_signing_bytes, plugin_approval_action_digest,
};
pub use srx_kit::{
    AirgapSurfaceView, EvalCaseSummary, EvalGateStatus, EvalGateView, MeshBannerState,
    MeshPeerBadge, MeshUiIntent, ProximitySurfaceView,
};
pub use srx_proto::{MAX_PUSH_BOX_TTL_NS, clear_event_signing_bytes_v2};
pub use types::{
    ApprovalCard, ApprovalDecision, ApprovalReceipt, BiometricAssertion, DpadDirection,
    EncryptedPushBox, HardwareSig, LifecyclePhase, MAX_MOBILE_SYNC_BATCH_BYTES,
    MAX_PLUGIN_PUSH_PAYLOAD_BYTES, MAX_PUSH_BOX_BYTES, MobileAccountPoolRow, MobileAppearanceDto,
    MobileApprovalCard, MobileBgTaskEntry, MobileBgTasksSummary, MobileError, MobileEvent,
    MobileMarketplacePage, MobileMarketplaceRow, MobileMediaMeta, MobilePluginSlotView,
    MobilePluginSnapshot, MobileQuotaPoolSnapshot, MobileQuotaWindowDto, MobileRequest,
    MobileResponse, MobileSyncBatchItem, MobileSyncBatchPage, MobileThemeEntry, MobileWorkerHealth,
    PairingTicket, PeerRole, PluginApprovalBuckets, PluginApprovalPrompt,
    PluginApprovalSurfacePlan, PluginApproveReq, PluginPushApprovalCard, PluginSummaryDto,
    ProtoVersion, PushEventKind, SRX_MOBILE_ABI_VERSION, StylusPoint, StylusStroke, SurfaceKind,
    TerminalGridRow, TransferManifest, TvResolution, TvSafeArea, UiSlotNode, UiSlotTree,
    decode_plugin_push_payload, encode_plugin_push_payload,
};
pub use x25519::{DeviceX25519Key, StaticX25519Key};
