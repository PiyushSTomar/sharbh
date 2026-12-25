# Sharbh v0.1.0 Minimal 2-Zone Shell and Unified Internal Tools

* **Author:** Sarvex ☠ Jatasra (`@sarvex`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-25
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Workbench Design](./workbench.md) | [Sublime Parity](./sublime.md) | [Morph Design](./morph.md) | [Surfaces Spec](../specs/surfaces.md) | [Kernel Spec](../specs/kernel.md) | [Protocol Spec](../specs/proto.md) | [Feature Freeze](../features/freeze.md) | [Release Roadmap](./roadmap.md) | [UI ADR](../adr/0001-ui.md) | [VT ADR](../adr/0005-vt.md) | [License ADR](../adr/0019-licensing.md)

---

## Overview

This document specifies one minimal resting shell and one unified internal-tool contract for Sharbh `v0.1.0`. The repository version stays at `0.0.1` until release readiness passes.

All changes stay inside the frozen `38` `v0.1.0` runtime crates (`44` runtime crates total through `v0.4.0`). This design refines the default `WorkspaceMode::ThreadFirst` preset over the 6 `PartRegion` entities in [workbench.md](./workbench.md) and composes [sublime.md](./sublime.md) without creating a third desktop shell.

At rest, the content viewport shows two calm zones: a left Thread and Worktree sidebar beside a centered peer stage. The stage opens on the conversation Thread by default, or on the Sublime-parity Editor when launched via `srx edit <file>`. One slim Zone-0-safe `TopBar` holds native window clearance, the non-stealing `Alt+A` Approval Beacon, a `[Thread | Editor]` toggle, and a `Tools / Cmd+K` pill with live ambient badges.

Seven internal tools (`Browser`, `Review`, `Terminal`, `Media`, `Open File`, `Plugins`, and `Background Tasks`) open on demand through one `srx-kit` tool contract across Desktop (`srx-ui`), Web (`srx-web`), Mobile (`srx-mobile` + iOS SwiftUI + Android Compose), SSH TUI (`srx-tui`), and read-only TV (`--kiosk-tv`). Heavy engines stay lazy out-of-process until first use so Sharbh meets `< 100 ms` cold start, `< 16 ms` tool-switch paint, `<= 180 MiB` idle PSS, and `0 Hz` dormant ticks.

---

## The Problem

1. **Shell chrome sprawl:** `crates/srx-kit` and `crates/srx-ui` carry 9 overlapping tab and panel enums (`DesktopTab` with 15 tabs, `InspectorTab` with 8 tabs, `BottomDrawerTab` with 6 tabs, `AuxPaneTab`, `PaneKind`, `EditorGrid`, `BottomPanelTab`, `SecondarySideBarState`, `WorkspaceSplitState`, and `DockPanelKind`) plus 4 rival state trees (`Antigravity`, `OpenCode`, `Zed`, and `IdeWorkbench`). Users see persistent tab strips instead of a minimal resting canvas.
2. **Startup work and idle power leaks:** `SharbhDesktopView::with_workspace` synchronously runs `sync_daemon()`, `zed_delta.load_workspace_zed_configs()`, and `workspace.rescan()` before Frame 0. `bootstrap_interactive_window()` eagerly opens a file and spawns a PTY with `terminal_drawer_open = true`. `active_pacing_tier()` keeps `15–20 Hz` polling active whenever sessions exist, which breaks `< 100 ms` cold start, `<= 180 MiB` idle PSS, and `0 Hz` dormant ticks.
3. **Fragmented internal tools:** `Browser` has 3 disconnected desktop states and zero live `srx-webview` UDS wiring. `Media` prints text stubs on Desktop and lacks routes on Web, Mobile, and TUI. `Background Tasks` splits across 5 panels (`Schedules`, `Tasks`, `Processes`, `Agents`, and `Subagents`). `Open File` and Sublime workflows are absent from iOS SwiftUI and Android Compose and minimal on `srx-web`.
4. **Cross-surface and schema hazards:** `srx-kit` gates `overlay`, `palette`, `part`, and `workbench` behind `feature = "editor"`, which blocks `srx-mobile` (`default-features = false`). Both `ui-state.v1.json` and `workbench-layout.v1.json` enforce `#[serde(deny_unknown_fields)]`, so in-place schema edits break rollback. [surfaces.md](../specs/surfaces.md) contradicts itself between `v0.1.0` (§1.1) and `v0.2.0` (§1.4, §3.6, §6.1) on `srx-webview`.
5. **Input and focus collisions:** `Cmd+K` collides with `KeymapPreset::Sublime` two-stroke chords (`Primary+K Primary+D`, `Primary+K Primary+B`) and macOS terminal scrollback clear. Scalar `prior_input` loses focus across nested `ToolDrawer -> Cmd+K -> ApprovalCard` transitions.

---

## Goals

* **Minimal 2-zone resting shell:** Show only the left `WorkspaceRail` (Thread and Worktree sidebar), the centered `StageMode::{Thread, Editor, Split}` peer stage, and one slim Zone-0-safe `TopBar` at rest, with `0` persistent shell or tool tab bars and `tool_drawer = Closed` on cold start.
* **Progressive editor buffer strip:** Show `0` editor tabs in `ThreadFirst` when `<= 1` clean buffer is open. Reveal a compact 1-line Sublime buffer strip automatically when `>= 2` buffers, dirty drafts, or `FF-176` multi-select split tabs are active.
* **Unified `srx-kit::tools` contract:** Define `StageMode`, `ToolId`, `ToolMountKind`, `ToolDrawerState`, `ToolCapability`, `FocusRestoreStack`, and `LazyWorkerState` in an unconditional, `wasm32`-clean, zero-`srx-editor` module shared by Desktop, Web, Mobile, TUI, and TV.
* **Three polymorphic drawer engines plus `Cmd+P` `Open File`:** Expose all 7 user-facing verbs in `Cmd+K`. Route `Open File` directly to the centered Editor stage, and render the 6 stateful panels through `Review`, `Terminal`, `Artifact(Browser | Media)`, and `Slots(BackgroundTasks | Plugins)`.
* **Hard speed, memory, and power SLAs:** Achieve `< 100 ms` cold start (deferred post-Frame-0 scan/sync), `< 16 ms` drawer/tool switch paint (cached Snapshot Facade + async worker attach), `<= 180 MiB` multi-process idle PSS (with `60 s` post-close idle reap TTL), and `0 Hz` dormant ticks (`dormant_timer_wakeups_total == 0`).
* **Honest 5-surface parity inside frozen boundaries:** Deliver full native Desktop GPUI, zero-storage SSR + `<= 2.0 MiB` gzip WASM Web (`FF-185`), compact/tablet iOS SwiftUI + Android Compose over the frozen 8-symbol C-ABI (`FF-186`, `<= 64 KiB` drafts), 2-zone `< 30 MiB` RSS SSH TUI, and a unified read-only 2×2 TV wallboard (`INV-SURF-10`).
* **Zero-break persistence, wire, and spec hygiene:** Leave `ui-state.v1.json`, `workbench-layout.v1.json`, `srx-kernel.db`, and `srx_mobile.h` untouched. Persist shell geometry in additive `shell-layout.v2.json`, gate 4 additive `srx-proto` opcodes (`0x00C2..=0x00CF`) behind `CapFlags::SHELL_DRAWER_V1` (`1 << 28`), and reconcile [surfaces.md](../specs/surfaces.md) on `srx-webview` (`v0.1.0` `0F`).

