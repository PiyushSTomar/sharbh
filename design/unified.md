# Unified Thread-First Workbench and Multi-Surface T3 Code Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-25
* **Standard:** ASD-STE100 Issue 9

--------------------------------------------------------------------------------

> [!NOTE]
> **Single-authority shell reconciliation (2026-12-26):** [workbench.md](./workbench.md) Wave 3 is the single authority for shared resting-shell `PartRegion` topology, `workbench-layout.v2.json`, the `v0.1.0` `srx-webview` boundary ([ADR-0001](../adr/0001-ui.md)), `CapFlags::SHELL_DRAWER_V1 = 1 << 29`, disjoint opcodes `0x00C2..=0x00CD`, and `srx-mobile` `postcard` tail order. Unified T3 Code parity details remain in this document.

## Overview

This document specifies one minimal thread-first workbench across Desktop (`crates/srx-ui`), Web (`crates/srx-web`), and Mobile (`crates/srx-mobile`, `app/apple`, `app/android`). It pairs a low-noise launch layout with multi-agent Thread Hub workflows (`FF-187`–`FF-194`) and updated `srx-site` documentation.

The default shell keeps three zones on wide viewports:

1. A collapsible left Thread Hub rail showing repositories, Git worktrees, branches, active threads, provider badges, background-task status dots, and pending device counts.
2. A centered thread canvas showing typed inline cards (`Prompt`, `ToolCall`, `CommandBlock`, `DiffSummary`, `PlanCard`, `ApprovalPointer`, `Handoff`) and a composer (`@` file mentions, `/` slash commands, provider swap, `Steer` versus `Queue`, fork, and turn checkpoints).
3. An on-demand right 7-tool drawer (`browser`, `review`, `terminal`, `media`, `file`, `plugins`, `tasks`) that stays closed at launch (`drawer_open = false`) and opens when a user clicks an inline artifact chip, toolbar icon, or shortcut.

Non-tool controls move out of persistent tab bars. Pending `Cedar` approvals use a non-stealing Approval Beacon plus an inline blocked-thread banner that opens the sealed `SafetyCapsule`. Device pairing, all ten T3 Code settings, appearance, and `/report` live inside the searchable Settings modal (plus a direct Connect/Pair entry point).

## The Problem

Six verified codebase defects prevent the current UI from delivering a calm, fast, unified workbench across Desktop, Web, and Mobile:

1. **Non-thread launch and blocked Frame 0:** `SharbhDesktopView::with_workspace` (`crates/srx-ui/src/gpui_app.rs:647`) starts on `DesktopTab::Board` with `terminal_drawer_open = true` (`gpui_app.rs:656`). Before Frame 0 paints, `run_native_window_with_morph_level` (`gpui_app.rs:11583-11595`) hashes sidecar fonts synchronously, and `with_workspace` (`gpui_app.rs:505-535`) runs `shell.sync_daemon()`, `zed_delta.load_workspace_zed_configs()`, and `workspace.rescan()` (up to `2,048` files). `UiDaemonBridge::poll()` (`crates/srx-ui/src/daemon.rs:212`) runs 9 synchronous RPCs per UI-thread poll, and terminal output is copied three times (`session_output`, `session_scrollbacks`, `terminal_emulators`).
2. **Overlapping tab and settings sprawl:** `srx-ui` carries **36 tab variants** across 4 enums (`DesktopTab` [15], `InspectorTab` [8], `srx_kit::AuxPaneTab` [7], `BottomDrawerTab` [6]) plus 3 competing Settings enums (`gpui_app::SettingsSection` [10], `srx_kit::SettingsSection` [3], `OpenCodeSettingsPage` [14]). Search inside the 10-section Settings modal (`gpui/palette.rs:212`) queries the 3-variant enum. `gpui/rail.rs:116-350` renders worktrees and files instead of `ag.threads`.
3. **Unbounded or blocked `browser` and `media` paths:** `AntigravityDeskState::default()` (`antigravity.rs:174`) sets `browser_url: "https://example.com"`, which `PreviewUrlGuard::validate` (`security.rs:297-368`) rejects under `INV-GUI-07` (`<branch>-<hash>.localhost` only). `srx-ui/Cargo.toml` links zero media decoders (`resvg`/`usvg` and `symphonia` are `MPL-2.0`; `ffmpeg` is `LGPL`/`GPL`), and `workspace.rs:150-191` misclassifies `.svg`, audio, and video files as `FilePreviewKind::Code`.
4. **Web CSP and route contradictions:** `crates/srx-web/src/csp.rs:12` sets `script-src 'self' 'wasm-unsafe-eval'` globally on `DOCUMENT_CSP` and omits `media-src`. `render_editor_island_page` (`ui.rs:5986-6004`) links `/app.css` instead of `/assets/app.css` and dead `/diff` and `/plan` routes. `crates/srx-site/src/verify.rs:88-93` fails CI if any tracked `.js` file exists in git.
5. **Unwired Mobile FFI and approval eviction risk:** `crates/srx-mobile/src/companion.rs` defines Thread Hub, Diff, Schedule, Subagent, and Browser state structs, yet `ffi.rs` (`MobileSession`) and `types.rs` (`MobileRequest`/`MobileResponse`) do not expose them. Sharing `MobileSession.events` (`MAX_PENDING_EVENTS = 1_024`, `pop_front()`) with preview screenshots would silently evict `Cedar` approvals, and raw `(x, y)` tap-to-act invites TOCTOU clickjacking (`INV-SURF-09`).
6. **Approval visibility and shortcut conflicts:** A titlebar-only Approval Beacon vanishes in macOS fullscreen and Linux tiling WMs. `Alt+A` inserts `å` on macOS and does not exist on touchscreens.

## Goals

