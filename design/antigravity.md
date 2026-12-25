# Minimalist High-Speed Workbench and 4-Tool Contextual Pane

* **Author:** Sarvex ☠ Jatasra (`@sarvex`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-25
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Workbench RFC](./workbench.md) | [Roadmap](./roadmap.md) | [Surfaces Spec](../specs/surfaces.md) | [Icons Spec](./icons.md) | [Morph Spec](./morph.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0005](../adr/0005-vt.md) | [ADR-0019](../adr/0019-licensing.md) | [Design Index](./README.md)

--------------------------------------------------------------------------------

## Overview

This document defines the architecture and phased migration plan for the Sharbh minimalist high-speed workbench. It replaces 36 competing desktop tabs and synchronous UI-thread IPC with a chat-first 2-pane default shell plus one hidden contextual right Tool Pane.

The default shell shows a collapsible left thread and task rail beside a clean chat canvas. When a user clicks an inline chat pill or runs a semantic shortcut, the right Tool Pane opens one of four contextual tools: `Review`, `File`, `Terminal`, or `Browser`. `Plugins` moves into Settings and the Command Palette (except live plugin UI slots), `Tasks` lives in the left rail and inline chat pills, and `Approvals` stays permanently outside the Tool Pane in an independent overlay.

The design removes all blocking I/O from the GPUI UI thread, isolates Browser, PDF, and untrusted SVG rendering inside the existing `srx-webview` worker process, and enforces realistic process-scoped memory ceilings. Desktop (`srx-ui`) ships first across Phases 0–3, followed by native-subset projections onto TUI (`srx-tui`), Web (`srx-web`), Mobile (`srx-mobile`), Tablet, and TV Kiosk in Phase 4 via a `SurfaceCapabilities` matrix.

## The Problem

Four structural defects degrade speed, clarity, and maintainability in the current Sharbh workbench:

1. **Tab sprawl and parallel state models:** `crates/srx-ui/src/gpui_app.rs` (`11,757` lines) and `crates/srx-kit/src/types.rs` spread 36 overlapping tabs across four enums (`DesktopTab` 15, `InspectorTab` 8, `BottomDrawerTab` 6, `AuxPaneTab` 7), plus hidden dock and settings enums (`BottomPanelTab`, `DockPanelKind`, and three `SettingsSection` definitions). Four parallel state models (`shell`, `ag`, `oc`, and seven `zed_*` structs) live inside one root `SharbhDesktopView` entity, which boots onto `DesktopTab::Board` instead of `ThreadFirst`.
2. **Synchronous UI-thread blocking and redundant work:** Before Frame 0 paints, `run_native_window_with_morph_level` hashes sidecar fonts synchronously, `SharbhDesktopView::with_workspace` runs 15+ sequential blocking Unix domain socket (UDS) RPCs and scans up to 2,048 workspace files, and `bootstrap_interactive_window` tokenizes 4,000 lines and spawns a PTY synchronously. During interaction, click handlers open fresh blocking sockets, `gpui/pty.rs` runs blocking resize RPCs inside canvas prepaint, PTY keypresses trigger two synchronous RPCs, `gpui/code.rs` re-tokenizes visible lines on every paint despite unused `doc.token_store`, and `SharbhDesktopView` retains three copies of terminal scrollback while painting one `div()` per row.
3. **Stubbed media decoding and IPC overflow:** `crates/srx-webview/src/pdf.rs` paints synthetic gray stripes instead of PDF pages, `crates/srx-ui/src/security.rs` reads PNG headers without pixel decode, and `crates/srx-ui/src/workspace.rs` classifies `.svg` and audio/video files as plain code. `crates/srx-webview/src/ipc.rs` caps NDJSON frames at `1 MiB`, so raw PDF bytes and JSON RGBA pixel arrays overflow IPC immediately.
4. **Unenforceable cross-surface parity and fragile persistence:** Promising a 1:1 three-column 120 Hz desktop layout across `0 B JS` Web SSR, `Ratatui` TUI, `1 MiB` frozen C-ABI Mobile, Tablet, and read-only TV Kiosk violates hard platform bounds. Both `ui-state.v1.json` and `workbench-layout.v1.json` enforce `#[serde(deny_unknown_fields)]`, so in-place schema edits break upgrade and rollback.

## Goals

* **Chat-first 2-pane default with 4 contextual tools:** Boot into `LeftRail` (threads and tasks) plus `ChatCanvas`, with the right Tool Pane hidden until triggered. Lock `srx_kit::ToolPaneKind` to `Review | File | Terminal | Browser` (outside `#[cfg(feature = "editor")]`).
* **Hard deletion of legacy tab sprawl:** Delete `InspectorTab`, `BottomDrawerTab`, `AuxPaneTab`, legacy `DesktopTab` center-stage views, and duplicate `SettingsSection` and dock enums. Serve both the 2+1 default and opt-in `IdeMode` as lossless, reversible presets over one composable layout tree with lazy-boxed `Option<Box<IdeWorkbenchState>>`.
* **Verified native Desktop speed SLOs:** Reach Frame 0 in `<150 ms` cold start, enforce `0` UI-thread UDS RPCs (guarded by a debug-mode thread assertion in `LocalRpcClient`), sleep at `0 Hz` when idle, paint at `<8 ms` p99 input-to-paint (120 Hz), and switch panes in `<16 ms` p99.
* **Process-scoped memory ceilings:** Hold headless `srxd` under `<50 MB` idle RSS, GPU desktop `srx-ui` at `<= 150–180 MiB` PSS (`<= 5 MiB / 1,000 frames` leak slope per `INV-SURF-14`), and isolated `srx-webview` at `<= 64 MiB` active and `0 B` after a 30 s idle reap.
* **Permissive pure-Rust media inside `srx-webview`:** Rasterize PDFs with `hayro` (`Apache-2.0 OR MIT`) and untrusted SVGs with `resvg >= 0.45` (`Apache-2.0 OR MIT`, `default-features = false`, explicit `resvg:<0.45.0` and `usvg:<0.45.0` bans in `deny.toml`) inside `srx-webview`, decode PNG/JPEG/WebP with `image` (`0.25`, `default-features = false`, bounded by `image::Limits`), transfer tiles via confined paths/FDs plus length-prefixed binary PNG/WebP frames, and hand audio/video off via confirmed `srx-media://` grants.
* **Fast terminal and syntax rendering:** Paint `alacritty_terminal` with one custom batched GPUI `Element`, drop duplicate scrollback buffers, debounce `CMD_SESSION_RESIZE` outside prepaint, and read cached `doc.token_store` spans in `gpui/code.rs`.
* **Safe state, focus, and security invariants:** Persist new layout geometry in additive `workbench-layout.v2.json` (leaving `v1` untouched for rollback). Preserve frozen `SRX_MOBILE_ABI_VERSION = 1` via append-only `postcard` variants and `<= 512 KiB` compressed media. Keep `Approvals` outside the Tool Pane with immutable content-hashed payloads, default to Pin Lock, cap inline chat pills at `<= 2 KiB`, and use platform-safe Semantic Action IDs.
* **Desktop-first rollout with `SurfaceCapabilities`:** Land telemetry and guards (Phase 0), non-blocking boot and IPC (Phase 1), 4-entity split and 4-tool cutover (Phase 2), fast terminal/syntax/media (Phase 3), and native-subset projections onto TUI, Web-SSR/WASM, Mobile, Tablet, and TV Kiosk (Phase 4).

## Non-Goals

