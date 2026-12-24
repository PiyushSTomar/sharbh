# Normative Specification: Compute, Cluster Burst, and Telemetry

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Normative (Pre-Code Freeze)
* **Standard:** ASD-STE100 Issue 9
* **Owned Crates:** `srx-remote`, `srx-cluster`, `srx-telemetry`, `srx-mcp`
* **Frozen ADRs:** [ADR-0006 (`transport.md`)](../adr/0006-transport.md), [ADR-0007 (`sandbox.md`)](../adr/0007-sandbox.md)
* **Cross-References:** [Proto Spec](./proto.md) | [Kernel Spec](./kernel.md) | [Sandbox Spec](./sandbox.md) | [Verify Spec](./verify.md) | [Compute Feature Spec](../features/compute.md) | [Defaults](../features/defaults.md) | [Security](../features/security.md) | [Workloads](../features/workloads.md) | [Feature Matrix](../features/matrix.md) | [Sharbh Brief](../design/sharbh.md) | [Landscape Matrix](../design/landscape.md) | [`kagent`](../dossiers/kagent/README.md) | [`kube-rs`](../dossiers/kube-rs/README.md) | [`async-nats`](../dossiers/async-nats/README.md) | [`spiffe-spire`](../dossiers/spiffe-spire/README.md) | [`opentelemetry-genai`](../dossiers/opentelemetry-genai/README.md) | [`duckdb`](../dossiers/duckdb/README.md) | [`cedar-policy`](../dossiers/cedar-policy/README.md) | [`opa`](../dossiers/opa/README.md) | [`sigstore`](../dossiers/sigstore/README.md) | [`dolt-doltgresql`](../dossiers/dolt-doltgresql/README.md) | [`neon`](../dossiers/neon/README.md) | [`argo-workflows-tekton`](../dossiers/argo-workflows-tekton/README.md) | [`wasmcloud`](../dossiers/wasmcloud/README.md) | [Workspace Rules](../AGENTS.md)

This document defines the normative contracts for `srx-remote`, `srx-cluster`, `srx-telemetry`, and `srx-mcp`. All four crates follow Rust Edition `2024`, Cargo resolver `3`, stable `1.100.x`, and rolling MSRV `1.92.0+`. Sharbh keeps core code under `Apache-2.0` and allows only allowlisted Cargo licenses per [AGENTS.md](../AGENTS.md). No code, prompts, or schemas come from incompatible, source-available, copyleft, or proprietary repositories (including omo).

---

## 1. Architecture and Boundaries

Sharbh runs local-first on a 16 GB laptop without Docker, Kubernetes, `NATS`, or `SPIRE`. Heavy multi-arch work routes through `srx-remote` (`srx compute`). Cluster burst runs strictly through lazy `srx-cluster`. All execution receipts and span buckets flow into `srx-telemetry` and `srx-audit.db`.

### 1.1 Crate Responsibilities and Footprint Budgets

| Crate | Binary / Role | Idle RSS Budget | Startup Trigger | Primary Responsibility |
| :--- | :--- | :--- | :--- | :--- |
| `srx-remote` | `srx compute` library and worker | `0 MB` idle (lazy) | Operator command or routed DAG step | Route workloads across 5 target kinds, manage pools, stream artifacts, and emit receipts. |
| `srx-cluster` | Optional lazy worker binary | Under `50 MB` idle (never spawned offline) | Explicit `k8s` target or cluster burst | Implement 9 local-default traits over CNCF backends and export read-only `kagent` CRDs. |
| `srx-telemetry` | Adapter library and query worker | Under `20 MB` query worker | Span emit or `srx diag` query | Write rotating local JSONL, run embedded `duckdb` queries, and send opt-in `OTLP`. |
| `srx-mcp` | Lazy plugin and MCP worker (`ADR-0015`) | `0 MiB` idle (Rank `0`) | Tool call, skill install, or `srx plugin` | Parse `plugin.toml` (`schema_version = 1`), bridge legacy `plugin.json` (`customizations.rs`), emit RFC 8785 `JCS`, compute `BLAKE3` Merkle roots, manage `[plugins.mirrors]`, and run `v0.2.0` declarative importers. |

### 1.2 Three-Tier Compute and Telemetry Topology

```mermaid
flowchart TD
    Caller["srxd or srx compute CLI"] --> Resolver["Route Resolver (Tighten-Only Precedence)"]
    Resolver --> Local["Local Target (srx-sandbox, Zero-Config Default)"]
    Resolver --> Remote["srx-remote (SSH, TTL Cloud VMs, Eval Runners)"]
    Resolver --> Cluster["Lazy srx-cluster (Never Spawned Offline)"]
    Remote --> Opener["Isolated SSH or OS-Keyring Opener"]
    Opener --> Worker["Data Worker (Zero Agent Socket, Zero API Keys)"]
    Cluster --> Traits["9 Local-Default Traits (Opaque IDs)"]
    Traits --> Cncf["Optional kube-rs, async-nats, SPIFFE, Argo, Tekton"]
    Local --> Ledger["srx-audit.db Receipts and srx-kernel.db Mutable State"]
    Worker --> Ledger
    Cluster --> Ledger
    Ledger --> Telemetry["srx-telemetry (JSONL, duckdb, Opt-In OTLP)"]
```

### 1.3 Compile-Time Crate Wall

Core crates (`srxd`, `srx-kernel`, `srx-store`, `srx-proto`, and `srx-vcs`) never depend on Kubernetes, message-bus, or cluster-identity stacks. CI runs `cargo tree --no-default-features` and `cargo tree --all-features` on each crate.

```mermaid
flowchart LR
    Core["Core Crates (srxd, srx-kernel, srx-store, srx-proto, srx-vcs)"] --> Wall["CI cargo tree Crate Wall"]
    Wall -->|"Forbidden"| Blocked["kube, k8s-openapi, async-nats, spiffe, openssl-sys"]
    ClusterBin["srx-cluster Binary (Optional Feature Gate)"] --> Allowed["kube-rs, async-nats, spiffe, rustls"]
    Core -->|"srx-proto framed postcard + Opaque IDs"| ClusterBin
```

### 1.4 Scope Exclusions

* `srx-remote` does not replace `srx-llm` inference routing or VRAM leases (see [Compute Feature Spec](../features/compute.md)).
* `srx-remote` does not perform silent architecture emulation via Rosetta, QEMU, or cross-OS containers.
* `srx-cluster` does not act as a writable GitOps source of truth; `.srx/` and Git remain authoritative.
* `srx-telemetry` does not capture prompts, tool arguments, or completion text by default.
* `srx-telemetry` does not enable `duckdb` feature `httpfs`; all remote fetches use `rustls` through the host egress proxy.

---

## 2. Normative Rust Traits and Data Types

All public crate types use crate-level `#![forbid(unsafe_code)]`, `#[serde(deny_unknown_fields)]` on external config inputs, and opaque ID newtypes. Core traits contain zero `PathBuf`, `kube`, `k8s-openapi`, `async-nats`, or `spiffe` types.

### 2.1 `srx-remote` Core Types

`srx-remote` imports canonical identifiers, receipts, telemetry types, and `ConfigLayer` instead of redefining them.