* **Calm thread-first launch:** Desktop, Web, and Mobile open on the active thread canvas with the right 7-tool drawer closed (`drawer_open = false`).
* **Measured speed and memory budgets:** Frame-0 paint completes in `< 100 ms` (`< 150 ms` interactive with deferred daemon attach), input-to-frame stays `< 8 ms`, drawer open/switch stays `< 16 ms`, and idle Desktop PSS stays `<= 180 MiB` (with evicted closed-drawer caches).
* **Single cross-surface shell model:** One canonical `srx-kit` 7-tool drawer (`browser`, `review`, `terminal`, `media`, `file`, `plugins`, `tasks`) replaces and deletes the 36 legacy tab variants and 3 Settings enums.
* **Lossless layout migration:** Additive `workbench-layout.v2.json` (`0o600`, `O_NOFOLLOW`, `.bak` rotation) migrates from `workbench-layout.v1.json` without mutating `v1` or `ui-state.v1.json`.
* **Complete T3 Code parity (`FF-187`–`FF-194`):** Thread Hub, mid-thread model swap, `Steer`/`Queue`, handoff, guarded checkpoints, worktree Commit/Push/PR Draft, fail-closed `t3.json` import, BYO quota strip, 3-state device pairing approvals, and 10/10 persisted settings (separating `UserGlobal` security controls from workspace overrides).
* **Bounded pure-Rust `browser` and `media`:** `browser` defaults to empty or leased `PreviewProxy` (`<branch>-<hash>.localhost`, fail-closed under `AirgapLocal`) with `@eN` AX tree; `media` handles allowlisted raster images (`<= 2048×2048`, `<= 16 MiB` decoded RGBA, metadata stripped) plus container/header metadata in-process. Heavy DOM, PDF, and screenshot frames escalate lazily to out-of-process `srx-webview` and `srx-computer` (`0 MiB` idle PSS).
* **Route-split Web contract:** Default `srx-web` SSR routes serve `0 B` JS with `script-src 'none'`. Opt-in `/island/*` routes load a Rust-emitted SRI loader (`<= 8 KiB` gzip, `0` tracked `.js` files in git) and `srx-web.wasm` (`<= 2.0 MiB` gzip, zero browser storage under `INV-SURF-06`). `srx-site` stays `0 B` JS with `0` broken links.
* **Adaptive Mobile parity over frozen C-ABI:** Keep `srx_mobile.h` frozen at 8 symbols (`SRX_MOBILE_ABI_VERSION = 1`, both header copies byte-identical) with append-only `postcard` variants, a separate 1-slot latest-frame mailbox (`<= 128 KiB`, `<= 2 fps`, cleared on `SuspendNow`), `(frame_seq, @eN, role_hash)` CAS tap-to-act for Phone `browser`, native read-only Phone `media`, and full 7-tool Tablet layout (`>= 768 px` breakpoints).
* **Hard workspace invariants:** Zero new crates beyond the frozen `44`-crate workspace (`38` `v0.1.0`), sole `Apache-2.0` core (`ADR-0019`), `#![forbid(unsafe_code)]` on native Track A crates (`deny(unsafe_code)` with zero `unsafe {}` blocks solely on `wasm32` `wasm_abi.rs` exports and the isolated `srx-mobile` C-ABI shim), `AirgapLocal` defaults, and `INV-SURF-10` TV read-only isolation.

## Non-Goals

* Embedding Chromium, `libwebkit`, `WebView2`, Electron, or `MPL-2.0`/`LGPL`/`GPL` media codecs (`resvg`, `usvg`, `symphonia`, `ffmpeg`) inside `srx-ui` or `srx-mobile`.
* Adding any crate beyond the frozen `44`-crate workspace or altering the 8 exported C symbols in `srx_mobile.h`.
* Shipping JS frameworks, `ServiceWorker`, or browser persistent storage (`localStorage`, `sessionStorage`, `IndexedDB`, `document.cookie`) in `srx-web` or `srx-site`.
* Modifying `ui-state.v1.json` or `workbench-layout.v1.json` in place.
* Building arbitrary recursive N-pane docking, tear-off multi-window panes, or in-process video transcoding in `v0.1.0`.
* Replacing the isolated read-only TV kiosk wallboard (`--kiosk-tv`, `?mode=tv`).

## Open Questions

None. All open questions from Step 2 were resolved by the author and incorporated into the Technical Plan below. Repository `VERSION` remains anchored at `0.0.1` until a usable multi-surface application passes the `cargo xtask` readiness gate for `0.1.0-alpha.N` and `0.1.0`.

## Critical User Journeys (CUJs)

### CUJ 1: Instant Thread-First Cold Launch and Multi-Agent Steering

* **Given**: A developer opens Sharbh Desktop with an existing `workbench-layout.v1.json` and a live `srxd` daemon containing 5 active worktree threads.
* **When**: The application launches.
* **Then**: Frame 0 paints the Thread Hub rail, active thread canvas, and closed right drawer in `< 100 ms` without blocking on font hashing, file scanning, or daemon RPCs; `workbench-layout.v2.json` is written atomically while `v1` stays intact; the developer creates a thread, swaps its provider mid-thread, and steers a follow-up prompt in `< 8 ms` input-to-frame.

### CUJ 2: Artifact-Triggered Drawer Work with Pin/Split

* **Given**: The right 7-tool drawer is closed during an active agent turn that emits a `DiffSummary`, a `CommandBlock`, and a `File` reference card.
* **When**: The developer clicks the diff chip and then pins `terminal` beside `review`.
* **Then**: The drawer opens in `< 16 ms` to `review` with per-turn diffs, checkpoints, and guarded `Revert`; pinning splits `review` and `terminal` without resurrecting legacy tabs; closing restores the calm canvas and evicts idle caches to stay `<= 180 MiB` PSS.

### CUJ 3: Bounded `browser` and `media` Inspection with Lazy Worker Escalation

* **Given**: Desktop runs under default `AirgapLocal` egress and a thread produces a local preview URL, a PNG screenshot, and an SVG or PDF file.
* **When**: The developer opens `browser` and `media`.
* **Then**: `browser` rejects `https://example.com` and wildcard `127.0.0.1:*` URLs, allows only the leased `<branch>-<hash>.localhost` `PreviewProxy` target with an `@eN` AX tree, and offers an external-browser escape hatch; `media` displays the metadata-stripped bounded PNG (`<= 2048×2048`, `<= 16 MiB` RGBA) and read-only metadata for SVG/PDF/audio/video without loading excluded codec libraries; heavy DOM or screenshot requests escalate lazily to out-of-process `srx-webview` or `srx-computer` (`0 MiB` idle PSS).

### CUJ 4: Zero-JS SSR Web Companion and Opt-In Pure-Rust `wasm32` Island

* **Given**: An operator opens `srx-web` in a browser on `/` and later opens `/island/terminal` (or `/island/editor`).
* **When**: The browser loads `/` and switches threads, filters providers, inspects diffs, and saves T3 Code settings.
* **Then**: `/` returns `0 B` JS with `script-src 'none'`, zero inline `style` attributes, zero browser storage tokens, and working `/assets/app.css` styling; opting into `/island/*` loads only a Rust-emitted SRI loader (`<= 8 KiB` gzip, `0` tracked `.js` files in git) plus `srx-web.wasm` (`<= 2.0 MiB` gzip) with volatile in-memory auth only.

### CUJ 5: Adaptive Mobile Supervision, Isolated Frame Mailbox, and CAS Approval

* **Given**: An operator pairs an iPhone (`Compact`) and an iPad (`Medium`/`Wide`) over `srx-relay` with a host running 2 concurrent threads, one of which hits a `Non-Reversible` `Cedar` approval while `browser` preview frames stream.
* **When**: The phone polls events and the operator taps an element in `browser` and reviews the pending approval.
* **Then**: `browser` frames occupy only the 1-slot `<= 128 KiB`, `<= 2 fps` mailbox and never evict the `Cedar` approval from `MobileSession.events`; tapping sends `(frame_seq, @eN, role_hash)` CAS and fails closed if the page changed; `media` renders natively read-only on Phone; the approval banner identifies the exact source thread, branch, and action digest before biometric confirmation; the iPad displays the full 7-tool layout.

--------------------------------------------------------------------------------

## Technical Plan (Architecture)

### 1. Release Gate, Versioning Anchor, and System Topology

Repository `VERSION` stays anchored at `0.0.1` while pre-GA work executes (`AGENTS.md` Section 6). Only a usable multi-surface application that passes the `cargo xtask` readiness gate advances to `0.1.0-alpha.N` or `0.1.0`. A companion ADR promotes `srx-web` (`0 B` JS SSR plus opt-in `/island/*`) and the lazy `srx-webview` IPC seam into the `v0.1.0` target, aligning `specs/README.md` and `design/roadmap.md`.

