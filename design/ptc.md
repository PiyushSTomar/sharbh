# Sharbh Programmatic Tool Calling (Code Mode) Design

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-24`
* **Scope:** Pure-Rust read-only `srx-ptc` `Code Mode` inside `crates/srx-wasm/src/ptc/` (`v0.1.0` Checkpoint `0G`, `FF-039`, [ADR-0029](../adr/0029-ptc.md)), hybrid `Zone 0` discovery, `Cedar` `AgentPolicyGate` with `srxd`-owned `Origin` taint, and staged `v0.2.0` / `v0.4.0` evolution.
* **Cross-References:** [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md) | [ADR-0015: Unified Plugin Ecosystem](../adr/0015-plugin.md) | [ADR-0029: Pure-Rust PTC (Code Mode)](../adr/0029-ptc.md) | [Design Index](./README.md) | [Roadmap](./roadmap.md) | [Feature Freeze](../features/freeze.md) | [Sandbox Spec](../specs/sandbox.md) | [Agent Spec](../specs/agent.md) | [Proto Spec](../specs/proto.md) | [Surfaces Spec](../specs/surfaces.md)

---

## Overview

Sharbh promotes `FF-039` (`Code Mode` / `Programmatic Tool Calling`) from `v0.4.0` into `v0.1.0` Checkpoint `0G`. This work stays inside the frozen `44`-crate `Track A` cap (`38` `v0.1.0` + `3` `v0.2.0` + `0` `v0.3.0` + `3` `v0.4.0`).

`Code Mode` lets `srx-agent` replace sequential JSON tool round-trips with one bounded script. That script runs loops, branches, filters, aggregation, and parallel reads inside a disposable `srx-wasm` worker under `srx-jail`. The worker returns a compact summary instead of raw payloads.

Sharbh separates the host runtime from the guest script dialect:

* **Host runtime (100% pure Rust):** `srx-ptc` runs inside `crates/srx-wasm/src/ptc/` under `#![forbid(unsafe_code)]`. It links zero Node.js, Bun, Python, C/QuickJS, or Cranelift/`wasmtime` code in `v0.1.0`.
* **Single `0G` execution engine:** `srx-ptc` (`PtcVmRunner`) is the sole `0G` `Code Mode` engine. `CodemodePlan` JSON lowers into `srx-ptc` bytecode IR (~50 LOC), and we delete `CodemodeRunner` so zero dual-engine drift or `PtcOutcome::Suspended` path remains in `0G`.
* **Guest dialect (untyped JS subset):** Language models emit scripts in `ptc-js/v1`, a narrow untyped async JS subset. `search_tools` returns `.d.ts` stubs for guidance only; `ptc-js/v1` does not parse TypeScript type annotations.

Sharbh delivers `Code Mode` in three stages:

* **`v0.1.0` (`0G`, Locked Scope):** Read-only (`actionRisk == ActionRisk::ReadOnly (0)`), internal to `srx-agent`, with hybrid `Zone 0` discovery and standard `ToolOutputEnvelope` plus `CAS` trace output.
* **`v0.2.0` (Staged):** Sequential in-script mutations (`actionRisk >= 1`), encrypted `CAS` cross-restart resume (`srx-ptc-ckpt-v1`), custom five-surface trace UI, and opt-in inbound BYO CLI MCP exposure.
* **`v0.4.0` (`WASI 0.3` Alignment):** `wasmtime >= 48.0.12` LTS AOT hosts signed polyglot durable plugins (`sharbh:core@2.0.0`, `FF-172`). `srx-ptc` stays the zero-JIT ephemeral script engine (`< 1 ms` VM init).

### Three-Layer Execution Taxonomy (`0G` -> `v0.4.0`)

| Layer | Milestone and Owner | Artifact | Purpose |
| :--- | :--- | :--- | :--- |
| **Unified `srx-ptc` `Code Mode`** | `v0.1.0` `0G` (`FF-039`) `srx-wasm::ptc` | `ptc-js/v1` script or lowered `CodemodePlan` JSON on bytecode IR | Single read-only engine for linear plans, loops, branches, filters, and `Promise.all`. |
| **Passive Context Virtualization** | `v0.1.0` `0C`/`0F` `srx-store`, `srx-index`, `srx-agent` | `ToolOutputEnvelope`, `4 KiB` outer `CAS` spill, `read_cas_span`, FTS5/BM25 | Keeps large outputs outside prompt context. |
| **Signed `WASI 0.3` Durable Plugins** | `0G` `module.rs` -> `v0.4.0` `wasmtime` AOT | Signed `.wasm` components (`plugin.toml`, `plugins.lock`) | Third-party persistent extensions (`ADR-0015`, `FF-172`). |

---

## Key Terms and Technical Names

| Term | Definition |
| :--- | :--- |
| **`Programmatic Tool Calling` (`PTC`)** | Declared `TN`: execution pattern where an LLM emits one script to run host tool calls. |
| **`Code Mode`** | Declared `TN`: Sharbh feature name for `PTC` (`FF-039`), distinct from `Build`, `Plan`, `Explore`, and `Design` modes. |
| **`CodemodePlan`** | Declared `TN`: linear JSON step schema (`<= 64` steps, `$prev`, `$steps.<alias>`) lowered into `srx-ptc` IR in `0G`. |
| **`PtcRuntime`** | Declared `TN`: trait boundary in `srx-wasm` for bounded script execution. |
| **`srx-ptc`** | Declared `TN`: pure-Rust bytecode VM module at `crates/srx-wasm/src/ptc/`. |
| **`PtcCasHandle`** | Declared `TN`: opaque `srxd`-minted `{ slot_id: u32, byte_len: u64 }` reference to a `CAS` blob, aligned with `srx_wit::v2::OpaqueCasHandle`. |
| **`AgentPolicyGate`** | Declared `TN`: shared `Cedar` authorization gate in `srx-policy` that evaluates every host tool call. |
| **`ActionRisk`** | Declared `TN`: `srx-proto` enum: `0 = ReadOnly`, `1 = LocalStateWrite`, `2 = ExternalRead`, `3 = ExternalWrite`, `4 = ProcessOrNetworkExec`, `5 = DestructiveOrPrivilege`. |
| **`TrustRank`** | Declared `TN`: ordered taint lattice (`UntrustedExternal < RepoUnverified < ToolOutput < VerifiedArtifact < OperatorSigned`). |
| **`Zone 0`** | Declared `TN`: immutable startup system prompt prefix inside `PromptAssembler`. |
| **`Track A`** | Declared `TN`: frozen `44`-crate pure-Rust Sharbh ADE workspace (`38` `v0.1.0` + `3` `v0.2.0` + `0` `v0.3.0` + `3` `v0.4.0`). |
| **`Checkpoints` (`0A`–`0J`)** | Ordered `v0.1.0` build gates in `design/roadmap.md`: `0A` proto, `0B` daemon/store, `0C` agent, `0F` index/search, `0G` sandbox/wasm/PTC, `0J` GA freeze. |
| **`inv-9b` / `RequireDeclassification`** | `Cedar` rule (`baseline.cedar:276-277`) that blocks unpinned external MCP tools, and verdict that demands explicit digest approval before tainted escalation. |
| **Platform Terms** | `AirgapLocal` (offline-by-default egress), `PairXp` (collaborative session mode), `Tier2OsSandbox` (`srx-jail` OS confinement), `EgressEnforcement::BestEffort` (Windows Job Object tier), `ConfigLayer` (tighten-only config hierarchy), `SecretSlot` (host-only secret vault), `LinearSecretMatcher` (O(n) secret scanner), `CRL` (certificate revocation list), `CAS` (Content-Addressable Storage). |

### Authoritative `TrustRank` Tool Output Map

| Source Category | Assigned `TrustRank` |
| :--- | :--- |
| Operator-signed config, policy packs, or verified manifests | `TrustRank::OperatorSigned` |
| Verified local build artifacts and signed workspace receipts | `TrustRank::VerifiedArtifact` |
| Built-in read-only workspace tools (`read_file`, `glob_files`, `grep_search`, `list_dir`) on repo files | `TrustRank::RepoUnverified` |
| Local tool metadata (`todo_read`, `skill_search`, `search_tools`) | `TrustRank::ToolOutput` |
| External MCP tool responses (`CMD_MCP_CALL`) | `TrustRank::UntrustedExternal` |

---

## The Problem

Sharbh users face four concrete problems on multi-tool and large-catalog workflows:

1. **Sequential round-trip latency and context growth:** Sequential JSON tool calls require one LLM pass per hop. Raw intermediate payloads enter conversation history and raise token cost.
2. **Large MCP catalog overhead versus small-catalog regression:** Eager injection of `50–200+` MCP tool schemas inflates prompt tokens. Mandatory `search_tools` hops add extra turns on `< 10`-tool tasks and break `Zone 0` KV-cache prefixes.
3. **Unconfined rival runtimes and license conflicts:** Rival `Code Mode` tools rely on Node.js, Python, Docker, `ELv2` code (`context-mode`), or unconfined host processes. Those choices break Sharbh's `< 50 MiB` `srxd` idle-RSS budget, `AirgapLocal` default, `Apache-2.0` clean-room rule, and `Cedar` policy boundary.
4. **Six live defects in current scaffolding:**
   * Limit drift across two crates: `srx-agent/src/codemode.rs` caps frames at `256 KiB`, calls at `128`, and heap at `256 MiB` (from `HARD_MAX_LINEAR_MEMORY_BYTES` in `srx-wit::manifest`). `srx-wasm/src/codemode.rs` allows `1 MiB` scripts, `2 MiB` checkpoints, `256` calls, and `64 MiB` heap.
   * Missing worker IPC: `crates/srx-wasm/src/main.rs` supports four CLI modes (`--self-test`, `--wit`, `--wit-v2`, `--check-plugin`), with zero `WorkerPipe` loop.
   * Policy gap: `DefaultCodemodePolicyGate` provides a Cedar-bypassing fallback `Permit`, and `srx-wasm/src/codemode.rs` collapses `PolicyVerdict::RequireDeclassification` into `PolicyBlocked` while `PtcOutcome::Suspended` stays reachable.
   * Agent loop gaps: `crates/srx-agent/src/loop_exec.rs` and `run_mode_check` hardcode `pinned_allowlist_match: false` and `expected_source_digest: None`, and classify `glob_files`, `todo_read`, and `skill_search` as `LocalStateWrite`.
   * CLI bundle omission: `V01_DESKTOP_BINS` (`crates/srx-xtask/src/package/mod.rs:124-175`) already includes `"srx-wasm"`. `V01_CLI_BINS` and `PASS3_CLI_CRATES` omit it, and `specs/surfaces.md` is stale.
   * Observability gap: `srx-audit.db` receives zero `PTC` receipts, and `EXT_TAG_TRACE_CTX` is absent on `Code Mode` calls.

---

## Goals