* From `srx-proto` ([proto.md](./proto.md)): `ChangeId`, `SessionId`, `IdempotencyKey`, `ContentDigest`, `Oid`, `SpanBucket`, `ActiveSpanBuckets`, `AdeSpanEvent`, `ComputeReceipt`, `ComputeClass`, `TargetKind`, `PlatformTag`, `AutonomyMode`, `SandboxTier`, `EgressTier`, `TrustRank`, `ActionRisk`, and `DeclassificationReceipt`.
* From `srx-kernel` ([kernel.md](./kernel.md)): `ConfigLayer` (`BuiltIn = 0`, `UserGlobal = 1`, `TrustedRepoHead = 2`, `Cli = 3`, `OrgMdm = 4`).

```rust
use std::time::Duration;
use srx_kernel::ConfigLayer;
use srx_proto::{
    ActiveSpanBuckets, ChangeId, ComputeClass, ComputeReceipt, ContentDigest,
    IdempotencyKey, PlatformTag, SessionId, TargetKind,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct TargetId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PoolId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LegId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LeaseId(pub [u8; 16]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    LinuxArm64,
    LinuxAmd64,
    DarwinArm64,
    WindowsAmd64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CloudProvider {
    Ec2,
    Gce,
    Azure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputeRequest {
    pub request_id: String,
    pub idempotency_key: IdempotencyKey,
    pub change_id: ChangeId,
    pub session_id: SessionId,
    pub class: ComputeClass,
    pub platforms: Vec<Platform>,
    pub selector: Option<String>,
    pub command: Vec<String>,
    pub workdir_digest: ContentDigest,
    pub transfer_caps: TransferCaps,
    pub wall_timeout: Duration,
    pub max_cost_micro_usd: Option<u64>,
    pub cache_namespace: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferCaps {
    pub max_upload_mib: u32,
    pub max_download_mib: u32,
    pub max_single_file_mib: u32,
    pub max_archive_entries: u32,
    pub max_path_depth: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixLeg {
    pub leg_id: LegId,
    pub parent_request_id: String,
    pub platform: Platform,
    pub resolved_target: TargetId,
    pub pool_id: Option<PoolId>,
    pub slot_index: Option<u16>,
    pub reserved_micro_usd: u64,
    pub resolved_from: ConfigLayer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendCap {
    pub provider: CloudProvider,
    pub price_catalog_date: String,
    pub hourly_rate_micro_usd: u64,
    pub worst_case_total_micro_usd: u64,
    pub max_ttl: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitDisposition {
    Succeeded,
    WorkloadFailed { exit_code: i32 },
    AvailabilityHold { code: i32, reason: HoldReason },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldReason {
    TransportLost,
    FetchExpired,
    PoolSaturated,
    PlatformUnavailable,
    HostKeyMismatch,
    SpendCapHeld,
    QuotaExhausted,
    CloudProvisionTimeout,
    TransferCapExceeded,
    PolicyDenied,
    DonorPreempted,
    DonorCooldown,
    RelayCapExceeded,
    DirtyWorktree,
}

impl ExitDisposition {
    /// Exit code 75 matches EX_TEMPFAIL for availability holds.
    pub const HOLD_EXIT_CODE: i32 = 75;
}

/// Remote-leg extension metadata paired with canonical srx_proto::ComputeReceipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteLegReceiptExt {
    pub receipt: ComputeReceipt,
    pub leg_id: LegId,
    pub target_kind: TargetKind,
    pub platform_tag: PlatformTag,
    pub disposition: ExitDisposition,
    pub hold_reason: Option<HoldReason>,
    pub span_buckets: ActiveSpanBuckets,
    pub cache_entries_touched: Vec<String>,
    pub stdout_bytes: u64,
    pub stderr_bytes: u64,
    pub created_ns: i64,
    pub prev_row_hash: ContentDigest,
}
```

### 2.2 `srx-remote` Route, Opener, and Cache Traits

All `dyn`-dispatched async traits use `#[async_trait]`.

```rust
use async_trait::async_trait;

pub trait RouteResolver: Send + Sync {
    /// Splits multi-arch requests into independent native legs.
    /// Returns HoldReason::PlatformUnavailable when no native target exists.
    fn resolve(&self, req: &ComputeRequest) -> Result<Vec<MatrixLeg>, HoldReason>;
}

#[async_trait]
pub trait ConnectionOpener: Send + Sync {
    /// Opens a pinned private socket inside the isolated opener process.
    /// Rejects all-zero host key fingerprints with HoldReason::HostKeyMismatch.
    /// Implementations drop SSH_AUTH_SOCK handles before worker launch.
    async fn open_session(
        &self,
        target: &TargetId,
        expected_fingerprint_sha256: &[u8; 32],
    ) -> Result<OpaqueSocketHandle, HoldReason>;

    /// Detects a stale SSH_AUTH_SOCK after host sleep/resume and rebinds (U-12).
    /// Returns Ok(true) when a rebind occurred, Ok(false) when the socket stayed valid.
    async fn rebind_stale_agent_sock(&self, target: &TargetId) -> Result<bool, HoldReason>;
}

/// Host path origin normalized before remote or container execution (U-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathHostKind {
    Posix,
    Wsl2,
    Windows,
    DockerContainer,
}

/// Default sync filter for standard-container GPU bursts (U-12).
/// Ships zero vendor decorators or proprietary runtime flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BurstSyncPolicy {
    pub exclude_globs: Vec<String>,
    pub preserve_external_devcontainer_symlinks: bool,
}

impl BurstSyncPolicy {
    pub const DEFAULT_EXCLUDES: &'static [&'static str] = &[
        ".git/",
        "datasets/",
        "target/",
        "node_modules/",
    ];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpaqueSocketHandle {
    pub handle_id: String,
    pub target_id: TargetId,
    pub expires_at_ns: i64,
}

pub trait CacheLedger: Send + Sync {
    /// Records Sharbh-owned cache items for one target in srx-kernel.db.
    fn record_entry(&self, target: &TargetId, key: &str, bytes: u64, now_ns: i64) -> Result<(), String>;

    /// Deletes only entries listed under Sharbh ownership on that target.
    fn prune_target(&self, target: &TargetId, max_bytes: u64) -> Result<u64, HoldReason>;
}

#[async_trait]
pub trait CloudReaper: Send + Sync {
    /// Reconciles expired or orphaned TTL cloud VMs for one provider.
    async fn reap_expired(&self, provider: CloudProvider, now_ns: i64) -> Result<u32, HoldReason>;
}
```

### 2.3 `srx-cluster` Trait Boundary and Canonical Re-Exports

`srx-cluster` keeps a zero-K8s interface module with opaque IDs. It imports six shared traits from their owning specifications instead of redefining them.

