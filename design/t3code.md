# Sharbh 0.1.0 T3 Code Parity and Minimal Thread-First Workbench

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented (0J Parity) / Draft (Minimal Workbench Delta)
* **Date:** 2026-12-26
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Workbench RFC](./workbench.md) | [OpenCode Surfaces](./opencode.md) | [Sublime Parity](./sublime.md) | [Feature Freeze](../features/freeze.md) | [Roadmap](./roadmap.md) | [Surfaces Spec](../specs/surfaces.md) | [Settings Matrix](./settings.md) | [T3 Code Dossier](../dossiers/t3code/README.md)

---

## Overview

This guide specifies T3 Code parity inside Sharbh `v0.1.0` Checkpoint `0J` (`FF-187`–`FF-194`). It also defines the minimal thread-first workbench delta and seven internal tools aligned to [workbench.md](./workbench.md) Wave 3. Repository `VERSION` stays at `0.0.1` until a usable multi-surface build passes the `cargo xtask` readiness gate for `0.1.0-alpha.N` and `0.1.0`. All work stays inside the frozen `38` `v0.1.0` crates (`44` total), with zero `v0.4.0` `srx-computer` dependency.

Sharbh delivers parity with T3 Code (`https://github.com/pingdotgg/t3code` and `https://t3.codes`) across seven dimensions. Those dimensions are Views, Workflows, UI, UX, DX, Settings, and Website documentation. All core runtime code stays pure Rust under `Apache-2.0` (`ADR-0019`) with `#![forbid(unsafe_code)]`.

## Architecture

`srxd` acts as the runtime control plane on `127.0.0.1:3773`. `srx-kit` is a compile-time shared crate compiled into each client surface, not a runtime network hop.

```mermaid
flowchart LR
    CLI["srx CLI (up, serve, status, connect)"] --> SRXD["srxd Control Plane (127.0.0.1:3773)"]
    IMP["srx import-t3 t3.json (Fail-Closed)"] --> SRXD
    SRXD --> DB["SQLite STRICT Tables (threads, queue, checkpoints)"]
    SRXD --> GIT["Worktree Git Engine (commit, push, pr-draft)"]
    SRXD --> GUI["Desktop GUI (srx-ui GPUI)"]
    SRXD --> TUI["SSH TUI (srx-tui Ratatui)"]
    SRXD --> WEB["Web Companion (srx-web, 0 B JS)"]
    SRXD --> RLY["Opt-In Relay (srx-relay)"]
    RLY --> MOB["Mobile (srx-mobile, Apple and Android)"]
    KIT["srx-kit (Compile-Time Shared Contract)"] -.-> GUI
    KIT -.-> TUI
    KIT -.-> WEB
    KIT -.-> MOB
```

## Seven-Dimension Parity Matrix

| Dimension | T3 Code (`t3.codes`) | Sharbh `v0.1.0` (`0J`) |
| :--- | :--- | :--- |
| **Views** | Desktop, Web, iOS, Android threads and diffs | Thread Hub, Checkpoints, PR Drafts, and Pending Approvals across Desktop, TUI, and Web |
| **Workflows** | `t3 up`, thread swaps, worktrees, PR actions | Create, swap, steer, queue, handoff, checkpoint, revert, commit, push, PR draft, and `t3.json` import |
| **UI** | Electron + Chromium + Node.js (`t3` server) | Native GPUI desktop, Ratatui SSH TUI, and zero-JS HTML web companion |
| **UX** | Command menu, quick pairing, diff preview | `Cmd+K` palette entries, TUI slash commands, `srx up --yes`, and QR pairing approval |
| **DX** | `t3 up`, `serve`, `status`, `connect`, env vars | `srx up --yes`, `serve`, `status`, `connect --qr`, `thread inspect`, `thread steer`, `import-t3` |
| **Settings** | Per-repo `t3.json` and global preferences | Shared `WorkspaceSettingsModel` with tighten-only untrusted repo precedence |
| **Website** | `https://t3.codes` product documentation | Published `0 B JS` pages at `/t3code/`, `/migrate/t3code/`, `/guides/t3code/`, and `/docs/guides/t3code/` |

## Views

### Desktop GUI (`srx-ui`)

