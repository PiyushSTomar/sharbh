# Sharbh — Modular Pure-Rust Agentic Development Environment (ADE)

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.1.0-alpha.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Core Principles](../principles/README.md) | [Master Architecture](./architecture.md) | [Release Roadmap](./roadmap.md) | [Go-to-Market Strategy](./gtm.md) | [ADE Landscape Matrix](./landscape.md) | [Design Directory Index](../dossiers/README.md) | [Features Index](../features/README.md) | [Feature Matrix](../features/matrix.md) | [Internet Wishlist](../features/wishlist.md) | [Normative Specs](../specs/README.md) | [ADR Index](../adr/README.md) | [Iconography Standard](../brand/ICONOGRAPHY.md) | [arXiv Research Index](../research/README.md) | [Workspace Rules](../AGENTS.md)

---

## Reviewer Status

| Stage | Scope | Status | Summary |
| :--- | :--- | :--- | :--- |
| Landscape Research Swarm | 15 subagents across 16 tracks plus CNCF, crate, and license audits | Complete | Cataloged 347 tools, crates, protocols, and external targets through December 2026. |
| Checked-Out Repo Audits | 3 local repos (`opencode`, `rscode`, `orca`) | Complete | Verified licenses, build graphs, architectures, benchmarks, and defects from source. |
| Pass-1 Goldfish Review | 7 fresh-context reviewers on early matrix | Complete | Found license traps, crate skew, sandbox gaps, and runtime overlap. |
| Pass-2 Goldfish Review | 7 fresh-context reviewers (including TRIZ and implementation readiness) | Complete | Produced 6 TRIZ resolutions, 16-track IFR, security invariants, and ADR gates. |
| Wave-1 Authoring Swarm | 9 parallel writers | Complete | Wrote 326 dossiers, matrix updates, index, and initial brief. |
| Wave-2 Goldfish Audit | 4 cold auditors (`design`, `style`, `structural`, `codebase-details`) | Complete | Reconciled reviews, STE-100, benchmarks, token savers, auth rotation, collab, arXiv index, 4 editors, and `opentunnel` (347 total). |
| `/egm-draft` Specs + 7-Goldfish Review | 9 spec writers + 7 cold auditors across `specs/` | Complete | Published 9 normative Rust crate specs in [specs/README.md](../specs/README.md) and reconciled all deduplicated `P0`/`P1` findings. |
| Internet ADE Wishlist Swarm | 8 vertical research scouts + matrix/spec fold-in | Complete | Gathered `84` sourced demands and `12` anti-features in [wishlist.md](../features/wishlist.md); folded `W-01`–`W-14` and `U-01`–`U-12`. |
| Master Architecture `/egm-review` | 8 Wave-1 + 2 Wave-2 cold auditors + cross-spec reconciliation | Complete | Approved [architecture.md](./architecture.md); zero remaining Blockers/Majors across DAG, `srx-onnx`, `CheckpointPhase`, Edition 2024 `unsafe` wall, risks, and wishlist tags. |
| AppSec & CNAPP `/egm-brainstorm` | 7 Goldfish lenses + 16 new dossiers + `CodeRabbit` refresh | Complete | Cataloged `SonarQube`, `Wiz`, and 14 peers (`363` total); folded shared secret matcher, 3-state reachability, `srx-advisory.db`, `CodeGraph`, and `SARIF` rules. |
| Release Roadmap `/egm-brainstorm` | 7 Goldfish lenses + `design/roadmap.md` + `Q5` closure | Complete | Partitioned all `39` crates (`15 + 11 + 8 + 5`); closed `Q1` and `Q5` (`Unicode-3.0` transitive data-table crates only); synced `WriteFile`, `V-TEST-38`, and `V-IDX-06`. |
| Desktop GUI Stack `/egm-brainstorm` | 7 Goldfish lenses + `srx-kit`/`srx-drive` + WCAG/IME/SHM | Complete | Added `wasm32`-clean `srx-kit`, `srx-drive`, `cbindgen` patch, `PackedViewportFrameV1`, `INV-GUI-01..12`, and `VER-SURF-26..36`. |
| 4-Wave + GUI UX/DX `/egm-brainstorm` | 33 fresh Goldfish lenses across all subsystems (`A1`–`A4`) | Complete | Historical slice: `41` crates (`16 + 12 + 5 + 8`). Added `srx-pty-sys`, `srx-index-sys`, `srx-jail`, `features/voice.md`, `scripts/relay.sh`, `ort = "=2.0.0-rc.15"`, `loro 1.20` (`MIT`), and `VER-SURF-37..52`. |
| ORCA-Core 3-OS Desktop + Mobile `/egm-brainstorm` | 7 fresh Goldfish lenses (`orca/` + `rscode/` + `specs/` + `adr/`) | Complete | Re-sliced to `44` crates (`25 + 9 + 2 + 8`). Pulled `srx-mobile` + `srx-relay` (`0E`) into `v0.1.0`; added `srx-webview`, `srx-bots`, `srx-computer`; moved `srx-voice` to `v0.4.0`. Locked RSCode `Apache-2.0` allowlist/bans, 3-tier BYO CLI security, `FencedSessionPivot`, and Windows `v0.1.0` parity. |
| Full Feature Freeze (`ORCA + RSCode + OpenCode v2.6.4`) | 4 source-level audits + `features/freeze.md` + 6 expanded specs | Pending cold `/egm-review` | Locked `FF-001`–`FF-120` plus `26` refused anti-features in [freeze.md](../features/freeze.md). Expanded `srx-webview`, `srx-design`, `srx-computer`, `srx-bots`, `srx-relay`, `srx-remote`, `ForgeProvider`, RSCode perf gates, and `srx-kernel.db` (`53` tables across `user_version = 1..4`). |
| `v0.1.0` Essentials Promotion (`0F`) + Stale Audit | `roadmap.md` + `specs/` + `scripts/` + `srx-docgen` | Complete | Re-sliced to `44` crates (`30 + 4 + 2 + 8`). Promoted `srx-index`, `srx-index-sys`, `srx-onnx`, `srx-verify`, and `srx-oracle` into `v0.1.0` Checkpoint `0F` (`14` desktop binaries; `16` in `v0.2.0`). Fixed `Q4` (`cvc5`), `Q6` (`0E`), SQLite freeze list, removed dead `ptc_checkpoints`, and aligned `srx-track` to `0.0.1`. |

Note: `TRIZ` means Theory of Inventive Problem Solving. `IFR` means Ideal Final Result. `EGM` means Elephant-Goldfish Model (stateful builder plus fresh-context cold reviewers).

---

## Overview

<!-- srx:sync:start:narrative_positioning -->
> **Sharbh:** Local-first Rust runtime that isolates code agents from secrets. Apache-2.0. v0.1.0-alpha.1.
>
> One local-first pure-Rust runtime to run, isolate, and verify code agents across six native surfaces with zero Docker and zero leaked secrets.
<!-- srx:sync:end:narrative_positioning -->

Sharbh is a modular, local-first, pure-Rust ADE (`Apache-2.0` core). It covers 16 research tracks:

1. Agentic terminals, multiplexers, and persistent session daemons
2. Multi-agent orchestrators and worktree control planes
3. Code editors and full IDEs
4. Terminal agents, headless agents, and model-vendor CLIs
5. Cloud ADEs, sandboxes, and local OS isolation primitives
6. Security, vulnerability, and code-review agent harnesses
7. Agent skills, spec-driven methods, and planning harnesses
8. Local LLM engines, Rust agent SDKs, eval harnesses, and AI languages
9. Observability, tracing, evals, and MCP/LLM gateways (Domain A)
10. Database, schema, migration, and data agents (Domain B)
11. Design-to-code, frontend, mobile, and game surfaces (Domain C)
12. CI/CD, build, monorepo, and release automation (Domain D)
13. Voice-first coding, dictation, and accessibility (Domain E)
14. Formal verification, proof assistants, static analysis, and STE-100 linters (Domain F)
15. Local fine-tuning, distillation, and on-device routing (Domain G)
16. Collaboration, native VCS/Git 3.0, indexing, open protocols, and CNCF/Kubernetes

### Product Posture and Canonical Verdict Counts

