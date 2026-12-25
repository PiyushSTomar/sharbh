# Sharbh 0.1.0 Minimal OpenCode Surfaces and Isolated Internal Tools

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-25
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Desktop Workbench RFC](./workbench.md) | [Adaptive Fidelity Spec](./morph.md) | [Surfaces Spec](../specs/surfaces.md) | [Feature Freeze](../features/freeze.md) | [OpenCode Desktop Dossier](../dossiers/opencode-desktop/README.md) | [OpenCode Mobile Dossier](../dossiers/opencode-mobile/README.md)

---

> [!NOTE]
> **Single-authority shell reconciliation (2026-12-26):** [workbench.md](./workbench.md) Wave 3 is the single authority for shared resting-shell `PartRegion` topology, `workbench-layout.v2.json`, the `v0.1.0` `srx-webview` boundary ([ADR-0001](../adr/0001-ui.md)), `CapFlags::SHELL_DRAWER_V1 = 1 << 29`, disjoint opcodes `0x00C2..=0x00CD`, and `srx-mobile` `postcard` tail order. OpenCode-specific session workflows and parity details remain in this document.

## Overview

This design defines the minimal, session-first Desktop and Mobile surfaces for Sharbh `v0.1.0` Checkpoint `0I` (`FF-179`–`FF-186`). It refines [workbench.md](./workbench.md) Wave 2 (`WorkspaceMode::ThreadFirst <-> IdeFull`) and introduces five isolated internal tools: `Preview Browser`, `Review`, `Terminal`, `Media`, and `Open File`.

On Desktop, the default workspace replaces cluttered tab chrome with one six-region `PartRegion` canvas: collapsible left session and pin rail, focused center conversation and composer powered by `self.oc`, collapsible right `ToolDrawer`, `Cmd+J` bottom `TerminalDock`, and a permanent Zone 0 Approval Beacon (`Alt+A`). Secondary views (`Board`, `Roadmap`, `Proposals`, `ADE`, `Schedules`, `Plugins`, `Pairing`, `Report`) move behind `Cmd+K`, searchable `Cmd+,` Settings, and a `Focus` / `Workbench` mode switch (`WorkspaceMode::IdeFull` as an `O(1)` visibility preset over the same six entities).

On Mobile, the default shell replaces the nine-tab bar with a left session drawer, a first-run `Pair` CTA, a focused conversation screen, a Zone 0 Approval Beacon, and five session-bound chat-header sheets (`Review`, `Terminal`, `Open File`, `Media`, `Preview Browser`) fed by opt-in incremental SSE v2 and an append-only `libsrx_mobile` reducer. All core runtime code stays pure Rust (`Apache-2.0`, `#![forbid(unsafe_code)]`, zero WebKit/Chromium in core binaries, frozen 8-symbol `srx_mobile.h` C-ABI, and zero new workspace crates beyond the frozen `38` `v0.1.0` / `44` total partition).

## The Problem

Sharbh's OpenCode backend RPCs, provider catalog, and settings persistence already exist across `srxd`, `srx`, `srx-tui`, `srx-ui`, `srx-web`, `srx-relay`, and `srx-mobile`, yet the interactive Desktop and Mobile surfaces fail user expectations on minimalism, responsiveness, and internal tooling:

1. **Chrome sprawl and split-brain state:** `crates/srx-ui/src/gpui_app.rs` (`11,752` lines) carries `15` legacy `DesktopTab` variants, `8` `InspectorTab`s, and three disconnected chat state models (`self.ag` mock cards, live `self.oc` sessions, and `self.zed_agent`). On Mobile, `SharbhRootView.swift` and `SharbhApp.kt` expose `9` top-level tabs that overflow iOS's 5-tab bar into `"More"` and crowd Android bottom navigation.
2. **UI-thread blocking and repaint waste break native speed budgets:** Desktop startup runs font hashing, `12+` synchronous UDS RPCs (`shell.sync_daemon()`), a `2,048`-file workspace scan, and PTY spawn before Frame 0. Every OpenCode click, terminal keystroke (`CMD_SESSION_WRITE` + `CMD_SESSION_READ`), editor `Enter`, and terminal prepaint resize opens fresh blocking Unix sockets on the GPUI main thread (`DaemonWorker` is unused). Terminal rendering allocates per-row `div()`/`StyledText` objects while triplicating `10,000`-line scrollbacks across three fields (`~288 MiB` across `10` PTYs), `PartRegion` dirty tracking never skips clean panes, and `50 ms` polling prevents `Dormant0Hz` idling.
3. **Mobile polling storms and C-ABI drop risk:** `srx-relay`'s SSE handler fires `6-7` sequential blocking UDS connects per second per client (`build_snapshot`), omits `chat_sessions`, `chat_nodes`, `pinned_ids`, and `diff_comments`, and polls PTY WebSockets every `40 ms` (`155+` UDS connects/s at `5` clients). `Store.swift` never updates `lastSseEventId`, Android spawns uncancellable raw threads and renders unparsed terminal strings, `?token=` leaks credentials into query strings, and `libsrx_mobile`'s bounded `pop_front()` queue can silently drop `ApprovalReady` events during token bursts.
4. **Incomplete or unsafe internal tools:** `srx-webview` currently holds an SSRF/vault state machine with zero browser renderer and drops its spawned child process without supervision; `handle_browser_navigate` resolves DNS inside `srxd` and permits any host when `browser_allowlist` is empty; `srx-webview/src/pdf.rs` paints synthetic hash stripes; `srx-ui` lacks bounded image/SVG decoding and `"Open in..."` handoff; and `srxd`/`srx-relay` expose zero file-read or `206 Partial Content` media endpoints for Mobile.
5. **Unbound tool lifetimes and missing telemetry:** `ChatSessionRecord` has no `worktree_id`, `terminal_session_id`, or `browser_profile_id`; diff comments ignore `worktree_id`; hunk hashes are computed client-side; and no benchmark harness verifies cold start, session switch, keystroke latency, OS PSS, or `0 Hz` dormant wakeups.

## Goals

* **Minimal session-first chrome:** Ship one unified six-region `PartRegion` Desktop shell (`ThreadFirst` default + `IdeFull` `O(1)` preset, retired legacy `DesktopTab`s) and one drawer-plus-sheets Mobile shell (Left Session Drawer, First-Run `Pair` CTA, Focused Chat, Zone 0 Approval Beacon, and five chat-header sheets).
* **Verified native performance and memory budgets:**
  * Warm Desktop cold start to Frame 0 `< 100 ms` (`FF-176`; `srxd` startup `< 150 ms`).
  * Session switch paint `< 16 ms` (`< 4 ms` from warm MRU snapshots).
  * Terminal and composer keystroke-to-glass `< 8 ms` with zero synchronous UI-thread UDS IPC.
  * Uncapped VRR (`PacingTier::InteractiveNative { refresh_mhz }` per [morph.md](./morph.md)) active and `0` wakeups/min in `Dormant0Hz` idle.
  * Desktop OS PSS `<= 180 MiB` (`<= 16 MiB` active decoded media budget; `< 12 MiB` preemptible warm session cache) and `srxd` idle RSS `< 50 MB`.