```mermaid
flowchart LR
    SRXD["srxd Daemon (SQLite, Budgets, RPC)"] --> KIT["srx-kit (WorkbenchShellState, ToolDrawerTab)"]
    KIT --> UI["Desktop srx-ui (5 GPUI Region Entities)"]
    KIT --> WEB["Web srx-web (0 B JS SSR + /island/*)"]
    KIT --> MOB["Mobile srx-mobile (Frozen 8-Symbol C-ABI)"]
    MOB --> IOS["app/apple (SwiftUI)"]
    MOB --> AND["app/android (Compose)"]
    UI --> WV["Lazy srx-webview Worker (0 MiB Idle)"]
    UI --> COMP["Lazy srx-computer Capture (Default Off)"]
```

### 2. Canonical `srx-kit` Shell State, 7-Tool Taxonomy, and 36-Tab Disposition

One shared `ToolDrawerTab` enum in `srx-kit` defines the single-word canonical slugs for Desktop, Web, and Mobile: `browser`, `review`, `terminal`, `media`, `file`, `plugins`, and `tasks`. One `WorkbenchShellState` struct owns `rail_open`, `rail_width_px`, `drawer_open`, `drawer_tool`, `pinned_tool`, `drawer_width_px`, `active_thread_id`, and `workspace_mode`.

Tool scoping rules are deterministic:

* **Thread/worktree-scoped:** `review`, `terminal`, and `tasks` track the active thread and its worktree.
* **Workspace-scoped (with optional thread pin):** `file`, `browser`, `media`, and `plugins` persist across thread switches unless pinned.

`srx-kit::PartViewHost` updates from six hardcoded regions (`DiffDrawer`, `TerminalDock`) to five independent regions: `TopBar`, `ThreadRail`, `ThreadCanvas`, `ToolDrawer`, and `StatusBar`. `WorkspaceMode::ThreadFirst` and `WorkspaceMode::IdeFull` (`Cmd+Alt+M` / `Ctrl+Alt+M`) remain as layout presets over those same five regions, and the right drawer allows pinning one secondary tool (`review` plus `terminal`).

| Legacy Surface (36 Tabs + 3 Settings Enums) | Target Home |
| :--- | :--- |
| `Approvals` | Non-stealing Approval Beacon plus inline blocked-thread banner opening sealed `SafetyCapsule` |
| `Pairing`, `Settings` (10 + 3 + 14 views), `Report` | One searchable Settings modal (`Cmd+,` / `Ctrl+,` / visible button) plus top-level Connect/Pair button |
| `Board`, `Roadmap` / `Plan`, `Proposals` | Inline `PlanCard` items in `ThreadCanvas`, Markdown/Mermaid in `file`, active waves in `tasks` |
| `Sessions`, `Diff` | `ThreadRail` (Thread Hub) and `review` drawer tool |
| `Chat`, `Preview` | `ThreadCanvas` (`Chat`); `file`, `media`, and `browser` (`Preview`) |
| `Editor`, `Notebooks`, `Debug` gutters | `file` drawer tool (virtualized viewer/editor) |
| `Terminal`, `Output`, `DebugConsole`, `Processes` | `terminal` drawer tool (`alacritty_terminal`) |
| `Schedules`, `Subagents`, `Runs` / `Tasks`, `Tests`, `Problems` | `tasks` drawer tool with sub-filters |
| `Plugins`, `McpApps` | `plugins` drawer tool |
| `Browser` | `browser` drawer tool |
| TV Kiosk (`--kiosk-tv`, `?mode=tv`) | Isolated read-only `TvWallboardView` (`INV-SURF-10`) |

Strangler adapters may shield legacy tests during migration, but all 36 legacy tab variants and duplicate Settings enums are deleted before `v0.1.0` freeze.

### 3. Desktop (`srx-ui`) Async Boot, Frame Pacing, Focus Ring, and Approval Safety

* **Deferred Frame-0 boot:** Launch directly into `ThreadFirst` with `drawer_open = false`. Defer sidecar font hashing, `shell.sync_daemon()`, `workspace.rescan()`, and config import onto `cx.background_executor()` after Frame 0 so Frame-0 paints in `< 100 ms` and interactive state attaches in `< 150 ms`.
* **Persistent IPC and single terminal owner:** Replace per-poll synchronous UDS reconnects in `UiDaemonBridge::poll()` with one persistent-socket background IPC worker. Remove duplicate `session_output` and `session_scrollbacks` buffers so `alacritty_terminal` is the sole terminal owner. Coalesce PTY and background updates per vsync into dirty-row patches (`< 8 ms` input-to-frame).
* **Lazy drawer hydration and PSS cap:** Store each of the 7 drawer tools behind `Option<Entity<ToolState>>`. Paint the drawer skeleton or cached snapshot in `< 16 ms`, hydrate RPC data asynchronously, retain 1–2 live tool controllers in an LRU, and evict closed-drawer caches above `160 MiB` PSS (`<= 180 MiB` idle ceiling).
* **Focus arbitration and shortcuts:** `FocusRegionRing` cycles `ThreadRail`, `ThreadCanvas`/Composer, `ToolDrawer`, and `SafetyCapsule`/Modals. On macOS, workbench actions use `Cmd+*` while `Ctrl+*` passes raw to focused `terminal` panes; on Linux/Windows, workbench actions require `Ctrl+Shift+*` when `terminal` holds focus. `Esc` closes overlays in LIFO order except sealed `SafetyCapsule`, and `AccessKit` announces drawer toggles, tool switches, and task failures.
* **Approval safety contract:** Mirror the non-stealing Titlebar Approval Beacon with an inline blocked-thread banner (visible in macOS fullscreen and Linux tiling WMs). Toggle the sealed `SafetyCapsule` with `Cmd+Shift+A` (macOS) or `Ctrl+Shift+A` (Linux/Windows/Web) and a touch badge/sheet on Mobile. Bind every approval card to `(request_id, thread_id, action_digest)`, keep `Esc` blocked, enforce a `>= 500 ms` dwell guard on `Non-Reversible` actions, and forbid cross-thread "Approve All".

### 4. Bounded Pure-Rust `browser` and `media` Architecture

* **`browser` tool:** Default `browser_url` to empty or the leased worktree `PreviewProxy` URL (`<branch>-<hash>.localhost` with `X-Srx-Preview-Token`). Reject `https://example.com` and wildcard `127.0.0.1:*` under `AirgapLocal` and `INV-GUI-07`. Render structured `@eN` accessibility trees, console logs, and network status in-process, with an explicit blocked-origin banner and one-click "Open in System Browser" escape hatch. Escalate full DOM rendering or screenshots lazily to out-of-process `srx-webview` or `srx-computer` (`0 MiB` idle PSS; zero Chromium/WebKit linkage in `srx-ui`).
* **`media` tool:** Update `classify_extension` (`crates/srx-ui/src/workspace.rs`) so `.svg`, audio, and video classify separately from `Code`. In-process `srx-ui` decodes only allowlisted raster PNG/JPEG/WebP bounded to `<= 2048×2048` and `<= 16 MiB` decoded RGBA with metadata stripped (`DropPasteGuard::sanitize_image`). For SVG, PDF, audio, and video, show read-only container/header metadata in-process and never link `MPL-2.0`/`LGPL`/`GPL` codecs (`resvg`, `usvg`, `symphonia`, `ffmpeg`). Delegate visual PDF or rich previews lazily to out-of-process workers, and offer an "Open Externally" handoff for unsupported formats.

