# Sharbh Programmatic Tool Calling (Code Mode) Design

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-24`
* **Scope:** Pure-Rust read-only `srx-ptc` Code Mode inside `crates/srx-wasm/src/ptc/` (`v0.1.0` Checkpoint `0G`, `FF-039`), cardinality-adaptive hybrid tool discovery, `Cedar` `AgentPolicyGate` with VM taint tracking, and staged `v0.2.0` / `v0.4.0` evolution.
* **Cross-References:** [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md) | [ADR-0015: Unified Plugin Ecosystem](../adr/0015-plugin.md) | [Design Index](./README.md) | [Roadmap](./roadmap.md) | [Feature Freeze](../features/freeze.md) | [Sandbox Spec](../specs/sandbox.md) | [Agent Spec](../specs/agent.md) | [Proto Spec](../specs/proto.md) | [Surfaces Spec](../specs/surfaces.md)

---

## Overview

Sharbh promotes `FF-039` (`Code Mode` / `Programmatic Tool Calling`) from `v0.4.0` into `v0.1.0` Checkpoint `0G`. This work stays inside the frozen `44`-crate `Track A` cap (`38 + 3 + 0 + 3 = 44`).

`Code Mode` lets `srx-agent` replace sequential JSON tool round-trips with one bounded script. That script executes loops, branches, filters, aggregation, and parallel read calls inside a disposable, OS-confined `srx-wasm` worker. The worker returns a compact summary instead of raw intermediate payloads.

Sharbh separates the host engine from the guest script dialect:

* **Host runtime (100% pure Rust):** `srx-ptc` runs inside `crates/srx-wasm/src/ptc/` under `#![forbid(unsafe_code)]` and `alloc`-only core logic. It links zero Node.js, Bun, Python, C/QuickJS, or Cranelift/`wasmtime` code in `v0.1.0`.
* **Guest dialect (LLM-emitted notation):** Models write scripts in a narrow strict async JS/TS subset. Per-turn `rustc` compilation and Rust-syntax scripting engines fail latency, snapshot, or model-accuracy gates.

Sharbh delivers `Code Mode` in three stages:

* **`v0.1.0` (`0G`, Locked Scope):** Strictly read-only (`actionRisk == ActionRisk::ReadOnly (0)`), internal to `srx-agent`, with hybrid `Zone 0` tool discovery and standard `ToolOutputEnvelope` plus `CAS` trace output.
* **`v0.2.0` (Staged):** Sequential in-script mutations (`actionRisk >= 1`), encrypted `CAS` cross-restart suspend/resume (`srx-ptc-ckpt-v1`), custom five-surface trace UI, and opt-in inbound BYO CLI MCP exposure.
* **`v0.4.0` (`WASI 0.3` Alignment):** `wasmtime >= 48.0.12` LTS AOT hosts signed polyglot durable plugins (`sharbh:core@2.0.0`, `FF-172`). `srx-ptc` stays the permanent `< 1 ms` zero-JIT ephemeral script engine.

### Four-Layer Taxonomy

| Layer | Milestone & Owner | Artifact | Purpose |
| :--- | :--- | :--- | :--- |
| **Declarative `CodemodePlan`** | `v0.1.0` (existing) `srx-wit`, `srx-wasm` | Linear JSON DAG (`<= 64` steps, `$prev`, `$steps.<alias>`) | Deterministic step sequences with zero loops or branches. |
| **Scripted `srx-ptc` `Code Mode`** | `v0.1.0` `0G` (`FF-039`) `srx-wasm::ptc` | Ephemeral strict async JS/TS-subset script on bytecode IR | Multi-hop read, filter, aggregate, and bounded `Promise.all` fan-out. |
| **Passive Context Virtualization** | `v0.1.0` `0C`/`0F` `srx-store`, `srx-index`, `srx-agent` | `ToolOutputEnvelope`, `CAS` spill (`4 KiB`), `read_cas_span`, FTS5/BM25 | Keeps large raw outputs outside model context. |
| **Signed `WASI 0.3` Durable Plugins** | `0G` `module.rs` -> `v0.4.0` `wasmtime` AOT | Signed `.wasm` components (`plugin.toml`, `plugins.lock`) | Third-party persistent extensions (`ADR-0015`, `FF-172`). |

---

## Key Terms and Technical Names

| Term | Definition |
| :--- | :--- |
| **`Programmatic Tool Calling` (`PTC`)** | Declared `TN`: execution model where a model emits one script to orchestrate tool calls. |
| **`Code Mode`** | Declared `TN`: Sharbh feature name for `PTC` (`FF-039`), distinct from `Build`/`Plan`/`Explore`/`Design Mode`. |
| **`CodemodePlan`** | Declared `TN`: existing linear JSON step pipeline in `srx-wit::codemode` and `srx-wasm::codemode`. |
| **`PtcRuntime`** | Declared `TN`: trait boundary in `srx-wasm` for bounded script execution. |
| **`srx-ptc`** | Declared `TN`: internal pure-Rust bytecode VM module at `crates/srx-wasm/src/ptc/`. |
| **`CasHandle`** | Declared `TN`: opaque invocation-scoped reference to a `CAS` blob. |
| **`AgentPolicyGate`** | Declared `TN`: single-hop `Cedar` authorization gate evaluating every host tool call. |
| **`ActionRisk`** | Declared `TN`: `srx-proto` enum (`ReadOnly = 0` through `DestructiveOrPrivilege = 5`). |
| **`TrustRank`** | Declared `TN`: ordered taint lattice (`UntrustedExternal < RepoUnverified < ToolOutput < UserGlobal < OperatorSigned`). |
| **`Zone 0`** | Declared `TN`: immutable startup system prompt prefix inside `PromptAssembler`. |
| **`Track A`** | Declared `TN`: frozen `44`-crate pure-Rust Sharbh ADE workspace. |

---

## The Problem

Sharbh users face four concrete problems on multi-tool and large-catalog workflows:

1. **Sequential round-trip latency and context bloat:** Standard JSON tool calls require one full model inference pass per step. Raw intermediate outputs enter conversation history and raise token cost.
2. **Large MCP catalog tax vs. small-catalog crossover trap:** Eagerly injecting `50–200+` MCP tool schemas inflates prompt tokens. Removing core built-ins behind a mandatory `search_tools` hop hurts `< 10–12`-tool turns by `30–80%` (because `srx-agent` ships `9` built-in workspace tools) and breaks `Zone 0` KV-cache prefixes.
3. **Unconfined rival runtimes and license conflicts:** Rival `Code Mode` tools rely on Node.js, Python, Docker, `ELv2` code (`context-mode`), or unconfined host processes. Those choices violate Sharbh's `< 50 MiB` `srxd` idle-RSS budget, `AirgapLocal` default, `Apache-2.0` clean-room rule, and `Cedar` policy boundary.
4. **Six live codebase defects in existing scaffolding:**
   * Three-crate limit drift: `srx-agent/src/codemode.rs` caps frames at `256 KiB`, host calls at `128`, and heap at `256 MiB`, whereas `srx-wasm/src/codemode.rs` permits `1 MiB` scripts, `2 MiB` checkpoints, `256` calls, and `64 MiB` heap.
   * Missing worker IPC: `crates/srx-wasm/src/main.rs` supports only `--self-test` and `--wit`, with zero `WorkerPipe` loop.
   * Policy bypass: `DefaultCodemodePolicyGate` skips `CedarPolicyEngine`, and `srx-wasm/src/codemode.rs` collapses `PolicyVerdict::RequireDeclassification` into `PolicyBlocked`.
   * Agent loop gaps: `crates/srx-agent/src/loop_exec.rs` hardcodes `pinned_allowlist_match: false` and `expected_source_digest: None`, and classifies `glob_files`, `todo_read`, and `skill_search` as `LocalStateWrite`.
   * Installer omission: `specs/surfaces.md` excludes `srx-wasm` from `v0.1.0` release installers.
   * Observability gap: `srx-audit.db` receives zero `PTC` receipts, and `EXT_TAG_TRACE_CTX` is absent on `Code Mode` calls.

---

## Goals

