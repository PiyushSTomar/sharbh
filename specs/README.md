# Sharbh Normative Crate Specifications Index

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Normative (Pre-Code Freeze)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [README](../README.md) | [Core Principles](../principles/README.md) | [Master Design](../design/architecture.md) | [Feature Specs](../features/README.md) | [ADR Index](../adr/README.md) | [Design Index](../dossiers/README.md) | [Workspace Rules](../AGENTS.md)

<!-- srx:sync:start:specs_index_summary -->
* **Version:** `0.0.1` | **Normative Specs:** 10 | **Planned Crates:** `44` (`38 + 3 + 0 + 3 = 44`) | **Workspace Members:** 44
<!-- srx:sync:end:specs_index_summary -->

This folder holds ten normative specifications (nine Track A pure-Rust crate specs and one excluded Track B compiler spec). Each document defines crate boundaries, interfaces, wire or storage contracts, security invariants, and verification gates.

---

## 1. Normative Specification Catalog

| Spec | Owned Crates and Binaries | Frozen ADRs | Primary Scope |
| :--- | :--- | :--- | :--- |
| [proto.md](./proto.md) | `srx-proto`, `srx-proto-sys`, `srx-wit` | `ADR-0004`, `ADR-0006`, `ADR-0007` | Framed `postcard` RPC, HMAC challenge-response, `SCM_RIGHTS` rings, typed `u64` offsets, `Oid`, `Sha384Digest`, `VerificationEnvelope`, `WASI 0.3` WIT. |
| [kernel.md](./kernel.md) | `srxd`, `srx-kernel`, `srx-store`, `srx-sys` | `ADR-0002`, `ADR-0003`, `ADR-0006`, `ADR-0007` | `<50 MiB` kernel, Task DAG IR, `srx-kernel.db` + `srx-audit.db` DDL, `ConfigLayer`, leases, `HolisticCheckpoint`, 5 breakers, broker, inbox. |
| [sandbox.md](./sandbox.md) | `srx-sandbox`, `srx-sandbox-sys`, `srx-policy`, `srx-wasm` (`v0.4.0`) | `ADR-0007` | Three control axes, `Cedar` (4 presets, 8 invariants), `srx-jail`, OS confinement, `ScopedReverseProxy`, flat `PreviewProxy`, deferred `WASI 0.3`. |
| [pty.md](./pty.md) | `srx-pty`, `srx-pty-sys`, `srx-oracle` | `ADR-0005`, `ADR-0007` | Persistent mux, clean-room `srx-pty-sys`, `VtBackendFactory`, hardened `OSC`, two-stage `srx-oracle`. |
| [compute.md](./compute.md) | `srx-remote`, `srx-cluster`, `srx-telemetry`, `srx-mcp` | `ADR-0006`, `ADR-0007` | `russh` SSH pools, TTL VMs, slim `K8sJobTarget`, pure-Rust Two-Class telemetry, `srx-mcp` (`rmcp`, zero `DbIntrospect`). |
| [agent.md](./agent.md) | `srx-agent`, `srx-llm`, `srx-index`, `srx-index-sys`, `srx-onnx`, `srx-dream`, `srx-debug`, `srx-bots` (`v0.2.0`) | `ADR-0003`, `ADR-0006`, `ADR-0007` | Agent loop, 3-tier BYO CLI interop, `FencedSessionPivot`, two-tier `srx-proxy`, pure CQRS `srx-index.db`, `srx-onnx` (`ort = "=2.0.0-rc.15"`), staged `/taste`, opt-in `/debug`, pure-Rust `srx-bots`. |
| [collab.md](./collab.md) | `srx-vcs`, `srx-collab`, `srx-voice` (`v0.4.0`), `srx-relay` (`v0.1.0` `0E`) | `ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0016` | Git 3.0 (`gix 0.90/0.91` `default-features = false`), Windows ReFS CoW, lazy `srx-relay bridge` + push, `loro 1.20` (`MIT`), per-peer COBs, `iroh 1.7` + `iroh-blobs 0.105` + opt-in `blob-bt` (`BEP 52`), `srx-vad`/`srx-speech`, `loqui-g2p`. |
| [surfaces.md](./surfaces.md) | `srx`, `srx-tui`, `srx-ui`, `srx-kit`, `srx-drive`, `srx-editor`, `srx-mobile` (`v0.1.0` `0E`), `srx-webview` (`v0.2.0`), `srx-design` (`v0.2.0`), `srx-web` (`v0.3.0`), `srx-computer` (`v0.4.0`), `srx-icons` | `ADR-0001`, `ADR-0002`, `ADR-0004`, `ADR-0005`, `ADR-0007` | Six surfaces via unified `srx-mobile` + `srx-kit::{breakpoints,tv}`, `v0.1.0` 3-OS Desktop + Mobile GA, audited RSCode `Apache-2.0` ports, lazy `srx-webview`, `srx-computer` AX/UIAutomation/AT-SPI, DOM+Canvas2D `srx-web`, `gpui`, `Ratatui`, `Apache-2.0` vector IR (`srx-icons`). |
| [verify.md](./verify.md) | `srx-verify`, `srx-lint`, CI gates | `ADR-0003`, `ADR-0004`, `ADR-0007` | `VerifyLane 0/1/2`, `Bucket D`/`N`, `AssuranceRank`, `harper-core` STE-100 lint, `DEFERRED.md`, SBOM, `sigstore`. |
| [sn.md](./sn.md) | `srx-sn` (excluded Track B) | `ADR-0009` | Wave 0 `.sn` grammar subset, typed SSA IR, strict ISO C11 lowering, `ModuleSeam`, harness-side `edit-CAS` YAML/JSONL, CLI contract, and `OQ-1`–`OQ-4` resolutions. |