* Separate `Media`, `Plugins`, or `Tasks` top-level tabs inside the contextual right Tool Pane.
* In-process audio or video codec decoding (`ffmpeg`, `gstreamer`) or banned C++/copyleft/MPL engines (`pdfium`, `mupdf`, `poppler`, `WebKitGTK`, `resvg < 0.45`).
* Spawning a second media-worker binary outside `srx-webview`.
* 1:1 visual mirroring of a 3-column 120 Hz desktop layout onto `0 B JS` Web, portrait Mobile, or read-only TV Kiosk.
* Adding a `tokio` runtime to `srx-ui`, or building a dual-lane UDS scheduler before profiling one persistent background UDS worker.
* Mutating `ui-state.v1.json` or `workbench-layout.v1.json` in place, or bumping `SRX_MOBILE_ABI_VERSION` past `1`.
* Any Track B (`Prangri` or `Shulni`) changes (Track A stays pure Rust per `ADR-0009`).

## Open Questions

None. All architectural choices are resolved and locked in the Technical Plan below.

## Critical User Journeys (CUJs)

### CUJ 1: Cold Boot to Chat-First Default

* **Given**: A workspace with 2,048 files, an active `srxd` daemon, and verified sidecar fonts on disk.
* **When**: The user launches `srx-ui` on macOS, Linux, or Windows.
* **Then**: Frame 0 paints in `<150 ms` using `SystemNative` fonts and a clean 2-pane shell (`LeftRail` + `ChatCanvas`, right Tool Pane closed). Zero UDS calls or directory scans run on the UI thread (`ui.ipc.main_thread_calls_total == 0`). Daemon snapshots, workspace tree, and sidecar fonts hydrate asynchronously, and the shell drops to `0 Hz` wakeups once idle.

### CUJ 2: On-Demand 4-Tool Inspection with Pin Lock

* **Given**: An agent run writes code, executes tests, and renders an SVG diagram while the user reads chat output.
* **When**: The user clicks a compact inline chat pill (`<= 2 KiB` summary) for a `.md`, `.svg`, `.pdf`, or `.rs` artifact, or switches between `Review`, `File`, `Terminal`, and `Browser`.
* **Then**: The right Tool Pane opens or switches in `<16 ms` p99 at the exact file line, diff hunk, or terminal anchor. `.md` and `.svg` offer an inline Source/Preview toggle inside `File`; PDF and untrusted SVG tiles decode inside `srx-webview` without blocking the UI thread. Pin Lock prevents subsequent agent tool calls from hijacking the active pane, surfacing updates as inline pills and rail badges unless the user enables `Follow Agent`.

### CUJ 3: Blocking Security Approval Outside the Tool Pane

* **Given**: The right Tool Pane is closed or pinned to `File`, and an agent requests a policy-gated command or write.
* **When**: `srxd` emits a pending `Cedar` approval event.
* **Then**: A non-stealing top-bar indicator alerts the user without stealing keyboard focus. Triggering `safety.approvals` opens the plain-English `Approvals` overlay displaying an immutable content-hashed payload. Pressing `Esc` never approves or dismisses the gate; only explicit Allow, Deny, or Minimize changes state.

### CUJ 4: Lossless Escalation to `IdeMode` and Back

* **Given**: A user has an active `Terminal` PTY session, unsaved `File` edits (`hotexit` `UndoTree`), and reviewed diff hunks (`INV-SURF-17`) inside the 2+1 shell.
* **When**: The user invokes `workbench.toggle_ide_mode`, inspects code beside a terminal, and toggles back to the 2+1 preset.
* **Then**: Both presets project the exact same persistent store entities. Cursor positions, PTY scrollback, unsaved edits, and review annotations survive round-trips with zero data loss, and closing `IdeMode` releases its boxed layout extras.

### CUJ 5: Cross-Surface Native Subset Projection

* **Given**: One `srxd` session accessed from TUI (`srx-tui`), Web (`srx-web`), Mobile (`srx-mobile`), and TV Kiosk (`--kiosk-tv`).
* **When**: The user opens the session on each surface.
* **Then**: TUI opens a non-blocking contextual right slot for `Review`, `File`, and `Terminal`; Web-SSR switches pre-rendered tabs in `<16 ms` with `0 B JS` via CSS `:has(#id:checked)` and serves server-rasterized PNG/WebP previews while routing live editing to the opt-in WASM island; Mobile receives compressed `<= 512 KiB` media and diff/approval actions over frozen C-ABI v1; TV Kiosk stays strictly read-only at 10-foot scale.

## Technical Plan (Architecture)

### 1. System Topology and Data Flow

The desktop shell runs strictly as a thin, non-blocking GPU presenter over a single persistent background daemon actor and one reused isolated worker (`srx-webview`). All surfaces share one headless state and capability contract in `srx-kit`.

```mermaid
flowchart TD
    Daemon["srxd Daemon (Headless, under 50 MB Idle RSS)"]
    Worker["Zero-Tokio Persistent DaemonWorker (Epoch-Fenced, 0 Hz Idle)"]
    Store["WorkbenchStore (srx-kit ToolPaneKind + SurfaceCapabilities)"]
    Webview["Isolated srx-webview Worker (Browser, hayro PDF, resvg SVG, 64 MiB Cap)"]
    Chrome["ChromeEntity (TopBar, Status, Non-Stealing Approval Indicator)"]
    Rail["LeftRailEntity (Worktrees, Threads, Tasks, Schedules)"]
    Chat["ChatCanvasEntity (Structured ThreadCards, 2 KiB Inline Pills)"]
    Tool["ToolPaneEntity (1 Mounted Tool: Review, File, Terminal, Browser)"]
    Ide["Lazy Boxed IdeWorkbenchState (Lossless Reversible Preset)"]
    Approvals["Independent Approvals Overlay (Content-Hashed Payload, Esc-Blocked)"]

    Daemon <-->|"Persistent UDS + Push Wakeups"| Worker
    Worker -->|"Coalesced Arc Snapshots"| Store
    Store --> Chrome
    Store --> Rail
    Store --> Chat
    Store --> Tool
    Store -.->|"Optional Preset"| Ide
    Store --> Approvals
    Tool <-->|"Confined Path Input + Binary PNG/WebP UDS Frames"| Webview
```

### 2. Canonical 4-Tool Taxonomy and 36-to-4 Disposition Matrix

`crates/srx-kit/src/types.rs` defines one canonical `ToolPaneKind` enum outside `#[cfg(feature = "editor")]` so Desktop, TUI, Web (`wasm32`), and Mobile (`srx-mobile`) share the exact same type:

* `ToolPaneKind::Review` (`"review"`): unified diff hunks, risk sort, hash-anchored inline comments, `ChangeId` Agent Blame, accept/undo (`INV-SURF-17`).
* `ToolPaneKind::File` (`"file"`): MIME-dispatched artifact editor and viewer — source code read/edit/jump (`LinearSecretMatcher` redaction), inline Source/Preview toggle for `.md` and `.svg`, native PNG/JPEG/WebP preview, bounded PDF page preview via `srx-webview`, and confirmed `srx-media://` audio/video handoff.
* `ToolPaneKind::Terminal` (`"terminal"`): `alacritty_terminal` PTY deck painted by one custom batched GPUI `Element`.
* `ToolPaneKind::Browser` (`"browser"`): isolated `srx-webview` with `@eN` DOM refs and vault domain blocking.

All 36 legacy tabs and duplicate enums are deleted in Phase 2 per this exact disposition map:

| Legacy Source | Legacy Variants | Target Destination |
| :--- | :--- | :--- |
| `DesktopTab` (15) | `Chat`, `Sessions` | Default `ChatCanvasEntity` + `LeftRailEntity` |
| `DesktopTab` (15) | `Editor`, `Preview` | `ToolPaneKind::File` (inline Source/Preview toggle) |
| `DesktopTab` (15) | `Diff` | `ToolPaneKind::Review` |
| `DesktopTab` (15) | `Browser` | `ToolPaneKind::Browser` |
| `DesktopTab` (15) | `Schedules` | `LeftRailEntity` (Tasks & Schedules section) |
| `DesktopTab` (15) | `Approvals` | Independent `Approvals` overlay (`safety.approvals`) |
| `DesktopTab` (15) | `Settings`, `Pairing`, `Report`, `Plugins` | `Settings` modal (`system.settings`), Pairing in Trust Plane, Report in Command Palette |
| `DesktopTab` (15) | `Board`, `Roadmap`, `Proposals` | Command Palette -> lossless auto-escalation into `IdeMode` |
| `InspectorTab` (8) | `Approvals`, `Diff`, `Plugins`, `Agents` | `Approvals` overlay / `Review` / `Settings` / `LeftRailEntity` |
| `InspectorTab` (8) | `Plan`, `Debug`, `Tests`, `Notebooks` | Command Palette -> lossless auto-escalation into `IdeMode` |
| `BottomDrawerTab` (6) | `Terminal` | `ToolPaneKind::Terminal` |
| `BottomDrawerTab` (6) | `Tasks`, `Processes` | `LeftRailEntity` + inline chat pills |
| `BottomDrawerTab` (6) | `Problems`, `Output`, `DebugConsole` | `IdeMode` drawer preset |
| `AuxPaneTab` (7) | `Subagents`, `BackgroundTasks`, `Artifacts`, `FilesChanged`, `Terminals`, `McpApps`, `Browser` | Deleted; superseded by `LeftRailEntity` + `ToolPaneKind` + live plugin slots |
| Hidden Duplicates | `srx_kit::workbench::BottomPanelTab`, `workspace_layout::DockPanelKind`, 3 `SettingsSection` enums | Deleted; unified into one `SettingsSection` and one `WorkbenchLayoutV2` |

### 3. Non-Blocking Cold Boot and Event-Driven `DaemonWorker` IPC

1. **Zero-I/O Frame 0 (`<150 ms` cold start):**
   * `run_native_window_with_morph_level` opens the GPUI window immediately with `DesktopFontProfile::SystemNative` and cached `workbench-layout.v2.json`.
   * Sidecar font verification (`register_verified_sidecar_fonts`), initial `shell.sync_daemon()`, `workspace.rescan()`, and initial PTY attach move off the main thread onto background tasks triggered after Frame 0 paints.
   * `SharbhDesktopView::with_workspace` boots into `WorkspaceMode::ThreadFirst` (`LeftRail` + `ChatCanvas`, `ToolPane` closed), never `DesktopTab::Board`.
2. **Upgraded Zero-`tokio` `DaemonWorker` (`crates/srx-ui/src/daemon.rs`):**
   * Export and wire one persistent background UDS worker thread owned by `WorkbenchStore` (zero `tokio` runtime in `srx-ui`).
   * Route every desktop RPC (`DesktopLiveAction`, `oc_*`, `delta_*`, `plugins`, `antigravity`, `SESSION_WRITE`, `SESSION_RESIZE`) through a bounded command channel (`capacity = 256`) with request coalescing for periodic refreshes and debounced resizes.
   * Attach a monotonic `(worktree_epoch, request_id)` fence to every request. Discard responses whose `worktree_epoch` does not match the active worktree so slow diffs or PTY reads never clobber newer state.
   * Wake GPUI via an event-driven async notifier (`0 Hz` dormant wakeups when no daemon events arrive; remove the 50 ms `start_live_stream_loop` polling timer).
   * Replace blocking `handle.join()` in `DaemonWorker::Drop` with an atomic shutdown signal plus bounded non-blocking close so window exit never stalls.
   * Enforce a debug/test-mode thread-ID guard in `LocalRpcClient` that increments `ui.ipc.main_thread_calls_total` and panics if invoked on the GPUI main thread.
   * Keep `crates/srx-ui/src/shm.rs` (`PackedViewportFrameV1`) and dual-lane UDS separation strictly as a Phase 3+ contingency if profiling shows PTY bursts delaying interactive RPCs on one persistent socket.

### 4. Four-Entity GPUI Shell, Single Layout Tree, Focus Lock, and Action IDs

* **Four coarse `PartRegion` entities:** Decompose `SharbhDesktopView` into `ChromeEntity`, `LeftRailEntity`, `ChatCanvasEntity`, and `ToolPaneEntity`, gated by `srx_kit::PartViewHost::flush_dirty` and `RenderGuard`. Each entity owns its own GPUI `FocusHandle` and repaints independently on dirty notifications (`<8 ms` p99 at 120 Hz).
* **Single mounted tool, persistent backing state:** `ToolPaneEntity` mounts only the 1 currently selected tool view and releases decoded image GPU textures when collapsed. Persistent backing state (`terminal_emulators`, `DiffReviewController` / `INV-SURF-17`, `hotexit` `UndoTree`, and browser profile handles) stays in `WorkbenchStore` so tool switching and collapse never drop user work.
* **Single composable layout tree with lazy `IdeMode`:** Both the 2+1 default and `IdeMode` project one layout tree. `IdeMode` stores extra split/panel controllers in `Option<Box<IdeWorkbenchState>>` (zero heap allocation in 2-pane mode). Invoking a demoted tool (`Debug`, `Tests`, `Notebooks`, `Plan DAG`) from `workbench.command_palette` auto-escalates losslessly into `IdeMode` focused on that tool, with a 1-click return chip and `workbench.toggle_ide_mode` reversing the preset intact.
* **Pin Lock and bounded inline chat pills:** Every agent tool event emits an inline chat pill (`<= 2 KiB` summary text + content-addressed `blake3` artifact handle in `srxd`), preventing 40k-token stdout or DOM dumps from flooding LLM context. Once the user opens the right pane, **Pin Lock** activates by default: agent activity updates inline pills and compact rail badges without stealing focus unless the user explicitly toggles `Follow Agent`.
* **Independent `Approvals` overlay:** Pending `Cedar` approvals never depend on the right Tool Pane. They appear in a non-stealing top-bar indicator and open one plain-English `Approvals` overlay rendering an immutable, content-hashed payload (`Esc` strictly blocked; explicit Allow, Deny, or Minimize only).
* **Platform-safe Semantic Action IDs:** Decouple core workbench navigation from hardcoded OS chords:

| Semantic Action ID | macOS Default | Linux / Windows Default | TUI Default |
| :--- | :--- | :--- | :--- |
| `workbench.command_palette` | `Cmd+K` | `Ctrl+K` (outside PTY) / `Ctrl+Shift+K` | `Ctrl+K` |
| `workbench.toggle_ide_mode` | `Cmd+Shift+M` | `Ctrl+Shift+M` | `:ide` |
| `workbench.toggle_rail` | `Cmd+B` | `Ctrl+B` (outside PTY) / `Ctrl+Shift+B` | `Ctrl+X o` |
| `workbench.tool.{review,file,terminal,browser}` | `Cmd+1..4` | `Ctrl+Shift+1..4` | `1..4` (tool focus) |
| `safety.approvals` | `Cmd+Shift+A` | `Ctrl+Shift+A` | `Ctrl+X a` |
| `system.settings` | `Cmd+,` | `Ctrl+,` | `:settings` |

### 5. Fast Terminal Element, Single-Pass Syntax, and Pure-Rust Media Pipeline

1. **Batched `alacritty_terminal` GPUI `Element` (`crates/srx-ui/src/gpui/pty.rs`):**
   * Remove duplicate `session_output` and `session_scrollbacks` strings from `SharbhDesktopView`; read directly from `TerminalScreen` (`alacritty_terminal`).
   * Paint the grid inside one custom GPUI `Element` (`window.paint_quad` for cell backgrounds + row-dirty cached `ShapedLine` runs using real `TextSystem` advance metrics for CJK and Nerd Font PUA alignment).
   * Remove synchronous `resize_selected_session` from canvas prepaint; dispatch debounced (`50 ms`) async `CMD_SESSION_RESIZE` requests to `DaemonWorker` outside prepaint.
   * Preserve `ime_state` cursor-rect reporting, `OSC 52` drop, BiDi stripping, `Osc8LinkGuard`, and `DropPasteGuard::sanitize_text`.