* **G-1 (Token and round-trip reduction):** Cut total tokens by `>= 50%` and LLM round-trips by `>= 50%` on offline multi-tool and 60-tool MCP fixtures. Keep `<= 1.00 * baseline` cost on `< 10`-tool turns.
* **G-2 (Pure-Rust runtime and crate cap):** Host `srx-ptc` inside `crates/srx-wasm/src/ptc/` under `#![forbid(unsafe_code)]`, with zero 45th crate and zero added `srxd` dependencies (`< 50 MiB` `srxd` idle RSS). Keep `0 MiB` idle and `< 25 MiB` active `srx-wasm` worker RSS, `< 1 ms` VM init, and `P95 <= 150 ms` jailed worker start.
* **G-3 (Read-only `0G` safety floor):** Limit `0G` `execute_code` to `actionRisk == ActionRisk::ReadOnly (0)` (read-only built-ins plus operator-pinned `McpScopePolicy::plan_readonly_allowlist`). Ignore external MCP `readOnlyHint`, cap `Promise.all` at `16` calls, preflight every item before dispatch, and return results in input-index order.
* **G-4 (CaMeL taint and `Cedar` mediation):** Route every inner host call through `Cedar` `AgentPolicyGate`. Require static literal tool names (`tools.call("exact_name", args)`), track `srxd`-owned `Origin` taint, scrub payloads via `redact_json_value` plus `scrub_mcp_text`, and meet a `<= 1 s` cancel target.
* **G-5 (Cardinality-adaptive discovery):** Keep a fixed `9`-tool `Zone 0` prefix (`<= 1,400` tokens, zero mid-session `tools[]` mutation). Return compact `.d.ts` stubs from `search_tools` as append-only tool results.
* **G-6 (Zero schema and WIT breakage):** Keep `sharbh:core@1.0.0`, `KERNEL_SCHEMA_VERSION = 8` (`66` tables), and `srx-audit.db` (`7` tables, `14` triggers) intact. Consolidate all `PTC` wire types and `PtcScriptLimits` validators in `crates/srx-proto/src/ptc.rs`.
* **G-7 (Observability and CLI packaging parity):** Record `srx-audit.db` receipts in `ext_jcs` with `EXT_TAG_TRACE_CTX`. Add `srx doctor --json` checks, show traces via `ToolOutputEnvelope` plus `CAS`, and add `"srx-wasm"` to `V01_CLI_BINS` and `PASS3_CLI_CRATES`.
* **G-8 (Strategic compliance):** Document all six required Sharbh analytical frameworks (`SWOT`, `STRIDE`, `Competitive Positioning and TCO`, `JTBD`, `FMEA`, `GTM`) in this design doc.

---

## Non-Goals

* **NG-1:** No in-script mutating tools (`actionRisk >= 1`) in `v0.1.0` `0G` (staged for `v0.2.0`).
* **NG-2:** No cross-restart encrypted `CAS` VM suspend or resume (`srx-ptc-ckpt-v1`, `checkpoint.rs`, or `CMD_PTC_RESUME` execution) in `v0.1.0` `0G` (staged for `v0.2.0`).
* **NG-3:** No custom five-surface trace inspector UI in `v0.1.0` `0G` (reuse `ToolOutputEnvelope` plus `CAS`; staged for `v0.2.0`).
* **NG-4:** No inbound BYO CLI MCP exposure of `execute_code` in `v0.1.0` `0G` (staged for `v0.2.0`).
* **NG-5:** No Node.js, Bun, Python, QuickJS/C FFI, `boa_engine`, `Rhai`/`Rune`, `psychoscript`, or `wasmtime` (`WASI 0.3` AOT) in `v0.1.0`.
* **NG-6:** No per-turn `rustc` compilation or bundled Rust toolchain.
* **NG-7:** No 45th `Track A` crate (`crates/srx-ptc`), no in-place edit to `sharbh:core@1.0.0`, and no new SQLite tables.
* **NG-8:** No dynamic bracket or wildcard tool dispatch (`tools[expr]`), no TypeScript annotation parser inside `ptc-js/v1`, and no trust in external MCP `readOnlyHint`.
* **NG-9:** No `Track B` `Shulni` dependency, no `ELv2` `context-mode` code reuse, and no pre-spawned standby `srx-wasm` worker pool.

---

## Resolved Decisions

* **RD-1 (ADR Numbering):** Accepted as [ADR-0029](../adr/0029-ptc.md). `ADR-0021` (`morph`), `ADR-0022` (`mesh`), `ADR-0023` (`benchmarks`), `ADR-0024` (`fix`), `ADR-0025` (`identity`), `ADR-0026` (`tdd`), `ADR-0027` (`vaults`), and `ADR-0028` (`testing`) are merged on `origin/main`.
* **RD-2 (Single `0G` Engine):** Lower `CodemodePlan` JSON directly into `srx-ptc` bytecode IR (~50 LOC) and delete `CodemodeRunner` so zero dual-engine drift or `PtcOutcome::Suspended` path exists in `0G`.
* **RD-3 (`srxd`-Owned `Origin` Taint):** Replace the 64-slot bitmask with `Origin = Clean | Single(u32) | Multi` plus `min_trust_rank` and an authoritative `srxd`-owned `slot_id -> (ContentDigest, TrustRank)` table.
* **RD-4 (Zero-Dependency Untyped JS Parser):** Build an explicit-stack iterative recursive-descent parser for untyped `ptc-js/v1` inside `crates/srx-wasm/src/ptc/` (`#![forbid(unsafe_code)]`, zero external crates).
* **RD-5 (Default Kill-Switch):** Set `ptc.enabled` default to `true` in `crates/srx-kernel/src/config.rs` under tighten-only `ConfigLayer` rules; fail closed to `ptc=off` if `srx-wasm` is absent.

---

## Critical User Journeys (CUJs)

### CUJ 1: Multi-File Read and Aggregation in `AirgapLocal` (`v0.1.0` `0G`)

* **Given:** A developer opens a repository with `srx` in `AirgapLocal` mode (`PairXp`, `Tier2OsSandbox`). The agent must inspect `12` source files, extract error strings, and count occurrences per module.
* **When:** `srx-agent` calls `execute_code` with one `ptc-js/v1` script that runs `Promise.all(files.map(f => tools.call("read_file", { path: f })))` and aggregates matches inside `srx-wasm`.
* **Then:** `srxd` spawns one OS-confined `srx-wasm` worker over anonymous IPC. Under default `max_parallel_fanout = 16`, all `12` calls preflight as `actionRisk == 0` in one wave. They execute via `srx_sys::workspace_ro` and return in input-index order. `srx-wasm` returns a `< 2 KiB` summary. `srx-audit.db` records one summary event and one compute receipt with `EXT_TAG_TRACE_CTX`, and `ToolOutputEnvelope` writes the full trace to `CAS`.

### CUJ 2: Large MCP Catalog Discovery Without `Zone 0` Growth

* **Given:** A session attaches `60` MCP tools across multiple servers. Only operator-approved tools appear on `McpScopePolicy::plan_readonly_allowlist`.
* **When:** The LLM calls `search_tools` for repository issues and then calls `execute_code` with the returned tool names and `.d.ts` parameter shapes.
* **Then:** `Zone 0` stays fixed at `9` tools (`<= 1,400` tokens) across all turns. `search_tools` returns `.d.ts` stubs tagged `[read-only | mutating]` as an append-only tool result. `execute_code` runs pinned read-only MCP calls and rejects unpinned external calls under `Cedar` `inv-9b`.

### CUJ 3: Fail-Closed Defense Against Prompt Injection and Runaway Loops

* **Given:** A script reads an `UntrustedExternal` issue payload with injected instructions, emits dynamic `tools[name]`, calls a write tool, or enters an infinite loop.
* **When:** `srxd` spawns the jailed `srx-wasm` worker and sends `CMD_PTC_WORKER_START`.
* **Then:** `srx-wasm` rejects `tools[name]` inside the jailed worker before bytecode execution and before any host tool call. It returns `PTC_E002_DYNAMIC_TOOL_LOOKUP` (`line:col`, `fix_hint`). Runtime `AgentPolicyGate` halts hidden writes as non-catchable `PTC_E004_MUTATION_FORBIDDEN`. Multi-origin tainted escalation halts as `PTC_E010_TAINT_VIOLATION` (`Forbid { rule_id: "ptc-multi-origin-taint" }`). Infinite loops hit `max_vm_ops` or `<= 1 s` cancel (`AtomicBool` poll plus `200 ms` grace plus `terminate_tree`). The LLM receives a scrubbed diagnostic with `completed_calls`.

---

## Technical Plan (Architecture)

This plan defines the `v0.1.0` Checkpoint `0G` architecture for read-only `srx-ptc` `Code Mode` (`FF-039`, [ADR-0029](../adr/0029-ptc.md)). Exhaustive wire byte layouts and stale `v0.4.0` PTC notes sync into [specs/proto.md](../specs/proto.md), [specs/sandbox.md](../specs/sandbox.md), and [specs/agent.md](../specs/agent.md).

### 1. Process Topology and Unidirectional Data Flow

```mermaid
flowchart LR
    Agent["srx-agent (Zone 0 + Loop)"] -->|"CMD_PTC_RUN (0x0330)"| Daemon["srxd (Supervisor + Audit)"]
    Daemon -->|"Spawn + Anonymous FD"| Jail["srx-jail (3-OS Sandbox)"]
    Jail -->|"--worker-ptc --worker-fd"| Wasm["srx-wasm (srx-ptc VM)"]
    Wasm -->|"CMD_PTC_WORKER_BATCH_REQ (0x0335)"| Daemon
    Daemon -->|"Check actionRisk == 0"| Gate["AgentPolicyGate (Cedar + Origin)"]
    Gate -->|"Unidirectional Call"| RoTools["srx-sys::workspace_ro"]
    Gate -->|"CMD_MCP_CALL (0x0345)"| Mcp["srx-mcp (Pinned Allowlist)"]
    RoTools -->|"Scrubbed Reply / PtcCasHandle"| Daemon
    Mcp -->|"Scrubbed Reply / PtcCasHandle"| Daemon
    Daemon -->|"CMD_PTC_WORKER_BATCH_REP (0x0336)"| Wasm
    Wasm -->|"CMD_PTC_WORKER_DONE (0x0337)"| Daemon
    Daemon -->|"ToolOutputEnvelope + Audit"| Agent
```