* **Five isolated, session-aware internal tools:**
  * `Preview Browser`: lazy `Interop` sandboxed system Chromium/Edge/Brave (`0 B` boot RSS, `--remote-debugging-pipe`, fail-closed `LoopbackPreviewProxy`), Desktop `PackedRasterFrameV1` SHM ring, Mobile `2-5 FPS` (`<= 128 KiB`) binary WS frames, and `"Open in System Browser"`.
  * `Review`: lazy `CMD_WORKTREE_DIFF_SUMMARY` + per-file `CMD_WORKTREE_DIFF_FILE`, real unified/split views, canonical `srxd` hunk hashes, session/worktree-filtered inline comments, and drift-checked two-phase revert.
  * `Terminal`: batched GPUI `Element` (`alacritty_terminal`, `2,000`-line active scrollback, debounced `50-75 ms` resize) on Desktop; shared `libsrx_mobile` VT cell grid + quick keys on Mobile.
  * `Media`: unified `<= 10 MiB` cap; Desktop pure-Rust bounded raster (`PNG`/`JPEG`/`WebP`/static-`GIF`) + safe SVG subset in out-of-process worker with fail-closed OS `"Open in..."` for PDF/audio/video; Mobile OS-native `ImageIO`/`PDFKit`/`AVPlayer` and `Coil`/`PdfRenderer`/`Media3` over authenticated HTTP `206 Partial Content`.
  * `Open File`: single `srx-editor::EditorSession` (`BufferRev` CAS) quick-edit drawer with `"Open in Full Workbench"` and `"Open in..."` on Desktop; confined read-only syntax viewer + jump-to-line via `CMD_WORKSPACE_FILE_READ` on Mobile.
* **Incremental Mobile sync without breaking the frozen C-ABI:** Ship opt-in SSE v2 (`/api/v1/events?protocol=v2`) with push-driven `srx-relay` fanout, `Authorization: Bearer` headers, persisted P-256 device keys/nonces, and append-only `libsrx_mobile` delta/VT reducers with a non-droppable Control/Approval lane.
* **End-to-end observability and rollback safety:** Propagate 128-bit `trace_id`, supervise helper PIDs/stderr, persist new layout state additively in `workbench-layout.v2.json` (preserving `ui-state.v1.json` and `workbench-layout.v1.json`), and gate regressions with `cargo xtask bench surface --json`.

## Non-Goals

* Bundling WebKit, Chromium/CEF, `mupdf`, `ffmpeg`, `symphonia` (`MPL-2.0`), or `resvg`/`usvg` (`MPL-2.0`) inside core `srxd`, `srx-ui`, or `srx-web` binaries.
* Streaming `30-60 FPS` browser video through `srxd` JSON IPC or passing `> 1 MiB` blobs through `srx_mobile_send_frame`.
* Breaking the frozen 8-symbol `srx_mobile.h` C-ABI (`SRX_MOBILE_ABI_VERSION = 1`), `srx-web`'s `0 B JS` / zero-browser-storage invariant, or the `38` `v0.1.0` (`44` total) workspace crate ceiling.
* Turning Mobile into a local LLM runtime or full multi-buffer code IDE.
* Mutating TV Kiosk (`--kiosk-tv`, `srx-web?mode=tv`) away from its read-only `<= 2 Hz` wallboard posture (`INV-SURF-10`).
* Implementing Track B `Prangri` widgets inside `sharbh` (routed to `SharbhDev/prangri` via `srx-kit::StranglerSeam`).

## Open Questions

None. All four Goldfish-identified blockers (`Preview Browser` backend, `0.1.0` hybrid Media license/codec boundary, Desktop shell consolidation, and Mobile five-sheet scope) were resolved during EGM brainstorming prior to drafting.

## Critical User Journeys (CUJs)

### CUJ 1: Sub-100 ms Desktop Cold Start and Sub-16 ms Session Switching

* **Given**: A developer launches `srx-ui` on a workspace with `50` persisted sessions, `2,000` repository files, and `srxd` running locally.
* **When**: The window opens, and the developer clicks between four recent sessions in the left rail and types into the composer or `Cmd+J` terminal dock.
* **Then**: Frame 0 paints in `< 100 ms` with cached session chrome and OS native monospace text before background daemon hydration completes; session switches render in `< 16 ms` (`< 4 ms` from warm snapshots) with zero UI-thread socket calls; keystrokes appear in `< 8 ms`; mutating actions stay gated until the session's fresh `ChangeId` hydrates; and an idle occluded window enters `Dormant0Hz` with `0` wakeups/min.

### CUJ 2: Desktop Minimal Focus Flow Across All Five Tools and `IdeFull` Promotion

* **Given**: The developer is in default `Focus` (`WorkspaceMode::ThreadFirst`) mode on an active session bound to a Git worktree.
* **When**: The developer opens `Review` in the right `ToolDrawer`, toggles split diff, resolves an inline comment, clicks a file to quick-edit in `Open File`, promotes it to `Workbench` (`WorkspaceMode::IdeFull`), opens `Cmd+J` `TerminalDock`, inspects a `4 MiB` PNG in `Media`, and clicks a pending `Alt+A` Zone 0 Approval Beacon.
* **Then**: Every tool opens without replacing the active session thread or losing cursor, PTY, or `ChangeId` state (`VER-SURF-26`); `Esc` closes overlays in LIFO order without ever dismissing the sealed `SafetyCapsule`; and `IdeFull` reveals the full multi-pane layout over the same six `PartRegion` entities.

### CUJ 3: Airgapped Preview Browser and Hybrid Media Handoff

* **Given**: `srxd` runs under default `AirgapLocal` with an empty `browser_allowlist` and a registered `<branch>-<hash>.localhost` dev server, plus workspace files containing a `6 MiB` PNG, a `14 MiB` screen recording, and a `.env` secret file.
* **When**: The developer opens `Preview Browser` to the local preview URL, attempts to navigate to an external public host, opens the `6 MiB` PNG in `Media`, and opens the `14 MiB` video.
* **Then**: `Preview Browser` starts the sandboxed `Interop` helper lazily (`0 B` prior RSS), streams interactive frames via `PackedRasterFrameV1` SHM, blocks the external host fail-closed, and reaps the helper `120 s` after closing; the `6 MiB` PNG renders bounded to `<= 16 MiB` RGBA; the `14 MiB` video shows the exact size limit plus a fail-closed `"Open in..."` handoff button; and `.env` is blocked from external handoff without explicit Cedar approval.

### CUJ 4: Mobile First-Run Pairing, Incremental SSE v2 Sync, and Five-Sheet Supervision

* **Given**: A developer installs Sharbh Mobile (iOS or Android) with no paired hosts and then pairs via QR code against a desktop `srxd` + `srx-relay` instance.
* **When**: The app opens unpaired, scans the QR ticket, receives streaming agent turns alongside a pending Tier-3 `Cedar` approval, and opens `Review`, `Terminal`, `Open File`, `Media` (a `5 MiB` PDF), and `Preview Browser` sheets from the chat header.
* **Then**: The unpaired state shows a direct `Pair` CTA without navigating into Settings; incremental deltas arrive over `/api/v1/events?protocol=v2` (`Authorization: Bearer`, never `?token=`) through `libsrx_mobile`'s append-only reducer without dropping `ApprovalReady`; the Zone 0 Approval Beacon opens biometric P-256 confirmation directly; `Terminal` renders a shared VT grid and pauses on `BackgroundGrace`; `Open File` loads confined lines via `/api/v1/files/read`; `Media` streams via HTTP `206` into native `PDFKit`/`PdfRenderer`; and `Preview Browser` shows console logs plus `2-5 FPS` (`<= 128 KiB`) snapshots.

### CUJ 5: Fail-Closed TV Kiosk Wallboard Isolation

* **Given**: Desktop (`--kiosk-tv`), Mobile (`tvKiosk`), or Web (`?mode=tv`) runs in 10-foot wallboard mode.
* **When**: Any input or route attempts to open `Terminal`, `Preview Browser`, `Open File` quick-edit, `"Open in..."`, or mutating `Review` / approval actions.
* **Then**: The surface remains strictly on the read-only `<= 2 Hz` wallboard (`INV-SURF-10`), denies all five interactive tool mutations fail-closed, redacts secrets/PTY output, and directs protected approvals to a paired phone or desktop.