| Trait | Owning Spec and Crate | `srx-cluster` Role |
| :--- | :--- | :--- |
| `LocalIpcTransport` | [proto.md](./proto.md) (`srx-proto`) | Ordered `postcard` framing with `SCM_RIGHTS` FD passing. |
| `SandboxProvider` | [sandbox.md](./sandbox.md) (`srx-sandbox`) | Checks OS, arch, GPU, and `SandboxTier 1`/`2`/`3` support. |
| `WorkflowRunner` | [kernel.md](./kernel.md) (`srx-kernel`) | Local SQLite WAL DAG; remote `Argo` or `Tekton`. |
| `PolicyEngine` | [kernel.md](./kernel.md) and [sandbox.md](./sandbox.md) (`srx-policy`) | Preserves 3-state `PolicyVerdict::{Permit, RequireApproval, Forbid}`. |
| `DbBranchProvider` | [kernel.md](./kernel.md) (`srx-kernel`) | Local SQLite snapshot; remote `Dolt`, `DoltgreSQL`, or `Neon`. |
| `ArtifactSigner` | [verify.md](./verify.md) (`srx-verify`) | Offline Ed25519 / `sigstore`; opt-in keyless Fulcio/Rekor/TUF. |

`PolicyEngine` returns the canonical 4-state `srx_policy::PolicyVerdict` (`Permit`, `RequireApproval { advice_reason }`, `RequireDeclassification`, `Forbid { rule_id }`). Callers never collapse `RequireApproval` to a `bool`. `Forbid` overrides `RequireApproval`, and `RequireApproval` overrides `Permit`.

```rust
use srx_policy::{PolicyEngine, PolicyVerdict};
use srx_proto::{AdeSpanEvent, ContentDigest, IdempotencyKey};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PrincipalId(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BusEnvelope {
    pub idempotency_key: IdempotencyKey,
    pub fence_token: u64,
    pub topic: String,
    pub payload_digest: ContentDigest,
    pub payload_bytes: Vec<u8>,
}

/// 1. Local peer credentials and tokens; SPIFFE SVID in cluster.
pub trait Principal: Send + Sync {
    fn identity(&self) -> &PrincipalId;
    fn verify_peer(&self, peer: &PrincipalId, token_digest: &ContentDigest) -> Result<(), HoldReason>;
}

/// 2. Local in-process queue or async-nats JetStream with fencing.
pub trait ClusterEventBus: Send + Sync {
    fn publish(&self, env: &BusEnvelope) -> Result<u64, HoldReason>;
    fn ack(&self, topic: &str, seq: u64, fence_token: u64) -> Result<(), HoldReason>;
}

/// 3. Rotating local JSONL plus duckdb; opt-in OTLP.
pub trait TelemetrySink: Send + Sync {
    fn emit(&self, event: &AdeSpanEvent) -> Result<(), String>;
    fn dropped_spans_total(&self) -> u64;
}
```

### 2.4 `srx-telemetry` Canonical Span Types

`srx-telemetry` imports `SpanBucket`, `ActiveSpanBuckets`, and `AdeSpanEvent` directly from `srx-proto` ([proto.md](./proto.md)). It declares no duplicate copies.

* `SpanBucket` defines five variants: `Llm`, `RemoteCompute`, `Queue`, `HumanWait`, and `LocalTool`.
* `ActiveSpanBuckets` tracks `llm_ms`, `remote_compute_ms`, `queue_ms`, `human_wait_ms`, and `local_tool_ms`.
* `AdeSpanEvent` uses `start_unix_ns: i64` and `end_unix_ns: i64` UTC timestamps, `ChangeId`, `SessionId`, and `Vec<(String, String)>` attributes.

### 2.5 `srx-cluster` Offline State Machine

`srx-cluster` never blocks offline local work. It tracks network availability with three closed states.

```mermaid
flowchart LR
    LocalFull["Local-Full (Offline, 0 MB srx-cluster)"] -->|"Network Up + User Opt-In"| Degraded["Degraded-Queued (Buffered OTLP, Queued Bursts)"]
    Degraded -->|"Cluster Healthy + Valid Auth"| LocalFull
    Degraded -->|"Burst Requires Remote Target"| Blocked["Blocked-Requires-Network (Typed Hold Exit 75)"]
    LocalFull -->|"Explicit K8s or Cloud Action Offline"| Blocked
    Blocked -->|"Operator Selects Local or Cancels"| LocalFull
    Blocked -->|"Network Restored + Fresh Probe"| Degraded
```

| State | Allowed Work | Forbidden Work | Exit Code on Denied Step |
| :--- | :--- | :--- | :--- |
| `Local-Full` | All 9 local traits, local `srx compute`, JSONL, `duckdb`, offline Ed25519 | Live `k8s`, cloud VM launch, keyless `sigstore`, remote `OTLP` | `75` (`HoldReason::PlatformUnavailable`) |
| `Degraded-Queued` | Local traits plus bounded OTLP ring buffer and queued burst intents | Unconfirmed paid launches | `75` (`HoldReason::TransportLost`) |
| `Blocked-Requires-Network` | Status reads, queue cancel, local reroute, diagnostic export | Remote execution until probe passes or operator cancels | `75` (`HoldReason::TransportLost`) |

### 2.6 `srx-mcp` Read-Only DB Introspection Contract (`W-09`)

`srx-mcp` exposes `DbIntrospect` as a read-only `information_schema` MCP tool. Every query runs inside a read-only (`RO`) transaction. The tool rejects all DDL and DML writes. Host proxy bindings block raw secret connection URLs from entering tool arguments or agent context.

```rust
use srx_proto::{ContentDigest, SessionId, TrustRank};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbObjectKind {
    Table,
    Column,
    ForeignKey,
    EnumType,
    Index,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DbObjectSummary {
    pub schema_name: String,
    pub object_name: String,
    pub kind: DbObjectKind,
    pub definition_digest: ContentDigest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DbSchemaSnapshot {
    pub session_id: SessionId,
    pub handle_alias: String,
    pub objects: Vec<DbObjectSummary>,
    pub trust_rank: TrustRank,
    pub read_only_verified: bool,
    pub captured_ns: i64,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DbIntrospectError {
    #[error("read-only transaction rejected write statement")]
    ReadOnlyViolation,
    #[error("raw secret connection URL blocked; use host proxy alias")]
    RawSecretUrlBlocked,
    #[error("schema introspection failed: {detail}")]
    QueryFailed { detail: String },
}

/// Read-only information_schema MCP tool inside srx-mcp (W-09).
#[async_trait]
pub trait DbIntrospect: Send + Sync {
    async fn inspect_schema(
        &self,
        session_id: SessionId,
        proxy_alias: &str,
        kinds: &[DbObjectKind],
    ) -> Result<DbSchemaSnapshot, DbIntrospectError>;
}
```

### 2.7 `srx-mcp` Unified Plugin Bundle, Lockfile, and Mirror Contracts (`ADR-0015`)

`srx-mcp` owns plugin authoring, manifest normalization, regular-file `BLAKE3` Merkle hashing (zero `0C -> 0F` dependency on `srx-verify`), and `v0.2.0` declarative foreign importers:

* **Convergence:** Extend `crates/srx-mcp/src/customizations.rs` to parse canonical `plugin.toml` (`schema_version = 1`, `[ext.<feature>]` namespace, zero YAML crates, no TOML floats or datetimes) and bridge legacy `plugin.json` during `v0.1.0` with a `srx doctor` deprecation warning.
* **Lockfile pins (`plugins.lock`):** Pin algorithm-prefixed digests (`blake3:<hex>` for bundle Merkle root; `sha256:<hex>` for `manifest_jcs_sha256` and `DSSE`/Sigstore interop). Reject symlinks, hardlinks, `.gitmodules`, LFS pointers, `.gitattributes` filters, special files, APFS NFC/NFD and case collisions, and tar escapes (`FF-164`). Neutralize `core.fsmonitor=false`, `core.hooksPath=/dev/null`, and Git filters during pinned fetches.
* **Reuse:** Reuse `srx-policy::hub` for `DSSE v1 PAE` (`Ed25519`), `TUF`, `ALLOWED_BASE_SPDX`, and `mirror_locator` (`[plugins.mirrors]` is `UserGlobal`/`OrgMdm` only).
* **Foreign importers (`v0.2.0`, `FF-171`):** Two-phase no-execution fetch plus offline extraction for `claude`, `cursor`, `antigravity`, and `codex` declarative assets. Clamp imported assets to `TrustRank::UntrustedExternal`, strip Bidi/ANSI, block `npx`/`uvx`/`${ENV}` until pinned to local binaries and `SecretSlot`s, and mark all foreign shell hooks `Quarantined` (zero automatic shell-hook lifting).

---

## 3. Wire, Storage, and Configuration Contracts

### 3.1 Precedence Order and Tighten-Only Rules

`RouteResolver` evaluates the five canonical `ConfigLayer` values defined in [kernel.md](./kernel.md). Higher layers only tighten limits against `UserGlobal`, and `OrgMdm` tightens security keys only.

```mermaid
flowchart LR
    L0["0. BuiltIn (local, AirgapLocal Default)"] --> L1["1. UserGlobal (0600 ~/.config/srx/compute.toml)"]
    L1 --> L2["2. TrustedRepoHead (Git HEAD .srx/compute.toml)"]
    L2 --> L3["3. Cli (Session or Flag Override)"]
    L3 --> L4["4. OrgMdm (OS Root-Owned Policy, Tighten-Only)"]
```

| Rule | `TrustedRepoHead` (`.srx/compute.toml`) | `UserGlobal` (`0600`) | `Cli` / Session |
| :--- | :--- | :--- | :--- |
| Shared targets | Allowed when committed at `HEAD` | Allowed | Select existing target ID only |
| Personal `@targets` | Rejected | Allowed (`0600` required) | Select existing `@target` only |
| Spend cap / TTL | May lower cap or TTL only | Sets personal ceiling | May lower only |
| Host-key pin | Required non-zero SHA-256 for `ssh` | Required non-zero SHA-256 for `ssh` | Cannot disable pin check |
| Agent forwarding | Forbidden | Forbidden | Forbidden |
| Dirty working tree | Ignored and rejected with warning | Not applicable | Not applicable |

Egress defaults to `EgressTier::AirgapLocal`. Remote SSH, cloud VM, and cluster targets require explicit `EgressTier::LanVpnMesh` or `EgressTier::InternetRelay` policy approval.

### 3.2 Committed-HEAD and Personal `@targets` TOML Schema

```toml
# Committed at Git HEAD: .srx/compute.toml (shared repo policy, tighten-only)
schema_version = 1

[defaults]
fallback = "local"
allow_emulation = false
require_pinned_host_keys = true

[routes]
build = "local"
container = "local"
test = "local"
eval = "local"
gpu = "local"
dev = "local"

[transfer_caps]
max_upload_mib = 256
max_download_mib = 512
max_single_file_mib = 128
max_archive_entries = 50000
max_path_depth = 32
```

```toml
# Owner-only (mode 0600): ~/.config/srx/compute.toml
schema_version = 1

[targets."@arm-box"]
kind = "ssh"
host = "arm-build.internal"
port = 22
user = "builder"
platform = "linux/arm64"
classes = ["build", "container", "test"]
host_key_sha256 = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90" # Required non-zero SHA-256 pin; all-zero fails closed
slots = 4
cache_root = "/var/cache/srx-compute"
auth_source = "os-keyring" # "os-keyring" or "ssh-auth-sock-opener"

[targets."@amd-ec2"]
kind = "cloud_vm"
provider = "ec2"
region = "us-west-2"
instance_type = "c7i.4xlarge"
platform = "linux/amd64"
classes = ["build", "container", "test", "eval"]
slots = 2
price_catalog_date = "2026-12-01"
hourly_rate_micro_usd = 680000
max_ttl_secs = 3600
max_run_micro_usd = 1000000

[pools."@dual"]
members = ["@arm-box", "@amd-ec2"]
affinity = "sticky-workspace-slot"
spillover = true
backoff_base_ms = 250
backoff_max_ms = 15000
jitter = "full"
```

### 3.3 Pool Spillover and Matrix Leg Algorithm

1. Split `req.platforms` into one `MatrixLeg` per requested platform.
2. Filter pool members to exact native `Platform` and `ComputeClass` match.
3. Refuse silent emulation; emit `HoldReason::PlatformUnavailable` if no member matches.
4. Reserve `reserved_micro_usd` atomically per `MatrixLeg` inside `srx-kernel.db` before dispatch. Abort with `HoldReason::SpendCapHeld` when remaining budget cannot cover the leg.
5. Compute deterministic affinity slot from `(workdir_digest, cache_namespace, platform)`.
6. Assign the preferred healthy slot if free capacity exists.
7. Spill over to the next healthy native member when the preferred slot is full.
8. Apply full-jitter exponential backoff between `backoff_base_ms` and `backoff_max_ms` during transient saturation.
9. Return `HoldReason::PoolSaturated` (`exit 75`) after retry deadline expiry and release the spend reservation.
10. Reconcile actual `cost_micro_usd` against `reserved_micro_usd` when the receipt commits.

### 3.4 Isolated SSH Opener and Worker Protocol

1. `srx-remote` spawns a short-lived opener with `SSH_AUTH_SOCK` or OS-keyring access.
2. Reject an all-zero `host_key_sha256` before connection with `HoldReason::HostKeyMismatch`.
3. Check the non-zero `host_key_sha256` against the server public key in constant time.
4. On mismatch, abort with `HoldReason::HostKeyMismatch` and log an audit event.
5. On match, create a private `0600` control socket inside a `0700` runtime directory.
6. Close the agent connection and exit the opener before data worker launch.
7. Pass only the private control socket descriptor and an empty secret environment to the data worker.
8. Confirm zero `SSH_AUTH_SOCK`, zero agent forwarding flags, and zero host API keys inside worker env.
9. Probe `SSH_AUTH_SOCK` before each reconnect and rebind stale sockets after host sleep or resume (`U-12`).
10. Normalize WSL2, Windows, and Docker container paths and keep external `devcontainer` CLI symlinks intact (`U-12`).
11. Apply `BurstSyncPolicy::DEFAULT_EXCLUDES` (`.git/`, `datasets/`, `target/`, `node_modules/`) on standard-container GPU bursts (`U-12`).

### 3.5 CLI Surface Contract (`srx compute`)