### 5. Route-Split `srx-web` Contract and Zero-Tracked-JS Guarantee

* **Default `0 B` JS SSR routes:** Serve `/`, `/threads/*`, `/settings`, and `/tv` with `0 B` JS, `script-src 'none'`, zero inline `style` attributes, and pure CSS `:has()` rail/drawer/filter toggles. Fix `render_editor_island_page` to reference `/assets/app.css` and replace dead `/diff` and `/plan` links with live routes.
* **SSR session authentication (amended `INV-SURF-06`):** Carry authenticated state across `0 B` JS GET navigations using a server-only ephemeral `__Host-srx_sid` cookie (`HttpOnly; Secure; SameSite=Strict`, omitted `Max-Age`, stored in an in-memory server map with zero disk writes, guarded by `Origin` and `Fetch-Metadata` CSRF checks). `document.cookie`, `localStorage`, `sessionStorage`, and `IndexedDB` remain strictly banned.
* **Opt-in `/island/*` routes:** Serve live `terminal`, `file` (editor), and `review` (diff) panes on `/island/{terminal,editor,diff}` using a Rust-emitted, SHA-256 SRI-pinned boot loader (`<= 8 KiB` gzip, `0` tracked `.js` files in git to satisfy `crates/srx-site/src/verify.rs:88-93`) and `srx-web.wasm` (`<= 2.0 MiB` gzip). Extend `wasm_abi.rs` beyond `WebEditorIsland` to cover `Terminal` and `Diff` while keeping `#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]` and `#![cfg_attr(target_arch = "wasm32", deny(unsafe_code))]` with zero `unsafe {}` blocks. Fall back to SSR with an explicit notice when WASM is unavailable.
* **`srx-site`:** Update `/surfaces/`, `/workflows/`, `/t3code/`, and `/docs/` to document the canonical 7-tool shell at `0 B` JS with `0` broken links.

### 6. Adaptive Mobile Architecture Over Frozen 8-Symbol `srx_mobile.h`

* **ABI and wire stability:** Keep `srx_mobile.h` frozen at 8 C symbols (`SRX_MOBILE_ABI_VERSION = 1`), with a CI byte-equality check across both header copies. Wire `companion.rs` state structs (`MobileThreadHubState`, `MobileDiffTriageState`, `MobileScheduleCard`, `MobileSubagentCard`, `MobileBrowserGuard`) into `ffi.rs` (`MobileSession`) and append new variants strictly at the tail of `MobileRequest`, `MobileResponse`, and `MobileEvent`, gated by `NegotiateVersion`. Generate Swift and Kotlin codecs from Rust via `cargo xtask` to prevent drift.
* **Isolated frame mailbox:** Keep `MobileSession.events` strictly for control, approval, chat, and terminal events. Store Phone `browser` preview frames in a separate **1-slot latest-frame-wins mailbox** (`<= 128 KiB` compressed WebP/PNG, `<= 2 fps` dirty-only, hash-deduped, `<= 256 KiB/s` egress cap, cleared on `SuspendNow`) so `Cedar` approvals can never be evicted.
* **Adaptive layout and safe tap-to-act:** Switch layout by viewport breakpoints (`Wide`/`Medium` Tablet renders split Thread Hub plus 7-tool drawer; `Compact` Phone renders bottom-sheet drawer and touch Approval Beacon). Phone `media` uses native SwiftUI/Compose read-only rendering. Phone `browser` tap-to-act sends `(frame_seq, @eN, expected_role_hash)` CAS, failing closed on frame drift and requiring `Cedar` plus `BiometricAssertion` for state-mutating or tainted actions.

### 7. Persistence (`workbench-layout.v2.json`), Unified Settings, Budgets, and Telemetry

* **Additive layout file:** Leave `ui-state.v1.json` and `workbench-layout.v1.json` untouched on disk for lossless rollback. Write `workbench-layout.v2.json` (`schema_ver = 2`, `0o600`, `O_NOFOLLOW`, `.bak` rotation) storing `rail_open`, `rail_width_px`, `drawer_open`, `drawer_tool`, `pinned_tool`, `drawer_width_px`, `active_thread_id`, and `workspace_mode`. On first boot without `v2`, migrate `v1` read-only (`"diff"` -> `"review"`, `"agents"`/`"tasks"` -> `"tasks"`, `"approvals"` -> `drawer_open = false`).
* **Unified Settings and Trust boundary:** Merge the 3 Settings enums into one `WorkspaceSettingsModel` schema (including all 10 T3 Code keys), strictly separating `UserGlobal Security & Pairing` (locked against repo overrides) from `Workspace Overrides (Tightening-Only)` with resolved `ConfigLayer` badges. Normalize residual `.runecap` labels to `.srxcap`.
* **Hierarchical `tasks` budgets and `SrxCapRing` telemetry:** Enforce `max_tokens_per_run`, `max_concurrent_subagents`, `max_daily_spend_usd`, and `max_wall_clock_secs` inside `srxd`, with `<= 1 Hz` coalesced badge counts when `tasks` is closed. Emit `boot.ttfp_ms`, `frame_p95_us`, `drawer.open_us`, `drawer.switch_us`, `memory.pss_kib`, `layout_migration_outcome`, worker restart/error counters, and scrubbed correlation IDs (`thread_id`, `turn_id`, `rpc_id`) into `SrxCapRing` (`.srxcap`).

--------------------------------------------------------------------------------

## Alternatives Considered

### Alternative A: Polish the Existing 36 Tabs and 3 Settings Enums in Place

* **Pros**: Lowest initial diff; avoids migrating legacy `DesktopTab`, `InspectorTab`, `AuxPaneTab`, and `BottomDrawerTab` tests.
* **Cons**: Retains six-way state ownership, contradictory Settings search (`gpui/palette.rs:212` querying the 3-variant enum), duplicate terminal buffers, and cluttered launch chrome.
* **Reason for Rejection**: Rejected by author: patching 36 overlapping tabs cannot deliver a minimal thread-first launch or prevent cross-surface drift across Desktop, Web, and Mobile.

### Alternative B: Cut the `v0.1.0` Right Drawer to 3 Tools (`review`, `file`, `terminal`)

* **Pros**: Smaller `v0.1.0` surface; defers `browser`, rich `media`, `wasm32` Web islands, and Tablet multi-pane parity to `v0.2.0`/`v0.3.0`.
* **Cons**: Leaves `browser`, `media`, `plugins`, and `tasks` outside the unified drawer model, forcing a second navigation redesign later and omitting T3 Code/Antigravity multi-tool parity on Tablet and Desktop.
* **Reason for Rejection**: Rejected by author: the bounded 7-tool drawer with lazy out-of-process `srx-webview` and `srx-computer` escalation delivers full tool parity while keeping `srx-ui` idle PSS `<= 180 MiB`.