---

## Non-Goals

* **No 39th `v0.1.0` crate:** Keep all new shell and tool models inside the frozen `38` `v0.1.0` runtime crates (`44` total through `v0.4.0`).
* **No in-process OS WebView or A/V codec linkage:** Never link `webkit2gtk`, `wry`, `tao`, `WebView2`, `mupdf`, or audio/video codecs into `srx-ui`.
* **No `v0.2.0`+ scope pull-in:** Keep `srx-design` (`FF-098`), third-party plugin `ui://` iframes (`ADR-0015`), live Marketplace (`FF-173`/`174`), and `wasmtime` AOT (`FF-172`) on their existing post-`v0.1.0` tracks.
* **No relaxation of surface security boundaries:** Forbid browser persistent storage and `COEP`-breaking nested browsers in `srx-web` (`FF-185`), forbid a 9th C-ABI symbol or `srx-editor` linkage in `srx-mobile` (`FF-186`), and forbid all mutations on TV kiosks (`INV-SURF-10`).
* **No removal of `WorkspaceMode::IdeFull` or Sublime split tabs:** Preserve `VER-SURF-26` zero-loss morphing and `FF-176` multi-select split tabs (4 on Desktop, 2 on TUI at `>= 100` cols).
* **No in-place mutation of `v1` schemas:** Never add fields to `ui-state.v1.json` or `workbench-layout.v1.json`.

---

## Open Questions

None. All architectural, packaging, keybinding, and cross-surface boundary questions from the 7-lens Goldfish brainstorm (conversation ideation brief, 2026-12-25) were resolved before drafting.

---

## Critical User Journeys (CUJs)

### CUJ 1: Cold Launch to Calm 2-Zone Shell and Instant Peer Stage Toggle

* **Given:** A user opens Sharbh Desktop (`srx-ui`) on a `100,000`-file repository with `srxd` running and zero CLI file arguments.
* **When:** The process launches and the user presses the 1-chord stage toggle (`Cmd+E` on macOS, `Ctrl+Shift+E` on Linux/Windows) or clicks `[Thread | Editor]`.
* **Then:**
  1. Frame 0 paints in `< 100 ms` with `SystemNative` fonts, showing only the left Thread/Worktree `WorkspaceRail`, the centered `Thread` stage, and the slim `TopBar` (`tool_drawer = Closed`, `0` persistent shell tab bars, `webview_count == 0`).
  2. Daemon sync and workspace indexing run asynchronously after Frame 0 without blocking input.
  3. The stage switches to `Editor` (or `Split`) in `< 16 ms` with an unmistakable focus ring and `<= 180 MiB` idle PSS.

### CUJ 2: Direct `srx edit <file>` Cold Open and Warm Attach Without Hijacking Active Thread

* **Given:** A user invokes `srx edit src/lib.rs` (or Git invokes `srx edit -w COMMIT_EDITMSG` in a linked worktree).
* **When:** Sharbh either cold-starts or receives `CMD_EDITOR_OPEN` while a `Thread` conversation is active.
* **Then:**
  1. On cold launch, Sharbh opens directly in `StageMode::Editor` without running a full repository rescan and honors `Invariant 3c` wait-pipe rules for transient Git files (auto-save, format-on-save, and hot-exit stay off).
  2. On warm attach while `Thread` is active, Sharbh transitions cleanly to `StageMode::Split` so the user edits the file beside the active conversation without losing thread scroll or composer text.
  3. Opening a second file or multi-selecting split tabs reveals the compact 1-line Sublime buffer strip inside the Editor pane; closing back to one clean file hides the strip again.

### CUJ 3: On-Demand 7-Tool Summon, `Open File` Picker, and Ambient Background Alerts

* **Given:** Sharbh sits at rest in the 2-zone shell while a background build task runs and an agent produces a diff.
* **When:** The background build fails, the user checks the `TopBar` badge, opens `Review` and `Terminal` via `Tools / Cmd+K`, and presses `Cmd+P` (`Open File`).
* **Then:**
  1. While the Tool Drawer stays closed, `Background Tasks` and `Review` surface only calm numeric badges on the `TopBar` pill (`0` extra layout panes, `0 Hz` dormant polling when unfocused).
  2. Selecting `Review`, `Terminal`, `Plugins`, or `Background Tasks` paints the single collapsible Tool Drawer in `< 16 ms` without spawning `srx-webview`.
  3. Invoking `Open File` (`Cmd+P`) opens the fuzzy `CompoundGotoQuery` overlay and loads the chosen file into the centered Editor stage rather than the side drawer.

### CUJ 4: Lazy `Browser` and `Media` Launch, Occlusion Safety, Stall Recovery, and Idle Reap

* **Given:** `srx-webview` is `Dormant` (`0 MiB` resident) and an active `Cedar` approval arrives while the user inspects a local preview URL in the `Browser` drawer.
* **When:** The user opens `Browser`, an `ApprovalCard` triggers, and later the user closes the drawer (or the worker stalls for `> 5 s`).
* **Then:**
  1. Opening `Browser` paints a cached Snapshot Facade or skeleton inside `< 16 ms` while `srxd` lazily spawns `srx-webview` off the UI thread under `INV-GUI-07` (`PreviewProxy`, DNS-pinning, `AirgapLocal` deny).
  2. When `ApprovalCard` opens, `OverlayDispatcher::WebViewOcclusion` suspends/hides the native view cleanly so `SafetyCapsuleLock` stays opaque on top without losing scroll position, and `FocusRestoreStack` restores focus after the decision.
  3. If the worker stalls (`5 s` warn / `15 s` hard) or crashes 3 times in `60 s`, the drawer shows a non-blocking banner (`Restart Worker`, `Export .srxcap`) with redacted telemetry; `60 s` after drawer close, `srxd` checkpoints URL/scroll state and reaps the worker back to `<= 180 MiB` idle PSS.

### CUJ 5: `KeymapPreset::Sublime`, `PTY Raw Lock`, and `SafetyCapsuleLock` Input Precedence