* **G-1 (Token and round-trip reduction):** Reduce total tokens by `>= 50%` and LLM round-trips by `>= 50%` on offline pure-Rust multi-tool and large-MCP benchmark fixtures without regression on `< 10`-tool turns.
* **G-2 (Pure-Rust runtime and crate cap):** Host `srx-ptc` inside `crates/srx-wasm/src/ptc/` under `#![forbid(unsafe_code)]`, with zero 45th crate, zero added `srxd` dependencies (`< 50 MiB` `srxd` idle RSS), `0 MiB` idle / `< 25 MiB` active `srx-wasm` worker, and `< 1 ms` VM startup.
* **G-3 (Read-only `0G` safety floor):** Restrict `0G` `execute_code` strictly to `actionRisk == ActionRisk::ReadOnly (0)` (built-in read-only tools plus operator-pinned `McpScopePolicy::plan_readonly_allowlist`), ignore untrusted external MCP `readOnlyHint`, cap `Promise.all` at `8–16` calls, preflight all batch calls before dispatch, and return batch results in input-index order.
* **G-4 (CaMeL taint and `Cedar` mediation):** Route every inner host call through 4-state `Cedar` `AgentPolicyGate`, enforce static literal tool names (`tools.call("exact_name", args)`), propagate VM taint, scrub strings at JSON leaves via `LinearSecretMatcher`, and guarantee `<= 1 s` hard-kill cancel.
* **G-5 (Cardinality-adaptive discovery):** Keep `6–9` core built-ins directly callable in the immutable `Zone 0` prefix (100% KV-cache retention) and expose `search_tools` plus `execute_code` alongside them with compact `.d.ts` stubs in append-only tool results.
* **G-6 (Zero schema and WIT breakage):** Leave `sharbh:core@1.0.0` untouched, keep `KERNEL_SCHEMA_VERSION = 6` unchanged, keep `srx-audit.db` frozen (`7` tables, `14` triggers), and consolidate all `PTC` limits in `srx-wit`.
* **G-7 (Observability and installer parity):** Emit `srx-audit.db` receipts with `EXT_TAG_TRACE_CTX`, add `srx doctor` checks, display runs through standard `ToolOutputEnvelope` plus `CAS` spans, and bundle `srx-wasm` in `v0.1.0` installers.
* **G-8 (Forward seam and strategic compliance):** Keep `srx-ptc-core` `alloc`-only and effect-isomorphic to `sharbh:core` WIT for `v0.2.0`/`v0.4.0`, and include Sharbh's six required analytical frameworks (`SWOT`, `STRIDE`, `Competitive Positioning and TCO`, `JTBD`, `FMEA`, `GTM`) in this design doc.

---

## Non-Goals

* **NG-1:** No in-script mutating tools (`actionRisk >= 1`) in `v0.1.0` `0G` (staged for `v0.2.0`).
* **NG-2:** No cross-restart encrypted `CAS` VM suspend/resume (`srx-ptc-ckpt-v1`) in `v0.1.0` `0G` (staged for `v0.2.0`).
* **NG-3:** No custom five-surface trace inspector UI in `v0.1.0` `0G` (reuse `ToolOutputEnvelope` plus `CAS`; staged for `v0.2.0`).
* **NG-4:** No inbound BYO CLI MCP exposure of `execute_code` in `v0.1.0` `0G` (staged for `v0.2.0`).
* **NG-5:** No Node.js, Bun, Python, QuickJS/C FFI, `boa_engine`, `Rhai`/`Rune`, `psychoscript`, or `wasmtime` (`WASI 0.3` AOT) inside `v0.1.0`.
* **NG-6:** No per-turn `rustc` compilation or bundled Rust toolchain.
* **NG-7:** No 45th `Track A` crate (`crates/srx-ptc`), no in-place edit to `sharbh:core@1.0.0`, and no new SQLite tables.
* **NG-8:** No dynamic bracket or wildcard tool dispatch (`tools[expr]`) and no trust in external MCP `readOnlyHint`.
* **NG-9:** No `Track B` `Shulni` dependency and no `ELv2` `context-mode` code reuse.

---

## Open Questions

None. All architectural questions resolved during drafting:

* **OQ-1 (ADR Numbering):** Claim proposed `adr/0026-ptc.md` (`ADR-0021` `morph`, `ADR-0022` `mesh`, `ADR-0023` `benchmarks`, `ADR-0024` `fix`, and `ADR-0025` `identity` precede it on `origin/main`).
* **OQ-2 (VM Taint Granularity):** Enforce per-value `Provenance { min_trust_rank: TrustRank, origin_bits: u64 }` (`16 B` bitmask indexing up to `64` script-level `ContentDigest` entries) plus a `pc_taint` control-flow stack inside `srx-ptc`.
* **OQ-3 (Guest Syntax Parser):** Implement a zero-dependency explicit-stack iterative recursive-descent parser inside `crates/srx-wasm/src/ptc/` (`#![forbid(unsafe_code)]`, zero external crates, zero transitive `unsafe`).

---

## Critical User Journeys (CUJs)

### CUJ 1: Multi-File Read and Aggregation in `AirgapLocal` (`v0.1.0` `0G`)

* **Given:** A developer opens a repository with `srx` in `AirgapLocal` mode (`PairXp`, `Tier2OsSandbox`). The agent must inspect `12` source files, extract matching error strings, and count occurrences per module.
* **When:** `srx-agent` invokes `execute_code` with one strict async JS/TS-subset script that calls `Promise.all` over `tools.call("read_file", ...)` and filters results inside `srx-wasm`.
* **Then:** `srxd` spawns one OS-confined `srx-wasm` worker over anonymous IPC, verifies every batch item is `actionRisk == 0` before dispatch, returns results in input-index order, and receives a compact `< 2 KiB` summary. Raw outputs never enter model context. `srx-audit.db` records a receipt with `EXT_TAG_TRACE_CTX`, and `ToolOutputEnvelope` stores the full execution trace in `CAS`.

### CUJ 2: Large MCP Catalog Discovery Without `Zone 0` Bloat

* **Given:** A session attaches `60` MCP tools across multiple servers. Only a subset appears on `McpScopePolicy::plan_readonly_allowlist`.
* **When:** The model calls `search_tools` for repository issues and then calls `execute_code` using the returned tool names and compact `.d.ts` signatures.
* **Then:** The `Zone 0` prompt keeps only the `6–9` core built-ins plus `search_tools` and `execute_code` (preserving provider KV-cache). `search_tools` appends compact `.d.ts` stubs with `[read-only | mutating]` annotations strictly as a tool result. `execute_code` executes allowlisted read-only MCP calls and rejects any unpinned external tool call under `Cedar` `inv-9b`.

### CUJ 3: Fail-Closed Defense Against Prompt Injection and Runaway Loops

* **Given:** A script reads an `UntrustedExternal` issue payload containing injected instructions, or emits a dynamic tool lookup (`tools[name]`), a hidden write call, or an infinite loop.
* **When:** `srx-ptc` compiles and executes the script inside the jailed `srx-wasm` worker.
* **Then:** Static checks reject `tools[name]` before worker spawn with a `PTC_E*` diagnostic (`line:col`, `fix_hint`). Runtime `AgentPolicyGate` traps hidden write calls as non-catchable `Forbid` (or `RequireDeclassification` with `taint_origin` and `source_digest`). Infinite loops hit fuel limits or the `<= 1 s` cancel timer (`AtomicBool` poll plus `200 ms` grace plus `terminate_tree`). The model receives a structured error with partial completed-call trace and never loops blindly.

---

## Technical Plan (Architecture)

This plan specifies the `v0.1.0` Checkpoint `0G` architecture for read-only `srx-ptc` `Code Mode` (`FF-039`, proposed `ADR-0026`). All execution stays pure Rust with zero 45th crate and zero new `srxd` dependencies.

### 1. Process Topology and Data Flow

```mermaid
flowchart LR
    Agent["srx-agent (Zone 0 + Loop)"] -->|"CMD_PTC_RUN (0x0330)"| Daemon["srxd (Worker Supervisor + Audit)"]
    Daemon -->|"Spawn + FD Pipe"| Jail["srx-jail (OS Sandbox)"]
    Jail -->|"--worker-ptc --worker-fd"| Wasm["srx-wasm (srx-ptc VM)"]
    Wasm -->|"WORKER_BATCH_REQ (0x0335)"| Daemon
    Daemon -->|"Check actionRisk == 0"| Gate["AgentPolicyGate (Cedar + Taint)"]
    Gate -->|"Read-Only Dispatch"| Builtin["BuiltinWorkspaceTools"]
    Gate -->|"CMD_MCP_CALL (0x0345)"| Mcp["srx-mcp (Pinned Allowlist)"]
    Builtin -->|"Leaf-Scrubbed Reply / CasHandle"| Daemon
    Mcp -->|"Leaf-Scrubbed Reply / CasHandle"| Daemon
    Daemon -->|"WORKER_BATCH_REP (0x0336)"| Wasm
    Wasm -->|"WORKER_DONE (0x0337)"| Daemon
    Daemon -->|"ToolOutputEnvelope + Audit"| Agent
```