### Alternative C: Ship `srx-web` as a JS/React SPA or Full-App `wasm32` Canvas

* **Pros**: Single interactive client paradigm for Terminal, Editor, Diff, and Browser panes.
* **Cons**: Violates `0 B` JS default SSR, triggers `crates/srx-site/src/verify.rs:88-93` (zero tracked `.js` files), weakens `INV-SURF-06`, and increases cold-load weight and accessibility risk.
* **Reason for Rejection**: Rejected by author: route-split CSP (`script-src 'none'` on SSR plus opt-in Rust-emitted SRI `/island/*` for live panes) preserves default `0 B` JS guarantees without sacrificing live Terminal, Editor, or Diff interactivity.

### Alternative D: Link WebKit/Chromium or `MPL-2.0`/`LGPL`/`GPL` Codecs Into `srx-ui`

* **Pros**: Full in-process CSS/JS rendering, SVG rasterization, and audio/video playback without worker IPC.
* **Cons**: Violates `AGENTS.md` license allowlist (`resvg`/`usvg` and `symphonia` are `MPL-2.0`; `ffmpeg` is `LGPL`/`GPL`), breaches `INV-GUI-05` (`0` WebView symbols in `srx-ui`), and blows past `<= 180 MiB` idle PSS.
* **Reason for Rejection**: Rejected by author: bounded pure-Rust in-process previewers plus lazy out-of-process `srx-webview`/`srx-computer` workers enforce `0 MiB` idle cost and clean `cargo-deny` audits.

### Alternative E: Mutate `workbench-layout.v1.json` or `ui-state.v1.json` In Place

* **Pros**: Avoids introducing `workbench-layout.v2.json` and a one-way migration path.
* **Cons**: Both `v1` files enforce `#[serde(deny_unknown_fields)]` and `schema_ver == 1`, so any added or renamed field triggers `.bak` rotation and resets user layouts on upgrade or rollback.
* **Reason for Rejection**: Rejected by author: additive `workbench-layout.v2.json` with read-only `v1` fallback preserves lossless rollback.

### Alternative F: Stream Preview Screenshots Through `MobileSession.events` with Raw `(x, y)` Taps

* **Pros**: Reuses the existing `VecDeque<MobileEvent>` queue without adding a separate mailbox or element-ref CAS check.
* **Cons**: `pop_front()` at `MAX_PENDING_EVENTS = 1_024` silently evicts `Cedar` approvals during image bursts; raw `(x, y)` taps create TOCTOU clickjacking risk (`INV-SURF-09`) on lagged frames; unbounded frame rates saturate `srx-relay` bandwidth.
* **Reason for Rejection**: Rejected by author: isolating frames in a 1-slot `<= 128 KiB`, `<= 2 fps` mailbox and binding taps to `(frame_seq, @eN, expected_role_hash)` CAS removes approval eviction and clickjacking risks.

### Alternative G: Use Loopback/mTLS Only or POST-Only Tokens for `srx-web` SSR Auth

* **Pros**: Avoids setting any HTTP cookie (`INV-SURF-06` unchanged).
* **Cons**: Loopback/mTLS complicates browser onboarding on LAN/relay devices; POST-only hidden tokens break standard GET navigation, bookmarks, and back/forward refreshes.
* **Reason for Rejection**: Rejected by author: a server-only ephemeral `__Host-srx_sid` cookie (`HttpOnly; Secure; SameSite=Strict`, memory-only, CSRF-checked) preserves `document.cookie` and browser-storage bans while supporting standard GET navigation.

### Alternative H: Keep `Alt+A` or Remove Dedicated Approval Shortcut

* **Pros**: Zero shortcut remapping or keyboard-map changes.
* **Cons**: `Alt+A` inserts `å` on macOS and fails on touch devices; omitting a dedicated chord slows urgent approval triage during keyboard-first sessions.
* **Reason for Rejection**: Rejected by author: `Cmd+Shift+A` (macOS) / `Ctrl+Shift+A` (Linux, Windows, Web) paired with an inline blocked-thread banner and Mobile touch badge/sheet avoids OS conflicts and fullscreen blindness.

--------------------------------------------------------------------------------

## Non-Functional Requirements

### Security & Privacy

* **Fail-closed defaults:** `AirgapLocal` egress, `127.0.0.1:3773` loopback bind, `t3_untrusted_hooks_blocked = true`, and `require_approval_for_new_devices = true` remain default. Untrusted repository configs can only tighten security settings and cannot mutate `UserGlobal` security or pairing controls (`INV-SURF-02`).
* **Approval integrity:** Every `SafetyCapsule` card binds to `(request_id, thread_id, action_digest)`, blocks `Esc` dismissal, enforces `>= 500 ms` dwell on `Non-Reversible` actions, and forbids cross-thread "Approve All".
* **Web isolation (`INV-SURF-06`):** Default SSR routes ship `script-src 'none'`, zero inline `style`, zero tracked `.js` files in git (`crates/srx-site/src/verify.rs:88-93`), and zero browser storage. Server-only ephemeral `__Host-srx_sid` cookies remain memory-only and CSRF-checked (`Origin` plus `Fetch-Metadata`).
* **TV read-only boundary (`INV-SURF-10`):** `--kiosk-tv` and `?mode=tv` stay isolated on `TvWallboardView` with zero `<form>` elements, zero session tokens, zero secrets, and zero mutating drawer actions.
* **Clean-room & unsafe-code boundary:** Sole `Apache-2.0` core (`ADR-0019`), zero `MPL-2.0`/`LGPL`/`GPL` decoders, `#![forbid(unsafe_code)]` on native Track A crates (`deny(unsafe_code)` with zero `unsafe {}` blocks solely on `wasm32` `wasm_abi.rs` exports and the isolated `srx-mobile` C-ABI shim).

### Performance & Latency

* **Desktop (`srx-ui`):** `< 100 ms` Frame-0 paint (`< 150 ms` interactive with deferred daemon attach), `< 8 ms` input-to-frame (single `alacritty_terminal` owner, per-vsync dirty-row coalescing, 5 region entities), `< 16 ms` drawer open/switch (skeleton-first, 1–2 tool LRU), and `<= 180 MiB` idle PSS (eviction triggered above `160 MiB`).
* **Web (`srx-web`):** `0 B` JS on default SSR routes; Rust-emitted SRI boot loader `<= 8 KiB` gzip and `srx-web.wasm` `<= 2.0 MiB` gzip on opt-in `/island/*`.
* **Mobile (`srx-mobile`):** Frozen 8-symbol `srx_mobile.h` C-ABI; 1-slot preview mailbox `<= 128 KiB`, `<= 2 fps` dirty-only, `<= 256 KiB/s` egress cap; transient buffers cleared on `LifecyclePhase::SuspendNow`.
* **Background tasks (`srxd`):** Hierarchical limits (`max_tokens_per_run`, `max_concurrent_subagents`, `max_daily_spend_usd`, `max_wall_clock_secs`), `<= 1 Hz` coalesced badge updates when `tasks` is closed.