| Command | Offline Safe | Behavior |
| :--- | :--- | :--- |
| `srx compute status` | Yes | Print resolved routes, slot states, active leases, and offline state. |
| `srx compute probe <target>` | No | Validate pinned host key, native platform, free disk, and cache marker. |
| `srx compute up <target>` | No | Provision TTL and spend-capped cloud VM with owner lease tags. |
| `srx compute down <target>` | No | Terminate target VM and reconcile lease ledger entry. |
| `srx compute connect <target>` | No | Open pinned control socket through the isolated opener. |
| `srx compute disconnect <target>` | Yes | Close private control socket and remove runtime directory. |
| `srx compute run --class <c> --platform <p> -- <cmd>` | Only on `local` | Execute workload, stream output to disk, and emit `ComputeReceipt`. |
| `srx compute reap` | No | Invoke `CloudReaper` to terminate orphaned expired VMs. |
| `srx compute cache prune --target <t> --max-bytes <n>` | No | Delete only Sharbh-owned ledger entries on target `t`. |

### 3.6 Storage Split: `srx-audit.db` Receipts and `srx-kernel.db` Mutable State

The canonical `STRICT` DDL for `compute_receipts` (`srx-audit.db`), `cache_ledger`, `cloud_leases`, and `spend_reservations` (`srx-kernel.db`) lives solely in [kernel.md](./kernel.md) Sections 3.2.1 and 3.2.2. Do not duplicate SQL tables here.

### 3.7 One-Way `.srx/` to `kagent` CRD Export

`srx-cluster` compiles `.srx/` plus committed Git `HEAD` one-way into read-only `kagent` CRD YAML files.

* Include `metadata.annotations["srx.dev/source-commit"]` and `metadata.annotations["srx.dev/read-only"] = "true"`.
* Embed pinned tool digests, `Cedar` deny-wins policy hashes, and offline `sigstore` bundle digests.
* Reject any cluster-side write back into `.srx/` or Git history.
* Include no bearer secrets, SSH keys, or personal `@targets` inside exported manifests.

### 3.8 `srx-telemetry` Storage, `duckdb`, and `semconv-genai-dev` Mapping

#### Local Rotating JSONL and Backpressure

* Write JSONL records to `${XDG_STATE_HOME}/srx/telemetry/spans-<YYYYMMDD>-<seq>.jsonl`.
* Rotate at `32 MiB` per file and retain at most `8` files (`256 MiB` hard cap).
* Use a bounded non-blocking channel (`4096` events). Drop new spans on overflow and increment `dropped_spans_total`.
* Surface `dropped_spans_total` in `srx diag top` and `srx compute status`.

#### Embedded `duckdb` Query Isolation

* Query rotated JSONL or Parquet files read-only inside an isolated query worker (`srx-telemetry`).
* Do not link `bundled` `duckdb` inside `srxd`. Prefer verified system or prebuilt `libduckdb`; gate `bundled` behind an opt-in Cargo feature.
* Disable `httpfs` in every build profile so C++ OpenSSL linkage does not collide with `rustls`.

#### Opt-In `OTLP` Mapping (`semconv-genai-dev`)

`opentelemetry-semantic-conventions 0.33.x` stripped inline `gen_ai.*` constants. Only `srx-telemetry` maps `AdeSpanEvent` fields to explicit string `KeyValue` pairs pinned to `semconv-genai-dev` (`v1.42.0`, June 2026).

| `AdeSpanEvent` / Attr Field | `semconv-genai-dev` Attribute Key | Default Export |
| :--- | :--- | :--- |
| `operation` | `gen_ai.operation.name` | Exported when OTLP opted in |
| `provider_name` | `gen_ai.provider.name` | Exported when OTLP opted in |
| `request_model` | `gen_ai.request.model` | Exported when OTLP opted in |
| `response_model` | `gen_ai.response.model` | Exported when OTLP opted in |
| `input_tokens` | `gen_ai.usage.input_tokens` | Exported when OTLP opted in |
| `output_tokens` | `gen_ai.usage.output_tokens` | Exported when OTLP opted in |
| `bucket` | `srx.span.bucket` (`llm`, `remote_compute`, `queue`, `human_wait`, `local_tool`) | Exported when OTLP opted in |
| `target_id` | `srx.compute.target_id` | Exported (opaque ID only) |
| `platform` | `srx.compute.platform` | Exported when OTLP opted in |
| `policy_applied` | `srx.policy_applied` (`true` at authenticated hop only) | Stripped and set at trust edge |
| `error_type` | `error.type` | Exported when OTLP opted in |
| Prompt / completion text | Omitted by default | OFF (requires explicit consent) |

`srx-telemetry` ignores ambient `OTEL_EXPORTER_OTLP_*` environment variables unless user config sets `telemetry.otlp.enabled = true`.

---

## 4. Security, Privacy, and Failure Invariants