---

## 2. Workspace Dependency DAG and Isolation Walls

```mermaid
flowchart TD
    Proto["srx-proto (no_std+alloc), srx-wit"]
    ProtoSys["srx-proto-sys (Windows/OS FFI leaf)"]
    Policy["srx-policy (Cedar, TrustRank, SecretMatcher)"]
    Core["srx-kernel, srx-store, srx-sys (Zero LLM, K8s, UI)"]
    Daemon["srxd (under 50 MiB idle RSS)"]
    Sandbox["srx-sandbox facade, srx-sandbox-sys (srx-jail, srx-proxy)"]
    Wasm["srx-wasm (v0.4.0 WASI 0.3 AOT)"]
    Pty["srx-pty, srx-pty-sys, srx-oracle (OS Peers)"]
    Vcs["srx-vcs (gix 0.90/0.91 default-features=false + Git 3.0)"]
    Collab["srx-collab (iroh 1.7, iroh-blobs 0.105, loro 1.20 MIT, opt-in blob-bt)"]
    Relay["srx-relay (iroh-relay 1.4.2, v0.4.0 blind mailboxes)"]
    Voice["srx-voice (v0.4.0 srx-vad + disposable srx-speech)"]
    Mcp["srx-mcp (rmcp 3.15.x)"]
    Onnx["srx-onnx (single ort =2.0.0-rc.15 pin)"]
    Agent["srx-agent, srx-dream, srx-debug, srx-bots (v0.2.0)"]
    IndexLlm["srx-index, srx-index-sys, srx-llm"]
    Compute["srx-remote, srx-cluster (K8s Wall), srx-telemetry"]
    Lint["srx-lint (pure leaf, harper-core)"]
    Verify["srx-verify (Lane 0, 1, 2 + cvc5)"]
    Webview["srx-webview (v0.2.0 out-of-process browser wall)"]
    Computer["srx-computer (v0.4.0 3-OS AX/UIAutomation/AT-SPI)"]
    Libs["Shared Libs: srx-editor, srx-kit (breakpoints, tv), srx-icons, srx-design (v0.2.0)"]
    Drive["srx-drive (dev/CI UDS harness, excluded from release)"]
    Apps["6 Surfaces (5 Crates): srx, srx-tui, srx-ui, srx-web, srx-mobile"]

    ProtoSys --> Proto
    Policy --> Proto
    Core --> Proto
    Core --> Policy
    Daemon --> Core
    Daemon --> Sandbox
    Sandbox --> Proto
    Sandbox --> Policy
    Wasm --> Proto
    Wasm --> Policy
    Daemon -.->|"IPC"| Wasm
    Agent -.->|"IPC"| Wasm
    Pty --> Proto
    Vcs --> Proto
    Collab --> Proto
    Collab --> Vcs
    Collab -.->|"IPC"| Daemon
    Relay --> Proto
    Voice --> Proto
    Voice --> Onnx
    Voice -.->|"IPC"| Daemon
    Mcp --> Proto
    Mcp --> Policy
    IndexLlm --> Proto
    IndexLlm --> Onnx
    IndexLlm -.->|"IPC"| Daemon
    Agent --> Proto
    Agent --> Mcp
    Agent -.->|"IPC"| IndexLlm
    Agent -.->|"IPC"| Daemon
    Agent -.->|"IPC"| Sandbox
    Agent -.->|"IPC"| Pty
    Agent -.->|"IPC"| Wasm
    Agent --> Vcs
    Compute --> Proto
    Compute --> Policy
    Compute -.->|"IPC"| Daemon
    Verify --> Proto
    Verify --> Lint
    Verify -.->|"IPC"| Sandbox
    Verify -.->|"IPC"| Pty
    Libs --> Proto
    Webview --> Proto
    Webview -.->|"IPC"| Daemon
    Computer --> Proto
    Computer -.->|"IPC"| Daemon
    Drive --> Proto
    Drive --> Libs
    Apps --> Proto
    Apps --> Libs
    Apps -.->|"IPC"| Daemon
    Apps -.->|"IPC"| Compute
```