* **Daemon-owned supervision:** `srx-agent` sends `CMD_PTC_RUN` over `SocketPlane::Worker` to `srxd` and never spawns `srx-wasm`. `srxd` enforces a daemon-wide `tokio::sync::Semaphore` cap on concurrent `srx-wasm` PTC workers (default `4`, ceiling `8`).
* **No standby worker pool:** `srxd` spawns one disposable `srx-wasm` worker per `execute_code` run and reaps it on exit (`0 MiB` idle RSS; zero standby CRL-revoke race window).
* **Anonymous FD inheritance:** `srxd` creates an anonymous Unix `socketpair` (it clears `FD_CLOEXEC` only on the single `worker_fd` passed to `srx-jail`) or Windows anonymous pipe (`STARTUPINFOEXW` plus `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` via `CreateProcessW` with `Win32_System_Threading` and `JailPlan::inherit_handles`). Inside `srx-wasm`, `srx_proto::ipc::adopt_inherited_worker_fd(raw_fd: u64)` wraps `srx-proto-sys` so `crates/srx-wasm/src/main.rs` keeps `#![forbid(unsafe_code)]` with zero added crate dependencies.
* **Unidirectional host tool execution:** Pure read-only workspace tools (`read_file` with `.env`/`.git/`/keychain deny, `glob_files`, `grep_search`, `list_dir`) live in `crates/srx-sys/src/workspace_ro.rs`. Both `srxd` and `srx-agent::BuiltinWorkspaceTools` call `srx_sys::workspace_ro`, which avoids any reverse callback RPC (`srxd -> srx-agent`). `srxd` calls pinned MCP tools via existing `CMD_MCP_CALL (0x0345)` (`crates/srx-proto/src/daemon_rpc.rs:149,793-816`) through `McpRouter`. `ADR-0029` records reconciliation of `crates/srxd/Cargo.toml:26` (`srx-mcp`) with `ADR-0015` Decision 4.
* **Three-OS confinement:**
  * Linux: `srx-jail` applies `Landlock`, `seccompiler`, `CLONE_NEWNET`, and `CLONE_NEWPID` (`deny_network = true`, zero writable dirs).
  * macOS: Seatbelt (`/usr/bin/sandbox-exec`) plus `responsibility_spawnattrs_setdisclaim`. `process.rs:130-143` already passes `writable_dirs` and `allow_unix_socket_dir` into `sbpl.rs`; update `srx_jail.rs:321-331`, `SandboxSpec`, and `LocalSandboxProvider::spawn`.
  * Windows: Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`), `CreateProcessW` with `PROC_THREAD_ATTRIBUTE_HANDLE_LIST`, and `EgressEnforcement::BestEffort`.

### 2. Pure-Rust `srx-ptc` Module Layout (`crates/srx-wasm/src/ptc/`)

Zero 45th crate is added. All `srx-ptc` modules live under `crates/srx-wasm/src/ptc/` under `#![forbid(unsafe_code)]` with zero `aot-wasmtime` feature edge in default builds. `checkpoint.rs` is omitted from `0G`.

| Module | Responsibility | Key Constraints |
| :--- | :--- | :--- |
| `mod.rs` | `PtcVmRunner` (`PtcRuntime`), `CodemodePlan` IR lowerer, worker loop | Sole `0G` engine; deletes `CodemodeRunner`; zero `wasmtime` edge. |
| `limits.rs` | Re-exports `srx_proto::ptc::PtcScriptLimits` and `HARD_MAX_PTC_*` | Zero duplicate constants or validators. |
| `lex.rs` | Explicit-stack lexer for untyped `ptc-js/v1` | `MAX_SCRIPT_BYTES = 64 KiB`; exact UTF-8 `line:col` spans. |
| `ast.rs` | Zero-dependency iterative Pratt and recursive-descent parser | `MAX_AST_DEPTH = 64`; zero Rust stack recursion; rejects TS annotations (`PTC_E001`). |
| `check.rs` | Static analyzer and literal capability extractor | Rejects `tools[expr]`, banned globals, and `> 64` unique tools; computes sorted `declared_capabilities`. |
| `ir.rs` | Stackless value-semantic bytecode ISA and `PtcEffectHost` trait | `MAX_BYTECODE_BYTES = 64 KiB`; lowered target for both `ptc-js/v1` and `CodemodePlan`. |
| `vm.rs` | Deterministic bytecode interpreter with `Origin` taint and budgets | O(1) incremental heap accounting, interned handle serializer, `MAX_CALL_DEPTH = 32`, `AtomicBool` poll every `256` opcodes. |
| `stdlib.rs` | Bounded pure helpers and `4 KiB` `log()` buffer | `Array`, `Object`, `String` literal helpers, `JSON`, pure `Math`, and `read_cas_span` bridge. |

### 3. Guest Dialect (`ptc-js/v1`), Bytecode Contract, and Diagnostics

* **Grammar subset (EBNF summary):**
  * `Program := Stmt*` (top-level `async` context; zero module imports or exports).
  * `Stmt := ConstDecl | LetDecl | Assign | IfElse | ForOf | ForIdx | While | Break | Continue | Return | TryCatch | ExprStmt`.
  * `Expr := Literal | Ident | ArrayLit | ObjLit | Spread | ArrowFn | Unary | Binary | Ternary | OptionalChain | NullishCoalesce | Member | Call | AwaitToolCall | AwaitPromiseAll`.
  * TypeScript type annotations are not accepted. The parser returns `PTC_E001_UNSUPPORTED_SYNTAX` with a `fix_hint` that asks the LLM for untyped JS.
* **Runtime value and control semantics:**
  * Numbers use IEEE-754 `f64`. Equality allows only `===` and `!==` (`==` and `!=` fail with `PTC_E001`).
  * Strings charge UTF-8 byte length to `max_heap_bytes` and expose standard JS UTF-16 `.length` and `.slice()` offsets.
  * Arrow functions capture outer bindings by read-only value. Any mutation of an outer `let` inside an arrow body fails with `PTC_E001`.
  * `await tools.call("exact_name", args)` requires a string-literal tool name. `await Promise.all([ ... ])` and `await Promise.all(items.map(x => tools.call("exact_name", { ... })))` lower to one read-only batch (`<= 16` items).
  * `log(...)` and its alias `console.log(...)` append scrubbed text to a `4 KiB` `log_buf`. Neither call overwrites the script `return` value.
  * `declared_capabilities` is the sorted unique list of static literal tool names that `check.rs` extracts.
* **Banned constructs:** `eval`, `Function`, `require`, `import`, `export`, `fetch`, `fs`, `process`, `globalThis`, `setTimeout`, `setInterval`, `Proxy`, `Reflect`, `WebAssembly`, `class`, `this`, `new`, `Date.now`, `Math.random`, `RegExp`, and dynamic `tools[expr]`.
* **`stdlib.rs` allowlist:**
  * `Array`: `length`, `map`, `filter`, `reduce`, `flatMap`, `find`, `some`, `every`, `slice`, `concat`, `join`, `includes`, `sort` (deterministic merge sort), `push`.
  * `Object`: `keys`, `values`, `entries`, `fromEntries`, `hasOwn`.
  * `String` (literal helpers, zero `RegExp`): `length`, `includes`, `startsWith`, `endsWith`, `indexOf`, `slice`, `split`, `trim`, `replaceAllLiteral`, `toLowerCase`, `toUpperCase`.
  * `JSON`: `parse`, `stringify` (DAG-safe interned handle guard). `Math`: `min`, `max`, `floor`, `ceil`, `round`, `abs`, `trunc`.
  * `CAS` reads: scripts read spilled `PtcCasHandle` slices through `await tools.call("read_cas_span", { slot_id, offset, max_bytes })`.
* **`PtcEffectHost` and bytecode ISA (`ir.rs`):**
  * Header: `magic = b"SRXPTC\x01\x00"`, `const_pool_len: u32`, `code_len: u32`, `max_locals: u16`, `origin_tag_mode: u8`.
  * Opcode groups: stack/local (`LoadConst`, `LoadLocal`, `StoreLocal`), arithmetic/strict-eq (`Add`..`StrictNe`), container (`MakeArr`, `MakeObj`, `GetProp`, `SetProp`, `IterNext`), control/taint (`Jump`, `JumpIfFalsePushTaint`, `PopTaint`, `TryBegin`, `TryEnd`, `Return`), host yield (`YieldBatch`), and stdlib (`CallBuiltin`).
  * Fuel schedule: `1` op per bytecode instruction, plus `+1` op per `64 B` allocated, copied, or hashed. `max_heap_bytes` charges container headers plus UTF-8 string bytes during JSON decode and VM allocation.
  * `trait PtcEffectHost { fn dispatch_batch(&mut self, req: PtcWorkerBatchReq) -> Result<PtcWorkerBatchRep, PtcHostError>; }`.
* **Diagnostic matrix (`PtcDiagnostic`):** Every error carries `code`, `line`, `col`, `span`, `fix_hint`, `completed_calls` (in input-index order), and `retryable`. `LinearSecretMatcher` scrubs all fields, including any echoed script snippet.

| Code | Trigger | Catchable in `try`/`catch` | Triggers `LoopThrashGuard` |
| :--- | :--- | :--- | :--- |
| `PTC_E001_UNSUPPORTED_SYNTAX` | Unsupported JS syntax, TS annotations, `==`/`!=`, outer-`let` arrow write | No | Yes (`2` -> direct fallback) |
| `PTC_E002_DYNAMIC_TOOL_LOOKUP` | Non-literal tool name or `tools[expr]` | No | Yes (`2` -> direct fallback) |
| `PTC_E003_UNKNOWN_TOOL` | Static tool name absent from session catalog | No | Yes (`2` -> direct fallback) |
| `PTC_E004_MUTATION_FORBIDDEN` | Any `actionRisk > 0` call or `CodemodePlan` `requires_approval` in `0G` | No | No (policy stop) |
| `PTC_E005_MIXED_PROMISE_ALL` | `Promise.all` exceeds `max_parallel_fanout` (`16`) or mixes disallowed calls | No | No (policy stop) |
| `PTC_E006_UNDECLARED_CAPABILITY` | Runtime tool call absent from static `declared_capabilities` | No | No (security stop) |
| `PTC_E007_UNDEFINED_BINDING` | Read of undeclared binding or absent non-optional property | No | No |
| `PTC_E008_BUDGET_EXCEEDED` | Exceeds `max_vm_ops`, `max_heap_bytes`, `max_bindings`, `vm_cpu_timeout_ms`, `per_host_call_timeout_ms`, `total_wall_timeout_ms`, or `max_host_calls` | No | No |
| `PTC_E009_POLICY_BLOCKED` | `Cedar` `Forbid` or `RequireApproval` on inner tool call | No | No (policy stop) |
| `PTC_E010_TAINT_VIOLATION` | `RequireDeclassification` or `Multi`-origin taint escalation (`ptc-multi-origin-taint`) | No | No (security stop) |

Guest `try`/`catch` catches only recoverable host tool runtime errors (such as `FileNotFound` or transient MCP timeouts), capped at `<= 2` catches per script.

### 4. Wire Protocol (`crates/srx-proto/src/ptc.rs`) and `0A` Single Source of Truth

All `PTC` wire structs, `HARD_MAX_PTC_*` constants, and `PtcScriptLimits::{validate, clamp}` live in `crates/srx-proto/src/ptc.rs` (`#![no_std]` plus `alloc`, `#[repr(u8)]` with `serde_repr`, `alloc::string::String` and `Vec<u8>` JSON payloads, integer millisecond durations; zero `serde_json::Value` or `std::time::Duration`). `srx-wit::codemode` re-exports these types so `srx-agent/Cargo.toml` drops its unconditional `srx-wit` dependency.

