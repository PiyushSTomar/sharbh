# Sharbh v0.1.0 Zed Editor, Zed Delta, Minimal Thread-First Shell, and Lazy Collaboration

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented (Waves 1–10) / Draft (Minimal Shell, Security Fixes, and Lazy Workers)
* **Date:** 2026-12-25
* **Standard:** ASD-STE100 Issue 9

This document specifies clean-room `Apache-2.0` parity for **Zed Editor** and **Zed Delta** across every Sharbh surface (`FF-155`–`FF-166`, `FF-204`–`FF-207`), plus the minimal `ThreadFirst` shell, 6-tool drawer dock, security remediations, and lazy out-of-process browser/collaboration design.
It excludes all `GPL-3.0` and `AGPL-3.0` code (`zed`, `delta-claude`), proprietary `DeltaDB`, Zed Cloud billing, and telemetry.

```mermaid
flowchart LR
    Cfg["Passive .zed JSONC (srx-kit)"] --> Ui["Desktop GPUI (srx-ui)"]
    Cfg --> Tui["Terminal TUI (srx-tui)"]
    Cfg --> Web["Zero-JS Web /delta (srx-web)"]
    Daemon["srxd DeltaDaemonState (0x00B8..0x00BF)"] --> Ui
    Daemon --> Tui
    Daemon --> Web
    Daemon --> Mobile["Mobile Companion (srx-mobile)"]
    Vcs["srx-vcs DeltaLog"] --> Cli["CLI srx zed / srx delta"]
    Site["sharbh.dev /zed and /migrate/zed"] --> Docs["design/zed.md"]
```

## 1. Surface Coverage (Implemented Waves 1–10)

| Surface | Crate | Capabilities | Security Boundary |
| --- | --- | --- | --- |
| Core Configs | `srx-kit` | Passive JSONC importers for `settings.json`, `keymap.json`, `debug.json`, `snippets/*.json`, `themes/*.json`. | Tighten-only merge. Strip unsafe keys, env overrides, and cloud URLs. |
| Provenance Engine | `srx-vcs` | Causal `DeltaLog` keyed on `ChangeId` and `patch_hash`, `ACP v2` event bridge, `Agent Blame`, virtual worktrees, immutable rewind. | Keyed BLAKE3 prompt digests only. Refuse `delta.dev`, `zed.dev`, and `zed.industries`. |
| Daemon RPC | `srx-proto`, `srxd` | Live `CMD_DELTA_*` opcodes (`0x00B8`–`0x00BF`): snapshot, record op, fork, switch, rewind, blame, comment, share. Atomic `delta_state.json` persistence (`0600`, `O_NOFOLLOW`, keyed HMAC key only). | Worker plane denied on mutations. Zero `gix` linkage in `srxd`. Zero raw prompts on disk. |
| Desktop GPUI | `srx-ui` | Relative line numbers, Git gutter marks, inline Edit Prediction, Inline Assistant, EOL `Agent Blame`, Classic/Delta toggle, Zed theme `players` peer cursor colors, full 8/8 `CMD_DELTA_*` live write-through (incl. `CMD_DELTA_RECORD_OP`), thread bar `Switch`/`Rewind`/live `Resolve`, virtual worktree and comment lists. | `K-INV-15` clean. Fail-closed workspace trust with TV kiosk guard. `TvKioskReadOnly` enforced. |
| Terminal TUI | `srx-tui` | `/zed` config import, style toggles, trust-gated task/debug, live `srxd` `/delta` fork/switch/rewind/blame/comment/resolve/share with offline fallback, Delta status badge. | Read-only kiosk guard. Secret and BiDi scrubbing on all lines. |
| Web Surface | `srx-web` | Workspace nav links to `/delta`. Zero-JS strict-CSP `GET /delta` and `GET /delta/thread` with `?thread=`, `?worktree=`, and `?blame=` filters and Virtual Worktrees list. Authenticated `/api/v1/daemon/delta{,/record,/fork,/switch,/rewind,/blame,/comment,/share}` JSON endpoints (8/8 RPCs). | `POST /delta` returns `405`. Unauthenticated API returns `401`. Strict blame path validation blocks traversal. |
| Mobile Companion | `srx-mobile`, `app/apple`, `app/android` | `MobileDeltaHubState` plus native SwiftUI and Jetpack Compose Delta views, `GatewayClient` `/api/v1/daemon/delta*` calls, and `srx://thread/` validation. | Frozen 8-symbol `srx_mobile.h` C-ABI unchanged. TV mutations blocked. Cloud hosts refused. |
| CLI DX | `srx` | `srx zed {import,audit}`, `srx delta {record,worktrees,comments,share,audit,status,log,blame,fork,switch,rewind,comment}`, plus `srx [path[:line[:col]]]`, `--diff`, `--wait`, `--add`, `--new`. | Typed `argv` validation. No shell interpolation. |
| Website | `srx-site` | Zero-JS, zero-WASM `/zed/`, `/migrate/zed/`, `/docs/guides/zed/`, `/schema/zed-settings.json`, and `/schema/delta-rpc.json` on `sharbh.dev`. | Strict CSP. `Full`-mode dossier link guards. |

## 2. Live Delta RPC Contract (`0x00B8`–`0x00BF`)

| Opcode | Name | Plane | Purpose |
| --- | --- | --- | --- |
| `0x00B8` | `CMD_DELTA_SNAPSHOT` | Read | Return active virtual worktree, causal ops, worktrees, and anchored comments. |
| `0x00B9` | `CMD_DELTA_RECORD_OP` | Control | Append scrubbed causal op and remap line-anchored comments. |
| `0x00BA` | `CMD_DELTA_WORKTREE_FORK` | Control | Fork lightweight virtual worktree at an existing op ID. |
| `0x00BB` | `CMD_DELTA_WORKTREE_SWITCH` | Control | Change the active virtual worktree pointer. |
| `0x00BC` | `CMD_DELTA_REWIND` | Control | Rewind worktree head pointer without deleting immutable ops. |
| `0x00BD` | `CMD_DELTA_BLAME` | Read | Resolve latest causal op for `file_path:line_1based`. |
| `0x00BE` | `CMD_DELTA_COMMENT` | Control | Add or resolve a line-anchored review comment. |
| `0x00BF` | `CMD_DELTA_SHARE` | Control | Emit `srx://thread/<id>?relay=<url>` for self-hosted relays only. |

--------------------------------------------------------------------------------

> [!NOTE]
> **Single-authority shell reconciliation (2026-12-26):** [workbench.md](./workbench.md) Wave 3 is the single authority for shared resting-shell `PartRegion` topology, `workbench-layout.v2.json`, the `v0.1.0` `srx-webview` boundary ([ADR-0001](../adr/0001-ui.md)), `CapFlags::SHELL_DRAWER_V1 = 1 << 29`, disjoint opcodes `0x00C2..=0x00CD`, and `srx-mobile` `postcard` tail order. Zed Editor and Zed Delta parity details remain in this document.