Note: `srxd` links only the `srx-sandbox` supervisor facade (`srx-proxy` and `srx-jail` deps stay behind `required-features` bin flags). `wasmtime`, `argon2`, `rustls`, and `Firecracker` never enter `cargo tree -p srxd --no-default-features`. `srx-webview` (`v0.2.0`) keeps `libwebkit*`, `libgtk*`, and `WebView2` completely outside `srx-ui`. `srx-bots` (`v0.2.0`) isolates webhooks and bridges. `srx-computer` (`v0.4.0`) isolates 3-OS accessibility APIs. Only opt-in `srx-editor` uses `srx-lint`; `srx-design` (`v0.2.0`) invokes `srx-webview` and `srx-debug` over `srx-proto` IPC. Dashed arrows denote IPC; solid arrows denote Cargo edges.

---

## 3. Workspace Build Baseline

* **Toolchain:** Rust Edition `2024`, Cargo resolver `3`, latest stable `1.100.x`, rolling MSRV `1.92.0+`.
* **Safety and TLS:** Pure-Rust core crates set `#![forbid(unsafe_code)]`. Narrow `#![deny(unsafe_code)]` FFI leaves apply to `srx-proto-sys` (Windows gaps), `srx-sandbox-sys`, `srx-sys`, and `srx-onnx`. They also cover `srx-mobile` (`#[unsafe(no_mangle)]` `extern "C"` shims), `srx-ui` OS bridges, and optional `srx-pty` `ghostty-vt`. Use `rustls` only and forbid `openssl-sys` via `cargo tree`.
* **License allowlist:** Permit only `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, and `Apache-2.0 WITH LLVM-exception`. Allow `CC-BY-4.0` for docs and external weights with attribution. Allow `Unicode-3.0` strictly for transitive data-table crates with `NOTICE` attribution. `MPL-2.0` (`UniFFI`, `cbindgen`) is forbidden.
* **Compile-time walls:** CI runs `cargo tree --no-default-features` and `--all-features` on `srx-proto`, `srxd`, `srx-kernel`, `srx-store`, and `srx-vcs`. Zero `kube`, `k8s-openapi`, `async-nats`, `spiffe`, `openssl-sys`, LLM, or UI crates may enter those trees.
* **Sensible defaults:** Every binary starts safely with zero `.srx/` files, zero Docker, and zero cloud accounts. Project configs at committed `HEAD` never weaken user security.

---

## 4. EGM Cold-Review Audit Ledger

Wave 2 ran seven cold-context EGM Goldfish auditors against all nine specifications. All deduplicated `P0` and `P1` findings were reconciled before publication:

| Auditor | Focus | Key Reconciled Findings | Status |
| :--- | :--- | :--- | :--- |
| `egm-comprehension` | Cold-reader clarity | Expanded `ADE`; added Shared Glossary and Acronyms table; separated `SandboxTier 1/2/3` from `VerifyLane 0/1/2`. | Reconciled |
| `egm-style` | ASD-STE100 Issue 9 | Removed decorative adverbs (`cleanly`, `graceful`, `physically`); standardized `AirgapLocal`/`LanVpnMesh`/`InternetRelay`; fixed `agent.md` fence tag. | Reconciled |
| `egm-design` | Architecture and security | Fixed `PR_SET_PDEATHSIG(SIGKILL)` handover kill bug; capped handshake frames at `4 KiB`; replaced raw `ReconnectSecret` with HMAC-SHA256 challenge-response; fixed `Cedar` schema holes; disabled `BEP 14` in `AirgapLocal`; fixed `MCP Apps` CSP; replaced `ade.*`/`Ade::Peer` with `srx.*`/`Srx::Peer`. | Reconciled |
| `egm-zoom-out` | Minimalism and reuse | Deduplicated `VerificationEnvelope`, `PolicyEngine`, `LocalIpcTransport`, `ConfigLayer`, and `SessionManifest` vs `TransferManifest`; split mutable tables out of `srx-audit.db`. | Reconciled |
| `egm-implementation-readiness` | Actionable contracts | Defined `RpcEnvelope`, `ClientHello`, `ServerHello`, `Reject`, `Ready`; fixed `IpcFd` on `LocalIpcTransport`; fixed `N-1` `postcard` `ext_bytes`; assigned single DDL owners and `*_ns: i64` UTC timestamps; derived `thiserror::Error` on all errors. | Reconciled |
| `egm-codebase-details` | Exact types and licenses | Removed `MPL-2.0` `UniFFI` in favor of pure `extern "C"` shims; removed `#[derive(Eq)]` from `f32` `StylusPoint`/`StylusStroke`; fixed `u64` offsets, `[u8; 32]` `Oid`, `[u8; 16]` IDs, `subtle::ConstantTimeEq`, `Sha384Digest`, and `PtcRuntime` ownership in `adr/0007-sandbox.md`. | Reconciled |
| `egm-structural` | DAG, headers, and tables | Fixed `specs/README.md` DAG (removed `Pty --> Kernel`, added missing edges and crates); synced `Frozen ADRs` column; normalized H1 titles and subheadings; removed stale `not yet authored` text in `kernel.md`; fixed `adr/README.md`. | Reconciled |