* **`srx-agent` never spawns `srx-wasm` directly:** `srx-agent` sends `CMD_PTC_RUN` over `SocketPlane::Worker` to `srxd`. `srxd` owns `Cedar` policy, `srx-jail`, `srx-audit.db`, and `WorkerHealth`.
* **Anonymous IPC only:** `srxd` spawns `srx-wasm --worker-ptc --worker-fd <fd>` inside `srx-jail` over an anonymous Unix `socketpair` or inherited Windows pipe (`PROC_THREAD_ATTRIBUTE_HANDLE_LIST`). The jailed worker accesses zero named sockets, zero workspace files, zero network endpoints, and zero keychain secrets.
* **Host-side tool execution:** All read-only workspace tools and pinned MCP calls execute strictly in `srxd` or `srx-agent`, never inside `srx-wasm`.
* **Three-OS confinement:**
  * Linux: `Landlock` + `seccompiler` + `CLONE_NEWNET` + `CLONE_NEWPID` (`deny_network = true`, zero writable dirs).
  * macOS: Seatbelt (`/usr/bin/sandbox-exec`) + `responsibility_spawnattrs_setdisclaim` (fix `srx_jail.rs` so non-Linux threads `allow_unix_socket_dir` and `writable_dirs`).
  * Windows: Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) + restricted handle inheritance (`EgressEnforcement::BestEffort`).
* **Single worker per script:** One disposable `srx-wasm` child runs the full script and exits on completion, trap, timeout, or cancel (`0 MiB` idle RSS in `srxd`).

### 2. Pure-Rust `srx-ptc` Module Layout (`crates/srx-wasm/src/ptc/`)

Zero 45th crate is added. All new VM code lives under `crates/srx-wasm/src/ptc/` with single-word module filenames and `#![forbid(unsafe_code)]`.

| Module | Responsibility | Key Constraints |
| :--- | :--- | :--- |
| `mod.rs` | `PtcVmRunner` implementing `PtcRuntime` and worker loop adapter | Exposes `run_script`; zero `wasmtime` dependency. |
| `limits.rs` | Re-exports single-source `PtcScriptLimits` from `srx-wit` | Deletes duplicate validators in `srx-agent` and `srx-wasm`. |
| `lex.rs` | Explicit-stack lexer for `ptc-js/v1` tokens and spans | `MAX_SCRIPT_BYTES = 64 KiB`; zero regex backtracking. |
| `ast.rs` | Zero-dependency iterative Pratt and recursive-descent parser | `MAX_AST_DEPTH = 64`; zero Rust stack recursion; strips TS annotations. |
| `check.rs` | Static analyzer and literal tool capability extractor | Rejects `tools[expr]`, banned globals, and `> 64` unique tools; emits `PTC_E*`. |
| `ir.rs` | Stackless value-semantic bytecode ISA and `PtcEffectHost` trait | `alloc`-only; `MAX_BYTECODE_BYTES = 64 KiB`; isomorphic to `sharbh:core` WIT. |
| `vm.rs` | Deterministic bytecode interpreter with taint and budget guards | `PtcValue { kind, prov }`, `pc_taint` stack, O(1) heap accounting, interned handle table, `MAX_CALL_DEPTH = 32`, `AtomicBool` cancel poll every `256` opcodes. |
| `stdlib.rs` | Bounded pure helpers and `log()` ring buffer | `Array`, `Object`, `String`, `JSON`, pure `Math`, linear `cas` substring helpers; `4 KiB` log cap. |
| `checkpoint.rs` | Reserved `PtcCheckpointEnvelope` framing stub for `v0.2.0` | Unused for cross-restart resume in `0G`; defines canonical version header and DAG-safe interned encoding. |

### 3. Guest Dialect (`ptc-js/v1`) and Structured Diagnostics

* **Supported syntax:**
  * Bindings and types: `const`, `let`, TS type-annotation stripping (primitives, arrays, object literals, unions, interfaces ignored after syntax skip).
  * Control flow: `if`/`else`, `for..of`, indexed `for`, `while`, `break`, `continue`, `return`, and `try`/`catch` (for tool runtime errors only).
  * Functions and expressions: arrow functions (value-captured locals, no mutable shared heap closures), destructuring, optional chaining (`?.`), nullish coalescing (`??`), template literals, object/array literals, spread syntax.
  * Host calls: `await tools.call("exact_name", { ... })` (first argument must be a string literal) and `await Promise.all([ ... ])` (array literal or bounded list of pending read-only tool calls).
* **Explicitly banned constructs:** `eval`, `Function`, `Proxy`, `Reflect`, `class`, `this`, `new`, `import`/`export`, `require`, `fetch`, `fs`, `process`, `globalThis`, `Date.now`, `Math.random`, `setTimeout`, backtracking `RegExp`, and dynamic bracket dispatch (`tools[expr]`).
* **Strict variable semantics:** Undefined variables or missing property reads on non-optional values raise a source-located error instead of silent `null` coercion.
* **Structured diagnostic schema (`PtcDiagnostic`):**
  * `code`: stable ID (`PTC_E001_UNSUPPORTED_SYNTAX`, `PTC_E002_DYNAMIC_TOOL_LOOKUP`, `PTC_E003_UNKNOWN_TOOL`, `PTC_E004_MUTATION_FORBIDDEN`, `PTC_E005_MIXED_PROMISE_ALL`, `PTC_E006_UNDECLARED_CAPABILITY`, `PTC_E007_UNDEFINED_BINDING`, `PTC_E008_BUDGET_EXCEEDED`, `PTC_E009_POLICY_BLOCKED`, `PTC_E010_TAINT_VIOLATION`).
  * `line`, `col`, `span`: exact UTF-8 byte/line location in source script.
  * `fix_hint`: one concrete rewrite sentence.
  * `completed_calls`: list of prior tool call summaries so retries do not repeat finished work.
  * `retryable`: boolean flag.
* **Retry circuit breaker and local grammar aid:** `LoopThrashGuard` caps consecutive `PTC_E*` syntax errors at `2` per turn and then falls back to direct core tool calls. Local `srx-llm` providers (`--features local-infer`) may bind a compact `llguidance` CFG for `ptc-js/v1` syntax only (never security).

### 4. Bidirectional Worker Wire Protocol (`srx-proto`)

All `Code Mode` IPC uses `srx-proto` binary framing (`encode_worker_frame`, `StreamSeqTracker`, `EXT_TAG_TRACE_CTX`, `EXT_TAG_REQ_ID`), replacing raw JSON in `srx-agent/src/codemode.rs`.

* **`CapFlags` allocation:** `CapFlags::PTC_V1 = 1 << 26` (next free bit on `origin/main` after `PIPELINE_INFER_V1 = 1 << 25`).
* **Deterministic worker ID:** `WORKER_ID_WASM_PTC_BYTES` (`...0006`, following existing `...0001`–`...0005`).
* **Opcode range (`0x0330..=0x0339` inside `AGENT_RANGE_START`):**

| Opcode | Name | Direction | Purpose |
| :--- | :--- | :--- | :--- |
| `0x0330` | `CMD_PTC_RUN` | `srx-agent -> srxd` | Execute `ptc-js/v1` script with `PtcScriptLimits` and `declared_capabilities`. |
| `0x0331` | `CMD_PTC_RESUME` | `srx-agent -> srxd` | Reserved for `v0.2.0` checkpoint resume (`Reject::Unsupported` in `0G`). |
| `0x0332` | `CMD_PTC_CANCEL` | `srx-agent -> srxd` | Abort active PTC run (`Ctrl-C` or CRL revoke). |
| `0x0333` | `CMD_PTC_STATUS` | `srx-agent -> srxd` | Query active worker status and resource counters. |
| `0x0334` | `CMD_PTC_WORKER_START` | `srxd -> srx-wasm` | Deliver validated script, bytecode limits, and `exec_id`. |
| `0x0335` | `CMD_PTC_WORKER_BATCH_REQ` | `srx-wasm -> srxd` | Yield sequential call or `Promise.all` read-only batch (`batch_id`, `calls`). |
| `0x0336` | `CMD_PTC_WORKER_BATCH_REP` | `srxd -> srx-wasm` | Return leaf-scrubbed results or `CasHandle` refs in strict `0..N` order. |
| `0x0337` | `CMD_PTC_WORKER_DONE` | `srx-wasm -> srxd` | Return `PtcScriptOutcome`, usage meters, and partial trace. |
| `0x0338` | `CMD_PTC_WORKER_CANCEL` | `srxd -> srx-wasm` | Signal cooperative stop before hard kill. |
| `0x0339` | `CMD_MCP_SEARCH` | `srx-agent -> srxd` | Fetch compact `McpToolEntry` stubs + schemas + `action_risk` for `search_tools`. |