### Rollout, Backward Compatibility & Rollback

* **Version anchor:** Repository `VERSION` stays at `0.0.1` until a usable multi-surface build passes the `cargo xtask` readiness gate for `0.1.0-alpha.N` and `0.1.0`.
* **Lossless layout rollback:** `ui-state.v1.json` and `workbench-layout.v1.json` remain untouched on disk. Rolling back reverts cleanly to `v1` without data loss.
* **Append-only mobile wire:** New `postcard` enum variants append strictly at the tail behind `NegotiateVersion` capability flags, preserving compatibility with older Swift and Kotlin clients.
* **Strangler cutover:** Delete the 36 legacy tab variants and duplicate Settings enums only after all replacement flows pass unit, `gpui-headless`, SSR, and mobile C-ABI checks.

### Additional Resources

* [Minimal Resting Shell Design](./shell.md)
* [OpenCode Surfaces Design](./opencode.md)
* [T3 Code Parity Design](./t3code.md)
* [Workbench Redesign RFC](./workbench.md)
* [Surfaces Specification](../specs/surfaces.md)
* [Feature Freeze](../features/freeze.md)
* [Roadmap](./roadmap.md)
* [T3 Code Dossier](../dossiers/t3code/README.md)

### Future Improvements

* **Real PDF glyph rasterization:** Replace the synthetic wireframe preview in `crates/srx-webview/src/pdf.rs` once an allowlisted pure-Rust PDF renderer passes `cargo-deny` and fuzzing gates.
* **Shared-memory viewport transport:** Move `srx-ui` and `srx-webview` screenshot handoffs to zero-copy platform surfaces (`IOSurface` / `memfd` / `DXGI`) after the `v0.1.0` UDS IPC baseline lands.
* **Full competitor-name purge:** Rename residual internal identifiers (`antigravity.rs`, `opencode_desk.rs`, `zed_*.rs`) in a dedicated API cleanup pass once `v0.1.0` stabilizes.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

All changes stay inside the frozen `44`-crate workspace (`38` `v0.1.0`), keep `VERSION` anchored at `0.0.1`, and execute across five sequential Strangler phases so each phase builds, tests, and rolls back cleanly.

### Target Files to Create/Modify

#### Phase 0 — Governance ADR & Spec Alignment

1. **`../adr/0027-workbench.md` (Create)** & **`../adr/README.md` (Modify)**
   * **Proposed Changes**: Record promotion of `srx-web` (`0 B` JS SSR plus opt-in `/island/*`) and the lazy `srx-webview` IPC seam into the `v0.1.0` GA target, amendment of `INV-SURF-06` for server-only ephemeral `__Host-srx_sid` cookies (keeping `document.cookie` and browser storage banned), and the `VERSION = 0.0.1` anchor rule. Register `ADR-0027` in `adr/README.md`.
2. **`../specs/README.md` (Modify)**, **`../specs/surfaces.md` (Modify)**, & **`./roadmap.md` (Modify)**
   * **Proposed Changes**: Align `srx-web` and lazy `srx-webview` release tags with `ADR-0027`; update `INV-SURF-06`, the `<= 100 ms` Frame-0 / `<= 150 ms` interactive SLA, `Cmd+Shift+A` / `Ctrl+Shift+A` approval chord, and the canonical 7-tool drawer taxonomy.

#### Phase 1 — Canonical `srx-kit` Model, `srx-proto` Correlation, and `srxd` Budgets

3. **`../crates/srx-kit/src/types.rs` (Modify)** & **`../crates/srx-kit/src/workbench.rs` (Modify)**
   * **Proposed Changes**: Add canonical single-word `ToolDrawerTab` (`Browser`, `Review`, `Terminal`, `Media`, `File`, `Plugins`, `Tasks`) with per-tool scoping rules and string slug parsing/fallback. Add `WorkbenchShellState` owning `rail_open`, `rail_width_px`, `drawer_open`, `drawer_tool`, `pinned_tool`, `drawer_width_px`, `active_thread_id`, and `workspace_mode`. Consolidate the 3 competing `SettingsSection` enums into one schema partitioned into `UserGlobal Security & Pairing` versus `Workspace Overrides (Tightening-Only)` with `ConfigLayer` provenance. Deprecate `AuxPaneTab` behind a Strangler mapping helper.
4. **`../crates/srx-kit/src/part.rs` (Modify)** & **`../crates/srx-kit/src/workspace_layout.rs` (Modify)**
   * **Proposed Changes**: Refactor `PartViewHost` from 6 hardcoded regions (`DiffDrawer`, `TerminalDock`) to 5 regions (`TopBar`, `ThreadRail`, `ThreadCanvas`, `ToolDrawer`, `StatusBar`). Keep `WorkspaceMode::ThreadFirst <-> IdeFull` as presets over those 5 regions plus optional 2-pane drawer pinning (`review` + `terminal`).
5. **`../crates/srx-kit/src/overlay.rs` (Modify)** & **`../crates/srx-kit/src/palette.rs` (Modify)**
   * **Proposed Changes**: Add explicit `dismiss(kind)` / `pop_protected()` handling for sealed `SafetyCapsule`, bind approval entries to `(request_id, thread_id, action_digest)`, replace `Alt+A` with `Cmd+Shift+A` (macOS) / `Ctrl+Shift+A` (Linux, Windows, Web), and register quick-open palette actions for all 7 drawer tools plus top-level `Connect / Pair Device`.
6. **`../crates/srx-proto/src/daemon_rpc.rs` (Modify)** & **`../crates/srxd/src/lib.rs` (Modify)**
   * **Proposed Changes**: Add optional scrubbed correlation fields (`thread_id`, `turn_id`, `rpc_id`) and hierarchical `tasks` budget envelopes (`max_tokens_per_run`, `max_concurrent_subagents`, `max_daily_spend_usd`, `max_wall_clock_secs`) with automatic pause and `<= 1 Hz` coalesced badge counts when clients keep `tasks` closed.

#### Phase 2 — Desktop (`srx-ui`) Frame-0 Deferral, 5-Region Entities, and Legacy Cleanup

7. **`../crates/srx-ui/src/state.rs` (Modify)**
   * **Proposed Changes**: Leave `ui-state.v1.json` and `workbench-layout.v1.json` untouched on disk. Add `WorkbenchLayoutV2` persisted to `workbench-layout.v2.json` (`schema_ver = 2`, `0o600`, `O_NOFOLLOW`, `.bak` rotation) with one-way read migration from `v1` (`"diff"` -> `"review"`, `"agents"`/`"tasks"` -> `"tasks"`, `"approvals"` -> `drawer_open = false`). Extend `SrxCapRing` with structured events: `boot.ttfp_ms`, `frame_p95_us`, `drawer.open_us`, `drawer.switch_us`, `memory.pss_kib`, `layout_migration_outcome`, and worker restart/error counters.
8. **`../crates/srx-ui/src/daemon.rs` (Modify)**
   * **Proposed Changes**: Replace per-poll synchronous UDS reconnects in `UiDaemonBridge::poll()` with one persistent-socket background IPC worker on `cx.background_executor()`, plus `<= 1 Hz` badge subscriptions for closed `tasks` and lazy out-of-process RPC clients for `srx-webview` and `srx-computer`.