---

## 5. Shared Glossary and Acronyms

| Term | Definition |
| :--- | :--- |
| `ADE` | Agentic Development Environment; Sharbh integrates terminal, editor, VCS, agent loop, verification, and collaboration. |
| `EGM` | Elephant-Goldfish Model; stateful builder paired with cold-context reviewers. |
| `KAIROS` | Sleep-time background memory and index consolidation worker (`srx-dream`). |
| `Refinery` | Automated local merge queue that re-verifies candidate branches before integration. |
| `Bucket D` / `Bucket N` | Epistemic split between deterministic proofs (`Bucket D`) and probabilistic LLM outputs (`Bucket N`). |
| `two-halves` | Detector liveness check requiring one clean control pass and one planted positive detection. |
| `HolisticCheckpoint` | Two-phase commit linking VCS snapshot, DB branch, flat-log offset, and memory snapshot. |
| `hello tax` | Idle background prompt tokens sent on every LLM request before user input (`ADEMark` metric). |
| `PTC` | Programmatic Tool Calling; deferred `v0.4.0` batched multi-tool scripts run via `srx-wasm` (`psychoscript` cut). |
| `CaMeL` | Capability-mediated LLM isolation separating privileged planner and quarantined reader contexts. |
| `SoD` | Separation of Duties; quorum rule requiring independent actors across author and approver roles. |
| `SBPL` | Seatbelt Profile Language used by macOS sandbox confinement (`srx-sandbox`). |
| `BEL` / `ST` | Terminal escape terminators (`0x07` and `ESC \`) for `OSC` sequences. |
| `ESBT` | ESBT Sequence CRDT ([2607.28101v1](https://arxiv.org/abs/2607.28101v1)); separate from Event-Sourced Binary Trace replay logs. |
| `Zeta2` | Next-generation prompt-cache-aware edit prediction model format supported by `srx-llm`. |
| `VVAH` | Vulnerability Verification Agentic Harness executed read-only inside `srx-verify` `VerifyLane 2`. |
| `omo` | Oh-My-OpenAgent lineage (`SUL-1.0`, excluded source; clean-room concepts only). |
| `Rattle` | AI-targeted systems language supported as an optional `Interop` compiler target. |
| `Pantograph` | `leanprover/Pantograph` (`Apache-2.0`) Lean 4 machine-to-machine proof-search REPL used out-of-process in `VerifyLane 2`. |
| `OpenClaw` | External agent orchestrator (`MIT`, optional `Interop` target). |
| `SandboxTier 1/2/3` | OS confinement axis (`Tier1MicroVm`, `Tier2OsSandbox`, `Tier3WorktreeOnly`). |
| `VerifyLane 0/1/2` | Risk-tiered verification latency lanes (`Lane0` `<200 ms`, `Lane1` seconds, `Lane2` async). |
| `ByoExecutionTier` | Three-tier execution badge for native vs external CLI agents (`NativeCedar`, `ByoProxyInjected`, `ByoOAuthEscrow`). |
| `FencedSessionPivot` | Turn-boundary switch between structured `stream-json`/`ACP v2` Chat-UI and interactive `srx-pty --resume <id>`. |
| `HashAnchoredAnnotation` | Inline diff comment bound to `(file_path, base_oid, line_start..=line_end, line_blake3_prefix, trust_rank)`. |
| `AgentMode` | Closed four-value execution mode enum (`Build`, `Plan`, `General`, `Explore`). |
| `AvailabilityHold` | Non-fatal status recorded when optional scouts or subagents are unavailable offline (`AirgapLocal`). |
| `hyperplan` | Read-only two-stage swarm research and blind cold-context planning workflow (opt-in `--council` in `v0.2.0`). |
| `PlanOp` | Typed atomic mutation operation inside a `PlanProposalBatch` (`0x0133`). |

---

## 6. Unified Configuration File Map

Security, sandbox, egress, and budget keys follow the canonical `ConfigLayer` lattice defined in [kernel.md](./kernel.md): `BuiltIn (0) < UserGlobal (1) < TrustedRepoHead (2) < Cli (3) < OrgMdm (4)`. Repository configs load strictly from committed Git `HEAD` and obey tighten-only monotonicity against `UserGlobal`. `OrgMdm` loads from an OS root-owned file and obeys tighten-only monotonicity against lower layers.

| File Path | Owner Spec | Scope | Untrusted Repo Rule |
| :--- | :--- | :--- | :--- |
| `~/.config/srx/config.toml` | [kernel.md](./kernel.md) | User-global defaults (`telemetry.otlp.enabled`, IPC, budgets, `[aliases]`, `[presets.<name>]`, `[roles]`) | Operator-owned (`0600`) |
| `.srx/config.toml` (at `HEAD`) | [kernel.md](./kernel.md) | Shared repo preferences and tighten-only limits | Tighten-only for security |
| `.srx/policy.toml` (at `HEAD`) | [sandbox.md](./sandbox.md) | Repo `Cedar` overlay rules (`forbid` / `@advice` only) | Cannot loosen `UserGlobal` |
| `.srx/compute.toml` (at `HEAD`) | [compute.md](./compute.md) | Repo compute routing hints and platform constraints | Tighten-only; no host bypass |
| `.srx/pty.toml` (at `HEAD`) | [pty.md](./pty.md) | Repo terminal integration and `OSC` rules | Tighten-only |
| `.srx/oracle.toml` | [pty.md](./pty.md) | Holdout suite paths and probe caps | Operator-owned; repo blocked |
| `.srx/ste-glossary.toml` (at `HEAD`) | [verify.md](./verify.md) | Project ASD-STE100 Technical Names and Verbs | Additive terms only |
| OS `OrgMdm` (`/Library/Managed Preferences/dev.sharbh.policy.json`, `/etc/sharbh/org-mdm.json`, `C:\ProgramData\Sharbh\org-mdm.json`) | [kernel.md](./kernel.md) | Organization-managed policy overrides (`ConfigLayer::OrgMdm = 4`) | OS root-owned (`0644` or stricter); tighten-only for security |
| `$XDG_STATE_HOME/srx/ui-state.v1.json` | [surfaces.md](./surfaces.md) | Machine-local desktop geometry (`0600`, max `1 MiB`) | Never in `.srx/` |
| `$XDG_STATE_HOME/srx/captures/*.srxcap` | [surfaces.md](./surfaces.md) | Opt-in metadata-only UI capture (`0600`, `50 MiB` cap) | Never in `.srx/` |
| `srx-relay.toml` | [collab.md](./collab.md) | Self-hosted `srx-relay` quotas, SNI tags, and TTL caps (`config_version = 1`) | Operator-owned (`0600`) |
| `.srx/voice-vocab.toml` (at `HEAD`) | [collab.md](./collab.md) | Local domain terms and phonetic aliases (`<= 512` active terms) | Additive local terms only |
| `~/.config/srx/bots/<id>/SOUL.md` | [agent.md](./agent.md) | Operator-authored bot persona (`v0.2.0`, `TrustRank::UserGlobal`) | Operator-owned (`0600`) |
| `.srx/bots/` (at `HEAD`) | [agent.md](./agent.md) | Repo bot recipes (`v0.2.0`, `TrustRank::RepoUnverified`) | Tighten-only; cannot raise egress |