* **Windows IPC parity:** Abstract `srx-agent/src/ipc.rs` over `srx_proto::LocalIpcTransport` so Windows Named Pipes carry `0x0330..=0x0339` identically to Unix UDS.
* **Dual-layer `<= 1 s` cancel:** A reader thread in `srx-wasm` sets an `Arc<AtomicBool>` checked every `256` VM opcodes. In parallel, `srxd` starts a `200 ms` grace timer on `CMD_PTC_CANCEL` or CRL revoke and then calls `SandboxProvider::terminate_tree` (`SIGKILL` / `TerminateJobObject`).
* **`0C -> 0G` dependency cleanup:** Move wire-only `PTC` IPC DTOs (`PtcScriptLimits`, `PtcScriptOutcome`, `PtcDiagnostic`) into `srx-proto` (`0A`), keeping `srx-wit` strictly at `0G` (or gate `srx-wit` behind `ptc = ["dep:srx-wit"]` in `srx-agent/Cargo.toml`).

### 5. `AgentPolicyGate`, CaMeL Taint Lattice, and `Promise.all` Preflight

* **Shared `AgentPolicyGate`:** Extract a unified `AgentPolicyGate` wrapper over `CedarPolicyEngine` shared by `srx-agent`, `srx-mcp`, and `srxd`'s PTC mediator. Remove duplicated `PolicyRequest` builders and remove `DefaultCodemodePolicyGate`'s unconditional `Permit`.
* **Per-value taint (`Provenance` + `pc_taint`):**
  * Each VM value carries `Provenance { min_trust_rank: TrustRank, origin_bits: u64 }` (`16 B`, zero per-value heap allocation).
  * `origin_bits` indexes a script-level table of up to `64` `ContentDigest` entries (`bit 63` reserved as sticky overflow latch).
  * Entering `if` or loop blocks with a tainted condition or iterable pushes that `Provenance` onto `pc_taint` and pops it on block exit. Every computed value and host call inside that block inherits `join(operand_provs, pc_taint)`.
  * Host replies stamp exact `TrustRank` (`UserGlobal`, `RepoUnverified`, `ToolOutput`, or `UntrustedExternal`) and `ContentDigest`.
* **Host-authoritative `0G` read-only gate:**
  * `srxd` ignores guest claims and untrusted external MCP `readOnlyHint` annotations.
  * Only built-in `READ_ONLY_TOOLS` (add `glob_files`, `todo_read`, `skill_search`, `search_tools` to `loop_exec.rs` and `goal.rs`) plus tools on `McpScopePolicy::plan_readonly_allowlist` resolve to `ActionRisk::ReadOnly (0)`.
  * Populate `pinned_allowlist_match` accurately for `inv-9b` in `Plan`/`Explore`, and populate `expected_source_digest` from the call's joined `Provenance` so `PolicyVerdict::RequireDeclassification` fires with exact `taint_origin` and `source_digest`.
  * Any call with `actionRisk > 0` fails closed with `PTC_E004_MUTATION_FORBIDDEN`.
* **Non-catchable policy traps:** `PolicyVerdict::Forbid`, `RequireApproval`, and `RequireDeclassification` immediately halt script execution as uncatchable host traps in `0G`. Guest `try`/`catch` catches only recoverable tool runtime errors (capped at `<= 2` catches per script and recorded in the trace summary).
* **`Promise.all` preflight and determinism:**
  * Hard cap `MAX_PARALLEL_FANOUT = 16` (default `8`); every item counts against `max_host_calls`.
  * `srxd` evaluates `AgentPolicyGate` for all `N` calls before dispatching any call. If any call fails (`Forbid`, `RequireDeclassification`, `actionRisk > 0`), zero calls execute and the batch returns `PTC_E005_MIXED_PROMISE_ALL` or `PTC_E009_POLICY_BLOCKED`.
  * Replies return strictly in input index order `0..N`, never completion order.
* **Leaf-level secret redaction and `CAS` spill:** Run `LinearSecretMatcher` recursively on JSON string leaves (preserving object/array structure and incrementing `redacted_hits`). Spill per-tool replies `> 256 KiB` into `CAS`, passing an opaque invocation-scoped `CasHandle` (`digest`, `byte_len`, `trust_rank`) into the VM with bounded read-slice helpers.

### 6. Cardinality-Adaptive Hybrid Discovery and `Zone 0` KV-Cache