* **`CapFlags` allocation:** `CapFlags::PTC_V1 = 1 << 27` (next free bit after `IDENTITY_V1 = 1 << 26` in `crates/srx-proto/src/version.rs:207`).
* **Deterministic worker ID:** `WORKER_ID_WASM_PTC_BYTES = 0x0194_0000_0000_7000_8000_0000_0000_0007u128.to_be_bytes()` (after `WORKER_ID_MESH_NET_BYTES` `...0006` in `crates/srx-proto/src/mesh.rs:9`).
* **Core wire types in `srx-proto::ptc`:** `PtcRunReq`, `PtcRunRep`, `PtcCancelReq`, `PtcStatusReq`, `PtcStatusRep`, `PtcWorkerStart`, `PtcWorkerBatchReq`, `PtcWorkerBatchRep`, `PtcWorkerDone`, `PtcWorkerCancel`, `PtcCasHandle { slot_id: u32, byte_len: u64 }`, `PtcOrigin { Clean, Single(u32), Multi }`, `PtcDiagnostic`, `PtcScriptLimits`, `PtcScriptOutcome`, `McpSearchReq`, and `McpSearchRep`.
* **Opcode and `SocketPlane` ACL table (`0x0330..=0x0339`, `INLINE_PAYLOAD_CAP = 64 KiB`):**

| Opcode | Name | Plane / Direction | Payload Type | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| `0x0330` | `CMD_PTC_RUN` | `SocketPlane::Worker` (`srx-agent -> srxd`) | `PtcRunReq` / `PtcRunRep` | Run `ptc-js/v1` script or `CodemodePlan` under clamped `PtcScriptLimits`. |
| `0x0331` | `CMD_PTC_RESUME` | Reserved (`v0.2.0`) | None (`Reject::Unsupported`) | Reserved opcode for `v0.2.0` checkpoint resume; rejected in `0G`. |
| `0x0332` | `CMD_PTC_CANCEL` | `SocketPlane::Worker` (`srx-agent -> srxd`) | `PtcCancelReq` | Abort active run (`Ctrl-C` or CRL revoke). |
| `0x0333` | `CMD_PTC_STATUS` | `SocketPlane::Worker` (`srx-agent -> srxd`) | `PtcStatusReq` / `PtcStatusRep` | Query active worker status and resource meters. |
| `0x0334` | `CMD_PTC_WORKER_START` | Anonymous pipe (`srxd -> srx-wasm`) | `PtcWorkerStart` | Direct first frame after spawn (no `ClientHello`); sends script, limits, `exec_id`. |
| `0x0335` | `CMD_PTC_WORKER_BATCH_REQ` | Anonymous pipe (`srx-wasm -> srxd`) | `PtcWorkerBatchReq` | Yield sequential call, `Promise.all` batch, or `read_cas_span` slice read. |
| `0x0336` | `CMD_PTC_WORKER_BATCH_REP` | Anonymous pipe (`srxd -> srx-wasm`) | `PtcWorkerBatchRep` | Return scrubbed inline replies (`<= 48 KiB` aggregate) or `PtcCasHandle` refs in `0..N` order. |
| `0x0337` | `CMD_PTC_WORKER_DONE` | Anonymous pipe (`srx-wasm -> srxd`) | `PtcWorkerDone` | Return `PtcScriptOutcome`, meters, `log_buf`, and partial trace. |
| `0x0338` | `CMD_PTC_WORKER_CANCEL` | Anonymous pipe (`srxd -> srx-wasm`) | `PtcWorkerCancel` | Signal cooperative stop before `200 ms` grace kill. |
| `0x0339` | `CMD_MCP_SEARCH` | `SocketPlane::Worker` (`srx-agent -> srxd`) | `McpSearchReq` / `McpSearchRep` | Return compact `McpToolEntry` `.d.ts` stubs and `action_risk`. |

* **Worker exit codes:** `0` clean exit (`CMD_PTC_WORKER_DONE` sent), `2` protocol or frame error (`> 64 KiB` or invalid opcode), `3` fatal policy or security stop, `4` resource exhaustion.
* **Inner reply spill versus outer envelope cap:** `INLINE_PAYLOAD_CAP` stays `64 KiB` (no `WORKER_LARGE_INLINE` flag and no `0x033A` opcode). `srxd` caps total inline bytes in one `CMD_PTC_WORKER_BATCH_REP` at `<= 48 KiB`. Before any oversized reply spills into `CAS`, `srxd` runs full-payload recursive redaction so secrets cannot split across slice boundaries. `srxd` spills largest replies first and mints an opaque per-`exec_id` `PtcCasHandle { slot_id, byte_len }`. `srxd` keeps `slot_id -> (ContentDigest, TrustRank, exec_id)` private, rejects cross-`exec_id` handles, clears the map on exit, and serves slice reads via `read_cas_span`. Separately, the outer `execute_code` return to `srx-agent` uses `ToolOutputEnvelope` (`max_output_bytes` default `4 KiB`, ceiling `64 KiB`).
* **Dual-layer `<= 1 s` cancel (guest plus host calls):** `srx-wasm` reads `CMD_PTC_WORKER_CANCEL` on a reader thread that sets an `Arc<AtomicBool>` polled every `256` opcodes. In parallel, `srxd` binds a per-`exec_id` `tokio::sync::watch::channel(false)` cancel signal to every active `CMD_PTC_WORKER_BATCH_REQ` host call. When canceled, `srxd` aborts in-flight MCP and workspace tasks and starts a `200 ms` grace timer before `SandboxProvider::terminate_tree` (`SIGKILL` or `TerminateJobObject`).

### 5. `AgentPolicyGate`, `srxd`-Owned `Origin` Taint, and `Promise.all` Preflight

* **Shared `AgentPolicyGate` (`crates/srx-policy/src/gate.rs`):**
  * Signature: `pub struct AgentPolicyGate<'a> { engine: &'a dyn PolicyEvaluator }` (`CedarPolicyEngine` implements `PolicyEvaluator`, keeping unit tests injectable). `srx-agent`, `srx-mcp`, and `srxd` share this gate.
  * Action map: read-only workspace tools map to `Srx::Action::ReadFile` or `SearchWorkspace` (`ActionRisk::ReadOnly`). Pinned read-only MCP tools (`McpScopePolicy::plan_readonly_allowlist: Vec<(String, String)>`, keyed `(server_id, tool_name)`, `#[serde(default)]`) map to `Srx::Action::McpInvokeReadOnly` (`ActionRisk::ReadOnly`). Workspace writes, shell commands, and unpinned MCP tools map to `ActionRisk >= 1` (`PTC_E004_MUTATION_FORBIDDEN` in `0G`).
  * Policy equivalence: every inner `execute_code` call runs the same `Cedar` evaluation as direct `Zone 0` calls, plus the `0G` `actionRisk == 0` ceiling.

| `AgentMode` | Built-in Read-Only (`workspace_ro`) | Built-in Writes (`Zone 0` Direct Only) | Pinned Read-Only MCP (`plan_readonly_allowlist`) | Unpinned MCP |
| :--- | :--- | :--- | :--- | :--- |
| **`Build`** | Permit (`execute_code` and direct) | Direct `Zone 0` only (`PTC_E004` in `0G`) | Permit (`execute_code` and direct) | `Cedar` `inv-9b` / `PTC_E004` in `0G` |
| **`Plan`** | Permit (`execute_code` and direct) | Forbid | Permit (`pinned_allowlist_match = true`) | Forbid (`inv-9b`) |
| **`Explore`** | Permit (`execute_code` and direct) | Forbid | Permit (`pinned_allowlist_match = true`) | Forbid (`inv-9b`) |
| **`General`** | Permit (`execute_code` and direct) | Per `Cedar` approval (direct only) | Permit (`execute_code` and direct) | Forbid (`inv-9b`) |

* **Per-server stdio MCP concurrency cap:** `McpRouter` enforces a per-server `tokio::sync::Semaphore` (default `1` for non-multiplexing stdio MCP servers). Parallel `Promise.all` calls aimed at one stdio server serialize safely without deadlocks.
* **Host-owned `Origin` taint (`srxd` authoritative):**
  * `srxd` owns the `slot_id: u32 -> (ContentDigest, TrustRank)` table for every tool reply in `exec_id`. `srxd` never trusts guest-supplied digests or trust ranks.
  * Each VM value carries `Origin = Clean | Single(u32) | Multi` plus `min_trust_rank`. Joining `Clean` with `X` yields `X`. Joining `Single(a)` with `Single(a)` yields `Single(a)`. Distinct slots yield `Multi`.
  * When `srxd` evaluates an inner call, `Single(slot_id)` resolves inside `srxd` to one exact `expected_source_digest` for `PolicyVerdict::RequireDeclassification`. `Multi` fails closed to `PolicyVerdict::Forbid { rule_id: "ptc-multi-origin-taint" }` in `0G`.
  * Hardened surface closure: `srx_sys::workspace_ro::read_file` rejects `.env`, `.git/`, and keychain paths before read. Container queries (`.length`, `Object.keys`, `Object.entries`, `JSON.stringify`) propagate container `Origin`. Tainted `?:`, `&&`, `||`, `??`, `?.`, `break`, `continue`, and `return` branches escalate conservatively to `Multi`. `try`/`catch` cannot catch `PTC_E007`–`E010` or any policy trap.
* **`Promise.all` preflight and multi-error reporting:**
  * Hard cap `max_parallel_fanout = 16` (default `16`, matching `MAX_TOOL_CALLS_PER_TURN = 16`). Every item counts against `max_host_calls`.
  * `srxd` evaluates `AgentPolicyGate` for all `N <= 16` items before dispatch. If any item fails, zero calls run and `srxd` returns every failing `(index, tool_name, code, rule_id)` inside one `PtcDiagnostic`.
  * Replies return in input-index order `0..N`. On partial runtime errors, `completed_calls` records finished items in input-index order.
* **Recursive key-and-value secret redaction:** Promote `crates/srx-agent/src/goal.rs:307` `redact_json_value` (which scrubs both object keys and string values) into `srx-policy::secrets`. Delete duplicate `crates/srxd/src/lib.rs:552`, and layer `crates/srx-mcp/src/policy.rs:249` `scrub_mcp_text` encoded-secret checks.

### 6. Cardinality-Adaptive Hybrid Discovery and `Zone 0` Budget

* **Fixed `9`-tool `Zone 0` prefix (`<= 1,400` tokens):** Add `#[serde(default)] tools_json` to `LlmRequest` (`crates/srx-agent/src/types.rs:94-105`) and send it in `LoopbackProxyTransport::send_http`. Keep `tools[]` unchanged after Turn 1 so provider KV-cache prefixes stay intact.