## Overview

This design replaces Sharbh's 36-surface desktop chrome with a minimal `ThreadFirst` shell on cold start. The default window displays one primary **Feed** and one collapsible side drawer that starts closed. One modifier shortcut (`Cmd/Ctrl+Shift+M`) switches the window non-destructively to the split-pane `IdeFull` layout.

Six primary drawer tools unify human and agent work over shared `srxd`-owned tool sessions: `files`, `review`, `terminal`, `media`, `browser`, and `background-task`. Each tool renders a bounded inline summary card inside the **Feed** and opens interactively in the side drawer (or as a tiled pane in `IdeFull`). `plugins` moves into `Cmd+,` Settings and the `Cmd+K` palette.

Zed Chat, Channels, peer cursors, follow mode, P2P CRDT editing, and voice calls unify into **Multiplayer Threads**. No collaboration chrome appears until a user joins a room or starts a call. Heavy engines (`srx-webview` and `srx-collab`) run in lazy out-of-process workers that use zero memory when closed.

### User-Facing Vocabulary

* **Thread:** One human and agent work session.
* **Channel:** One human-to-human message and voice room.
* **Multiplayer Thread:** One shared **Thread** with peer cursors and CRDT state. User-facing chrome drops the internal term "Delta".
* **Feed:** The primary scrolling view in `ThreadFirst`.
* **Files:** The file opener and editor tool (replaces the verb phrase "open file").
* **Blocking Approval:** An inline permission gate on the active **Thread** card, mirrored by the titlebar beacon and `SafetyCapsule`. It stays separate from post-hoc `review` diffs.

## The Problem

Sharbh's desktop crate (`crates/srx-ui`) accumulates 36 overlapping surfaces: 15 `DesktopTab` variants, 7 `AuxPaneTab` variants, 8 `InspectorTab` variants, and 6 `BottomDrawerTab` variants. That layout creates five concrete defects:

1. **Slow cold boot and high idle work:** `gpui_app.rs` (`11,757` lines) starts on legacy `DesktopTab::Board` (`L698`). It hashes sidecar fonts before `open_window` (`L11611-L11622`), runs synchronous `shell.sync_daemon()`, `load_workspace_zed_configs()`, and `workspace.rescan()` (up to `2,048` files), opens `README.md`/`Cargo.toml`, spawns a PTY, and allocates 15+ subsystem structs before Frame 0.
2. **Render-thread stalls:** `gpui/pty.rs` builds per-row `div().child(StyledText)` trees instead of one batched GPUI `Element`. `gpui/code.rs` tokenizes lines and scans comments/breakpoints linearly on every frame. `refresh_daemon()` executes 4 synchronous UDS calls on the UI thread, and `start_live_stream_loop` triggers full-window repaints at `20 Hz`.
3. **Live security and trust defects:** Three workspace trust booleans disagree; `AntigravityDeskState.settings_workspace_trusted` defaults to `true` (`antigravity.rs:143`). `WorkspaceSettingsModel::effective_for_project` (`srx-kit/src/types.rs:1266-1283`) lets untrusted repositories replace `browser_allowlist` and overwrite `auto_checkpoint_per_turn`. `zed_delta::build_share_link` accepts prefix bypasses (`http://localhost.attacker.example`, `@` userinfo, SSRF targets). `zed_collab.rs` omits `delta.dev` and follow-cycle checks. `DeepLinkGuard` has no confirmation modal for `srx://thread/`. `srx-webview` `AddToChat` omits `tainted_by_untrusted_read` tags. `zed_delta::scrub_text` misses token prefixes handled by `srxd/src/delta.rs`.
4. **Unbuilt engines and broken IPC framing:** `srx-webview` has no HTML/CSS/JS renderer; `WebviewPanelBridge` is an unattached queue stub; `pdf.rs` paints synthetic stripes, scans uncompressed bytes only (bypassed by `/FlateDecode`), and serializes up to `4 MiB` RGBA as `12-16 MiB` of JSON over a `1 MiB` IPC cap. Neither `loro` nor `str0m` exists in `Cargo.toml`; `LocalCrdtStore` is a key-value LWW map that overwrites concurrent text edits.
5. **Schema rollback traps:** `ui-state.v1.json` and `workbench-layout.v1.json` enforce `#[serde(deny_unknown_fields)]` with hardcoded tab allowlists. Editing `v1` in place breaks downgrade rollback and rotates user state to `.bak`.

## Goals

### Milestone `v0.1.0`

* **Cold-start latency:** Commit Frame 0 of `WorkspaceMode::ThreadFirst` in `<= 300 ms` (`p95`, `N >= 20` cold launches on a `10,000`-file repository). Defer font hashing, `workspace.rescan()`, and daemon sync past Frame 0.
* **Memory and frame budgets (`specs/surfaces.md`):** Keep native GPU `srx-ui` at `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS`), `srxd` at `< 50 MiB` RSS, GPUI frame time at `<= 8.33 ms` (`120 fps`, `p95 <= 6.0 ms`), and unopened out-of-process workers at `0 MiB`.
* **Minimal default shell and 6-tool dock:** Collapse 36 surfaces into 6 primary drawer tools (`files`, `review`, `terminal`, `media`, `browser`, `background-task`) with a quiet shortcut entry strip for manual invocation. Move `plugins` into `Cmd+,` Settings and `Cmd+K`. Keep `Approvals` inline and inside `SafetyCapsule`. Restrict `Debug` (DAP), `Tests`, `Notebooks`, `Roadmap`, and `Proposals` to `IdeFull`.
* **Non-destructive layout toggle:** Switch `ThreadFirst <-> IdeFull` with `Cmd/Ctrl+Shift+M` without dropping open buffers, PTYs, or `ChangeId` provenance.
* **Security remediation:** Fix all 6 live security defects (single fail-closed `workspace_trusted`, untrusted-repo settings clamp, strict URL authority and `delta.dev` refusal with `srx://thread/` confirmation modal and `AirgapLocal` block, `tainted_by_untrusted_read` tagging on browser imports, `ActorPrincipal` write separation, and unified secret scrubbing).
* **Safe persistence and IPC seams:** Freeze `v1` layout files, introduce `workbench-layout.v2.json` with a `v1 -> v2` upcaster, and add `proto_version` plus capability bitmasks to `srx-webview` and `srx-collab` handshakes.
* **Core native performance and telemetry:** Ship the batched GPUI terminal `Element`, revision-cached code highlight/comment indices, pure-Rust image and Markdown preview, local provenance (`Agent Blame`, virtual worktree fork/rewind, anchored comments), and live `SrxCapRing` boot/RSS/frame telemetry.
* **Compile-time linkage walls:** Enforce CI `cargo tree` checks confirming zero `iroh`, `loro`, `str0m`, `ort`, `wasmtime`, `gix`, `libwebkit*`, or `WebView2` in `srx-ui`, and zero `gpui`, `alacritty_terminal`, `iroh`, `str0m`, `libwebkit*`, or `srx-llm` in `srxd`.