2. **Single-pass syntax tokens (`crates/srx-ui/src/gpui/code.rs`):**
   * Read precomputed spans directly from `doc.token_store` (already populated by `EditorDocument::refresh_derived` in `workspace.rs:514-580`) and remove redundant per-paint `crate::syntax::tokenize_line` calls.
3. **Pure-Rust permissive media pipeline (`srx-webview` + `srx-ui`):**
   * Extend `classify_extension` (`crates/srx-ui/src/workspace.rs:161-192`) to classify `.svg` as dual-mode source/preview media and `.mp3`, `.wav`, `.flac`, `.ogg`, `.mp4`, `.webm`, `.mov` as external-handoff media.
   * **Raster images (PNG/JPEG/WebP):** Decode locally via `image = { version = "0.25", default-features = false, features = ["png", "jpeg", "webp"] }` with `image::Limits` (`<= 4096x4096`, `<= 64 MiB` alloc) after existing `DropPasteGuard::sanitize_image` EXIF stripping, stored in a hard-capped `<= 32 MiB` GPU texture LRU evicted on `ToolPane` close or `UiPressurePush`.
   * **PDF (`hayro`) and untrusted SVG (`resvg >= 0.45`) inside `srx-webview`:**
     * Keep `hayro` (`Apache-2.0 OR MIT`) strictly in `crates/srx-webview/Cargo.toml` and replace the synthetic gray-stripe placeholder in `crates/srx-webview/src/pdf.rs:198-235`.
     * Add `resvg >= 0.45` (`Apache-2.0 OR MIT`, `default-features = false`, no system font scan, `<image href>` external fetch blocked) in `crates/srx-webview/Cargo.toml` and add explicit `resvg:<0.45.0` and `usvg:<0.45.0` bans to `deny.toml`.
     * Upgrade `crates/srx-webview/src/ipc.rs` with a length-prefixed binary response frame (`<= 2 MiB` desktop cap, `<= 512 KiB` mobile preset) carrying compressed PNG/WebP viewport tiles. Requests pass confined workspace paths/FDs (`RenderPdfTile`, `RenderSvgTile`) instead of raw `pdf_bytes: Vec<u8>` over NDJSON, staying 100% `#![forbid(unsafe_code)]`.
     * Enforce `RLIMIT_AS 64 MiB`, `500 ms`/page render timeout, zero network, and 30 s idle reap on `srx-webview`.
   * **Audio/Video handoff:** Require explicit user confirmation before launching isolated `srx-webview` or the OS default player using existing HMAC-scoped `srx-media://` grants (`crates/srx-ui/src/media.rs`).
   * **Plugin `UiSlotTree` guardrails:** Cap plugin UI slot updates at `<= 10 Hz`, `<= 256` nodes, and `<= 64 KiB`, and hard-pause pushes while the slot is hidden.

### 6. Additive Persistence, `SurfaceCapabilities` Matrix, and Observability

* **Additive `workbench-layout.v2.json` (`crates/srx-ui/src/state.rs`):**
  * Leave `ui-state.v1.json` and `workbench-layout.v1.json` untouched (`#[serde(deny_unknown_fields)]`) so rolling back to older binaries restores prior layouts cleanly.
  * Persist `WorkbenchLayoutV2` (`schema_ver = 2`, `0o600`, `O_NOFOLLOW`, `.bak` rotation) storing `workspace_mode` (`thread_first | ide_mode`), `rail_collapsed`, `rail_width_px`, `tool_pane_open`, `tool_pane_width_px`, `active_tool` (`review | file | terminal | browser`), `pin_lock`, and optional `ide_split_ratio`.
  * On first boot without `v2`, perform a one-way import from `workbench-layout.v1.json` mapping `"diff"` -> `Review`, `"terminal"` -> `Terminal`, and other legacy slugs to closed 2-pane default.
* **Machine-readable `SurfaceCapabilities` matrix (`crates/srx-kit`):**

| Surface | Shell Geometry | `Review` | `File` (Code / MD / Img / PDF) | `Terminal` | `Browser` | Transport / ABI Rule |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Desktop (`srx-ui`)** | 2+1 + `IdeMode` | Native | Native (PDF/SVG via `srx-webview`) | Native (120 Hz) | Native (`srx-webview`) | Persistent UDS + binary PNG/WebP |
| **TUI (`srx-tui`)** | 2+1 / Mini | Native | Projected (text/MD; binary omitted) | Native | Omitted (URL copy) | Non-blocking `DaemonBridge` |
| **Web-SSR (`srx-web` `0 B JS`)** | 2+1 CSS Radio | Native (SSR) | Projected (server-side PNG/WebP `<img>`) | ReadOnly tail | Projected snapshot | `0 B JS`, `:has(#id:checked)` `<16 ms` |
| **Web-WASM (opt-in island)** | Embedded editor/term | Native | Native (code edit) | Native (WS) | Projected | `<= 1.5–2.0 MiB` gzip, zero `hayro`/`resvg`/`image` in `wasm32` |
| **Mobile (`srx-mobile`)** | Stacked sheets | Native | Projected (`<= 512 KiB` PNG/WebP) | ReadOnly tail | Omitted (handoff) | Frozen C-ABI v1, append-only `postcard` variants |
| **Tablet** | 2-pane split | Native | Projected (`<= 512 KiB` PNG/WebP) | Projected | Omitted (handoff) | Frozen C-ABI v1 + hardware keyboard |
| **TV-Kiosk (`--kiosk-tv`)** | Wallboard grid | ReadOnly | Omitted | Omitted | Omitted | `INV-SURF-10` read-only, 2 Hz max |

* **Pure-Rust `.srxcap` SLO Telemetry (Phase 0):**
  * Record `ui.boot.phase_ms` (`window_open`, `frame0_paint`, `bg_font_verify`, `bg_daemon_sync`, `bg_workspace_scan`), `ui.frame.paint_us{active_tool}`, `ui.pane.switch_us{from,to}`, `ipc.queue_depth`, `ipc.dropped_coalesced_total`, `ui.ipc.main_thread_calls_total`, `media.cache_bytes`, and `pdf_worker.rss_bytes` inside `SrxCapRing` and `/report` diagnostics, tagged with `layout_schema_ver`, `surface_kind`, and `abi_version`.

## Alternatives Considered

### Alternative A: Keep All 7 Tools as Separate Right-Pane Tabs

* **Pros:** Exposes `Media`, `Plugins`, and `Tasks` as explicit top-level buttons in the contextual right Tool Pane.
* **Cons:** Splits `.md`, `.svg`, and images across `File` and `Media`, leaks global `Plugins` administration into a task-scoped pane, and duplicates Left Rail session and run state in `Tasks`.
* **Reason for Rejection:** Rejected by author: folding media into `File`, moving `Plugins` to Settings (except live `UiSlotTree` slots), and hosting `Tasks` in the Left Rail plus inline pills removes routing ambiguity and tab bloat.

### Alternative B: Enforce `<50 MB` Idle RSS on `srx-ui` (or Tear Down GPU Contexts on Idle)

* **Pros:** Applies one uniform `<50 MB` headline memory ceiling to both `srxd` and `srx-ui`.
* **Cons:** Metal, Wayland, and Direct3D swapchains plus shader caches and glyph atlases use `60–120+ MB` baseline (`design/roadmap.md:131` budgets `srx-ui` at `<= 180 MiB` PSS). Tearing down GPU contexts on idle breaks `<16 ms` pane switching.
* **Reason for Rejection:** Rejected by author: process-scoped caps (`srxd < 50 MB`, `srx-ui <= 150–180 MiB` PSS, `srx-webview <= 64 MiB` active / `0 B` reaped) match hardware physics without regressing wake latency.