## Technical Plan (Architecture)

### 1. System Topology and Control-Plane / Data-Plane Split

All six surfaces share one daemon control plane (`srxd`), while heavy pixel and binary media streams bypass `srxd`'s `64 KiB` inline RPC cap and `srx-webview`'s `1 MiB` JSON-lines cap:

```mermaid
flowchart LR
  UI["srx-ui Desktop (6 PartRegion Entities)"] -->|"Persistent UDS Worker (no tokio)"| SRXD["srxd Control Plane (under 50 MB RSS)"]
  UI <-->|"PackedRasterFrameV1 SHM Ring"| WV["srx-webview + Sandboxed Chromium Interop"]
  SRXD -->|"Lifecycle, Cedar, PreviewProxy"| WV
  SRXD -->|"SQLite STRICT + Worktree Git"| STORE["srx-store & Shadow Git"]
  SRXD -->|"Persistent Push Broker"| RLY["srx-relay (SSE v2 + HTTP 206 + Bin WS)"]
  RLY -->|"SSE v2 Bytes & Control"| ABI["libsrx_mobile (Frozen 8-Symbol C-ABI)"]
  ABI --> MOB["iOS SwiftUI & Android Compose (5 Header Sheets)"]
  RLY -->|"HTTP 206 Media & 2-5 FPS WS"| MOB
```

### 2. Desktop Six-Region Entity Graph and Hot-Path Execution

* **One unified six-region `PartRegion` shell:** `SharbhDesktopView` splits its monolithic `Render` tree into six long-lived GPUI child `Entity<T>` views (`TopBar`, `WorkspaceRail`, `MainStage`, `ToolDrawer`, `TerminalDock`, `StatusBar`) coordinated by `WorkbenchController` and `PartViewHost::flush_dirty`.
  * `WorkspaceMode::ThreadFirst` (labeled `Focus`) shows `WorkspaceRail` (pinned + recent sessions from `self.oc`), `MainStage` (virtualized conversation + composer from `self.oc`), on-demand right `ToolDrawer { Review, OpenFile, Media, Browser }`, and `Cmd+J` bottom `TerminalDock`.
  * `WorkspaceMode::IdeFull` (labeled `Workbench`) flips visibility and density presets over the exact same six entities in `O(1)` (`VER-SURF-26`), revealing the full file tree and code/terminal split with zero lost cursors, PTYs, or `ChangeId`s.
  * Legacy `15`-tab `DesktopTab` renderers and duplicate `self.ag` mock cards are retired. Secondary views (`Board`, `Roadmap`, `Proposals`, `ADE`, `Schedules`, `Plugins`, `Pairing`, `Report`) open via `Cmd+K` or the single searchable `Cmd+,` Settings overlay routed through `OverlayDispatcher`.
  * **Zone 0 Approval Beacon:** Pending `Cedar` approvals stay permanently visible in `TopBar` (`Alt+A`) without stealing keyboard focus (`VER-SURF-27`); opening the sealed `SafetyCapsule` keeps `Esc` blocked until the operator chooses `Allow`, `Deny`, or `Alt+A` minimize.
* **Zero-blocking startup (`< 100 ms` warm `srx-ui`):** `run_native_window_with_morph_level` paints Frame 0 from cached session headers and pre-resolved OS native monospace fonts (`Menlo`/`SF Mono`, `DejaVu Sans Mono`, `Consolas`). Font digest checks, `shell.sync_daemon()`, `workspace.rescan()`, and initial PTY attach run after Frame 0 on background tasks while composer keystrokes buffer in memory.
* **`tokio`-free persistent IPC worker (`< 8 ms` keystroke-to-glass):** Because `crates/srx-xtask/src/gui.rs` forbids `tokio` in `srx-ui`, `DaemonWorker` (`crates/srx-ui/src/daemon.rs`) owns one persistent multiplexed `UnixStream` on a dedicated `std::thread` fed by bounded `crossbeam`/`std::sync::mpsc` queues and notifies only affected child `Entity<T>` views via `WeakEntity::update`. All `oc_*`, `CMD_SESSION_WRITE`, `CMD_SESSION_READ`, debounced (`50-75 ms`) `CMD_SESSION_RESIZE`, and `CMD_DELTA_RECORD_OP` calls route through `DaemonWorker`; direct `LocalRpcClient::connect` calls on the UI thread are banned.
* **Batched terminal `Element` and PSS caps (`<= 180 MiB`):** `gpui/pty.rs` renders each terminal grid via one custom `gpui::Element` (`paint_quad` background runs + cached `shape_line` foreground runs keyed by `TerminalScreen::generation()`). Duplicate `session_output` and `session_scrollbacks` fields are deleted; active scrollback caps at `2,000` lines per live PTY (background/exited PTYs keep `0 B` in `srx-ui` and page from `srxd` on demand). `Rail`, `MainStage`, and `Review` adopt virtualized lists (`uniform_list`).
* **Hot / Warm / Cold session tiers (`< 16 ms` switch) and `Dormant0Hz`:**
  * *Hot (`N = 1` active):* live PTY, active `EditorSession`, live `Review` hunks, and active SHM slot if open.
  * *Warm (`N <= 4` MRU, `< 12 MiB` total under preemptible `UiEffects` lease):* visible `ThreadCard` window, `~64 KiB` `PackedViewportFrameV1` snapshot, `Review` summary, and `<= 128 KiB` preview thumbnail. Clicking a warm session paints in `< 4 ms` while background hydration refreshes live state (mutating approvals and hunk actions stay locked until the fresh `ChangeId` arrives).
  * *Cold (`0 B` in `srx-ui`):* persisted solely in `srxd` SQLite WAL.
  * Subscribe `set_window_dormant()` to GPUI window activation, occlusion, and minimize callbacks so idle windows halt at `0 Hz` (`PacingTier::Dormant0Hz`) and active windows pace at `PacingTier::InteractiveNative { refresh_mhz }` (`design/morph.md`).
* **Additive layout persistence:** Leave `ui-state.v1.json` and `workbench-layout.v1.json` (`#[serde(deny_unknown_fields)]`) untouched. Persist `ToolDrawer` tab, split ratios, and `TerminalDock` height in sibling `workbench-layout.v2.json` (`0o600`, `O_NOFOLLOW`, read-upgrade from v1 on first boot so rollback to v1 stays lossless).

### 3. Five Isolated Internal Tools and Ownership Matrix