| ID | Invariant | Enforcement Mechanism | Failure Response |
| :--- | :--- | :--- | :--- |
| `CMP-01` | Zero silent cloud spend | Built-in default routes every class to `local`; cloud VMs need explicit `hourly_rate_micro_usd`, `max_ttl`, `max_run_micro_usd`, and atomic per-`MatrixLeg` `spend_reservations`. | Fail closed with `HoldReason::SpendCapHeld` (`exit 75`). |
| `CMP-02` | Zero silent emulation | `RouteResolver` matches exact `Platform` values (`linux/arm64`, `linux/amd64`, `darwin/arm64`, `windows/amd64`). | Fail closed with `HoldReason::PlatformUnavailable` (`exit 75`). |
| `CMP-03` | Committed-HEAD repo policy | Load `.srx/compute.toml` strictly from Git `HEAD` object database; ignore index and working tree edits. | Reject dirty policy overrides and log warning in `srx-audit.db`. |
| `CMP-04` | Owner-only personal config | Check Unix mode equals `0600`, owner UID matches caller, and path contains no symlinks. | Refuse load and print exact mode violation. |
| `CMP-05` | Tighten-only precedence | `TrustedRepoHead` and `Cli` layers only lower caps, TTLs, and target allowlists against `UserGlobal`. | Reject any widening field with `HoldReason::PolicyDenied`. |
| `CMP-06` | Zero agent forwarding to workers | Isolated opener consumes `SSH_AUTH_SOCK` or OS keyring and exits before worker launch. | Abort launch if `SSH_AUTH_SOCK` appears in worker env. |
| `CMP-07` | Pinned non-zero SSH host keys | Reject all-zero `host_key_sha256`; run constant-time SHA-256 fingerprint match with no TOFU fallback. | Abort with `HoldReason::HostKeyMismatch` (`exit 75`). |
| `CMP-08` | Bounded transfers and anti-bomb | Enforce `max_upload_mib`, `max_download_mib`, `max_single_file_mib`, `max_archive_entries`, and `max_path_depth`; reject symlinks, hardlinks, devices, and `..` paths. | Abort transfer with `HoldReason::TransferCapExceeded` (`exit 75`). |
| `CMP-09` | Bounded daemon memory | Stream logs and artifact bundles directly to disk with fixed `64 KiB` buffers; never buffer whole archives in `srxd` RAM. | Keep `srxd` under `50 MB` idle RSS. |
| `CMP-10` | Safe cache pruning | Delete remote files only when listed in `srx-kernel.db` `cache_ledger` with `owner_marker = 'srx-compute-v1'`. | Leave unmarked host directories untouched. |
| `CMP-11` | Typed hold vs failure split | Return `exit 75` and `HoldReason` for infrastructure loss, expiry, saturation, or policy denial; set `exit_code = NULL`. | Never report transport loss as a build or test failure. |
| `CMP-12` | Orphan VM reclamation | Every cloud VM carries a `lease_id` and `expires_ns` tag; `CloudReaper` runs on startup and `srx compute reap`. | Reap expired VMs idempotently and record `terminated` state. |
| `CMP-13` | Zero K8s crate leak | CI checks `cargo tree --no-default-features` and `--all-features` on `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, and `srx-vcs`. | Fail CI if `kube`, `k8s-openapi`, `async-nats`, `spiffe`, or `openssl-sys` appears. |
| `CMP-14` | Platform-safe cluster burst | `SandboxProvider::supports` checks OS, arch, GPU, `SandboxTier 1`/`2`/`3`, and Metal/Xcode flags before burst. | Refuse macOS Xcode/Metal bursts to Linux pods (`exit 75`). |
| `CMP-15` | Deny-wins 4-state policy parity | `PolicyEngine` returns canonical `PolicyVerdict`; `Forbid` overrides `RequireApproval`, which overrides `Permit`. | Fail closed on policy diagnostics errors. |
| `CMP-16` | One-way GitOps export | `kagent` export reads `.srx/` and Git `HEAD` only; emits read-only CRD annotations. | Refuse reverse sync from cluster CRDs to local Git. |
| `CMP-17` | Scrubbed opt-in telemetry | Run deterministic secret and PII scrubbing before JSONL write or OTLP export; ignore ambient `OTEL_EXPORTER_OTLP_*`. | Drop tainted text fields and increment redaction counters. |
| `CMP-18` | Anti-spoof span markers | Strip untrusted `srx.policy_applied` and `srx.telemetry_role` headers at ingress; set only at authenticated boundaries. | Reject spoofed policy flags inside collector and proxy. |
| `CMP-19` | Non-blocking telemetry loss | Drop spans on full `4096`-item channel instead of blocking DAG execution. | Increment `dropped_spans_total` and surface in `srx diag top`. |
| `CMP-20` | Read-only DB introspection (`W-09`) | Execute `DbIntrospect` inside an `RO` transaction; route credentials through a host proxy alias. | Return `ReadOnlyViolation` on DDL/DML; return `RawSecretUrlBlocked` on raw URLs. |
| `CMP-21` | Sleep-safe SSH, path safety, GPU burst sync (`U-12`) | Rebind stale `SSH_AUTH_SOCK` post-sleep; normalize WSL2/Windows/Docker paths; apply `BurstSyncPolicy::DEFAULT_EXCLUDES`. | Keep external `devcontainer` symlinks intact; omit `.git/`, datasets, and build caches. |

### 4.1 Active-Span Accounting Rules

Every DAG step partitions wall time across five mutually exclusive `SpanBucket` counters:

* `llm`: duration from outbound model request dispatch until final token byte arrival.
* `remote_compute`: duration of command execution or artifact transfer on a remote target.
* `queue`: wait duration for pool slots, backoff jitter, or rate-limit lease release.
* `human_wait`: duration blocked on `PolicyVerdict::RequireApproval` or operator prompts.
* `local_tool`: duration of local tool execution outside remote compute targets.

The sum `llm_ms + remote_compute_ms + queue_ms + human_wait_ms + local_tool_ms` cannot exceed step `duration_ms` plus `1 ms` clock tolerance.

### 4.2 Allowed Dependency and License Wall

| Crate / Dependency | License | Allowed Crate Scope | Notes |
| :--- | :--- | :--- | :--- |
| `tokio` | `MIT` | `srx-remote`, `srx-cluster`, `srx-telemetry` | Async runtime with `rustls` TLS only. |
| `rustls` (`0.23.x`) | `Apache-2.0 OR ISC OR MIT` | Workspace-wide | CI blocks `openssl-sys`. |
| `duckdb` | `MIT` | Cut from default workspace | External `duckdb` CLI (`Interop`) only; opt-in worker sets `memory_limit='64MB'`, `enable_external_access=false`, `lock_configuration=true`, zero `httpfs`/`libssl`. |
| `russh` | `Apache-2.0` | `srx-remote` | `default-features = false, features = ["ring"]`; zero `~/.ssh/config`, zero agent forwarding. |
| `cedar-policy` | `Apache-2.0` | `srx-cluster` local `PolicyEngine` | Deny-wins plus `@advice` check. |
| `kube` / `k8s-openapi` | `Apache-2.0` | `srx-cluster` (`v0.4.0` `K8sJobTarget`) | `default-features = false`, `rustls-tls`, `ring`; pin `v1_32`. |
| `async-nats` / `spiffe` | `Apache-2.0` | Deferred post-`v1.0.0` | Keep zero cluster deps in core crates via `cargo tree`. |
| `opentelemetry-otlp` | `Apache-2.0` | `srx-telemetry` opt-in (`0.33.1`) | `grpc-tonic`, `tls-ring`, `tls-native-roots`; never `reqwest-client`. |

---

## 5. Verification and Fault-Injection Matrix

All tests run automatically in CI with zero live cloud credentials required. Remote transports and cloud APIs use deterministic fault-injection fakes.

| Test ID | Target Invariant | Injection / Stimulus | Expected Result |
| :--- | :--- | :--- | :--- |
| `TC-01` | `CMP-01` | Empty `HOME`, no `.srx/`, run `srx compute status` and `srx compute run --class build`. | Resolves to `local`; zero network calls; zero cloud launch. |
| `TC-02` | `CMP-02` | Request `linux/amd64` with only a `darwin/arm64` target configured. | Fails with `exit 75` and `HoldReason::PlatformUnavailable`; zero emulation. |
| `TC-03` | `CMP-02` | Request matrix `[linux/arm64, linux/amd64]` on pool `@dual`. | Emits two independent `MatrixLeg` records and two `compute_receipts` rows. |
| `TC-04` | `CMP-03` | Modify `.srx/compute.toml` in working tree without commit. | Loader reads Git `HEAD` only; dirty override ignored and audited. |
| `TC-05` | `CMP-04` | Set `~/.config/srx/compute.toml` mode to `0644` or symlink. | Refuses config load with explicit mode error before parsing. |
| `TC-06` | `CMP-05` | Project file raises `max_ttl` or disables `require_pinned_host_keys`. | Fails with `HoldReason::PolicyDenied`; stricter lower value stays active. |
| `TC-07` | `CMP-06` | Populate `SSH_AUTH_SOCK` and dummy API key in parent; launch SSH worker. | Opener closes agent handle; worker env contains zero agent socket or key. |
| `TC-08` | `CMP-07` | Present mismatched Ed25519 host key or all-zero `host_key_sha256`. | Aborts before transfer with `exit 75` and `HoldReason::HostKeyMismatch`. |
| `TC-09` | `CMP-08` | Feed archive containing `../escape`, symlink, or `max_archive_entries + 1`. | Rejects stream with `exit 75` and `HoldReason::TransferCapExceeded`. |
| `TC-10` | `CMP-09` | Stream a `512 MiB` stdout log from fake remote worker. | File lands on disk intact; `srxd` RSS stays under `50 MB`. |
| `TC-11` | `CMP-10` | Plant unmarked directory inside `cache_root`; run `srx compute cache prune`. | Deletes ledger-owned keys only; unmarked host directory remains untouched. |
| `TC-12` | `CMP-11` | Drop TCP socket mid-command and compare against remote `exit 1`. | Dropped socket returns `exit 75` (`TransportLost`, `exit_code = NULL`); remote `exit 1` returns `WorkloadFailed { exit_code: 1 }`. |
| `TC-13` | `CMP-12` | Crash process with active `cloud_leases` row past `expires_ns`. | Restart triggers `CloudReaper`; fake VM terminates and lease moves to `terminated`. |
| `TC-14` | `CMP-01` | Run pool `@dual` with `@arm-box` saturated at `slots = 4`. | Reserves spend per `MatrixLeg`, spills over to `@amd-ec2`, and releases unused reservation on `PoolSaturated` (`exit 75`). |
| `TC-15` | `CMP-13` | Run `cargo tree --no-default-features` and `--all-features` on `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, and `srx-vcs`. | Zero `kube`, `k8s-openapi`, `async-nats`, `spiffe`, or `openssl-sys` nodes. |
| `TC-16` | `CMP-14` | Submit `requires_metal_or_xcode = true` descriptor to Linux K8s `SandboxProvider`. | Fails closed with `HoldReason::PlatformUnavailable` (`exit 75`). |
| `TC-17` | `CMP-15` | Return `Permit` and `Forbid` from `Cedar` (plus `RequireApproval` case). | Returns `Forbid`; `RequireApproval` never collapses to `bool`. |
| `TC-21` | `CMP-19` | Query `8` rotated `32 MiB` JSONL files with pure-Rust rollup worker. | Aggregated `ActiveSpanBuckets` match `srx-audit.db` sums within `1 ms`; zero OpenSSL or `libduckdb` symbols linked. |
| `TC-18` | `CMP-16` | Export `.srx/` to `kagent` YAML; attempt reverse import from mutated CRD. | Export carries `read-only` annotation and zero secrets; reverse import refused. |
| `TC-19` | `CMP-17` | Set ambient `OTEL_EXPORTER_OTLP_ENDPOINT` without opt-in; emit span with fake secret. | Zero OTLP egress; local JSONL omits prompt text and scrubs secret. |
| `TC-20` | `CMP-19` | Flood `srx-telemetry` channel with `10000` spans and paused disk sink. | Caller never blocks; `dropped_spans_total` matches dropped count. |
| `TC-21` | `CMP-19` | *(Superseded by pure-Rust rollup row above.)* | Zero C++ `libduckdb-sys` linked by default. |
| `TC-22` | Offline FSM | Run `srx-cluster` trait suite with network disabled. | `Local-Full` stays `0 MB` spawned; remote burst transitions to `Blocked-Requires-Network` (`exit 75`). |
| `TC-23` | `CMP-20` (`W-09`) | Call `DbIntrospect` with a `DROP TABLE` probe and a raw `postgres://` secret URL. | Returns live tables, columns, foreign keys, enums, and indexes on `RO` query; blocks DDL/DML and raw URLs. |
| `TC-24` | `CMP-21` (`U-12`) | Simulate stale `SSH_AUTH_SOCK` after host sleep and normalize WSL2/Windows/Docker paths beside a `devcontainer` symlink. | Opener rebinds stale socket; normalized paths match target OS; external symlink stays unchanged. |
| `TC-25` | `CMP-21` (`U-12`) | Launch standard-container GPU burst with `.git/`, `datasets/`, `target/`, and `node_modules/` present. | Sync omits all four excluded trees and emits zero vendor decorators. |
| `TC-26` | `INV-CMP-01/05` | Poison `~/.ssh/config` with `ForwardAgent yes`, crash mid-VM launch, test cloud `404`/`503` reap. | `russh` ignores `~/.ssh/config`; `'provisioning'` `cloud_leases` + `ClientToken` + hard cloud TTL reap orphans. |
| `TC-27` | `INV-CMP-07` | Race concurrent `spend_reservations` past `expires_ns` and daily cap. | `BEGIN IMMEDIATE` serializes check-and-reserve; expired holds release cleanly. |
| `TC-28` | `INV-CMP-03/04` | Restore `cache_ledger` entry with `ENOENT`, path traversal, and mismatched `BLAKE3` pin. | Corrupt/traversal entries rejected; `TrustRank` partitions stay isolated. |
| `TC-29` | `INV-CMP-02` | Simulate post-sleep TCP blackhole and rogue `/tmp` `SSH_AUTH_SOCK` symlink. | `O_NOFOLLOW`, `0700`/`0600`, and peer-UID check block rogue socket; clean rebind succeeds. |
| `TC-30` | `INV-CMP-11` | Trigger `ENOSPC`, corrupt JSONL, and DuckDB `read_text`/OOM/timeout probe. | Two-Class telemetry keeps `srxd` unblocked; locked DuckDB rejects external file reads. |
| `TC-31` | `INV-CMP-08/09` | Spoof X.509-SVID SPIFFE ID, inject NATS wildcard segment, replay stale `fence_token`. | Exact-ID mTLS check rejects spoof; wildcards and stale tokens fail closed. |

