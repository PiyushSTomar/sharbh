# Sharbh 0.1.0 OpenCode Session Surfaces, Hot-Path Execution, and Mobile Sync

* **Author:** Sarvex ☠ Jatasra (`@sarvex`)
* **Version:** `0.0.1`
* **Status:** Implemented (Phases 1–6)
* **Date:** 2026-12-25
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Minimal 2-Zone Shell](./shell.md) | [Desktop Workbench RFC](./workbench.md) | [Sublime Parity](./sublime.md) | [Adaptive Fidelity Spec](./morph.md) | [Surfaces Spec](../specs/surfaces.md) | [Feature Freeze](../features/freeze.md) | [OpenCode Desktop Dossier](../dossiers/opencode-desktop/README.md) | [OpenCode Mobile Dossier](../dossiers/opencode-mobile/README.md)

---

> [!NOTE]
> **Single-authority shell & ID reconciliation (2026-12-26):** [workbench.md](./workbench.md) Wave 3 is the single authority for shared resting-shell `PartRegion` topology, `workbench-layout.v2.json`, the `v0.1.0` `srx-webview` boundary ([ADR-0001](../adr/0001-ui.md)), `CapFlags::SHELL_DRAWER_V1 = 1 << 29`, disjoint opcodes `0x00C2..=0x00CD`, and `srx-mobile` `postcard` tail order. Because concurrent commits claimed `0x00C2..=0x00CD`, `FF-223..=FF-232`, `VER-SURF-79`, and `VER-SURF-85..=VER-SURF-92`, this implementation landed with `CapFlags::OPENCODE_SYNC_V1 = 1 << 30`, opcodes `0x00CE` (`CMD_EVENTS_SUBSCRIBE`) and `0x00CF` (`CMD_DEVICE_APPROVAL_CHECK`), feature IDs `FF-233..=FF-236`, and verification gates `VER-SURF-80..=VER-SURF-84` plus `VER-SURF-93`.

## Overview

This document is an additive refinement on top of [shell.md](./shell.md). It does not create a second shell or a second layout file. It adopts `shell.md` rules for unconditional `srx-kit::tools`, `shell-layout.v2.json`, opcodes `0x00C2..=0x00C5`, and the `60 s` lazy `srx-webview` reap TTL. It also adopts the centered `MainStage` (`StageMode::Editor` and `StageMode::Split`) for `Open File`, plus `Cmd+K` and `KeymapPreset::Sublime` precedence.

`OpenCode` refers to both the upstream rival product analyzed in [opencode-desktop](../dossiers/opencode-desktop/README.md) and Sharbh's clean-room backend module (`srxd/src/opencode.rs`). Sharbh ships `38` `v0.1.0` runtime crates (`44` total through `v0.4.0`). Seven crates form the surface stack: `srxd` (local daemon), `srx` (CLI), `srx-tui` (SSH client), `srx-ui` (Desktop GUI), `srx-web` (Web client), `srx-relay` (HTTP/SSE/WS gateway), and `srx-mobile` (shared mobile library).

On Desktop, this design unifies chat on `self.oc` inside six `PartRegion` entities: `TopBar`, `WorkspaceRail`, `MainStage`, `ToolDrawer`, `TerminalDock`, and `StatusBar`. `TopBar` hosts the `Zone 0` Approval Beacon (`Alt+A`), which stays permanently immune to `Esc` dismissal for `Tier-3` `Cedar` policy approvals. Secondary views move behind `Cmd+K` and `Cmd+,` Settings. Those secondary views include `Board`, `Roadmap`, `Proposals`, `ADE` (Agent Development Environment status), `Schedules`, `Plugins`, `Pairing`, and `Report`.

On Mobile, a left session drawer replaces the nine-tab bar. The default screen holds a direct `Pair` button, focused chat, the `Zone 0` Approval Beacon, and five chat-header sheets. Those sheets cover `Review`, `Terminal`, `Open File`, `Media`, and `Preview Browser`. An opt-in SSE v2 stream (`/api/v1/events/sse?protocol=v2`) feeds an append-only `libsrx_mobile` reducer across the frozen eight-symbol C-ABI.

Key Sharbh terms used in this document:

* **`AirgapLocal`:** Default network policy that denies outbound internet hosts and allows only loopback preview routes.
* **`Interop`:** Optional external-ecosystem target invoked out-of-process rather than linked into core binaries.
* **`Track B Prangri` and `StranglerSeam`:** Excluded GUI toolkit repository (`SharbhDev/prangri`) bound strictly through trait seams in `srx-kit`.
* **`Shadow Git`:** Isolated Git repository snapshot layer used for turn diffs and safe revert checks.
* **`SrxCapRing`:** Bounded in-memory telemetry ring buffer exported in redacted `.srxcap` diagnostic bundles.
* **`@eN` (`FF-097`):** Indexed accessibility and DOM node handles emitted by `srx-webview` for text-safe browser inspection.
* **`Compute Mesh` and `Sovereign Identity`:** Optional remote-compute and cryptographic device-identity views guarded on Mobile and TV.

---

## The Problem

1. **Excess top-level tabs and duplicate chat models:** `crates/srx-ui/src/gpui_app.rs` contains `15` `DesktopTab` variants, `8` `InspectorTab` variants, and three separate models for chat state (`self.ag` mock cards, live `self.oc` sessions, and `self.zed_agent`). iOS and Android place `9` tabs on the main navigation bar.
2. **Main-thread stalls and duplicate terminal buffers:** `gpui_app.rs` executes font hashes, workspace scans, PTY spawns, and synchronous UDS connects on the UI thread. `DesktopDaemonClient::spawn_worker()` sits unused. Terminal paint allocates per-row objects and copies `10,000`-line scrollbacks across three fields (about `288 MiB` for `10` PTYs). `50 ms` timers prevent `Dormant0Hz` idle.
3. **High-frequency Mobile UDS polling and drop risk:** `srx-relay` polls `srxd` `6` to `7` times per second per SSE client and every `40 ms` per PTY WebSocket. Those snapshots omit chat nodes and diff comments. Native apps pass `?token=` in query strings, and `srx-relay` stores P-256 verification pins in ephemeral RAM maps. Inside `libsrx_mobile`, `pop_front()` on a single bounded queue can drop `ApprovalReady` events under token bursts.
4. **Incomplete or unsafe internal tools:** `srx-webview` drops child handles without supervision. `handle_browser_navigate` calls `to_socket_addrs()` inside `srxd` and allows any host when `browser_allowlist` is empty. `srx-webview/src/pdf.rs` emits synthetic hash stripes. `srxd` and `srx-relay` expose zero confined file-read or bounded media-blob endpoints for Mobile.
5. **Client-side diff hashing and absent benchmarks:** Clients compute hunk hashes locally instead of reading canonical hashes from `srxd`. `ChatSessionRecord` lacks worktree, terminal, and browser bindings. No automated gate measures cold start, session switch, keystroke latency, OS PSS, or dormant wakeups.

---

## Goals

* **Minimal session-first defaults:** Show the `shell.md` resting canvas (`WorkspaceRail`, `MainStage`, slim `TopBar`) on Desktop. Show a left drawer, `Pair` button, focused chat, and five header sheets on Mobile.
* **Benchmark-gated performance and memory:** Target Frame 0 under `100 ms` (`FF-176`), `srxd` cold start under `150 ms`, and session switch under `16 ms` (`< 4 ms` warm). Target keystroke-to-glass under `8 ms`, `0` dormant wakeups/min, Desktop base PSS `<= 180 MiB`, and `srxd` idle RSS `< 50 MiB`.
* **Five isolated tools on one `shell.md` contract:**
  * `Preview Browser`: lazy `0600` UDS `srx-webview` (`60 s` reap) with `@eN` DOM, console/network logs, `AirgapLocal` deny, and `ExternalLauncher` `"Open in System Browser"`.
  * `Review`: lazy `0x00C8` diff summaries and pages (`<= 48 KiB`), canonical `srxd` `hunk_hash` anchors, AI-attribution risk sort, and drift-checked two-phase revert.
  * `Terminal`: session-scoped `alacritty_terminal` batched `Element` on Desktop (`2,000`-line cap); daemon-projected bounded VT cell snapshots on Mobile.
  * `Media`: single `srxd`-owned `MediaStreamRegistry` (`512 MiB` range cap via `0x00C5`). Desktop renders inline `PNG`/`JPEG`/`WebP` (`<= 10 MiB` file, `<= 16 MiB` RGBA) and routes SVG/PDF/audio/video to `ExternalLauncher`. Mobile fetches `GET /api/v1/media/blob` (`<= 10 MiB`) into `0600` temp files for native viewers.
  * `Open File`: Desktop opens in centered `MainStage` (`StageMode::Editor` or `Split`, `Cmd+P`, `BufferRev` CAS). Mobile renders confined read-only syntax pages via `0x00C7` (`<= 48 KiB`, zero `srx-editor`).