| `Zone 0` Tool | Role and Relation to `PromptAssembler::frozen_tools()` | Target Schema Budget |
| :--- | :--- | ---: |
| `search_tools` | Replaces `mcp_search` + `skill_search` (`mcp_search` kept as router alias); returns `.d.ts` stubs. | `~140` tokens |
| `execute_code` | Runs one bounded `ptc-js/v1` read-only script in `srx-wasm`. | `~180` tokens |
| `read_cas_span` | Retained from `frozen_tools()`; inspects spilled `CAS` outputs and traces. | `~120` tokens |
| `mcp_invoke` | Retained from `frozen_tools()` for direct non-PTC fallback turns. | `~130` tokens |
| `read_file`, `glob_files`, `grep_search` | Compact 1-line parameter schemas for direct `< 10`-tool read turns (`READ_ONLY_TOOLS`). | `~360` tokens |
| `write_file`, `edit_file` | Compact 1-line parameter schemas for direct mutations in `Build` mode (denied in `Plan`/`Explore`). | `~320` tokens |
| **Total `Zone 0` Tool Block** | **9 tools total (unit-tested in `crates/srx-agent/src/prompt.rs`).** | **`<= 1,400` tokens** |

* **On-demand `.d.ts` discovery (`search_tools`):** Aggregates built-in descriptors, `CMD_MCP_SEARCH`, and `skill_search`. Prunes tools disallowed by `AgentMode` or `EgressTier`. Formats matches as append-only tool results: `declare function tool_name(args: { param: type }): Summary; // [read-only | mutating]`.
* **Output virtualization:** Cap inline `execute_code` output at `max_output_bytes` (`4 KiB` default / `64 KiB` ceiling) and `log_buf` at `4 KiB`. Wrap full output and `PtcExecutionTrace` in `ToolOutputEnvelope` with `CAS` spill.

### 7. Unified Limits, Observability, and Forward Seam

`crates/srx-proto/src/ptc.rs` owns `PtcScriptLimits`, `HARD_MAX_PTC_*`, `validate`, and `clamp`. `srx-wit` re-exports them and preserves legacy `PtcLimits` only for compatibility.

| Axis | Default | Hard Ceiling | Scope |
| :--- | :--- | :--- | :--- |
| `max_vm_ops` | `100_000` | `1_000_000` | Per-opcode plus `+1` per `64 B` alloc, copy, or hash fuel. |
| `max_heap_bytes` | `16 MiB` | `64 MiB` | O(1) incremental allocator tracking during decode and execution. |
| `max_bindings` | `512` | `2_048` | Reported as `"bindings"`, never `"heap_bytes"`. |
| `vm_cpu_timeout_ms` | `2_000` | `10_000` | Guest compute time only; excludes host tool I/O. |
| `per_host_call_timeout_ms` | `10_000` | `60_000` | Applies to each single inner call and each `Promise.all` wave. |
| `total_wall_timeout_ms` | `30_000` | `120_000` | Hard wall-clock ceiling across the script (replaces `wall_timeout_ms`). |
| `max_host_calls` | `32` | `256` | Total inner host calls across one script. |
| `max_parallel_fanout` | `16` | `16` | Maximum items inside one `Promise.all` wave (`MAX_TOOL_CALLS_PER_TURN`). |
| `max_output_bytes` | `4 KiB` | `64 KiB` | Outer `ToolOutputEnvelope` inline cap before `CAS` spill. |

* **Zero schema or WIT breakage:** Keep `crates/srx-wit/wit/sharbh-core.wit` (`sharbh:core@1.0.0`), `KERNEL_SCHEMA_VERSION = 8` (`66` tables), and `srx-audit.db` (`7` tables, `14` triggers) unchanged.
* **Audit and SRE visibility:**
  * Emit one `AuditStore::append_event_with_ext` entry (with `EXT_TAG_TRACE_CTX` and PTC metrics in `ext_jcs`: `script_sha256`, `vm_ops_used`, `host_calls_used`, `peak_heap_bytes`, `wall_ms`, `taint_rank_in`/`out`, `outcome_kind`, `rule_id`, `redacted_hits`) plus one `record_compute_receipt` per `execute_code` run (`2` rows total per script).
  * Register `WORKER_ID_WASM_PTC_BYTES` (`...0007`) in `srxd::sup` `WorkerHealth`, and stop active PTC workers in `Supervisor::on_crl_revoke`.
  * Add `--json` to `srx-agent check` (`crates/srx-agent/src/main.rs:618`) to report live `ptc=on/off`. Add `srx-wasm --self-test` plus `JailPlan` checks to `srx doctor --json` (`crates/srx/src/main.rs:169-182` and `crates/srx-sandbox/src/{types,provider}.rs` `DoctorReport`).
* **Kill-switch and CLI installer parity:** Gate execution behind `ptc.enabled` (default `true` in `crates/srx-kernel/src/config.rs`, tighten-only `ConfigLayer`). Add `"srx-wasm"` to `V01_CLI_BINS` and `PASS3_CLI_CRATES` in `crates/srx-xtask/src/package/mod.rs` (matching `V01_DESKTOP_BINS`), fail closed to `ptc=off` if absent, and sync `specs/surfaces.md`.
* **Forward seam (`v0.2.0` -> `v0.4.0`):** `v0.2.0` adds sequential mutations, AEAD `srx-ptc-ckpt-v1` resume on reserved opcode `0x0331`, five-surface trace UI, and opt-in inbound BYO MCP without changes to `srx-ptc` bytecode semantics. `v0.4.0` hosts signed polyglot plugins in `wasmtime >= 48.0.12` LTS AOT (`sharbh:core@2.0.0`).

---

## Alternatives Considered

### Alternative A: Per-Turn `rustc` Compilation

* **Pros:** Uses Rust syntax with zero custom VM code.
* **Cons:** Cold compile and link take `300–3,000+ ms` and `200–500 MiB` RSS. It requires a host `rustc` toolchain, opens compile-time read paths (`include_bytes!`, proc-macros, `build.rs`), and increases borrow-checker retries.
* **Decision:** Not selected. Latency, RSS, toolchain, and compile-time read failures violate `0G` requirements (`G-2`).

### Alternative B: `Rhai` or `Rune` Rust-Syntax Scripting

* **Pros:** Pure-Rust embeddable engines with permissive licenses.
* **Cons:** Heap limits are not O(1) byte-exact during decode and allocation. Neither engine integrates native `Origin` taint, and LLM accuracy is weaker for Rust-like scripting dialects than for JS.
* **Decision:** Not selected. Fails exact memory metering, native taint propagation, and LLM parse accuracy in `0G`.

### Alternative C: `boa_engine` (`MIT OR Unlicense`)

* **Pros:** Broad ECMAScript compatibility in pure Rust.
* **Cons:** Pulls unlisted `Unicode-3.0` `icu_*` crates that fail `deny.toml`. It exceeds the `< 25 MiB` active worker RSS cap and lacks an O(1) byte-exact heap ceiling.
* **Decision:** Not selected. Fails `deny.toml` compliance and `< 25 MiB` active worker RSS budgets (`G-2`).

### Alternative D: `psychoscript` (`MIT`)

* **Pros:** Pure-Rust JS bytecode VM with zero ambient globals.
* **Cons:** Adds an external pre-1.0 JS VM dependency with API churn and zero native Sharbh `Origin` taint.
* **Decision:** Not selected per accepted [ADR-0007](../adr/0007-sandbox.md) and [features/freeze.md](../features/freeze.md).

### Alternative E: Promote `wasmtime` (`WASI 0.3` AOT) into `v0.1.0`

* **Pros:** Unifies durable plugin execution and `PTC` isolation earlier.
* **Cons:** Adds Cranelift binary weight and compiler-backend security maintenance to `v0.1.0`. It still requires a guest script engine to run LLM-emitted code.
* **Decision:** Not selected. Kept at `v0.4.0` (`FF-172`) to protect `v0.1.0` binary size and dependency walls.

### Alternative F: Standalone 45th Crate (`crates/srx-ptc`)

* **Pros:** Separates `PTC` compiler code into a dedicated manifest.
* **Cons:** Breaks the frozen `44`-crate `Track A` cap across `roadmap.md`, `freeze.md`, `specs/README.md`, and `ADR-0015`.
* **Decision:** Not selected. `srx-ptc` lives inside `crates/srx-wasm/src/ptc/`.

### Alternative G: Extend Declarative `CodemodePlan` JSON With Combinators Only (`~500` LOC)

* **Pros:** Zero parser or bytecode VM surface and small implementation footprint.
* **Cons:** Verbose JSON AST combinators for loops, string filters, destructuring, and multi-hop aggregation reduce LLM accuracy compared with `ptc-js/v1`.
* **Decision:** Not selected as the guest authoring syntax. `CodemodePlan` JSON lowers into `srx-ptc` IR so one engine runs both formats.

### Alternative H: Wrap `pydantic/monty` (`MIT`, Python Subset)

* **Pros:** Pure-Rust Python-subset bytecode VM with fuel caps.
* **Cons:** Pre-1.0 (`0.0.x`) churn, transitive `deny.toml` audit cost, Python syntax mismatch against `.d.ts` tool stubs, and zero native Sharbh `Origin` taint.
* **Decision:** Not selected. Weakens clean-room `Supersede` ownership, native taint, and `.d.ts` alignment.

### Alternative I: `oxc_parser` (`MIT`) Front-End

* **Pros:** Parses full JS/TS syntax with less first-party parser code.
* **Cons:** Pulls `oxc_*`, `bumpalo`, and `unicode-id-start` with `unsafe` inside `oxc_allocator` and extra license audit cost.
* **Decision:** Not selected. `srx-ptc` uses a zero-dependency `#![forbid(unsafe_code)]` explicit-stack parser.

### Alternative J: Monotonic Script-Level High-Water Taint Latch

* **Pros:** Minimal code (`~30` LOC) and zero per-value metadata.
* **Cons:** Over-taints independent clean local reads inside mixed-source scripts, which causes false `Forbid` or `RequireDeclassification` halts.
* **Decision:** Not selected. `Origin = Clean | Single(u32) | Multi` avoids false positives while remaining compact and fail-closed.

### Alternative K: Strict Two-Tool-Only Discovery (Remove Core Built-ins from `Zone 0`)

* **Pros:** Exposes only `search_tools` and `execute_code` in the prompt header.
* **Cons:** Adds an extra discovery turn on small `< 10`-tool edits, which raises latency and input tokens on common single-file tasks.
* **Decision:** Not selected. Hybrid `Zone 0` keeps `9` core tools callable on Turn 1.

### Alternative L: Untyped JS With TS Stripping versus Untyped Strict JS Only