Per [AGENTS.md](../AGENTS.md), Sharbh performs clean-room analysis of public specs, wire protocols, and observable UX. It builds lower idle-RSS, lower-latency, memory-safe pure-Rust replacements. It does not wrap competitors as its primary runtime. Sharbh follows the principle of sensible defaults with zero-config startup, fail-closed security, and progressive disclosure (see [defaults.md](../features/defaults.md)).

Core code stays `Apache-2.0` ([ADR-0019](../adr/0019-licensing.md)). Sharbh copies zero source code, prompts, templates, or verbatim schemas from restricted repositories. Excluded licenses include proprietary, copyleft (`GPL`, `AGPL`, `LGPL`, `MPL`, `EPL`), source-available (`SUL-1.0`, `FSL`, `BSL`, `ELv2`, `Commons Clause`, `Semgrep Rules License v1.0`), `BSD-4-Clause`, and all-rights-reserved repos.

Across **450** dossiers (7 manual source-level audits and 443 track dossiers) in [INDEX.md](../dossiers/README.md):

| Verdict | Count | Role in Sharbh |
| :--- | ---: | :--- |
| **`Supersede`** | 185 | Build differentiating ADE surfaces and agent workflows first-party in pure Rust. |
| **`Foundation`** | 60 | Reuse permissive Rust crates, open specs (`DESIGN.md`, `MCP`, `ACP`, `LSP`, `SCIP`), and `harper-core` / `rustsec` / OSV 1.x schemas. |
| **`Interop`** | 158 | Invoke optional external targets (`git` CLI, `nvx`, `microsandbox`, Xcode, Unity, Godot, Figma, Dolt, Neon, Lean 4, Verus, Kani, `Wiz`, `SonarQube`, `gh-aw`, cluster runners, `ACP` escape hatches). |
| **`Disqualified`** | 47 | Do not bundle or link due to license, security, or archive status. Reimplement valid UX concepts clean-room under `Supersede` rows. |

### Evidence from 3 Checked-Out Workspace Repositories

| Repository | License Status | Verdict | Key Empirical Finding |
| :--- | :--- | :--- | :--- |
| `opencode` (`v2.6.4`) | **MIT** | `Supersede` | Event-sourced SQLite (`session_inbox`, `steer`/`queue`, single-encode SSE `553.9 ms -> 12.4 ms`, 3-value tools, shadow-Git revert, `instruction_blob` SHA-256). Defects: TS/Bun/`Effect 4` core with 15 npm patches, no LSP runtime, 4-char heuristic compaction, frame-only SSE cap, no desktop tests. |
| `rscode` (`1.151.0.4`) | **Apache-2.0** (VS Code `MIT` notice) | `Supersede` | **RSCode is not an ADE.** It removed AI chat, agents, MCP, Copilot, and remote/SSH. Proves Rust GPU speed on M1 Max (`234 MiB` vs `741 MiB`, ready `1.79 s` vs `11.99 s`). Defects: `VSCODE_SRC` debt, `81 MiB` Bun exthost, no Rust Git/LSP, `Vec<String>` 20 MB cutoff, non-persistent PTYs. |
| `orca` (`1.4.214`) | **MIT** (`orca-cloud` private) | `Supersede` | CoW worktrees (`clonefile`/`FICLONE`), `prepareHandover` 4 MiB PTY swap, `CMD_FENCED_WRITE`, lockless socket claim, Run/Task/Dispatch/Gate states, `orca-sidecar` 50 ms watcher, `OSC 7501`, hybrid skill stubs, E2EE v2 QR. Defects: Electron `45.6.1`, 34k TS files, 32 npm patches, split JS-VT/Rust-PTY IPC, no local merge queue, default Full Access, fail-open hooks, `0600` secret files. |

### The `anomalyco` Open-Source Ecosystem (23 Projects)

* **`Foundation` (5):** `rune` (MIT UI ADR), `opencode-ai` (MIT, MSRV `1.88.0`, 38 providers, `rustls`, `tear-pbt`). Also `psychoscript` (MIT PTC), `models.dev` (MIT catalog), and `tear` (MIT DST).
* **`Supersede` (8):** `opencode`, `opencode-desktop` (76 crates on `rune`), and `opencode-mobile` (replace HTTP/SSE with `iroh`). Also `opencode-pty`, `opentui`, `hex`, `wrath` (`Apache-2.0`), and `opentunnel` (`MIT` blind-TLS fallback).
* **`Interop` (9):** `browse`, `blood`, `darkline`, `isocast`, `fiend` *(hold pending license verification)*, `baku` (`GPL-3.0-or-later`, CLI/MCP only), `strobe`, `sst`, `openauth`.
* **`Disqualified` (1):** `nightmail` (email app, outside ADE scope).

### `OmO` / `oh-my-openagent` (`SUL-1.0`) and `senpi` (`MIT`)

`OmO` ([dossier](../dossiers/omo/README.md)) uses `SUL-1.0`, which bars commercial redistribution. Sharbh treats it as a clean-room `Supersede` target with zero copied code or prompts.

Sharbh reimplements these orchestration patterns in pure Rust inside [swarm.md](./swarm.md). It ships three read-only Development Plane doors (`/hyperplan`, `/brainstorm`, `/map`) in `v0.0.1` (`A3`) and defaults `/hyperplan` to a two-stage blind-only pipeline (`B2`), with opt-in `--council` deferred to `v0.2.0`. It compresses `OmO`'s 13 personas into `6+2` functional roles (`E1`, informed clean-room by `MIT` [oh-my-opencode-slim](../dossiers/oh-my-opencode-slim/README.md)), maps fan-out into `srx-kernel` Task DAG IR, routes `ModelIntent` presets inside `srx-llm`, and runs a `TrustRank`-clamped Advisory Sidecar.

`senpi` (`MIT` fork of `pi-mono`) stays optional external `Interop` only.

### Zero-K8s-Tax Local-First to CNCF/Kubernetes Continuum

A solo developer runs Sharbh locally on a 16 GB laptop with zero Kubernetes, Docker, `containerd`, `k3s`, `NATS`, `SPIRE`, `Envoy`, or `Prometheus`. Teams burst overnight DAGs, `Verus`/`Lean 4`/fuzz suites, remote microVMs, or `async-distributable` `srx-wit` tasks through lazy `srx-cluster`.

---

## Analysis

### Deduplicated Cross-Domain Findings (Pass 2 and Wave 2)