* **Given:** A user enables `KeymapPreset::Sublime` in Desktop or SSH TUI, opens `Terminal` inside the Tool Drawer, and has an active `ApprovalCard` or `UndoToast`.
* **When:** The user presses `Primary+K Primary+D` in the Editor, `Ctrl+C` or `Esc` in `Terminal`, and `Esc` while `ApprovalCard` is open.
* **Then:**
  1. Inside the Editor with `KeymapPreset::Sublime`, `Primary+K` enters Sublime's two-stroke chord state (`Primary+K Primary+D` skips next match; `Cmd+Shift+P` or `Primary+K Primary+K` opens the launcher).
  2. Inside `Terminal`, `PTY Raw Lock` passes `Ctrl+C`, `Ctrl+K`, and bare `Esc` straight to the shell; `Shift+Esc` exits PTY focus back to the shell.
  3. Bare `Esc` never dismisses `ApprovalCard` or `UndoToast` (`SafetyCapsuleLock`), and dismissing a nested palette pops `FocusRestoreStack` cleanly back to the prior pane.

### CUJ 6: Native Cross-Surface Parity Across Web, Mobile (iOS/Android), SSH TUI, and TV

* **Given:** One developer switches from Desktop to Web (`srx-web`), iPhone/iPad (`app/apple`), Android (`app/android`), SSH TUI (`srx-tui`), and a TV wallboard (`--kiosk-tv`).
* **When:** The developer opens a file, reviews diffs, checks `Background Tasks` and `Plugins`, and inspects a `Browser` snapshot or `Media` preview on each surface.
* **Then:**
  1. **Web** serves `0 B` JS CSS drawers (`<details>`/`:has()`) for `Review`, `Terminal`, `Plugins`, `Background Tasks`, and daemon-proxied `@eN` `Browser` snapshots alongside the `<= 2.0 MiB` gzip `/editor` `wasm32` island (`0 B` browser storage, session state in `WebServer`).
  2. **Mobile** presents single-column compact bottom sheets (and right slide-over sheets on tablets) with `Editor` (`<= 64 KiB` fail-closed drafts), swipe `Review`, `PredictiveTerminalState`, `Plugins`, `Background Tasks`, `@eN` `Browser`, and `<= 256 KiB` `Media` thumbnails over the frozen 8-symbol `srx_mobile.h` C-ABI.
  3. **SSH TUI** renders a 2-zone layout at `>= 100` cols (`Sidebar 24% | Stage 76%`, right Tool Drawer on demand, `Mini` overlay `< 100` cols, `< 30 MiB` RSS, `Tab` isolated in Editor, text `@eN`/EXIF fallbacks).
  4. **TV** renders a unified read-only 2×2 `NormalizedTileGrid` wallboard (`5%` overscan, OLED pixel-shift, `60 s` stale lock, zero mutations) across Desktop, Web, iOS, and Android.

---

## Technical Plan (Architecture)

### 1. System Topology and Control Flow

One unconditional `srx-kit::tools` contract coordinates shell mode, tool mounting, focus restoration, and worker state across all five surfaces. `srxd` owns privileged execution, policy checks, and lazy worker supervision.

```mermaid
flowchart LR
  subgraph Surfaces["Five Native Surfaces"]
    UI["Desktop (srx-ui GPUI)"]
    Web["Web (srx-web SSR + WASM)"]
    Mob["Mobile (srx-mobile + iOS/Android)"]
    Tui["SSH TUI (srx-tui)"]
    Tv["TV (--kiosk-tv read-only)"]
  end

  Kit["srx-kit::tools (unconditional, wasm32-clean, zero srx-editor)"]
  Daemon["srxd (Policy, Audit, Wait Pipe, Worker Supervisor)"]
  WV["srx-webview (lazy 0600 UDS, 0 MiB idle)"]
  Pty["srx-pty / alacritty_terminal"]
  Media["srx-media:// (bounded PNG/JPEG/WebP + PDF)"]

  UI --> Kit
  Web --> Kit
  Mob --> Kit
  Tui --> Kit
  Tv --> Kit

  UI --> Daemon
  Web --> Daemon
  Mob --> Daemon
  Tui --> Daemon
  Tv --> Daemon

  Daemon --> WV
  Daemon --> Pty
  UI --> Media
```

### 2. Unconditional `crates/srx-kit/src/tools.rs` Contract

Place the cross-surface shell contract outside `#[cfg(feature = "editor")]` so `srx-mobile` (`default-features = false, features = ["std"]`), `srx-web` (`wasm32`), `srx-tui`, `srx-ui`, and `srx-kit::tv` import identical types with zero `srx-editor` leakage.

* **Core enums and state types (API contract, no implementation):**
  * `StageMode`: `Thread | Editor | Split`
  * `ToolId`: `Browser | Review | Terminal | Media | OpenFile | Plugins | BackgroundTasks`
  * `ToolMountKind`: `StagePicker` (`OpenFile`) | `AuxDrawer` (`Review`, `Media`, `Browser`) | `BottomDock` (`Terminal`) | `SlotInspector` (`Plugins`, `BackgroundTasks`)
  * `ToolDrawerState`: `Closed { last_tool: Option<ToolId>, width_px: u16 }` | `Open { active: ToolId, width_px: u16 }`
  * `ToolCapability`: `Native | OutOfProcess | SsrFragment | TextFallback | ReadOnlyTile | Unavailable`
  * `FocusFrame`: `{ stage: StageMode, drawer_tool: Option<ToolId>, region: PartRegion, focus_token: u32 }`
  * `FocusRestoreStack`: bounded ring/stack (cap `8`) replacing scalar `prior_input`.
  * `LazyWorkerState`: `Dormant | Spawning { started_ms: u64 } | Ready { pid: u32, last_heartbeat_ms: u64 } | Stalled { since_ms: u64 } | Reaping | Failed { code: u16, trips: u8, cooldown_until_ms: u64 }`
* **Legacy consolidation map:**
  * Keep `WorkspaceMode::ThreadFirst` <-> `StageMode::Thread` and `WorkspaceMode::IdeFull` <-> `StageMode::Editor` / `Split` for `VER-SURF-26` compatibility.
  * Retire `DesktopTab` (15), `InspectorTab` (8), `BottomDrawerTab` (6), `BottomPanelTab`, and `DockPanelKind` as thin forwarding setters inside the `gpui_app` Strangler facade.
  * Promote `srx_kit::AuxPaneTab` into `ToolId` mapping; fold `Subagents`, `Schedules`, `Runs`, and `Processes` into `BackgroundTasks`.
  * Route `Settings`, `Pairing`, `Report`, and `ApprovalCard` strictly to `OverlayDispatcher` modals.

### 3. Desktop Resting Layout, Progressive Tabs, and Lazy Boot (`srx-ui`)

* **Resting 2-zone viewport:**
  * `TopBar` (fixed slim height, macOS traffic-light clearance `76 px` windowed / `12 px` fullscreen): workspace indicator, `[Thread | Editor]` peer switch, non-stealing `Alt+A` Approval Beacon (`SafetyCapsule`), and `Tools / Cmd+K` pill with numeric badges for active/failed `BackgroundTasks`, unread `Review` hunks, and failed `Terminal` exits.
  * `WorkspaceRail` (left zone): collapsible Git worktree and Thread spine plus workspace file tree. One worktree owns one or more Threads. Switching worktrees swaps root and open buffers; switching Threads in one worktree keeps open buffers.
  * `MainStage` (center zone): `Thread` canvas, Sublime-parity `EditorSession`, or side-by-side `Split`. Zero shell/tool tab bars at rest.
  * Progressive Editor buffer strip: `0 px` when `<= 1` clean buffer is open in `ThreadFirst`; auto-reveals a 1-line Sublime buffer strip (`FF-176` multi-select split tabs, dirty dots, preview italics) when `>= 2` buffers, dirty drafts, or splits are active.
  * `ToolDrawer` (right/split zone): starts `Closed` on cold boot. One polymorphic slot hosts `Review`, `Terminal`, `Artifact(Browser | Media)`, or `Slots(BackgroundTasks | Plugins)`.