### 5.1 Reconciled Compute, Cluster, Telemetry, and `srx-mcp` Decisions (`A1`)

* **Hardened `srx-remote` (`v0.4.0`):** Use `russh 0.65.4` (`ring`) with short-lived `srx-remote-opener` acting strictly as a `Signer` over a `socketpair`. Ship scale-to-zero warm sidecars, CAS Merkle delta sync, and dual `TransferCaps`. Add `srx compute @arm`, zero-TOFU `srx compute add-ssh`, and offline price catalogs. Include Cost & TTL Preview Cards, `--forward` into `PreviewProxy`, and `exit 75` Hold Cards. Enforce zero-IAM/zero-IMDS cloud VMs and `up_cmd`/`down_cmd` hooks.
* **Slim `srx-cluster` (`v0.4.0`):** Ship one hardened `K8sJobTarget` (`automountServiceAccountToken: false`, `PodSecurity: restricted`, `RuntimeClass`, default-deny `NetworkPolicy`, `ResourceQuota`, `activeDeadlineSeconds`, exact-ID SPIFFE pinning, 4-state Offline FSM). Defer `async-nats`, `Argo`, `Tekton`, `kagent`, `Dolt`/`DoltgreSQL`, and `Neon` post-`v1.0.0`.
* **Pure-Rust Two-Class `srx-telemetry` (`v0.4.0`):** Split Class A (lossless -> `srx-audit.db`) from Class B (`4096`-ring -> rotating JSONL + 1-min micro-rollups). Ship `srx diag top` (`<10 ms`, `<5 MB`), pointer-by-digest `srx.cas.ref`, and typed `W-11` `IncidentSummary`. Cut default C++ `libduckdb-sys` and `OpenInference`.
* **`srx-mcp` trim:** Remove `DbIntrospect` from `srx-mcp` (use external DB MCPs). Set `rmcp` to `reqwest-tls-no-provider` + `ring`.