#### 1. Control-Plane Auth, Peer Credentials, and `srx-pty`
* **Same-UID threat:** On one workstation, `srxd`, UI clients, workers, CLIs, and `Tier 3` processes share one OS UID. Bare `SO_PEERCRED` cannot block a `Tier 3` child from raising autonomy.
* **Socket split and tokens:** Use named Unix sockets for `client` and `admin`, and anonymous `socketpair` FDs only for the `worker` plane (no on-disk `worker.sock`). Combine OS peer credentials (`SO_PEERCRED` on Linux; `LOCAL_PEERCRED`, `LOCAL_PEERPID`, and `LOCAL_PEERTOKEN` on macOS) with ephemeral capability tokens. Deliver worker/client tokens via inherited `socketpair` FDs only (zero on-disk or env-var tokens). Apply `PR_SET_DUMPABLE=0`, Yama `ptrace_scope`, and macOS Hardened Runtime.
* **`Tier 3` residual risk:** Unsandboxed `Tier 3` inherits zero sockets or tokens. If an OS lacks `ptrace` isolation for same-UID peers, Sharbh records explicit same-UID compromise risk.
* **Daemon-to-shim reconnect secret:** Store a persisted, OS-keyring-sealed daemon-to-shim reconnect secret separate from ephemeral client/worker tokens. After a daemon crash, a fresh `srxd` proves ownership to `srx-pty` and blocks rogue same-UID hijackers.
* **Shim cardinality and upgrade split:** Run `srx-pty` as one process per workspace group (outside `srxd`'s process group). Separate daemon restart reconnect (`SessionManifest { session_id, shim_pid, ctl_sock, vt_backend, last_seq_id, child_exit_status }`) from shim binary upgrade (`prepareHandover` 4 MiB swap + `CMD_FENCED_WRITE`). Keep N-1 `proto_minor` skew and bump `proto_major` only with drain-or-restart notice (no silent N-2 fallback). Verify APFS `link()` behavior on Unix sockets before lockless `link -> probe -> rename`.
* **Bulk IPC and reaping:** Pass payloads over `64 KiB` via `memfd_create` (`F_SEAL_SHRINK | F_SEAL_GROW`) or `shm_open` + immediate `shm_unlink` with `SCM_RIGHTS`. Reap descendants via Linux cgroup v2 + `PR_SET_PDEATHSIG` (omitted on handover-eligible `srx-pty` children so live shells survive shim upgrades) or macOS `kqueue` `EVFILT_PROC`/`NOTE_EXIT`. Back off restarts (`200 ms -> 2 s -> 10 s -> 30 s` cap). Quarantine a worker after 5 crashes in 60 s.

#### 2. Host-Wide Resource Lease Broker and Exit Budgets
* **Four dimensions:** Track (1) CPU RSS (LSPs, Chromium, external `Ollama`/`vLLM`), (2) GPU VRAM or unified memory, (3) codec slots, and (4) priority (`Interactive > Foreground > Batch`).
* **Pressure, fairness, and recovery:** Hook Linux PSI and macOS `memorystatus`. Age queued `Batch` requests to stop starvation. Use parent-donated admission slots for nested calls (`agent -> sf -> llm`). Attach a TTL to donated slots so crashed children release them. Issue a 5 s soft unload ack before force-killing GPU workers. Evict idle `srx-index`/LSPs, then idle `srx-llm`, then paused `srx-verify`, then idle `srx-wasm`.
* **Exit budgets (16 GB host):**
  * `srxd`: `<50 MB` idle RSS, `<150 ms` start, never evicted.
  * `srx-pty`: `<15 MB` base RSS, `<50 ms` start (1-per-workspace-group mux).
  * `srx-oracle`: `<30 MB` idle.
  * `srx-agent`: `<40 MB` idle.
  * `srx-index`: `<30 MB` idle (`400 MB–2 GB` LRU LSP children).
  * `srx-verify`: `<40 MB` idle.
  * `srx-voice`: `10–15 MB` VAD-only (`1.5–2 GB` `Parakeet INT8` active).
  * `srx-collab`: `<40 MB` idle.
  * `srx-wasm`: `<25 MB` idle.
  * `srx-llm`: `<50 MB` manager plus explicit VRAM lease.
  * `srx-cluster`: `<50 MB` idle (not spawned offline).
  * Clients: `Ratatui` TUI `<30 MB`; GPU desktop `<250 MB` base.
* **Active baseline note:** The `<500 MB` active baseline excludes optional LSP children and active `Parakeet INT8`. `srx diag top` emits per-PID resource metrics and dropped-telemetry counters.
* **ADEMark targets:** Sharbh runs `ADEMark` (`zqkra/ademark`) out-of-process to track cold start, idle RAM, typing lag, "hello tax" tokens, and 30 s network-cut recovery. Sharbh pairs `<1k`-token minimal prompts with native `CAS` output compaction (`read_cas_span`), replacing `Caveman` Node.js proxies. Human-facing prose stays strictly ASD-STE100 Issue 9.

#### 3. Zero-K8s-Tax `srx-cluster` and 9 Local-Default Traits
* **Compile-time wall:** CI runs `cargo tree --no-default-features` and `cargo tree --all-features` on `srxd`, `srx-kernel`, `srx-proto`, and `srx-vcs`. Zero `kube`, `k8s-openapi`, `async-nats`, or `spiffe` crates may appear.
* **Nine local-default traits (opaque IDs, zero `PathBuf` or K8s types):**
  1. `Principal` (`SO_PEERCRED` or `LOCAL_PEERCRED` + `LOCAL_PEERPID`/`LOCAL_PEERTOKEN` + tokens locally; `SPIFFE` SVID at cluster edge).
  2. `SandboxProvider` (capability descriptors; fail closed on mismatch; do not burst macOS Xcode/Metal builds to Linux pods).
  3. `LocalIpcTransport` (ordered, FD-passing local UDS).
  4. `ClusterEventBus` (`async-nats` JetStream with `idempotency_key` and lease fencing).
  5. `WorkflowRunner` (SQLite WAL Task DAG IR locally; `Argo`/`Tekton` remotely).
  6. `PolicyEngine` (in-process `cedar-policy` locally; signed `Cedar` `forbid` policy packs; `OPA` cut per `ADR-0007`).
  7. `ArtifactSigner` (offline Ed25519 and offline `sigstore` bundles locally; opt-in keyless Fulcio/Rekor/TUF).
  8. `DbBranchProvider` (SQLite snapshot, `Dolt`/`DoltgreSQL`, or `Neon`).
  9. `TelemetrySink` (rotating local JSONL via `duckdb` locally; opt-in `OTLP`).
* **Shared WIT and GitOps:** `srx-wit` shares WASI 0.2/0.3 types across `wasmtime 48.0.x` LTS and `wasmCloud`. `.srx/` + Git compiles one-way into read-only `kagent` CRDs.
* **Offline states:** `Local-Full`, `Degraded-Queued` (`iroh` mailboxes, buffered OTLP, confirmed bursts), or `Blocked-Requires-Network`.

#### 4. Single `AgentPolicyGate` Hop and `Cedar` Schema
* **Single hop and ordering:** Run one `AgentPolicyGate` hop per trust boundary. Locally, `rmcp` runs in-process `cedar-policy` for stdio MCP. For remote HTTP MCP/A2A, order hops strictly: `AgentPolicyGate` (`agentgateway` locally; `kgateway` in cluster) -> `Credential Injector` -> upstream. Injected bearer tokens never enter `agentgateway` logs or traces.
* **Anti-spoof headers:** Strip and set `srx.policy_applied=true` and `srx.telemetry_role=egress_proxy` only at authenticated trust boundaries (mTLS/`SPIFFE` or local peer creds).
* **`Cedar` model:** Entities cover `Srx::User`, `Srx::Agent`, `Srx::Worker`, `Srx::Plugin`, `Srx::Peer`, and canonicalized resources. Hard-deny `ForcePush` for agents. Encode approvals with `@advice("require_approval")`. Note: `cedar-policy` does not enforce `@advice` natively. Sharbh middleware reads matched annotations via `diagnostics.reason()` so approval-required dominates bare `permit`. Enforce: `egress_tier != AirgapLocal && action_consumes_tainted_input && !(target_is_pinned_llm_provider && action_risk == NetworkRead) && !human_approved && !declassified -> forbid`.
* **`Cedar` `forbid` packs and `cvc5` checks (`ADR-0007`):** Express enterprise restrictions as signed `Cedar` `forbid` policy packs verified with `DSSE` and `TUF`. `OPA` is cut from `srx-policy`. Formal invariant checks run out-of-process with `cedar-policy-symcc` and external `cvc5` inside `srx-verify` `VerifyLane::Lane1`.

#### 5. Host Credential-Injecting Egress Proxy and Key Derivation
* **Zero bearer keys in child env:** Never pass long-lived keys in child environments. The host egress proxy attaches auth headers only on pinned `(scheme, host, path_prefix)` allowlists.
* **Proxy modes (`ScopedReverseProxy` default):** Route `srx-llm`, `srx-mcp`, and `srx-agent` through the host reverse proxy (`srx-proxy`). Child dev tools keep native OS TLS roots and cert pinning. Explicit `OptInLocalCaMitm` generates an ephemeral per-session CA (`SSL_CERT_FILE`, `NODE_EXTRA_CA_CERTS`, `rustls` roots) and fails closed on cert-pinned binaries without blind `CONNECT` tunnels.
* **Response scrubbing (defense-in-depth):** Run streaming sliding-window matching across chunk splits and common encodings (base64, URL, hex, JSON-unicode). Do not treat scrubbing as the sole boundary.
* **KDF isolation:** Run 64 MiB+ `Argon2id` inside a short-lived zeroized helper to keep `srxd` under `50 MB`. Use short-lived OIDC/STS/`SPIRE` JWT-SVIDs or sealed vault leases for headless runs.
* **Supply-chain and SSRF rules:** Ban unpinned `npx`/`uvx` installs. Restrict LLM/MCP URLs to user-global config only. Block `169.254.169.254`, RFC1918 (unless `LanVpnMesh`), `127.0.0.0/8`, `100.64.0.0/10`, `fe80::/10`, `fc00::/7`, `::1`, and `::ffff:169.254.169.254`. Pin resolved IPs at connect time (DNS rebinding guard) and re-validate every HTTP `30x` redirect.

#### 6. Four-DB Single-Writer SQLite Split and `HolisticCheckpoint`
* **Four separate databases:**
  * `srx-kernel.db`: durable tasks, checkpoints, and agent memory (exclusive writer: `srxd` kernel task).
  * `srx-audit.db`: append-only ledger for audit events, 5 breakers, mirrored oracle probe receipts, `sigstore` attestations, and superseding tombstones (exclusive writer: `srxd` audit-writer task). Enforce `BEFORE UPDATE`/`BEFORE DELETE` triggers plus a `prev_row_hash` chain.
  * `srx-index.db`: rebuildable FTS5/`sqlite-vec` cache (exclusive writer: `srx-index`). Stamp schema and `sqlite-vec` versions for drop-and-rebuild upgrades.
  * `srx-oracle.db`: separate mount namespace and permissions, unreachable by `srx-agent`. Decrement and persist probe budgets here *before* probe execution so crashes cannot grant free probes. Mirror receipts idempotently to `srx-audit.db`.
* **Cross-DB atomicity:** SQLite WAL `ATTACH` does not commit atomically across two DB files. Write audit intents into a transactional outbox inside `srx-kernel.db`. Reconcile them idempotently into `srx-audit.db`.
* **Migrations:** Hold an exclusive startup lock, run `VACUUM INTO` backup, bump monotonic `PRAGMA user_version`, use transactional DDL, and restore on error.
* **Two-phase `HolisticCheckpoint`:** Store `{ checkpoint_id, parent_checkpoint_id, change_id, repo_algo, worktree_oid, session_log_offset, sqlite_snapshot_id, db_branch: Option<DbBranchSnapshot>, phase: Preparing | Committed | RollingBack | Reverted | Degraded }`. Agent memory lives inside `sqlite_snapshot_id`. Order writes: DB branch -> VCS snapshot -> flat-log offset -> SQLite memory snapshot. Restore only `Committed` records. Run startup GC to clean orphaned `Preparing`/`RollingBack` DB branches and shadow-Git trees. Badge `git push`, chat messages, `OpenClaw` messages, and cloud triggers as `NonReversible`.

#### 7. Verification, Blind Holdouts, STE-100, and VCS Correctness
* **Terms defined:** `Bucket D` covers deterministic checks (AST, crypto, ledger, replay oracle). `Bucket N` covers probabilistic LLM checks. `Bucket N` cannot override `Bucket D` failures. `EvidenceTier` ranks deterministic proofs above unverified candidates. `two-halves` liveness requires every detector to pass a clean control and catch a planted positive before judging targets.
* **Isolated `srx-oracle` and `VerificationEnvelope`:** Separate mount NS locally and K8s NS/SA/bucket in cluster. Enforce `#[serde(deny_unknown_fields)]` `AuthorView` vs `AuditorView`. Return `{ Verified | BoundedVerified { bound } | CounterexampleFound | Violated | Unknown { reason } | TimedOut | Unsupported | Error }`. Never auto-retry blindly on `Unknown`, `TimedOut`, or `Unsupported`. Pair `read_only_verified` pre/post tree hashes (with stat-cache optimization) with OS read-only mounts and egress blocks.
* **Three risk-tiered lanes (plus `srx-lint`):**
  * **`VerifyLane 0` (`<200 ms` sync):** `ast-grep-core`, targeted `cargo-nextest`, applicable `Rattle`, and **`srx-lint`** (`Apache-2.0` `harper-core` + `.srx/ste-glossary.toml`, zero bundled ASD dictionary data); debounced async `cargo check --message-format=json`.
  * **`VerifyLane 1` (seconds, pre-Refinery):** `proptest`/`turmoil`/`bolero`, `Miri` on `unsafe` leaves, `cedar-policy-symcc` with external `cvc5` on `Cedar`, user-installed `Kani`.
  * **`VerifyLane 2` (minutes+, merge/Argo burst):** `Verus`, `Lean 4`/`Pantograph`, `VVAH`/`Strix`, `cargo-fuzz`/`OSS-Fuzz-Gen`.
* **Assurance gates:** Keep a shrink-only `DEFERRED.md` honesty register. Run 5 append-only SQLite circuit breakers (per-attempt, per-task USD, campaign USD/cost-per-clean-task, 3 systemic faults excluding rate limits, rolling clean rate `<0.65`). `/egm-draft` must freeze exact thresholds and window `N`, plus `TrustRank × ActionRisk` enums and `(source_hash, destination_scope, action_risk, expiry)` declassification receipts.
* **Concurrency and Git 3.0:** Commit `idempotency_key` + `request_sha256` inside the same SQLite transaction (return `IdempotencyConflict` on payload mismatch; enforce TTL). Claim leases via `UNIQUE WHERE released_at IS NULL`. Use `clonefile`/`FICLONE` CoW worktrees. Key provenance on `ChangeId` and `(oid_algo: u8, oid_bytes: BLOB)`. Write via `git`/`jj` CLI (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path, `--`). Use typed `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` newtypes.
* **External benchmark suites:** Run `ADE-bench` (`dbt-labs/ade-bench`) to grade Domain B `dbt`/`DuckDB` workflows deterministically via `dbt test`. Run `adebench` (`adecubed/adebench`) to score SQLite memory recall, updates, temporal order, and abstention across 55 deterministic points.

#### 8. Telemetry and Sanitized Trace Distillation
* **`AdeSpanEvent` adapter:** Only `srx-telemetry` maps typed internal spans to `gen_ai.*` (`v1.42.0`) or OpenInference. Default prompt/tool-arg capture to OFF. Ignore ambient `OTEL_EXPORTER_OTLP_*` unless opted in. Rotate local JSONL with bounded lossy backpressure (`dropped_spans_total`). Query locally via `duckdb`.
* **Distillation JSONL gates:** Include `{ schema_version, export_id, trace_id, span_ids[], change_id, repo_id, base_commit_oid, task_format, payload, outcome, verifier_evidence[], source_model: { provider, model_id, weights_license, distillation_permitted }, repo_license_spdx, taint_labels[], scrub_pipeline_version, scrub_status, human_consent_actor }`. Drop `holdout_derived`, `secret_detected`, and `pii_detected` records unconditionally. Export only `scrub_status == Clean`. Block incompatible `repo_license_spdx` values. Allow `distillation_permitted == false` overrides only with logged org-legal authorization in `srx-audit.db`.

#### 9. Voice Safety Gate and Coalesced Accessibility
* **Four voice control classes:** `Mute/Pause TTS`, `Cancel Queued Turn`, `Abort In-Flight Command`, and `Confirm Destructive Action`. Forbid voice-only confirmation of destructive, `Tier 3`, or egress-expanding actions. Show transcript previews with confidence flags. Guard prompts against accidental PTY `Enter` focus-stealing. Keep only CPU `Silero VAD` (`10–15 MB`) resident; lazy-wake `Parakeet`/`Kokoro` through the Resource Lease Broker.
* **Throttled `AccessKit`:** Decouple PTY byte streams from `AccessKit 0.25.x` (`macos 0.27`, `unix 0.24`). Double-buffer snapshots on `OSC 133`/`7501` boundaries at `10–15 Hz`. Suppress spinners, offer scrollback freeze, and never hold `FairMutex<Term>` across `.await`.

#### 10. Rust `1.100.x` Target, Rolling MSRV `1.92.0+`, Crate Traps, and STE-100 Boundary
* **Toolchain target:** Edition `2024`, Cargo resolver `3`, latest stable **`1.100.x`**, rolling MSRV **`1.92.0+`**. That floor stays above `rmcp 3.15.x` (`1.88.0`), `opencode-ai` (`1.88.0`), `opencode-pty` (`1.90.0`), and `alacritty_terminal` (`1.85.0`).
* **Crate isolation rules:**
  * `duckdb` (not `duckdb-rs`): isolate `bundled` feature (C++ build, `httpfs`/OpenSSL collision).
  * `rustls 0.23.x` workspace-wide; CI `cargo tree` blocks `openssl-sys`. `livekit-webrtc` stays default-off (`collab-livekit`) and needs `LK_CUSTOM_WEBRTC` offline.
  * `sherpa-onnx 2.0.4` and `Kokoro-82M`: upstream CMake has no single `-DSHERPA_ONNX_ENABLE_ESPEAK=OFF` switch. Build STT/VAD-only and verify archive symbols for zero `GPL-3.0` `espeak-ng` linkage.
  * `harper-core` (`Apache-2.0`): powers `srx-lint`. Never bundle copyrighted ASD-STE100 dictionary files.
  * `z3 0.25.x` / `z3-sys 0.14.x`: use `vendored` or system `libz3`; never enable `gh-release` offline.
  * `baml-bridge`: pre-warm `$BAML_HOME/bridges` via `ensure_library_cached()?` and set `BAML_BRIDGE_DISABLE_DOWNLOAD=1`.
  * `wasmtime 48.0.x` LTS: execute verified `.wasm`/`SKILL.md` from immutable CAS FDs.
  * `ort = "=2.0.0-rc.15"` pinned inside `srx-onnx`; `rmcp 3.15.x` behind `srx-mcp` (zero `DbIntrospect`).
  * `sqlite-vec 0.1.10-alpha` and `tantivy 0.27.x` (`unsafe mmap`) stay isolated in `srx-index`.
  * `gix 0.90/0.91` (`default-features = false`) handles reads; `git`/`jj` CLI owns writes (`jj-lib =0.48.x` optional).
* **Three CI supply-chain gates:** `cargo-deny`, `cargo-about` + non-Cargo SBOM (including `ring` and `libsqlite3-sys`), and external binary/weight/dictionary manifest policy.

#### 11. Unified User-Facing Models
* **Three orthogonal control axes:** `AutonomyMode` (`Manual`, `PairXp`, `SupervisedWave`, `DarkFactory`) × `SandboxTier` (`Tier1MicroVm`, `Tier2OsSandbox`, `Tier3WorktreeOnly`) × `EgressTier` (`AirgapLocal`, `LanVpnMesh`, `InternetRelay`). Hard-block `DarkFactory × Tier3WorktreeOnly` without per-session override.
* **Four-layer undo:** `Keystroke Undo` -> `File/Turn Snapshot` -> `Holistic Checkpoint` -> `VCS Commit / Op-Log`.
* **Repo layout:** `AGENTS.md` + `.srx/` (settings, `.srx/taste.md`, `.srx/ste-glossary.toml`, specs, one-way `kagent` export) + lazy `SKILL.md` (`srx skills get <topic>`).
* **Six authoring options:** `SKILL.md` | `MCP` | `ACP` | `WASI 0.3` | `wasmCloud` | `psychoscript`.

---

### Six Pass-2 TRIZ Contradictions

| # | Contradiction | Pattern | Mechanism | Trade-off |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Local Zero-Daemon Simplicity vs. CNCF Scale-Out | Extraction + Intermediary | Keep `srxd` (`<50 MB` idle) on 9 local traits; isolate `kube-rs`/`async-nats`/`SPIFFE` in `srx-cluster` (`cargo tree` wall). | Extra RPC hop and eventual-consistency mapping. |
| 2 | Formal Proof Rigor vs. Rapid Iteration | Segmentation + Preliminary Action | Split `srx-verify` into 3 cached lanes (`VerifyLane 0 <200 ms` incl. `srx-lint`, `VerifyLane 1` sec, `VerifyLane 2` min+/Argo). | Transitive invalidation risk and late merge rejections. |
| 3 | Local Distillation vs. Privacy and VRAM | Inversion + Dynamics | 3-stage offline pipeline: sanitized JSONL -> dynamic GPU lease broker (`Unsloth` core/`Axolotl`/`TRL`) -> `sigstore` eval-gated promotion. | Batch cadence and reload delay after eviction. |
| 4 | Always-On Voice and A11y vs. PTY/GPU Speed | Segmentation + Cushioning | Double-buffer `AccessKit` at `10–15 Hz`; keep CPU `Silero VAD` resident; lazy-wake `Parakeet`/`Kokoro`; gate destructive actions. | First-utterance wake delay and extra confirm step. |
| 5 | Tool Proliferation vs. One Policy Plane | Intermediary + Extraction | Single `AgentPolicyGate` hop -> `Credential Injector` -> upstream; `sigstore` MCP cache; 50–100 token progressive stubs. | Proxy hop latency and `Cedar` authoring work. |
| 6 | Persistent DB Branches vs. Disposable Workers | Cheap Dispensables + Segmentation | Shared base seed + worktree deltas (`Dolt`, SQLite, `Neon`), two-phase `HolisticCheckpoint`, idle DB exit, orphan GC. | Respawn delay and `DoltgreSQL` C-extension gaps. |

---

### Refined 16-Track Ideal Final Result (IFR)

One `<50 MB` idle-RSS Rust kernel serves all 16 tracks through one typed contract plane. That plane covers `Cedar`, single-hop `AgentPolicyGate`, `sigstore`, `ChangeId` checkpoints, egress proxy, `AdeSpanEvent`, and ASD-STE100 checks. Every high-memory, GPU-bound, or specialized capability executes on demand inside lease-bound, OS-confined, content-addressed disposable workers. Outputs are cached, verified, and rolled back beside code, while append-only audit, breaker, oracle, and attestation ledgers stay monotonic. Users scale compute, proof rigor, and cluster bursts to match task risk, then reclaim all RAM and VRAM when work stops.

---

## Goals vs. Non-Goals

### Full-Vision Goals
* One pure-Rust `Apache-2.0` runtime: `srxd`, crash-surviving `srx-pty`, isolated `srx-oracle`, and lazy workers (see [architecture.md](./architecture.md) for all `44` crates and binaries).
* Six client surfaces use one framed `srx-proto` contract: `CLI`/`TUI` (`srx`/`srx-tui`) and desktop `GUI` (`srx-ui` on `gpui`, `ADR-0001`). It also covers `Web` (`srx-web` DOM + Canvas2D PTY), unified `Mobile`/`Tablet` (`srx-mobile` + `srx-kit::breakpoints`), and `TV` (`srx-kit::tv`, `srx-ui --kiosk-tv`, `srx-web?mode=tv`).
* Native Git 3.0 (`SHA-1`/`SHA-256`/`reftable`), `ChangeId`, CoW worktrees, single-lease SQLite DAGs, and Refinery merge queue.
* `cvc5`-checked `Cedar` policies, OS confinement, credential-injecting proxy, blind holdouts, `Bucket D`/`N`, `two-halves` liveness, `TrustRank × ActionRisk`, and 5 breakers.
* Built-in `iroh` P2P/CRDT/A/V collab, local voice with safety gates, local LLM routing, offline LoRA distillation, `srx-lint`, and optional CNCF burst.
* Full automated tests across every crate: unit, render-count, `proptest`, `bolero`, `tear`/`turmoil` DST, `Miri`, and headless UI checks.

### Hard Structural Non-Goals
* Zero copied code, prompts, templates, or verbatim schemas from incompatible or all-rights-reserved repos (including `omo` and copyrighted ASD-STE100 dictionaries).
* Zero mandatory Kubernetes, Docker, `NATS`, `SPIRE`, `Envoy`, or `Prometheus` on solo laptops.
* Zero bearer secrets in child env vars or plaintext `0600` files.
* Zero unverified agent auto-merges or `ForcePush` bypasses.
* Zero default-on telemetry or mandatory SaaS accounts.
* Zero v1 release slicing during Full Vision Induction.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pure-Rust `Apache-2.0` core (`srxd` target `<50 MB` idle RSS, zero Electron or Node runtime); 44-crate modular workspace with isolated lazy workers; `cvc5`-checked `Cedar` policy engine; blind-holdout `srx-oracle` verification outside `srx-verify`; native Git 3.0 (`ChangeId`, `reftable`, CoW worktrees); zero-K8s-tax solo laptop baseline with nine local-default traits. |
| **Weaknesses** | Pre-ADE codebase (`0.0.1`) with unproven cold-start and idle RSS benchmarks until Checkpoint `0B`; high Rust compile cost (`gpui`, `wasmtime`, `tree-sitter`, optional `libwebrtc`); small initial extension ecosystem relative to VS Code and Open VSX; macOS Seatbelt remains a best-effort Tier 2 guardrail without Linux Landlock parity; solo maintainer bus factor until external contributors join. |
| **Opportunities** | Rising enterprise demand for `AirgapLocal` agentic coding after high-severity rival CVEs (`CVE-2025-54135`, `CVE-2026-50548`, `CVE-2026-25725`, `CVE-2026-19592`); developer fatigue from Electron RAM overhead (`234-1,674 MiB` RSS) and SaaS seat sprawl; open-protocol momentum (`MCP`, `ACP`, `LSP`, `SCIP`, `WASI 0.3`, `SKILL.md`); clean-room capture of displaced OSS users after Continue Dev archival and Warp license split. |
| **Threats** | Rapid vertical integration by well-funded incumbents (Anysphere/Cursor acquiring Graphite and Continue, Anthropic Claude Code, OpenAI Codex CLI); shifting `gpui`, `rune`, or `wasmtime` APIs forcing fork maintenance; upstream model-provider API restrictions blocking BYO-subscription ACP paths; supply-chain compromises in external packages or downloaded weights; local LLM quality lagging frontier cloud models on multi-file refactors. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Position `AirgapLocal`, `Apache-2.0` license transparency, and `cvc5`-checked `Cedar` confinement directly at security-sensitive teams fleeing cloud-indexed Electron forks.
* **WO (Weaknesses + Opportunities):** Ship zero-config `srx` CLI/TUI, `SKILL.md`, and `MCP`/`ACP` compatibility early so developers adopt Sharbh workflows before native plugin marketplaces mature.
* **ST (Strengths + Threats):** Isolate fast-moving dependencies (`gpui`, `loro`, `opencode-ai`, `wasmtime`) behind first-party traits and `ADR-0001` through `ADR-0008` exit triggers to absorb upstream churn.
* **WT (Weaknesses + Threats):** Freeze `v0.1.0` around Checkpoint `0A-0F` essentials with deterministic `cargo xtask` CI gates and publish reproducible `ADEMark` benchmarks before expanding optional surface scope.

---

## Porter's Five Forces Analysis

| Force | Rating | Market Evidence | Sharbh Counter-Measure |
| :--- | :--- | :--- | :--- |
| **Threat of New Entrants** | High | Low barrier for thin Electron, TypeScript, or Python agent wrappers; 458 tools already cataloged in `dossiers/README.md`. | Build a deep pure-Rust kernel moat (`srx-pty`, `srx-oracle`, `Cedar`+`cvc5`, four-DB SQLite split, six unified client surfaces) that thin wrappers cannot match. |
| **Bargaining Power of Buyers** | High | Developers switch editors rapidly, expect free local tiers, and reject opaque SaaS lock-in or surprise token bills. | Keep core `Apache-2.0`, zero mandatory accounts, zero default telemetry, local-first `AirgapLocal`, and transparent BYOK or local model routing. |
| **Bargaining Power of Suppliers** | High | Frontier coding quality concentrates in a small set of closed model vendors (Anthropic, OpenAI, Google) controlling pricing and rate limits. | Abstract model access behind `srx-llm` (`opencode-ai`, `genai`, `mistral.rs`, `llama-server`, `mlx-lm`), monotonic KV-cache reuse, and local LoRA distillation. |
| **Threat of Substitutes** | High | Classic editors (`Neovim`, `Zed`, `VS Code`), standalone CLIs (`Codex`, `Claude Code`), and cloud sandboxes solve subsets of the workflow. | Unify terminal, editor, worktree DAG, `Refinery` queue, and blind oracle into one `<50 MB` daemon while preserving `ACP`/`MCP` escape hatches. |
| **Competitive Rivalry** | Very High | Cursor, Windsurf, Claude Code, Codex CLI, OpenCode, Orca, and Zed ship weekly features and compete aggressively on latency and UX. | Differentiate on provable safety (`Cedar`, `srx-oracle`), pure-Rust RSS budgets, strict ASD-STE100 specs, and full six-surface parity (`CLI`, `TUI`, `GUI`, `Web`, `Mobile`/`Tablet`, `TV`). |

---

## Competitive Positioning and Unit Economics (TCO)

Note: Exact commercial seat pricing fluctuates frequently and is marked `Undisclosed` where primary sources inside this repo do not pin a fixed price. Idle RSS marked `Unmeasured` stays unbenchmarked until Sharbh Checkpoint `0B` runs on shared hardware.

| Tool / Platform | Idle RSS / Footprint | Pricing / TCO Model | Offline / Air-Gap | License | Verification & Security | Primary Surfaces |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Sharbh** (target) | `<50 MB` `srxd` (`<15 MB` `srx-pty`) target | `Apache-2.0` free core (`BYOK` or local weights); optional Enterprise licensing in [business.md](./business.md) | `AirgapLocal` default | `Apache-2.0` core | `Cedar`+`cvc5`, uniform OS sandbox, blind `srx-oracle`, 3 lanes | 6 (`CLI`, `TUI`, `GUI`, `Web`, `Mobile`/`Tablet`, `TV`) |
| **Cursor** | `Unmeasured` (Electron/`Code - OSS` fork) | Commercial subscription tiers (`Undisclosed`) | Cloud-coupled index & agents | Proprietary | Prompt-era CVEs (`CurXecute`, `DuneSlide`); dotfile/sandbox fixes added | `IDE`, `CLI`, `TUI`, `Web`, `iOS` beta |
| **Claude Code** | `Unmeasured` (Bun binary + optional Node ACP) | Commercial Anthropic API / subscription (`Undisclosed`) | Requires Anthropic cloud API | Proprietary (`claude-agent-acp` `Apache-2.0`) | Shell-only `bwrap`/`Seatbelt`; native tools/MCP outside kernel wrapper | `CLI`, `TUI`, `Desktop`, `IDE`, `Web`, `Mobile` |
| **Codex CLI** | `Unmeasured` (pure Rust `codex-rs`) | OSS CLI; OpenAI API / ChatGPT tiers (`Undisclosed`) | Primary flow targets OpenAI API | `Apache-2.0` CLI | `bwrap`+`Landlock`/`Seatbelt`; `CVE-2026-19592` hardened via `--trust` | `CLI`, `TUI`, `Desktop`, `IDE`, `Web` |
| **Windsurf** | `Unmeasured` (Electron IDE fork) | Commercial subscription tiers (`Undisclosed`) | Cloud-coupled Cascade/indexing | Proprietary | See [windsurf dossier](../dossiers/windsurf/README.md) | `IDE`, `Desktop` |
| **Zed** | `176 MiB` footprint / `228 MiB` RSS (90 s M1 Max ref) | OSS editor; optional hosted AI/collab tiers (`Undisclosed`) | Local editor works offline | `GPL-3.0` / `AGPL-3.0` components (`Disqualified` for core link) | High-speed Rust GPU editor; limited multi-worktree factory | `Desktop GUI`, `IDE` |
| **Orca** | Electron `45.6.1` + `~124 MiB` macOS helper | `MIT` client; private `orca-cloud` connectors | Local worktrees; cloud relay optional | `MIT` (`orca-cloud` private) | Default Full Access chat mode; fail-open POSIX-only Claude hook | `CLI`, `Desktop GUI`, `Web`, `Mobile`/`Tablet` |
| **OpenCode** | `Unmeasured` (TS/Bun server + 4 Rust workspaces) | `MIT` core; BYOK 38 providers | Works with local model endpoints | `MIT` | Lattice policy (does not sandbox plugins); no LSP runtime in `v2.6.4` | `CLI`, `TUI`, `Desktop GUI`, `Web`, `Mobile` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Rival Friction | Switching Cost / Lock-In Trap | Sharbh Adoption Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Solo Staff Engineer** | Ship multi-file refactors rapidly with low RAM overhead and zero surprise breakages. | Electron RAM bloat (`234-1,674 MiB`), context drift, and silent edits outside scope. | Muscle memory on keybindings (`VS Code`, `Vim`), dotfiles, and prompt recipes. | Drop-in `AGENTS.md`, `SKILL.md`, `MCP`, and `<50 MB` `srxd` with instant `srx-tui` SSH start. |
| **Enterprise Air-Gapped Team** | Run auditable coding agents inside strict zero-egress, compliance-bound repos. | Cloud Merkle indexing, untrusted repo hooks (`CVE-2025-59536`), and plaintext `0600` secrets. | Existing SSO/SCIM contracts, cloud admin dashboards, and proprietary PR bots. | `AirgapLocal` default, host credential-injecting proxy, Z3-checked `Cedar`, and `srx-audit.db` hash chain. |
| **Parallel Agent Fleet Operator** | Orchestrate 5-20 concurrent isolated worktrees and land verified merges without babysitting. | No local merge queue, process crashes killing PTYs, and manual conflict triage. | Custom `tmux`/shell scripts, `orca.yaml` recipes, or GitHub-only PR automation. | CoW worktrees (`clonefile`/`FICLONE`), single-lease SQLite DAG, `Refinery` queue, and crash-surviving `srx-pty`. |
| **Open-Source Maintainer** | Review PRs and enforce license, security, and style quality with minimal CI cost. | Noisy AI PR comments, copyleft contamination risk, and opaque verification verdicts. | GitHub Actions YAML debt, repository rulesets, and contributor tooling habits. | Pure-Rust `cargo xtask` checks, `srx-oracle` blind holdouts, `srx-lint` STE-100 rules, and `Apache-2.0` licensing. |

---

## STRIDE Threat Model Summary

| STRIDE Category | Primary Threat Vector | Controlling Components | Key Mitigation | Residual Risk |
| :--- | :--- | :--- | :--- | :--- |
| **Spoofing** | Same-UID `Tier 3` child impersonates `srxd` client or rogue P2P peer joins collab room. | `srxd`, `srx-pty`, `srx-collab` | `SO_PEERCRED` / `LOCAL_PEERCRED` + ephemeral FD-only tokens; OS-keyring daemon-to-shim secret; `iroh` Ed25519 keypairs. | OS kernel/root compromise or unsandboxed `Tier 3` without `ptrace` isolation. |
| **Tampering** | Indirect prompt injection rewrites `.srx/` rules, `mcp.json`, or `core.fsmonitor` hooks; TOCTOU plugin swap. | `srx-sandbox`, `srx-policy`, `srx-wasm`, `srx-vcs` | Read-only config trust roots; `GIT_CONFIG_NOSYSTEM=1` + empty hooks path; immutable CAS FD execution for verified `SKILL.md`/`.wasm`. | Zero-day Cranelift/JIT bugs or compromised upstream signed release keys. |
| **Repudiation** | Agent or plugin executes mutating commands, overrides gates, or deletes history without proof. | `srx-kernel`, `srx-audit.db` | Exclusive audit-writer task with `BEFORE UPDATE`/`BEFORE DELETE` triggers, `prev_row_hash` chain, and transactional outbox. | Human deletes entire local data directory outside external backup/replication. |
| **Information Disclosure** | Bearer secrets leak via child env vars, SSRF redirects, telemetry spans, or LoRA distillation traces. | `srx-proxy`, `srx-telemetry`, `srx-provenance` | Zero bearer keys in child env; `ScopedReverseProxy` + SSRF IP pinning; prompt capture OFF by default; hard taint drops (`secret_detected`, `pii_detected`, `holdout_derived`). | Novel custom secret formats evading regex and exact-match scrubbers. |
| **Denial of Service** | Unbounded PTY paste floods, SSE fan-out spikes, runaway agent retry loops, or GPU/VRAM exhaustion. | `srx-pty`, `srx-kernel`, Resource Lease Broker | Bounded write queues and byte+frame backpressure; 5 SQLite circuit breakers; host-wide RSS/VRAM lease eviction with 5 s soft unload. | Local hardware saturation from external unmanaged processes (IDE, Docker, browser). |
| **Elevation of Privilege** | Shell escape via symlink/mount flaw, double-masking confused deputy, or `Bucket N` overriding `Bucket D`. | `srx-sandbox`, `srx-policy`, `srx-oracle` | Uniform confinement across shell, file tools, MCP, and hooks; monotonic deny-wins (`cedar_allow && !cedar_forbid && opa_allow`); isolated `srx-oracle` mount namespace. | Shared-kernel Tier 2 exploits; human pasting holdout output back into agent prompts. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection Gate | Deterministic Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`srxd` crash during live PTY work** | High | Medium | Active daemon clients (shells must survive) | Peer socket EOF + `SessionManifest` health check | New `srxd` proves daemon-to-shim secret and reattaches live `srx-pty` peers without killing shells. |
| **SQLite writer contention or corruption** | High | Low | Task DAG state or audit ledger | Single-writer startup lock + `PRAGMA integrity_check` + hash chain | Separate 4-DB split prevents cross-domain contention; restore `VACUUM INTO` pre-migration backup. |
| **VRAM or RAM exhaustion under burst load** | Medium | High | Local LLM, LSP, and UI frame pacing | Linux PSI / macOS `memorystatus` + Resource Lease Broker | Issue 5 s soft unload ack; evict idle `srx-index`, then `srx-llm`, then paused `srx-verify`/`srx-wasm`. |
| **Blind holdout oracle leakage** | Critical | Low | Evaluation integrity across all runs | `AuthorView`/`AuditorView` `deny_unknown_fields` + pre/post hash check | Decrement probe cap pre-execution in `srx-oracle.db`; mark `read_only_verified = false` on mutation. |
| **Policy engine drift or unreachable OPA** | High | Medium | External MCP or egress tool calls | Single `AgentPolicyGate` hop + signed TTL cache check | Fail closed on unreachable `OPA`; retain Z3-checked `Cedar` `forbid` invariants unconditionally. |
| **Two-phase rollback split-brain** | High | Low | Worktree code, DB branch, and agent memory | `HolisticCheckpoint` `phase` field check on startup | Restore only `Committed` records; garbage-collect orphaned `Preparing`/`RollingBack` trees; never rewind audit DB. |
| **Malicious MCP or WASI supply-chain package** | Critical | Medium | Host filesystem, credentials, or repo | Offline/online `sigstore` pin check + `cargo-deny` + non-Cargo SBOM | Quarantine plugin; execute verified bundles only from immutable CAS FDs under `wasmtime` fuel/memory caps. |
| **Offline P2P relay or cluster network cut** | Medium | High | Remote collab, mobile push, or Argo bursts | Connectivity probe + 30 s `ADEMark` cut test | Degrade cleanly to `Local-Full` or `Degraded-Queued`; buffer encrypted `iroh` mailbox frames and telemetry locally. |

---

## Go-to-Market (GTM) Strategy

See the full master specification in [design/gtm.md](./gtm.md).

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo staff engineers, air-gapped enterprise teams, parallel agent fleet operators, OSS maintainers, and embedded systems architects. |
| **Positioning & Messaging** | Pure-Rust `Apache-2.0` 6-surface ADE delivering `<50 MB` `srxd` idle RSS target, `AirgapLocal` defaults, `cvc5`-checked `Cedar`, and blind `srx-oracle` checks. |
| **Distribution & Acquisition Channels** | Signed `Homebrew`, `cargo`, `winget`, GitHub Releases (`SHA256SUMS` + `sigstore`), `sharbh-fonts` cask, `sharbhdev.github.io/sharbh`, `sharbh.dev`, and `v0.3.0` `app.sharbh.dev`. |
| **Pricing, Packaging & Monetization** | Unconditional `Apache-2.0` core with zero feature walls, BYOK keyring routing, and local weights. Optional future enterprise support and managed relays remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-account bottom-up PLG install reading existing `AGENTS.md`, `SKILL.md`, and `MCP` configs, expanding to CoW worktrees, `Refinery`, and `iroh` mobile pairing. |
| **Ecosystem, Partnerships & Moats** | Trait-wrapped permissive `Foundation` crates, zero-lock-in `Interop` bridges, open protocols (`MCP`, `ACP`, `LSP`, `SCIP`, `WASI 0.3`), and pure-Rust runtime moat. |
| **Retention, Expansion & Risks** | Pre-ADE `0.0.1` credibility gap, VS Code extension breadth, and incumbent bundling (`Cursor`, `Claude Code`, `Codex`) require proof-backed `ADEMark` launches. |

### Sharbh Execution Playbook

* **Lead with verifiable proof:** Gate every public performance and adoption claim behind reproducible `ADEMark` runs at `Checkpoint 0B` and release-gated `design/roadmap.md` milestones.
* **Lower switching friction to zero:** Reuse repository `AGENTS.md`, `SKILL.md`, `MCP`, `ACP`, and `LSP` configurations on day one while enforcing fail-closed `Cedar` boundaries.
* **Protect license and privacy trust:** Keep Sharbh core `Apache-2.0` with zero mandatory accounts, zero default telemetry, and `cargo deny` enforcement across all 44 planned crates.

---

## Alternatives Weighed

| Rejected / Disqualified Path | Reason |
| :--- | :--- |
| Electron/TS/Bun cores (`Tabby`, `Orca`, `OpenCode` core, `VS Code` forks) | Idle footprints (`234–741 MiB+`, `1,674 MiB` RSS) break `<50 MB` daemon budgets and add patched npm debt. |
| `LiteLLM` | Repeated 2026 compromises (`v1.82.7`/`v1.82.8`, `v1.107.0`) and CVEs (`CVE-2026-42271`, `CVE-2026-42208`). |
| `CodeQL` | Proprietary engine restricts free automated CI to OSI OSS repos on GitHub.com. |
| `Smithery` | Legacy proxy shut down; CLI is `AGPL-3.0`. |
| `Renovate` / `bacon` / `unsloth_cli` | `AGPL-3.0` incompatible with `Apache-2.0`. |
| `Piper TTS` / `espeak-ng` | `GPL-3.0-or-later` copyleft; excluded from builds. |
| `ste_checker` (`BlueOak-1.0.0`) | Outside Sharbh's Cargo license allowlist; superseded by `srx-lint` on `Apache-2.0` `harper-core`. |
| Restricted `LiveKit` turn-detection weights | License restricts weights to LiveKit Agents only. |
| `DoltgreSQL` as full Postgres drop-in | Go rewrite cannot load C `.so` extensions (`PostGIS`, `pgcrypto`, `pgvector`). |
| `agentgateway` as embedded crate | Binary-only on GitHub, not on `crates.io`. |
| Direct `kube-rs`/`async-nats` in `srxd` | Violates zero-K8s-tax solo builds (`cargo tree` gate). |
| Single shared SQLite DB | Causes `SQLITE_BUSY`, breaks `srx-oracle` isolation, and mixes cache with ledger state. |
| `Vec<String>` buffer (`RSCode`) | Contributes to 20 MB / 300k-line syntax cutoff. |
| `opencode/packages/desktop` no-test ban | Rule 7 forbids automated tests across 76 crates. |
| Unstructured Python monoliths and hand-rolled crypto | 1.17M LOC Python cycle, 13 submodule DBs, non-constant-time crypto. |
| Orca JS-VT/Rust-PTY split and Full Access default | Cross-language IPC failure modes across 75 protocol versions and fail-open hooks. |
| Other disqualifications | `Crush` (`FSL-1.1-MIT`), `Taskmaster` (`Commons Clause`), `Restate` (`BSL-1.1`), `Creusot`/`Rocq` (`LGPL-2.1`), `CBMC` (`BSD-4-Clause`), `Google Jules`/`Firebase Studio` (shutdown), `Vanna`/`LSIF`/`stack-graphs` (archived), `Nightmail` (out of scope). |

---

## Key Decisions and Staging for Next Steps

### Seven Frozen ADR Decisions (Ready for `/egm-draft`)

All 7 gates are **Accepted** in [adr/README.md](../adr/README.md). Each ADR hides its crate behind an internal trait and records trade-offs, first-party fork paths, and future enhancements:

| # | ADR Decision | Chosen Stack | Blocked Spec | Exit Trigger |
| :--- | :--- | :--- | :--- | :--- |
| 1 | [ADR-0001: GPU UI Framework](../adr/0001-ui.md) | `gpui` (`Apache-2.0`, `0.2.x–0.3.x`) behind UDS RPC | Desktop client and `AccessKit` | `rune` publishes semver and `<10 min` fat-LTO builds. |
| 2 | [ADR-0002: CRDT Engine](../adr/0002-crdt.md) | `loro` (`MIT OR Apache-2.0`, Eg-walker) | `DeltaDB` and `srx-collab` | Exceeds `<40 MB` idle RSS or mandates Yjs wire bytes. |
| 3 | [ADR-0003: Local Search Backend](../adr/0003-search.md) | Bundled SQLite FTS5 (`srx-index.db`) | `srx-index` | FTS5 p95 `>50 ms` on 1M-file monorepo benchmark. |
| 4 | [ADR-0004: Text Buffer Line](../adr/0004-buffer.md) | `ropey 1.6.x` (`MIT`) + typed offsets | `srx-editor` | `ropey 2.0.0` stable + 60 days + `proptest` pass. |
| 5 | [ADR-0005: VT Parser Backend](../adr/0005-vt.md) | `alacritty_terminal 0.26.x` (opt `libghostty-vt`) | `srx-pty` `VtBackend` | Kitty gaps + audited prebuilt binaries without Zig. |
| 6 | [ADR-0006: Agent Runtime and Transport](../adr/0006-transport.md) | First-party loop + `opencode-ai` (`MIT`, 38 providers) | `srx-llm` and `srx-agent` | 90-day stall, relaxed `unsafe`, or bad dep license. |
| 7 | [ADR-0007: Extension and Policy Boundary](../adr/0007-sandbox.md) | `WASI 0.3` AOT (`v0.4.0`), `Cedar` + `cvc5` | `srx-wasm` (`psychoscript` cut) | Cranelift CVE or policy gap. |

### Staging Checklist for `/egm-draft`

1. **Wave-2 Goldfish audit (Complete):** Reconciled 4/4 cold reviews. Added STE-100, benchmark, token-saver, auth-rotation, Git/torrent collab, editor, and `opentunnel` dossiers (347 total). Converted §19 to Mermaid and indexed arXiv papers in `research/`.
2. **Freeze the 8 ADR gates (Complete):** Published [ADR-0001 through ADR-0008](../adr/README.md) with status `Accepted` and explicit exit triggers.
3. **Draft normative specs in strict ASD-STE100 Issue 9 (Complete):** Published and reconciled nine specifications in [specs/README.md](../specs/README.md):
   * `srx-proto`: framed UDS, `SO_PEERCRED`/`LOCAL_PEERCRED`/`LOCAL_PEERPID`/`LOCAL_PEERTOKEN`, FD-only tokens, daemon-to-shim secret, `SCM_RIGHTS` rings, typed offsets, OIDs, `VerificationEnvelope` (incl. `Unsupported`), `AdeSpanEvent`, distillation JSONL.
   * `srx-kernel`: Task DAG IR, 4-DB split, audit-writer task + outbox + hash chain, transactional idempotency, single-lease claiming, `HolisticCheckpoint` + orphan GC, 5 breaker thresholds, Resource Lease Broker.
   * `srx-sandbox` and `srx-policy`: `Cedar` schema, `@advice` middleware, `Cedar` deny-wins, scoped reverse proxy (plus opt-in local-CA mode), SSRF rules, zeroized `Argon2id` helper, `SandboxProvider` descriptors, `srx doctor`.
   * `srx-pty` and `srx-oracle`: 1-per-workspace-group cardinality, `SessionManifest` vs `prepareHandover`, `CMD_FENCED_WRITE`, APFS `link()` probe, `AuthorView`/`AuditorView`, pre-execution probe-cap decrement, `read_only_verified` + RO mounts.
   * `srx-cluster`: 9 local-default traits, `--no-default-features` and `--all-features` `cargo tree` gate, `srx-wit`, one-way `kagent` export, `SPIFFE` delegation, offline contract.
   * `srx-lint` and supply chain: `harper-core` rules, `.srx/ste-glossary.toml`, runtime dictionary flag, `cargo-deny`, and non-Cargo SBOM. Also external binary manifest, `DEFERRED.md`, `two-halves` fixtures, and CI hooks for `ADEMark`, `ADE-bench`, and `adebench`.
4. **Release slicing (Complete):** Published [roadmap.md](./roadmap.md) (`38 + 3 + 0 + 3 = 44` crates, `0A`/`0B`/`0C` self-hosting/`0D` Desktop/`0E` Mobile + Relay/`0F` Verify + Index + Oracle GA). Locked RSCode `Apache-2.0` reuse allowlist, 3-tier BYO CLI security, and `FencedSessionPivot`. `VERSION` remains `0.0.1` until development starts.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Concept Brief |
| :--- | :--- | :--- | :--- |
| [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | SWE-bench anchors repository-level coding-agent evaluation standards. |
| [`2512.01295`](https://arxiv.org/abs/2512.01295) | `adopt` | [security](../research/security.md) | Systems security foundations place explicit boundaries around agent tools. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies formally analyzable, fail-closed policy enforcement. |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | `adopt` | [editor](../research/editor.md) | Ropes ground immutable, low-allocation editor buffers. |
| [`RFC 9000`](https://www.rfc-editor.org/rfc/rfc9000) | `adopt` | [transport](../research/transport.md) | QUIC defines multiplexed encrypted transport across desktop and mobile clients. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | `adopt` | [decoding](../research/decoding.md) | `Cerberus` grounds entropy-gated adaptive parallel decoding for local inference. |