* **Incremental Mobile sync on the frozen C-ABI:** Ship opt-in `/api/v1/events/sse?protocol=v2` with one push broker in `srx-relay`, `Authorization: Bearer` headers, and a non-droppable Approval lane in `libsrx_mobile`.
* **Rollback safety and correlation:** Reuse `EXT_TAG_TRACE_CTX` (`0x0001`) and `EXT_TAG_REQ_ID` (`0x0002`). Reuse `shell-layout.v2.json` and gate new RPCs behind `CapFlags::OPENCODE_SYNC_V1 = 1 << 30`.

---

## Non-Goals

* **No bundled browser or banned codecs:** Exclude WebKit, Chromium/CEF, `mupdf`, `ffmpeg`, `symphonia` (`MPL-2.0`), and `resvg`/`usvg` (`MPL-2.0`) from `srxd`, `srx-ui`, and `srx-web`.
* **No Chromium CDP pixel remoting or SHM mapping:** Do not stream `PackedRasterFrameV1` SHM into `srx-ui` (`INV-GUI-12`) or `2-5 FPS` pixel WebSockets to Mobile in `v0.1.0`.
* **No bespoke SVG rasterizer or Mobile VT parser:** Exclude custom SVG rasterizers from `srx-webview` and bespoke VT state machines from `srx-mobile`.
* **No C-ABI, storage, or crate-cap breaks:** Keep the eight-symbol `srx_mobile.h` C-ABI (`SRX_MOBILE_ABI_VERSION = 1`), zero browser storage in `srx-web`, and the `38` `v0.1.0` (`44` total) crate cap.
* **No on-device Mobile LLM or multi-buffer IDE:** Keep Mobile as a companion client.
* **No TV Kiosk write paths:** Keep TV Kiosk (`--kiosk-tv`, `srx-web?mode=tv`) read-only at `<= 2 Hz` (`INV-SURF-10`).
* **No Track B widgets in `sharbh`:** Route `Prangri` widgets to `SharbhDev/prangri` via `srx-kit::StranglerSeam`.

---

## Open Questions

None. All architectural questions resolved before this revision: `shell.md` convergence, lazy `@eN` browser scope, inline raster Media limits, and Mobile five-sheet scope.

---

## Critical User Journeys (CUJs)

### CUJ 1: Desktop Cold Start Under 100 ms and Session Switch Under 16 ms

* **Given:** A developer launches `srx-ui` on a workspace with `50` persisted sessions, `2,000` files, and local `srxd`.
* **When:** The window opens, the user clicks four recent sessions in `WorkspaceRail`, and types into the composer or `TerminalDock`.
* **Then:** Frame 0 paints under `100 ms` from cached headers and OS monospace text before daemon hydration finishes. Session switches paint under `16 ms` (`< 4 ms` from the `4`-entry LRU) with zero UI-thread socket calls. Keystrokes appear under `8 ms`. Mutating actions stay locked until the fresh session `ChangeId` arrives. An occluded idle window enters `Dormant0Hz` with `0` wakeups/min.

### CUJ 2: Desktop Focus Flow Across Tools and `IdeFull` Promotion

* **Given:** The developer works in default `Focus` (`WorkspaceMode::ThreadFirst`) on an active session bound to a Git worktree.
* **When:** The developer opens `Review` in `ToolDrawer`, toggles side-by-side split diff, resolves a comment, opens a file with `Cmd+P` in `MainStage`, toggles `Workbench` (`WorkspaceMode::IdeFull`), opens `TerminalDock`, previews a `4 MiB` PNG in `Media`, and clicks a `Zone 0` Approval Beacon.
* **Then:** Each tool opens without loss of active thread, cursor, PTY, or `ChangeId` state (`VER-SURF-26`). `Esc` closes overlays in LIFO order and never dismisses the sealed `SafetyCapsule`. `IdeFull` updates visibility presets over the same six `PartRegion` entities.

### CUJ 3: Airgap Preview Browser and Hybrid Media Handoff

* **Given:** `srxd` runs under `AirgapLocal` with an empty `browser_allowlist`. The workspace contains a `6 MiB` PNG, a `.svg` diagram, and a `14 MiB` PDF.
* **When:** The developer navigates `Preview Browser` to `https://example.com`, opens the PNG, SVG, and PDF in `Media`, and clicks `"Open in..."` on the PDF.
* **Then:** `srxd` rejects `https://example.com` with zero DNS resolution (`0 B` boot RSS before first open). The PNG renders out-of-process inside `srx-webview` (`<= 16 MiB` RGBA) and stays evicted on drawer close. The SVG shows sanitized source in `Open File` plus `"Open in..."`. The PDF displays metadata and calls `ExternalLauncher` with argv after `--` against the user-global allowlist.

### CUJ 4: Minimal Mobile Companion With Incremental Sync and Five Sheets

* **Given:** The developer opens Sharbh Mobile on a phone (`< 600 pt`) or tablet (`>= 600 pt`) paired to `srxd` through `srx-relay`.
* **When:** The user inspects the default screen, switches sessions in the left drawer, opens all five chat-header sheets while tokens stream, and approves a `Tier-3` `Cedar` command.
* **Then:** Unpaired state displays a direct `Pair` button. Incremental deltas arrive on `/api/v1/events/sse?protocol=v2` with `Authorization: Bearer` headers (never `?token=`). `libsrx_mobile` processes frames in an append-only reducer and keeps `ApprovalReady` in a non-droppable lane. The `Zone 0` Approval Beacon opens P-256 biometric confirmation. `Terminal` shows daemon-projected VT cells, `Open File` calls `/api/v1/files/read`, `Media` downloads `GET /api/v1/media/blob` (`<= 10 MiB`) into `0600` temp files, and `Preview Browser` shows `@eN` trees plus logs.

### CUJ 5: Correlation Trace and Failure Recovery

* **Given:** A Mobile `Open File` request or `srx-webview` navigation fails due to path traversal or a worker crash.
* **When:** The developer views the status banner and exports `.srxcap`.
* **Then:** The client surfaces a non-fatal status banner with a redacted reason and trace ID (`EXT_TAG_TRACE_CTX`). No silent error discard occurs. `srxd` restarts crashed workers inside the `shell.md` circuit-breaker limit (`3` crashes in `60 s`).

---

## Technical Plan (Architecture)

### 1. System Topology and Lifecycle Flows

All six surfaces share one `srxd` control plane and one unconditional `srx-kit::tools` contract from [shell.md](./shell.md):

```mermaid
flowchart LR
  UI["srx-ui Desktop (6 PartRegion Entities)"] -->|"1 DaemonWorker + bg executor"| SRXD["srxd Control Plane (under 50 MiB RSS)"]
  WEB["srx-web (0 B JS SSR + editor WASM)"] --> SRXD
  TUI["srx-tui (under 30 MiB RSS)"] --> SRXD
  TV["TV Kiosk (read-only wallboard)"] --> SRXD
  SRXD -->|"Lazy 0600 UDS (60 s reap)"| WV["srx-webview (@eN, logs, raster)"]
  SRXD -->|"SQLite STRICT v10 + Shadow Git"| STORE["srx-store & Worktrees"]
  SRXD -->|"0x00C9 Push Stream"| RLY["srx-relay (SSE v2 + Media Blob)"]
  RLY -->|"SSE v2 + Bearer Auth"| ABI["libsrx_mobile (8-Symbol C-ABI)"]
  ABI --> MOB["iOS SwiftUI & Android Compose"]
  RLY -->|"GET /api/v1/media/blob"| MOB
```

Lazy worker supervision and the dual-lane Mobile SSE v2 flow operate as follows:

```mermaid
flowchart LR
  D["Dormant (0 B RSS)"] -->|"First open"| S["Spawning"]
  S -->|"0600 UDS ready"| R["Ready"]
  R -->|"60 s idle"| P["Reap to Dormant"]
  R -->|"Crash or stall"| F["Failed (3 in 60 s breaker)"]
  F -->|"Manual restart"| S
  SSE["SSE v2 (id: seq, 256-ring)"] -->|"Evicted cursor"| RS["event: resync_required"]
  SSE -->|"Control / Approval"| CL["Control Lane (non-droppable)"]
  SSE -->|"Stream Delta"| DL["Delta Lane (coalesced, cap 64)"]
```