| Tool | Scope / Lifetime | Desktop Mechanism | Mobile Mechanism | Hard Security / Budget Boundary |
| :--- | :--- | :--- | :--- | :--- |
| **Preview Browser** | Session-scoped profile (`120 s` idle reap) | Lazy `srx-webview` + sandboxed `Interop` Chromium/Edge/Brave (`--remote-debugging-pipe` + `LoopbackPreviewProxy`) streaming via `PackedRasterFrameV1` SHM (`"SRXR"`) + `"Open in System Browser"` | Chat-header sheet: DOM/console/network logs + dedicated binary WS (`opcode 0x2`) capped at on-demand or `2-5 FPS` (`<= 128 KiB/frame`, 1-in-flight ACK) + system browser handoff | `0 B` boot RSS; zero WebKit/Chromium in core; fail-closed `AirgapLocal` (empty allowlist allows only `<branch>-<hash>.localhost`); zero DNS lookup in `srxd`; supervised child PID/stderr |
| **Review** | Worktree-scoped (`session.worktree_id`) | Virtualized unified and split diff in `ToolDrawer`, lazy `CMD_WORKTREE_DIFF_SUMMARY` + `CMD_WORKTREE_DIFF_FILE`, hash-anchored comments, drift-checked two-phase revert | Chat-header sheet: unified diff, inline comment add/resolve/reopen, Zone 0 biometric P-256 approvals | Canonical hunk hashes computed strictly in `srxd`; `RevertPhaseDto::Commit` fails closed if worktree dirty digest drifted since `Stage` |
| **Terminal** | Session-scoped (`session.terminal_session_id`, stays alive in background) | `Cmd+J` `TerminalDock` (`Ctrl+Shift+J` on Linux/Windows when terminal focused); batched `alacritty_terminal` `Element`; debounced `50-75 ms` `CMD_SESSION_RESIZE` | Chat-header sheet: bounded VT cell grid projected by `libsrx_mobile` + soft-key toolbar; `150 ms` resize debounce; pauses WS on `BackgroundGrace` | `OSC 52` hard-dropped; `OSC 8` gated by `Osc8LinkGuard`; pastes scrubbed via `DropPasteGuard`; `2,000`-line active scrollback cap |
| **Media** | Session-scoped ephemeral (evicted on drawer close) | Out-of-process pure-Rust `image` (`MIT`/`Apache-2.0`) for `PNG`/`JPEG`/`WebP`/static-`GIF` + safe offline SVG subset (`<= 16 MiB` decoded RGBA, auto-downscaled `<= 2048x2048`); PDF/audio/video/`> 10 MiB` via fail-closed OS `"Open in..."` | Chat-header sheet: authenticated `GET /api/v1/media/blob` HTTP `206 Partial Content` (`<= 10 MiB`, `<= 4 MiB` chunks, `nosniff`) rendered by native `ImageIO`/`PDFKit`/`AVPlayer` and `Coil`/`PdfRenderer`/`Media3` | Unified `<= 10 MiB` inline cap; zero `MPL-2.0`/`LGPL`/`AGPL` codecs; `0600` temp-file wipe on `SuspendNow`/`DeviceRevoked`; `"Open in..."` blocks `.env`/`.ssh`/`*.pem` and uses user-global allowlist + argv after `--` |
| **Open File** | Worktree-scoped (`session.worktree_id`) | Single `srx-editor::EditorSession` (`BufferRev` CAS + `uniform_list` syntax highlight) in `ToolDrawer` with dirty badge, external-change detection, `"Open in Full Workbench"`, and `"Open in..."` | Chat-header sheet: read-only syntax viewer + jump-to-line fed by `POST /api/v1/files/read` (`CMD_WORKSPACE_FILE_READ`) | `O_NOFOLLOW | O_NONBLOCK` + `(dev, ino)` confinement; `<= 400` lines / `<= 256 KiB` per read; `is_sensitive_search_path` + `LinearSecretMatcher` redaction; zero `srx-editor` linkage in `libsrx_mobile` |

### 4. Wire Protocols, `srx-relay` SSE v2, and Frozen 8-Symbol `libsrx_mobile` C-ABI

* **Additive `srx-proto` opcodes (`0x00C2..=0x00CA`, inside free `0x00C2..=0x00CF` block):**
  * `CMD_WORKSPACE_FILE_LIST = 0x00C2` — confined worktree file listing (bounded entries, sensitive paths filtered).
  * `CMD_WORKSPACE_FILE_READ = 0x00C3` — confined line-window read (`worktree_id`, `rel_path`, `start_line`, `max_lines <= 400`, `max_bytes <= 256 KiB`).
  * `CMD_WORKTREE_DIFF_SUMMARY = 0x00C4` — file list, stats, and canonical `srxd` hunk `ChangeId`s.
  * `CMD_WORKTREE_DIFF_FILE = 0x00C5` — single-file diff payload for virtualized Review panes.
  * `CMD_BROWSER_RESIZE = 0x00C6`, `CMD_BROWSER_INPUT = 0x00C7`, `CMD_BROWSER_HISTORY = 0x00C8`, `CMD_BROWSER_CLOSE = 0x00C9` — `Preview Browser` control-plane opcodes (`<= 1 MiB` JSON; zero inline pixels).
  * `CMD_MEDIA_STAT_RANGE = 0x00CA` — confined `MediaStreamRegistry` metadata and bounded byte-range lookup (`<= 10 MiB` total).
  * Additive `#[serde(default)]` session-binding fields on `ChatSessionRecord` (`worktree_id`, `terminal_session_id`, `browser_profile_id`) and `DiffCommentListReq` (`session_id`, `worktree_id`), plus `expected_worktree_digest` on `ChatRevertReq`.
* **Push-driven `srx-relay` broker and opt-in SSE v2:**
  * Replace per-client 1 Hz `build_snapshot` polling and 25 Hz PTY UDS polling with one shared persistent push broker subscribed to `srxd` change events (`chat.session`, `chat.node`, `chat.stream_chunk`, `pins`, `diff.comment`, `session.pty`, `approval`).
  * Gate incremental streaming behind `/api/v1/events?protocol=v2` (leaving legacy `event: snapshot` untouched for backward compatibility and rollback). Emit monotonic `id: <seq>` on every SSE frame, honor `Last-Event-ID` (updating `Store.swift`), and emit `event: resync_required` when a client cursor is evicted.
  * Move iOS and Android SSE/WS authentication from `?token=` query parameters to `Authorization: Bearer` headers. Persist P-256 device public keys and bounded-TTL replay nonces in `srxd` instead of ephemeral relay RAM.
  * Add `POST /api/v1/files/list`, `POST /api/v1/files/read`, `GET /api/v1/media/blob` (`206 Partial Content`), and binary browser preview WS (`/api/v1/browser/frames/ws`, `opcode 0x2`, `<= 128 KiB/frame`, 1-in-flight ACK).
* **Frozen 8-symbol `libsrx_mobile` C-ABI (`SRX_MOBILE_ABI_VERSION = 1`):**
  * Preserve the exact eight exported C symbols in `crates/srx-mobile/include/srx_mobile.h`.
  * Append new `postcard` variants strictly at the tail of `MobileRequest`, `MobileResponse`, and `MobileEvent` (`IngestDeltaChunk { seq, bytes }`, `SessionDeltaBatch`, `TerminalGridPatch`) so existing positional discriminants never shift.
  * Split `MobileSession::events` into a **non-droppable Control/Approval lane** (`ApprovalReady`, `LifecycleChanged`, `NetworkResetRequired`) and a **coalescing Delta lane** so rapid streaming chunks merge in place instead of evicting approvals via `pop_front()`.
  * Migrate Android UI actions in `SharbhApp.kt` from raw `Thread { ... }.start()` to lifecycle-scoped coroutines (`rememberCoroutineScope`).

### 5. Six-Surface Symmetry and Track B `Prangri` Alignment

| Surface | Shell & Navigation | Five Internal Tools Behavior | Hard Invariant |
| :--- | :--- | :--- | :--- |
| **Desktop (`srx-ui`)** | Six-region `PartRegion` (`Focus` / `Workbench` toggle, `Cmd+K`, `Cmd+,`, Zone 0 Beacon) | Right `ToolDrawer` (`Review`, `Open File`, `Media`, `Preview Browser`) + `Cmd+J` `TerminalDock` | `< 100 ms` boot, `<= 180 MiB` PSS, `0 Hz` dormant, zero `tokio`/WebKit |
| **Mobile (`< 600 pt`)** | Left session drawer, First-Run `Pair` CTA, Focused Chat, Zone 0 Beacon | Five session-bound chat-header sheets over SSE v2 + HTTP `206` + binary WS | Frozen 8-symbol C-ABI, zero `srx-editor` dep, P-256 biometric step-up |
| **Tablet (`>= 600 pt`)** | `NavigationSplitView` / `NavigationRail` session list + chat + side sheet | Right-aligned sheet for active tool; same SSE v2 + `libsrx_mobile` core | Same C-ABI and `Compute Mesh`/`Identity`/Settings parity (`abi_parity.rs`) |
| **Web (`srx-web`)** | Zero-JS SSR workbench (`script-src 'none'`, zero browser storage) | Static SSR diffs, syntax-highlighted files, bounded image thumbnails, read-only terminal/browser snapshots | `0 B JS`, `0` browser storage (`INV-SURF-06`), Operator RBAC `401`/`403` |
| **TUI (`srx-tui`)** | Ratatui SSH panes + slash commands (`80x24` minimum) | Native Review/Terminal/Open File; `@eN` text fallback for Browser (`FF-097`); metadata + bounded Kitty/ASCII peek for Media | `< 30 MiB` RSS, `TERM=dumb`/`NO_COLOR` clean |
| **TV Kiosk (`--kiosk-tv`)** | Dedicated 10-foot read-only wallboard (`5%` overscan, `<= 2 Hz`) | Hard-denies all five interactive tools and `"Open in..."`; displays read-only KPIs + Mobile QR handoff | `INV-SURF-10` fail-closed `TvKioskReadOnly`, zero secret/PTY output |