* **Left Rail Thread Hub:** Displays thread count, `+ New`, active thread selection, provider/model badges, turn counts, and queue depth.
* **Quick Action Strip:** Exposes `Swap`, `Ckpt`, `Handoff`, and `PR Draft` buttons directly inside the sidebar for non-kiosk sessions.
* **Sessions Tab Card:** Shows provider filter chips, clickable Thread Hub inbox, composer-wired `Steer` and `Queue`, per-checkpoint `Revert`, `Archive`, queued prompts, `Commit`, `Push`, and `PR Draft`.
* **Settings Modal:** Exposes all ten persisted T3 Code settings as interactive chips (`PR Base`, `Port`, `Device Approval`, `Hooks`, `Auto Checkpoint`, `Quota`).
* **Latest PR Draft Preview:** Shows the offline PR draft title, head branch, and base branch after generation.
* **Three-State Pairing Console:** Distinguishes `pending approval`, `active`, and `revoked` devices and exposes a clickable `Approve` button.

### SSH TUI (`srx-tui`)

* **Header Status Bar:** Displays `Threads: N` and `Pending Devices: M` alerts beside active mode and theme badges.
* **Sessions Pane:** Lists Thread Hub summary counts and top active threads with `*` selection markers and turn/queue counters.
* **Agents Overlay:** Reports live thread count and pending device approvals alongside subagents and swarm events.
* **Settings Overlay:** Renders all shared T3 Code settings directly from `WorkspaceSettingsModel`.

### Web Companion (`srx-web`)

* **Zero-JS Strict CSP:** Ships `0 B` JavaScript, zero inline `style` attributes, and zero browser storage tokens (`INV-SURF-06`).
* **Pending Device Approvals Panel:** Renders unapproved devices with one-click `Approve` forms for Operator sessions and read-only badges for Observers.
* **Thread Hub Forms:** Provides Operator POST routes for create, swap model, steer, queue, handoff, checkpoint, revert, and archive.
* **Checkpoints and Queue Views:** Lists up to four checkpoints per thread with guarded `Revert` forms and queued prompt badges.
* **Worktree Git Actions:** Provides Operator POST routes for commit, policy-gated push, and offline PR draft generation.
* **BYO Quota Telemetry:** Shows model name, token counts, cost versus task cap, and breaker state when `show_byo_quota_telemetry` is true.
* **Control-Plane Settings Form:** Displays live `CMD_SETTINGS_GET` values and edits all ten T3 Code keys, including port and port offset.
* **Zero-JS Provider Filter:** Filters thread cards by `All`, `claude`, `codex`, `opencode`, or `local` with pure CSS `:has()` rules.
* **Prefilled Defaults:** Pre-selects provider, `env_mode`, prompt delivery mode, and PR base branch from live persisted settings.

## Workflows

1. Start the local control plane with `srx up --yes --no-browser`.
2. Verify daemon state, thread count, pending device approvals, and `t3.json` migration hints with `srx status`.
3. Preview an existing `t3.json` file safely with `srx import-t3 t3.json`.
4. Create a worktree-isolated thread with `srx thread create "Auth fix" --provider claude --model default`.
5. Send an immediate follow-up instruction with `srx thread steer <id> "Keep existing API signatures"`.
6. Inspect combined thread metadata, queue depth, and checkpoints with `srx thread inspect <id>`.
7. Save a Git tree checkpoint and guard rollbacks with `--expected-tree` to prevent silent overwrites.
8. Issue a pairing card with `srx connect --qr` and approve the device with `srx pair approve <device_id>`.

## UI and UX

### `Cmd+K` Command Palette (`srx-ui`)

* `Thread Hub: New Thread`
* `Thread Hub: Cycle Provider / Model`
* `Thread Hub: Save Turn Checkpoint`
* `Thread Hub: Revert Latest Checkpoint`
* `Thread Hub: Handoff to Next Provider`
* `Thread Hub: Archive Active Thread`
* `Worktree: Commit Staged Changes`
* `Worktree: Push Branch (Policy-Gated)`
* `Worktree: Draft Pull Request`
* `Pairing: Approve Pending Device`

### TUI Slash Commands (`srx-tui`)

* `/thread [new <title>|steer <prompt>|queue <prompt>|send <prompt>|archive [id]|filter <provider>]`
* `/model <provider> [model]`
* `/handoff <provider> [model]`
* `/checkpoint [label]`
* `/checkpoints`
* `/queue`
* `/revert <checkpoint_id> [tree_oid]`
* `/commit <worktree_id> <message>`
* `/push <worktree_id> [remote]`
* `/pr <worktree_id> [base_branch]`
* `/connect`