### 5.2 Property-Based and Determinism Targets

* Run `proptest` on `RouteResolver` precedence merge logic to prove no lower-trust input widens caps or disables host-key pin checks.
* Run `proptest` on `ActiveSpanBuckets` calculation to prove bucket sums remain monotonic and bounded by `duration_ms + 1`.
* Run deterministic simulation tests on pool spillover, atomic `spend_reservations`, jitter bounds, and `CloudReaper` idempotency across repeated crash restarts.
* Verify `compute_receipts` `prev_row_hash` chain (`SHA-256(concat(prev_row_hash, JCS(row_without_row_hash)))`) and abort-trigger enforcement against simulated `UPDATE` and `DELETE` calls.

---

## 6. Feature-Freeze Parity Additions: `srx-remote` Hosts and VMs (`v0.4.0`)

These normative subsections complete remote host parity mapped in [features/freeze.md](../features/freeze.md).

### 6.1 WSL 2 Hosts and Guest Relays

* **Discovery and verification:** Discover installed WSL 2 distributions. Do not run arbitrary guest shell profiles. Verify the guest relay binary SHA-256 digest before launch.
* **IPC binding:** Bind guest-to-host relay traffic strictly over `vsock` with mutual Ed25519/HMAC challenge auth. Reject unauthenticated TCP or loopback listeners.

### 6.2 Managed Remote `srxd` Server (Transactional SSH Activation)

```rust
use srx_proto::{ProtoVersion, Sha256Digest};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteServerPlan {
    pub target_id: String,
    pub binary_sha256: Sha256Digest,
    #[serde(with = "srx_proto::codec::fixed_bytes_64")]
    pub ed25519_sig: [u8; 64],
    pub min_protocol_ver: ProtoVersion,
    pub release_epoch_ns: i64,
    pub health_timeout_ms: u64,
}

#[async_trait]
pub trait ManagedRemoteServer: Send + Sync {
    async fn stage_and_verify(&self, plan: &RemoteServerPlan) -> Result<String, HoldReason>;
    async fn activate_with_rollback(&self, plan: &RemoteServerPlan, staged_ref: &str) -> Result<(), HoldReason>;
}
```

* **Transactional upgrade:** Upload the binary to a versioned staging path. Verify SHA-256, Ed25519 signature, `min_protocol_ver`, and monotonic `release_epoch_ns`. Switch the symlink atomically and run a health probe. Roll back to the prior binary if the probe fails.

### 6.3 Ephemeral Cloud VMs (`.srx/config.toml`) and Layout Snapshot

* **Recipe validation:** Read `environment_recipes` strictly from committed Git `HEAD` `.srx/config.toml` (`ConfigLayer::TrustedRepoHead`, no YAML parser). Require `UserGlobal` cloud provider opt-in and operator cost/TTL approval. Track every lease in `cloud_leases` with hard TTL auto-reap and micro-USD ceiling.
* **Remote layout snapshot:** Save and restore declarative pane layouts across remote hosts only. Strip embedded commands, env values, and credentials from snapshot payloads.

### 6.4 Feature-Freeze Verification Additions

| Test ID | Target | Fault / Test Case | Pass Criterion |
| :--- | :--- | :--- | :--- |
| `TC-32` | `srx-remote` | Tamper guest WSL relay digest or attempt unauthenticated loopback bind | Fails closed before launch; emits audit event. |
| `TC-33` | `srx-remote` | Downgrade `release_epoch_ns` or fail remote `srxd` health probe | Rejects downgrade; rolls back atomically on probe fault. |
| `TC-34` | `srx-remote` | Include shell secret inside remote layout snapshot | Rejects secret fields; restores declarative layout only. |

### 6.5 Compute and Inference Mesh (`FF-208`–`FF-212`)

Phase 1 extends `srx-remote` with pure peer-ranking, archive validation, and payload safety helpers for [design/mesh.md](../design/mesh.md).

* **Dispatch ranking (`TargetKind::MeshPeer = 6`):** `FederatedDispatchRouter::rank_mesh_candidates` scores `CapacityProbeResp` answers within a `250 ms` fanout timeout. It checks toolchain parity (`verify_toolchain_parity`) and donor RAM prefilters (`check_donor_ram_prefilter`). `RetryTracker` allows `max_retries = 2` attempts per job and retries each peer once. After `HoldReason::DonorPreempted`, peers enter a `60 s` cooldown (`HoldReason::DonorCooldown`). Preempted requests never downgrade to a smaller model silently.
* **Deterministic archive (`DeterministicTarArchive`):** Builds canonical tar streams with sorted relative paths and zeroed mtime, uid, and gid fields. `validate_archive_rel_path` rejects `..` traversal, absolute paths, symlinks, hardlinks, and device nodes. `parse_and_validate` enforces `TransferCaps` limits before extraction (`HoldReason::TransferCapExceeded`, `exit 75`).
* **`TeamPeer` `Verify` guard:** `prepare_team_verify_payload` requires a clean committed Git `HEAD` and fails closed with `HoldReason::DirtyWorktree` (`exit 75`). It runs `LinearSecretMatcher` before any prompt or diff leaves the host.
* **Donor cache budget (`cache_ledger`):** `compute_mesh_cache_key` isolates donor cache keys. `plan_mesh_cache_lru_eviction` evicts entries under `owner_marker = 'srx-compute-v1'` to `90%` of the `16 GiB` default cap or per-peer `max_cache_mib`.
* **Hop trailers:** `encode_hop_trailer` caps each serialized `MeshHopTrailer` at `256 B` (`MAX_MESH_TRAILER_BYTES`) for append to requester `compute_receipts.ext_jcs`.

| Test ID | Target | Fault / Test Case | Pass Criterion |
| :--- | :--- | :--- | :--- |
| `TC-35` | `srx-remote` (`mesh_dispatch`) | Rank peers with cooldown and toolchain mismatch; pack traversal tar; submit dirty `TeamPeer` verify; evict `cache_ledger` past `90%` | Rejects bad paths and dirty `HEAD` (`exit 75`); enforces `max_retries = 2` and `<= 256 B` trailer; evicts oldest `srx-compute-v1` rows first. |

---

## Research Evidence Base

| Paper | Relation | Domain | Normative Grounding in This Spec |
| :--- | :--- | :--- | :--- |
| [`W1709547319`](https://openalex.org/W1709547319) | `adopt` | [terminal](../research/terminal.md) | Mosh grounds resilient state-synchronized remote shells for `srx-remote`. |
| [`RFC 9000`](https://www.rfc-editor.org/rfc/rfc9000) | `adopt` | [transport](../research/transport.md) | QUIC defines encrypted multiplexed transport for remote compute sessions. |
| [`2309.16395v1`](https://arxiv.org/abs/2309.16395v1) | `counterpoint` | [transport](../research/transport.md) | High-rate 10G QUIC variance motivates TCP/TLS relay fallback and buffer telemetry. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker microVMs ground ephemeral isolated compute sandboxes in `srx-cluster`. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | `adopt` | [decoding](../research/decoding.md) | Cerberus motivates entropy-gated adaptive parallel decoding for compute scheduling. |