Track B `Prangri` (`./prangri/`) receives zero direct edits or Cargo coupling from this design; any future `pn-widgets`/`pn-shell` implementation of `ToolDrawer` or `PackedRasterFrameV1` binds strictly through `srx-kit`'s `StranglerSeam` in `SharbhDev/prangri`.

### 6. Observability, Tracing, and SLO Benchmark Gate

* **Distributed trace correlation:** Propagate a 128-bit `trace_id` and 64-bit `req_id` across `X-Srx-Trace-Id` (HTTP/SSE/WS), `LocalRpcClient` frames, and `WebviewIpcRequest`, logging them in `srxd` audit/error entries and `SrxCapRing`.
* **Worker supervision and visible errors:** `srxd` retains child handles for `srx-webview` and `Interop` browser helpers, recording PID, exit status, restart count, and a bounded stderr ring in `CMD_DIAG_BUNDLE`. Replace silent `if let Ok` / `try?` swallows in `gpui_app.rs` and `Store.swift` with non-fatal status banners and structured drop counters (`uds_connects_total`, `kernel_db_lock_wait_us` p99, `sse_dropped_events_total`).
* **SLO telemetry and CI benchmark harness:** Extend `SrxCapRing` to emit secret-scrubbed `.srxcap` / OTLP timings (`t_window_open`, `t_frame_0`, `session_switch_ms`, `keystroke_to_glass_ms`, `dormant_wakeups_per_min`, per-process OS PSS via macOS `phys_footprint` / Linux `smaps_rollup` / Windows `PrivateWorkingSetSize`). Add `cargo xtask bench surface --json` running deterministic `gpui-headless` latency checks in CI plus native OS PSS/VRR/dormant verification.

## Alternatives Considered

### Alternative A: Strict OpenCode Minimalism Without Dual-Mode Switch

* **Pros:** Minimizes desktop chrome permanently and removes `WorkspaceMode::IdeFull` preset code paths.
* **Cons:** Forces power users who need multi-pane code editing, worktree boards, and full file trees to run an external editor alongside Sharbh.
* **Reason for Rejection:** Rejected by author: keeping `WorkspaceMode::IdeFull` as an `O(1)` visibility preset over the same six `PartRegion` entities preserves minimal default chrome without sacrificing multi-pane IDE workflows.

### Alternative B: Compact Four-Tab Bar (`Chat`, `Review`, `Terminal`, `Board`)

* **Pros:** Surfaces primary destinations with one click and keeps a familiar tabbed layout on Desktop and Mobile.
* **Cons:** Forces context switches away from the active conversation when inspecting diffs or running terminal commands, and wastes vertical chrome on narrow phone screens.
* **Reason for Rejection:** Rejected by author: session-first canvases with collapsible Desktop drawers (`ToolDrawer` + `Cmd+J` `TerminalDock`) and Mobile chat-header sheets preserve conversation context while removing permanent tab bars.

### Alternative C: Retaining Fifteen Legacy `DesktopTab` Renderers Behind `WorkspaceMode::IdeFull`

* **Pros:** Avoids updating ~20 legacy `Board`-default unit assertions in `crates/srx-ui/src/gpui/tests.rs` during `v0.1.0`.
* **Cons:** Keeps three competing chat models (`self.ag`, `self.oc`, `self.zed_agent`), duplicates focus and keybinding arbitration, and increases long-term maintenance cost inside `gpui_app.rs`.
* **Reason for Rejection:** Rejected by author: retiring legacy `DesktopTab` renderers onto one six-region `PartRegion` graph unified on `self.oc` eliminates split-brain state and shrinks `gpui_app.rs`.

### Alternative D: Bundled CEF / OS WebView Sidecar or Zero-Browser-Engine Inspector Only

* **Pros:** Bundled CEF/WebView gives 60 FPS native browser rendering with minimal custom frame code; inspector-only removes all browser-process supervision in `0.1.0`.
* **Cons:** Bundled CEF adds heavy binary weight, high CVE patch churn, and conflicts with Sharbh's zero-WebKit/zero-Chromium core boundary; inspector-only leaves developers without live interactive localhost previews inside the drawer.
* **Reason for Rejection:** Rejected by author: a lazy `Interop` system Chromium/Edge/Brave helper inside `srx-sandbox` (`--remote-debugging-pipe` + `LoopbackPreviewProxy`) keeps core binaries at `0 B` browser overhead while delivering live SHM viewport frames on Desktop and throttled `2-5 FPS` (`<= 128 KiB`) binary WS previews on Mobile.

### Alternative E: In-Process Media Codecs or Raster/SVG-Only Across All Surfaces

* **Pros:** Linking full PDF/audio/video codecs directly into `srx-ui` gives uniform in-process playback; restricting both Desktop and Mobile to raster images + SVG eliminates HTTP `206` streaming.
* **Cons:** Mature Rust audio/video/SVG/PDF crates (`symphonia`, `resvg`/`usvg`, `mupdf`, `ffmpeg`) violate `deny.toml`'s `MPL-2.0`/`LGPL`/`AGPL` bans and threaten `<= 180 MiB` PSS via decompression bombs; dropping native Mobile PDF/audio/video viewers weakens phone triage when OS frameworks (`PDFKit`, `AVPlayer`, `PdfRenderer`, `Media3`) are already available.
* **Reason for Rejection:** Rejected by author: the hybrid `0.1.0` boundary satisfies `deny.toml` and PSS caps on Desktop (out-of-process pure-Rust raster + safe SVG subset `<= 16 MiB` RGBA + fail-closed OS `"Open in..."`) while giving Mobile native OS viewers over authenticated HTTP `206 Partial Content`.

### Alternative F: Ultra-Lean (`< 80 ms` / `<= 120 MiB`) or Balanced (`< 250 ms` / `<= 250 MiB`) Budgets

* **Pros:** Ultra-lean minimizes memory further by deferring indexing completely; balanced budgets relax hot-path optimization work in `0.1.0`.
* **Cons:** Ultra-lean adds cold-latency spikes when opening files or search; balanced budgets exceed `specs/surfaces.md` (`INV-SURF-14`, `FF-176`) and fail the responsiveness target of OpenCode Desktop.
* **Reason for Rejection:** Rejected by author: strict native budgets (`< 100 ms` warm `srx-ui` cold start, `< 16 ms` session switch, `< 8 ms` keystroke-to-glass, uncapped VRR + `Dormant0Hz`, `<= 180 MiB` PSS, `< 50 MB` `srxd` RSS) align directly with `design/morph.md` and `specs/surfaces.md`.

### Alternative G: Trimming Mobile `0.1.0` to Three Sheets, Horizontal Pager, or Read-Only Preview