## DX

Sharbh mirrors T3 Code environment overrides with fail-closed validation:

* `SRX_HOST` defaults to `127.0.0.1`. Non-loopback bindings require `--lan`.
* `SRX_PORT` defaults to `3773`.
* `SRX_PORT_OFFSET` adds a bounded instance offset up to `1000`.
* `SRX_INSTANCE` isolates daemon state directories under `instances/<slug>`.
* `srx up --yes` performs non-interactive startup and preserves fail-closed sandbox, hook, and device-approval defaults.
* `srx status` prints actionable hints when devices wait for approval or when `t3.json` exists in the current directory.

## Settings

`WorkspaceSettingsModel` in `srx-kit` shares all T3 Code preferences across Desktop, TUI, Web, and Mobile:

| Setting Key | Default | Untrusted Repo Rule |
| :--- | :--- | :--- |
| `default_thread_provider` | `claude` | Override allowed |
| `default_thread_env_mode` | `worktree` | Override allowed |
| `default_prompt_delivery` | `steer` | Override allowed |
| `auto_checkpoint_per_turn` | `true` | Override allowed |
| `default_pr_base_branch` | `main` | Override allowed |
| `control_plane_port` | `3773` | Global only |
| `control_plane_port_offset` | `0` | Global only |
| `t3_untrusted_hooks_blocked` | `true` | Tighten-only |
| `require_approval_for_new_devices` | `true` | Tighten-only |
| `show_byo_quota_telemetry` | `true` | Global only |

All keys are indexed in `search_settings()`. Users can search `3773`, `t3.json`, `steer`, `worktree`, or `device` from the Settings modal.

Sharbh persists all ten keys inside `<state_dir>/antigravity_settings.yaml` through `CMD_SETTINGS_GET` and `CMD_SETTINGS_UPDATE`. Desktop, Web, and TUI synchronize these persisted defaults on each refresh. Untrusted projects cannot weaken hook checks or device approval, and cannot change global port or quota keys. Live `srxd` RPC handlers enforce `require_approval_for_new_devices`, `default_thread_provider`, `default_pr_base_branch`, and `auto_checkpoint_per_turn` automatically.

## Mobile, TV Wallboard, and Website Product Pages

### Mobile Surfaces (`srx-mobile`, `app/apple`, `app/android`)

* **Pure-Rust Core (`srx-mobile`):** Tracks `MobileThreadHubState` (`MAX_MOBILE_THREADS = 64`), pending device counts, provider cycling, and fail-closed defaults inside the frozen 8-symbol C-ABI boundary.
* **Apple SwiftUI (`app/apple`):** Ships provider filter, per-checkpoint `Revert`, `Archive`, BYO quota caption, pending device approvals with `Approve`, and all ten editable settings.
* **Android Compose (`app/android`):** Mirrors Apple with provider filter chips, `Archive`, per-checkpoint `Revert`, live `UsageSummary` quota telemetry, device approvals, and `Port Offset`.

### 10-Foot TV Wallboard (`srx-web /tv`)

* Renders a read-only `Thread Hub` KPI counter and up to four active thread titles sanitized with `TvSanitizedView`.
* Emits zero `<form>` elements, zero session tokens, zero secrets, zero `<script>` tags, and zero inline `style` attributes.

### Website Product Pages (`srx-site`)

* Publishes `/t3code/`, `/migrate/t3code/`, `/guides/t3code/` (`gh-pages`), `/docs/guides/t3code/` (`sharbh.dev`), and `/schema/t3code.json`.
* Adds cross-links through `PARITY_HUB_LINKS` in `/`, `/docs/`, `/surfaces/`, `/workflows/`, `/config/`, and `llms.txt` with `0 B` JavaScript and `0` broken links.

## Minimal Thread-First Workbench and Seven Internal Tools

This delta inherits [workbench.md](./workbench.md) Wave 3 as the single authority for shell topology, layout persistence, opcodes, and the `v0.1.0` `srx-webview` boundary.

### Single-Authority Shell Topology