---

### 2. Desktop Session Unification and Hot-Path Execution

* **Six-region `PartRegion` entities and `self.oc` unification:** `IdeWorkbenchController` (`crates/srx-ui/src/shell.rs`) coordinates six child `Entity<T>` views: `TopBar`, `WorkspaceRail`, `MainStage`, `ToolDrawer`, `TerminalDock`, and `StatusBar`. `WorkspaceMode::ThreadFirst` (`Focus`) and `WorkspaceMode::IdeFull` (`Workbench`) flip visibility presets over the same six entities in `O(1)` (`VER-SURF-26`). Shared model state resides in one `Entity<DesktopModel>` observed by child views; action callbacks dispatch via `WeakEntity<SharbhDesktopView>`.
  * **Retirement of duplicate chat models:** This design retires the `15` legacy `DesktopTab` renderers, `self.ag` mock cards, and the duplicate `self.zed_agent` chat panel. Zed Delta provenance actions route through `self.oc` and `CMD_DELTA_*` (`CMD_DELTA_RECORD_OP` records turn operations).
* **Deferred Frame-0 boot (`FirstFrameBootState`):** `srx-ui` paints Frame 0 with OS monospace fonts and cached session headers stored at `$XDG_STATE_HOME/srx/session-headers.v1.json` (`0600`, `<= 64 KiB`, secret-scrubbed). Font hash checks, `shell.sync_daemon()`, `workspace.rescan()`, and PTY spawns run after Frame 0.
* **Sequential `DaemonWorker` plus `cx.background_executor()`:** `crates/srx-ui/src/daemon.rs` stays `gpui`-free, `tokio`-free, and `crossbeam`-free. It reuses `DesktopDaemonClient::spawn_worker()` with `std::sync::mpsc::sync_channel` and an injected `Box<dyn Fn() + Send + Sync>` wakeup callback. One persistent sequential `DaemonWorker` thread handles latency-sensitive interactive RPCs (PTY I/O, composer turns, approvals). Infrequent bulk reads (files, diffs, workspace rescans) run on GPUI's `cx.background_executor()`. `gpui_app.rs` invokes `WeakEntity::update` strictly under `#[cfg(any(feature = "gpui-native", feature = "gpui-headless"))]`.
* **Batched terminal `Element` and scrollback cap:** `gpui/pty.rs` paints each terminal grid in one custom GPUI `Element` keyed by `TerminalScreen::generation()`. Duplicate `session_output` and `session_scrollbacks` mirrors disappear. Active scrollback caps at `2,000` lines in `crates/srx-ui/src/terminal.rs`; background PTYs keep `0 B` in `srx-ui`. `CMD_SESSION_RESIZE` debounces by `50-75 ms`.
* **Bounded `4`-entry LRU cache and `Dormant0Hz`:** `IdeWorkbenchController` keeps a plain `<= 4`-entry in-memory LRU of `ChatNode` and `ReviewSummary` structs (zero `PackedViewportFrameV1` cache, zero `UiEffects` lease). Clicking a cached session paints under `4 ms`. Mutating actions stay locked until async hydration returns the fresh session `ChangeId`. `Window::observe_window_activation`, occlusion, and minimize callbacks call `set_window_dormant()` so idle windows stop at `0 Hz` (`PacingTier::Dormant0Hz`, [morph.md](./morph.md)).
* **Layout persistence and launchers:** `srx-ui` leaves `ui-state.v1.json` and `workbench-layout.v1.json` untouched because `#[serde(deny_unknown_fields)]` triggers `.bak` rotation on unknown fields during rollback. It stores geometry in `shell-layout.v2.json` (`0600`, `O_NOFOLLOW`, `<= 16 KiB`) per [shell.md](./shell.md). `v1 -> v2` migration maps `inspector_tab` slugs (`"approvals"|"diff"|"browser"|"media"`) into `ToolId` while forcing `tool_drawer = Closed` on cold boot. User-global `[desktop.launchers]` allowlists live in `~/.config/srx/config.toml`; `srx-kernel` rejects repo-local launcher overrides under `INV-SURF-02`.

---

### 3. Five Internal Tools Boundary (Aligned with `shell.md`)