### Alternative C: Spawn a Separate `srx-media-worker` Binary

* **Pros:** Isolates PDF and SVG rasterization from the Browser profile process.
* **Cons:** Duplicates the out-of-process UDS IPC stack already built in `crates/srx-webview`, adds another release binary to sign and ship, and pays extra process spawn overhead.
* **Reason for Rejection:** Rejected by author: reusing `srx-webview` with strict `RLIMIT_AS 64 MiB`, `500 ms` timeouts, and 30 s idle reap achieves process isolation without duplicate infrastructure.

### Alternative D: Transfer PDF/SVG Tiles via Temp RGBA8 Files or OS Shared-Memory Ring

* **Pros:** Avoids ~3–6 ms PNG/WebP encode and decode on large desktop pages.
* **Cons:** Temporary files add disk I/O and orphan cleanup on worker crashes; an OS SHM RGBA8 ring (`memfd`/`shm_open`) expands the `unsafe` FFI surface in `srx-sys` and requires per-OS sandbox exceptions. Both still need a second PNG/WebP compression path for `srx-web` and `srx-mobile`.
* **Reason for Rejection:** Rejected by author: length-prefixed binary PNG/WebP frames over `srx-webview` UDS stay 100% `#![forbid(unsafe_code)]` and serve Desktop, Web-SSR (`img-src 'self'`), and Mobile (`<= 512 KiB` C-ABI v1) through one wire format.

### Alternative E: Host Demoted Tools as a Transient 5th Sheet in the Right Tool Pane

* **Pros:** Avoids switching from 2+1 geometry to `IdeMode` when a user invokes `Debug`, `Tests`, `Notebooks`, or `Plan DAG` from the Command Palette.
* **Cons:** Adds a 5th transient host state to `ToolPaneEntity` and cramps multi-panel tools (`Debug` stack, variables, console) into one narrow column.
* **Reason for Rejection:** Rejected by author: lossless auto-escalation into `IdeMode` with a 1-click return chip keeps `ToolPaneKind` strictly at four tools and preserves full layout ergonomics for heavy tools.

### Alternative F: Use `mupdf`, `poppler`, `pdfium`, or `resvg < 0.45` for PDF and SVG

* **Pros:** Mature third-party PDF and SVG rendering libraries.
* **Cons:** `mupdf` (`AGPL`), `poppler` (`GPL`), and `resvg < 0.45` / `usvg < 0.45` (`MPL-2.0`) violate Sharbh's license allowlist (`deny.toml`, `ADR-0019`). `pdfium` introduces a 15–30 MB unsafe C++ runtime.
* **Reason for Rejection:** Rejected by license and pure-Rust policy: pure-Rust `hayro` and `resvg >= 0.45` (`Apache-2.0 OR MIT`) plus bounded `image` satisfy `cargo deny check --all-features`.

### Alternative G: Retain Legacy Tab Enums Behind a Permanent Strangler Facade

* **Pros:** Preserves every existing `DesktopTab`, `InspectorTab`, `BottomDrawerTab`, and `AuxPaneTab` variant without updating legacy tests.
* **Cons:** Wave 1–2 facades grew `gpui_app.rs` to 11,757 lines. Keeping old enums creates 43 competing tabs and forces dual maintenance across two layout engines.
* **Reason for Rejection:** Rejected by author: hard deletion in Phase 2 is required to eliminate tab sprawl and keep `gpui_app.rs` thin.

### Alternative H: Mirror 7-Tool Layout 1:1 Across All Surfaces in One Lockstep Wave

* **Pros:** Delivers simultaneous feature cutover on Desktop, TUI, Web, and Mobile.
* **Cons:** `0 B JS` Web SSR, `Ratatui` TUI, `1 MiB` frozen C-ABI Mobile, Tablet, and read-only TV Kiosk have incompatible physical bounds; lockstep delivery multiplies scope by 5x before Desktop SLOs are proven.
* **Reason for Rejection:** Rejected by author: Desktop ships first (Phases 0–3), followed by `SurfaceCapabilities` native-subset projections in Phase 4.

### Alternative I: Add `tokio` to `srx-ui` or Build Dual-Lane UDS Before Profiling

* **Pros:** Preemptively separates bulk and interactive UDS traffic using familiar async Rust primitives.
* **Cons:** Adding `tokio` duplicates GPUI's native executor and inflates RSS; dual-lane IPC introduces cross-lane causal ordering complexity before measuring a single persistent socket.
* **Reason for Rejection:** Rejected by technical evaluation: upgrading the existing zero-`tokio` `DaemonWorker` into one persistent event-driven socket eliminates today's per-click reconnect stalls; dual lanes or `shm.rs` PTY viewports activate only if Phase 3 profiling proves head-of-line blocking.

### Alternative J: Ship a JavaScript SPA Bundle in `srx-web`

* **Pros:** Simplifies stateful client-side tab switching and live terminal streaming on Web.
* **Cons:** Violates `srx-web`'s strict `0 B JS` SSR security boundary and `DOCUMENT_CSP`.
* **Reason for Rejection:** Rejected by security posture: pure-CSS `:has(#id:checked)` handles `<16 ms` local switching for pre-rendered tabs while interactive editing stays confined to the opt-in WASM island.

--------------------------------------------------------------------------------

## Non-Functional Requirements

### Security and Privacy
* **Fail-closed approval isolation (`VER-SURF-27`):** Pending `Cedar` approvals stay permanently outside the contextual Tool Pane, render immutable content-hashed payloads, block `Esc` dismissal, and never share state with transient tool switches.
* **Untrusted media confinement:** `srx-webview` decodes PDFs (`hayro`) and untrusted SVGs (`resvg >= 0.45`, `default-features = false`, external `<image href>` blocked) under `RLIMIT_AS 64 MiB`, `500 ms` render timeout, zero network egress, and 30 s idle reap. Local raster images enforce `DropPasteGuard::sanitize_image` (EXIF strip) and `image::Limits` (`<= 4096x4096`, `<= 64 MiB` alloc). Audio/video handoffs require explicit user confirmation and HMAC-scoped `srx-media://` capability grants.
* **Secret redaction and read-only kiosk lock:** `File` applies `LinearSecretMatcher` redaction; `.srxcap` telemetry scrubs secrets before write; `--kiosk-tv` (`INV-SURF-10`) stays strictly read-only at 2 Hz max.
* **Pure-Rust license hygiene (`ADR-0019`):** `#![forbid(unsafe_code)]`, `unwrap_used = "deny"`, `expect_used = "deny"`, `await_holding_lock = "deny"`, explicit `resvg:<0.45.0` and `usvg:<0.45.0` bans in `deny.toml`, and green `cargo deny check --all-features`.

### Performance, Latency, and Token Budgets
* **Desktop SLOs:** `<150 ms` cold start to Frame 0, `0` UI-thread UDS RPCs (`ui.ipc.main_thread_calls_total == 0`), `0 Hz` dormant wakeups, `<8 ms` p99 input-to-paint (120 Hz), `<16 ms` p99 pane switch across all 4 tools.
* **Memory budgets:** `srxd < 50 MB` idle RSS; `srx-ui <= 150–180 MiB` PSS (`<= 5 MiB / 1,000 frames` leak slope per `INV-SURF-14`); decoded image LRU `<= 32 MiB` active (`0 B` when closed); `srx-webview <= 64 MiB` active (`0 B` after 30 s idle reap).
* **Token and plugin caps:** Inline chat pills carry `<= 2 KiB` (`~500 tokens`) plus a `blake3` handle; plugin `UiSlotTree` pushes cap at `<= 10 Hz`, `<= 256` nodes, `<= 64 KiB` and pause when hidden.
* **Web and Mobile caps:** `srx-web` default pages ship `0 B JS` (`<16 ms` CSS tab switch, `<100 ms` loopback SSR); opt-in WASM bundle stays `<= 1.5–2.0 MiB` gzip with zero media decoder linkage; `srx-mobile` stays within `MAX_FFI_FRAME_BYTES = 1 MiB` (`<= 512 KiB` compressed media).