* **Pros of TS stripping:** Accepts LLMs that emit occasional `: string` annotations.
* **Cons of TS stripping:** Expands parser state machines and invites `ParseGap` differentials ([`2611.29546v1`](https://arxiv.org/abs/2611.29546v1)).
* **Decision:** Selected untyped strict JS only (`ptc-js/v1`). The parser returns `PTC_E001` with a clear `fix_hint` when type annotations appear.

### Alternative M: Mutating Scripts, Cross-Restart Resume, Five-Surface UI, and Inbound BYO MCP in `0G`

* **Pros:** Delivers write orchestration, approval pauses, trace UI, and external MCP clients in one release.
* **Cons:** Adds key custody, checkpoint drift rules, partial-mutation rollback UI, and inbound BYO taint-bypass risk to `v0.1.0`.
* **Decision:** Staged for `v0.2.0` (`NG-1`–`NG-4`).

---

## Non-Functional Requirements

* **Security and Privacy:**
  * Compile `crates/srx-wasm/src/ptc/` under `#![forbid(unsafe_code)]` with zero external VM crates and zero `aot-wasmtime` edge in default builds.
  * Run every script inside disposable 3-OS `srx-jail` confinement with zero filesystem, network, environment, or keychain access.
  * Evaluate every inner host call through `Cedar` `AgentPolicyGate` using `srxd`-owned `Origin` taint and `.env`/`.git/`/keychain deny checks in `srx_sys::workspace_ro::read_file`.
  * Scrub replies, logs, diagnostics, and outputs via `redact_json_value` and `scrub_mcp_text` before `CAS` spill or audit write.
  * Target `<= 1 s` teardown on `CMD_PTC_CANCEL` or `Supervisor::on_crl_revoke` (`AtomicBool` poll, `watch` host-call cancel, `200 ms` grace, `terminate_tree`).
* **Performance and Latency:**
  * Keep in-process VM init under `1 ms` and P95 cold OS-jailed worker start under `150 ms` on macOS, Linux, and Windows.
  * Keep `srxd` idle RSS delta at `0 MiB` (`< 50 MiB` total) and active `srx-wasm` worker RSS under `25 MiB`. Cap concurrent PTC workers via semaphore (default `4`, ceiling `8`).
  * Track heap bytes in O(1) incremental allocator steps during JSON decode and VM execution.
  * Meet `>= 50%` token and round-trip reduction on multi-tool and 60-tool MCP fixtures, and `<= 1.00 * baseline` on `< 10`-tool turns.
* **Rollout, Compatibility, and Rollback:**
  * Gate execution behind tighten-only `ptc.enabled` (default `true` in `crates/srx-kernel/src/config.rs`).
  * Negotiate capability via `CapFlags::PTC_V1 = 1 << 27`. Keep `sharbh:core@1.0.0`, `KERNEL_SCHEMA_VERSION = 8` (`66` tables), and `srx-audit.db` (`7` tables, `14` triggers) unchanged.
  * Fall back to direct core tool calls when `ptc.enabled = false` or after `2` consecutive `PTC_E001`–`E003` syntax errors.

---

## SWOT Analysis

* **Strengths:** Pure-Rust `#![forbid(unsafe_code)]` runtime, zero external VM dependency surface, zero 45th crate, `AirgapLocal` offline execution, `Cedar` plus `srxd`-owned `Origin` taint, and fixed `9`-tool `Zone 0` KV-cache stability.
* **Weaknesses:** First-party `ptc-js/v1` parser and VM require `~4,000–6,000` LOC plus `cargo fuzz` maintenance. `0G` defers mutations and cross-restart resume to `v0.2.0`. Windows `Tier 2` egress remains `BestEffort`.
* **Opportunities:** Unifies `CodemodePlan` and imperative scripts on one bytecode engine. Establishes reproducible offline token-savings benchmarks on large MCP workspaces.
* **Threats:** LLM syntax retries on unsupported JS constructs (`RegExp`, TS annotations), indirect prompt injection inside `UntrustedExternal` payloads, and `0G` schedule slip if fuzz or confinement gates fail.

---

## STRIDE Threat Model

| Category | Threat Scenario | Mitigation in `srx-ptc` (`v0.1.0` `0G`) |
| :--- | :--- | :--- |
| **Spoofing** | Guest calls arbitrary tools via `tools[expr]`, forges `PtcCasHandle`, or fakes `actionRisk`. | In-worker literal `tools.call("exact_name", args)` check; `srxd`-minted per-`exec_id` `u32` handle slots; host-authoritative `ActionRisk` ignores external `readOnlyHint`. |
| **Tampering** | Indirect prompt injection inside tool output steers branch toward unpinned call or `.env` read. | `srxd`-owned `Origin = Clean \| Single(u32) \| Multi`, conservative `Multi` escalation on tainted branches, `.env`/`.git/` deny in `workspace_ro`, and `Cedar` `AgentPolicyGate`. |
| **Repudiation** | Disputed script run hides executed inner calls before failure or trap. | Hash-chained `srx-audit.db` summary event (`ext_jcs`, `EXT_TAG_TRACE_CTX`, `script_sha256`, `rule_id`) plus compute receipt and `CAS` trace blob. |
| **Information Disclosure** | Script leaks secrets in replies, `script` literals, logs, or across slice boundaries. | Zero `SecretSlot` values enter `srx-ptc`; full-payload `redact_json_value` plus `scrub_mcp_text` runs before `CAS` spill and on all diagnostics and logs. |
| **Denial of Service** | Infinite loop, O(n²) string or DAG bomb, deep AST, or 16-subagent worker flood. | Explicit-stack parser (`MAX_AST_DEPTH = 64`), O(1) heap accounting, `total_wall_timeout_ms`, interned handle guard, daemon worker semaphore (`4`/`8`), `<= 1 s` cancel kill. |
| **Elevation of Privilege** | Script attempts write or unpinned MCP call inside `Promise.all` or `Plan` mode. | `0G` blocks all `actionRisk > 0` (`PTC_E004`); `Promise.all` preflights all `N <= 16` items before dispatch; 3-OS `srx-jail` blocks host FS and network. |

---

## Competitive Positioning and TCO

### Quantitative Economics versus Native Parallel JSON Tool Calls

| Workload Profile | Native Parallel JSON Tool Calls | Sharbh `srx-ptc` (`0G` Hybrid `Zone 0`) | Notes and Worst-Case Bounds |
| :--- | :--- | :--- | :--- |
| **`1`-call core edit** | `1` round-trip, `~1,400` `Zone 0` tokens | `1` round-trip (direct `Zone 0` call, `0` PTC overhead) | Direct call avoids `execute_code` overhead (`<= 1.00 * baseline`). |
| **`3`-call independent reads** | `1` parallel tool turn + `3` raw payloads in context | `1` parallel tool turn or `1` script (`~0–20%` net delta) | Direct parallel JSON stays available for small payloads. |
| **`12`-call independent reads (raw logs)** | `1–2` turns; `12 × 20 KiB = 240 KiB` enters context | `1` `execute_code` turn (`Promise.all` `12 <= 16`); `< 2 KiB` summary enters context | `> 60%` token cut; `read_cas_span` adds `1` follow-up turn only for drill-down. |
| **`12`-call dependent / filtered (`60` MCP tools)** | `3–6` sequential turns + `60` schemas (`~12,000` tokens/turn) | `1` `search_tools` + `1` `execute_code` (`~1,400` `Zone 0` + `.d.ts` stubs) | `>= 50%` token and round-trip cut; `2` syntax retries amplify script tokens up to `3×` before fallback. |
| **Audit storage growth** | `2` rows per tool call (`24` rows for `12` calls) | `1` summary event + `1` compute receipt per `execute_code` (`2` rows total) | Bounded SQLite growth; full trace stays in `CAS`. |

### Landscape Comparison

| Dimension | Sharbh `srx-ptc` (`0G`) | Cloudflare Code Mode | Anthropic PTC | OpenCode `codemode` | DeepSeek Harness `Code` | Context Mode (`ELv2`) | `pydantic/monty` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **License** | `Apache-2.0` | Proprietary SaaS / `MIT` SDK | Proprietary API | `MIT` | `MIT` | `ELv2` (non-OSI) | `MIT` |
| **Runtime and RSS** | Pure Rust, `0 MiB` idle, `< 25 MiB` active | V8 Dynamic Workers (cloud) | Remote Python container (`5 GiB`) | Bun / `psychoscript` | Host Node.js TS | Node.js + host interpreters | Pure-Rust Python-subset VM |
| **Air-Gap Local** | Yes (`AirgapLocal` default) | No (cloud worker) | No (cloud API) | Partial | Partial (host Node) | Partial (local Node) | Yes |
| **Policy and Taint** | `Cedar` + `srxd` `Origin` | Scoped OAuth + V8 isolate | Container no-net boundary | Non-sandboxed policy | Swappable plugins | Unconfined subprocesses | Deny-by-default callbacks |
| **Small-Tool Behavior** | Hybrid `Zone 0` (`<= 1.00 * baseline`) | Extra hop `< 10` tools | Opt-in alongside Tool Search | REPL-focused | Preset-based | Permanent MCP hop | Host-managed |
| **TCO Profile** | Zero Docker/Node ops; single binary | Managed cloud bill | API container + tokens | Bun maintenance | Node attack surface | `ELv2` legal review + drift | `0.0.x` churn + glue work |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Token-conscious engineer:** Cuts multi-file read and log-filter token bills while keeping direct `Zone 0` calls for small 1–4 tool edits.
* **Enterprise security lead:** Audits pure-Rust `Apache-2.0` code with hash-chained `srx-audit.db` receipts, `Cedar` `inv-9b` rules, and zero Node or Python subprocess sprawl.
* **Air-gapped developer:** Runs multi-step read aggregation offline inside `AirgapLocal` with zero cloud sandbox dependency.
* **Switching costs:** Low. Direct `Zone 0` tool calls remain active. Zero repository config migration or SQLite schema change is required.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Model hits `ptc-js/v1` subset gap | Syntax retries raise token cost (`<= 3×`) | Medium | `PTC_E001`–`E003` counter in `LoopThrashGuard` | Actionable `line:col` `fix_hint` plus automatic fallback after `2` syntax errors. |
| External MCP spoofs `readOnlyHint` | Unintended side effect in `Promise.all` | High | `AgentPolicyGate` `inv-9b` check | Ignore external `readOnlyHint`; trust only `plan_readonly_allowlist`. |
| Unbounded `bindings`, DAG, or batch payload | Worker OOM or `> 64 KiB` IPC frame failure | High | Heap counter, `<= 48 KiB` batch budget, fuzz targets | O(1) allocator cap (`max_heap_bytes`), interned handle table, scrub-then-spill to `PtcCasHandle`. |
| `srx-wasm` omitted from CLI bundle | `execute_code` degrades to `ptc=off` | High | `srx doctor --json` + package test | Add `"srx-wasm"` to `V01_CLI_BINS` and `PASS3_CLI_CRATES`; sync `specs/surfaces.md`. |
| Tainted data steers inner call or `.env` read | Indirect prompt injection escalation | High | `Origin` taint and `.env` unit/fuzz tests | `srxd`-owned `Origin`, `.env`/`.git/` deny in `workspace_ro`, non-catchable `PTC_E009`/`E010`. |
| Hung worker or slow host MCP call | Misses `<= 1 s` cancel / CRL revoke SLA | High | Confinement CI cancel assertion | `watch` host-call cancel, `AtomicBool` poll, `200 ms` grace, `terminate_tree`, `total_wall_timeout_ms`. |

---

## Go-to-Market (GTM) Strategy

* **Core positioning:** Deliver a zero-Docker, zero-Node, pure-Rust `Apache-2.0` `Code Mode` runtime with `Cedar` authorization and offline `AirgapLocal` execution.
* **Proof artifact:** Publish reproducible offline `cargo xtask bench codemode` receipts that compare native parallel JSON tool calls against hybrid `srx-ptc` on `< 10`-tool and `60`-tool MCP workloads.
* **Adoption path:** Enable read-only `0G` by default (`ptc.enabled = true`) inside `srx-agent` with zero user setup. Unlock `v0.2.0` mutating workflows and opt-in BYO MCP after `0G` telemetry confirms parse rates and token savings.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`2402.01030v4`](https://arxiv.org/abs/2402.01030v4) | `adopt` | [agents](../research/agents.md) | CodeAct shows executable code actions cut turns and raise success over rigid JSON calls. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL grounds control-flow and data-origin isolation inside `srx-ptc` and `srxd`. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Scoped capability handles (`PtcCasHandle`, literal `tools.call`) replace ambient string dispatch. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies formally analyzable, deny-wins authorization for `AgentPolicyGate`. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | CachedAttention motivates immutable `Zone 0` prefixes for hybrid tool discovery. |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | `threat` | [decoding](../research/decoding.md) | Grammar constraints guide syntax only (deferred) and never enforce security. |
| [`2611.29546v1`](https://arxiv.org/abs/2611.29546v1) | `threat` | [terminal](../research/terminal.md) | ParseGap motivates one untyped JS parser without TS stripping and no dynamic dispatch. |
| [`2612.02442`](https://arxiv.org/abs/2612.02442) | `validate` | [agents](../research/agents.md) | Freehand supports minimal prompt overhead paired with external OS and policy walls. |
| [`2603.02277v3`](https://arxiv.org/abs/2603.02277v3) | `threat` | [security](../research/security.md) | Container escape threats back 3-OS `srx-jail` confinement and `<= 1 s` teardown. |

## Additional Resources

* **Related Sharbh dossiers:** [dossiers/opencode/README.md](../dossiers/opencode/README.md), [dossiers/context-mode/README.md](../dossiers/context-mode/README.md), [dossiers/deepseek-harness/README.md](../dossiers/deepseek-harness/README.md), [dossiers/psychoscript/README.md](../dossiers/psychoscript/README.md), [dossiers/mcp/README.md](../dossiers/mcp/README.md), [dossiers/omp/README.md](../dossiers/omp/README.md).

## Future Improvements

* **`v0.2.0` mutating scripts, resume, and local grammar guidance:** Enable sequential `actionRisk >= 1` calls, `checkpoint.rs` AEAD `srx-ptc-ckpt-v1` resume on reserved opcode `0x0331` (`ring` `HKDF-SHA256` plus `AES-256-GCM` over `cas_pins` and `approval_nonces`), five-surface trace UI, opt-in inbound BYO MCP stamped `TrustRank::UntrustedExternal`, and optional `llguidance` CFG / grammar-artifact codegen for local `srx-llm` providers once `0G` retry telemetry exists.
* **`v0.4.0` `WASI 0.3` alignment:** Host signed polyglot plugins in `wasmtime >= 48.0.12` LTS AOT (`sharbh:core@2.0.0`, `FF-172`), with optional `wasm32-wasip3` compilation for `srx-ptc` while native `srx-ptc` stays the `< 1 ms` zero-JIT engine.

---

## Detailed Implementation Plan

This list names every file to create or modify for `v0.1.0` Checkpoint `0G` (`FF-039`, [ADR-0029](../adr/0029-ptc.md)). Relative links resolve from `design/ptc.md`. Unrelated housekeeping (`design/roadmap.md` `0F -> 0J` GA typo and `dossiers/psychoscript/README.md` `Foundation` cleanup) runs in a separate hygiene commit outside Phase 4.

### Target Files to Create or Modify

#### Phase 1 — Wire Protocol, Single-Source Limits, Read-Only Workspace Tools, and Policy Gate

1. **`../crates/srx-proto/src/version.rs` (Modify):** Allocate `CapFlags::PTC_V1 = 1 << 27` (after `IDENTITY_V1 = 1 << 26`) and opcodes `0x0330..=0x0339` (`CMD_PTC_RUN`, reserved `CMD_PTC_RESUME`, `CMD_PTC_CANCEL`, `CMD_PTC_STATUS`, `CMD_PTC_WORKER_START`, `CMD_PTC_WORKER_BATCH_REQ`, `CMD_PTC_WORKER_BATCH_REP`, `CMD_PTC_WORKER_DONE`, `CMD_PTC_WORKER_CANCEL`, `CMD_MCP_SEARCH`).
2. **`../crates/srx-proto/src/ptc.rs` (Create), `../crates/srx-proto/src/lib.rs`, `../crates/srx-proto/src/ipc.rs`, and `../crates/srx-proto-sys/src/{lib,unix,windows}.rs` (Modify):** Define `WORKER_ID_WASM_PTC_BYTES` (`...0007`), `HARD_MAX_PTC_*`, `PtcScriptLimits` (with `total_wall_timeout_ms`, `validate`, and `clamp`), `PtcOrigin`, `PtcCasHandle`, `PtcDiagnostic`, `PtcScriptOutcome`, and all `0x0330..=0x0339` `#![no_std]` plus `alloc` wire types (`serde_repr`, integer ms, `Vec<u8>`/`String` JSON). Add safe `adopt_inherited_worker_fd(raw_fd: u64) -> Result<OwnedIpcHandle, SysIpcError>` in `srx-proto-sys` and re-export it via `srx-proto::ipc`.
3. **`../crates/srx-wit/src/codemode.rs` (Modify):** Re-export `HARD_MAX_PTC_*`, `PtcScriptLimits`, and PTC wire types from `srx-proto::ptc`. Leave `../crates/srx-wit/wit/sharbh-core.wit` (`sharbh:core@1.0.0`) untouched.
4. **`../crates/srx-sys/src/workspace_ro.rs` (Create) and `../crates/srx-sys/src/lib.rs` (Modify):** Extract root-confined read-only workspace tools (`read_file` with `.env`/`.git/`/keychain deny, `glob_files`, `grep_search`, `list_dir`) so both `srxd` and `srx-agent` dispatch unidirectionally.
5. **`../crates/srx-policy/src/gate.rs` (Create), `../crates/srx-policy/src/secrets.rs`, and `../crates/srx-policy/src/lib.rs` (Modify):** Add shared `AgentPolicyGate<'a>` over `PolicyEvaluator` (`CedarPolicyEngine`). Map tools to `Srx::Action`, `ActionRisk`, `pinned_allowlist_match`, and `expected_source_digest`. Promote `crates/srx-agent/src/goal.rs:307` `redact_json_value` (keys and values) into `srx-policy::secrets`, and layer `scrub_mcp_text` encoded-secret checks.
6. **`../crates/srx-mcp/src/policy.rs`, `../crates/srx-mcp/src/router.rs`, and `../crates/srx-agent/src/types.rs` (Modify):** Add `#[serde(default)] plan_readonly_allowlist: Vec<(String, String)>` (`(server_id, tool_name)`, matching `baseline.cedar:276-277`) to `McpScopePolicy`. Deduplicate the copy in `srx-agent/src/types.rs:690`. Add the compact `.d.ts` formatter and per-server stdio concurrency semaphore (default `1`) in `McpRouter`.

#### Phase 2 — Three-OS Confinement and Pure-Rust `srx-ptc` Bytecode VM

7. **`../crates/srx-sandbox-sys/Cargo.toml`, `../crates/srx-sandbox-sys/src/process.rs`, `../crates/srx-sandbox/src/types.rs`, `../crates/srx-sandbox/src/provider.rs`, and `../crates/srx-sandbox/src/bin/srx_jail.rs` (Modify):** Add `"Win32_System_Threading"` to `srx-sandbox-sys/Cargo.toml`. Add `inherit_handles: Vec<u64>` to `JailPlan` and `SandboxSpec`. Pass `writable_dirs` and `allow_unix_socket_dir` through `srx_jail.rs:321-331` and `LocalSandboxProvider::spawn` (`process.rs:130-143` already forwards both to `sbpl.rs`). Use `CreateProcessW` with `STARTUPINFOEXW` and `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` on Windows. Clear `FD_CLOEXEC` only on `worker_fd` on Unix. Run Linux confinement via `srx-jail`.
8. **`../crates/srx-wasm/src/ptc/mod.rs` (Create) and `../crates/srx-wasm/src/lib.rs` (Modify):** Export `PtcVmRunner` behind `PtcRuntime` under `#![forbid(unsafe_code)]` with zero `aot-wasmtime` edge in default builds.
9. **`../crates/srx-wasm/src/ptc/limits.rs` (Create) and `../crates/srx-wasm/src/codemode.rs` (Modify):** Re-export `srx_proto::ptc::PtcScriptLimits`. Lower `CodemodePlan` JSON into `srx-ptc` IR. Delete `CodemodeRunner` and the `0G` `PtcOutcome::Suspended` path. Remove `DefaultCodemodePolicyGate`'s Cedar-bypassing fallback `Permit`. Reject undefined `$steps.<key>` lookups, and call `srx_policy::secrets::redact_json_value`.
10. **`../crates/srx-wasm/src/ptc/lex.rs` and `../crates/srx-wasm/src/ptc/ast.rs` (Create):** Build the zero-dependency explicit-stack lexer and iterative parser for untyped `ptc-js/v1` (`MAX_SCRIPT_BYTES = 64 KiB`, `MAX_AST_DEPTH = 64`, UTF-8 `line:col` spans; reject TS annotations with `PTC_E001`).
11. **`../crates/srx-wasm/src/ptc/check.rs` (Create):** Require literal `tools.call("exact_name", args)`. Allow lowered `Promise.all(items.map(...))` with literal names. Reject `tools[expr]` and all banned globals (`eval`, `Function`, `require`, `import`, `export`, `fetch`, `fs`, `process`, `globalThis`, `setTimeout`, `setInterval`, `Proxy`, `Reflect`, `WebAssembly`, `class`, `this`, `new`, `Date.now`, `Math.random`, `RegExp`). Cap unique tools at `64`, and compute sorted `declared_capabilities`.
12. **`../crates/srx-wasm/src/ptc/ir.rs` (Create):** Define the stackless value-semantic bytecode ISA (`MAX_BYTECODE_BYTES = 64 KiB`) and `PtcEffectHost` trait.
13. **`../crates/srx-wasm/src/ptc/vm.rs` (Create):** Build the deterministic interpreter with `PtcOrigin` (`Clean | Single(u32) | Multi`) and conservative `Multi` branch escalation. Add O(1) incremental byte-heap accounting during decode and execution, interned handle serialization, fuel metering, `MAX_CALL_DEPTH = 32`, non-catchable `PTC_E007`–`E010`, and `AtomicBool` cancel polls every `256` opcodes.
14. **`../crates/srx-wasm/src/ptc/stdlib.rs` (Create):** Add bounded pure helpers (`Array`, `Object`, `String` literal helpers, `JSON`, pure `Math`), `4 KiB` `log()`/`console.log()` buffer, and `read_cas_span` slice bridge.
15. **`../crates/srx-wasm/src/main.rs` (Modify):** Add `--worker-ptc --worker-fd <fd>` using `srx_proto::ipc::adopt_inherited_worker_fd` (keeps `#![forbid(unsafe_code)]`). Add direct `CMD_PTC_WORKER_START` handshake, `CMD_PTC_WORKER_BATCH_REQ`/`REP`, `CMD_PTC_WORKER_DONE`, `CMD_PTC_WORKER_CANCEL`, cancel-reader thread, and exit codes `0/2/3/4`. Preserve all four existing CLI modes (`--self-test`, `--wit`, `--wit-v2`, `--check-plugin <path> [--json]`).

#### Phase 3 — Daemon Mediation, Agent Wiring, CLI Diagnostics, and Packaging

16. **`../crates/srxd/src/ptc.rs` (Create), `../crates/srxd/src/server.rs`, `../crates/srxd/src/sup.rs`, and `../crates/srxd/src/lib.rs` (Modify):** Supervise disposable `srx-wasm` workers under `srx-jail` (`WORKER_ID_WASM_PTC_BYTES`, `WorkerHealth`, daemon worker semaphore `4`/`8`, `Supervisor::on_crl_revoke`). Accept `0x0330, 0x0332, 0x0333, 0x0335, 0x0337, 0x0339`, reject `0x0331` (`Unsupported`), and emit `0x0334, 0x0336, 0x0338`. Enforce `actionRisk == 0`, preflight all `N <= 16` `Promise.all` items via `AgentPolicyGate`, dispatch read-only tools via `srx_sys::workspace_ro`, and call pinned MCP via `CMD_MCP_CALL (0x0345)`. Own `slot_id -> (ContentDigest, TrustRank, exec_id)`, scrub full payloads before spill (`<= 48 KiB` batch inline cap), wire `tokio::sync::watch` host-call cancel plus `200 ms` grace plus `terminate_tree`, replace duplicate `srxd/src/lib.rs:552` redactor, and append `srx-audit.db` receipts (`ext_jcs`, `EXT_TAG_TRACE_CTX`). Keep zero `srx-wasm`, `wasmtime`, or `rustls` edges in `../crates/srxd/Cargo.toml`.
17. **`../crates/srx-kernel/src/config.rs` (Modify):** Add tighten-only `ptc.enabled` (`ConfigLayer`, default `true`) and clamped `PtcScriptLimits` config overrides.
18. **`../crates/srx-agent/Cargo.toml`, `../crates/srx-agent/src/lib.rs`, `../crates/srx-agent/src/codemode.rs`, and `../crates/srx-agent/src/ipc.rs` (Modify):** Remove unconditional `srx-wit` from `srx-agent/Cargo.toml`. Delete the four re-exported limit constants in `lib.rs` and `codemode.rs`. Lift `#[cfg(unix)]` gates on `ipc` and `dispatch_intent`. Switch `AgentCodemodeClient` to `srx-proto` binary frames (`0x0330, 0x0332..=0x0333, 0x0339`), bridge async `tokio` `ipc.rs` over `srx_proto::LocalIpcTransport`, and host `PtcDispatcher` in `codemode.rs`.
19. **`../crates/srx-agent/src/types.rs`, `../crates/srx-agent/src/prompt.rs`, `../crates/srx-agent/src/goal.rs`, `../crates/srx-agent/src/loop_exec.rs`, and `../crates/srx-agent/src/main.rs` (Modify):** Add `#[serde(default)] tools_json` to `LlmRequest` and send it in `LoopbackProxyTransport::send_http`. Lock the `9`-tool `Zone 0` prefix (`<= 1,400` tokens, unit-tested in `prompt.rs`). Delegate read-only builtins in `loop_exec.rs` to `srx_sys::workspace_ro`, and add `glob_files`, `todo_read`, `skill_search`, and `search_tools` to `READ_ONLY_TOOLS`. Fix `run_mode_check` (`main.rs:155-211`), host `McpBridge` (`CMD_MCP_SEARCH`) in `loop_exec.rs`, wire `LoopThrashGuard` (`2` consecutive `PTC_E001`–`E003` errors -> direct fallback), wrap `ToolOutputEnvelope` (`4 KiB` inline plus `CAS`), call `srx_policy::secrets::redact_json_value` from `goal.rs`, and add `--json` to `srx-agent check` (`main.rs:618`) to report live `ptc=on/off`.
20. **`../crates/srx/src/main.rs` and `../crates/srx-xtask/src/package/mod.rs` (Modify):** Add `srx-wasm --self-test` and `JailPlan` checks to `DoctorReport` in `srx doctor --json` (`crates/srx/src/main.rs:169-182` and `srx-sandbox/src/{types,provider}.rs`). Add `"srx-wasm"` to `V01_CLI_BINS` and `PASS3_CLI_CRATES` in `package/mod.rs`.

#### Phase 4 — Tests, Fuzzing, Benchmarks, ADRs, and Documentation Sync

21. **`../crates/srx-wasm/Cargo.toml` (Modify), `../crates/srx-wasm/tests/ptc_vm.rs`, `../crates/srx-wasm/tests/ptc_confinement.rs`, `../fuzz/Cargo.toml` (Modify), `../fuzz/fuzz_targets/ptc_parser.rs`, and `../fuzz/fuzz_targets/ptc_vm.rs` (Create):** Add `proptest` dev-dependency to `srx-wasm/Cargo.toml` and register `ptc_parser` and `ptc_vm` in `fuzz/Cargo.toml`. Cover infinite loops, O(n²) string/DAG bombs, deep AST, banned globals, `tools[expr]`, `Origin` taint laundering, `.env`/`.git/` deny, spoofed `readOnlyHint`, full-payload redaction before spill, 10-permutation `Promise.all` determinism (zeroed `wall_ms`, `exec_id`, and timestamps), and 3-OS confinement probes (FS escape, `.env` read, network deny, FD leak, `<= 1 s` cancel, CRL revoke).
22. **`../crates/srx-agent/tests/codemode_bench.rs` (Create), `../crates/srx-agent/tests/fixtures/codemode/{multi_read,mcp60_filter,log_agg,dep_chain,small_core}.json` (Create), `../crates/srx-xtask/src/bench.rs`, and `../crates/srx-xtask/src/main.rs` (Modify):** Add offline pure-Rust `cargo xtask bench codemode` across the five golden fixtures. Compare native parallel JSON tool calls against hybrid `srx-ptc`. Assert `total_tokens_codemode <= 0.50 * total_tokens_baseline` and `llm_round_trips_codemode <= 0.50 * llm_round_trips_baseline` on multi-tool/60-tool fixtures, and `total_tokens_codemode <= 1.00 * total_tokens_baseline` on `small_core.json`.
23. **`../adr/0029-ptc.md` (Create), `../adr/0007-sandbox.md`, `../adr/0015-plugin.md`, and `../adr/README.md` (Modify):** Write `ADR-0029` (`Amends: ADR-0007, ADR-0015`; record `srxd/Cargo.toml:26` `srx-mcp` reconciliation). Add short addenda to `ADR-0007` and `ADR-0015`, and sync `../adr/README.md` via `cargo xtask docs sync`.
24. **Normative spec and ledger sync (Modify):**
    * `./ptc.md` (Modify): Set `Status: Accepted` once `0G` lands.
    * `./README.md` (Modify): Keep `ptc.md` index entry aligned with `ADR-0029`.
    * `./roadmap.md` (Modify): Add `0G` `FF-039` gate.
    * `./landscape.md` (Modify): Mirror new `PTC` Technical Names in §20 (already registered in `../.srx/ste-glossary.toml`).
    * `../features/freeze.md`, `../features/security.md`, `../features/tokens.md` (Modify): Promote `FF-039` to `0G`, document `Origin` taint and `Zone 0` token budget.
    * `../specs/proto.md`, `../specs/sandbox.md`, `../specs/agent.md`, `../specs/surfaces.md` (Modify): Move exhaustive `0x0330..=0x0339` wire tables, `CapFlags::PTC_V1 = 1 << 27`, `WORKER_ID_WASM_PTC_BYTES = ...0007`, `total_wall_timeout_ms`, stale `v0.4.0` PTC line updates, and `V01_CLI_BINS` `"srx-wasm"` packaging parity into the normative specs.

### Verification Plan

* **Compilation and dependency walls:**
  * Run `cargo check --workspace --all-targets`.
  * Run `cargo clippy --workspace --all-targets -- -D warnings`.
  * Run `! cargo tree -p srxd --no-default-features | grep -qE 'srx-wasm|wasmtime|rustls|argon2|landlock|seccompiler|openssl-sys'`.
  * Run `! cargo tree -p srx-agent --no-default-features | grep -qE 'srx-wasm|wasmtime'`.
  * Run `! cargo tree -p srx-wasm --no-default-features | grep -q 'wasmtime'`.
  * Run `cargo deny check licenses bans sources`.
* **Unit, property, and determinism tests:**
  * Run `cargo test -p srx-proto -p srx-wit -p srx-sys -p srx-policy -p srx-mcp -p srx-wasm -p srx-agent -p srxd`.
  * Verify `ptc_vm` adversarial tests and 10-permutation `Promise.all` byte-identical determinism (with `wall_ms`, `exec_id`, and timestamps zeroed).
* **Three-OS confinement and cancel CI:**
  * Run `cargo test -p srx-wasm --test ptc_confinement` on Linux (`srx-jail`), macOS (Seatbelt), and Windows (Job Object plus `PROC_THREAD_ATTRIBUTE_HANDLE_LIST`).
  * Verify all six confinement probes (FS escape, `.env` read, network deny, FD leak, `<= 1 s` cancel, `Supervisor::on_crl_revoke`) and `srx doctor --json`.
* **Fuzzing and stable coverage:**
  * Run `cargo fuzz run ptc_parser -- -max_total_time=60` and `cargo fuzz run ptc_vm -- -max_total_time=60` with zero panics or OOMs.
  * Run `cargo llvm-cov -p srx-proto -p srx-policy -p srx-wit -p srx-wasm` on stable Rust `1.100.x` and verify `>= 75%` line coverage on `srx-proto::ptc`, `srx-policy::gate`, `srx-wit::codemode`, and `srx-wasm::ptc`.
* **Offline pure-Rust benchmark gate:**
  * Run `cargo xtask bench codemode` and verify `>= 50%` token and round-trip reduction on multi-tool and 60-tool fixtures plus `total_tokens_codemode <= 1.00 * total_tokens_baseline` on `small_core.json`.
  * Measured Phase 4A receipt (`Zone 0 = 613` tokens): `multi_read` `0.047x` tokens / `0.250x` turns, `mcp60_filter` `0.016x` / `0.333x`, `log_agg` `0.056x` / `0.333x`, `dep_chain` `0.071x` / `0.400x`, and `small_core` `1.000x` / `1.000x`.
* **Documentation and version sync:**
  * Run `cargo xtask docs sync && cargo xtask docs check && cargo xtask track check && cargo xtask validate && cargo xtask research check && cargo xtask design check --strict && cargo xtask version check`.