| Tool | Scope and Lifetime | Desktop Mechanism | Mobile Mechanism | Security and Budget Boundary |
| :--- | :--- | :--- | :--- | :--- |
| **Preview Browser** | Session-scoped (`60 s` idle reap) | Lazy `0600` UDS `srx-webview` (`@eN` DOM, console/network logs) plus `ExternalLauncher` `"Open in System Browser"` | Chat-header sheet: `@eN` tree, console/network logs, plus system browser handoff | `0 B` boot RSS; zero Chromium CDP or SHM (`INV-GUI-12`); fail-closed `AirgapLocal`; zero DNS in `srxd` |
| **Review** | Worktree-scoped (`session.worktree_id`) | Virtualized unified and split diff via `0x00C8` (`<= 48 KiB`), canonical `hunk_hash`, AI-attribution risk sort ([SmartLens](https://arxiv.org/abs/2611.34377v1)), two-phase revert | Chat-header sheet: unified diff, inline comment add/resolve/reopen, `Zone 0` P-256 approvals | `srxd` computes `hunk_hash`; `RevertPhaseDto::Commit` fails closed on dirty-digest drift ([SWE-bench](https://arxiv.org/abs/2310.06770)) |
| **Terminal** | Session-scoped (`session.terminal_session_id`) | `TerminalDock` (`Cmd+J`), batched `alacritty_terminal` `Element`, `50-75 ms` resize debounce | Chat-header sheet: daemon-projected bounded VT cell grid from `srxd`/`srx-pty` + soft keys; `150 ms` debounce | `OSC 52` dropped; `OSC 8` gated; BiDi/control scrub ([Trojan Source](https://arxiv.org/abs/2111.00169v2)); `2,000`-line cap; pause WS on `BackgroundGrace` |
| **Media** | Session-scoped (evicted on close) | `srxd` `MediaStreamRegistry` (`512 MiB` cap, `0x00C5`); inline `PNG`/`JPEG`/`WebP` via `image` (`<= 10 MiB` file, `<= 16 MiB` RGBA); `ExternalLauncher` for SVG/PDF/A/V | `GET /api/v1/media/blob` (`<= 10 MiB`, `Bearer`, `nosniff`) into `0600` temp file for `ImageIO`/`PDFKit`/`AVPlayer` or `Coil`/`PdfRenderer`/`Media3` | Zero bespoke SVG rasterizer; zero `MPL-2.0` codecs; temp files deleted on `SuspendNow`/`DeviceRevoked` |
| **Open File** | Worktree-scoped | Centered `MainStage` (`StageMode::Editor` / `Split`, `Cmd+P`, `BufferRev` CAS against concurrent agent writes) | Read-only syntax sheet via `0x00C7` (`<= 48 KiB`), token spans from `srxd` keyword tokenizer | Confined `O_NOFOLLOW \| O_NONBLOCK` `(dev, ino)` on Unix; `FILE_FLAG_OPEN_REPARSE_POINT` + `BY_HANDLE_FILE_INFORMATION` on Windows; `LinearSecretMatcher` |

* **`ChangeId` vs. `hunk_hash`:** Session `ChangeId` identifies the latest committed turn state and gates mutations after session switches. Per-hunk `hunk_hash` is a BLAKE3 prefix computed by `srxd` over normalized hunk lines to anchor diff comments.
* **Two-phase revert semantics:** `RevertPhaseDto::Stage` snapshots the turn patch and current worktree dirty digest without modifying files. `RevertPhaseDto::Commit` verifies `expected_worktree_digest` matches the live worktree before applying the reverse patch; any drift aborts the revert.
* **P-256 biometric signing protocol:** QR pairing stores the device P-256 public key in `paired_devices.bio_p256_spki`. For each `Tier-3` approval, `srxd` issues a single-use nonce in `approval_nonces`. The phone signs canonical approval bytes with its biometric-gated P-256 key, and `srx-relay` checks key and nonce via `CMD_DEVICE_APPROVAL_CHECK` (`0x00CA`).

---

### 4. Protocol, Wire Contracts, `srx-relay` SSE v2, and Frozen C-ABI

`CapFlags::QUOTA_POOL_V1 = 1 << 28` already exists in `crates/srx-proto/src/version.rs`. `shell.md` reserves `SHELL_DRAWER_V1 = 1 << 29`, and this RFC reserves `OPENCODE_SYNC_V1 = 1 << 30`. Trace and request correlation reuse wire `EXT_TAG_TRACE_CTX` (`0x0001`, `24` bytes) and `EXT_TAG_REQ_ID` (`0x0002`, `8` bytes) inside `RpcEnvelope::ext_bytes` — zero DTO correlation fields added.

Every payload on `SocketPlane::Client` (`client.sock`) obeys `INLINE_PAYLOAD_CAP = 64 KiB` by capping inline RPC pages at `<= 48 KiB`. `CMD_MEDIA_OPEN` (`0x00C5`) passes media bytes via `FrameFlags::HAS_FD` sealed FD handoff or `<= 48 KiB` chunked reads.

| Opcode | Name | Request DTO (Key Fields) | Response DTO (Key Fields) | Cap / Error Behavior |
| :--- | :--- | :--- | :--- | :--- |
| `0x00C6` | `CMD_WORKSPACE_FILE_LIST` | `WorkspaceFileListReq { worktree_id, rel_dir, cursor: Option<String>, limit: u16 }` | `WorkspaceFileListResp { entries: Vec<FileEntryDto>, next_cursor: Option<String> }` | `limit <= 200`, `<= 48 KiB`; rejects traversal |
| `0x00C7` | `CMD_WORKSPACE_FILE_READ` | `WorkspaceFileReadReq { worktree_id, rel_path, start_line: u32, max_lines: u16, include_tokens: bool }` | `WorkspaceFileReadResp { text, tokens: Vec<SyntaxSpanDto>, next_line: Option<u32>, truncated: bool }` | `<= 48 KiB` UTF-8 per page; `O_NOFOLLOW` + secret scrub |
| `0x00C8` | `CMD_WORKTREE_DIFF_V2` | `WorktreeDiffV2Req { worktree_id, summary_only: bool, rel_path: Option<String>, cursor: Option<String> }` | `WorktreeDiffV2Resp { files: Vec<DiffFileSummaryDto>, hunks: Vec<DiffHunkDto>, next_cursor: Option<String> }` | `<= 48 KiB` per page; `Lane::Git`; `0x0025` kept intact |
| `0x00C9` | `CMD_EVENTS_SUBSCRIBE` | `EventsSubscribeReq { last_seq: u64, topics: Vec<String> }` | Persistent stream of `DaemonEventFrame { seq: u64, topic: String, payload_json: String }` | `<= 48 KiB` frame; `256`-event ring; slow-client drop |
| `0x00CA` | `CMD_DEVICE_APPROVAL_CHECK` | `DeviceApprovalCheckReq { device_id: [u8; 16], request_id: [u8; 16], nonce: [u8; 32], sig_der: Vec<u8> }` | `DeviceApprovalCheckResp { accepted: bool, reason: Option<String> }` | Atomic `paired_devices` + `approval_nonces` check |

* **Rollback-safe DTO evolution:** On `#[serde(deny_unknown_fields)]` structs (`ChatSessionRecord`, `DiffCommentListReq`, `DiffCommentAddReq`, `DiffCommentRecord`, `ChatRevertReq`), every new `Option<T>` field uses `#[serde(default, skip_serializing_if = "Option::is_none")]`. `srxd` emits those fields only when the peer negotiates `CapFlags::OPENCODE_SYNC_V1`. `DiffCommentAddReq` and `DiffCommentRecord` gain `session_id: Option<[u8; 16]>` and `worktree_id: Option<String>` to match the new SQLite index.
* **Single `srx-relay` push broker and `/api/v1/events/sse?protocol=v2`:** `srx-relay` holds one `0x00C9` subscription to `srxd`. It serves one priority-framed SSE v2 stream at `/api/v1/events/sse?protocol=v2` with `Authorization: Bearer` headers (deprecating `?token=` for native clients). Control and Approval events emit ahead of coalesced Delta chunks. Every frame carries monotonic `id: <seq>`. `Last-Event-ID` replays from a `256`-event ring buffer (`event: resync_required` if evicted). Slow consumers drop at `FF-065` byte bounds. Legacy v1 clients without `?protocol=v2` receive `event: snapshot` synthesized from the shared broker cache at `<= 1 Hz` (zero per-client `srxd` polling).
* **New `srx-relay` HTTP routes:**
  * `POST /api/v1/files/list`: JSON proxy to `0x00C6` (`Authorization: Bearer`, `400`/`403` on traversal).
  * `POST /api/v1/files/read`: JSON proxy to `0x00C7` (`<= 48 KiB` pages, `include_tokens: true` for Mobile syntax view).
  * `GET /api/v1/media/blob?worktree_id=<id>&path=<rel>`: authenticated download (`Authorization: Bearer`, `<= 10 MiB`, `413` above cap, `Content-Type` allowlist, `X-Content-Type-Options: nosniff`). Downloading `<= 10 MiB` into `0600` app-sandbox temp files satisfies `PDFKit`, `AVPlayer`, `PdfRenderer`, and `Media3` without custom `AVAssetResourceLoaderDelegate` auth shims.
* **Frozen eight-symbol `libsrx_mobile` C-ABI (`SRX_MOBILE_ABI_VERSION = 1`):** `crates/srx-mobile/include/srx_mobile.h` keeps its exact eight C symbols (`unsafe_code = "deny"` on the FFI shim). Hosts encode `postcard` `MobileRequest` frames into `srx_mobile_send_frame`, decode `MobileResponse` replies, and drain `MobileEvent` frames via `srx_mobile_poll_event`. New variants append strictly at the enum tails *after* `shell.md`'s three variants (`BgTasksSummary`, `MediaMeta`, `WorkerHealth`):
  * `MobileRequest::IngestSseChunk { seq: u64, frame_bytes: Vec<u8> }`
  * `MobileResponse::SseChunkApplied { last_seq: u64, resync_required: bool }`
  * `MobileEvent::SessionDeltaBatch { session_id: [u8; 16], seq: u64, ops_json: Vec<u8> }`
  * `MobileEvent::TerminalGridPatch { session_id: [u8; 16], rows: Vec<TerminalGridRow> }` (daemon-projected cells; `OSC 52` absent)
* **Dual-lane `MobileSession::events`:** One non-droppable Control/Approval lane holds `ApprovalReady`, `LifecycleChanged`, and `NetworkResetRequired`. One bounded Delta lane (cap `64`) merges rapid `SessionDeltaBatch` and `TerminalGridPatch` frames in place.

---

### 5. Six-Surface Symmetry and Layered Input Precedence

| Surface | Shell and Navigation | Five Internal Tools Behavior | Hard Invariant |
| :--- | :--- | :--- | :--- |
| **Desktop (`srx-ui`)** | Six `PartRegion` entities (`shell.md`), `Focus` / `Workbench`, `Cmd+K`, `Cmd+,`, `Zone 0` Beacon | `MainStage` (`Open File`) + `ToolDrawer` (`Review`, `Media`, `Browser`) + `Cmd+J` `TerminalDock` | `< 100 ms` boot, `<= 180 MiB` base PSS, `0 Hz` dormant, zero `tokio`/WebKit |
| **Mobile (`< 600 pt`)** | Left session drawer, `Pair` button, focused chat, `Zone 0` Beacon | Five chat-header sheets over `/api/v1/events/sse?protocol=v2` + `GET /api/v1/media/blob` | Eight-symbol C-ABI, zero `srx-editor`, P-256 biometric step-up |
| **Tablet (`>= 600 pt`)** | `NavigationSplitView` / `NavigationRail` + chat + side sheet | Right-aligned sheet for active tool; same SSE v2 + `libsrx_mobile` | Same C-ABI, `Compute Mesh`, `Sovereign Identity`, `abi_parity.rs` |
| **Web (`srx-web`)** | Zero-storage SSR shell (`0 B JS` on SSR/TV) + `/editor` `wasm32` island (`<= 2.0 MiB` gzip) | Static SSR diffs/files/thumbnails/snapshots; `script-src 'self' 'wasm-unsafe-eval'` strictly on `/editor` | Zero browser storage (`INV-SURF-06`, `specs/surfaces.md` §6.8), RBAC `401`/`403` |
| **TUI (`srx-tui`)** | Ratatui SSH panes + slash commands (`80x24` minimum) | Native Review/Terminal/Open File; `@eN` text Browser (`FF-097`); EXIF/Kitty Media | `< 30 MiB` RSS, `TERM=dumb`/`NO_COLOR` clean |
| **TV Kiosk (`--kiosk-tv`)** | Read-only 10-foot wallboard (`5%` overscan, `<= 2 Hz`) | Denies all five interactive tools and `"Open in..."`; KPIs + QR handoff | `INV-SURF-10` `TvKioskReadOnly`, zero secret/PTY output |

Input precedence resolves strictly in four layers (matching [shell.md](./shell.md)): `SafetyCapsuleLock` > Active Modal or Palette > `PTY Raw Lock` or `KeymapPreset::Sublime` two-stroke chord (`Primary+K Primary+D/B`) > Global Chrome (`Cmd+K` / `Cmd+Shift+P` / `Cmd+E`).

---

### 6. Subsystem Memory Budget and Benchmark Architecture

Per [specs/surfaces.md](../specs/surfaces.md) (`INV-SURF-14`), Desktop targets `<= 180 MiB` base PSS (`+60 MiB` at `4K`, `<= 320 MiB` active PSS), `srxd` targets `< 50 MiB` idle RSS, and `srx-tui` targets `< 30 MiB` RSS. Baseline numbers must be recorded in `srx-drive` before claiming optimization wins.

| Subsystem | Base Budget (`MiB`) | Active Ceiling (`MiB`) | Measurement Source |
| :--- | :---: | :---: | :--- |
| `srx-ui` shell, fonts, and GPU atlas | `<= 96` | `<= 140` | Native HIL (`smaps_rollup` / `phys_footprint`) |
| `alacritty_terminal` (`2,000`-line active PTYs) | `<= 20` | `<= 64` | `srx-drive` unit + native HIL |
| `4`-entry `ChatNode`/`ReviewSummary` LRU | `<= 12` | `<= 24` | `srx-drive` deterministic test |
| `Media` inline RGBA decode (`srx-webview`) | `0` | `<= 16` | Lazy worker PSS check (evicted on close) |
| `srx-webview` `@eN` idle/active helper | `0` | `<= 76` | Lazy worker PSS check (`60 s` reap) |
| **Total Desktop Multi-Process PSS** | **`<= 180`** | **`<= 320`** | Native HIL (`+60 MiB` allowance at `4K`) |

Deterministic `gpui-headless` CI tests live inside `crates/srx-drive/src/gates.rs` (zero duplicate benchmark harness in `srx-xtask`). Real Metal, Vulkan, and D3D11 Frame-0, VRR, `Dormant0Hz`, and OS PSS assertions run in native-GPU hardware-in-the-loop (HIL) benchmark runs.

---

## Alternatives Considered

### Alternative A: Strict OpenCode Minimalism Without Dual-Mode Switch

* **Pros:** Minimizes desktop chrome permanently and removes `WorkspaceMode::IdeFull` code paths.
* **Cons:** Forces developers who need multi-pane code editing and worktree boards to open an external editor.
* **Reason for Rejection:** `WorkspaceMode::IdeFull` acts as an `O(1)` visibility preset over the same six `PartRegion` entities. It keeps default chrome minimal and preserves multi-pane IDE workflows.

### Alternative B: Compact Four-Tab Bar (`Chat`, `Review`, `Terminal`, `Board`)

* **Pros:** Displays four top-level destinations with one click.
* **Cons:** Forces context switches away from the active thread and consumes vertical height on narrow phone screens.
* **Reason for Rejection:** Session-first canvases with `shell.md` drawers and Mobile chat-header sheets preserve conversation context and remove permanent tab bars.

### Alternative C: Retain Fifteen Legacy `DesktopTab` Renderers and Duplicate Chat Models

* **Pros:** Avoids updates to legacy `Board`-default assertions in `crates/srx-ui/src/gpui/tests.rs`.
* **Cons:** Keeps three separate chat state models (`self.ag`, `self.oc`, `self.zed_agent`) and duplicates focus arbitration inside `gpui_app.rs`.
* **Reason for Rejection:** Retiring legacy `DesktopTab` renderers, `self.ag`, and `self.zed_agent` chat panels onto `self.oc` removes split state and shrinks `gpui_app.rs`.

### Alternative D: External Chromium CDP SHM Streaming or Bundled OS WebView

* **Pros:** Delivers live interactive HTML/CSS rendering inside the drawer.
* **Cons:** Bundled WebKit/CEF adds heavy binary weight and CVE churn. System Chromium CDP remoting violates `INV-GUI-12` (untrusted SHM mapping), conflicts with `#![forbid(unsafe_code)]`, adds `150–300 MiB` RSS, and opens WebRTC/DNS/QUIC airgap bypasses.
* **Reason for Rejection:** Lazy `0600` UDS `srx-webview` (`@eN` DOM, console/network logs, `AirgapLocal`) plus `ExternalLauncher` `"Open in System Browser"` satisfies `v0.1.0` security, PSS, and `INV-GUI-12` rules. Live interactive pixel previews stay deferred to `v0.2.0` (`srx-design`, `FF-098`).

### Alternative E: Bespoke Pure-Rust SVG Rasterizer or In-Process Audio/Video Codecs

* **Pros:** Provides inline rendering for arbitrary SVGs, PDFs, audio, and video without external viewers.
* **Cons:** Mature Rust PDF/A/V/SVG crates (`symphonia`, `resvg`/`usvg`, `mupdf`, `ffmpeg`) violate `deny.toml` (`MPL-2.0`/`LGPL`/`AGPL`). A bespoke SVG subset rasterizer adds parser attack surface and breaks on `<text>`, CSS `<style>`, `<defs>`, and `<use>`.
* **Reason for Rejection:** Desktop decodes bounded raster `PNG`/`JPEG`/`WebP` (`<= 10 MiB`, `<= 16 MiB` RGBA) and routes SVG/PDF/A/V to `ExternalLauncher`. Mobile uses native OS viewers over `GET /api/v1/media/blob`.

### Alternative F: Two-Lane Full-Duplex `DaemonWorker` or `cx.background_executor()` Only

* **Pros:** A custom two-lane four-thread UDS demuxer isolates bulk reads on persistent sockets; executor-only removes `DaemonWorker` completely.
* **Cons:** A custom four-thread full-duplex demuxer adds reconnect and correlation complexity. Executor-only loses persistent ordering for interactive PTY keystrokes.
* **Reason for Rejection:** One persistent sequential `DaemonWorker` thread (reusing `DesktopDaemonClient::spawn_worker()` + `std::sync::mpsc`) handles interactive RPCs, while `cx.background_executor()` runs infrequent bulk reads.

### Alternative G: Separate `workbench-layout.v2.json` and Colliding Opcodes (`0x00C2..=0x00C5`)

* **Pros:** Isolates this RFC from `design/shell.md` changes.
* **Cons:** Creates four competing layout files, hard opcode collisions on `0x00C2..=0x00C5`, and conflicting `postcard` tail enum discriminants in `srx-mobile`.
* **Reason for Rejection:** Converging on `shell.md` (`shell-layout.v2.json`, `srx-kit::tools`, `0x00C2..=0x00C5` kept by `shell.md`, `0x00C6..=0x00CA` for `opencode.md`) enforces single-authority architecture.

---

## Risks and Mitigations

| Risk / Failure Mode | Impact | Likelihood | Concrete Mitigation |
| :--- | :--- | :--- | :--- |
| **`srx-webview` worker crash or stall** | Browser/Media drawer stalls | Medium | `shell.md` watchdog (`2 s` heartbeat, `5 s` warn, `15 s` hard stall, `3`-crash/`60 s` circuit breaker), redacted `.srxcap`, manual restart button. |
| **Client rollback with extended DTOs** | `#[serde(deny_unknown_fields)]` parse failure | High if unguarded | Gate on `CapFlags::OPENCODE_SYNC_V1 = 1 << 30`; mark fields `#[serde(default, skip_serializing_if = "Option::is_none")]`; omit when peer lacks flag. |
| **Slow Mobile SSE consumer / ring overflow** | Relay RAM spike or dropped approvals | Medium | `256`-event replay ring emits `event: resync_required`; drop slow clients at `FF-065` byte limit; non-droppable Control lane in `libsrx_mobile`. |
| **iOS `PDFKit`/`AVPlayer` auth header gap** | `401` on authenticated media stream | High if streamed directly | Download `GET /api/v1/media/blob` (`<= 10 MiB`, `Authorization: Bearer`) to `0600` app-sandbox temp file; delete on `SuspendNow`/`DeviceRevoked`. |
| **SQLite WAL contention on concurrent writes** | Daemon latency spikes | Low | Keep reads on WAL snapshot connections; track `kernel_db_lock_wait_us` in `DiagBundleDto`; cap `srx-relay` to one `0x00C9` push stream. |
| **Oversized inline RPC reply on `client.sock`** | `ProtoError::InlineCapExceeded` (`> 64 KiB`) | High if unpaged | Enforce `<= 48 KiB` cursor pagination on `0x00C6..=0x00C8`; use `FrameFlags::HAS_FD` or `<= 48 KiB` chunks on `0x00C5`. |
| **Untrusted repo config hijacks `"Open in..."`** | Arbitrary binary execution | Low | `srx-kernel` rejects repo-local `[desktop.launchers]` (`INV-SURF-02`); `ExternalLauncher` enforces user-global allowlist, argv after `--`, and sensitive-path denial. |
| **Decompression bomb in `image` decoder** | Worker OOM crash | Medium | Decode out-of-process in `srx-webview`; enforce `<= 10 MiB` file cap and `<= 16 MiB` RGBA allocation limit before decode. |
| **Regression from `gpui_app.rs` decomposition** | Broken tabs, focus, or shortcuts | High | Update `gpui/tests.rs` and add `opencode_desktop` E2E tests in Phase 3; keep `WorkspaceMode::IdeFull` preset tests green. |
| **Scale ceiling (concurrent sessions / PTYs)** | Memory exceeds `180 MiB` base PSS | Medium | Cap active PTY scrollback at `2,000` lines, LRU at `4` sessions, and reap idle `srx-webview` after `60 s`. |

---

## Non-Functional Requirements

### Security and Privacy

* `srx-ui` and `srx-webview` must preserve `#![forbid(unsafe_code)]`; `srx-mobile` keeps `unsafe_code = "deny"` on its FFI shim. `srx-ui` must pass `cargo xtask gui wall`, `cargo xtask gui linked-libs <binary>`, and `cargo deny check`.
* `ExternalLauncher` must reject `.env`, `.ssh`, `.git/config`, and `*.pem` paths and run allowlisted executables with argv after `--`.
* `srxd` must confine file reads with `O_NOFOLLOW | O_NONBLOCK` and `(dev, ino)` checks on Unix, and `FILE_FLAG_OPEN_REPARSE_POINT` plus `BY_HANDLE_FILE_INFORMATION` on Windows. `srxd` must fail closed under `AirgapLocal` with zero DNS resolution.
* Mobile clients must send `Authorization: Bearer` headers (never `?token=` for native apps). `srxd` must check `paired_devices` and consume `approval_nonces` atomically via `0x00CA`. Temporary media files on Mobile must use mode `0600` and delete on `SuspendNow` or `DeviceRevoked`.

### Performance and Latency

* Desktop must reach Frame 0 under `100 ms` (`FF-176`), `srxd` cold start under `150 ms`, session switch under `16 ms` (`< 4 ms` warm), keystroke-to-glass under `8 ms`, and `0` dormant wakeups/min.
* Multi-process Desktop PSS must stay `<= 180 MiB` base (`+60 MiB` at `4K`, `<= 320 MiB` active). `srxd` idle RSS must stay `< 50 MiB`. `srx-tui` RSS must stay `< 30 MiB`. `srx-webview` must keep `0 B boot RSS`.

### Rollout and Rollback

* **Additive schema and layout:** `KERNEL_V10_DDL` adds nullable columns and one index without mutating existing rows. `shell-layout.v2.json` leaves `ui-state.v1.json` and `workbench-layout.v1.json` untouched on disk for lossless rollback.
* **Capability-gated wire changes:** `CapFlags::OPENCODE_SYNC_V1 = 1 << 30` gates `0x00C6..=0x00CA` and optional DTO fields. Old clients receive zero unknown JSON fields.
* **Opt-in SSE v2:** `/api/v1/events/sse?protocol=v2` activates incremental deltas only on opt-in; legacy clients keep receiving `event: snapshot` from the shared push-broker cache.
* **C-ABI stability:** `srx_mobile.h` keeps its eight frozen symbols (`SRX_MOBILE_ABI_VERSION = 1`). All new `postcard` variants append strictly at enum tails after `shell.md`.

---

## Additional Resources

* [Minimal 2-Zone Shell](./shell.md) — Canonical `srx-kit::tools`, `shell-layout.v2.json`, `0x00C2..=0x00C5`, and `60 s` worker reap TTL.
* [Desktop Workbench RFC](./workbench.md) — Six-region `PartRegion` model, `WorkspaceMode`, and `alacritty_terminal` adapter.
* [Sublime Parity](./sublime.md) — `FF-176` boot budget, `FirstFrameBootState`, and `KeymapPreset::Sublime` two-stroke chords.
* [Adaptive Fidelity Spec](./morph.md) — `PacingTier::Dormant0Hz`, `Zone 0` `SafetyCapsule`, and optical rules.
* [Surfaces Spec](../specs/surfaces.md) — `INV-SURF-02`, `INV-SURF-06`, `INV-SURF-10`, `INV-SURF-14`, `INV-GUI-12`, and `VER-SURF-*`.

---

## Future Improvements

* **Interactive live browser preview (`v0.2.0`):** Design `srx-design` (`FF-098`) with an approved transport amendment if live DOM/pixel preview becomes required.
* **Pure-Rust PDF and audio/video workers (`v0.2.0+`):** Evaluate clean-room `Apache-2.0` decoders inside isolated sandbox workers.
* **Track B `Prangri` widget parity:** Mirror `ToolDrawer` and minimal session views in `SharbhDev/prangri` via `srx-kit::StranglerSeam`.
* **Windows thin-launcher DLL split:** Split `srx-ui` into a thin launcher plus signed DLL to reduce Defender cold-start scan delay.

---

## Detailed Implementation Plan

### Phase 1: Shared Kit, Wire Protocol, SQLite v10, and Config Lockdown

**Target Files:**
* `crates/srx-kit/src/lib.rs` and `crates/srx-kit/src/tools.rs` (Modify / Create per `shell.md`)
* `crates/srx-proto/src/version.rs`, `crates/srx-proto/src/daemon_rpc.rs`, `crates/srx-proto/src/codec.rs`, and `crates/srx-proto/src/surfaces.rs` (Modify)
* `crates/srx-store/src/ddl.rs`, `crates/srx-store/src/kernel_db.rs`, and `crates/srx-store/src/lib.rs` (Modify)
* `crates/srx-kernel/src/config.rs` (Modify)

**Changes:**
1. Export unconditional `srx-kit::tools` outside `#[cfg(feature = "editor")]`. Reuse existing `OverlayDispatcher::dismiss(kind)` and `pop_protected()`.
2. Reserve `CapFlags::SHELL_DRAWER_V1 = 1 << 29` and `CapFlags::OPENCODE_SYNC_V1 = 1 << 30` in `version.rs`.
3. Add opcodes `0x00C6..=0x00CA` and their `<= 48 KiB` DTOs in `daemon_rpc.rs`.
4. Add `#[serde(default, skip_serializing_if = "Option::is_none")]` fields to `ChatSessionRecord`, `DiffCommentListReq`, `DiffCommentAddReq`, `DiffCommentRecord`, and `ChatRevertReq`.
5. Add `uds_connects_total`, `kernel_db_lock_wait_us`, and worker health fields to `DiagBundleDto` (`daemon_rpc.rs:1244`).
6. Reuse `EXT_TAG_TRACE_CTX` (`0x0001`) and `EXT_TAG_REQ_ID` (`0x0002`) in `codec.rs`.
7. Add `KERNEL_V10_USER_VERSION = 10` and `KERNEL_V10_DDL` in `ddl.rs` and migration code in `kernel_db.rs`. Add nullable `worktree_id`, `terminal_session_id`, and `browser_profile_id` columns to `sessions`. Add nullable `session_id` and `worktree_id` columns plus an index to `diff_annotations`. Reuse existing `paired_devices` and `approval_nonces` tables.
8. Add `[desktop.launchers]` parsing in `srx-kernel/src/config.rs`. Reject repo-local `[desktop.launchers]` keys under `INV-SURF-02`.

**Exit Gate:** `cargo test -p srx-kit -p srx-proto -p srx-store -p srx-kernel`

---

### Phase 2: Daemon Handlers, `srx-webview` Raster Worker, and `ExternalLauncher`

**Target Files:**
* `crates/srxd/src/opencode.rs`, `crates/srxd/src/antigravity.rs`, `crates/srxd/src/lib.rs`, `crates/srxd/src/server.rs`, and `crates/srxd/src/rpc_lanes.rs` (Modify)
* `crates/srx-webview/Cargo.toml`, `crates/srx-webview/src/ipc.rs`, `crates/srx-webview/src/main.rs`, `crates/srx-webview/src/lib.rs`, `crates/srx-webview/src/types.rs`, `crates/srx-webview/src/profile.rs`, and `crates/srx-webview/src/pdf.rs` (Modify)
* `crates/srx-sys/src/desktop.rs` (Modify)
* `Cargo.toml`, `Cargo.lock`, and `deny.toml` (Modify)

**Changes:**
1. Route `0x00C8` (`CMD_WORKTREE_DIFF_V2`) onto `Lane::Git` in `rpc_lanes.rs`.
2. Register `0x00C6..=0x00CA` in `srxd/src/opencode.rs`, `lib.rs`, and `server.rs`. Emit optional DTO fields only when `OPENCODE_SYNC_V1` is negotiated.
3. Confine `0x00C6`/`0x00C7` reads with `O_NOFOLLOW | O_NONBLOCK` `(dev, ino)` checks on Unix and `FILE_FLAG_OPEN_REPARSE_POINT` on Windows. Scrub secrets with `LinearSecretMatcher`. Add lightweight keyword token spans for `include_tokens: true`.
4. Compute canonical `hunk_hash` values in `srxd`. Add AI-attribution risk sort fields from `ai_blame_spans`. Enforce dirty-digest drift checks inside `RevertPhaseDto::Commit`.
5. Host `MediaStreamRegistry` (`512 MiB` cap, `0x00C5`) in `srxd`. Serve bytes via `FrameFlags::HAS_FD` or `<= 48 KiB` chunks.
6. Remove `to_socket_addrs()` from `handle_browser_navigate` in `antigravity.rs`. Fail closed to `<branch>-<hash>.localhost` under `AirgapLocal`. Retain `srx-webview` child handles with `60 s` idle reap.
7. Add `0x00C9` push stream (`256`-event ring) in `server.rs`. Expose `uds_connects_total` and `kernel_db_lock_wait_us` in `DiagBundleDto`.
8. Implement `0x00CA` (`CMD_DEVICE_APPROVAL_CHECK`) using existing `paired_devices.bio_p256_spki` and `approval_nonces` CRUD in `srxd`.
9. Pin `image = "0.25"` with `default-features = false` and `features = ["png", "jpeg", "webp"]` in `Cargo.toml` and `srx-webview/Cargo.toml`. Audit transitive licenses against `deny.toml`.
10. Decode bounded `PNG`/`JPEG`/`WebP` (`<= 10 MiB` file, `<= 16 MiB` RGBA) inside `srx-webview`. Replace synthetic hash stripes in `pdf.rs` with PDF metadata and an `"Open in..."` signal.
11. Extend `srx_sys::desktop::ExternalLauncher` with `--` argv separation, user-global allowlist checks, and sensitive-path denial.

**Exit Gate:** `cargo test -p srxd -p srx-webview -p srx-sys && cargo deny check`

---

### Phase 3: Desktop `srx-ui` Six-Region Shell, Persistent IPC, and `Dormant0Hz`

**Target Files:**
* `crates/srx-ui/src/daemon.rs`, `crates/srx-ui/src/state.rs`, `crates/srx-ui/src/media.rs`, `crates/srx-ui/src/shell.rs`, `crates/srx-ui/src/terminal.rs`, `crates/srx-ui/src/antigravity.rs`, and `crates/srx-ui/src/gpui_app.rs` (Modify)
* `crates/srx-ui/src/gpui/mod.rs`, `assets.rs`, `capsule.rs`, `chrome.rs`, `code.rs`, `input.rs`, `inspector.rs`, `pty.rs`, `splits.rs`, `tokens.rs`, and `tests.rs` (Modify; note `tests.rs` loads via `#[path = "gpui/tests.rs"]` in `gpui_app.rs`)
* `crates/srx-ui/tests/live_desktop.rs` (Modify) and `crates/srx-ui/tests/opencode_desktop.rs` (Create)

**Changes:**
1. Keep `srx-ui/src/daemon.rs` `gpui`-free. Reuse `DesktopDaemonClient::spawn_worker()` with `std::sync::mpsc::sync_channel` and a `Box<dyn Fn() + Send + Sync>` wakeup callback.
2. Dispatch bulk file, diff, and rescan RPCs via `cx.background_executor()`. Wire `WeakEntity::update` strictly inside `gpui_app.rs` under `#[cfg(any(feature = "gpui-native", feature = "gpui-headless"))]`.
3. Reuse `shell-layout.v2.json` in `state.rs`. Persist Frame-0 session headers at `$XDG_STATE_HOME/srx/session-headers.v1.json` (`0600`, `<= 64 KiB`, scrubbed).
4. Split `SharbhDesktopView` into six `Entity<T>` views owned by `IdeWorkbenchController` (`shell.rs`). Share state via `Entity<DesktopModel>`.
5. Retire `15` legacy `DesktopTab` renderers, `self.ag` mock cards, and the duplicate `self.zed_agent` chat panel. Route Zed Delta actions through `self.oc` and `CMD_DELTA_*`.
6. Convert `gpui/pty.rs` to one batched GPUI `Element`. Set `MAX_TERM_SCROLLBACK_LINES = 2_000` in `terminal.rs`. Delete `session_output` and `session_scrollbacks`.
7. Add a `4`-entry in-memory LRU of `ChatNode` and `ReviewSummary`. Lock mutations until async refresh returns the fresh session `ChangeId`.
8. Call `set_window_dormant()` from `Window::observe_window_activation`, occlusion, and minimize callbacks.
9. Route `Open File` (`Cmd+P`) to `MainStage` per `shell.md`. Render bounded raster previews in `ToolDrawer::Media` and delegate SVG/PDF/A/V to `srx_sys::desktop::ExternalLauncher`.
10. Update legacy `Board`-default assertions in `gpui/tests.rs` and add `tests/opencode_desktop.rs`.

**Exit Gate:** `cargo test -p srx-ui --features gpui-headless && cargo build -p srx-ui --features gpui-native`

---

### Phase 4: `srx-relay` Push Broker, SSE v2, and `libsrx_mobile` Core

**Target Files:**
* `crates/srx-relay/src/gateway.rs` and `crates/srx-relay/tests/e2e_live_daemon.rs` (Modify)
* `crates/srx-mobile/src/types.rs`, `crates/srx-mobile/src/ffi.rs`, `crates/srx-mobile/src/companion.rs`, and `crates/srx-mobile/tests/abi_parity.rs` (Modify)

**Changes:**
1. Replace per-client `1 Hz` and `25 Hz` polling loops with one `0x00C9` push broker in `gateway.rs`.
2. Serve opt-in `/api/v1/events/sse?protocol=v2` with monotonic `id:`, `Last-Event-ID`, `256`-event ring, priority Control/Approval framing, `event: resync_required`, and `FF-065` slow-client drops.
3. Synthesize legacy v1 `event: snapshot` from the shared broker cache at `<= 1 Hz` with zero per-client `srxd` polling.
4. Accept `Authorization: Bearer` on SSE/WS and deprecate `?token=` for native apps. Validate P-256 approvals through `0x00CA` instead of `OnceLock` RAM maps.
5. Add `POST /api/v1/files/list`, `POST /api/v1/files/read`, and `GET /api/v1/media/blob` (`<= 10 MiB`, `413` above cap, `nosniff`).
6. Keep `crates/srx-mobile/include/srx_mobile.h` unchanged (eight frozen symbols). Append `IngestSseChunk`, `SseChunkApplied`, `SessionDeltaBatch`, and `TerminalGridPatch` *after* `shell.md`'s three tail variants in `types.rs`.
7. Split `MobileSession::events` in `ffi.rs` into a non-droppable Control/Approval lane and a coalesced Delta lane (cap `64`). Render daemon-projected VT rows in `companion.rs` with `OSC 52` dropped.
8. Update `abi_parity.rs` for `/api/v1/events/sse?protocol=v2`, `/api/v1/files/*`, and `/api/v1/media/blob`.

**Exit Gate:** `cargo test -p srx-relay -p srx-mobile && cargo build -p srx-mobile`

---

### Phase 5: Native iOS and Android Companion Shells

**Target Files:**
* `app/apple/Package.swift` (Modify: link `PDFKit`, `AVKit`, `AVFoundation`, `ImageIO` on `SrxMobileUI`)
* `app/apple/Sources/SrxMobileKit/{Bridge,Gateway,Store,Models}.swift` and `app/apple/Tests/SrxMobileKitTests/*` (Modify)
* `app/apple/Sources/SrxMobileUI/{SharbhRootView,Screens}.swift` (Modify)
* `app/android/app/build.gradle.kts` (Modify: pin `io.coil-kt.coil3:{coil-compose,coil-svg,coil-gif,coil-network-okhttp}:3.0.4` and `androidx.media3:{media3-exoplayer,media3-ui,media3-datasource-okhttp}:1.5.1`)
* `app/android/app/src/main/kotlin/dev/sharbh/app/ffi/SrxMobileBridge.kt`, `net/{GatewayClient,Models}.kt`, `ui/SharbhApp.kt`, and `test/kotlin/dev/sharbh/app/GatewayAndThemeTest.kt` (Modify)

**Changes:**
1. Update `Bridge.swift` and `SrxMobileBridge.kt` to encode and decode the new tail-only `postcard` variants after `shell.md`.
2. Switch SSE/WS auth to `Authorization: Bearer` and opt into `/api/v1/events/sse?protocol=v2`. Advance `lastSseEventId` and forward raw chunks to `libsrx_mobile`.
3. Replace silent `try?` discards on iOS with status banners. Replace raw `Thread { ... }.start()` on Android with lifecycle-scoped coroutines. Unify `ensureWritable()` in `GatewayClient.kt`.
4. Replace the nine-tab bar on both apps with a left session drawer (`NavigationSplitView` / `NavigationRail` on `>= 600 pt`), `Pair` button, focused chat, `Zone 0` Approval Beacon, and five chat-header sheets.
5. Download `GET /api/v1/media/blob` (`<= 10 MiB`) into `0600` app-sandbox temp files for `ImageIO`/`PDFKit`/`AVPlayer` and `Coil`/`PdfRenderer`/`Media3`. Delete those temp files inside `SharbhApp.kt` and `Store.swift` on `SuspendNow` or `DeviceRevoked`.
6. Pause PTY WS on `BackgroundGrace`. Keep `Compute Mesh`, `Sovereign Identity`, `Plugins`, and `TvWallboardView`/`TvKiosk` guards intact.

**Exit Gate:** `swift build --package-path app/apple --target SrxMobileKit && swift build --package-path app/apple --target SrxMobileUI` and `./gradlew :app:testDebugUnitTest` (Android CI)

---

### Phase 6: Cross-Surface Symmetry, `srx-drive` Gates, and Spec Reconciliation

**Target Files:**
* `crates/srx-web/src/{ui,server,daemon,workspace}.rs` (Modify)
* `crates/srx-tui/src/{app,render,daemon,runtime}.rs` (Modify)
* `crates/srx-site/src/routes.rs` (Modify)
* `crates/srx-drive/src/gates.rs` (Modify)
* `design/shell.md`, `design/workbench.md`, `design/README.md`, `specs/surfaces.md`, `features/freeze.md`, and `features/ledger.yaml` (Modify)

**Changes:**
1. Add `0 B JS` SSR static views for `Open File`, bounded `Media` thumbnails, and `@eN` `Preview Browser` snapshots in `srx-web`. Preserve `/editor` `wasm32` island (`<= 2.0 MiB` gzip) and zero browser storage.
2. Add `@eN` text Browser fallback (`FF-097`) and EXIF/Kitty `Media` previews in `srx-tui`.
3. Update `/migrate/opencode/` routes in `srx-site` (`js=0 wasm=0` on non-arcade routes — static docs/marketing pages outside `srx-arcade`).
4. Add cold-start, session-switch, keystroke-to-glass, `Dormant0Hz`, and PSS assertions in `crates/srx-drive/src/gates.rs`.
5. Assign exact IDs in `features/freeze.md` and `features/ledger.yaml`: `FF-223` (Desktop `self.oc` unification and `DaemonWorker`), `FF-224` (confined `0x00C6..=0x00C8` file/diff RPCs), `FF-225` (`srx-relay` `0x00C9` push broker and SSE v2), `FF-226` (`0x00CA` P-256 relay check and dual-lane `libsrx_mobile`).
6. Assign `VER-SURF-79..=VER-SURF-84` in `specs/surfaces.md`: `79` (cold start `< 100 ms`), `80` (session switch `< 16 ms`), `81` (keystroke `< 8 ms`), `82` (`Dormant0Hz` `0` wakeups/min), `83` (base PSS `<= 180 MiB`), `84` (SSE v2 + non-droppable Approval lane). Renumber duplicate `### 6.5 Sharbh Identity` (`specs/surfaces.md:1388`) to `### 6.13`.
7. Align `srx-webview` milestone text to `v0.1.0` `0F` across `specs/surfaces.md` and `features/freeze.md`. Cross-link `shell.md` and `workbench.md`.

**Exit Gate:** `cargo xtask docs check && cargo xtask research check && cargo xtask track check` (`track check` validates `features/ledger.yaml` parity with `features/freeze.md`)

---

### Verification Plan

* **Compilation & Mobile Build:**
  * Run `cargo check --workspace --all-targets`.
  * Run `cargo check --manifest-path crates/srx-xtask/Cargo.toml`.
  * Run `cargo build -p srx-mobile`.
  * Run `swift build --package-path app/apple --target SrxMobileKit`.
  * Run `swift build --package-path app/apple --target SrxMobileUI`.
  * Run `./gradlew :app:testDebugUnitTest` in Android CI.
* **Named Unit & Property Tests:**
  * `srxd`: Test `0x00C7` symlink (`O_NOFOLLOW`), FIFO (`O_NONBLOCK`), `> 48 KiB` paging, sensitive-path denial, and `LinearSecretMatcher`. Test `RevertPhaseDto::Commit` drift abort. Test `AirgapLocal` empty-allowlist deny with zero DNS lookup. Test `60 s` reap and `3`-crash breaker. Test `0x00CA` atomic nonce replay denial.
  * `srx-webview`: Test `PNG`/`JPEG`/`WebP` `<= 10 MiB` file cap, `<= 16 MiB` RGBA cap, and `pdf.rs` metadata-only output.
  * `srx-ui`: Test `shell-layout.v2.json` upgrade and lossless v1 rollback. Test `Board`-default migration in `gpui/tests.rs`. Test `Esc` LIFO preserving `Zone 0` `SafetyCapsule`. Test `ExternalLauncher` rejecting `.env`, `.ssh`, and `*.pem`.
  * `srx-relay`: Test `/api/v1/events/sse?protocol=v2` `Last-Event-ID` replay, `256`-event ring `resync_required`, priority Control framing, `FF-065` drop limit, legacy v1 broker-cache `event: snapshot`, `Authorization: Bearer`, and `GET /api/v1/media/blob` (`413` above `10 MiB`, `nosniff`).
  * `srx-mobile`: Run golden `postcard` wire-compatibility tests proving `shell.md` and pre-existing discriminants stay intact. Test `ApprovalReady` retention under `10,000`-chunk delta bursts. Test `OSC 52` drop. Test `0600` temp-file wipe on `SuspendNow`/`DeviceRevoked` and PTY WS pause on `BackgroundGrace`.
* **Static Analysis, License & Isolation Gates:**
  * Run `cargo clippy --workspace --all-targets -- -D warnings`.
  * Run `cargo deny check`.
  * Run `cargo xtask gui wall`.
  * Run `cargo build -p srx-ui --features gpui-native && cargo xtask gui linked-libs target/debug/srx-ui`.
  * Run `cargo tree -p srxd --no-default-features`. Confirm zero `rustls`, `iroh`, `wasmtime`, `libwebkit*`, or `openssl-sys` dependencies.
  * Run `cargo xtask docs check && cargo xtask research check && cargo xtask track check && cargo xtask validate`.
* **E2E, Parity & Surface Gates:**
  * Run `cargo test -p srx-ui --test opencode_desktop`.
  * Run `cargo test -p srx-web --test e2e_live_daemon`.
  * Run `cargo test -p srx-relay --test e2e_live_daemon`.
  * Run `cargo test -p srx-mobile --test abi_parity`.
  * Run `cargo run --manifest-path crates/srx-site/Cargo.toml -- check`. Confirm `js=0 wasm=0` on non-arcade routes.
  * Run `cargo test -p srx-drive --release --test drive` plus native-GPU HIL runs. Confirm Frame 0 `< 100 ms`, session switch `< 16 ms`, keystroke `< 8 ms`, `0` dormant wakeups/min, Desktop base PSS `<= 180 MiB`, and `srxd` idle RSS `< 50 MiB` (`VER-SURF-79..=84`).

---

## Research Evidence Base

* Agent change-review and risk signals guide `Review` hunk priority, AI-attribution sort order, and anchored comments ([SmartLens](https://arxiv.org/abs/2611.34377v1)).
* Research on invisible Unicode and BiDi attacks requires all surfaces to scrub unsafe control characters ([Trojan Source](https://arxiv.org/abs/2111.00169v2)).
* Patch benchmarks for multi-agent repositories define session-bound diff review and revert verification ([SWE-bench](https://arxiv.org/abs/2310.06770)).