### Rollout and Rollback
* **Additive layout schema:** Write `workbench-layout.v2.json` (`schema_ver = 2`, `0o600`, `O_NOFOLLOW`, `.bak` rotation) while keeping `workbench-layout.v1.json` and `ui-state.v1.json` untouched on disk so rolling back to an earlier binary restores the exact prior layout.
* **Frozen ABI continuity:** Keep `SRX_MOBILE_ABI_VERSION = 1` intact by appending new `postcard` variants only to the end of `MobileRequest`, `MobileResponse`, and `MobileEvent`.
* **Phased cutover:** Execute Phases 0 through 4 sequentially so tests stay green at every commit and legacy tab enums delete cleanly in Phase 2 after Phases 0–1 eliminate UI-thread blocking.

--------------------------------------------------------------------------------

### Additional Resources

* [Workbench Redesign RFC](./workbench.md)
* [Release Roadmap](./roadmap.md)
* [Cross-ADE Settings and Keybindings Matrix](./settings.md)
* [Adaptive Fidelity Morph Spec](./morph.md)
* [Clean-Room Icon Spec](./icons.md)
* [Surfaces Normative Spec](../specs/surfaces.md)

### Future Improvements

* **Zero-copy terminal SHM promotion:** Activate `crates/srx-ui/src/shm.rs` (`PackedViewportFrameV1`) or split `DaemonWorker` into Interactive and Bulk UDS lanes if Phase 3 profiling detects head-of-line blocking under >10 MB/s PTY bursts.
* **Incremental Tree-sitter viewport highlighting:** Replace `BoundedFallbackHighlighter` inside `doc.token_store` with incremental viewport-bounded Tree-sitter queries once Phase 3 single-pass highlighting lands.
* **Track B Prangri alignment:** Port the 4-tool `ToolPaneKind` and `SurfaceCapabilities` contract to `./prangri` once Track A passes Checkpoint `0D`.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

The implementation executes sequentially across five phases (Phases 0–4). Each phase leaves all workspace tests green and lands as atomic, SSH-signed commits. No production code appears in this plan; only file targets, type contracts, and verification gates are specified.

### Target Files to Create, Modify, or Delete

#### Phase 0: Observability, License Policy, and UI-Thread Guards

1. `deny.toml` (Modify)
   * **Type / Scope:** Supply-chain and license policy.
   * **Proposed Changes:** Add explicit version bans `resvg:<0.45.0` and `usvg:<0.45.0` (`MPL-2.0`). Add crate-scoped `Zlib` or `Unicode-3.0` exceptions if required by `hayro` or `resvg >= 0.45` transitive crates after running `cargo deny check --all-features`.
2. `NOTICE` (Modify)
   * **Type / Scope:** Third-party attribution ledger.
   * **Proposed Changes:** Add attribution entries for newly added permissive crates (`image`, `hayro`, `resvg`, and any scoped transitive exceptions).
3. `crates/srx-ui/src/shell.rs` (Modify)
   * **Type / Scope:** Telemetry ring (`SrxCapRing`).
   * **Proposed Changes:** Record `ui.boot.phase_ms` (`window_open`, `frame0_paint`, `bg_font_verify`, `bg_daemon_sync`, `bg_workspace_scan`), `ui.frame.paint_us{active_tool}`, `ui.pane.switch_us{from,to}`, `ipc.queue_depth`, `ipc.dropped_coalesced_total`, `ui.ipc.main_thread_calls_total`, `media.cache_bytes`, and `pdf_worker.rss_bytes`, tagged with `layout_schema_ver`, `surface_kind`, and `abi_version`.
4. `crates/srx-ui/src/daemon.rs` (Modify — Phase 0 guard + Phase 1 actor)
   * **Type / Scope:** Daemon IPC bridge and worker.
   * **Proposed Changes:** In Phase 0, add a debug/test-mode thread-ID guard inside `LocalRpcClient` that increments `ui.ipc.main_thread_calls_total` and panics if invoked on the registered GPUI main thread. In Phase 1, export and upgrade `DaemonWorker` into a single persistent zero-`tokio` background UDS actor with bounded queue (`capacity = 256`), request coalescing, monotonic `(worktree_epoch, request_id)` fencing, event-driven GPUI wakeup notifier (`0 Hz` dormant), non-blocking `Drop`, and full RPC dispatch covering `DesktopLiveAction`, `oc_*`, `delta_*`, `plugins`, `antigravity`, `SESSION_WRITE`, and `SESSION_RESIZE`.
5. `crates/srx-xtask/src/main.rs` (Modify)
   * **Type / Scope:** Pure-Rust automation and benchmark gate.
   * **Proposed Changes:** Add `cargo xtask bench workbench` to launch `srx-ui` against a deterministic fixture (2,048 files, 10k-line PTY scrollback, 512-hunk diff, 4 MiB image, multi-page PDF, valid SVG, and malicious SVG bomb) and assert `<150 ms` cold start, `0` UI-thread IPC calls, `<8 ms` p99 paint, `<16 ms` p99 4-tool switch, and process PSS/RSS limits.

#### Phase 1: Non-Blocking Cold Boot and Shared `srx-kit` Contract

6. `crates/srx-kit/src/types.rs` (Modify)
   * **Type / Scope:** Shared headless surface types (outside `#[cfg(feature = "editor")]`).
   * **Proposed Changes:** Define `ToolPaneKind` (`Review | File | Terminal | Browser`), `FocusLockMode` (`UserPinned | FollowAgent`), `SemanticActionId`, `SurfaceClass` (`Desktop | Tui | WebSsr | WebWasm | Mobile | Tablet | TvKiosk`), and `SurfaceCapabilities` matrix (`Native | Projected | ReadOnly | Omitted`). Unify `SettingsSection` into one enum. Delete `AuxPaneTab` in Phase 2 after Desktop cutover.
7. `crates/srx-kit/src/part.rs` (Modify)
   * **Type / Scope:** Region dirty-gating (`PartViewHost`).
   * **Proposed Changes:** Map `PartViewHost` visibility and dirty masks to the four coarse desktop entities (`Chrome`, `LeftRail`, `ChatCanvas`, `ToolPane`) while preserving `kiosk_tv` read-only masking (`INV-SURF-10`).
8. `crates/srx-kit/src/workbench.rs` & `crates/srx-kit/src/workspace_layout.rs` (Modify)
   * **Type / Scope:** Layout state models.
   * **Proposed Changes:** Delete redundant `BottomPanelTab` and `DockPanelKind` enums and represent 2+1 default and `IdeMode` as reversible presets over one composable layout tree.
9. `crates/srx-kit/src/lib.rs` (Modify)
   * **Type / Scope:** Crate re-exports.
   * **Proposed Changes:** Re-export `ToolPaneKind`, `FocusLockMode`, `SemanticActionId`, `SurfaceClass`, and `SurfaceCapabilities`.
10. `crates/srx-ui/src/state.rs` (Modify)
    * **Type / Scope:** Persisted layout storage.
    * **Proposed Changes:** Keep `WorkbenchLayoutV1` (`workbench-layout.v1.json`) read-only and untouched for rollback. Add `WorkbenchLayoutV2` (`workbench-layout.v2.json`, `schema_ver = 2`, `0o600`, `O_NOFOLLOW`, `.bak` rotation) with deterministic one-way import from `v1` and finite clamping for geometry fields.