9. **`../crates/srx-ui/src/workspace.rs` (Modify)** & **`../crates/srx-ui/src/security.rs` (Modify)**
   * **Proposed Changes**: Fix `classify_extension` so `.svg`, audio (`.mp3`, `.wav`, `.ogg`, `.flac`), and video (`.mp4`, `.webm`, `.mov`) classify separately from `FilePreviewKind::Code`. Enforce `<= 2048×2048` and `<= 16 MiB` decoded RGBA caps with metadata stripping for allowlisted raster PNG/JPEG/WebP; return read-only container metadata only for SVG/PDF/audio/video. Keep zero `MPL-2.0`/`LGPL`/`GPL` codec dependencies in `srx-ui`.
10. **`../crates/srx-ui/src/antigravity.rs` (Modify)** & **`../crates/srx-ui/src/opencode_desk.rs` (Modify)**
    * **Proposed Changes**: Change default `browser_url` from `"https://example.com"` to empty (or leased `PreviewProxy` `<branch>-<hash>.localhost`). Default `aux_pane_open` to `false`. Route Settings search against the unified `WorkspaceSettingsModel` schema (including all 10 T3 Code keys). Replace residual `.runecap` strings with `.srxcap`.
11. **`../crates/srx-ui/src/gpui_app.rs` (Modify)**
    * **Proposed Changes**: Boot directly into `WorkspaceMode::ThreadFirst` with `drawer_open = false`. Defer sidecar font hashing, `shell.sync_daemon()`, `workspace.rescan()`, and config import onto `cx.background_executor()` past Frame 0. Split monolithic root redraws into 5 child region entities (`TopBar`, `ThreadRail`, `ThreadCanvas`, `ToolDrawer`, `StatusBar`). Store the 7 drawer tools behind lazy `Option<Entity<ToolState>>` with a 1–2 tool LRU and eviction above `160 MiB` PSS. Remove duplicate `session_output` and `session_scrollbacks` buffers so `alacritty_terminal` is the sole terminal owner. Enforce `FocusRegionRing` (`Cmd+*` vs raw terminal `Ctrl+*`) and centralized `kiosk_tv` read-only mutation guard. Delete the 36 legacy tab variants and duplicate Settings enums once Phase 2 tests migrate.
12. **`../crates/srx-ui/src/gpui/rail.rs` (Modify)**, **`../crates/srx-ui/src/gpui/thread.rs` (Modify)**, **`../crates/srx-ui/src/gpui/chrome.rs` (Modify)**, **`../crates/srx-ui/src/gpui/capsule.rs` (Modify)**, **`../crates/srx-ui/src/gpui/inspector.rs` (Modify)**, **`../crates/srx-ui/src/gpui/code.rs` (Modify)**, **`../crates/srx-ui/src/gpui/palette.rs` (Modify)**, **`../crates/srx-ui/src/gpui/plugins.rs` (Modify)**, & **`../crates/srx-ui/src/gpui/tests.rs` (Modify)**
    * **Proposed Changes**: Turn `rail.rs` into the collapsible Thread Hub rail (repositories, worktrees, branches, active threads, provider badges, task dots, pending device counts). Wire inline `ThreadCard` chips in `thread.rs` to promote the matching drawer tool plus an inline blocked-thread approval banner. Render the non-stealing Titlebar Approval Beacon (`Cmd+Shift+A` / `Ctrl+Shift+A`) in `chrome.rs` and enforce `(request_id, thread_id, action_digest)` binding plus `>= 500 ms` `Non-Reversible` dwell in `capsule.rs`. Unify `inspector.rs` / `code.rs` / `plugins.rs` as the 7 lazy drawer tool views (`browser`, `review`, `terminal`, `media`, `file`, `plugins`, `tasks`). Update `palette.rs` for the unified searchable Settings modal and top-level Connect/Pair entry point. Migrate `gpui/tests.rs` and add unit tests for `v1 -> v2` layout migration, Frame-0 deferral, `classify_extension`, approval binding, and `kiosk_tv` mutation blocking.

#### Phase 3 — Route-Split `srx-web` (`0 B` JS SSR + Opt-In `/island/*`)

13. **`../crates/srx-web/src/csp.rs` (Modify)** & **`../crates/srx-web/src/security.rs` (Modify)**
    * **Proposed Changes**: Split CSP by route: `script-src 'none'` on default SSR routes (`/`, `/threads/*`, `/settings`, `/tv`); `script-src 'self' 'wasm-unsafe-eval'` plus SHA-256 SRI strictly on `/island/*`. Add `media-src 'self' blob:` only where bounded media assets are served. Implement memory-only ephemeral `__Host-srx_sid` (`HttpOnly; Secure; SameSite=Strict`, omitted `Max-Age`, zero disk write) with `Origin` and `Fetch-Metadata` CSRF checks.
14. **`../crates/srx-web/src/ui.rs` (Modify)** & **`../crates/srx-web/src/server.rs` (Modify)**
    * **Proposed Changes**: Align default SSR layout with the canonical 3-zone shell (`ThreadRail`, `ThreadCanvas`, closed CSS `:has()` 7-tool drawer) using `/assets/app.css`, inline blocked-thread approval banner, unified Settings form, and top-level Pairing action. Fix broken `/app.css` and dead `/diff` and `/plan` links in `render_editor_island_page`. Serve the Rust-emitted SRI boot loader (`<= 8 KiB` gzip, `0` tracked `.js` files in git) and `srx-web.wasm` (`<= 2.0 MiB` gzip) on `/island/{terminal,editor,diff}` with explicit SSR fallback notice when WASM is unavailable. Keep `?mode=tv` strictly read-only (`0` `<form>`, `0` `<script>`, `TvSanitizedView`).
15. **`../crates/srx-web/src/wasm_abi.rs` (Modify)** & **`../crates/srx-web/src/wasm_client.rs` (Modify)**
    * **Proposed Changes**: Extend `wasm_abi.rs` beyond `WebEditorIsland` to cover `Terminal` and `Diff` views while retaining `#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]` and `#![cfg_attr(target_arch = "wasm32", deny(unsafe_code))]` with zero `unsafe {}` blocks. Add `wasm32` `Terminal`/`Diff` byte-budget and `validate_bundle_hygiene` checks.
16. **`../crates/srx-web/tests/t3code_parity.rs` (Modify)**
    * **Proposed Changes**: Assert `script-src 'none'` and `!html.contains("<script")` on default SSR routes, `__Host-srx_sid` attributes (`HttpOnly; Secure; SameSite=Strict`), working `/assets/app.css`, `/diff`, `/plan` routes, Observer `403` RBAC on all 7 drawer mutations, and `0`-form TV kiosk isolation.

#### Phase 4 — Mobile (`srx-mobile`, `app/apple`, `app/android`) Over Frozen 8-Symbol C-ABI