* **Deferred Frame-0 boot:**
  * `SharbhDesktopView::with_workspace` paints Frame 0 immediately with `SystemNative` fonts (`FirstFrameBootState`).
  * Defer `shell.sync_daemon()`, `zed_delta.load_workspace_zed_configs()`, and `workspace.rescan()` to `cx.background_executor()`.
  * Cold launch via `srx edit <file>` opens the target file directly without a full repo rescan.
  * Warm attach via `CMD_EDITOR_OPEN` while in `StageMode::Thread` transitions to `StageMode::Split` without clearing Thread scroll or composer input.
  * Drop redundant `session_output` and `session_scrollbacks` mirrors; `alacritty_terminal` stays the single terminal buffer source.
* **Split tool-switch SLA and `0 Hz` dormant pacing:**
  * Each tool caches a lightweight Snapshot Facade (`last_frame` summary / viewport state) when unfocused. Reopening paints the facade + chrome in `< 16 ms` while `srxd` hydrates or spawns workers asynchronously.
  * `active_pacing_tier()` escalates off `Dormant0Hz` strictly when `!window_dormant && drawer_open && active_tool == ToolId::Terminal` (or active user stream). Collapsed tools drop to event-driven push badges only.

### 4. `srxd` Lazy Worker Supervision and `srx-webview` Boundary

```mermaid
flowchart LR
  Dormant["Dormant (0 MiB)"] -->|"first open or tool call"| Spawning["Spawning"]
  Spawning -->|"UDS 0600 handshake ok"| Ready["Ready"]
  Spawning -->|"timeout or spawn error"| Failed["Failed (breaker)"]
  Ready -->|"no heartbeat past 5s"| Stalled["Stalled"]
  Stalled -->|"heartbeat resumes"| Ready
  Stalled -->|"hard stall past 15s"| Failed
  Ready -->|"drawer closed past 60s"| Reaping["Reaping"]
  Reaping -->|"checkpoint and exit"| Dormant
  Failed -->|"manual restart"| Spawning
```

* **`srx-webview` reconciliation ([surfaces.md](../specs/surfaces.md)):** Update §1.4, §3.6, and §6.1 to match §1.1 and [roadmap.md](./roadmap.md) (`0F`): `srx-webview` ships in `v0.1.0` strictly as a lazy out-of-process `0600` UDS IPC worker (`@eN` accessibility snapshots, console/network logs, PDF preview). `srx-design` (`FF-098`) and third-party plugin `ui://` iframes stay in `v0.2.0`.
* **Circuit breaker and watchdog:** Heartbeat `2 s`, stall warn `5 s`, hard stall `15 s`, trip circuit open on `3` crashes within `60 s`. Suppress stall alerts while `PacingTier::Dormant0Hz` (`VER-SURF-33`). Surface a non-blocking banner (`Restart Worker`, `Kill Task`, `Export .srxcap`) inside the drawer header.
* **Idle reap TTL:** `60 s` after `ToolDrawer` closes with no active audio/pin, `srxd` checkpoints URL/scroll state and terminates the worker so multi-process PSS (`smaps_rollup` / `phys_footprint`) returns to `<= 180 MiB`.
* **`Media` scope (`v0.1.0`):** Pure-Rust EXIF-stripped PNG/JPEG/WebP (`<= 10 MiB`, `<= 4096×4096`, `<= 64 MiB` RGBA LRU) served over HMAC-SHA256 `srx-media://` byte-range tokens, plus `srx-webview::pdf` preview and OS-viewer handoff for audio/video (zero in-process A/V codecs).

### 5. Input Precedence, `Cmd+K`, and Focus Restoration

1. **Layer 1 — `SafetyCapsuleLock`:** `ApprovalCard` and `UndoToast` stay opaque and immune to bare `Esc` and tool switches. `OverlayDispatcher::WebViewOcclusion` (`INV-GUI-08`) hides/suspends native `Browser`/`Media` views without destroying scroll or state.
2. **Layer 2 — Active Modal or Palette:** `Cmd+P` (`Open File` / `CompoundGotoQuery`), `Cmd+Shift+P` / `Cmd+K` launcher, and `Settings`. Dismissing pops `FocusRestoreStack`.
3. **Layer 3 — Focused Pane:**
   * `Terminal` (`PTY Raw Lock`): passes `Ctrl+*` and bare `Esc` raw to the child PTY; `Shift+Esc` exits PTY focus back to shell chrome.
   * `Editor` with `KeymapPreset::Sublime`: `Primary+K` enters Sublime's two-stroke chord prefix (`Primary+K Primary+D` skip match, `Primary+K Primary+B` toggle rail); `Cmd+Shift+P` or `Primary+K Primary+K` opens the launcher.
4. **Layer 4 — Global Shell Chrome:** 1-chord stage toggle (`Cmd+E` / `Cmd+Alt+M` macOS, `Ctrl+Shift+E` / `Ctrl+Alt+M` Linux/Windows, `F2` / `SPC w m` non-KKP SSH TUI).

### 6. Five-Surface Capability and Degradation Matrix