* **Six `PartRegion` entities:** Keep `TopBar`, `WorkspaceRail`, `MainStage`, `ToolDrawer`, `TerminalDock`, and `StatusBar` in `crates/srx-kit/src/part.rs`.
* **Minimal cold start:** Launch in `WorkspaceMode::ThreadFirst` with `drawer_open = false` and `terminal_drawer_open = false`. Show zero persistent shell or tool tab bars at rest.
* **Seven internal tools:** Mount `Open File` on `MainStage` (`Cmd+P`) and `Terminal` on `TerminalDock` (`Cmd+J`). Mount `Review`, `Browser`, `Media`, `Plugins`, and `Background Tasks` inside the right `ToolDrawer`.
* **Unconditional `srx-kit` contract:** Keep `PartRegion` IDs and tool state outside `#[cfg(feature = "editor")]`. `srx-mobile` (`default-features = false`) shares those types without `srx-editor`.
* **Additive layout file:** Persist layout state in `workbench-layout.v2.json` (`0o600`, `O_NOFOLLOW`, `flock`/`LockFileEx`, atomic rename, `.bak` rotation, `<= 16 KiB`). Leave `ui-state.v1.json` and `workbench-layout.v1.json` untouched on disk for lossless rollback.
* **Disjoint wire contract:** Reuse `CapFlags::SHELL_DRAWER_V1 = 1 << 29` and opcodes `0x00C2..=0x00CD` from [workbench.md](./workbench.md) Wave 3.
* **Legacy sprawl cleanup:** Retire `DesktopTab` (15), `InspectorTab` (8), `AuxPaneTab` (7), and `BottomDrawerTab` (6) after test migration. Merge `gpui_app::SettingsSection`, `srx_kit::SettingsSection`, and `OpenCodeSettingsPage` into `WorkspaceSettingsModel`. Normalize residual `.runecap` strings to `.srxcap`.

### Target Latency, Memory, and Pacing Budgets

* **Cold launch:** Paint Frame 0 in `< 100 ms` and attach interactive state in `< 150 ms`. Defer font hashing, `shell.sync_daemon()`, `workspace.rescan()`, and config import past Frame 0 through `FirstFrameBootState` (`crates/srx-ui/src/shell.rs`).
* **Persistent IPC:** Reuse `DesktopDaemonClient::spawn_worker()` (`tokio`-free `std::thread` in `crates/srx-ui/src/daemon.rs`). Gate mutating RPC actions on fresh `ChangeId` and `expected_tree_oid` values.
* **Input latency:** Keep input-to-frame under `< 8 ms`. Retain `alacritty_terminal` as the sole terminal owner (`2,000`-line scrollback cap, `50–75 ms` resize debounce) and delete duplicate `session_output` and `session_scrollbacks` buffers.
* **Drawer hydration:** Paint the drawer skeleton in `< 16 ms`. Keep one cached unpinned tool or two pinned tools in the LRU.
* **Idle memory:** Stay `<= 180 MiB` PSS on Desktop. Sample process PSS through `crates/srx-sys` on drawer close or switch, and evict closed-drawer caches above `160 MiB`.
* **Dormant pacing:** Use `PacingTier::Dormant0Hz` (`0` wakeups per minute idle). Replace closed-`tasks` polling with push badges from `srxd`.
* **Telemetry:** Record `boot.ttfp_ms`, `boot.interactive_ms`, `frame_p95_us`, `drawer.open_us`, `drawer.switch_us`, `memory.pss_kib`, and `layout_migration_outcome` in `SrxCapRing` (`crates/srx-kit/src/mcp_host.rs`).

### Bounded `browser` and `media` Rules

* **`browser` (`v0.1.0`):** Default `browser_url` to empty or a leased `LoopbackPreviewProxy` URL (`<branch>-<hash>.localhost`). Reject `https://example.com` and wildcard `127.0.0.1:*` under `AirgapLocal` and `INV-GUI-07`. Honor [ADR-0001](../adr/0001-ui.md) with zero embedded WebViews in `v0.1.0`; show `@eN` accessibility snapshots, console logs, network logs, and OS `"Open in Browser"`.
* **`media` (`v0.1.0`):** Update `classify_extension` (`crates/srx-ui/src/workspace.rs`) so `.svg`, audio, and video never classify as `FilePreviewKind::Code`. Decode only metadata-stripped PNG, JPEG, and WebP rasters (`<= 10 MiB` input per `INV-GUI-02`, `<= 2048×2048`, `<= 16 MiB` RGBA, evict on close). Exclude `MPL-2.0`, `LGPL`, and `GPL` codecs. Hand PDF, audio, and video files to OS `"Open in Viewer"`.

### Approval Safety Contract