### Milestone `v0.2.0`

* **Out-of-process browser and PDF renderer:** Spawn `srx-webview` on demand to stream bounded SHM/GPU RGBA8 frames into the GPUI drawer as `RenderImage` quads (preserving `SafetyCapsule` z-order and eliminating JSON pixel arrays). Decompress `/FlateDecode` streams before checking forbidden PDF actions.
* **Lazy collaboration worker:** Spawn an out-of-process `srx-collab` worker (`loro` text CRDT, `iroh`, `str0m` WebRTC voice, and `CMD_COLLAB_*` RPCs) only when a user joins a **Multiplayer Thread** or **Channel**. Terminate it after idle close to restore `0 MiB` overhead.

## Non-Goals

* Writing a custom HTML, CSS, or JavaScript browser engine inside `srx-ui`.
* Linking `libwebkit*`, `WebView2`, `mupdf`, `iroh`, `loro`, or `str0m` directly into `srx-ui` or `srxd`.
* Pure-Rust audio/video transcoding or interactive PDF form/JavaScript execution in `v0.1.0`.
* Arbitrary recursive N-window tear-off docking in `v0.1.0`.
* Supporting or dialing proprietary cloud services (`delta.dev`, `zed.dev`, `zed.industries`).

## Open Questions

None. All architectural and transport decisions are resolved in the Technical Plan below.

## Critical User Journeys (CUJs)

### CUJ 1: Cold Start into Minimal Thread-First Workspace

* **Given:** A user launches `srx-ui` against a `10,000`-file repository with zero previously opened drawers or collaboration rooms.
* **When:** The OS executes `srx-ui`.
* **Then:** Frame 0 commits in `<= 300 ms` showing the **Feed** in `WorkspaceMode::ThreadFirst`, collapsed rail, closed drawer, and zero collaboration chrome. Font hashing, `srxd` attach, and `workspace.rescan()` run asynchronously after Frame 0. `srx-ui` uses `<= 180 MiB` PSS, `srxd` uses `< 50 MiB` RSS, and zero `srx-webview` or `srx-collab` worker processes exist.

### CUJ 2: Dual-Projection Tool Use by Human and Agent

* **Given:** A user is inside an active **Thread** and either clicks `terminal` in the minimal shortcut strip or an agent executes a shell command.
* **When:** The `srxd`-owned tool session starts and emits output.
* **Then:** A bounded summary card appears inline inside the **Feed** at its causal step. Clicking the card opens the live `terminal` pane in the collapsible side drawer. Both human and agent act on the same `ToolSessionId`, with writes stamped by unforgeable `ActorPrincipal` (`HumanInteractiveUi` vs. `AgentToolCall`). Closing the drawer hides the viewport without killing the running shell.

### CUJ 3: Non-Destructive Mode Toggle (`ThreadFirst <-> IdeFull`)

* **Given:** A user has open buffers in `files`, an active PTY in `terminal`, and unresolved comments in `review` inside `ThreadFirst`.
* **When:** The user presses `Cmd/Ctrl+Shift+M` to enter `IdeFull`, edits across split panes, and presses `Cmd/Ctrl+Shift+M` again.
* **Then:** `IdeFull` reveals the left rail, split code canvas, terminal dock, and `Debug`/`Tests` panels without recreating `ThreadStream` or losing cursors, scrollback, or `ChangeId` provenance. Returning to `ThreadFirst` pins the active **Thread** plus the most recent drawer tool and parks `IdeViewState` safely.

### CUJ 4: Fail-Closed Untrusted Repository, Browser Taint, and Blocking Approval

* **Given:** A user opens an untrusted repository whose `.srx/` or `.zed/` config attempts to set `browser_allowlist` and disable `auto_checkpoint_per_turn`, and imports untrusted web content via `AddToChat`.
* **When:** An agent requests a shell command or file write.
* **Then:** `workspace_trusted` defaults to `false`, the untrusted repo config cannot widen `browser_allowlist` or disable checkpoints, the prompt carries `tainted_by_untrusted_read = true`, and a **Blocking Approval** card appears inline (plus titlebar beacon `Alt+A` and `Esc`-blocked `SafetyCapsule`). `TrustedChromeVault` autofill refuses agent calls without a `HumanGestureToken`. TV kiosk sessions return `SurfaceError::TvKioskReadOnly`.

### CUJ 5: Zero-State Multiplayer Thread and Lazy Worker Lifecycle (`v0.2.0`)

* **Given:** A user opens a self-hosted `srx://thread/<id>?relay=https://relay.example.org` link in a `ThreadFirst` window running under non-airgap egress.
* **When:** The user confirms the modal showing the relay host (rejecting `delta.dev`, `zed.dev`, `zed.industries`, userinfo `@`, and SSRF IPs; hard-blocked under `AirgapLocal`).
* **Then:** `srxd` spawns the lazy `srx-collab` worker (`loro` + `iroh` + `str0m`). One compact header pill displays peer presence, follow toggle, and voice controls. Peer cursors render in Zed theme `players` colors. Remote peers cannot invoke local agents, approve gates, or elevate workspace trust. Leaving the room and waiting out the idle grace period terminates the worker and returns its memory to `0 MiB`.

## Technical Plan (Architecture)

### 1. Process Boundaries and Linkage Walls

Sharbh splits the desktop shell across four OS processes. Heavy runtimes run only in lazy worker processes supervised by `srxd`.

```mermaid
flowchart LR
    Ui["srx-ui (GPUI thin presenter)"] -->|"UDS srx-proto"| Daemon["srxd (control plane, Cedar, PTYs)"]
    Daemon -->|"spawn on demand + UDS"| Web["srx-webview worker (browser and PDF)"]
    Web -->|"SHM or GPU RGBA8 handle"| Ui
    Daemon -->|"spawn on join + UDS"| Collab["srx-collab worker (loro, iroh, str0m)"]
```

Compile-time CI `cargo tree` gates enforce hard linkage walls:

* **`srx-ui` forbids:** `iroh`, `loro`, `str0m`, `ort`, `wasmtime`, `gix`, `libwebkit*`, and `WebView2`.
* **`srxd` forbids:** `gpui`, `alacritty_terminal`, `iroh`, `str0m`, `libwebkit*`, and `srx-llm`.

`srx-ui` owns GPU rendering, focus routing, overlays, and bounded viewport caches for visible panes only. `srxd` owns canonical **Thread**, `Run`, `DeltaDaemonState`, PTY descriptors, `Cedar` authorization, and lazy worker supervision.