* **Pros:** Fewer mobile sheets shorten initial SwiftUI/Compose build scope; a horizontal pager allows swipe switching.
* **Cons:** Omitting `Media` and `Preview Browser` leaves gaps against Desktop tool parity; horizontal pagers conflict with iOS/Android system back-swipe gestures and accidental horizontal scroll inside code/diff views.
* **Reason for Rejection:** Rejected by author: five session-bound chat-header sheets over opt-in SSE v2 preserve gesture safety and deliver full five-tool parity on narrow screens without overloading bottom tabs.

---

## Non-Functional Requirements

### Security and Privacy

* **Core binary isolation:** `srxd`, `srx-ui`, and `srx-web` link zero WebKit, Chromium, `libgtk`, `libssl`, `mupdf`, `ffmpeg`, `symphonia` (`MPL-2.0`), or `resvg`/`usvg` (`MPL-2.0`). `srx-ui` keeps `#![forbid(unsafe_code)]`, zero `tokio`, and passes `cargo xtask gui wall`, `cargo xtask gui linked-libs`, and `cargo deny check --features srx-ui/gpui-native`.
* **Airgap and SSRF confinement:** `srxd::handle_browser_navigate` performs zero DNS lookups. Under `AirgapLocal`, an empty `browser_allowlist` permits only registered `<branch>-<hash>.localhost` routes. Sandboxed Chromium/Edge/Brave launches exclusively via `--remote-debugging-pipe` with `--proxy-server` bound to `LoopbackPreviewProxy`.
* **File, media, and launcher confinement:** `CMD_WORKSPACE_FILE_READ` and `CMD_MEDIA_STAT_RANGE` open files with `O_NOFOLLOW | O_NONBLOCK`, verify `(dev, ino)` containment, filter `is_sensitive_search_path`, and scrub secrets via `LinearSecretMatcher`. `"Open in..."` rejects `.env`, `.ssh`, `.git`, `*.pem`, and `*.key`, allows only user-global configured launchers, and passes canonical paths after `--`. Mobile media temp files use `0600` permissions and wipe on `SuspendNow` or `DeviceRevoked`.
* **Mobile transport and authentication:** Native iOS and Android clients authenticate SSE and WebSocket connections via `Authorization: Bearer` headers (zero `?token=` query leaks). P-256 device public keys and bounded-TTL replay nonces persist in `srxd` instead of ephemeral relay memory.
* **Non-stealing approvals and TV Kiosk wall:** Zone 0 Approval Beacons stay visible on Desktop (`Alt+A`) and Mobile without stealing focus (`VER-SURF-27`); `TvKioskReadOnly` hard-denies all five interactive tools and `"Open in..."` (`INV-SURF-10`).

### Performance and Latency

* **Cold start:** Warm `srx-ui` Frame 0 `< 100 ms` (`FF-176`); `srxd` boot `< 150 ms`; `0 B` browser and media worker RSS at startup.
* **Interactive responsiveness:** Session switch paint `< 16 ms` (`< 4 ms` from warm MRU snapshots); composer and terminal keystroke-to-glass `< 8 ms`; zero synchronous UDS connects on the GPUI main thread.
* **Frame pacing and idle power:** Active windows pace via `PacingTier::InteractiveNative { refresh_mhz }` (uncapped VRR per [morph.md](./morph.md)); occluded or minimized windows halt at `Dormant0Hz` (`0` wakeups/min). Mobile PTY WebSockets pause immediately on `SRX_LIFECYCLE_BACKGROUND_GRACE`.
* **Memory and bandwidth:** Desktop OS PSS `<= 180 MiB` (`<= 16 MiB` decoded RGBA media budget, `< 12 MiB` preemptible warm session cache, `2,000`-line active terminal scrollback); `srxd` idle RSS `< 50 MB`; `srx-relay` push broker eliminates `155+` UDS connects/s polling storms; Mobile browser preview caps at `2-5 FPS` (`<= 128 KiB/frame`, 1-in-flight ACK).

### Rollout and Rollback

* **Additive persistence rollback:** `workbench-layout.v2.json` upgrades from `workbench-layout.v1.json` on first read while keeping `workbench-layout.v1.json` and `ui-state.v1.json` untouched on disk. Rolling back to an older `srx-ui` binary restores v1 layouts with zero `.bak` rotation loss.
* **Opt-in SSE v2 rollback:** `srx-relay` serves incremental deltas only when clients request `/api/v1/events?protocol=v2`; legacy clients continue receiving `event: snapshot` until upgraded, and downgrading Mobile clients immediately falls back to v1 snapshots with zero server reconfiguration.
* **C-ABI backward compatibility:** `libsrx_mobile` keeps the frozen 8-symbol `srx_mobile.h` (`SRX_MOBILE_ABI_VERSION = 1`) and appends new `postcard` enum variants strictly at the tail of `MobileRequest`, `MobileResponse`, and `MobileEvent`.

---

### Additional Resources

* [Desktop Workbench RFC](./workbench.md) — Six-region `PartRegion` entity model, `WorkspaceMode`, and `alacritty_terminal` adapter.
* [Adaptive Fidelity Spec](./morph.md) — `PacingTier::InteractiveNative`, `Dormant0Hz`, Zone 0 `SafetyCapsule`, and `UiEffects` lease preemption.
* [Surfaces Spec](../specs/surfaces.md) — `INV-SURF-02`, `INV-SURF-06`, `INV-SURF-10`, `INV-SURF-14`, `VER-SURF-*`.
* [Feature Freeze](../features/freeze.md) — Checkpoint `0I` (`FF-179`–`FF-186`) and `FF-176`.
* [OpenCode Desktop Dossier](../dossiers/opencode-desktop/README.md) and [OpenCode Mobile Dossier](../dossiers/opencode-mobile/README.md).

### Future Improvements

* **Track B `Prangri` native widget parity:** Mirror `ToolDrawer` and `PackedRasterFrameV1` in `SharbhDev/prangri` via `srx-kit::StranglerSeam` once Track B reaches visual parity.
* **Pure-Rust PDF and audio/video workers (`v0.2.0+`):** Evaluate clean-room `Apache-2.0` PDF/audio decoders inside isolated sandbox workers if desktop inline playback becomes required.
* **Windows thin-launcher DLL split (`srx-xtask`):** Split `srx-ui` on Windows into a thin launcher plus signed DLL to reduce Defender scan latency on cold launch.

---

## Detailed Implementation Plan

### Target Files to Create/Modify

#### 1. `crates/srx-kit/src/overlay.rs` and `crates/srx-kit/src/part.rs` (Modify)
* **Type / Scope:** Shared headless surface kit (`srx-kit`).
* **Proposed Changes:** Generalize `PartRegion::DiffDrawer` into `PartRegion::ToolDrawer` with typed `InternalToolKind::{Review, OpenFile, Media, Browser}` and per-surface capability matrix (`Desktop`, `Mobile`, `Tablet`, `Web`, `Tui`, `TvKiosk`). Add explicit `OverlayDispatcher::dismiss(kind)` and `pop_protected()` helpers so `Esc` never dismisses Zone 0 approvals. Wire `Hot`/`Warm`/`Cold` session cache accounting under the preemptible `UiEffects` lease.

#### 2. `crates/srx-proto/src/daemon_rpc.rs` (Modify)
* **Type / Scope:** Shared wire protocol and RPC opcodes (`srx-proto`).
* **Proposed Changes:** Allocate opcodes `0x00C2..=0x00CA` (`CMD_WORKSPACE_FILE_LIST`, `CMD_WORKSPACE_FILE_READ`, `CMD_WORKTREE_DIFF_SUMMARY`, `CMD_WORKTREE_DIFF_FILE`, `CMD_BROWSER_RESIZE`, `CMD_BROWSER_INPUT`, `CMD_BROWSER_HISTORY`, `CMD_BROWSER_CLOSE`, `CMD_MEDIA_STAT_RANGE`) and their request/response DTOs. Add `#[serde(default)]` `worktree_id`, `terminal_session_id`, and `browser_profile_id` to `ChatSessionRecord`, `session_id`/`worktree_id` filters to `DiffCommentListReq`, `expected_worktree_digest` to `ChatRevertReq`, and optional `trace_id`/`req_id` correlation fields.