* **Dual visibility:** Keep the non-stealing `TopBar` Approval Beacon (`Alt+A`, `Esc`-immune `SafetyCapsuleLock` through `OverlayDispatcher::pop_protected`). Mirror it with an inline blocked-thread banner visible in macOS fullscreen and Linux tiling managers.
* **Cryptographic binding:** Extend `PendingApprovalRecord` (`crates/srx-proto/src/daemon_rpc.rs`) with additive `#[serde(default)]` `thread_id`, `action_digest`, and `action_risk` fields.
* **Safe confirmation:** Enforce a `>= 500 ms` dwell guard on `Non-Reversible` actions. Forbid cross-thread Approve All actions.

### Route-Clean `srx-web` and Two-Lane `srx-mobile`

* **`srx-web`:** Keep `0 B` JS SSR (`script-src 'none'`, zero inline `style`, zero browser storage, zero cookies per `INV-SURF-06`). Serve bounded images from `GET /api/v1/media/blob` with `Content-Security-Policy: sandbox`, `X-Content-Type-Options: nosniff`, and `img-src 'self'`. Keep the existing `/editor` `wasm32` island (`WebEditorIsland`), fix `/assets/app.css` and broken `/diff` and `/plan` links in `crates/srx-web/src/ui.rs` and `crates/srx-web/index.html`, and align default loopback port `3773`.
* **`srx-mobile`:** Keep `crates/srx-mobile/include/srx_mobile.h` and `app/apple/Sources/CSrxMobile/include/srx_mobile.h` byte-identical at eight symbols (`SRX_MOBILE_ABI_VERSION = 1`). Append `postcard` variants strictly in Wave 3 tail order (`IngestDeltaChunk`, `SessionDeltaBatch`, `TerminalGridPatch`, then `BgTasksSummary`, `MediaMeta`, `WorkerHealth`). Verify wire compatibility with golden byte-vector tests in `crates/srx-mobile/tests/abi_parity.rs`.
* **Approval isolation:** Split `MobileSession::events` into a non-droppable Control lane (`ApprovalReady`) and a coalescing Delta lane. Terminal or chat bursts never evict `Cedar` approvals.
* **Mobile breakpoints:** Use `BreakpointClass::Compact` (`< 600 px`) for Phone bottom sheets, `Medium` (`768–1023 px`) for Tablet slide-overs, and `Expanded` (`>= 1024 px`) for split layouts.

### Six-Surface Capability Matrix