### 2. Shell Geometry, 36-to-6 Surface Disposition, and Dual Projection

`srx-kit` defines one closed `ToolKind` enum (`Files`, `Review`, `Terminal`, `Media`, `Browser`, `BackgroundTask`) and five top-level `PartRegion` slots (`TopBar`, `Rail`, `MainStage`, `ToolDrawer`, `OverlayHost`). New `DesktopTab`, `AuxPaneTab`, or `InspectorTab` variants are forbidden.

| Legacy Surfaces (36 Total) | New Home | Allocation Rule |
| :--- | :--- | :--- |
| `Editor`, `FilesChanged` | `files` drawer tool + `IdeFull` splits | `Option<Box<FilesPresenter>>` |
| `Diff`, `Inspector::Diff` | `review` drawer tool (`Agent Blame`, comments, 3-way merge) | `Option<Box<ReviewPresenter>>` |
| `Sessions`, `Terminals`, `Output`, `Tasks`, `Processes`, `BottomDrawer::Terminal` | `terminal` drawer tool (interactive PTY) | `Option<Box<TerminalPresenter>>` |
| `Preview`, `Artifacts` | `media` drawer tool (image, Markdown, PDF preview) | `Option<Box<MediaPresenter>>` |
| `Browser`, `Aux::Browser` | `browser` drawer tool (`srx-webview` worker in `v0.2.0`) | Lazy worker + `Option<Box<BrowserPresenter>>` |
| `Board`, `Subagents`, `BackgroundTasks`, `Schedules`, `BottomDrawer::Tasks` | `background-task` drawer tool (managed runs and crons) | `Option<Box<TasksPresenter>>` |
| `Plugins`, `Marketplace`, `McpApps`, `Settings`, `Pairing`, `Report` | `Cmd+,` Settings modal and `Cmd+K` palette | Allocated only while modal is open |
| `Approvals`, `Inspector::Approvals` | Inline **Blocking Approval** card, `Alt+A` beacon, `SafetyCapsule` | Always reachable; never inside a drawer tab |
| `Chat` (human rooms) | **Multiplayer Thread** header pill (zero chrome until joined) | Lazy `srx-collab` worker in `v0.2.0` |
| `Debug`, `DebugConsole`, `Tests`, `Notebooks`, `Problems`, `Roadmap`, `Proposals` | `IdeFull`-only (`Cmd/Ctrl+Shift+M`) | `Option<Box<IdeViewState>>` |

Every drawer tool exposes two projections over the same `ToolSessionId`: a fixed-height inline card inside the **Feed**, and a live interactive view inside `ToolDrawer` (or a tiled pane in `IdeFull`). A minimal icon strip exposes all 6 tools for direct manual access without prompting an agent and without allocating unopened state.

Switching `ThreadFirst <-> IdeFull` via `Cmd/Ctrl+Shift+M` changes viewport projection only. Active `ToolSession` handles, PTYs, open buffers, and `ChangeId` provenance remain live in `srxd`. Returning to `ThreadFirst` keeps the active **Thread** and the most recent drawer tool open, and parks `IdeViewState`.

### 3. Canonical Protocol, `ActorPrincipal`, and Security Remediation

`srx-proto` defines one symmetric contract for human clicks and agent tool calls:

```text
ToolSession { id: ToolSessionId, kind: ToolKind, thread_id: ThreadId, state: ToolState, active_lease: Option<ActorPrincipal> }
ToolEvent   { session_id: ToolSessionId, actor: ActorPrincipal, seq: u64, summary: ScrubbedText, tainted: bool }
ActorPrincipal = HumanInteractiveUi | AgentToolCall { run_id } | RemotePeer { peer_id }
```

Every mutation passes through `srxd` with `ActorPrincipal` checked against `Cedar`:

* `AgentToolCall` cannot call `TrustedChromeVault` autofill (requires `HumanGestureToken`) or approve `Cedar` gates.
* `RemotePeer` cannot invoke local agents, approve gates, elevate workspace trust, or write protected paths.
* TV kiosk sessions return `SurfaceError::TvKioskReadOnly` on every mutating action.

All 6 live security defects are fixed before collapsing chrome:

1. **Single workspace trust flag:** Delete `AntigravityDeskState.settings_workspace_trusted` (`true`) and unify on one fail-closed `workspace_trusted: bool` (default `false`) synced with `srxd`.
2. **Untrusted repo settings clamp:** Update `WorkspaceSettingsModel::effective_for_project` (`crates/srx-kit/src/types.rs:1266-1283`) so `!trusted_repo_head` intersects (never replaces) `browser_allowlist` and cannot overwrite `auto_checkpoint_per_turn`, `default_thread_provider`, `default_thread_env_mode`, `default_prompt_delivery`, or `default_pr_base_branch`.
3. **Strict URL authority parser:** Replace prefix and substring checks in `zed_delta.rs` and `zed_collab.rs` with one shared authority parser. Refuse `delta.dev`, `zed.dev`, `zed.industries`, userinfo (`@`), non-HTTPS schemes (except exact `127.0.0.1` and `[::1]`), RFC1918 addresses, and link-local metadata IPs (`169.254.169.254`).
4. **`srx://thread/` confirmation and airgap block:** Extend `DeepLinkGuard` to parse `srx://thread/<id>?relay=<url>`. Always show a confirmation modal with the relay host before dialing. Hard-block room joins under `EgressTier::AirgapLocal`.
5. **Browser prompt-injection taint:** Mark prompts populated from `srx-webview` `AddToChat` or `SnapshotRefs` with `tainted_by_untrusted_read = true` in `ChatComposerState` so `srxd` keeps high-risk tools gated.
6. **Unified scrubbing and control-char rejection:** Replace `zed_delta::scrub_text` with the shared `LinearSecretMatcher` used by `srxd/src/delta.rs`. Reject `char::is_control()` on `file_path` in `add_comment`.

All IPC handshakes (`WebviewIpcRequest::Ping`, `srxd` attach, and `CobOp`) add `proto_version: u16` and `capabilities: u64`. Incompatible worker or peer versions fall back safely or prompt a restart instead of failing `serde` decode.

### 4. Async Frame-0 Boot (`<= 300 ms`) and 120 fps Render Loop (`<= 8.33 ms`)