#### 3. `crates/srx-store/src/lib.rs` (Modify)
* **Type / Scope:** SQLite STRICT persistence layer (`srx-store`).
* **Proposed Changes:** Add additive columns (`worktree_id`, `terminal_session_id`, `browser_profile_id`) to chat session tables, index diff comments by `(session_id, worktree_id)`, and add persistent storage for paired P-256 device public keys and bounded-TTL replay nonces.

#### 4. `crates/srxd/src/opencode.rs`, `crates/srxd/src/antigravity.rs`, and `crates/srxd/src/lib.rs` (Modify)
* **Type / Scope:** Core local control-plane daemon (`srxd`).
* **Proposed Changes:** Register and handle opcodes `0x00C2..=0x00CA`. Implement confined `O_NOFOLLOW | O_NONBLOCK` file list/read (`<= 400` lines / `<= 256 KiB` + `LinearSecretMatcher`), lazy diff summary/file handlers with canonical `srxd` hunk `ChangeId` hashing, drift-checked `RevertPhaseDto::Commit`, and daemon-owned `MediaStreamRegistry` (`<= 10 MiB` unified cap). Remove `to_socket_addrs()` from `handle_browser_navigate` and fail closed to `<branch>-<hash>.localhost` when `browser_allowlist` is empty under `AirgapLocal`. Retain `srx-webview` child handles for PID/restart/stderr supervision and `120 s` idle reap. Emit internal change notifications for the `srx-relay` push broker and expose `uds_connects_total`, `kernel_db_lock_wait_us`, and worker health in `CMD_DIAG_BUNDLE`.

#### 5. `crates/srx-webview/Cargo.toml`, `crates/srx-webview/src/ipc.rs`, `crates/srx-webview/src/profile.rs`, and `crates/srx-webview/src/pdf.rs` (Modify)
* **Type / Scope:** Out-of-process isolated browser and media helper (`srx-webview`).
* **Proposed Changes:** Add `MIT`/`Apache-2.0` `image` decoder (for bounded `PNG`/`JPEG`/`WebP`/static-`GIF` `<= 16 MiB` RGBA, auto-downscaled `<= 2048x2048`) and a pure-Rust safe SVG subset sanitizer/rasterizer (zero `<script>`, zero external `href`). Implement supervised `Interop` system Chromium/Edge/Brave launch via `--remote-debugging-pipe` + `--proxy-server` bound to `LoopbackPreviewProxy`. Split `WebviewIpcRequest` control messages (`resize`, `input`, `history`, `close`, `trace_id`) from binary frame data by writing rendered viewport/media frames to a double-buffered `PackedRasterFrameV1` (`"SRXR"`) SHM ring (unlinked after FD handoff) and compressed `<= 128 KiB` snapshots for Mobile. Align `MAX_PDF_BYTES` to `10 MiB` and replace placeholder stripe claims with honest metadata + `"Open in..."` signaling on Desktop.

#### 6. `crates/srx-ui/src/shm.rs`, `crates/srx-ui/src/daemon.rs`, `crates/srx-ui/src/state.rs`, and `crates/srx-ui/src/media.rs` (Modify)
* **Type / Scope:** Desktop transport, layout persistence, and media registry client (`srx-ui`).
* **Proposed Changes:** Extend `shm.rs` with `#![forbid(unsafe_code)]` `PackedRasterFrameV1` seqlock reader (`MAX_SEQLOCK_RETRIES = 4`). Upgrade `DaemonWorker` in `daemon.rs` to one `tokio`-free persistent multiplexed UDS thread handling all RPCs (including `oc_*`, PTY I/O, debounced resize, and delta ops) via bounded channels and `WeakEntity::update`. Add additive `WorkbenchLayoutV2` (`workbench-layout.v2.json`, read-upgrade from v1) in `state.rs`. Unify `media.rs` cap to `10 MiB` and add fail-closed OS `"Open in..."` launcher helper (`Command::new` argv after `--`, user-global allowlist, sensitive-path block).

#### 7. `crates/srx-ui/src/gpui_app.rs` and `crates/srx-ui/src/gpui/{chrome,rail,thread,inspector,pty,code,palette,kiosk,tests}.rs` (Modify)
* **Type / Scope:** Native GPUI desktop shell (`srx-ui`).
* **Proposed Changes:** Split `SharbhDesktopView` rendering into six child `Entity<T>` views (`TopBar`, `WorkspaceRail`, `MainStage`, `ToolDrawer`, `TerminalDock`, `StatusBar`) coordinated by `PartViewHost::flush_dirty`. Defer font hashing, `sync_daemon()`, `workspace.rescan()`, and PTY spawn after Frame 0 (`FirstFrameBootState`). Unify Chat on `self.oc`, retire legacy `15`-tab `DesktopTab` renderers and duplicate `self.ag` mock cards, render `TerminalDock` in both `ThreadFirst` (`Focus`) and `IdeFull` (`Workbench`), and move secondary views behind `Cmd+K` and searchable `Cmd+,` Settings. Convert `gpui/pty.rs` to one batched GPUI `Element`, delete `session_output`/`session_scrollbacks` duplicates, cap scrollback at `2,000` lines, and debounce resize by `50-75 ms`. Virtualize Rail, Chat, and Review (`uniform_list`), implement real split diff view, wire `srx-editor::EditorSession` into `ToolDrawer::OpenFile` with `"Open in Full Workbench"`, wire `PackedRasterFrameV1` into `ToolDrawer::Browser`/`Media`, add Hot/Warm/Cold session tiers, subscribe `set_window_dormant()` to OS window lifecycle hooks, and update legacy `Board`-default assertions in `gpui/tests.rs`.

#### 8. `crates/srx-relay/src/gateway.rs` and `crates/srx-relay/tests/e2e_live_daemon.rs` (Modify)
* **Type / Scope:** Authenticated HTTP/SSE/WS gateway (`srx-relay`).
* **Proposed Changes:** Replace per-client 1 Hz `build_snapshot` and 25 Hz PTY polling loops with one shared persistent push broker over `srxd`. Add opt-in `/api/v1/events?protocol=v2` with monotonic `id:`, `Last-Event-ID` catch-up, and `event: resync_required`, leaving legacy `event: snapshot` intact. Accept `Authorization: Bearer` on SSE/WS and deprecate `?token=` for native clients; validate P-256 keys/nonces via `srxd`. Add `POST /api/v1/files/list`, `POST /api/v1/files/read`, `GET /api/v1/media/blob` (`206 Partial Content`, `<= 10 MiB`, `nosniff`), and `/api/v1/browser/frames/ws` (`opcode 0x2`, `2-5 FPS`, `<= 128 KiB`, 1-in-flight ACK). Propagate `X-Srx-Trace-Id`.

#### 9. `crates/srx-mobile/src/{types,ffi,companion}.rs` and `crates/srx-mobile/tests/abi_parity.rs` (Modify)
* **Type / Scope:** Shared mobile Rust core and C-ABI parity tests (`srx-mobile`).
* **Proposed Changes:** Keep `crates/srx-mobile/include/srx_mobile.h` unchanged (8 frozen symbols, `SRX_MOBILE_ABI_VERSION = 1`). Append tail-only `postcard` variants (`IngestDeltaChunk`, `SessionDeltaBatch`, `TerminalGridPatch`) in `types.rs`. Split `MobileSession::events` into a non-droppable Control/Approval lane and a coalescing Delta lane in `ffi.rs`. Add bounded VT cell-grid projection (`OSC 52` dropped) in `companion.rs`. Update `abi_parity.rs` to verify the new `/api/v1/files/*`, `/api/v1/media/blob`, and `/api/v1/browser/frames/ws` routes across Swift and Kotlin.