| Tool | Desktop (`srx-ui`) | SSH TUI (`srx-tui`) | Web (`srx-web`) | Phone (`Compact`) | Tablet (`Medium` / `Expanded`) | TV (`INV-SURF-10`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`Open File`** | `MainStage` Editor (`Cmd+P`) | Stage Editor | `/editor` `wasm32` island | Read-only or `<= 64 KiB` draft | Read-only or `<= 64 KiB` draft | Hidden |
| **`Review`** | `ToolDrawer` diff | Shared `HeadlessDiffReview` | `0 B` JS SSR diff | Bottom-sheet triage | Slide-over diff | Hidden |
| **`Terminal`** | Bottom `TerminalDock` (`Cmd+J`) | Native PTY split | `0 B` JS SSR log view | Bottom-sheet VT grid | Slide-over VT grid | Hidden |
| **`Browser`** | `@eN` snapshot + OS handoff | `@eN` text fallback | `@eN` SSR snapshot | `@eN` snapshot + OS handoff | `@eN` snapshot + OS handoff | Hidden |
| **`Media`** | Bounded raster + OS handoff | Metadata summary | Same-origin `img-src 'self'` | Native OS viewer (HTTP `206`) | Native OS viewer (HTTP `206`) | Hidden |
| **`Plugins`** | `UiSlotTree` slot | `TuiFallbackNode` | `0 B` JS SSR list | Summary sheet | Slide-over list | Hidden |
| **`Background Tasks`** | `srxd` rollup + budgets | Rollup overlay | `0 B` JS SSR list | Rollup sheet | Slide-over rollup | Read-only KPI only |

---

## Security and Clean-Room Boundary

* **No Electron or Node.js:** Sharbh replaces the Electron shell and Node.js server with native pure-Rust binaries.
* **No Unsandboxed `t3.json` Hooks:** `srx import-t3` neutralizes lifecycle hooks by default and rejects untrusted execution.
* **No Hosted Relay Default:** `AirgapLocal` stays the default egress tier; remote pairing requires opt-in self-hosted `srx-relay` or LAN mode.
* **Mandatory Device Approval:** Newly paired devices default to `approved = false` until an Operator approves them.
* **Secret-Scrubbed Handoffs:** Cross-agent handoffs redact sensitive tokens through `LinearSecretMatcher` before target context injection.
* **Role Separation:** Web companion routes require valid session tokens and return `403` (`SRX-WEB-E05`) for Observer writes.

## Risks and Limits

* **`srx-kit` feature gate:** Placing shared shell types behind `#[cfg(feature = "editor")]` breaks `srx-mobile`. Keep `PartRegion` IDs and tool state unconditional.
* **Mobile approval eviction:** High-rate delta streams can overflow one shared queue. Isolate `ApprovalReady` inside the non-droppable Control lane.
* **Idle power draw:** Periodic timers break `PacingTier::Dormant0Hz`. Drive badge updates and PSS eviction strictly from events.
* **`v0.1.0` WebView and codec limits:** Live embedded browsers and visual PDF rendering wait for `v0.2.0` (`ADR-0001`). Do not link `MPL-2.0`, `LGPL`, or `GPL` codecs in `srx-ui`.
* **Layout rollback safety:** Never mutate `ui-state.v1.json` or `workbench-layout.v1.json` in place. Write `workbench-layout.v2.json` atomically with `.bak` rotation.

## Implementation Delta and Verification

### Phased Delta (Repo-Relative Paths)

1. **Phase 1 (`srx-kit`, `srx-proto`, `srxd`, `srx-store`):** Move `PartRegion` IDs outside `feature = "editor"` (`crates/srx-kit/src/lib.rs`, `crates/srx-kit/src/part.rs`). Add `PendingApprovalRecord` fields (`crates/srx-proto/src/daemon_rpc.rs`) and `SrxCapRing` metrics (`crates/srx-kit/src/mcp_host.rs`). Enforce `0x00C2..=0x00CD` and `tasks` budget caps in `crates/srxd`.
2. **Phase 2 (`srx-ui`, `srx-sys`):** Wire `FirstFrameBootState` (`crates/srx-ui/src/shell.rs`) and `DesktopDaemonClient::spawn_worker()` (`crates/srx-ui/src/daemon.rs`). Add `crates/srx-sys` PSS probe and `workbench-layout.v2.json` migration (`crates/srx-ui/src/state.rs`). Fix `classify_extension` (`crates/srx-ui/src/workspace.rs`) and bounded raster handling (`crates/srx-ui/src/media.rs`). Retire 36 legacy tab variants and duplicate Settings enums (`crates/srx-ui/src/gpui_app.rs`, `crates/srx-ui/src/gpui/*`).
3. **Phase 3 (`srx-web`):** Fix `/assets/app.css`, `/diff`, and `/plan` routes in `crates/srx-web/src/ui.rs` and `crates/srx-web/index.html`. Align loopback port `3773` (`crates/srx-web/src/security.rs`). Verify `GET /api/v1/media/blob` sandbox headers (`crates/srx-web/src/server.rs`).
4. **Phase 4 (`srx-mobile`, `app/apple`, `app/android`, `srx-site`):** Split `MobileSession::events` into two lanes (`crates/srx-mobile/src/ffi.rs`) and add golden `postcard` tests (`crates/srx-mobile/tests/abi_parity.rs`). Keep both `srx_mobile.h` copies byte-identical. Synchronize `crates/srx-site/src/routes.rs` and `journeys/README.md`.

### Verification Commands

* `rustfmt --edition 2024 --check` on modified Rust files.
* `CARGO_INCREMENTAL=0 cargo clippy -p srx-kit -p srx-proto -p srx-web -p srx-mobile -p srx-tui -p srxd --all-targets -- -D warnings`
* `CARGO_INCREMENTAL=0 cargo clippy -p srx-ui --features gpui-headless --all-targets -- -D warnings`
* `CARGO_INCREMENTAL=0 cargo test -p srx-kit -p srx-proto -p srx-web -p srx-mobile -p srx-tui`
* `cargo xtask docs check && cargo xtask research check && cargo xtask site check`

## Research Evidence Base

Target multi-agent thread workflows and repository patch-checkpoint design reference public software-engineering benchmarks, including [SWE-bench](https://arxiv.org/abs/2310.06770) and [SWE-bench Goes Live!](https://arxiv.org/abs/2505.23419).