* **Frame-0 path:** Initialize `SharbhDesktopView` directly onto `WorkspaceMode::ThreadFirst` with `rail_collapsed = true`, `drawer_open = false`, `active_tab` routed to the **Feed**, and `WindowBackgroundAppearance::Opaque` as default. Honor `FirstFrameBootState`: move sidecar font hashing, `shell.sync_daemon()`, `load_workspace_zed_configs()`, and `workspace.rescan()` to `cx.background_executor()`. Remove eager file opens and PTY spawns from `bootstrap_interactive_window()`.
* **Single background daemon worker:** Replace the 4 synchronous UDS calls inside `refresh_daemon()` with one multiplexed background task delivering coalesced immutable snapshots on vsync ticks.
* **Batched rendering:** Replace per-row `div().child(StyledText)` in `gpui/pty.rs` with one custom batched GPUI `Element`. Cache tokenized lines, gutter marks, comment flags, and breakpoint glyphs per `(rel_path, BufferRev)` in `gpui/code.rs`. Stop calling `flush_render_parts()` unconditionally on every frame.
* **Pacing:** Fix `BackgroundStream15Hz` to sleep `66 ms` (`15 Hz`), eliminate idle `20 Hz` full-window `cx.notify()` polling, and call `DesktopShell::record_frame_time_us` inside the live GPUI render loop.

### 5. Out-of-Process `srx-webview` SHM/GPU Transport and PDF Hardening (`v0.2.0`)

`srx-webview` runs as a sandboxed child supervised by `srxd`. It opens only when a user or agent invokes `browser` or visual PDF preview.

* **Frame transport:** Remove JSON integer-array `rgba_pixels` from `WebviewIpcResponse`. Transport rendered surfaces via OS GPU handle (`IOSurface` on macOS, `DXGI` on Windows, `DMABUF` on Linux) with fallback order: bounded POSIX SHM RGBA8 ring (`<= 4 MiB`, max `1024x1024`) -> read-only metadata and accessibility card on headless setups. Control messages stay JSON over UDS (named pipe on Windows).
* **Overlay z-order safety:** Paint frames inside `ToolDrawer` as GPUI `RenderImage` quads. Honor `OverlayDispatcher::webview_occluded()` so `SafetyCapsule` and `Cmd+K` always draw on top.
* **PDF hardening:** Decompress `/FlateDecode` object streams with bounded output limits before scanning for `/JavaScript`, `/JS`, `/Launch`, and `/OpenAction`.
* **Worker lifecycle:** Configure idle shutdown with `worker_idle_reap_secs` (default `30 s`, clamped `5..=300 s`). Checkpoint URL, scroll offset, and tab ID before exiting to return memory to `0 MiB`.

### 6. Lazy `srx-collab` Worker and Multiplayer Threads (`v0.2.0`)

* **Worker isolation:** Keep `loro` (text and tree CRDT replacing LWW `LocalCrdtStore` for document bodies), `iroh` QUIC sync, and `str0m` WebRTC audio inside a dedicated lazy `srx-collab` worker binary. Add `CMD_COLLAB_*` supervision RPCs in `srxd`. Neither `srx-ui` nor `srxd` links `loro`, `iroh`, or `str0m`.
* **Unified Multiplayer Threads:** Model Zed Channels and shared rooms as **Multiplayer Threads** inside the **Thread** switcher. Display zero collaboration chrome until joined. When joined, render one compact header pill holding peer count, follow toggle, mute/deafen, and leave controls.
* **Follow mode and cursors:** Reuse `srx_collab::live::FollowModeState` (cycle rejection, `MAX_FOLLOW_PEERS` cap, auto-unfollow on local edit). Project remote peer cursors into `gpui/code.rs` with Zed theme `players` colors.
* **Reap policy:** Terminate the `srx-collab` worker after `worker_idle_reap_secs` (default `30 s`) once the last room and voice call close.

### 7. Persistence Migration (`workbench-layout.v2.json`) and Observability

* **Frozen `v1` schemas:** Leave `ui-state.v1.json` and `workbench-layout.v1.json` untouched on disk so older binaries can roll back without triggering `.bak` rotation from `#[serde(deny_unknown_fields)]`.
* **New `v2` layout file:** Write `workbench-layout.v2.json` with `#[serde(default)]` optional fields (`mode`, `last_drawer_tool`, `rail_collapsed`, `drawer_open`, `ide_splits`, `worker_idle_reap_secs`). On first boot without `v2`, upcast `v1` through a bidirectional slug map (`Editor -> Files`, `Diff -> Review`, `Preview -> Media`, `Sessions/Terminal -> Terminal`, `Board/Tasks/Schedules -> BackgroundTask`, `Browser -> Browser`). Never migrate `workspace_trusted` or `auto_run_denied`.
* **Telemetry:** Emit boot-to-first-frame milliseconds, per-process RSS (`srx-ui`, `srxd`, `srx-webview`, `srx-collab`), worker spawn/crash/reap counters, and scrubbed `morph` duration into `SrxCapRing` and `srx diag top`. Propagate `EXT_TAG_TRACE_CTX` across `srx-ui <-> srxd <-> worker` IPC frames.

## Alternatives Considered

### Alternative A: Unqualified `<= 64 MiB` Total Idle RSS Cap (or Dirty-Only `64 MiB`)

* **Pros:** Forces minimal resident allocations inside `srx-ui`.
* **Cons:** Native Retina GPUI Metal/Vulkan swapchains plus CoreText glyph atlases use roughly `50-95 MiB` dirty RSS before opening a file.
* **Reason for Rejection:** Rejected by author: matching `specs/surfaces.md` (`<= 180 MiB` PSS / `<= 250 MiB` `VmRSS` for `srx-ui`, `< 50 MiB` for `srxd`, and `0 MiB` for unopened workers) avoids degrading GPU rendering or reporting headless-only benchmarks.

### Alternative B: Pull Live `srx-webview` Renderer and `loro` + `iroh` + `str0m` Collab Worker into `v0.1.0`

* **Pros:** Ships interactive web browsing, PDF rasterizing, text CRDT sync, and voice calls in one release.
* **Cons:** Neither renderer nor `loro`/`str0m` exists in `Cargo.toml` today. `specs/README.md` stages `srx-webview` (`v0.2.0`) and `srx-voice`/`srx-wasm` (`v0.4.0`).
* **Reason for Rejection:** Rejected by author: staging live workers to `v0.2.0` behind versioned `v0.1.0` IPC seams keeps `v0.1.0` deliverable on time.

### Alternative C: Embedded OS Child WebView, Detached Companion Window, or Text-Only Browser

* **Pros:** Reuses OS WebView engines or avoids cross-process pixel transport.
* **Cons:** Native OS child views paint over GPUI `SafetyCapsule` and `Cmd+K` overlays and jitter on resize. Detached windows split the single drawer workflow. Text-only views remove visual debugging and PDF inspection.
* **Reason for Rejection:** Rejected by author: out-of-process `srx-webview` streaming bounded SHM/GPU RGBA8 frames into GPUI `RenderImage` quads preserves overlay z-order and fixes the `1 MiB` JSON pixel array cap.

### Alternative D: Dedicated `Collab` Drawer Pane or Permanent `Channels` Sidebar

* **Pros:** Keeps collaboration controls constantly visible.
* **Cons:** Adds persistent chrome to cold boot and splits conversations across two competing chat interfaces.
* **Reason for Rejection:** Rejected by author: unifying Zed Channels into **Multiplayer Threads** with zero chrome until joined (one header presence/voice pill when active) keeps the default shell minimal.

