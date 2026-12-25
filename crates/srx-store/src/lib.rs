#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Single-writer SQLite WAL storage adapters for `srx-kernel.db` and `srx-audit.db`.

mod audit_db;
mod ddl;
mod identity_db;
mod kernel_db;
mod outbox;

pub use audit_db::{
    AUDIT_EXPORT_SCHEMA_VERSION, AuditExportQuery, AuditExportReport, AuditExportRow, AuditStore,
    AuditTable, AuditTableSummary, MAX_AUDIT_EXPORT_ROWS, MAX_AUDIT_EXT_JCS_BYTES,
    MAX_AUDIT_PAYLOAD_BYTES, MAX_RECENT_AUDIT_EVENTS,
};
pub use ddl::{
    AUDIT_V1_DDL, KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V1_USER_VERSION, KERNEL_V2_DDL,
    KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL, KERNEL_V2_TABLE_COUNT, KERNEL_V2_USER_VERSION,
    KERNEL_V3_DDL, KERNEL_V3_TABLE_COUNT, KERNEL_V3_USER_VERSION, KERNEL_V4_DDL,
    KERNEL_V4_TABLE_COUNT, KERNEL_V4_USER_VERSION, KERNEL_V5_DDL, KERNEL_V5_TABLE_COUNT,
    KERNEL_V5_USER_VERSION, KERNEL_V6_DDL, KERNEL_V6_TABLE_COUNT, KERNEL_V6_USER_VERSION,
    KERNEL_V7_DDL, KERNEL_V7_TABLE_COUNT, KERNEL_V7_USER_VERSION, KERNEL_V8_DDL,
    KERNEL_V8_TABLE_COUNT, KERNEL_V8_USER_VERSION, KERNEL_V9_DDL, KERNEL_V9_TABLE_COUNT,
    KERNEL_V9_USER_VERSION, KERNEL_V10_DDL, KERNEL_V10_TABLE_COUNT, KERNEL_V10_USER_VERSION,
    KERNEL_V11_DDL, KERNEL_V11_TABLE_COUNT, KERNEL_V11_USER_VERSION,
};
pub use identity_db::{
    FederatedBindingRow, IDENTITY_V1_DDL, IDENTITY_V1_USER_VERSION, IDENTITY_V2_DDL,
    IDENTITY_V2_USER_VERSION, IDENTITY_V3_DDL, IDENTITY_V3_USER_VERSION, IdentityRootRow,
    IdentityStore, VaultDekWrapRow, VaultEpochRow, VaultPurgeTombstoneRow,
    resolve_profile_state_dir, validate_profile_slug,
};
pub use kernel_db::{
    BotMemoryIndexRecord, BotTriggerRecord, CacheLedgerRecord, CloudLeaseRecord,
    ConsumedReceiptRecord, DebugHypothesisRecord, DebugProbeRecord, DiffAnnotationRow,
    FileEditIntentRecord, HYPERPLAN_CAS_PIN_TTL_NS, HubTapSyncReport,
    ImportedTranscriptManifestRecord, KernelStore, LlmAccountQuotaRow, LlmAccountRefRow,
    LlmPoolHydrationRow, LocalAutomationRecord, LocalUsageEventRecord, LocalUsageTotals,
    MIGRATION_BACKUP_HOLD_NS, OrgPolicyStateRow, PTC_CHECKPOINT_CAS_OWNER_KIND,
    PTC_PREIMAGE_CAS_OWNER_KIND, PairedDeviceRow, PlanExecLinkRecord, PluginHealthRecord,
    PluginInstalledRecord, PluginReconcileReport, PluginRepoApprovalRecord, PluginRevocationRecord,
    PluginTapRecord, PtcCheckpointRow, QuarantineImportRecord, ResourceGrantRow,
    STAGING_ORPHAN_TTL_NS, SessionInboxRow, SessionNodeRow, SessionRow, ThreadPinRow,
    UnifiedLoopRunRecord, migration_backup_path, migration_backup_path_for,
};
pub use outbox::{MAX_OUTBOX_DRAIN_BATCH, SqliteOutboxRelay};
pub use srx_kernel::{SyncQueueEnqueueOutcome, SyncQueueEntry, SyncQueueState, SyncQueueStore};
pub use srx_proto::{
    ComputeReceiptDto as ComputeReceiptRow, RouteDecisionDto as RouteDecisionEvent,
};