11. `crates/srx-ui/src/store.rs` (Create)
    * **Type / Scope:** Persistent desktop state owner (`WorkbenchStore`).
    * **Proposed Changes:** Own `DaemonWorker`, `WorkbenchLayoutV2`, `PartViewHost`, active `ToolPaneKind`, `FocusLockMode`, lazy-boxed `Option<Box<IdeWorkbenchState>>`, `terminal_emulators`, `DiffReviewController` (`INV-SURF-17`), `hotexit` `UndoTree`, and `srx-webview` browser profile handles so collapsing or switching tools never drops state.
12. `crates/srx-ui/src/lib.rs` & `crates/srx-ui/src/main.rs` (Modify)
    * **Type / Scope:** Crate exports and CLI benchmark runner.
    * **Proposed Changes:** Export `DaemonWorker` and `WorkbenchStore`; wire `--headless-bench` to record `.srxcap` boot, paint, switch, and memory metrics.

#### Phase 2: Four-Entity GPUI Split, 4-Tool Cutover, and Legacy Tab Hard Deletion

13. `crates/srx-ui/src/gpui_app.rs` (Modify)
    * **Type / Scope:** Native GPUI root shell coordinator.
    * **Proposed Changes:** Defer `register_verified_sidecar_fonts`, `shell.sync_daemon()`, `workspace.rescan()`, and `bootstrap_interactive_window` off the UI thread post-Frame-0. Boot into `WorkspaceMode::ThreadFirst` (`LeftRail` + `ChatCanvas`, `ToolPane` closed). Remove `start_live_stream_loop` polling timer, remove duplicate `session_output` and `session_scrollbacks`, and route all click/key handlers to `DaemonWorker`. Hard-delete `InspectorTab`, `BottomDrawerTab`, duplicate `SettingsSection`, and legacy `DesktopTab` center-stage render methods (`~4,000` LOC), retaining only thin coordinator wiring to the four coarse GPUI entities.
14. `crates/srx-ui/src/gpui/mod.rs` (Modify)
    * **Type / Scope:** GPUI presenter module index.
    * **Proposed Changes:** Register `tool_pane.rs` and the four coarse entity constructors (`ChromeEntity`, `LeftRailEntity`, `ChatCanvasEntity`, `ToolPaneEntity`); remove `inspector.rs` module declaration.
15. `crates/srx-ui/src/gpui/chrome.rs` (Modify)
    * **Type / Scope:** `ChromeEntity` presenter.
    * **Proposed Changes:** Render top bar, non-stealing approval indicator (`safety.approvals`), `IdeMode` 1-click return chip, and platform-adapted `SemanticActionId` tooltips.
16. `crates/srx-ui/src/gpui/rail.rs` (Modify)
    * **Type / Scope:** `LeftRailEntity` presenter.
    * **Proposed Changes:** Host worktrees, threads, subagents, running background commands, and cron/one-shot schedules in one collapsible left rail with unread badges.
17. `crates/srx-ui/src/gpui/thread.rs` (Modify)
    * **Type / Scope:** `ChatCanvasEntity` presenter.
    * **Proposed Changes:** Render structured `ThreadCard` items and bounded inline tool pills (`<= 2 KiB` summary + `blake3` handle) that open `ToolPaneEntity` anchored to the exact file line, diff hunk, terminal session, or browser URL.
18. `crates/srx-ui/src/gpui/tool_pane.rs` (Create)
    * **Type / Scope:** `ToolPaneEntity` presenter.
    * **Proposed Changes:** Mount strictly the 1 active view (`Review | File | Terminal | Browser`), manage Pin Lock vs opt-in `Follow Agent`, render unread activity badges on inactive tool buttons, provide inline Source/Preview toggle for `.md`/`.svg`, display decoded raster images and `srx-webview` PDF/SVG tiles, and present explicit confirmation before audio/video handoff.
19. `crates/srx-ui/src/gpui/inspector.rs` (Delete)
    * **Type / Scope:** Legacy 8-tab inspector presenter.
    * **Proposed Changes:** Delete file after moving diff-hunk review helpers into `gpui/tool_pane.rs` and approval helpers into `gpui/capsule.rs`.
20. `crates/srx-ui/src/gpui/capsule.rs` (Modify)
    * **Type / Scope:** Independent `Approvals` overlay.
    * **Proposed Changes:** Render plain-English `Approvals` overlay directly from an immutable content-hashed payload, strictly independent of `ToolPaneEntity`, blocking `Esc` and toggling via `safety.approvals` (`Mod+Shift+A`).
21. `crates/srx-ui/src/gpui/palette.rs` (Modify)
    * **Type / Scope:** Command Palette presenter.
    * **Proposed Changes:** Dispatch `SemanticActionId` actions and auto-escalate demoted tools (`Debug`, `Tests`, `Notebooks`, `Plan DAG`, `Board`, `Roadmap`, `Proposals`) losslessly into `IdeMode`.
22. `crates/srx-ui/src/gpui/plugins.rs` (Modify)
    * **Type / Scope:** Plugin Settings and live `UiSlotTree` host.
    * **Proposed Changes:** Move plugin lifecycle controls into the unified `Settings` modal and enforce `<= 10 Hz`, `<= 256` nodes, `<= 64 KiB`, and pause-when-hidden limits on live contextual plugin UI slots.
23. `crates/srx-ui/src/antigravity.rs` & `crates/srx-ui/src/opencode_desk.rs` (Modify)
    * **Type / Scope:** Workbench controller adapters.
    * **Proposed Changes:** Remove `AuxPaneTab` and `OpenCodeSettingsPage` duplication; delegate state mutations into `WorkbenchStore` and `DaemonWorker`.

#### Phase 3: Batched Terminal Canvas, Single-Pass Syntax, and Pure-Rust Media Pipeline

24. `crates/srx-ui/src/gpui/pty.rs` (Modify)
    * **Type / Scope:** `Terminal` tool presenter.
    * **Proposed Changes:** Replace per-row `div()`/`StyledText` loops with one custom GPUI `Element` (`paint_quad` + row-dirty cached `ShapedLine` using real `TextSystem` cell metrics for CJK and Nerd Font PUA alignment, `ime_state` cursor rect, `OSC 52` drop, `Osc8LinkGuard`). Extract legacy `BottomDrawerTab` chrome and dispatch debounced (`50 ms`) async `CMD_SESSION_RESIZE` via `DaemonWorker` outside prepaint.
25. `crates/srx-ui/src/gpui/code.rs` (Modify)
    * **Type / Scope:** `File` source code presenter.
    * **Proposed Changes:** Render syntax highlights directly from cached `doc.token_store` spans and remove duplicate per-paint `crate::syntax::tokenize_line` calls.
26. `crates/srx-ui/Cargo.toml` (Modify)
    * **Type / Scope:** Crate manifest.
    * **Proposed Changes:** Add `image = { version = "0.25", default-features = false, features = ["png", "jpeg", "webp"] }`. Keep `tokio`, `hayro`, and `resvg` strictly excluded from `srx-ui`.
27. `crates/srx-ui/src/workspace.rs`, `crates/srx-ui/src/security.rs`, `crates/srx-ui/src/media.rs` (Modify)
    * **Type / Scope:** File classification, bounded raster decoding, and A/V handoff.
    * **Proposed Changes:** Extend `classify_extension` for `.svg` and audio/video extensions; wire `image` decode under `image::Limits` (`<= 4096x4096`, `<= 64 MiB` alloc) with a `<= 32 MiB` GPU texture LRU evicted on close or `UiPressurePush`; gate `srx-media://` A/V external launches behind explicit user confirmation.
28. `crates/srx-webview/Cargo.toml` (Modify)
    * **Type / Scope:** Isolated worker manifest.
    * **Proposed Changes:** Add pure-Rust `hayro` (`Apache-2.0 OR MIT`), `resvg >= 0.45` (`Apache-2.0 OR MIT`, `default-features = false`), and minimal PNG/WebP encoding features.