### Alternative E: Keep `plugins` as a 7th Primary Drawer Tool and Retain `open file`

* **Pros:** Leaves all originally listed 7 tools in the primary drawer dock.
* **Cons:** `plugins` is a capability and settings surface rather than a live task workspace. `open file` mixes a verb phrase among noun tool names.
* **Reason for Rejection:** Rejected by author: folding `plugins` into `Cmd+,` Settings / `Cmd+K` and renaming `open file` to `files` produces 6 focused drawer tools.

### Alternative F: Restyle the 15 `DesktopTab`s and 7 `AuxPaneTab`s In Place

* **Pros:** Avoids deleting legacy view methods or migrating layout schemas.
* **Cons:** Keeps the `11,757`-line `SharbhDesktopView` god struct, duplicate state stores, and conflicting trust flags.
* **Reason for Rejection:** Rejected during architecture review: visual restyling alone cannot fix cold-boot stalls, trust conflicts, or surface sprawl.

### Alternative G: Link `iroh`, `loro`, `str0m`, `libwebkit*`, or `mupdf` Directly into `srx-ui` or `srxd`

* **Pros:** Removes cross-process IPC and worker supervision code.
* **Cons:** Breaks `0 MiB` unopened worker budgets, enlarges crash and security blast radius, and violates `cargo tree` linkage walls.
* **Reason for Rejection:** Rejected during architecture review: process isolation is required for memory ceilings, sandboxing, and clean licensing boundaries.

### Alternative H: Mutate `ui-state.v1.json` and `workbench-layout.v1.json` In Place

* **Pros:** Keeps a single layout filename on disk.
* **Cons:** Both schemas enforce `#[serde(deny_unknown_fields)]`, causing older binaries to rotate user state to `.bak` on downgrade rollback.
* **Reason for Rejection:** Rejected during architecture review: freezing `v1` and introducing `workbench-layout.v2.json` with a `v1 -> v2` upcaster keeps upgrades and rollbacks safe.

--------------------------------------------------------------------------------

## Non-Functional Requirements

* **Security & Privacy:** Fail-closed `workspace_trusted` (`false`), untrusted-repo settings clamp, strict RFC-3986 URL authority validation refusing `delta.dev`, `zed.dev`, `zed.industries`, userinfo `@`, and SSRF IPs, `AirgapLocal` hard-block, `srx://thread/` confirmation modal, `tainted_by_untrusted_read = true` on browser imports, `ActorPrincipal` and `HumanGestureToken` separation, `/FlateDecode`-aware PDF action scanning, `LinearSecretMatcher` scrubbing, and `SurfaceError::TvKioskReadOnly` on TV kiosks.
* **Performance & Footprint:** `<= 300 ms` Frame-0 cold open (`p95`, `N >= 20`, `10,000`-file repository), `<= 180 MiB` PSS / `<= 250 MiB` `VmRSS` for `srx-ui`, `< 50 MiB` RSS for `srxd`, `<= 8.33 ms` (`p95 <= 6.0 ms`) GPUI frame time, `0 MiB` for unopened workers, and configurable `worker_idle_reap_secs` (default `30 s`, clamped `5..=300 s`).
* **Rollout & Rollback:** Freeze `ui-state.v1.json` and `workbench-layout.v1.json` untouched on disk, write additive `workbench-layout.v2.json` with bidirectional slug mapping, keep deprecated `DesktopTab`/`AuxPaneTab` aliases during strangler cutover, and negotiate `proto_version` plus `capabilities` on all worker and peer handshakes.

--------------------------------------------------------------------------------

### Additional Resources

* [Minimal 2-Zone Shell](./shell.md)
* [Workbench Design](./workbench.md)
* [Surface Specifications](../specs/surfaces.md)
* [Specification Index](../specs/README.md)
* [Feature Freeze Ledger](../features/freeze.md)
* [Sharbh Workspace Rules](../AGENTS.md)

### Future Improvements

* **Two-slot drawer split:** Allow viewing two active drawer tools side by side (for example, `files` and `terminal`) before escalating to `IdeFull`.
* **Hardware-accelerated video playback (`v0.3.0+`):** Stream zero-copy `DMABUF`/`IOSurface` video frames inside `media` without CPU pixel copies.
* **Sandboxed WASI 0.3 plugin UI slots (`v0.4.0`):** Render verified third-party plugin controls inside `Cmd+,` Settings and `OverlayHost` under capability tokens.

## Detailed Implementation Plan

### Target Files to Create/Modify

#### Phase 1 (`v0.1.0`) — Security Fixes, Canonical Contracts, Async Boot, and `v2` Layout

1. **`crates/srx-proto/src/daemon_rpc.rs`** (Modify)
   * **Type / Scope:** Wire Protocol (`no_std + alloc`)
   * **Proposed Changes:** Add `ToolKind` (`Files`, `Review`, `Terminal`, `Media`, `Browser`, `BackgroundTask`), `ToolSession`, `ToolEvent`, `ActorPrincipal` (`HumanInteractiveUi`, `AgentToolCall`, `RemotePeer`), `proto_version: u16`, `capabilities: u64`, and `tainted_by_untrusted_read: bool` fields.

2. **`crates/srx-kit/src/types.rs`** (Modify)
   * **Type / Scope:** Headless UI Models (`wasm32`-clean)
   * **Proposed Changes:** Fix `WorkspaceSettingsModel::effective_for_project` (`L1266-L1283`) so `!trusted_repo_head` intersects (never replaces) `browser_allowlist` and cannot overwrite `auto_checkpoint_per_turn`, `default_thread_provider`, `default_thread_env_mode`, `default_prompt_delivery`, or `default_pr_base_branch`. Freeze `UiStateStore` `v1` fields. Deprecate `AuxPaneTab` as a routing alias onto `ToolKind`.

3. **`crates/srx-kit/src/part.rs`** (Modify)
   * **Type / Scope:** Layout Region Model
   * **Proposed Changes:** Lock top-level `PartRegion` slots to `TopBar`, `Rail`, `MainStage`, `ToolDrawer`, and `OverlayHost`. Add unit tests that reject extra top-level tab or region variants.

4. **`crates/srx-ui/src/antigravity.rs`** (Modify)
   * **Type / Scope:** Desktop Thread State
   * **Proposed Changes:** Delete fail-open `settings_workspace_trusted = true` (`L143`). Route trust checks to `DesktopShell`'s single fail-closed `workspace_trusted` (`false`). Mark `AddToChat` and `SnapshotRefs` payloads with `tainted_by_untrusted_read = true`. Move legacy tab state out of `AntigravityDeskState`.