#### 10. `app/apple/Package.swift`, `app/apple/Sources/SrxMobileKit/{Gateway,Store,Models}.swift`, and `app/apple/Sources/SrxMobileUI/{SharbhRootView,Screens}.swift` (Modify)
* **Type / Scope:** Native iOS/iPadOS companion (`app/apple`).
* **Proposed Changes:** Link `PDFKit` and `AVKit` in `Package.swift`. Switch SSE/WS auth to `Authorization: Bearer`, opt into `/api/v1/events?protocol=v2`, advance `lastSseEventId`, pump raw SSE chunks into `libsrx_mobile`, and surface visible error banners instead of silent `try?`. Replace the 9-tab `TabView` in `SharbhRootView.swift` with a left session drawer (`NavigationSplitView` on `>= 600 pt` iPad), First-Run `Pair` CTA, Focused Chat, Zone 0 Approval Beacon, and five chat-header sheets (`Review`, `Terminal` VT grid, `Open File` read-only + jump-to-line, `Media` via `ImageIO`/`PDFKit`/`AVPlayer` over HTTP `206`, `Preview Browser` logs + throttled WS snapshot), keeping `Compute Mesh`, `Sovereign Identity`, `Plugins`, and `TvWallboardView` guards intact.

#### 11. `app/android/app/build.gradle.kts`, `app/android/app/src/main/kotlin/dev/sharbh/app/net/{GatewayClient,Models}.kt`, `app/android/app/src/main/kotlin/dev/sharbh/app/ui/SharbhApp.kt`, and `app/android/app/src/test/kotlin/dev/sharbh/app/GatewayAndThemeTest.kt` (Modify)
* **Type / Scope:** Native Android companion (`app/android`).
* **Proposed Changes:** Add `Apache-2.0` `coil-compose` (raster/SVG/GIF) and `media3-exoplayer` in `build.gradle.kts` (with `0600` temp-file cleanup for `PdfRenderer` on `SuspendNow`/`DeviceRevoked`). Migrate `SharbhApp.kt` from raw `Thread { ... }.start()` to lifecycle-scoped coroutines, unify `ensureWritable()` guards in `GatewayClient.kt`, switch SSE/WS auth to `Authorization: Bearer` + `protocol=v2`, pause PTY WS on `BackgroundGrace`, and replace the 9-item bottom bar with the left session drawer, First-Run `Pair` CTA, Focused Chat, Zone 0 Approval Beacon, and five chat-header sheets while preserving `TvKiosk` and `abi_parity.rs` invariants.

#### 12. `crates/srx-web/src/ui.rs`, `crates/srx-tui/src/runtime.rs`, and `crates/srx-site/src/routes.rs` (Modify)
* **Type / Scope:** Cross-surface symmetry (`srx-web`, `srx-tui`) and docs website (`srx-site`).
* **Proposed Changes:** Add `0 B JS` SSR static representations for `Open File`, bounded `Media` thumbnails, and read-only `Preview Browser` snapshots in `srx-web` (`script-src 'none'`); add TUI `@eN` browser fallback and metadata/Kitty media peek in `srx-tui`; update `/migrate/opencode/` and JSON schemas in `srx-site` (`js=0 wasm=0`).

#### 13. `crates/srx-xtask/src/{bench,main}.rs` (Modify)
* **Type / Scope:** Pure-Rust automation and benchmark harness (`srx-xtask`).
* **Proposed Changes:** Add `cargo xtask bench surface --json` to measure and assert `t_frame_0 < 100 ms`, `session_switch_ms < 16 ms`, `keystroke_to_glass_ms < 8 ms`, `dormant_wakeups_per_min == 0`, Desktop OS PSS `<= 180 MiB`, and `srxd` idle RSS `< 50 MB`.

#### 14. `design/opencode.md` (Create), `design/README.md`, `design/workbench.md`, `specs/surfaces.md`, and `features/freeze.md` (Modify)
* **Type / Scope:** Design documentation and normative surface contracts.
* **Proposed Changes:** Save finalized design to `design/opencode.md`, register it in `design/README.md`, cross-link the `ToolDrawer` refinement in `design/workbench.md` Wave 2, reconcile `srx-webview` milestone placement (`v0.1.0` `0F`) and `VER-SURF-79+` / `FF-223+` IDs (resolving existing `VER-SURF-69..77` and duplicate `### 6.5` collisions) in `specs/surfaces.md` and `features/freeze.md`.

### Verification Plan

* **Compilation & Build:**
  * `cargo check -p srx-kit -p srx-proto -p srx-store -p srxd -p srx-webview -p srx-ui -p srx-relay -p srx-mobile -p srx-web -p srx-tui -p srx-xtask`
  * `cargo check -p srx-ui --features gpui-native`
  * `swift build --package-path app/apple --target SrxMobileKit && swift build --package-path app/apple --target SrxNotificationService && swiftc -parse app/apple/Sources/SrxMobileUI/SharbhRootView.swift app/apple/Sources/SrxMobileUI/Screens.swift`
  * Android Gradle compile and unit suite (`./gradlew :app:testDebugUnitTest` in Android CI)
* **Unit & Property Tests:**
  * `cargo test -p srx-kit -p srx-proto -p srx-store -p srxd -p srx-webview -p srx-ui -p srx-relay -p srx-mobile -p srx-web -p srx-tui`
  * Verify `WorkbenchLayoutV2` read-upgrade from v1 and lossless v1 rollback; verify `libsrx_mobile` non-droppable Approval lane under 10,000-event delta bursts; verify fail-closed `AirgapLocal` browser allowlist, `O_NOFOLLOW` confinement, and `TvKioskReadOnly` refusals.
* **Static Analysis, License & Isolation Gates:**
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo deny check --features srx-ui/gpui-native`
  * `cargo xtask gui wall && cargo xtask gui linked-libs`
  * `cargo tree -p srxd --no-default-features` confirms zero `rustls`, `iroh`, `wasmtime`, `libwebkit*`, or `openssl-sys`
  * `cargo xtask docs check && cargo xtask track check && cargo xtask validate`
* **E2E, Parity & Surface Benchmarks:**
  * `cargo test -p srx-ui --test opencode_desktop && cargo test -p srx-web --test e2e_live_daemon && cargo test -p srx-relay --test e2e_live_daemon && cargo test -p srx-mobile --test abi_parity`
  * `cargo run --manifest-path crates/srx-site/Cargo.toml -- check` (`js=0 wasm=0` on non-arcade routes)
  * `cargo xtask bench surface --json` passes all latency (`< 100 ms` / `< 16 ms` / `< 8 ms`), dormancy (`0` wakeups/min), and memory (`<= 180 MiB` PSS / `< 50 MB` `srxd` RSS) gates (`VER-SURF-79+`).

## Research Evidence Base

* Agent change review and risk signals inform `Review` hunk prioritization and anchored inline comments ([SmartLens](https://arxiv.org/abs/2611.34377v1)).
* Invisible Unicode and BiDi attack research mandates control-character scrubbing across terminal, file, and mobile views ([Trojan Source](https://arxiv.org/abs/2111.00169v2)).
* Multi-agent repository patch evaluation informs session-bound diff review and revert verification ([SWE-bench](https://arxiv.org/abs/2310.06770)).

---

*Drafted with EGM*