* **Immutable `Zone 0` prefix (`<= 1,000` tokens):** Always expose the `6–9` core built-in workspace tools alongside `search_tools` and `execute_code`. Wire `LlmRequest::tools_json` into `LoopbackProxyTransport::send_http` so providers receive actual tool declarations.
* **Zero mid-session schema mutation:** Never alter the API `tools: [...]` array after Turn 1 (preserves provider KV-cache prefixes).
* **On-demand `.d.ts` discovery (`search_tools`):** Aggregates built-in descriptors, `CMD_MCP_SEARCH` (`srx-mcp`'s `McpRouter` + `ToolStub`), and `skill_search`. Prunes tools disallowed by `AgentMode` or `EgressTier` before return. Formats matches strictly as append-only tool-result messages containing compact TypeScript signatures (uniform single named-object parameter, return summary, and `[read-only | mutating]` tag).
* **Output virtualization:** Cap inline `execute_code` return payloads at `<= 4 KiB` and `log()` buffer at `<= 4 KiB`. Wrap full output and `PtcExecutionTrace` in `ToolOutputEnvelope` with `CAS` spill (`read_cas_span` inspects overflow).

### 7. Unified Limits, Observability, and Forward Seam

* **Single-source `srx-wit` `PtcScriptLimits`:** Preserve existing `PtcLimits` untouched for `CodemodePlan`; add `PtcScriptLimits` with distinct, accurately named axes (never conflating bindings with heap bytes or VM ops with host calls):

| Axis | Default | Hard Ceiling | Notes |
| :--- | :--- | :--- | :--- |
| `max_vm_ops` | `100_000` | `1_000_000` | Per-opcode + per-byte allocation/copy fuel. |
| `max_heap_bytes` | `16 MiB` | `64 MiB` | O(1) incremental allocator tracking incl. `16 B` `Provenance`. |
| `max_bindings` | `512` | `2_048` | Reported as `"bindings"`, never `"heap_bytes"`. |
| `vm_cpu_timeout_ms` | `2_000` | `10_000` | Compute time only; excludes host tool I/O. |
| `per_host_call_timeout_ms` | `10_000` | `60_000` | Per inner tool call or `Promise.all` wave. |
| `max_host_calls` | `32` | `256` | Total inner host calls across script. |
| `max_parallel_fanout` | `8` | `16` | Maximum items inside one `Promise.all`. |
| `max_output_bytes` | `4 KiB` | `64 KiB` | Inline return cap before `ToolOutputEnvelope` `CAS` spill. |

* **Zero schema or WIT breakage:** Keep `crates/srx-wit/wit/sharbh-core.wit` (`sharbh:core@1.0.0`) intact, `KERNEL_SCHEMA_VERSION = 6` unchanged, and `srx-audit.db` frozen (`7` tables, `14` triggers).
* **Audit and SRE visibility:**
  * Emit `AuditStore::append_event_with_ext` and `record_compute_receipt` per execution with `script_sha256`, `trace_id`/`span_id` (`EXT_TAG_TRACE_CTX`), `vm_ops_used`, `host_calls_used`, `peak_heap_bytes`, `wall_ms`, `taint_rank_in`/`out`, `outcome_kind`, `rule_id`, and `redacted_hits`.
  * Register `WORKER_ID_WASM_PTC_BYTES` inside `srxd::sup` `WorkerHealth` crash/quarantine tracking.
  * Update `srx-agent check --json` (remove hardcoded `ptc=off`) and add `srx-wasm --self-test` + `JailPlan` capability row to `srx doctor --json`.
* **Runtime kill-switch and installer parity:** Gate execution behind `ptc.enabled` (`ConfigLayer` tighten-only so untrusted repos can disable or tighten limits, never widen or re-enable). Bundle `srx-wasm` in `v0.1.0` release installers (`specs/surfaces.md`).
* **Forward seam (`v0.2.0` -> `v0.4.0`):** `v0.2.0` unlocks sequential mutations, `checkpoint.rs` `srx-ptc-ckpt-v1` AEAD (`ring` HKDF-SHA256 + AES-256-GCM over `cas_pins` + `approval_nonces`), `PtcSuspensionContext` approval cards, 5-surface trace UI, and opt-in inbound BYO MCP without rewriting `vm.rs` or `ir.rs`. `v0.4.0` runs signed polyglot plugins in `wasmtime >= 48.0.12` LTS AOT (`sharbh:core@2.0.0`), while `srx-ptc` stays the zero-JIT `< 1 ms` script engine (with optional `wasm32-wasip3` compilation).

---

## Alternatives Considered

### Alternative A: Per-Turn `rustc` Compilation

* **Pros:** Uses real Rust syntax with zero custom VM code.
* **Cons:** Cold compile and link take `300 ms–3,000+ ms` and spike `200–500 MiB` RSS. It requires a host `rustc` toolchain, opens compile-time exfiltration paths (`include_bytes!`, proc-macros, `build.rs`), blocks stackless `toBytes` snapshots, and causes high borrow-checker retry rates.
* **Reason for Rejection:** Rejected by author: latency, RSS, toolchain, security, snapshot, and retry-cost failures violate `v0.1.0` requirements.

### Alternative B: `Rhai` or `Rune` Rust-Syntax Scripting

* **Pros:** Pure-Rust embeddable engines with permissive licenses.
* **Cons:** Recursive Rust call stacks block cross-restart continuation snapshots. Heap limits are not byte-exact, and weak model training priors cause syntax retry loops.
* **Reason for Rejection:** Rejected by author: fails exact memory metering, future `v0.2.0` checkpoint resume, and first-shot model accuracy.

### Alternative C: `boa_engine` (`MIT OR Unlicense`)

* **Pros:** Broad ECMAScript compatibility in pure Rust.
* **Cons:** Pulls unlisted `Unicode-3.0` `icu_*` crates that fail `deny.toml`. It carries heavy binary/RSS weight, lacks a global-allocator byte ceiling, and lacks GC/stack continuation snapshots.
* **Reason for Rejection:** Rejected by author: breaks `deny.toml` compliance, `< 25 MiB` active RSS budgets, and `v0.2.0` snapshot requirements.

### Alternative D: `psychoscript` (`MIT`)

* **Pros:** Pure-Rust resumable JS bytecode VM with zero ambient globals.
* **Cons:** Adds an untyped external JS VM dependency and pre-1.0 API churn.
* **Reason for Rejection:** Rejected per accepted [ADR-0007](../adr/0007-sandbox.md) and [features/freeze.md](../features/freeze.md). Sharbh keeps only the stack-as-data `toBytes` and zero-ambient-globals concepts.

### Alternative E: Promote `wasmtime` (`WASI 0.3` AOT) into `v0.1.0`

* **Pros:** Unifies durable plugin execution and `PTC` isolation earlier.
* **Cons:** Adds Cranelift binary weight and CVE patch maintenance to `v0.1.0`. It still requires an embedded guest script engine to execute LLM-authored code.
* **Reason for Rejection:** Rejected by author: increases `v0.1.0` size and security maintenance without removing the need for `srx-ptc`.

### Alternative F: Standalone 45th Crate (`crates/srx-ptc`)

* **Pros:** Separates `PTC` compiler code into a dedicated crate manifest.
* **Cons:** Breaks exact `38 + 3 + 0 + 3 = 44` `Track A` crate conservation across `roadmap.md`, `freeze.md`, `specs/README.md`, and `ADR-0015`.
* **Reason for Rejection:** Rejected by author: Sharbh keeps `srx-ptc` under `crates/srx-wasm/src/ptc/` inside the frozen `44`-crate cap.

### Alternative G: Extend Declarative `CodemodePlan` JSON Only (`~500` LOC)

* **Pros:** Reuses existing JSON step runner with zero parser or VM surface and simple `llguidance` grammar constraints.
* **Cons:** Weak ergonomics for branching, string filtering, destructuring, and multi-hop aggregation compared with `ptc-js/v1`.
* **Reason for Rejection:** Rejected by author: does not deliver full imperative `Code Mode` fluency required in `v0.1.0` `0G`.

### Alternative H: Wrap `pydantic/monty` (`MIT`, Python Subset)

* **Pros:** Ships an existing pure-Rust Python-subset bytecode VM with built-in fuel caps and snapshots.
* **Cons:** Pre-1.0 (`0.0.x`) API churn, transitive `deny.toml` audit cost, Python syntax mismatch against TypeScript `.d.ts` tool stubs, no native Sharbh `TrustRank` per-value taint, and weaker `Supersede` posture.
* **Reason for Rejection:** Rejected by author: weakens clean-room `Supersede` ownership, native CaMeL taint, and TypeScript stub consistency.

### Alternative I: `oxc_parser` (`MIT`) Front-End (`OQ-3`)

* **Pros:** Parses full JS/TS syntax and emits source spans with less parser code.
* **Cons:** Pulls transitive `oxc_*`, `bumpalo`, and `unicode-id-start` crates with transitive `unsafe` inside `oxc_allocator` and `deny.toml` audit overhead.
* **Reason for Rejection:** Rejected by author: Sharbh uses a zero-dependency explicit-stack iterative recursive-descent parser inside `crates/srx-wasm/src/ptc/`.

### Alternative J: Monotonic Script-Level High-Water Taint Latch (`OQ-2`)

* **Pros:** Minimal code (`~30` LOC) and zero per-value memory overhead.
* **Cons:** Over-taints independent clean local reads inside mixed-source read-only scripts, causing false `Forbid` or `RequireDeclassification` failures.
* **Reason for Rejection:** Rejected by author: Sharbh uses `16 B` per-value `Provenance` plus a `pc_taint` control-flow stack for exact provenance tracking.

### Alternative K: Strict Two-Tool-Only Discovery (Remove Core Built-ins from `Zone 0`)

* **Pros:** Exposes only `search_tools` and `execute_code` in the prompt header.
* **Cons:** Benchmark data shows `< 10–12`-tool tasks lose `30–80%` cost and latency on forced discovery hops and boilerplate. `srx-agent` ships only `9` built-in workspace tools.
* **Reason for Rejection:** Rejected by author: Sharbh uses cardinality-adaptive hybrid discovery to preserve `Zone 0` KV-cache and small-turn speed.

### Alternative L: Mutating Scripts, Cross-Restart Resume, Five-Surface UI, and Inbound BYO MCP in `0G`

* **Pros:** Delivers write orchestration, approval pauses, rich trace UI, and external MCP clients in one release.
* **Cons:** Adds key custody, AEAD checkpoint drift rules, partial-mutation rollback UI, and inbound BYO taint-bypass risks to a `38`-crate `v0.1.0` release.
* **Reason for Rejection:** Deferred by author to `v0.2.0`: `0G` stays strictly read-only (`actionRisk == 0`), internal to `srx-agent`, and uses standard `ToolOutputEnvelope` plus `CAS` traces.

---

## Non-Functional Requirements

* **Security and Privacy:**
  * Compile `crates/srx-wasm/src/ptc/` under `#![forbid(unsafe_code)]` with zero external VM crates.
  * Run every script inside disposable 3-OS `srx-jail` confinement with zero filesystem, network, environment, or keychain access.
  * Gate every inner host call through 4-state `Cedar` `AgentPolicyGate` using `16 B` per-value `Provenance` and `pc_taint` tracking.
  * Scrub strings recursively at JSON leaves via `LinearSecretMatcher`. Never write plaintext secrets to `CAS` or `srx-audit.db`.
  * Guarantee `<= 1 s` hard-kill teardown on `CMD_PTC_CANCEL` or CRL revoke (`AtomicBool` poll plus `200 ms` grace plus `terminate_tree`).
* **Performance and Latency:**
  * Keep VM cold startup under `1 ms` and P95 worker cold start under `150 ms` across macOS, Linux, and Windows.
  * Keep `srxd` idle RSS at `0 MiB` delta (`< 50 MiB` total) and active `srx-wasm` worker RSS under `25 MiB`.
  * Track heap bytes in O(1) incremental allocator steps (never re-serialize `bindings` per step).
  * Hit `>= 50%` token reduction and `>= 50%` LLM round-trip reduction on offline multi-tool and large-catalog benchmarks, with zero regression on `< 10`-tool turns.
* **Rollout, Compatibility, and Rollback:**
  * Gate runtime execution behind tighten-only `ptc.enabled` (`ConfigLayer`: untrusted repos can disable or tighten limits, never widen).
  * Negotiate capability via `CapFlags::PTC_V1 = 1 << 26`. Keep `sharbh:core@1.0.0`, `KERNEL_SCHEMA_VERSION = 6`, and `srx-audit.db` (`7` tables, `14` triggers) unchanged.
  * Fall back cleanly to direct core tool calls when `ptc.enabled = false` or after `2` consecutive `PTC_E*` syntax errors.

---

## SWOT Analysis

* **Strengths:** 100% pure-Rust `#![forbid(unsafe_code)]` runtime, zero external VM CVEs, zero 45th crate, `AirgapLocal` offline support, exact `Cedar` + `Provenance`/`pc_taint` mediation, and hybrid `Zone 0` KV-cache preservation.
* **Weaknesses:** Hand-written `ptc-js/v1` parser/VM requires `~4,000–6,000` LOC plus `cargo fuzz` coverage. `0G` excludes mutations and cross-restart resume until `v0.2.0`. Windows `Tier 2` egress remains `BestEffort`.
* **Opportunities:** Reuses `alloc`-only `srx-ptc-core` across `v0.2.0` mutations/resume and `v0.4.0` `WASI 0.3` components without rewrite. Gives Sharbh verifiable token savings on large MCP workspaces.
* **Threats:** Model syntax-retry tails on uncommon ES2024/TS idioms (`RegExp`, generics), prompt-injection attempts inside `UntrustedExternal` payloads, and `0G` schedule slip if fuzz/CI gates fail.

---

## STRIDE Threat Model

| Category | Threat Scenario | Mitigation in `srx-ptc` (`v0.1.0` `0G`) |
| :--- | :--- | :--- |
| **Spoofing** | Guest script invokes arbitrary tool name via `tools[expr]` or fakes `actionRisk`. | Compile-time literal `tools.call("exact_name", args)` check; host resolves canonical `ActionRisk` and ignores guest claims and MCP `readOnlyHint`. |
| **Tampering** | Indirect prompt injection inside tool output steers branch or loop toward unpinned call. | `16 B` per-value `Provenance` plus `pc_taint` stack feeds exact joined taint and `source_digest` into `Cedar` `AgentPolicyGate`. |
| **Repudiation** | Disputed script run hides which inner calls executed before failure or trap. | Append hash-chained `srx-audit.db` receipt (`script_sha256`, `EXT_TAG_TRACE_CTX`, call counts, `rule_id`, `outcome_kind`) plus `CAS` trace blob. |
| **Information Disclosure** | Script leaks secret strings or encodes them past regex scrubbing. | Zero `SecretSlot` values enter `srx-ptc`; leaf-level `LinearSecretMatcher` scrubs replies, logs, and outputs; `AirgapLocal` blocks egress. |
| **Denial of Service** | Infinite loop, O(n²) string bomb, DAG serialization bomb, or deep AST stack overflow. | Explicit-stack parser (`MAX_AST_DEPTH = 64`), O(1) byte-heap accounting, per-opcode/byte fuel, interned handle table, `<= 1 s` cancel kill. |
| **Elevation of Privilege** | Script attempts write or mutating MCP call inside `Promise.all` or `Plan` mode. | `0G` forbids all `actionRisk > 0` calls (`PTC_E004`); `Promise.all` preflights every item before dispatch; 3-OS `srx-jail` blocks host FS/net. |

---

## Competitive Positioning and TCO

| Dimension | Sharbh `srx-ptc` (`0G`) | Cloudflare Code Mode | Anthropic PTC | OpenCode `codemode` | DeepSeek Harness `Code` | Context Mode (`ELv2`) | `pydantic/monty` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **License** | `Apache-2.0` | Proprietary SaaS / `MIT` SDK | Proprietary API | `MIT` | `MIT` | `ELv2` (non-OSI) | `MIT` |
| **Runtime / RSS** | Pure Rust, `0 MiB` idle, `< 25 MiB` active | V8 Dynamic Workers (cloud) | Remote Python container (`5 GiB`) | Bun / `psychoscript` | Host Node.js TS | Node.js + host interpreters | Pure Rust Python-subset VM |
| **Air-Gap Local** | Yes (`AirgapLocal` default) | No (cloud worker) | No (cloud API) | Partial | Partial (host Node) | Partial (local Node) | Yes |
| **Policy & Taint** | `Cedar` + `Provenance`/`pc_taint` | Scoped OAuth + V8 isolate | Container no-net boundary | Non-sandboxed policy | Swappable plugins | Unconfined subprocesses | Deny-by-default callbacks |
| **Small-Tool Crossover** | Hybrid `Zone 0` (no regression) | Net loss `< 10` tools | Opt-in alongside Tool Search | REPL-focused | Preset-based | Permanent MCP hop | Host-managed |
| **TCO Profile** | Zero Docker/Node ops; single binary | Managed cloud bill | API container + tokens | Bun maintenance | Node attack surface | `ELv2` legal review + drift | `0.0.x` churn + glue work |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Token-conscious engineer:** Cuts multi-file read and log-filter token bills without losing `Zone 0` speed on small 1–4 tool edits.
* **Enterprise security lead:** Audits pure-Rust `Apache-2.0` code with hash-chained `srx-audit.db` receipts, `Cedar` `inv-9b` enforcement, and zero Node/Python subprocess sprawl.
* **Air-gapped / local-model developer:** Runs multi-step read aggregation offline inside `AirgapLocal` with optional `llguidance` syntax guidance and zero cloud sandbox dependency.
* **Switching costs:** Low. Existing direct tool calls stay available in `Zone 0`. No repository config migration or SQLite schema change is required.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Model hits `ptc-js/v1` subset gap | Syntax error retry spiral burns tokens | Medium | `PTC_E001` counter in `LoopThrashGuard` | Actionable `line:col` `fix_hint` plus automatic fallback after `2` errors. |
| External MCP spoofs `readOnlyHint` | Unintended side effect in `Promise.all` | High | `AgentPolicyGate` `inv-9b` check | Ignore external `readOnlyHint`; trust only `plan_readonly_allowlist`. |
| Unbounded `bindings` or DAG blowup | Worker OOM or `toBytes` stall | High | Incremental heap counter / fuzz target | O(1) allocator cap (`max_heap_bytes`) + interned handle table + `MAX_BINDINGS`. |
| `srx-wasm` omitted from installer | `execute_code` fails with `PtcDisabled` | High | `srx doctor --json` + release test | Update `specs/surfaces.md` to match `crates/srx-xtask/src/package/mod.rs`. |
| Tainted data steers inner call | Indirect prompt injection escalation | High | `Provenance` + `pc_taint` unit/fuzz tests | Non-catchable `Forbid` / `RequireDeclassification` with `source_digest`. |
| Hung worker ignores cancel frame | Violates `<= 1 s` CRL revoke SLA | High | Confinement CI timeout assertion | Dual-layer `AtomicBool` poll plus `200 ms` grace plus `terminate_tree`. |

---

## Go-to-Market (GTM) Strategy

* **Core positioning:** Ship the first zero-Docker, zero-Node, pure-Rust `Apache-2.0` `Code Mode` runtime with formally analyzable `Cedar` policies and native `AirgapLocal` support.
* **Proof artifact:** Publish reproducible offline `cargo xtask bench codemode` receipts (no live API cherry-picking) comparing direct calls vs. hybrid `srx-ptc` on `< 10`-tool and `60`-tool MCP workloads.
* **Adoption path:** Default-on read-only `0G` inside `srx-agent` with zero user setup; promote `v0.2.0` mutating workflows and opt-in BYO MCP exposure after `0G` telemetry confirms first-shot parse rates and token savings.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`2402.01030v4`](https://arxiv.org/abs/2402.01030v4) | `adopt` | [agents](../research/agents.md) | CodeAct shows executable code actions cut turns and raise success over rigid JSON calls. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL grounds per-value `Provenance` and `pc_taint` control-flow isolation inside `srx-ptc`. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Scoped capability handles (`CasHandle`, literal `tools.call`) replace ambient string dispatch. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies formally analyzable, deny-wins authorization for `AgentPolicyGate`. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | CachedAttention motivates immutable `Zone 0` prefixes for hybrid tool discovery. |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | `threat` | [decoding](../research/decoding.md) | Grammar constraints guide `ptc-js/v1` syntax only and never enforce security. |
| [`2611.29546v1`](https://arxiv.org/abs/2611.29546v1) | `threat` | [security](../research/security.md) | ParseGap motivates single-parser literal extraction and banning dynamic dispatch. |
| [`2612.02442`](https://arxiv.org/abs/2612.02442) | `validate` | [agents](../research/agents.md) | Freehand supports minimal prompt overhead paired with external OS and policy walls. |
| [`2603.02277v3`](https://arxiv.org/abs/2603.02277v3) | `threat` | [security](../research/security.md) | Container escape threats back strict 3-OS `srx-jail` confinement and `<= 1 s` teardown. |

## Additional Resources

* **CodeAct** — [2402.01030v4](https://arxiv.org/abs/2402.01030v4) (executable code actions outperform rigid JSON calls).
* **CaMeL** — [2503.18813v2](https://arxiv.org/abs/2503.18813v2) (capability-based control-flow isolation).
* **Authority Is Not a String** — [2609.08371v1](https://arxiv.org/abs/2609.08371v1) (scoped capability handles over ambient string paths).
* **Cedar** — [10.1145/3649835](https://doi.org/10.1145/3649835) (deny-wins SMT-analyzable authorization).
* **CachedAttention** — [2403.19708v3](https://arxiv.org/abs/2403.19708v3) (prefix KV-cache reuse).
* **Grammar-Constrained Jailbreaks** — [2606.11817v3](https://arxiv.org/abs/2606.11817v3) (grammars enforce syntax, never security).
* **ParseGap** — [2611.29546v1](https://arxiv.org/abs/2611.29546v1) (parser-differential hazards).
* **Freehand** — [2612.02442](https://arxiv.org/abs/2612.02442) (minimal prompt harnesses).
* **SANDBOXESCAPEBENCH** — [2603.02277v3](https://arxiv.org/abs/2603.02277v3) (container escape risks driving microVM tiers).
* **Related Sharbh docs:** [dossiers/opencode/README.md](../dossiers/opencode/README.md), [dossiers/context-mode/README.md](../dossiers/context-mode/README.md), [dossiers/deepseek-harness/README.md](../dossiers/deepseek-harness/README.md), [dossiers/psychoscript/README.md](../dossiers/psychoscript/README.md), [dossiers/mcp/README.md](../dossiers/mcp/README.md), [dossiers/omp/README.md](../dossiers/omp/README.md).

## Future Improvements

* **`v0.2.0` mutating scripts and cross-restart resume:** Enable sequential `actionRisk >= 1` calls, `srx-ptc-ckpt-v1` AEAD (`ring` `HKDF-SHA256` + `AES-256-GCM`) mapped onto `cas_pins` plus `approval_nonces`, fail-closed drift matrix (`HEAD`, tool schemas, `policy_epoch`, engine hash), `PtcSuspensionContext` approval cards, `partial_mutations` rollback UI, five-surface progressive trace inspector, and opt-in inbound BYO MCP exposure stamped `TrustRank::UntrustedExternal`.
* **`v0.4.0` `WASI 0.3` alignment:** Compile `alloc`-only `srx-ptc-core` optionally to `wasm32-wasip3` inside `wasmtime >= 48.0.12` LTS AOT (`sharbh:core@2.0.0`, `FF-172`) while keeping native `srx-ptc` as the `< 1 ms` zero-JIT fallback.

---

## Detailed Implementation Plan

This unified list enumerates every file to create or modify for `v0.1.0` Checkpoint `0G` (`FF-039`, proposed `ADR-0026`). Relative links resolve from `design/ptc.md`. No production implementation code appears here.

### Target Files to Create or Modify

#### Phase 1 — Wire Protocol, Single-Source Limits, and Shared Policy Gate

1. **`../crates/srx-proto/src/version.rs` (Modify):** Allocate `CapFlags::PTC_V1 = 1 << 26` and opcodes `0x0330..=0x0339` (`CMD_PTC_RUN`, `CMD_PTC_RESUME`, `CMD_PTC_CANCEL`, `CMD_PTC_STATUS`, `CMD_PTC_WORKER_START`, `CMD_PTC_WORKER_BATCH_REQ`, `CMD_PTC_WORKER_BATCH_REP`, `CMD_PTC_WORKER_DONE`, `CMD_PTC_WORKER_CANCEL`, `CMD_MCP_SEARCH`).
2. **`../crates/srx-proto/src/ptc.rs` (Create) and `../crates/srx-proto/src/lib.rs` (Modify):** Define `WORKER_ID_WASM_PTC_BYTES` (`...0006`) and wire-only DTOs (`PtcScriptLimits`, `PtcScriptRequest`, `PtcWorkerBatchReq`, `PtcWorkerBatchRep`, `PtcScriptOutcome`, `PtcDiagnostic`, `PtcExecutionTrace`, `PtcCallRecord`, `CasHandle`, `McpSearchRequest`, `McpSearchResponse`). This removes the `0C -> 0G` `srx-agent -> srx-wit` inversion.
3. **`../crates/srx-wit/src/codemode.rs` (Modify):** Make `srx-wit` the sole source of truth for `HARD_MAX_PTC_*` and `PtcScriptLimits::validate`/`clamp`. Add strictly additive IPC request and outcome variants. Leave `CodemodePlan`, `PtcLimits`, and `../crates/srx-wit/wit/sharbh-core.wit` (`sharbh:core@1.0.0`) untouched.
4. **`../crates/srx-policy/src/gate.rs` (Create) and `../crates/srx-policy/src/lib.rs` (Modify):** Extract a shared `AgentPolicyGate` over `CedarPolicyEngine` for `srx-agent`, `srx-mcp`, and `srxd`'s `PTC` mediator. Map inner tool calls to real `Cedar` actions, `ActionRisk`, `pinned_allowlist_match`, and `expected_source_digest` so all four `PolicyVerdict` states (`Permit`, `RequireApproval`, `RequireDeclassification`, `Forbid`) apply uniformly.
5. **`../crates/srx-policy/src/secrets.rs` (Modify):** Add recursive `redact_json_leaves(&mut Value) -> u32`. This preserves JSON object and array structure and returns exact `redacted_hits`.
6. **`../crates/srx-mcp/src/policy.rs` (Modify):** Add `plan_readonly_allowlist: Vec<(String, String)>` to `McpScopePolicy` (referenced by `baseline.cedar:256`). Add a compact `.d.ts` signature formatter over `McpToolEntry` (`schema_json`, `action_risk`, `[read-only | mutating]` tag).

#### Phase 2 — Three-OS Confinement and Pure-Rust `srx-ptc` Bytecode VM

7. **`../crates/srx-sandbox-sys/src/process.rs` (Modify) and `../crates/srx-sandbox/src/bin/srx_jail.rs` (Modify):** Thread `writable_dirs` and `allow_unix_socket_dir` into macOS SBPL (`sbpl.rs`). Add Windows `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` anonymous-pipe inheritance for `srx-wasm`. Confirm zero ambient secrets, filesystem, or network access on all three operating systems.
8. **`../crates/srx-wasm/src/ptc/mod.rs` (Create) and `../crates/srx-wasm/src/lib.rs` (Modify):** Export `PtcVmRunner` behind `PtcRuntime` under `#![forbid(unsafe_code)]`.
9. **`../crates/srx-wasm/src/ptc/limits.rs` (Create) and `../crates/srx-wasm/src/codemode.rs` (Modify):** Re-export `srx-wit`/`srx-proto` `PtcScriptLimits` validators and delete duplicate constants. Update `codemode.rs` to preserve `RequireDeclassification`, remove `DefaultCodemodePolicyGate`'s unconditional `Permit`, reject undefined `$steps.<key>` lookups instead of returning `Value::Null`, and call `redact_json_leaves`.
10. **`../crates/srx-wasm/src/ptc/lex.rs` and `../crates/srx-wasm/src/ptc/ast.rs` (Create):** Implement a zero-dependency explicit-stack lexer and iterative Pratt/recursive-descent parser for `ptc-js/v1` (`MAX_SCRIPT_BYTES = 64 KiB`, `MAX_AST_DEPTH = 64`, TS type-annotation stripping, exact UTF-8 `line:col` spans).
11. **`../crates/srx-wasm/src/ptc/check.rs` (Create):** Add static checks requiring literal `tools.call("exact_name", args)`, rejecting dynamic `tools[expr]`, rejecting banned globals (`eval`, `Function`, `Proxy`, `Reflect`, `class`, `this`, `new`, `import`/`export`, `Date.now`, `Math.random`, backtracking `RegExp`), and capping unique tools at `64`. Emit `PTC_E001`–`PTC_E010` diagnostics with `fix_hint`.
12. **`../crates/srx-wasm/src/ptc/ir.rs` (Create):** Define the stackless value-semantic bytecode ISA (`MAX_BYTECODE_BYTES = 64 KiB`) and the `alloc`-only `PtcEffectHost` trait isomorphic to `sharbh:core` WIT imports.
13. **`../crates/srx-wasm/src/ptc/vm.rs` (Create):** Implement the `alloc`-only VM with `16 B` `Provenance { min_trust_rank, origin_bits }` per value (`<= 64` `ContentDigest` table plus sticky overflow bit), `pc_taint` stack, O(1) incremental byte-heap accounting, interned handle serializer (anti-DAG-bomb), per-opcode and per-byte fuel metering, `MAX_CALL_DEPTH = 32`, and `AtomicBool` cancel polling every `256` opcodes.
14. **`../crates/srx-wasm/src/ptc/stdlib.rs` (Create):** Add bounded pure helpers for `Array`, `Object`, `String`, `JSON`, pure `Math`, linear `cas` slice/substring reads, and a `4 KiB` `log()` buffer.
15. **`../crates/srx-wasm/src/ptc/checkpoint.rs` (Create):** Define the reserved `PtcCheckpointEnvelope` framing stub (`schema_ver = 1`, `PtcEngineKind`) for `v0.2.0` AEAD resume.
16. **`../crates/srx-wasm/src/main.rs` (Modify):** Add `--worker-ptc --worker-fd <fd>` binary IPC loop (`CMD_PTC_WORKER_START`, `BATCH_REQ`/`BATCH_REP`, `DONE`, `CANCEL`) plus a dedicated cancel-reader thread. Preserve `--self-test` and `--wit`.

#### Phase 3 — Daemon Mediation, Agent Wiring, and CLI Diagnostics

17. **`../crates/srxd/src/ptc.rs` (Create), `../crates/srxd/src/server.rs`, `../crates/srxd/src/sup.rs`, and `../crates/srxd/src/lib.rs` (Modify):** Supervise disposable `srx-wasm` workers under `srx-jail` (`WORKER_ID_WASM_PTC_BYTES`, `WorkerHealth` quarantine). Handle `0x0330..=0x0339`, enforce host-authoritative `actionRisk == 0`, preflight all `Promise.all` items via `AgentPolicyGate`, dispatch read-only tools and `CMD_MCP_CALL`, spill replies `> 256 KiB` to `CasHandle`, enforce `200 ms` grace plus `terminate_tree` (`<= 1 s` cancel), and append `srx-audit.db` receipts (`append_event_with_ext`, `record_compute_receipt`) with `EXT_TAG_TRACE_CTX`. Keep zero `srx-wasm`, `wasmtime`, or `rustls` edges in `crates/srxd/Cargo.toml`.
18. **`../crates/srx-agent/Cargo.toml`, `../crates/srx-agent/src/codemode.rs`, and `../crates/srx-agent/src/ipc.rs` (Modify):** Switch `AgentCodemodeClient` to `srx-proto` binary frames (`0x0330..=0x0339`), delete duplicate limit constants, gate `srx-wit` cleanly (`0C -> 0G` fix), and abstract `ipc.rs` over `srx_proto::LocalIpcTransport` for Windows Named Pipe parity.
19. **`../crates/srx-agent/src/types.rs`, `../crates/srx-agent/src/prompt.rs`, `../crates/srx-agent/src/goal.rs`, `../crates/srx-agent/src/loop_exec.rs`, and `../crates/srx-agent/src/main.rs` (Modify):** Add `tools_json` to `LlmRequest` and send it in `LoopbackProxyTransport`. Keep `6–9` core built-ins plus `search_tools` and `execute_code` in immutable `Zone 0`. Add `glob_files`, `todo_read`, `skill_search`, and `search_tools` to `READ_ONLY_TOOLS` (`ActionRisk::ReadOnly`). Wire `McpBridge` (`CMD_MCP_SEARCH`) and `PtcDispatcher` (`CMD_PTC_RUN`), `LoopThrashGuard` 2-error syntax fallback, `ToolOutputEnvelope` `4 KiB` inline cap plus `CAS` trace spill, tighten-only `ptc.enabled` check, and live `ptc=on/off` output in `srx-agent check --json`.
20. **`../crates/srx/src/diag.rs` (Modify):** Add `srx-wasm --self-test` and `JailPlan` capability checks to `srx doctor --json`.

#### Phase 4 — Tests, Fuzzing, Benchmarks, ADRs, and Documentation Sync

21. **`../crates/srx-wasm/tests/ptc_vm.rs` and `../crates/srx-wasm/tests/ptc_confinement.rs` (Create):** Add unit, `proptest`, and adversarial tests (infinite loops, O(n²) string and DAG bombs, deep AST, banned globals, dynamic `tools[expr]`, `Provenance`/`pc_taint` laundering, spoofed `readOnlyHint`, leaf redaction). Add 10-permutation `Promise.all` determinism checks and 3-OS confinement plus `<= 1 s` cancel tests.
22. **`../crates/srx-agent/tests/codemode_bench.rs` (Create) and `../crates/srx-xtask/src/bench.rs` (Modify):** Add offline pure-Rust `cargo xtask bench codemode` across five golden multi-tool, 60-tool MCP, and log-filter fixtures plus a `< 10`-tool regression check. Assert `total_tokens_codemode <= 0.50 * total_tokens_baseline` and `llm_round_trips_codemode <= 0.50 * llm_round_trips_baseline`.
23. **`../adr/0026-ptc.md` (Create), `../adr/0007-sandbox.md`, `../adr/0015-plugin.md`, and `../adr/README.md` (Modify):** Author `ADR-0026` (`Amends: ADR-0007, ADR-0015`) with concise addenda on `ADR-0007` and `ADR-0015`. Sync `../adr/README.md` via `cargo xtask docs sync`.
24. **`./ptc.md` (Create), `./README.md`, `./roadmap.md`, `./landscape.md`, `../features/freeze.md`, `../features/security.md`, `../features/tokens.md`, `../specs/sandbox.md`, `../specs/agent.md`, `../specs/proto.md`, `../specs/surfaces.md`, and `../dossiers/psychoscript/README.md` (Modify):** Publish finalized design, add `0G` `FF-039` gate and fix `0F -> 0J` GA typo in `roadmap.md`, promote `FF-039` to `0G` in `freeze.md` (and update cut note), reconcile `wall_timeout_ms`, `CapFlags::PTC_V1 = 1 << 26`, `0x0330..=0x0339`, note that `crates/srx-xtask/src/package/mod.rs` already bundles `srx-wasm` (sync stale `specs/surfaces.md`), align stale `Foundation` text in `dossiers/psychoscript/README.md`, and declare new STE-100 Technical Names in `landscape.md` §20.

### Verification Plan

* **Compilation and dependency walls:**
  * `cargo check --workspace --all-targets`
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo tree -p srxd --no-default-features` (assert zero `srx-wasm`, `wasmtime`, `rustls`, `argon2`, `landlock`, `seccompiler`, `openssl-sys`)
  * `cargo deny check licenses bans sources`
* **Unit, property, and determinism tests:**
  * `cargo test -p srx-proto -p srx-wit -p srx-policy -p srx-mcp -p srx-wasm -p srx-agent -p srxd`
  * Confirm adversarial `ptc_vm` taint/DAG/fuel tests and 10-permutation `Promise.all` byte-identical determinism pass.
* **Three-OS confinement and cancel CI:**
  * `cargo test -p srx-wasm --test ptc_confinement` on Linux (`srx-jail`), macOS (Seatbelt), and Windows (Job Object plus handle list).
  * Assert `<= 1 s` teardown on cancel/CRL revoke and `srx doctor --json` pass.
* **Fuzzing and coverage:**
  * `cargo fuzz run ptc_parser` and `cargo fuzz run ptc_vm` with zero panics or OOMs.
  * `cargo llvm-cov --branch` reaches `>= 75%` on `srx-proto`, `srx-policy`, `srx-wit`, and `srx-wasm::ptc`.
* **Offline pure-Rust benchmark gate:**
  * `cargo xtask bench codemode` asserts `>= 50%` token reduction, `>= 50%` round-trip reduction on multi-tool/60-tool fixtures, and `0%` regression on `< 10`-tool core turns.
* **Documentation and policy sync:**
  * `cargo xtask docs sync && cargo xtask docs check && cargo xtask design check --strict && cargo xtask version check`

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