5. **`crates/srx-ui/src/zed_delta.rs` and `crates/srx-ui/src/zed_collab.rs`** (Modify)
   * **Type / Scope:** Provenance and Collaboration Client Models
   * **Proposed Changes:** Replace prefix and substring URL checks with one shared RFC-3986 authority parser that refuses `delta.dev`, `zed.dev`, `zed.industries`, `@` userinfo, non-HTTPS schemes (except exact `127.0.0.1` and `[::1]`), RFC1918 addresses, and `169.254.169.254`. Replace `zed_delta::scrub_text` with `LinearSecretMatcher`. Reject `char::is_control()` on `file_path` inside `add_comment`. Delegate `set_peer_follow` to cycle-checked, capped follow logic.

6. **`crates/srx-ui/src/security.rs`** (Modify)
   * **Type / Scope:** Deep-Link Guard
   * **Proposed Changes:** Extend `DeepLinkGuard` to parse `srx://thread/<id>?relay=<url>`. Require a human confirmation modal displaying the relay host before connecting. Hard-block joins under `EgressTier::AirgapLocal`.

7. **`crates/srx-ui/src/state.rs`** (Modify)
   * **Type / Scope:** Layout Persistence
   * **Proposed Changes:** Freeze `WorkbenchLayoutV1` (`workbench-layout.v1.json`) untouched on disk. Add `WorkbenchLayoutV2` (`workbench-layout.v2.json`) with `#[serde(default)]` fields (`mode`, `last_drawer_tool`, `rail_collapsed`, `drawer_open`, `ide_splits`, and `worker_idle_reap_secs` defaulting to `30`, clamped `5..=300`). Add a `v1 -> v2` upcaster and bidirectional legacy-to-6-tool slug map without carrying over `workspace_trusted` or `auto_run_denied`.

8. **`crates/srx-ui/src/shell.rs`** (Modify)
   * **Type / Scope:** Desktop Shell Core
   * **Proposed Changes:** Own the single fail-closed `workspace_trusted: bool` (default `false`). Enforce `FirstFrameBootState` deferred flags. Record boot-to-first-frame latency, per-process RSS attribution, worker crash/reap counts, and scrubbed `morph` durations in `SrxCapRing`.

9. **`crates/srx-ui/src/gpui_app.rs`** (Modify)
   * **Type / Scope:** Desktop GPUI Root View
   * **Proposed Changes:** Boot directly to `WorkspaceMode::ThreadFirst` **Feed** (`rail_collapsed = true`, `drawer_open = false`, `WindowBackgroundAppearance::Opaque`). Move sidecar font hashing (`L11611-L11622`), `shell.sync_daemon()`, `load_workspace_zed_configs()`, `workspace.rescan()`, and `bootstrap_interactive_window()` PTY/file opens onto `cx.background_executor()`. Wrap tool presenters and `IdeViewState` in `Option<Box<T>>`. Wire non-destructive `Cmd/Ctrl+Shift+M` mode switching. Retain `DesktopTab` as a deprecated routing alias during cutover.

#### Phase 2 (`v0.1.0`) — 120 fps Pipeline, Dual-Projection Cards, Legacy Deletion, and CI Gates

10. **`crates/srx-ui/src/gpui/pty.rs`** (Modify)
    * **Type / Scope:** GPUI Terminal Presenter
    * **Proposed Changes:** Replace per-row `div().child(StyledText)` trees with one custom batched GPUI `Element` fed by a single `alacritty_terminal` viewport. Delete duplicate `session_output` and `session_scrollbacks` maps from `gpui_app.rs`.

11. **`crates/srx-ui/src/gpui/code.rs`** (Modify)
    * **Type / Scope:** GPUI Code Editor Presenter
    * **Proposed Changes:** Cache tokenized spans, gutter marks, comment flags, and breakpoint glyphs per `(rel_path, BufferRev)`. Skip re-tokenization and linear scans for unchanged lines.

12. **`crates/srx-ui/src/gpui/thread.rs` and `crates/srx-ui/src/gpui/chrome.rs`** (Modify)
    * **Type / Scope:** GPUI Feed and Chrome Presenters
    * **Proposed Changes:** Render fixed-height bounded inline cards for all 6 `ToolKind`s. Add the quiet shortcut strip for manual human tool access. Keep **Blocking Approvals** inline plus the `Alt+A` titlebar beacon and `SafetyCapsule`. Remove the internal term "Delta" from user-facing chrome. Hide collaboration chrome until a peer joins, then show one compact header pill.

13. **`crates/srx-ui/src/gpui/drawer.rs`** (Create) and **`crates/srx-ui/src/gpui/mod.rs`** (Modify)
    * **Type / Scope:** Unified Tool Drawer Presenter (`<= 600` lines)
    * **Proposed Changes:** Host the 6 lazy `ToolKind` views (`files`, `review`, `terminal`, `media`, `browser`, `background-task`) with an open-tool switcher. Fold `plugins` into `crates/srx-ui/src/gpui/palette.rs` (`Cmd+,` Settings and `Cmd+K`). Delete the 13 legacy `render_*_tab` methods from `gpui_app.rs`.

14. **`crates/srx-ui/src/daemon.rs` and `crates/srxd/src/lib.rs`** (Modify)
    * **Type / Scope:** Daemon IPC Client and Control Plane
    * **Proposed Changes:** Replace 4 synchronous UDS calls in `refresh_daemon()` with one multiplexed background IPC worker. Propagate `EXT_TAG_TRACE_CTX` across UDS calls. Fix `BackgroundStream15Hz` to sleep `66 ms`. Call `DesktopShell::record_frame_time_us` inside the live render loop. Enforce `ActorPrincipal` and `Cedar` checks on all `ToolSession` mutations inside `srxd`.

15. **`crates/srx-ui/src/gpui/tests.rs`** (Modify) and **`crates/srx-ui/tests/shell_minimal_v2.rs`** (Create)
    * **Type / Scope:** Unit and Integration Tests
    * **Proposed Changes:** Migrate the 6 coupled legacy tests (`L44`, `L250-L290`, `L536`, `L803`, `L912`, `L2380`). Test Frame-0 deferred boot, `Option<Box<T>>` zero allocation for unopened tools, `v1 -> v2` migration and rollback, all 6 security fixes, and `SurfaceError::TvKioskReadOnly`.

16. **`crates/srx-xtask/src/main.rs`** (Modify)
    * **Type / Scope:** Pure-Rust CI Verification CLI
    * **Proposed Changes:** Add `cargo xtask shell-wall` checking that `cargo tree -p srx-ui --all-features` excludes `iroh`, `loro`, `str0m`, `ort`, `wasmtime`, `gix`, `libwebkit*`, and `WebView2`, and `cargo tree -p srxd --all-features` excludes `gpui`, `alacritty_terminal`, `iroh`, `str0m`, `libwebkit*`, and `srx-llm`.