17. **`../crates/srx-mobile/src/types.rs` (Modify)**, **`../crates/srx-mobile/src/ffi.rs` (Modify)**, & **`../crates/srx-mobile/src/companion.rs` (Modify)**
    * **Proposed Changes**: Keep `srx_mobile.h` and `app/apple/Sources/CSrxMobile/include/srx_mobile.h` byte-identical at 8 symbols (`SRX_MOBILE_ABI_VERSION = 1`). Append new `postcard` variants strictly at the tail of `MobileRequest`, `MobileResponse`, and `MobileEvent` gated by `NegotiateVersion`, wiring `MobileThreadHubState`, `MobileDiffTriageState`, `MobileScheduleCard`, `MobileSubagentCard`, and `MobileBrowserGuard` into `MobileSession`. Add a separate 1-slot latest-frame-wins preview mailbox (`<= 128 KiB`, `<= 2 fps` dirty-only, hash-deduped, `<= 256 KiB/s` egress cap, cleared on `SuspendNow`) decoupled from `MobileSession.events`. Enforce `(frame_seq, @eN, expected_role_hash)` CAS on remote `browser` tap-to-act.
18. **`../crates/srx-xtask/src/validate.rs` (Modify)** (or dedicated generator module in `crates/srx-xtask`)
    * **Proposed Changes**: Emit deterministic Swift and Kotlin wire codecs from `srx-mobile` types to prevent 3-language `postcard` drift, and add a CI check asserting byte equality of both `srx_mobile.h` copies and the 8-symbol export table.
19. **`../app/apple/Sources/SrxMobileKit/Models.swift` (Modify)**, **`../app/apple/Sources/SrxMobileKit/Gateway.swift` (Modify)**, **`../app/apple/Sources/SrxMobileKit/Store.swift` (Modify)**, & **`../app/apple/Sources/SrxMobileUI/Screens.swift` (Modify)**
    * **Proposed Changes**: Bind generated codecs, implement `Wide`/`Medium` Tablet split (Thread Hub plus 7-tool drawer) and `Compact` Phone bottom sheet, render Phone `media` natively read-only, render Phone `browser` from the 1-slot mailbox with `(frame_seq, @eN, expected_role_hash)` tap-to-act, and surface the touch Approval Beacon and inline blocked-thread banner with source thread, branch, and action digest.
20. **`../app/android/app/src/main/kotlin/dev/sharbh/app/net/Models.kt` (Modify)**, **`../app/android/app/src/main/kotlin/dev/sharbh/app/net/GatewayClient.kt` (Modify)**, **`../app/android/app/src/main/kotlin/dev/sharbh/app/ui/SharbhApp.kt` (Modify)**, & **`../app/android/app/src/test/kotlin/dev/sharbh/app/GatewayAndThemeTest.kt` (Modify)**
    * **Proposed Changes**: Mirror Apple parity for Tablet 7-tool split, Phone bottom sheet, native read-only Phone `media`, 1-slot `browser` CAS tap-to-act, touch Approval Beacon, and unified Settings/Pairing sheet; extend unit tests for append-only codecs and CAS mismatch rejection.

#### Phase 5 — Website (`srx-site`), Journeys, and Documentation Sync

21. **`../crates/srx-site/src/routes.rs` (Modify)** & **`../crates/srx-site/tests/integration.rs` (Modify)**
    * **Proposed Changes**: Update `/surfaces/`, `/workflows/`, `/t3code/`, `/migrate/t3code/`, and `/docs/` to describe the canonical 7-tool shell, route-split Web contract, and `VERSION = 0.0.1` anchor while keeping `0 B` JS, `0` tracked `.js` files, and `0` broken links.
22. **`../journeys/README.md` (Modify)** & **`./t3code.md` (Modify)**
    * **Proposed Changes**: Sync journey documentation and T3 Code parity notes to the 7-tool shell and `ADR-0027`, maintaining ASD-STE100 Issue 9 prose.

### Verification Plan

* **Build & Static Analysis**:
  * `rustfmt --edition 2024` on touched Rust files.
  * `CARGO_INCREMENTAL=0 cargo clippy -p srx-kit -p srx-proto -p srx-web -p srx-mobile -p srx-tui -p srxd --all-targets -- -D warnings`
  * `CARGO_INCREMENTAL=0 cargo clippy -p srx-ui --features gpui-native --lib -- -D warnings`
  * `CARGO_INCREMENTAL=0 cargo clippy --manifest-path crates/srx-site/Cargo.toml --all-targets -- -D warnings`
  * `cargo deny check --features srx-ui/gpui-native` (verifies zero `MPL-2.0`/`LGPL`/`GPL` decoders and zero Chromium/WebKit linkage).
* **Unit & Contract Tests**:
  * `srx-kit`: `ToolDrawerTab` slug round-trip, `PartViewHost` 5-region invariants, `OverlayDispatcher` sealed approval handling, `Settings` `UserGlobal` lock tests.
  * `srx-ui`: `workbench-layout.v1.json -> v2` lossless migration and `.bak` preservation, Frame-0 boot deferral assertions, `classify_extension` (`.svg`/audio/video != `Code`), raster bounds (`<= 2048×2048`, `<= 16 MiB` RGBA), `PreviewUrlGuard` rejections, approval `(request_id, thread_id, action_digest)` + `>= 500 ms` dwell, and `kiosk_tv` read-only enforcement.
  * `srx-web`: `script-src 'none'` on SSR routes, zero inline `style`, `__Host-srx_sid` cookie flags and CSRF rejection, `/island/*` Rust-emitted SRI loader (`<= 8 KiB` gzip) and `srx-web.wasm` (`<= 2.0 MiB` gzip) with `validate_bundle_hygiene`, and live `t3code_parity` E2E tests.
  * `srx-mobile`: 8-symbol `srx_mobile.h` byte-equality + export-table check, append-only `postcard` round-trip, 1-slot preview mailbox flood test confirming zero `Cedar` approval eviction, `SuspendNow` buffer wipe, and `(frame_seq, @eN, expected_role_hash)` CAS rejection.
  * `swift build --package-path app/apple --target SrxMobileKit` (and CI Android Gradle unit tests for `GatewayAndThemeTest.kt`).
* **Performance & Memory Gates (Automated `SrxCapRing` / `gpui-headless`)**:
  * Cold launch: Frame-0 paint `< 100 ms`, interactive `< 150 ms` (`boot.ttfp_ms`).
  * Input-to-frame p95 `< 8 ms` (`frame_p95_us`) under simulated PTY + background-task bursts.
  * Drawer open/switch p95 `< 16 ms` (`drawer.open_us`, `drawer.switch_us`).
  * Idle Desktop PSS `<= 180 MiB` (`memory.pss_kib`) after opening and closing `media`, `browser`, `terminal`, and `file`.
* **Repo & Site Gates**:
  * `cargo xtask docs check`, `cargo xtask research check`, `cargo xtask journeys verify`, `cargo xtask validate` (`srx-site` verifies `0` tracked `.js` files, `0 B` JS on doc routes, and `0` broken links).

## Research Evidence Base

Sharbh evaluates multi-agent thread workflows and repository patch correctness against public software-engineering benchmarks, including [SWE-bench](https://arxiv.org/abs/2310.06770) and [SWE-bench Goes Live!](https://arxiv.org/abs/2505.23419).

--------------------------------------------------------------------------------

*Drafted with EGM*
