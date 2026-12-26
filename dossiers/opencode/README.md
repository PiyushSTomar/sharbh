# OpenCode (`anomalyco/opencode`)

* **Category:** Track 4 — Terminal & Headless Coding Agents & Model-Vendor CLIs (plus Track 8B `opencode-ai` Rust SDK candidate and Track 1 `opencode-pty` reference)
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode)
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode) | [opencode.ai](https://opencode.ai)
* **Source Repository:** Local checkout `./opencode/` (`git@github.com:anomalyco/opencode.git`, branch `dev`, commit `72d4a096ce9048c9bd889c53f9aa622f7b00b471`, version `2.6.4`; live upstream release `v2.6.6`)
* **Access & License:** Open-source, **MIT** (verified in `LICENSE`, `package.json`, `packages/desktop/Cargo.toml`, `packages/ai-rs/Cargo.toml`, `packages/cli-rs/Cargo.toml`, and `packages/process-daemon/Cargo.toml`)
* **Language / Stack:** TypeScript / Bun (`bun@1.4.4`, `effect@4.1.0`, `drizzle-orm`, `hono@4.13.13`, `zod@4.6.7`, Solid.js + OpenTUI) for core server/CLI/TUI/SDK; four separate Rust Edition 2024 workspaces (`packages/desktop/` on `anomalyco/rune`, `packages/ai-rs/`, `packages/cli-rs/`, and `packages/process-daemon/`)
* **Sharbh Verdict:** **Supersede** (native pure-Rust agent kernel replaces TypeScript/Bun runtime; `opencode-ai` is evaluated separately as a `Foundation` candidate, and `opencode acp` remains optional BYO-subscription `Interop`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.7` | stars `235,634` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `opencode` TypeScript/Bun CLI plus Rust `cli-rs` client (delegates `serve`/`uninstall`/`plugin`). |
| **TUI** | Full | `OpenTUI` terminal interface in TypeScript and `packages/cli-rs` (`opentui = "=0.9.18"`). |
| **Desktop GUI** | Native (`Rune`) | `packages/desktop` (76 Cargo members on `anomalyco/rune`) + 22 hot-reloadable Psychoscript plugins. |
| **IDE** | Companion | Exposes `opencode acp` stdio server for external ACP editors; zero LSP runtime in `v2.6.4`. |
| **Web** | Native (`wasm32`) | Compiles desktop shell (`apps/web`) to `wasm32`/WebGPU for browser sessions. |
| **Mobile** | Companion | `anomalyco/opencode-mobile` ships iOS and Android apps with voice calls. |
| **Tablet** | Companion | Supported via responsive mobile and `wasm32` web targets. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Managed policy hierarchy:** Evaluates `repo -> user -> org` over a closed action set (`provider.use`, `tool.use`, `integration.connect`, `integration.use`, `mcp.use`, `skill.use`, `plugin.use`, `websearch.use`).
* **Compaction tuning:** Uses `PRECOMPUTE_LEAD = 60_000` tokens for background precomputed summaries and retries overflow across `[0.85, 0.7, 0.5, 0.35]`.
* **Ecosystem clients & plugins:** [OpenChamber](../openchamber/README.md), [CodeNomad](../codenomad/README.md), [OpenTunnel](../opentunnel/README.md), and [OmO](../omo/README.md).

---

## Core Concepts and Technical Mechanisms

### Workspace Topology & Dependency Direction
* `AGENTS.md` enforces downward package layering across the 31 `packages/` directories: `Schema -> Core & Protocol -> Server`; `Client` depends on `Schema` and `Protocol` only; `sdk` composes `Client`, `Core`, and `Server`.
* Four independent Rust workspaces coexist with the Bun/Turbo monorepo:
  * `packages/ai-rs/` (`opencode-ai`, MSRV `1.88`, `#![deny(unsafe_code)]`, `reqwest` + `rustls` + `tokio`): Rust mirror of `@opencode/ai` covering 38 provider definitions (`all-providers` in `Cargo.toml`), bundled `models.dev` JSON catalogs, and cassette replay fixtures tested with `tear-pbt` property tests.
  * `packages/process-daemon/` (`opencode-pty` `0.6.1`, MSRV `1.90`): standalone persistent PTY daemon combining `portable-pty` and `ghostty-vt`.
  * `packages/cli-rs/` (`opencode-native`, 17 crates): Rust CLI/TUI client using `opentui = "=0.9.18"` talking HTTP/SSE/WS to the TypeScript server (delegates `serve`, `uninstall`, and `plugin` to the TS binary; not yet shipped).
  * `packages/desktop/` (76 Cargo workspace members on `anomalyco/rune` + `wasm32`/WebGPU `apps/web`): 3-lane shell combining 22 hot-reloadable Psychoscript JS plugins (`plugins/`), 39 decoupled `features/*` crates (`#![forbid(unsafe_code)]` except four allowlisted crates), and 33 `crates/*` utilities including `opencode-kernel` (`StateSlots`, `OverlayDispatcher`, Kahn-sorted `Ingest -> Derive -> React -> Persist` lifecycle), `tar-zst`, `update-delta` (`ocpatch-v1`), `leveldb-ro`, `browser-extensions`, and headless `opencode-search`.

### Durable Inbox & History-Reloaded Agent Loop
* Instead of keeping an in-memory tool loop, every step runs one `llm.stream` call that reloads projected SQLite history (`specs/v2/session.md`, `packages/core/src/session/runner/step.ts`).
* `Session.prompt(...)` (`packages/core/src/session/session.ts`) writes a durable `session.inbox.enqueued` event projecting a `session_inbox` row before sending an advisory wake signal to `SessionExecution` (`packages/core/src/session/execution.ts`).
* Delivery modes distinguish `steer` (delivered at the next safe step boundary) from `queue` (delivered one item at a time when idle). Compaction and session-move requests reuse the inbox as barrier items.
* Crash recovery uses write-ahead execution claims (`packages/core/src/session/execution/restart.ts`): on startup, claimed sessions resume from projected history and orphan reconciliation fails stale running tool projections before starting new model calls.

### Event Sourcing, Single-Encode SSE & Snapshots
* SQLite (via Drizzle across Bun, Node, and Cloudflare Durable Object backends) stores 33 tables (`packages/core/src/database/schema.gen.ts`). Aggregate events append to `event` + `event_sequence` with monotonic per-aggregate `seq`, projecting `session_v2`, `session_message`, `session_part`, `session_inbox`, and `instruction_state`. Instruction text is content-addressed in `instruction_blob` using SHA-256 deltas.
* `EventFeed` (`packages/server/src/event-feed.ts`, `specs/v2/event-stream-architecture.md`) filters, schema-encodes, and SSE-frames each public event once into an immutable string before offering it non-blockingly to per-client `Queue.dropping` queues (capacity 4,096 frames). Recorded benchmark median for 50 clients dropped from `553.9 ms` to `12.4 ms`.
* Snapshots (`packages/core/src/snapshot.ts`) use a shadow Git repository per `(project.id, hash(worktree))` under `${global.data}/snapshot/...` with a 2 MiB untracked-file cap, guards against snapshotting `/`, `$HOME`, or data directories, and locked periodic `git.objects.pack` (at most every 10 minutes).
* Revert (`packages/core/src/session/revert.ts`) uses a two-phase flow: `stage` saves the current `original` snapshot and restores files to `snapshot.start` (reversible via `clear`); `commit` publishes `RevertEvent.Committed` to finalize history truncation.

### Tools, Code Mode, Permissions & Protocols
* `Tool.make` (`specs/v2/tools.md`, `packages/core/src/tool/runtime.ts`) returns three separate values per call: typed ephemeral `output` (for `packages/codemode` Psychoscript REPL), durable model-facing `content` (truncated with head/tail omission markers and managed storage), and UI `metadata`. Tools register under plugin-owned `Scope` overlays.
* Runtime permissions (`packages/core/src/permission/policy.ts`) separate `override` (last-match-wins) from `fallback` (resolves `ask` using saved approvals) with lattice `deny > ask > allow` and abstract reachability checks (`reachableEffects`, `isActionDenied`, `hasDeny`).
* Organization policy (`specs/v2/provider-policy.md`, `packages/core/src/managed-policy.ts`) evaluates `repo -> user -> org` over a closed action set (`provider.use`, `tool.use`, `integration.connect`, `integration.use`, `mcp.use`, `skill.use`, `plugin.use`, `websearch.use`).
* MCP (`packages/core/src/mcp/lifecycle.ts`) models states explicitly (`Starting`, `Idle`, `Disabled`, `NeedsAuth`, `Failed`). ACP (`packages/cli/src/acp/`, `packages/cli-rs/crates/acp/`) exposes session lifecycle, permissions, elicitation, compaction, and replay over `@agentclientprotocol/sdk`.
* Subagents (`packages/core/src/session/subagent-job.ts`) run as durable `job` rows linked to `child_session_id`.

### Codegen & Context Compaction
* `packages/httpapi-codegen/` regenerates both TS clients (`packages/client/`) and Rust API types (`packages/cli-rs/crates/api-types/`) with forward-compatible `Unknown` enum variants and `Option<Option<T>>` for absent vs. `null`.
* `SessionCompaction` (`packages/core/src/session/compaction.ts`) estimates size (~4 chars/token heuristic, `max(15%, 16k)` reserve), supports background precomputed summaries (`PRECOMPUTE_LEAD = 60_000` tokens while prompt cache stays warm), and retries overflow across `[0.85, 0.7, 0.5, 0.35]`.

```mermaid
flowchart LR
    Clients["CLI / OpenTUI / Desktop (Rune) / Web / Mobile"] --> Feed["EventFeed (Single-Encode SSE)"]
    Clients --> Inbox["session_inbox (steer / queue)"]
    Inbox --> Exec["SessionExecution (SQLite 33 Tables)"]
    Exec --> Llm["llm.stream (38 Providers / opencode-ai)"]
    Exec --> Snap["Shadow-Git Snapshots (2 MiB Cap)"]
    Exec --> Mcp["MCP / ACP + Psychoscript Code Mode"]
```

---

## Release Notes and Feature Evolution

* **`v2.6.x` (through `v2.6.6`, Dec 2026):** Shipped unified model picker (favorites, recents, full catalog), persistent desktop terminals surviving server restarts, experimental interactive HTML/static artifact publishing, `experimental.media_blob` lazy attachment loading, percentage-based compaction buffer (`"buffer": "20%"`), consolidated `AIError` boundaries, stricter cross-site fetch controls, and background subagent management.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config files & JSON schemas:**
  * Global config: `~/.config/opencode/opencode.json` (JSON/JSONC, `$schema: "https://opencode.ai/config.json"`).
  * Project config: `<repo>/opencode.json` overrides global settings.
  * CLI/TUI config: separated into `~/.config/opencode/cli.json` (`$schema: "https://opencode.ai/v2/cli.json"`).
* **Ordered `permissions` array:** Replaces legacy maps with sequential last-matching-rule-wins entries `{ action, resource, effect }` (`allow`, `deny`, `ask`). Top-level `policies` enforce binary guardrails (for example blocking `provider.use`).
* **Custom `agents`:** Defined inline in `opencode.json` or as Markdown frontmatter under `~/.config/opencode/agents/<name>.md` and `.opencode/agents/<name>.md` (`description`, `mode`, `system`, `permissions`).
* **Compaction config:** `"compaction": { "buffer": "20%" }` (or `keep.tokens`) scales compaction thresholds automatically across model context lengths; background precompute runs `PRECOMPUTE_LEAD = 60_000` tokens ahead.
* **Keybinds:** Customizable prompt send/newline shortcuts (for example `Mod+Enter` send, `Enter` newline) across desktop GUI and TUI settings.

---

## Developer Workflow Analysis

1. **Multi-surface session start:** Developer launches `opencode` (TUI), `OpenCode Desktop` (`Rune`), or `wasm32` web UI backed by the event-sourced SQLite daemon.
2. **Inbox steering:** Developer submits prompts as `steer` (injected at next safe step boundary) or `queue` (run sequentially when idle).
3. **Rule-gated tool execution:** Ordered `permissions` rules allow safe commands (`git status *`), prompt on general shell, and deny destructive commands (`git push *`).
4. **Two-phase revert & crash recovery:** Developer previews edits via shadow-Git `stage` snapshots (reversible with `clear`) before `commit` truncates history; crashed runs resume from write-ahead execution claims.
5. **Context compaction & artifacts:** Background compaction summarizes old turns without stalling active typing; agents publish interactive HTML artifacts inline.

---

## Empirical Metrics and Benchmarks

* **Single-encode SSE fan-out:** Recorded median for `50` concurrent clients dropped from `553.9 ms` to `12.4 ms` (`specs/v2/event-stream-architecture.md`).
* **Desktop release build cost:** Documents `25–60 minute` / `~10 GB` RAM fat-LTO release builds across 76 Cargo members (`packages/desktop`).
* **Adoption scale:** `234,617` GitHub stars (`anomalyco/opencode`, live release `v2.6.6`, pushed `2026-12-20`).
* **Idle RSS (TS/Bun server vs. `srxd`):** Exact idle RSS comparison remains `Unmeasured` inside Sharbh's CI harness until Checkpoint `0B`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Policy lattice (`deny > ask > allow`) and org rules govern tool/provider calls, but `specs/v2/provider-policy.md` states explicitly that policy rules do *not* sandbox arbitrary executable plugin code.
* **CVEs and advisories:** No standalone critical NVD CVE disclosed in `v2.6.4` source checkout as of `2026-12-20`. Key risks noted in source audit: no durable offline cache for Console-managed policy, frame-count-only SSE backpressure (`4,096` frames unbounded in bytes), and zero automated tests in `packages/desktop` (`arch-check.sh` Rule 7).
* **Builder/user pain points:** Split Bun/`Effect 4` + 4 Rust workspaces create dual-lockfile sync burden; `v2.6.4` omits an LSP runtime (`TODO` markers in `edit.ts` and `write.ts`).

### Surfaces and Unofficial / Power-User Variations

* **CLI and TUI:** The `OpenTUI` CLI ships in TypeScript and in the `packages/cli-rs` Rust client.
* **Desktop GUI:** [OpenCode Desktop](../opencode-desktop/README.md) uses `packages/desktop` on the [Rune](../opencode-rune/README.md) GPU stack and `plugins/pairing`.
* **Web UI:** `OpenCode Web` compiles the desktop shell to `wasm32` for browser sessions.
* **Mobile:** [OpenCode Mobile](../opencode-mobile/README.md) supplies iOS and Android apps with voice calls.
* **Remote Tunnel:** [OpenTunnel](../opentunnel/README.md) links remote devices via `@opentunnel/client@0.6.2`.
* **Community Plugins:** Unofficial plugins add [OmO](../omo/README.md) multi-agent workflows and external auth rotators.
* **2026 ecosystem clients:** [OpenChamber](../openchamber/README.md) and [CodeNomad](../codenomad/README.md) target OpenCode as external UI clients. The `v2.6.4` checkout has no LSP runtime.

---

## Architectural Trade-offs & Limitations

1. **No LSP runtime in v2.6.4:** Only config schema (`packages/schema/src/config/lsp.ts`), normalization, and ephemeral events exist; `packages/core/src/file-mutation.ts:191`, `packages/core/src/tool/plugin/edit.ts:274`, and `packages/core/src/tool/plugin/write.ts:31` contain explicit `TODO` markers awaiting an LSP runtime.
2. **Zero automated tests in `packages/desktop`:** `packages/desktop/AGENTS.md` and `arch-check.sh` Rule 7 prohibit `#[test]`, `#[cfg(test)]`, mocks, and fuzzers in the desktop workspace, relying on manual checks, fixtures, and structural lints.
3. **Long Rust desktop build & framework pin:** `packages/desktop/Cargo.toml` pins `anomalyco/rune` and 22 companion crates to a single commit (`a1fcfba7c6ba27e0c1a80031b95933a3f01cef46`), patches `libmimalloc-sys`, and documents 25–60 minute / ~10 GB RAM fat-LTO release builds.
4. **Split multi-language maintenance:** Keeping core/server/CLI in TS/Bun (`Effect 4`, 15 patched npm packages, divergent `bun check` vs `tsc`) alongside four Rust workspaces creates dual-lockfile synchronization overhead (`cli-rs` still delegates `serve` to the TS binary).
5. **Single-process execution without fencing:** `SessionExecution` has no distributed fencing; crash recovery resumes from history but cannot guarantee at-most-once provider calls or external tool side effects.
6. **Frame-count backpressure only:** `EventFeed`'s 4,096-frame cap does not bound byte memory when frame sizes vary or kernel HTTP buffers back up.
7. **Asynchronous plugin cold-start races:** Handlers do not await plugin activation, so cold queries can return partial lists until `*.updated` events arrive.
8. **Policy sandbox boundary & offline gap:** `specs/v2/provider-policy.md` states policy rules do not sandbox arbitrary executable plugin code, and Console-managed policy has no durable offline cache.
9. **Snapshot exclusions & heuristic token counts:** Shadow-Git snapshots skip untracked files >2 MiB and disable themselves on `/`, `$HOME`, and data directories. Token compaction relies on a 4 chars/token heuristic.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Massive OSS adoption (`234,617` stars, `MIT`, active `v2.6.6`); event-sourced SQLite separating `session_inbox` (`steer`/`queue`) from execution; single-encode SSE fan-out (`553.9 ms -> 12.4 ms` at `50` clients); `38`-provider `opencode-ai` Rust crate (`#![deny(unsafe_code)]`); shadow-Git two-phase revert; multi-surface coverage (`CLI`, `TUI`, `Rune` desktop, `wasm32` web, mobile). |
| **Weaknesses** | Core server/CLI remains TypeScript/Bun (`Effect 4`, `15` patched npm packages) alongside `4` separate Rust workspaces; zero LSP runtime in `v2.6.4` (`TODO` markers); `packages/desktop` forbids automated tests (`arch-check.sh` Rule 7); `25-60 min` / `~10 GB` fat-LTO desktop builds; frame-count-only SSE backpressure; no offline cache for Console-managed policy. |
| **Opportunities** | Reuse of `MIT` `opencode-ai` (`Foundation` candidate) and optional `opencode acp` migration path; strong ecosystem momentum (`OpenChamber`, `CodeNomad`, `OpenTunnel`); clean-room adoption of single-encode `Arc<str>` fan-out and shadow-Git `stage`/`clear`/`commit` semantics. |
| **Threats** | Dual-lockfile drift between Bun core and `cli-rs` (still delegates `serve` to TS); unverified desktop regressions from zero automated tests; upstream `anomalyco/rune` commit pin churn; competition from pure-Rust `Codex CLI` and cloud-backed `Cursor`/`Claude Code`. |

### Strategic Takeaways

* **SO:** Preserve OpenCode's event-sourced SQLite inbox, single-encode SSE fan-out, and `opencode-ai` provider breadth inside pure-Rust `srxd` and `srx-llm`.
* **WO:** Ship native per-worktree LSP/DAP, byte-bounded SSE/IPC backpressure, and full automated test coverage across every desktop crate.
* **ST:** Close the plugin sandbox gap with OS confinement, Z3-checked `Cedar` policies, and cached offline policy bundles.
* **WT:** Eliminate the Bun/`Effect 4` dual-language split and long `rune` fat-LTO build pinning.

---

## Competitive Positioning and TCO

| Dimension | OpenCode (`anomalyco/opencode`) | Direct Category Rivals (`Codex CLI`, `Claude Code`, `Goose`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `MIT` core; BYOK across `38` providers | Codex/Goose OSS + API; Claude Code proprietary subscription (`Undisclosed`) | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `Unmeasured` (TS/Bun server + `Rune` desktop) | Codex pure Rust (`Unmeasured`); Claude Code Bun (`Unmeasured`) | `<50 MB` `srxd` + `<40 MB` `srx-agent` target |
| **Offline / Air-Gap** | Supports local model endpoints; Console policy lacks offline cache | Codex/Claude target vendor cloud APIs primarily | `AirgapLocal` default + offline policy cache |
| **Extensibility** | `22` Psychoscript plugins, `MCP`, `ACP`, `SKILL.md` | MCP, hooks, ACP adapters | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | `MIT` across TS and `4` Rust workspaces | Codex/Goose `Apache-2.0`; Claude Code proprietary | `MIT` core + `Cedar` + full desktop tests |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Open-Source Power User** | Run any of `38` model providers from TUI, desktop, web, or mobile. | Missing LSP runtime in `v2.6.4`; `cli-rs` still depends on TS `serve`; dual lockfiles. | `opencode.json` rules, custom `.opencode/agents/*.md`, and Psychoscript plugins. | Drop-in `opencode acp` interop, `opencode-ai` provider parity, and native Rust LSP. |
| **Enterprise Policy Admin** | Enforce closed action rules (`provider.use`, `mcp.use`, `tool.use`) across teams. | Policy rules do not sandbox arbitrary plugins; no durable offline policy cache. | Console-managed policy rollout and org hierarchy rules. | Z3-checked `Cedar` policies, OS-confined `WASI 0.3` plugins, and offline TTL cache. |
| **Reliability-Focused Maintainer** | Upgrade desktop builds without silent UI regressions. | `packages/desktop` bans `#[test]`/`#[cfg(test)]` and takes `25-60 min` fat-LTO builds. | Ecosystem clients (`OpenChamber`, `CodeNomad`) and Rune pin habits. | Full unit/`proptest`/`srx-drive` pixeldiff suites and faster modular builds. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Cross-site fetch or unauthorized client attaches to local/remote OpenCode server. | Stricter cross-site fetch controls in `v2.6.x`; explicit `repo -> user -> org` managed policy. | Pairing/relay relies on external `OpenTunnel` add-on. |
| **Tampering** | Untrusted plugin or concurrent step mutates files during revert or crash recovery. | Two-phase shadow-Git revert (`stage`/`clear`/`commit`); write-ahead execution claims. | Single-process claims lack distributed fencing for external side effects. |
| **Repudiation** | Agent runs tool or switches provider without immutable attribution. | Event-sourced SQLite `event` + `event_sequence` with monotonic `seq`. | No cryptographic `prev_row_hash` chain or `BEFORE UPDATE`/`DELETE` trigger lock. |
| **Information Disclosure** | Prompt/artifact leak or unbounded snapshot uploads large untracked secrets. | Shadow-Git skips untracked files `>2 MiB` and disables on `/` and `$HOME`; `instruction_blob` SHA-256. | Heuristic token counts; no default host credential-injecting egress proxy. |
| **Denial of Service** | Large SSE frames exhaust RAM or compaction retries thrash provider quotas. | `EventFeed` drops past `4,096` frames; overflow retries `[0.85, 0.7, 0.5, 0.35]`. | Frame-count cap does not bound total byte memory under large payloads. |
| **Elevation of Privilege** | Executable plugin bypasses ordered `permissions` lattice. | Lattice enforces `deny > ask > allow` with `reachableEffects` check. | `specs/v2/provider-policy.md` states policy does not sandbox arbitrary plugin code. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Server crash mid-tool-loop** | High | Low | Active session step | Write-ahead claim check on startup | Resume from projected SQLite history; orphan reconciliation fails stale tools. |
| **Console-managed policy unreachable** | High | Medium | Org policy enforcement | Network/API error | Lacks durable offline cache in `v2.6.4`. |
| **SSE buffer memory spike** | Medium | Medium | Multi-client server RSS | `Queue.dropping` at `4,096` frames | Drops slow clients; large frames still risk RAM spikes. |
| **Plugin cold-start race** | Low | Medium | Initial tool/agent list | Missing items until `*.updated` event | Refresh after async plugin activation completes. |
| **Shadow-Git skips `>2 MiB` file** | Medium | Medium | Revert completeness | File-size filter (`snapshot.ts`) | Manual Git restore for excluded large files. |
| **Desktop regression on release** | High | Medium | `packages/desktop` UI | Manual QA only (Rule 7 bans tests) | Hotfix release; long `25-60 min` fat-LTO rebuild. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open-source developers, polyglot teams, and enterprises that want BYOK access across `38` providers. Enterprise admins also buy org-level policy governance over `repo -> user -> org` rules. |
| **Positioning & Messaging** | Frames OpenCode as an open, model-agnostic coding agent across CLI, TUI, desktop, web, and mobile. Highlights single-encode SSE fan-out (`12.4 ms` median at `50` clients) and durable inbox steering. |
| **Distribution & Acquisition Channels** | Driven by `234,930` GitHub stars (`anomalyco/opencode`, `v2.6.6`), `opencode.ai`, and `opencode acp` editor integration. Ecosystem clients (`OpenChamber`, `CodeNomad`, `OpenTunnel`, `OmO`) expand reach. |
| **Pricing, Packaging & Monetization** | Core TS/Bun server and four Rust workspaces ship free under `MIT`. Commercial revenue and Console-managed policy pricing remain `Undisclosed` in the audited checkout. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption via `opencode` TUI and JSON/JSONC configs (`~/.config/opencode/opencode.json`). Teams later add Console-managed rules and `OpenCode Desktop` (`Rune`) or mobile companions. |
| **Ecosystem, Partnerships & Moats** | Deep `38`-provider catalog (`opencode-ai`), `22` Psychoscript plugins, `MCP`, and `ACP` stdio protocol create high plugin inertia. Community wrappers reinforce mindshare around `opencode.json` schemas. |
| **Retention, Expansion & Risks** | Durable SQLite history and custom `.opencode/agents/*.md` files anchor retention. Split Bun/`Effect 4` plus four Rust workspaces, missing LSP in `v2.6.4`, and zero desktop tests (`arch-check.sh` Rule 7) threaten expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams stalled by dual Bun/Rust lockfiles, `25-60 min` `rune` fat-LTO builds, missing `v2.6.4` LSP runtime, or offline Console-policy outages. Offer a single pure-Rust stack with full desktop tests and zero npm patches.
* **Migration & proof-of-value:** Keep `opencode acp` as optional BYO-subscription `Interop` while teams move configs into `srxd` (`<50 MB` idle RSS target, `ADR-0002`, `FF-014`). Benchmark `LlmTransport` (`opencode-ai` candidate), native LSP/DAP, and byte-bounded `Arc<str>` fan-out in `srx-llm`.
* **Counter-messaging:** Keep OpenCode's event-sourced inbox and `MIT` ethics, but eliminate runtime sprawl and unsandboxed plugins. Ship Z3-checked `Cedar` policies, offline policy caching, and blind `srx-oracle` verification under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenCode Effective Today
* Event-sourced SQLite architecture separating prompt admission (`session_inbox` with `steer` and `queue` modes) from step execution, reloading projected history on every model turn.
* Single-encode SSE fan-out (`553.9 ms -> 12.4 ms` at 50 clients), shadow-Git two-phase revert (`stage` / `clear` / `commit`), content-addressed `instruction_blob` SHA-256 deltas, and a 3-value tool contract (`output` / `content` / `metadata`).
* Permissive MIT Rust sub-workspaces: `opencode-ai` (`packages/ai-rs`, MSRV `1.88`, `#![deny(unsafe_code)]`, 38 providers, `rustls`) and `opencode-pty` (`packages/process-daemon`, `0.6.1`).

### How Sharbh Outperforms and Replaces It in Pure Rust
* **One pure-Rust binary stack instead of TS/Bun + 4 Rust workspaces:** Sharbh replaces the Bun/`Effect 4`/Drizzle server directly with `srxd` (`<50 MB` idle RSS) and disposable Rust workers (`ADR-0002`, `FF-014`) — no dual lockfiles, no 15 patched npm packages, no `cli-rs` delegating `serve` to a TypeScript binary. Core Sharbh code stays `Apache-2.0` (`LICENSE`).
* **Byte-bounded event backpressure & distributed-ready fencing:** Sharbh preserves single-encode `Arc<str>`/`Bytes` fan-out while adding byte budgets alongside frame counts and `LocalIpcTransport` / `ClusterEventBus` idempotency keys.
* **Native LSP, DAP, and Git 3.0 in core:** Unlike OpenCode v2.6.4 (schema-only LSP stubs), Sharbh binds real per-worktree LSP/DAP sessions, hash-anchored edits, `SCIP`, and Git 3.0 SHA-256/`reftable` support directly inside the Rust control plane.
* **Hard OS sandboxing & blind holdouts:** Replaces prompt-level policy with Z3-verifiable `Cedar` policies, Linux Landlock/namespace or microVM isolation, host credential-injecting egress proxy, and isolated `srx-oracle` holdouts.
* **`Foundation` candidate reuse & optional `Interop`:** Evaluates MIT `opencode-ai` (`packages/ai-rs`) against `genai` and `Goose` `oi-kit` inside a single `LlmTransport` ADR, and keeps optional `opencode acp` stdio interop only for users migrating existing configs.
* **Shipped `v0.1.0` parity (`FF-233`–`FF-236`, `VER-SURF-80`–`84`, `VER-SURF-93`):** Implements `CapFlags::OPENCODE_SYNC_V1 = 1 << 30`, `0x00CE` event push, `0x00CF` P-256 device checks, and `/api/v1/events/sse?protocol=v2` across desktop, web, TUI, and mobile (`design/opencode.md`).

### Structural Weaknesses Sharbh Refuses to Inherit
* TypeScript/Bun/`Effect 4` core runtime and 15 patched npm dependencies.
* Missing LSP runtime in v2.6.4 and heuristic-only 4 chars/token compaction.
* `packages/desktop`'s prohibition on automated tests (`arch-check.sh` Rule 7).
* Frame-count-only SSE backpressure and process-local execution claims with no fencing or offline managed-policy cache.

---

## Primary Sources

* [OpenCode GitHub Repository](https://github.com/anomalyco/opencode)
* [OpenCode Official Site](https://opencode.ai)
* [OpenCode Releases (`v2.6.6`)](https://github.com/anomalyco/opencode/releases)
* [OpenCode Event Stream Spec](https://github.com/anomalyco/opencode/blob/dev/specs/v2/event-stream-architecture.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 8B, 17.1)
* [OpenCode Desktop](../opencode-desktop/README.md)
* [OpenChamber](../openchamber/README.md)
* [CodeNomad](../codenomad/README.md)
* [Anomaly Rune UI Framework](../opencode-rune/README.md)
* [OpenCode Mobile](../opencode-mobile/README.md)
* [OpenTunnel](../opentunnel/README.md)
* [OmO / Oh My OpenAgent](../omo/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
