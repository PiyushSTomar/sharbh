//! Normative `srx-sandbox` types and traits aligned with `specs/sandbox.md`.

use serde::{Deserialize, Serialize};
use srx_proto::{EgressTier, OwnedIpcHandle, SandboxTier, SessionId};
use std::collections::BTreeMap;
use std::time::Duration;
use thiserror::Error;

/// Accuracy of OS egress enforcement for a backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EgressEnforcement {
    Strict,
    BestEffort,
    None,
}

/// Filesystem confinement mode for a sandbox backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FsMode {
    ImmutableRootRwWorktree,
    IsolatedCopyWithDiffWriteback,
    ReadOnlyBind,
    WorktreeOnly,
}

/// Policy evaluation mode (tightening-only shadow observe).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyMode {
    Enforce,
    Observe,
}

/// Provenance class for a policy grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrantOrigin {
    OperatorSigned,
    SessionGrant,
    SuggestedDraft,
}

/// Expected spawn latency class for a sandbox backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LatencyClass {
    SubMillisecond,
    TenToHundredMs,
    MicroVmBoot,
}

/// Three-tier execution mode for native and external CLI agents.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ByoExecutionTier {
    #[default]
    NativeCedar = 0,
    ByoProxyInjected = 1,
    ByoOAuthEscrow = 2,
}

/// Egress proxy operating mode.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProxyMode {
    #[default]
    ScopedReverseProxy = 0,
    OptInLocalCaMitm = 1,
}

/// Capabilities reported by one `SandboxProvider` implementation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SandboxCapabilities {
    pub backend_id: String,
    pub tier: SandboxTier,
    pub target_os_arch: String,
    pub supports_suspend_resume: bool,
    pub egress_enforcement: EgressEnforcement,
    pub fs_mode: FsMode,
    pub max_latency_class: LatencyClass,
    pub can_enforce_airgap_alone: bool,
    pub same_uid_ptrace_isolated: bool,
}

/// Specification for one confined process launch.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SandboxSpec {
    pub session_id: SessionId,
    pub requested_tier: SandboxTier,
    pub egress_tier: EgressTier,
    pub worktree_root: String,
    pub read_only_mounts: Vec<String>,
    pub command: Vec<String>,
    pub clean_env: BTreeMap<String, String>,
    pub wall_timeout: Duration,
    pub memory_limit_bytes: u64,
    pub cpu_quota_percent: u32,
    pub max_pids: u32,
    pub local_ca_bundle_path: Option<String>,
    pub proxy_listen_addr: Option<String>,
    #[serde(default)]
    pub writable_dirs: Vec<String>,
    #[serde(default)]
    pub allow_unix_socket_dir: Option<String>,
    #[serde(default)]
    pub inherit_handles: Vec<u64>,
}

/// Opaque handle to one active confined process tree or microVM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxHandle {
    pub instance_id: String,
    pub tier_used: SandboxTier,
    pub residual_risk_note: Option<String>,
}

/// Foundation trait implemented by `SandboxTier 1` through `SandboxTier 3` backends.
pub trait SandboxProvider: Send + Sync {
    fn probe_capabilities(&self) -> SandboxCapabilities;
    fn spawn(&self, spec: &SandboxSpec) -> Result<SandboxHandle, SandboxError>;
    fn suspend(&self, handle: &SandboxHandle) -> Result<(), SandboxError>;
    fn resume(&self, handle: &SandboxHandle) -> Result<(), SandboxError>;
    fn terminate_tree(&self, handle: &SandboxHandle) -> Result<(), SandboxError>;
}

/// Pinned allowlist rule gating host credential injection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedAllowRule {
    pub scheme: String,
    pub host: String,
    pub path_prefix: String,
    pub credential_slot: String,
    pub account_handle_header: Option<String>,
    pub require_cedar_permit: bool,
    pub max_redirects: u8,
}

/// Configuration for one egress proxy session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProxyConfig {
    pub session_id: SessionId,
    pub mode: ProxyMode,
    pub egress_tier: EgressTier,
    pub allowlist: Vec<PinnedAllowRule>,
    pub deny_private_ranges: bool,
    pub max_body_bytes: u64,
}