#### Phase 3 (`v0.2.0`) — Out-of-Process `srx-webview` SHM/GPU Transport and PDF Hardening

17. **`crates/srx-webview/src/ipc.rs` and `crates/srx-webview/src/pdf.rs`** (Modify)
    * **Type / Scope:** Sandboxed WebView Worker
    * **Proposed Changes:** Add `proto_version` and `capabilities` to `WebviewIpcRequest::Ping`. Replace JSON integer-array `rgba_pixels` with OS GPU handles (`IOSurface`, `DXGI`, `DMABUF`) falling back to a bounded POSIX SHM RGBA8 ring (`<= 4 MiB`, max `1024x1024`) and metadata/accessibility cards on headless setups. Decompress `/FlateDecode` streams with bounded output limits before scanning for forbidden PDF actions.

18. **`crates/srx-ui/src/subsystems.rs` and `crates/srx-ui/src/shm.rs`** (Modify)
    * **Type / Scope:** UI WebView Bridge and SHM Reader
    * **Proposed Changes:** Replace the `WebviewPanelBridge` queue stub with a live UDS/named-pipe client and SHM RGBA8 `RenderImage` reader. Honor `OverlayDispatcher::webview_occluded()` under `SafetyCapsule` and `Cmd+K`. Checkpoint and reap idle workers after `worker_idle_reap_secs`.

19. **`crates/srx-webview/tests/shm_pdf_security.rs`** (Create)
    * **Type / Scope:** Security and IPC Integration Test
    * **Proposed Changes:** Verify `1024x1024` SHM RGBA8 transfer without JSON pixel arrays, reject hidden `/JavaScript` inside `/FlateDecode` PDFs, confirm `OverlayDispatcher` occlusion blanking, and verify idle worker exit returns `0 MiB`.

#### Phase 4 (`v0.2.0`) — Lazy `srx-collab` Worker (`loro` + `iroh` + `str0m`)

20. **`crates/srx-collab/Cargo.toml`** (Modify) and **`crates/srx-collab/src/bin/srx-collab-worker.rs`** (Create)
    * **Type / Scope:** Lazy P2P Collaboration and Voice Worker
    * **Proposed Changes:** Add permissive `loro` text/tree CRDT and `str0m` WebRTC audio strictly inside the separate worker binary (never linked into `srx-ui` or `srxd`). Add `proto_version` to `CobOp`.

21. **`crates/srxd/src/collab_supervisor.rs`** (Create) and **`crates/srx-proto/src/daemon_rpc.rs`** (Modify)
    * **Type / Scope:** Daemon Worker Supervisor and RPCs
    * **Proposed Changes:** Add `CMD_COLLAB_*` RPCs (`join`, `leave`, `follow`, `voice_state`, `peer_cursors`) spawning `srx-collab-worker` only on explicit non-airgap join and terminating it after `worker_idle_reap_secs`.

22. **`crates/srx-collab/tests/lazy_collab_worker.rs`** (Create)
    * **Type / Scope:** Collaboration Integration Test
    * **Proposed Changes:** Verify concurrent `loro` text merges without LWW overwrites, follow-cycle rejection, `AirgapLocal` hard-block, `delta.dev`/`zed.dev`/`zed.industries` refusal, `RemotePeer` privilege denial, and worker termination after idle TTL.

#### Documentation and Backlog Sync (On Implementation)

23. **`design/README.md`, `design/workbench.md`, `design/zed.md`, and `specs/surfaces.md`** (Modify)
    * **Type / Scope:** Repository Design and Spec Docs (ASD-STE100 Issue 9)
    * **Proposed Changes:** Register the updated design doc in `design/README.md`. Align docs with the 6-tool dock, vocabulary, and `v0.1.0`/`v0.2.0` staging.

24. **`plan/tasks/t-shell-minimal-v1.md`** (Create) and **`plan/README.md`** (Generated via `cargo xtask backlog sync`)
    * **Type / Scope:** Backlog Ledger
    * **Proposed Changes:** Track phased implementation milestones under Checkpoints `0H` and `0J`.

### Verification Plan

* **Compilation & Linting:** Run `cargo clippy --workspace --all-targets -- -D warnings`, `cargo clippy -p srx-ui --features gpui-native --all-targets -- -D warnings`, and `rustfmt --edition 2024 --check` on touched files. Keep `#![forbid(unsafe_code)]`, `-D clippy::unwrap_used`, and `-D clippy::expect_used`.
* **Linkage Walls:** Run `cargo xtask shell-wall` plus `otool -L` / `ldd` binary inspection confirming zero `libwebkit*`, `WebView2`, `iroh`, `loro`, `str0m`, or `onnxruntime` linkage inside `srx-ui`.
* **Unit & Integration Tests:** Run `cargo test -p srx-proto -p srx-kit -p srxd`, `cargo test -p srx-ui --features gpui-native`, `cargo test -p srx-webview`, and `cargo test -p srx-collab`. Verify `v1 -> v2` migration and rollback, all 6 security fixes, `TvKioskReadOnly`, and zero worker PIDs on cold start.
* **Performance & Memory Benchmarks:**
  * Cold open (`N >= 20`, `10,000`-file repo): `p95 <= 300 ms`, `workspace_scan_deferred == true`, `daemon_attach_deferred == true`.
  * Idle footprint (`5 s` post-launch, closed drawer): `srx-ui <= 180 MiB` PSS (`<= 250 MiB` `VmRSS`), `srxd < 50 MiB` RSS, zero worker PIDs.
  * Teardown reclaim: after closing workers and waiting `worker_idle_reap_secs`, verify worker PIDs exit (`0 MiB`).
  * Live frame time (streaming + PTY + `10,000`-line scroll + `Cmd/Ctrl+Shift+M` toggle): `p95 <= 6.0 ms`, `p99 <= 8.33 ms`.
* **Docs & Backlog:** Run `cargo xtask docs check`, `cargo xtask backlog check`, and `cargo xtask version check` (`VERSION == 0.0.1`).

## Research Evidence Base

* Causal provenance for untrusted IDE extensions informs strict `.zed/` trust gates and passive JSONC loading ([VSGuard](https://arxiv.org/abs/2612.22547v1)).
* Agent change review and risk signals inform `Agent Blame` and anchored review comments ([SmartLens](https://arxiv.org/abs/2611.34377v1)).
* Inline edit prediction research informs single-word accept workflows and minimal interruption ([Next Edit Prediction](https://arxiv.org/abs/2508.10074v2)).
* Invisible Unicode and BiDi attack research mandates control-character scrubbing on every surface ([Trojan Source](https://arxiv.org/abs/2111.00169v2)).
* Causal operation ordering and fine-grained differencing inform `DeltaLog` and comment offset remapping ([Chronofold](https://doi.org/10.1145/3380787.3393680), [Fine-Grained Differencing](https://doi.org/10.1145/2642937.2642982)).