29. `crates/srx-webview/src/pdf.rs` (Modify)
    * **Type / Scope:** Out-of-process PDF rasterizer.
    * **Proposed Changes:** Replace the synthetic stripe `paint_page_canvas` placeholder with bounded `hayro` CPU page rasterization encoding compressed PNG/WebP viewport tiles under `RLIMIT_AS 64 MiB` and `500 ms`/page timeout.
30. `crates/srx-webview/src/svg.rs` (Create)
    * **Type / Scope:** Out-of-process SVG rasterizer.
    * **Proposed Changes:** Rasterize untrusted SVGs via `resvg >= 0.45` (`default-features = false`, zero system font scan, external `<image href>` SSRF blocked) into compressed PNG/WebP viewport tiles under the same `64 MiB` / `500 ms` caps.
31. `crates/srx-webview/src/ipc.rs`, `crates/srx-webview/src/lib.rs`, `crates/srx-webview/src/main.rs` (Modify)
    * **Type / Scope:** Out-of-process worker IPC and lifecycle.
    * **Proposed Changes:** Add `RenderPdfTile` and `RenderSvgTile` requests accepting confined workspace paths/FDs (replacing raw `pdf_bytes: Vec<u8>` over NDJSON), add length-prefixed binary PNG/WebP response framing (`<= 2 MiB` desktop / `<= 512 KiB` mobile preset, `#![forbid(unsafe_code)]`), and enforce 30 s idle reap.

#### Phase 4: Cross-Surface `SurfaceCapabilities` Projections and Documentation

32. `crates/srx-tui/src/app.rs`, `crates/srx-tui/src/daemon.rs`, `crates/srx-tui/src/render.rs`, `crates/srx-tui/src/runtime.rs` (Modify)
    * **Type / Scope:** Terminal UI surface (`Ratatui`).
    * **Proposed Changes:** Replace the 3-way vertical right stack and `TUI_AUX_TABS` with a collapsible contextual right slot projected from `srx_kit::ToolPaneKind` (`Review`, `File`, `Terminal`) and route all ~20 unpooled `DaemonBridge` RPCs through a non-blocking background worker.
33. `crates/srx-web/src/ui.rs`, `crates/srx-web/src/server.rs`, `crates/srx-web/src/wasm_client.rs`, `crates/srx-web/src/csp.rs` (Modify)
    * **Type / Scope:** Web SSR (`0 B JS`) and opt-in WASM island.
    * **Proposed Changes:** Render the 4-tool contextual drawer via pure-CSS `:has(#id:checked)` radio tabs (`0 B JS`, `<16 ms` local flip), add a native-only (`#[cfg(not(target_arch = "wasm32"))]`) PNG/WebP media endpoint under `img-src 'self'` backed by `srx-webview`, and keep `hayro`/`resvg`/`image` strictly excluded from `wasm32` (`<= 1.5–2.0 MiB` gzip).
34. `crates/srx-mobile/src/types.rs`, `crates/srx-mobile/src/ffi.rs`, `crates/srx-mobile/src/frames.rs`, `app/apple/`, `app/android/` (Modify)
    * **Type / Scope:** Mobile and Tablet clients over frozen C-ABI v1.
    * **Proposed Changes:** Append `ToolPaneKind` projection and compressed media preview (`<= 512 KiB` PNG/WebP) variants strictly to the end of `MobileRequest`, `MobileResponse`, and `MobileEvent` (`SRX_MOBILE_ABI_VERSION = 1`), and project native stacked sheets (phone) and 2-pane splits (tablet) in SwiftUI and Jetpack Compose.
35. `crates/srx-ui/src/gpui/kiosk.rs` (Modify)
    * **Type / Scope:** TV Kiosk read-only wallboard (`--kiosk-tv`).
    * **Proposed Changes:** Enforce `SurfaceCapabilities::TvKiosk` (`Review` read-only, `File`/`Terminal`/`Browser` omitted, 2 Hz max, `INV-SURF-10`).
36. `crates/srx-ui/src/gpui/tests.rs`, `crates/srx-ui/tests/live_desktop.rs`, `crates/srx-ui/tests/antigravity_desktop.rs`, `crates/srx-ui/tests/gpui_headless_e2e.rs`, `crates/srx-ui/tests/tv_parity.rs`, `crates/srx-mobile/tests/abi_parity.rs`, `crates/srx-web/tests/e2e_live_daemon.rs`, `crates/srx-tui/tests/antigravity_live.rs` (Modify)
    * **Type / Scope:** Unit, headless GPUI, and live E2E test suites.
    * **Proposed Changes:** Migrate legacy tab assertions to `ToolPaneKind`, add `workbench-layout.v1 -> v2` migration/rollback/corrupt-`.bak` tests, add `LocalRpcClient` UI-thread panic assertions, add `hayro`/`resvg` binary IPC + SVG bomb rejection tests, and verify cross-surface `SurfaceCapabilities` invariants.
37. `design/README.md`, `design/workbench.md`, `specs/surfaces.md` (Modify)
    * **Type / Scope:** Technical design index and normative surface spec.
    * **Proposed Changes:** Register finalized design document in `design/README.md`, cross-link from `design/workbench.md`, and update `specs/surfaces.md` with `ToolPaneKind`, `SurfaceCapabilities`, and `workbench-layout.v2.json`.

### Verification Plan

* **Compilation and Static Linting:**
  * `cargo check --workspace --all-targets`
  * `cargo clippy -p srx-kit -p srx-ui -p srx-webview -p srx-tui -p srx-web -p srx-mobile --all-targets -- -D warnings`
  * `cargo clippy -p srx-ui --features gpui-native --lib -- -D warnings`
  * `cargo deny check --all-features` and `cargo xtask gui linked-libs`
* **Unit and Headless GPUI Tests:**
  * `cargo test -p srx-kit --all-features`
  * `cargo test -p srx-ui --lib --features gpui-headless` (layout `v1 -> v2` migration & rollback, 4-entity dirty gating, Pin Lock, `IdeMode` lossless round-trip, `Approvals` `Esc`-block, zero UI-thread IPC guard)
  * `cargo test -p srx-webview --all-targets` (`hayro` real PDF page raster, `resvg >= 0.45` SVG raster, SVG bomb / `<image href>` rejection, binary PNG/WebP framing, 30 s idle reap)
* **Live E2E and Cross-Surface Tests:**
  * `cargo test -p srx-ui --test live_desktop --test antigravity_desktop --test gpui_headless_e2e --test tv_parity`
  * `cargo test -p srx-tui --test antigravity_live`
  * `cargo test -p srx-web --lib --test e2e_live_daemon` (verifies `0 B JS` SSR, `DOCUMENT_CSP`, and WASM gzip budget)
  * `cargo test -p srx-mobile --lib --test abi_parity` (verifies frozen 8-symbol `SRX_MOBILE_ABI_VERSION = 1` and `<= 512 KiB` compressed media frames)
* **Performance and Memory SLO Gate:**
  * `cargo xtask bench workbench` asserting `<150 ms` cold start to Frame 0, `0` UI-thread UDS RPCs, `0 Hz` dormant wakeups, `<8 ms` p99 input-to-paint, `<16 ms` p99 4-tool switch, `srxd < 50 MB` RSS, `srx-ui <= 150–180 MiB` PSS (`<= 5 MiB / 1,000 frames` leak slope), and `srx-webview <= 64 MiB` active / `0 B` post-reap.
* **Documentation and Policy Sync:**
  * `cargo xtask docs sync && cargo xtask docs check`

--------------------------------------------------------------------------------

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Loop-Blinn curve rendering informs crisp GPU text and batched terminal output. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | UI toolkit survey motivates deleting competing tab taxonomies and shrinking `gpui_app.rs`. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Response-time thresholds ground the `<150 ms` cold start, `<8 ms` paint, and off-UI-thread `DaemonWorker`. |

--------------------------------------------------------------------------------

*Drafted with EGM*