| Tool | Desktop (`srx-ui`) | Web (`srx-web`) | Mobile (`srx-mobile` + iOS/Android) | SSH TUI (`srx-tui`) | TV (`--kiosk-tv`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Open File`** | Center `EditorSession` (`Cmd+P`) | `/editor` `wasm32` island (`305 KiB` `dist` gzip) | Thin `EditorFrameRequest` sheet (`<= 64 KiB` drafts) | Center `TuiEditorState` (`4 MiB`, `Tab` isolated) | Omitted |
| **`Review`** | Native GPUI `HeadlessDiffReview` + `UndoToast` | SSR diff fragment (`0 B` JS) | Swipe diff triage (`<= 64 KiB` pages) | Shared `HeadlessDiffReview` text pane | Read-only summary tile |
| **`Terminal`** | Native `alacritty_terminal` | Server-sanitized PTY lines / Worker | `PredictiveTerminalState` + WS | `ChatPty` (`50 ms` ESC, CSI-u fallback) | Read-only status tile |
| **`Browser`** | Lazy out-of-process `srx-webview` (`@eN`/logs) | Daemon-proxied `@eN`/snapshot SSR | `@eN` inspector + logs (`0` vault autofill) | Text `@eN`/logs + OSC 8 links | Omitted |
| **`Media`** | Bounded `srx-media://` + PDF (OS A/V handoff) | `sandbox` CSP `<img src="blob:">` (no inline SVG) | Server-scaled `<= 256 KiB` thumbnail / handoff | File/EXIF metadata + OSC 8 link | Omitted |
| **`Plugins`** | Native `UiSlotTree` + live `srxd` RPC | SSR `UiSlotTree` fragment | `UiSlotTree` cards | Plain `TuiFallbackNode` list | Read-only badge |
| **`Background Tasks`** | Unified `srxd` summary + stall banner | SSR task summary fragment | Read-only task & schedule list | Plain task/process list | Read-only status tile |

* **TV unification:** Align `app/apple` and `app/android` TV wallboards with Desktop/Web's read-only 2×2 `NormalizedTileGrid` (`5%` overscan, OLED pixel-shift, `60 s` stale lock, zero mutations).
* **`srx-web` drawer mechanic:** Pure CSS `<details>` / `:has()` drawer (`0 B` JS chrome) with transient drawer state stored in authenticated `WebServer` session memory (`0 B` browser storage per `FF-185`). Add `media-src 'self' blob:` only where bounded media renders; serve workspace media with `Content-Security-Policy: sandbox` and `X-Content-Type-Options: nosniff`.

### 7. Additive Wire, Persistence, and Telemetry Contracts

* **Persistence (`shell-layout.v2.json`):** Leave `ui-state.v1.json` and `workbench-layout.v1.json` immutable (read-only migration sources). Write `shell-layout.v2.json` (`0o600`, atomic rename, `.bak` rotation, `<= 16 KiB`) storing `rail_width_px`, `drawer_width_px`, `last_tool`, and `default_stage_mode`. Cold start always sets `tool_drawer = Closed`.
* **`srx-proto` additions (feature-gated on `CapFlags::SHELL_DRAWER_V1 = 1 << 28`):**
  * `0x00C2` `CMD_BG_TASKS_SUMMARY` — unified read-only rollup across runs, tasks, schedules, subagents, and supervised workers.
  * `0x00C3` `CMD_WORKER_HEALTH` — returns `LazyWorkerState`, PID, uptime, heartbeat age, crash count, and RSS/PSS bytes.
  * `0x00C4` `CMD_WORKER_RESTART` — restarts a stalled or circuit-reset worker safely through `srxd`.
  * `0x00C5` `CMD_MEDIA_OPEN` — issues bounded HMAC-SHA256 metadata/range descriptor for authorized workspace media.
  * `0x00C6` `CMD_BG_TASK_LOGS` — returns secret-scrubbed tail lines for a background task.
  * `0x00C7` `CMD_BG_TASK_CANCEL` — cancels a running background task with audit logging.
  * `0x00C8` `CMD_BG_TASK_RETRY` — retries a failed or cancelled background task with audit logging.
  * `0x00C9` `CMD_FILE_QUICK_READ` — reads a root-confined UTF-8 file (`<= 64 KiB`) with `BLAKE3` digest.
  * `0x00CA` `CMD_FILE_QUICK_SAVE` — saves a root-confined UTF-8 file (`<= 64 KiB`) atomically with optimistic `BLAKE3` check.
  * `0x0F0D` `PLUGIN_UI_SLOT_ACTION` — dispatches interactive `UiSlotNode::ActionButton` clicks on `srxd` (active plugins only, audited).
* **`srx-mobile` append-only wire evolution:** Keep `SRX_MOBILE_ABI_VERSION = 1` and the exact 8 `extern "C"` symbols in `srx_mobile.h`. Append `BgTasksSummary`, `MediaMeta`, and `WorkerHealth` variants strictly at the tail of `MobileRequest`, `MobileResponse`, and `MobileEvent` (`postcard` discriminant stability). Add golden `postcard` byte-vector tests.
* **Observability & correlation:** Propagate monotonic `correlation_id` across `Mobile/Web -> srx-relay (X-Srx-Trace-Id) -> srxd -> srx-webview`. Emit `t_frame0_ms`, `tool_drawer_switch_us`, `worker_spawn_ms`, `worker_reap_idle_total`, `dormant_timer_wakeups_total`, `pss_kib`, and `(surface_kind, tool_id, effective_mode, degradation_reason)` into redacted `.srxcap` (`LinearSecretMatcher`, `CMD_DIAG_BUNDLE`).

### 8. Security and Token Economics

* Enforce `INV-GUI-07` (`PreviewProxy`, DNS-pinning, RFC1918/metadata deny, `AirgapLocal` block) inside `srxd` and `srx-webview`, never only in UI clients.
* Block `TrustedChromeVault` autofill, file uploads, and cross-origin submits from remote Web/Mobile sessions without local physical gesture or hardware `BiometricAssertion`.
* Tag `Browser` snapshots/logs inserted into Thread context as `TrustRank::UntrustedExternal`, strip BiDi/control chars, and apply `LinearSecretMatcher`.
* Cap default 1-click tool-to-Thread attachments: `Browser` snapshot `<= 4,000` tokens, `Review` hunk-scoped only, `Terminal` `OSC 133` command-block `<= 16 KiB`, with an inline `/context` token-cost pill.
* Remove any unsigned Android approval fallback in `app/android` (`MainActivity.kt`): fail closed when hardware P-256 signing fails.
* Dispatch desktop plugin `ActionButton` clicks through `PLUGIN_UI_SLOT_ACTION` (`0x0F0D`) and bind desktop `PLUGIN_APPROVE` calls to a canonical capability-set SHA-256 digest.

---

## Alternatives Considered

### Alternative A: Standalone Third Desktop Shell Spec

* **Pros:** Isolates the new 2-zone Antigravity shell description from older [workbench.md](./workbench.md) wording.
* **Cons:** Duplicates the 6 `PartRegion` entities and `WorkspaceMode::{ThreadFirst, IdeFull}` contract, causing permanent dual-authority drift across specs and controllers.
* **Reason for Rejection:** Rejected by author: [workbench.md](./workbench.md) already defines the 6 `PartRegion` entities and `WorkspaceMode` morphing; refining its default `ThreadFirst` resting preset avoids a competing third shell.

### Alternative B: Global Ban on All Tab Bars (Including Editor Buffers)

* **Pros:** Simplifies resting layout rules to a single zero-tabs rule across every pane.
* **Cons:** Breaks verified `FF-148`/`FF-176` Sublime multi-select split tabs (up to 4 on Desktop, 2 on TUI at `>= 100` cols), dirty-buffer indicators, and preview tab semantics.
* **Reason for Rejection:** Rejected by author: suppressing persistent shell/tool tab bars globally while auto-revealing a compact 1-line Editor buffer strip for `>= 2` open files preserves both minimalism at rest and Sublime multi-file workflows.

### Alternative C: Seven Bespoke Tool Widgets Per Surface

* **Pros:** Gives each of the 7 user-facing tool names a dedicated struct and custom UI widget on every surface.
* **Cons:** Multiplies maintenance across 5 surfaces (35 bespoke views), duplicates `QuickInputState`, `PreviewSurfaceMode`, and `UiSlotTree`, and forces `Open File` into a side drawer instead of the Editor stage.
* **Reason for Rejection:** Rejected by author: `Open File` is a stage picker (`Cmd+P`), and the 6 stateful panels map cleanly onto 3 reusable rendering engines (`Review`, `Terminal`, `Artifact(Browser | Media)`, `Slots(BackgroundTasks | Plugins)`).

### Alternative D: Pre-Warm `srx-webview` at Startup for `< 16 ms` Cold Browser Open

* **Pros:** Eliminates first-open worker spawn latency (`150–600 ms`) when the user clicks `Browser` for the first time.
* **Cons:** Spends `80–250 MiB` resident RAM before the user requests `Browser`, breaking `<= 180 MiB` idle PSS and `< 100 ms` cold start.
* **Reason for Rejection:** Rejected by author: pairing a `< 16 ms` cached Snapshot Facade / skeleton frame with lazy `srxd`-supervised spawning and a `60 s` idle reap TTL protects cold-start and idle-memory budgets.

### Alternative E: Mutate `ui-state.v1.json` and `workbench-layout.v1.json` In Place

* **Pros:** Avoids introducing a third layout state file (`shell-layout.v2.json`).
* **Cons:** Both `v1` files declare `#[serde(deny_unknown_fields)]` and rotate to `.bak` on unknown fields, wiping user geometry during rollback to an older binary.
* **Reason for Rejection:** Rejected by author: additive `shell-layout.v2.json` with read-only `v1` fallback preserves lossless upgrade and rollback.

### Alternative F: Identical 2-Zone + 7-Tool UI Geometry on Mobile and TV

* **Pros:** Maximizes visual symmetry across every platform.
* **Cons:** A 390 pt phone cannot fit 3 horizontal panes, TV kiosks forbid all mutations (`INV-SURF-10`), `srx-web` forbids browser storage (`FF-185`), and `srx-mobile` forbids `srx-editor` linkage and a 9th C-ABI symbol (`FF-186`).
* **Reason for Rejection:** Rejected by author: sharing one headless `srx-kit::tools` contract with explicit capability-graded degradation delivers honest parity inside each platform's physics and security invariants.

---

## Non-Functional Requirements

* **Security & Privacy:** Enforce `INV-GUI-07` inside `srxd`/`srx-webview` (DNS-pinning, RFC1918/metadata block, `AirgapLocal` deny); enforce `INV-GUI-08` `WebViewOcclusion`; strip BiDi/controls and scan with `LinearSecretMatcher` before inserting browser snapshots into Thread context or writing `.srxcap`; keep `Content-Security-Policy: sandbox` and `X-Content-Type-Options: nosniff` on web media responses (never inline SVG).
* **Performance & Latency:** `< 100 ms` cold start (`FirstFrameBootState`, async post-Frame-0 scan/sync), `< 16 ms` p99 drawer/tool switch paint (cached facade), `<= 180 MiB` multi-process idle PSS (verified via `smaps_rollup` / `phys_footprint`), `< 30 MiB` TUI RSS, `<= 2.0 MiB` `srx-web` gzipped core, and `0 Hz` dormant timer wakeups.
* **Token & Bandwidth Budgets:** Cap 1-click `Browser` snapshot attachments at `<= 4,000` tokens, `Review` attachments to hunk scope, `Terminal` attachments to `OSC 133` command blocks `<= 16 KiB`, mobile tool payloads to `<= 64 KiB` per page, and mobile media thumbnails to `<= 256 KiB`.
* **Rollout & Rollback:** Keep all new opcodes gated on `CapFlags::SHELL_DRAWER_V1` (`1 << 28`), append `srx-mobile` `postcard` variants strictly at enum tails (`SRX_MOBILE_ABI_VERSION = 1`, `N-4` skew), and keep `ui-state.v1.json` and `workbench-layout.v1.json` untouched for instant rollback.

---

## Detailed Implementation Plan

All changes stay inside the frozen `38` `v0.1.0` runtime crates (`44` runtime crates total through `v0.4.0`). No new crates, no implementation code in this draft.

### Stage 0: Shared Contracts and Additive Protocol (`srx-kit`, `srx-proto`)

#### 1. `crates/srx-kit/src/tools.rs` (Create)
* **Scope:** Unconditional, `wasm32`-clean, zero-`srx-editor` shell and tool contract module.
* **Proposed Changes:** Define `StageMode`, `ToolId`, `ToolMountKind`, `ToolDrawerState`, `ToolCapability`, `FocusFrame`, `FocusRestoreStack` (bounded depth `8`), `LazyWorkerState`, `ToolBadgeCounts`, and `ShellLayoutV2` schema (`rail_width_px`, `drawer_width_px`, `last_tool`, `default_stage_mode`) plus read-only `v1 -> v2` migration mapping from legacy `inspector_tab` / `bottom_drawer_tab` slugs.

#### 2. `crates/srx-kit/src/lib.rs` (Modify)
* **Scope:** Public module export outside `#[cfg(feature = "editor")]`.
* **Proposed Changes:** Declare `pub mod tools;` and re-export all contract types so `srx-mobile` (`default-features = false, features = ["std"]`), `srx-web` (`wasm32`), `srx-tui`, `srx-ui`, and `srx-kit::tv` share identical types.

#### 3. `crates/srx-kit/src/overlay.rs` and `crates/srx-kit/src/part.rs` (Modify)
* **Scope:** Focus restoration and `WebViewOcclusion` integration.
* **Proposed Changes:** Add `KeymapPreset::Sublime` chord precedence for `Primary+K` inside focused Editor panes (keeping `Cmd+Shift+P` / `Primary+K Primary+K` launcher), preserve `SafetyCapsuleLock` `Esc` immunity, and integrate `FocusRestoreStack` with `OverlayDispatcher::pop_protected()` and `PartRegion` cycling (`WorkspaceRail <-> MainStage <-> ToolDrawer`).

#### 4. `crates/srx-proto/src/version.rs`, `crates/srx-proto/src/daemon_rpc.rs`, and `crates/srx-proto/src/surfaces.rs` (Modify)
* **Scope:** Additive capability flag, 4 RPC opcodes, and telemetry correlation schema.
* **Proposed Changes:** Reserve `CapFlags::SHELL_DRAWER_V1 = 1 << 28`; allocate `0x00C2` `CMD_BG_TASKS_SUMMARY`, `0x00C3` `CMD_WORKER_HEALTH`, `0x00C4` `CMD_WORKER_RESTART`, and `0x00C5` `CMD_MEDIA_OPEN` with typed request/response DTOs; add `correlation_id`, `tool_drawer_switch_us`, `worker_spawn_ms`, `worker_reap_idle_total`, `dormant_timer_wakeups_total`, `pss_kib`, and degradation-reason fields to `.srxcap` / span records.

### Stage 1: `srxd` Lazy Worker Supervision and `srx-webview` IPC (`srxd`, `srx-webview`)

#### 5. `crates/srx-webview/src/ipc.rs` and `crates/srx-webview/src/main.rs` (Modify)
* **Scope:** Clean shutdown and heartbeat support over existing `0600` UDS NDJSON protocol.
* **Proposed Changes:** Add `WebviewIpcRequest::Heartbeat` and `WebviewIpcRequest::Shutdown`, propagate `correlation_id`, and emit redacted stderr ring tails (`<= 4 KiB`) on fatal errors.

#### 6. `crates/srxd/src/lib.rs` (Modify)
* **Scope:** Lazy worker supervisor and 4 new RPC handlers.
* **Proposed Changes:** Supervise `srx-webview` through `LazyWorkerState` (`2 s` heartbeat, `5 s` stall warn, `15 s` hard stall, 3-crash/60 s breaker, `60 s` idle reap TTL with URL/scroll checkpoint); enforce `INV-GUI-07` (`PreviewProxy`, DNS-pinning, RFC1918/metadata deny, `AirgapLocal` block); disable remote `TrustedChromeVault` autofill without local gesture / biometric assertion; handle `0x00C2..=0x00C5` and tag `Browser` snapshots as `TrustRank::UntrustedExternal` with BiDi stripping and `LinearSecretMatcher`.

### Stage 2: Desktop 2-Zone Resting Shell, Async Boot & Sublime Wiring (`srx-ui`)

#### 7. `crates/srx-ui/src/state.rs` (Modify)
* **Scope:** Additive `shell-layout.v2.json` persistence (`0o600`, atomic rename, `.bak` rotation, `<= 16 KiB`).
* **Proposed Changes:** Keep `ui-state.v1.json` and `workbench-layout.v1.json` immutable; add `load_or_migrate_shell_layout_v2()` and `save_shell_layout_v2()` forcing `tool_drawer = Closed` on cold boot.

#### 8. `crates/srx-ui/src/shell.rs` and `crates/srx-ui/src/main.rs` (Modify)
* **Scope:** Deferred Frame-0 boot and CLI `srx edit <file>` startup mode.
* **Proposed Changes:** Wire `FirstFrameBootState` so Frame 0 paints in `< 100 ms` with `SystemNative` fonts; support cold launch into `StageMode::Editor` without full repo rescan and warm attach into `StageMode::Split` preserving active Thread state; record `t_frame0_ms` and `dormant_timer_wakeups_total` in `SrxCapRing`.

#### 9. `crates/srx-ui/src/gpui_app.rs` (Modify)
* **Scope:** Strangler consolidation onto `StageMode` + single `ToolDrawer` + full Sublime Desktop parity.
* **Proposed Changes:** Move `sync_daemon()`, `load_workspace_zed_configs()`, and `workspace.rescan()` off Frame 0 onto `cx.background_executor()`; remove duplicate `session_output` and `session_scrollbacks` mirrors; delegate legacy `DesktopTab`, `InspectorTab`, and `BottomDrawerTab` setters into `(StageMode, Option<ToolId>)`; replace scalar `prior_input` with `FocusRestoreStack`; gate `active_pacing_tier()` strictly on visible active `Terminal` (dropping closed/unfocused states to `Dormant0Hz`); wire Sublime actions (`view: toggle distraction-free`, bookmarks, macros, soft undo/redo, add/skip occurrence, join/sort lines, `run_compound_goto`, `import_sublime_keymap_text`, `editor.distractionFree.enabled`, `editor.hotExit.enabled`, `editor.keymap.sublime`, `"sublime"` sync); connect `WebviewPanelBridge` to `srxd`'s lazy `srx-webview` IPC with `WebViewOcclusion`.

#### 10. `crates/srx-ui/src/gpui/chrome.rs`, `code.rs`, `inspector.rs`, and `pty.rs` (Modify)
* **Scope:** Minimal 2-zone chrome and single polymorphic `ToolDrawer` presenter.
* **Proposed Changes:** Render slim `TopBar` (`[Thread | Editor]` switch, `Alt+A` Approval Beacon, `Tools / Cmd+K` pill with numeric badges, zero shell tab bars); render progressive 1-line Sublime buffer strip inside `code.rs` only when `>= 2` files, dirty drafts, or splits are active (plus bookmark gutter `◆`, `DF`, `[REC]`, keymap preset badge); replace multi-tab strips in `inspector.rs` and `pty.rs` with the single collapsible `ToolDrawer` (`Review`, `Terminal`, `Artifact(Browser | Media)` with stall recovery banner, `Slots(BackgroundTasks | Plugins)`).

#### 11. `crates/srx-ui/src/media.rs` and `crates/srx-ui/src/subsystems.rs` (Modify)
* **Scope:** Bounded `v0.1.0` `Media` preview and unified `BackgroundTasks` hydration.
* **Proposed Changes:** Enforce `<= 10 MiB`, `<= 4096×4096`, EXIF-stripped PNG/JPEG/WebP with `<= 64 MiB` RGBA LRU + `srx-webview::pdf` preview + OS-viewer handoff for A/V; hydrate `TasksPanelState` and `ProcessExplorerPanelState` from `CMD_BG_TASKS_SUMMARY` and `CMD_WORKER_HEALTH`.

### Stage 3: SSH TUI 2-Zone Shell and Sublime Parity (`srx-tui`)

#### 12. `crates/srx-tui/src/{app,editor,render,runtime}.rs` (Modify)
* **Scope:** 2-zone layout at `>= 100` cols, text Tool Drawer, `HeadlessDiffReview` deduplication, and Sublime TUI workflows.
* **Proposed Changes:** Replace duplicate `TuiDiffReview` with `srx_kit::HeadlessDiffReview`; render `Sidebar 24% | Stage 76%` with right collapsible Tool Drawer (or `Mini` overlay `< 100` cols) and text `@eN`/EXIF/OSC-8 fallbacks for `Browser`/`Media`; add `distraction_free`, `keymap_preset`, `current_line()`, `bookmarked_lines()`, `clear_bookmarks()`, macro record/play, `add_next_occurrence()`, `goto_compound()`, gutter `◆`, `Ctrl+D`/`Ctrl+F2`/`Shift+F11`, and `/distraction-free`, `/goto`, `/find`, `/replace`, `/bookmark`, `/macro`, `/keymap` commands while keeping `Tab` isolated in Editor and `< 30 MiB` RSS.

### Stage 4: Web Zero-Storage Shell, `/editor` Workbench & Site (`srx-web`, `srx-relay`, `srx-site`)

#### 13. `crates/srx-web/src/{ui,server,csp,wasm_client,wasm_abi}.rs` (Modify)
* **Scope:** `0 B` JS CSS Tool Drawer, server-held transient session drawer state, and media CSP hardening.
* **Proposed Changes:** Replace the persistent 7-view `.ws-nav` tab bar with a 2-zone resting shell + `<details>`/`:has()` CSS Tool Drawer hosting SSR fragments (`Review`, server-sanitized `Terminal`, `@eN` `Browser`, `sandbox` CSP `<img src="blob:">` `Media`, `Plugins`, `Background Tasks`); store transient drawer selection in authenticated `WebServer` session memory (`0 B` browser storage per `FF-185`); add `media-src 'self' blob:` only for bounded media routes (zero inline SVG); keep `/editor` `wasm32` island `<= 2.0 MiB` gzip.

#### 14. `crates/srx-relay/src/gateway.rs` (Modify)
* **Scope:** Relay routes for unified background tasks, worker health/restart, and media metadata.
* **Proposed Changes:** Add `/api/v1/tasks/summary`, `/api/v1/workers/health`, `/api/v1/workers/restart`, and `/api/v1/media/open` propagating `X-Srx-Trace-Id`, and reconcile existing `/api/v1/daemon/delta` route drift reported by `abi_parity.rs`.

### Stage 5: Mobile Thin Client, iOS/Android Drawers & Unified TV Wallboard (`srx-mobile`, `app/apple`, `app/android`)

#### 15. `crates/srx-mobile/src/types.rs` and `crates/srx-mobile/src/frames.rs` (Modify)
* **Scope:** Append-only `postcard` tail variants over frozen 8-symbol `srx_mobile.h` (`SRX_MOBILE_ABI_VERSION = 1`).
* **Proposed Changes:** Append `BgTasksSummary`, `MediaMeta`, and `WorkerHealth` variants strictly at enum tails; keep zero `srx-editor` linkage and `<= 64 KiB` drafts / `<= 256 KiB` media thumbnails. Add golden `postcard` byte-vector compatibility tests.

#### 16. `app/apple/Sources/SrxMobileUI/{SharbhRootView,Screens}.swift` and `app/apple/Sources/SrxMobileKit/{Gateway,Store}.swift` (Modify)
* **Scope:** Minimal compact/tablet drawers and unified 2×2 TV wallboard.
* **Proposed Changes:** Collapse the 9-tab `TabView` into a calm thread/stage home with bottom sheet (`Compact`) / right slide-over (`Medium`) hosting the tool drawers (including thin `Editor` frame view, bookmarks, goto, macro playback, and Sublime keymap setting); preserve required `abi_parity.rs` section labels and `!store.client.tvKiosk` guards; align `TvWallboardView` to Desktop/Web's read-only 2×2 `NormalizedTileGrid` (`5%` overscan, OLED shift, `60 s` stale lock).

#### 17. `app/android/app/src/main/kotlin/dev/sharbh/app/{ui/SharbhApp,net/GatewayClient,net/Models}.kt` (Modify)
* **Scope:** Parity with Apple compact/tablet drawers and unified 2×2 TV wallboard.
* **Proposed Changes:** Collapse the 9-tab `NavigationBar` to match the calm resting stage + modal sheet tool drawers; bind `/api/v1/tasks/summary`, `/api/v1/workers/health`, `/api/v1/workers/restart`, `/api/v1/media/open`; align `TvWallboardScreen` to the read-only 2×2 `NormalizedTileGrid` (`5%` overscan, OLED shift, `60 s` stale lock).

#### 18. `crates/srx-mobile/tests/abi_parity.rs` (Modify)
* **Scope:** Atomic parity assertion sync for new drawer/settings layout and gateway routes.
* **Proposed Changes:** Keep exact 8-symbol `srx_mobile.h` byte-identity check intact and assert the new gateway routes and TV read-only guards across iOS and Android.

### Stage 6: Docs, Reconciliation, and Executable CI Gates (`specs/`, `design/`, `srx-drive`)

#### 19. `specs/surfaces.md`, `design/workbench.md`, `design/README.md`, and `design/shell.md` (Modify / Create)
* **Scope:** Single-authority shell convergence and `srx-webview` version reconciliation.
* **Proposed Changes:** Reconcile [surfaces.md](../specs/surfaces.md) §1.4, §3.6, and §6.1 to match §1.1 (`v0.1.0` `0F` lazy `srx-webview`; `v0.2.0` `srx-design` + plugin `ui://`); add supersession pointer in [workbench.md](./workbench.md); register this finalized design in [README.md](./README.md); run `cargo xtask docs sync`.

#### 20. `crates/srx-drive/src/gates.rs`, `crates/srx-drive/src/workloads.rs`, and `crates/srx-drive/tests/drive.rs` (Modify)
* **Scope:** Executable CI verification gates for the minimal shell and lazy tool supervision.
* **Proposed Changes:** Add gates asserting: (a) `tool_drawer == Closed`, `0` persistent shell tab bars, `webview_count == 0` at cold start; (b) `< 100 ms` Frame-0 cold start on a `100,000`-file workspace; (c) `< 16 ms` p99 drawer/tool switch paint; (d) multi-process idle PSS `<= 180 MiB` (`smaps_rollup` / `phys_footprint`) including post-close `60 s` idle reap; (e) `dormant_timer_wakeups_total == 0` and zero stall alerts while dormant (`VER-SURF-33`); (f) stall watchdog + 3-crash circuit breaker + `.srxcap` secret redaction; (g) `v1 -> v2 -> rollback` persistence roundtrip.

### Verification Plan

* **Compilation & `wasm32` Check:** `cargo check --workspace --all-targets`; `cargo check -p srx-kit -p srx-editor -p srx-web --target wasm32-unknown-unknown --no-default-features`; verify `srx_web.wasm` `dist` gzip `<= 2,097,152` B (`VER-SURF-77`).
* **Unit & Integration Tests:** `cargo test -p srx-kit -p srx-proto -p srxd -p srx-webview -p srx-ui -p srx-tui -p srx-web -p srx-mobile -p srx-relay -p srx-drive` (including golden `postcard` compatibility tests and `abi_parity.rs`).
* **Static Analysis & Hygiene:** `cargo clippy --workspace --all-targets -- -D warnings`; `rustfmt --check`; zero forbidden linkage (`webkit2gtk`/`wry`/`WebView2` absent from `srx-ui`; zero `srx-editor` in `srx-mobile`; zero banned browser storage tokens in `srx-web`).
* **Release Performance & E2E Gates:** `cargo test -p srx-drive --release --test drive` covering `VER-SURF-26..29`, `VER-SURF-33`, `VER-SURF-69..78`, and the new shell/lazy-worker/PSS/dormant gates.
* **Docs & Site Sync:** `cargo xtask docs sync && cargo xtask docs check && cargo xtask research check && cargo xtask track check && cargo xtask site check --verify-target gh-pages --verify-target website`.

---

## Research Evidence Base

| Paper | Authors / Year / Title | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- | :--- |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | Miller (1968), *Response time in man-computer conversational transactions* | `adopt` | [editor](../research/editor.md) | Grounds the `< 100 ms` cold-start Frame-0 threshold and `< 16 ms` instant drawer-switch paint target. |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | Boehm, Atkinson, Plass (1995), *Ropes: An alternative to strings* | `adopt` | [editor](../research/editor.md) | Backs the centered `EditorSession` peer stage rope buffer (`ADR-0004`). |

---

*Drafted with EGM*