/// Runtime descriptor for an active egress proxy session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProxySession {
    pub session_id: SessionId,
    pub listen_addr: String,
    pub ca_cert_path: Option<String>,
}

/// Isolated credential-injecting reverse proxy (plus opt-in local-CA MITM mode).
pub trait EgressProxy: Send + Sync {
    fn start_session(&self, cfg: &ProxyConfig) -> Result<ProxySession, SandboxError>;
    fn stop_session(&self, session_id: SessionId) -> Result<(), SandboxError>;
}

/// Ephemeral loopback preview route bound to one leased worktree port.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewRoute {
    pub branch_slug: String,
    pub worktree_id: String,
    pub leased_port: u16,
    pub loopback_host: String,
    pub expires_ns: i64,
}

/// Loopback-only preview proxy backed by active `worktree_ports` leases.
pub trait PreviewProxy: Send + Sync {
    fn register_route(&self, route: &PreviewRoute, now_ns: i64) -> Result<(), SandboxError>;
    fn remove_route(&self, branch_slug: &str) -> Result<(), SandboxError>;
    fn remove_worktree_routes(&self, worktree_id: &str) -> Result<u64, SandboxError>;
    fn list_routes(&self, now_ns: i64) -> Result<Vec<PreviewRoute>, SandboxError>;
}

/// Short-lived zeroized `Argon2id` helper invoked outside `srxd`.
pub trait KdfHelper: Send + Sync {
    fn derive_key(
        &self,
        passphrase_handle: OwnedIpcHandle,
        salt: &[u8; 32],
        memory_kib: u32,
        iterations: u32,
        parallelism: u32,
    ) -> Result<[u8; 32], SandboxError>;
}

/// Structured three-line remediation card emitted on sandbox or policy denial.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockExplainCard {
    pub summary: String,
    pub reason: String,
    pub remediation: String,
}

/// Structured diagnostic output emitted by `srx doctor`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoctorReport {
    pub os: String,
    pub arch: String,
    pub kernel_version: Option<String>,
    pub backend_id: String,
    pub recommended_tier: SandboxTier,
    pub egress_enforcement: EgressEnforcement,
    pub can_enforce_airgap_alone: bool,
    pub same_uid_ptrace_isolated: bool,
    pub has_kvm: bool,
    pub landlock_abi: Option<u32>,
    pub has_bwrap: bool,
    pub has_seatbelt: bool,
    pub has_apple_container: bool,
    pub windows_job_objects: bool,
    pub cedar_schema_valid: bool,
    pub kdf_min_memory_kib: u32,
    #[serde(default)]
    pub ptc_wasm_available: bool,
    #[serde(default)]
    pub ptc_self_test_ok: bool,
    #[serde(default)]
    pub ptc_jail_plan_ok: bool,
    pub notes: Vec<String>,
}

/// Error returned by `srx-sandbox` operations.
#[derive(Clone, Debug, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum SandboxError {
    #[error("platform mismatch: required {required}, actual {actual}")]
    PlatformMismatch { required: String, actual: String },
    #[error("backend {backend} cannot enforce airgap: {reason}")]
    InsufficientAirgap { backend: String, reason: String },
    #[error("policy denied sandbox action: {0}")]
    PolicyDenied(String),
    #[error("SSRF target {target_ip} blocked by rule {rule}")]
    SsrfBlocked { target_ip: String, rule: String },
    #[error("redirect blocked for location {location}")]
    RedirectBlocked { location: String },
    #[error("child client rejected session CA")]
    CaRejectedByClient,
    #[error("KDF memory cap violation: requested {requested_kib} KiB, minimum {min_kib} KiB")]
    KdfMemoryCapViolation { requested_kib: u32, min_kib: u32 },
    #[error("KDF concurrency queue is full")]
    KdfQueueFull,
    #[error("helper spawn failed: {0}")]
    HelperSpawnFailed(String),
    #[error("macOS Seatbelt sandbox-exec unavailable")]
    SeatbeltUnavailable,
    #[error("Landlock ABI {detected} is older than required {required}")]
    LandlockAbiTooOld { detected: u32, required: u32 },
    #[error("request body exceeded cap: {actual} > {limit}")]
    BodyTooLarge { actual: u64, limit: u64 },
}
