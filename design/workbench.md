# Sharbh Native GPUI Desktop Workbench Redesign

* **Author:** Sarvex ☠ Jatasra
* **Date:** 2026-12-26
* **Version:** `0.0.1`
* **Status:** Implemented (Waves 1–3 Complete; `VER-SURF-79` Verified)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Brand Design](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Icons Spec](./icons.md) | [Morph Spec](./morph.md) | [Sublime Parity](./sublime.md) | [OpenCode Surfaces](./opencode.md) | [T3 Code Parity](./t3code.md) | [Zed Parity](./zed.md) | [Antigravity Workbench](./antigravity.md) | [Shell Delta](./shell.md) | [Surfaces Spec](../specs/surfaces.md) | [Protocol Spec](../specs/proto.md) | [Feature Freeze](../features/freeze.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0005](../adr/0005-vt.md) | [Zed Dossier](../dossiers/zed/README.md) | [Zed Delta Dossier](../dossiers/zed-delta/README.md) | [Google Antigravity Dossier](../dossiers/google-antigravity/README.md) | [Design Index](./README.md)

## Overview

This RFC replaces the flat 7,800-line `crates/srx-ui/src/gpui_app.rs` prototype with a modular native GPUI desktop workbench. It combines an ORCA worktree and terminal command center with a Zed-style code workbench. The target user runs local repositories, multiple Git worktrees, live shell sessions, and agent runs on macOS, Linux, or Windows.

The redesigned desktop provides four visual zones:

1. A unified macOS titlebar with native traffic-light clearance on macOS and native window chrome on Linux and Windows. It holds the workspace indicator, `Cmd+K` command pill, and minimal layout toggles.
2. A collapsible left worktree and file rail. Each worktree binds its own root directory, open files, and shell sessions.
3. A center tiled workbench with a 1-or-2-pane horizontal or vertical split. It hosts GPU-painted monospace terminal panes alongside syntax-highlighted code panes.
4. A collapsible right inspector for agent runs, diff review, plan DAG, and pending approvals. Secondary tools (`Proposals`, `Report`, `Pairing`, worker diagnostics, theme, font, and CVD toggles) move into `Settings` and the `Cmd+K` command palette.

```mermaid
flowchart LR
  Title["Unified Titlebar (Cmd+K, Worktree)"] --> Rail["Left Rail (Worktrees, Files)"]
  Rail --> Stage["Center Stage (1 or 2 H/V Split)"]
  Stage --> Term["PTY Pane (alacritty_terminal + GPUI Element)"]
  Stage --> Code["Code Pane (StyledText + 20 SyntaxTokens)"]
  Stage --> Inspector["Right Inspector (Agent, Diff, Plan, Approvals)"]
```

## Analysis

Seven parallel Goldfish reviews (`egm-design`, `egm-codebase-details`, `egm-zoom-out`, `egm-comprehension`, `egm-implementation-readiness`, `egm-structural`, and `egm-inventive-catalyst`) audited the repository. They flagged six structural blockers:

### 1. GPUI Flex-`div()` Explosion, Root Repaints, and Proportional Font Bug

* `render_terminal_canvas` emits one nested flex `div()` per row and per `TerminalSpan`. Across tiled terminals, this creates 1,500 to 3,500 layout nodes and notifies one root `SharbhDesktopView` entity every 50 ms. That breaks frame-time budgets and `INV-SURF-14` (`VER-SURF-05` keystroke-scoped damage).
* Under default `DesktopFontProfile::SystemNative`, `gpui_app.rs` skips `.font_family(...)`, so code and terminal render in a proportional UI font. `ResolvedFontProfile::default().mono_family` uses `"ui-monospace"`, which is a CSS generic keyword and not a CoreText family name.
* **Resolution:** Paint each terminal grid with one custom GPUI `Element` (`window.paint_quad` plus cached `shape_line` runs supporting bold, italic, dim, underline, and exact pixel-to-cell `(row, col)` math). Render code panes with `uniform_list` and `StyledText::with_highlights(...)`. Resolve an OS monospace font (`Menlo` or `SF Mono` on macOS, `DejaVu Sans Mono` on Linux, `Consolas` on Windows, or verified `Sharbh Mono Nerd Font`) and notify only the target pane on PTY updates.

### 2. Synchronous UI-Thread UDS Polling Breaks Tiled Terminals

* `DesktopDaemonClient::execute()` opens a new Unix domain socket and runs a 3-frame handshake per RPC call. `start_live_stream_loop` calls `poll_selected_session_incremental()` synchronously on the GPUI main thread for only one selected session.
* With multiple visible tiled terminals, unselected panes appear frozen while synchronous socket connects stall frames.
* **Resolution:** Move daemon IPC (`CMD_SESSION_READ` across all visible sessions, `CMD_SESSION_WRITE`, and debounced `CMD_SESSION_RESIZE`) off the UI thread onto a persistent-socket worker on `cx.background_executor()`. Pace updates with `AdaptiveFramePacer` (`0 Hz` dormant, `<= 60 Hz` focused pane, `<= 10-15 Hz` background panes). Keep `ShmViewportReader` (`crates/srx-ui/src/shm.rs`) for Phase 2 zero-copy transport.

### 3. Modifier Conflation, `Cmd+K` Collision, and Multi-Pane Focus

* `handle_key_input_with_modifiers` merges `ctrl || platform` into `mod_primary` and intercepts `b/f/p/j/\`/s/k` before `TerminalLive`. This steals POSIX, Readline, Vim, and `tmux` shortcuts (`Ctrl+B`, `Ctrl+P`, `Ctrl+K`, `Ctrl+F`) from shells and agents.
* Existing tests also assert `Ctrl+K` clears `editor_line_buf`, and macOS terminals bind `Cmd+K` to clear scrollback.
* **Resolution:** On macOS, bind workbench, palette, split, and clipboard actions strictly to `Cmd+*` (`Cmd+C` copies selection when present; `Ctrl+C` sends `SIGINT` `0x03`). Pass `Ctrl+*` raw to focused terminals. On Linux and Windows, require `Ctrl+Shift+*` for workbench actions when a terminal pane has focus. Assign one GPUI `FocusHandle` per pane, restore focus on modal close, and route `Cmd+K` and `Settings` through `DesktopShell::overlays` (`OverlayDispatcher`) so LIFO `Esc` never dismisses pending `Cedar` approvals or `UndoToast`.

### 4. Theme, ANSI, Icon, 4 px Grid, and Sealed `SafetyCapsule` Drift

* `terminal.rs` and `gpui_app.rs` hardcode dark RGB and ANSI-16 palettes instead of reading `ThemeSpec::ansi()` from `srx-icons`. This violates `shunya-dark` (`#000000` OLED canvas), `hc-dark`/`hc-light` (`>= 7.0:1` contrast), and all 44 `cvd_safe` states.
* `gpui_app.rs` renders ASCII strings (`"</>"`, `"[]"`, `">_"`) instead of `srx-icons`'s 55 embedded SVGs (`DefaultIconRegistry`). It also mixes non-4 px pixel dimensions and renders approvals with plain chrome instead of the 4 hoisted sealed `SafetyCapsuleSet` statics.
* **Resolution:** Bind `tokens.rs` and `pty.rs` strictly to `ThemeSpec::{chrome, ansi, syntax, diff, safety}()` with zero hardcoded RGB fallbacks. Serve embedded `srx-icons` SVGs through a zero-disk `gpui::AssetSource` plus a small clean-room `Apache-2.0` chrome icon map. Align spacing to the 4 px grid and render pending approvals and gates with `SafetyCapsuleSet` tokens even when the right inspector is collapsed.

### 5. Memory Duplication, PTY Dimension Mismatch, and Terminal Gaps

* `SharbhDesktopView` keeps three copies of terminal output (`session_output`, `session_scrollbacks`, `terminal_emulators`) and never evicts exited sessions. This threatens the `180 MiB` PSS cap (`INV-SURF-14`).
* `gpui_app.rs` spawns PTYs at `120×36` against a `120×24` `TerminalScreen` and never calls the already-wired `CMD_SESSION_RESIZE`. `TerminalScreen` clamps to `240×80`, whereas `srxd` clamps to `20..=400 × 5..=200`. It also lacks DEC `?2004` bracketed paste, DECSTBM scroll margins (`CSI top;bot r`), wide CJK/emoji widths, line reflow, `Alt`/`Option` encoding, and `extract_selection`.
* **Resolution:** Wrap `alacritty_terminal = "0.26"` (`Apache-2.0`, approved as `Foundation` in `ADR-0005`) behind `crates/srx-ui/src/terminal.rs` as the single source of truth. Evict closed sessions immediately, align bounds with `srxd`, debounce `CMD_SESSION_RESIZE` (`50-75 ms` or drag-end), keep `OSC 52` hard-dropped, route `OSC 8` through `Osc8LinkGuard`, and run pastes through `DropPasteGuard::sanitize_text`.

### 6. Backward Compatibility, Security Boundaries, and Module Layout

* `UiStateStore` (`ui-state.v1.json`) uses `#[serde(deny_unknown_fields)]` with `schema_ver == 1`. Persist new workbench geometry in an additive sibling file `workbench-layout.v1.json` (`0o600`, `O_NOFOLLOW`, `.bak` rotation) so rollback remains lossless.
* Over 20 existing GPUI unit and live IPC tests import `srx_ui::gpui_app::{DesktopTab, InputTarget, SharbhDesktopView}`. Keep `gpui_app` as a stable Strangler compatibility facade delegating into headless controllers and thin GPUI presenters.
* `gpui_app.rs` calls `Command::new("git")` directly on the UI thread. Move all Git diff and hunk actions into `srxd` RPCs off the UI thread. Gate every new mutating action through one fail-closed `kiosk_tv` read-only check.
* Place GPUI presenters under single-word `crates/srx-ui/src/gpui/` (`mod`, `tokens`, `assets`, `chrome`, `rail`, `splits`, `pty`, `code`, `inspector`, `palette`, `kiosk`), gated behind `#[cfg(feature = "gpui-native")]` to preserve `K-INV-15` and `cargo xtask gui wall`.

## Goals vs. Non-Goals

* **In-Scope Goals (Phase 1):**
  * Modular decomposition of `gpui_app.rs` behind a compatible facade with zero regression in existing tests.
  * 3-zone ORCA + Zed hybrid layout: unified macOS titlebar, worktree-bound left rail, center 1-or-2-pane H/V split, collapsible right inspector, `Cmd+K` palette, and `Settings` modal.
  * `alacritty_terminal` adapter rendered via one batched GPUI `Element` (`shape_line` + `paint_quad`), `ThemeSpec::ansi()` colors, real OS/sidecar monospace fonts, bold/italic/dim/underline, selection, copy/paste, wheel scrollback, off-UI-thread multi-pane polling, and debounced `CMD_SESSION_RESIZE`.
  * Syntax-highlighted multi-tab code viewer and quick-edit (`uniform_list` + `StyledText` + pure-Rust Rust/TOML/YAML/JSON/Markdown/Cedar/Shell lexer mapped to 20 `SyntaxTokens`).
  * Zero-disk `gpui::AssetSource` for `srx-icons` embedded SVGs, 4 px grid, sealed `SafetyCapsuleSet`, additive `workbench-layout.v1.json`, and strict `INV-SURF-10` TV kiosk read-only enforcement.
* **Out-of-Scope Non-Goals (Deferred to Phase 2+):**
  * Arbitrary recursive N-pane `SplitTree` and drag-out multi-window docking.
  * Live `ShmViewportReader` (`PackedViewportFrameV1`) zero-copy transport.
  * External Tree-sitter C grammar crates, LSP semantic tokens, and full direct multi-line inline canvas editing.
  * Custom Linux/Windows client-side titlebars and Kitty graphics protocol.
  * Track B `Prangri` (`./prangri/`) changes.

## Alternatives Weighed

* **Patch `gpui_app.rs` styles in place:** Rejected because flex-`div()` explosion, proportional `SystemNative` fonts, synchronous single-session UDS polling, and 10 top-level chrome tabs cannot meet frame-time budgets or Day-0 usability.
* **Switch Track A desktop away from GPUI:** Rejected because GPUI 0.3 is vendored, audited (`zero-cbindgen`, `zero-option-ext`), and passes `cargo xtask gui linked-libs`.
* **Keep hand-rolled `TerminalScreen` in Phase 1:** Rejected because `alacritty_terminal` (`ADR-0005` `Foundation`) provides reflow, wide CJK/emoji widths, DECSTBM, `?2004`, and selection without duplicate parser code.
* **Build recursive N-pane `SplitTree` and full inline code editor in Phase 1:** Rejected to limit Phase 1 scope to visual craft and terminal fidelity before recursive docking.
* **Mutate `ui-state.v1.json` in place:** Rejected because `#[serde(deny_unknown_fields)]` and `schema_ver == 1` break rollback.
* **Name GPUI modules `crates/srx-ui/src/ui/*`:** Rejected because `srx_ui::ui::*` stutters, collides with `terminal.rs`, and breaks single-word naming.

## Key Decisions & Implementation Phases

1. **Phase 0 — Mechanical Decomposition:** Split `gpui_app.rs` behind its existing public facade into `crates/srx-ui/src/gpui/{mod,tokens,assets,chrome,rail,splits,pty,code,inspector,palette,kiosk}.rs` (`#[cfg(feature = "gpui-native")]`).
2. **Phase 1 — Tokens, Monospace Fonts, and SVG Assets:** Bind `ThemeSpec::{chrome,ansi,syntax,diff,safety}()`, resolve OS/sidecar monospace fonts, and add zero-disk `gpui::AssetSource` for `srx-icons`.
3. **Phase 2 — Background IPC and 3-Zone Hybrid Layout:** Move daemon IPC off the UI thread onto a persistent-socket worker (`AdaptiveFramePacer`), implement the 3-zone + 2-slot H/V split with persistent `ScrollHandle`s, drag-resize state machine, and unified macOS `TitlebarOptions`.
4. **Phase 3 — `alacritty_terminal` Adapter and Batched Terminal Element:** Wrap `alacritty_terminal` in `terminal.rs`, paint with one custom GPUI `Element` (`shape_line` + `paint_quad`), add selection, `DropPasteGuard`-sanitized copy/paste, wheel scrollback, and debounced `CMD_SESSION_RESIZE`.
5. **Phase 4 — Code Pane, `Cmd+K` Palette, and Daemon Isolation:** Wire multi-tab syntax-highlighted `code.rs`, route `Cmd+K` and `Settings` through `OverlayDispatcher` (with `Cmd` vs `Ctrl` separation and `kiosk_tv` gating), and move direct `Command::new("git")` calls into `srxd` RPCs.
6. **Phase 5 — Layout Persistence and Live Test Parity:** Persist layout in additive `workbench-layout.v1.json` and add `CMD_SESSION_RESIZE` handling and assertions to `crates/srx-ui/tests/live_desktop.rs`.

## Wave 2 Polish & Antigravity / Zed Delta Parity (Audited Against `4e18a26f`)

An audit of `origin/main` (`4e18a26f`) confirmed that Phase 1 modules under `crates/srx-ui/src/gpui/` now exist alongside `crates/srx-ui/src/antigravity.rs` (`2,266` lines) and `design/icons.md` (clean-room `Apache-2.0` icon IR that supersedes Lucide `ISC`). Eight verified polish and architecture gaps remain before the desktop workbench matches Zed, Zed Delta, and Google Antigravity 2.0 craft.

### Verified `origin/main` (`4e18a26f`) Polish Gaps

1. **Broken brand icon and static titlebar inset (`gpui/chrome.rs`, `gpui/assets.rs`):** `icon("sharbh-mark", ...)` falls through `resolve_ui_icon` to `UiIcon::Info`. Map `"sharbh-mark"` to `IconId::Trinity(TrinityIcon::SharbhMark)` with monochrome fill for titlebar clarity. Compute the macOS traffic-light inset dynamically (`76 px` windowed, `12 px` fullscreen via `window.is_fullscreen()`). Keep the native OS titlebar plus slim top bar through Checkpoint `0D` Phase B1 (`W1`–`W4`). Defer 3-OS custom CSD titlebars until `gpui 0.3.0` passes `0D`.
2. **Flat file rail without `FileIconResolver` (`gpui/rail.rs`):** `rail.rs` renders a flat 48-item list with generic `icon("file", ...)`. It bypasses the `100` clean-room `Apache-2.0` file icons and BiDi-safe `FileIconResolver` specified in [icons.md](./icons.md). Upgrade the rail to a collapsible directory tree with `FileIconResolver` icons. Tint file icons with `SyntaxTokens` roles only (zero alarm colors per `INV-SURF-13`).
3. **Legacy 13-tab dead end (`gpui_app.rs`, `9,679` lines):** `Board`, `Chat`, `Preview`, `Diff`, `Roadmap`, `Proposals`, `Approvals`, `Pairing`, `Report`, `Schedules`, `Plugins`, `Browser`, and `Settings` replace the center stage with unstyled legacy views (`0` `.hover()` states) under a `"<- Back to Workbench"` bar. Move `Chat`, `/btw`, `Schedules`, `Plugins`, `Browser`, and `Settings Search` (`antigravity.rs::filtered_settings()`, unused in `gpui/palette.rs`) into the modular `gpui/` shell and searchable `Cmd+,` Settings overlay (`Appearance`, `Editor & Keymap`, `Agent & Permissions`, `Devices & Pairing` with `< 1 s` `Revoke`, and `Diagnostics & Report`).
4. **True `ThreadFirst <-> IdeFull` dual-mode morph (`WorkspaceMode`):** Wire `WorkspaceMode::ThreadFirst` (default) and `WorkspaceMode::IdeFull` as an `O(1)` visibility, ratio, and `DensityProfile` (`Spacious` vs `Compact`) preset over `6` long-lived `PartRegion` GPUI sub-entities (`TopBar`, `WorkspaceRail`, `MainStage`, `DiffDrawer`, `TerminalDock`, `StatusBar`). This preserves cursor, PTY, and `ChangeId` state with `0` leaked observers (`VER-SURF-26`). Ship `ThreadFirst` immediately over live `srxd` worktrees, runs, plans, proposals, artifacts, diffs, and PTY sessions. Upgrade smoothly when `ThreadTimeline` turn-streaming RPCs land. Keep collapsible fixed-ratio docks (`Cmd+B`, `Cmd+J`, `Cmd+Alt+B`) through `0D` Phase B1.
5. **Zed Delta structured cards and `Agent Blame` provenance:** Replace plain `Vec<String>` chat transcripts with typed `ThreadCard` views (`Prompt`, `ToolCall`, `CommandBlock`, `DiffSummary`, `Approval`, `Handoff`). Add worktree-scoped conversation forking. Remove `hunk_index` from `compute_hunk_change_id` so hunk acceptance does not shift downstream IDs. Render clickable `ChangeId` provenance chips (`Turn N · title · short_id`) that jump from diff hunks to the source prompt.
6. **Real `EntityInputHandler`, virtualization, and visual craft:** Replace fake `"|"` `on_key_down` buffers (`gpui/palette.rs`, `InputTarget`) with one reusable GPUI `EntityInputHandler` `TextInput` wired to `srx_editor::ImePreedit`, `DefaultModalEngine::ime_suspended()`, and `DropPasteGuard` (`VER-SURF-36`). Replace the `MAX_CODE_RENDER_LINES = 600` cap in `gpui/code.rs` with `uniform_list` or `srx-grid` virtualization. Add typography hierarchy (`FontWeight::SEMIBOLD` headings and active tabs), active-pane border indicators, contrast-checked `focus_ring`, `shunya-dark` zero-shadow rules, `hc-*` `border_default`, and `:focus-within` parity for hover actions.
7. **Two-tier non-stealing `Cedar` approval contract and `OverlayDispatcher` dismiss API:** Pending approvals appear in a non-stealing titlebar Approval Beacon (`Alt+A`) without stealing keyboard focus. Opening the sealed `SafetyCapsule` (`SealedDark`, `SealedLight`, `SealedHcDark`, `SealedHcLight`) keeps `Esc` strictly blocked (`VER-SURF-27`) and shows this micro-hint: `"Approval pending. Press Alt+A to minimize, or choose Allow or Deny."` `Alt+A` minimizes the card back to the beacon without approval or denial. Add explicit `dismiss(kind)` and `pop_protected()` methods to `srx_kit::OverlayDispatcher`.
8. **Kiosk isolation, `RenderGuard` / `0 Hz` dormant, and `deny.toml` `gpui-native` gate:** Implement `gpui/kiosk.rs` as a separate read-only `TvWallboardView` (`NormalizedTileGrid`, `5%` overscan, `2 Hz` max). Wire `PartViewHost::flush_dirty` and `RenderGuard` per `PartRegion` entity with `AdaptiveFramePacer` `PacingTier::InteractiveNative { refresh_mhz }` (uncapped `> 120 Hz` VRR, `Dormant0Hz` idle halt per [morph.md](./morph.md) and [ADR-0021](../adr/0021-morph.md)). Pass a real `GpuiSurfaceBackend` descriptor into `DesktopShell::new`. Gate CI on `cargo deny check --features srx-ui/gpui-native`, because `all-features = false` in `deny.toml` currently skips optional `gpui-native` crates.

```mermaid
flowchart TD
    Daemon["srxd Daemon (Background Async Worker via srx-proto)"]
    Store["WorkbenchController + DesktopShell (srx-kit StranglerSeam)"]
    Icons["srx-icons (Clean-Room MIT IR + 22 Themes + 4 SafetyCapsules)"]
    Daemon -->|"Snapshots + Wakeups"| Store
    Icons --> Shell["6 Long-Lived PartRegion Entities (ThreadFirst / IdeFull)"]
    Store --> Shell
    Store --> Overlays["OverlayHost (Palette, Searchable Settings, SafetyCapsule)"]
    Store --> Kiosk["Read-Only TvWallboardView (--kiosk-tv, 2 Hz max)"]
    Shell --> Top["TopBar (Brand Mark, Mode Toggle, Beacon, Health)"]
    Shell --> Rail["WorkspaceRail (Worktrees, Dir Tree, FileIconResolver)"]
    Shell --> Stage["MainStage (ThreadCard, Code, Terminal, PlanDag)"]
    Shell --> Right["DiffDrawer (ChangeId Agent Blame, Hunk Review)"]
    Shell --> Bottom["TerminalDock (alacritty_terminal, PTY Raw Lock)"]
    Shell --> Foot["StatusBar (Posture, Keymap, Cursor, Health)"]
```

### Wave 2 Delivery Phases (Phases 6–9)

6. **Phase 6 — Visual Craft, Brand Icon, Tree Rail, and Focus Hierarchy:** Fix `"sharbh-mark"` resolution in `gpui/assets.rs`, add dynamic macOS fullscreen inset in `gpui/chrome.rs`, upgrade `gpui/rail.rs` to a collapsible tree with `FileIconResolver`, and apply `FontWeight::SEMIBOLD` hierarchy, `focus_ring`, `shunya-dark` zero-shadow rules, `hc-*` `border_default`, and `:focus-within` parity.
7. **Phase 7 — Six-Region `ThreadFirst / IdeFull` Morph and Provenance:** Mount `6` long-lived `PartRegion` entities with `DensityProfile` morphing and collapsible fixed-ratio docks (`Cmd+B`, `Cmd+J`, `Cmd+Alt+B`). Replace plain chat strings with typed `ThreadCard` views, add worktree-scoped conversation forking, remove `hunk_index` from `compute_hunk_change_id`, and render clickable `ChangeId` provenance chips.
8. **Phase 8 — `EntityInputHandler`, Searchable Settings, and Non-Stealing `SafetyCapsule`:** Build the reusable `EntityInputHandler` `TextInput` (`ImePreedit`, `DropPasteGuard`), consolidate legacy views into the searchable `Cmd+,` Settings overlay (with `antigravity.rs::filtered_settings()` and `< 1 s` device `Revoke`), add `dismiss` / `pop_protected` to `OverlayDispatcher`, and enforce the non-stealing `Alt+A` Approval Beacon plus `Esc`-blocked `SafetyCapsule` micro-hint.
9. **Phase 9 — Kiosk, Virtualization, `0 Hz` Pacing, and Verification Gates:** Implement `gpui/kiosk.rs`, wire `RenderGuard`, `AdaptiveFramePacer` `Dormant0Hz` halt, and `GpuiSurfaceBackend` telemetry, replace the `600`-line code cap with `uniform_list` / `srx-grid`, add `#[gpui::test]` (`VisualTestContext`) checks, and enforce `cargo deny check --features srx-ui/gpui-native` in CI.

### Trinity Alignment (Prangri and Shulni)

Wave 2 UI parity spans all three Trinity repositories:

* **Prangri ([SharbhDev/prangri](https://github.com/SharbhDev/prangri)):** `pn-core::OverlayDispatcher::pop_protected` blocks `Esc` on `SafetyModal`. `pn-widgets::SafetyCapsuleCard` omits shadows on `ShunyaDark`, supports `Alt+A` minimize, and shows `APPROVAL_ESC_MICRO_HINT`. `pn-widgets::ThreadTimelineWidget` provides `DensityProfile`, typed `ThreadCard` items, and `ChangeProvenance` chips. `pn-shell::PrangriWorkbench` exposes `density_profile` and `handle_escape`.
* **Shulni ([SharbhDev/shulni](https://github.com/SharbhDev/shulni)):** `sn-lsp` serves `textDocument/semanticTokens/full` and `textDocument/inlayHint`. Inlay hints show effect rows, `@crypto_leaf`, and contract counts inline. Track A `srx-ui` highlights `.sn` syntax directly in [syntax.rs](../crates/srx-ui/src/syntax.rs).
* **Cross-surface Wave 2 parity (`srx-kit`, `srx-tui`, `srx-web`):** `srx-kit::overlay` owns the shared `APPROVAL_ESC_MICRO_HINT` constant for `srx-ui` and `srx-tui`. `srx-tui::ApprovalModal` blocks `Esc`, toggles with `Alt+A`, and shows a header beacon. `srx-web` highlights `.sn` files, emits `--syn-attr`, `--syn-tag`, and `--syn-doc`, sets zero shadows on `shunya-dark` and `hc-*`, and renders a `0 B` JS approval beacon.

---

## Wave 3: Single-Authority Minimal Default Shell and Unified Tool Contract

### Single-Authority Boundary

This section is the single authority for the Sharbh `v0.1.0` default shell, `PartRegion` topology, `v2` layout file, `srx-webview` boundary, `srx-proto` drawer opcodes, and `srx-mobile` `postcard` tail order. It supersedes conflicting shell sections in [shell.md](./shell.md), [opencode.md](./opencode.md), [t3code.md](./t3code.md), [zed.md](./zed.md), and [antigravity.md](./antigravity.md). Domain parity specs stay scoped to their own features ([sublime.md](./sublime.md) owns `FF-175`–`FF-178`).

### Six `PartRegion` Topology and Default Preset

Keep six long-lived `PartRegion` entities: `TopBar`, `WorkspaceRail`, `MainStage`, `ToolDrawer` (evolved from `DiffDrawer`), `TerminalDock`, and `StatusBar`.

* **Cold start (`WorkspaceMode::ThreadFirst`):** Close `ToolDrawer` and `TerminalDock` (`drawer_open = false`, `terminal_drawer_open = false`). Show zero persistent shell or tool tab bars.
* **Peer `MainStage`:** Open `Thread` on zero-argument launch. Open `Editor` on cold `srx edit <file>` without a full repo scan. Warm attach switches to split view on wide windows (`>= 768 px`) and swaps on `NarrowDesktop` (`600–767 px`).
* **Progressive editor tabs:** Hide the Editor buffer strip when one clean buffer is open in `ThreadFirst`. Show a 1-line Sublime buffer strip when two or more buffers, dirty drafts, or `FF-176` split tabs exist.
* **Mode morph:** Switch between `ThreadFirst` and `IdeFull` in `O(1)` through `Cmd+Alt+M` / `Ctrl+Alt+M` (`SPC w m` in SSH TUI, `VER-SURF-26`).
* **Orthogonal docks:** Keep bottom `TerminalDock` (`Cmd+J`) separate from right `ToolDrawer` so `Review` and `Terminal` stay open together.
* **`TopBar` (Zone 0):** Keep native macOS clearance (`76 px` windowed, `12 px` fullscreen in `gpui/chrome.rs`), the non-stealing `Alt+A` Approval Beacon (`Esc`-immune `SafetyCapsuleLock`), the mode toggle, and the `Tools` pill (`Cmd+Shift+P` / `Ctrl+Shift+P`). Update numeric health badges through `srxd` push wakeups (`0 Hz` dormant).

### Unified Tool Routing

| Tool | Mount Location | `v0.1.0` Behavior |
| :--- | :--- | :--- |
| **`Open File`** | `MainStage` Editor (`Cmd+P`) | Fuzzy `CompoundGotoQuery` picker; loads into the center Editor stage. |
| **`Review`** | Right `ToolDrawer` | Shared `HeadlessDiffReview` with hunk provenance and `UndoToast`. |
| **`Terminal`** | Bottom `TerminalDock` (`Cmd+J`) | `alacritty_terminal` batched GPUI `Element` (`2,000`-line cap, `50–75 ms` resize debounce, `PTY Raw Lock`, `Shift+Esc` exit). |
| **`Browser`** | Right `ToolDrawer` | `@eN` accessibility snapshot over `LoopbackPreviewProxy` (`<branch>-<hash>.localhost`, fail-closed under `AirgapLocal`) plus OS `"Open in Browser"`. |
| **`Media`** | Right `ToolDrawer` | EXIF-stripped PNG, JPEG, and WebP rasters (`<= 10 MiB` input, distinct from `MAX_MEDIA_FILE_BYTES = 512 MiB`, downscaled to `<= 2048×2048`, `<= 16 MiB` decoded RGBA, evict on close). PDF, audio, and video use OS `"Open in Viewer"`. |
| **`Plugins`** | Right `ToolDrawer` slot or `Cmd+,` | `UiSlotTree` summary (`TuiFallbackNode` on SSH TUI). |
| **`Background Tasks`** | Right `ToolDrawer` slot or `Cmd+,` | Unified rollup across `runs`, `tasks`, `schedules`, `subagents`, and `processes`. |

### `v0.1.0` `srx-webview` Boundary (`ADR-0001`)

Honor accepted [ADR-0001](../adr/0001-ui.md): `v0.1.0` ships zero embedded WebViews and zero DNS resolution in `srxd`. `crates/srx-webview/src/pdf.rs` currently paints synthetic hash stripes, so PDF, audio, and video hand off to OS viewers in `v0.1.0`. Pass confirmed confined local file paths (`O_NOFOLLOW`) to OS media players; external players cannot resolve custom `srx-media://` URIs. Live embedded browser frames (`srx-webview` or `Interop` Chromium SHM) and visual PDF rendering land in `v0.2.0`. Reconcile [surfaces.md](../specs/surfaces.md) §1.1, §1.4, §3.6, §6.1, and §6.4 to match this boundary.

For `v0.2.0` media and browser isolation, run two separate OS process roles from one `srx-webview` binary:

* **`srx-webview serve --mode media`:** Stateless, zero-network, zero-vault rasterizer for PDF (`hayro`, `Apache-2.0 OR MIT`) and untrusted SVG (`resvg >= 0.45`, `features = ["text"]`, bundled in-memory font bytes, `system-fonts` disabled). Ban `resvg:<0.45.0` and `usvg:<0.45.0` in `deny.toml`. Scan `FORBIDDEN_PDF_ACTIONS` across decompressed objects.
* **`srx-webview serve --mode browser`:** Stateful browser profile host with vault-domain network policy and independent lifecycle.
* **Limits and framing:** Use OS resident memory limits (Linux cgroup or `RLIMIT_DATA`, macOS RSS watchdog, Windows Job Object; never `RLIMIT_AS 64 MiB`), supervisor `500 ms` timeout kill and respawn, and `30 s` idle reap on `--mode media`. Separate IPC framing with a 1-byte tag (`0x01` JSON, `0x02` binary PNG/WebP with `u32` big-endian length).

### Single `v2` Layout File

Persist layout state in one additive file: `workbench-layout.v2.json` (`0o600`, `O_NOFOLLOW`, `flock`/`LockFileEx`, atomic rename, `.bak` rotation, `<= 16 KiB`). Key records by `repo_root_hash` (matching `UiStateStore`) so concurrent windows never overwrite each other. Keep `ui-state.v1.json` and `workbench-layout.v1.json` immutable as read-only migration sources. On conflict between `v1` files, `workbench-layout.v1.json` wins. Force `drawer_open = false` and `terminal_drawer_open = false` on every cold start.

### Disjoint `srx-proto` Opcodes and `CapFlags`

Reserve `CapFlags::SHELL_DRAWER_V1 = 1 << 29` immediately after `QUOTA_POOL_V1 = 1 << 28` (`crates/srx-proto/src/version.rs:209`). Intersect it inside `DaemonRuntime::handshake`. Reuse `EXT_TAG_TRACE_CTX` (`0x0001`, 128-bit `trace_id` validated on `X-Srx-Trace-Id`) and `EXT_TAG_REQ_ID` (`0x0002`, `u64` request ID).

| Opcode | Name | Notes |
| :--- | :--- | :--- |
| `0x00C2` | `CMD_WORKSPACE_FILE_LIST` | Confined directory listing for drawers and thin clients. |
| `0x00C3` | `CMD_WORKSPACE_FILE_READ` | Confined paged file read (`<= 64 KiB` inline cap). |
| `0x00C4` | `CMD_WORKTREE_DIFF_SUMMARY` | Lazy worktree diff summary list. |
| `0x00C5` | `CMD_WORKTREE_DIFF_FILE` | Per-file diff hunks with canonical `srxd` hashes. |
| `0x00C6..=0x00C9` | `CMD_BROWSER_{RESIZE,INPUT,HISTORY,CLOSE}` | Reserved for `v0.2.0` live browser control. |
| `0x00CA` | `CMD_MEDIA_STAT_RANGE` | Unified bounded media metadata and byte-range descriptor. |
| `0x00CB` | `CMD_BG_TASKS_SUMMARY` | Rollup (`<= 64 KiB` inline): `runs`, `tasks`, `schedules`, `subagents`, `processes`. |
| `0x00CC` | `CMD_WEBVIEW_HEALTH` | Separate from LLM worker opcodes (`0x031F..=0x0323`). |
| `0x00CD` | `CMD_WEBVIEW_RESTART` | Gated by `Cedar` and `TvKioskReadOnly`. |

Slots `0x00B7` and `0x00CE..=0x00CF` remain free.

### Frozen `srx-mobile` C-ABI and Two-Lane Queue

Keep `SRX_MOBILE_ABI_VERSION = 1` and the exact 8 exported symbols in `srx_mobile.h`. Serialize positional `postcard` tail appends in this strict order:

1. `IngestDeltaChunk`, `SessionDeltaBatch`, `TerminalGridPatch`.
2. `BgTasksSummary`, `MediaMeta`, `WorkerHealth`.

Add golden `postcard` byte-vector tests. Split `MobileSession::events` (`crates/srx-mobile/src/ffi.rs`) into a non-droppable Control lane (`ApprovalReady`) and a coalescing Delta lane. Keep the `PartRegion` ID enum free of `srx-editor` dependencies so `srx-kit --no-default-features --features std` and `srx-mobile` compile.

### Six-Surface Matrix and `srx-web` Zero-JS Media

| Surface | Default Posture and Key Bounds |
| :--- | :--- |
| **`CLI` (`srx`)** | `srx edit [-w] <file>` passes the OS wait pipe through `srxd`; `srx import sublime` parses passive JSON/JSONC. |
| **`Desktop` (`srx-ui`)** | Six `PartRegion` entities, `ThreadFirst` default, `<= 180 MiB` PSS, `0 Hz` dormant, `tokio`-free `DaemonWorker`. |
| **`SSH TUI` (`srx-tui`)** | Two-zone layout at `>= 100` cols (`Mini` overlay `< 100` cols), shared `HeadlessDiffReview`, `< 30 MiB` RSS, `Tab` isolated in Editor. |
| **`Web` (`srx-web`)** | Static SSR drawers use `script-src 'none'` (`0 B` JS) and same-origin `GET /api/v1/media/blob` (`Content-Security-Policy: sandbox`, `X-Content-Type-Options: nosniff`, `img-src 'self'`; zero `blob:` URLs, zero `media-src`, zero inline SVG in user media responses). `/editor` keeps the Document-vs-Worker CSP `wasm32` island (`FF-106` `<= 2.0 MiB` cap, `FF-185` zero browser storage; `VER-SURF-77` baseline `305,763 B` / `298.6 KiB` `dist` gzip). |
| **`Mobile` (`srx-mobile`)** | Frozen 8-symbol C-ABI, compact bottom sheets (`Compact`), tablet slide-overs (`Medium`, `768–1023 px`), read-only `Open File` or `<= 64 KiB` capped drafts per route, OS-native `Media` viewers over HTTP `206`. |
| **`TV` (`--kiosk-tv`)** | Read-only 2×2 `NormalizedTileGrid` (`5%` overscan, OLED shift, `60 s` stale lock, zero mutations, `INV-SURF-10`). |

### Keybindings, Pacing, and Execution Priority

Inherit [surfaces.md](../specs/surfaces.md) §3.7 for shortcuts: `Cmd+Shift+P` / `Ctrl+Shift+P` command and tool launcher, `Cmd+P` / `Ctrl+P` `Open File`, `Cmd+Alt+M` / `Ctrl+Alt+M` / `SPC w m` mode morph, `Cmd+J` `TerminalDock`, `Alt+A` Approval Beacon, and `Primary+K` strictly for two-stroke chords. Inherit [morph.md](./morph.md) for pacing (`InteractiveNative { refresh_mhz }` on active input or transitions; `Dormant0Hz` once settled or occluded).

Prioritize runtime root-cause fixes before new drawer tools:

1. Persistent `tokio`-free `DaemonWorker` UDS thread (`0` UI-thread socket calls).
2. Batched GPUI `Element` terminal renderer (`gpui/pty.rs`) and single scrollback source (`2,000`-line active cap).
3. Deferred Frame-0 boot (`SystemNative` fonts, background `sync_daemon()` and `workspace.rescan()`).
4. Retire `self.ag` mock cards and legacy `DesktopTab` renderers.
5. Extract `PartRegion` IDs from `#[cfg(feature = "editor")]`.

### Runtime State Reuse and `DaemonWorker` Contract

* **Single state host:** Reuse `DesktopShell` (`crates/srx-ui/src/shell.rs`) as the sole desktop state host; do not add a separate `WorkbenchStore`. Lazy-box `ide: Option<Box<IdeWorkbenchController>>` and `subsystems: Option<Box<IdeSubsystemsState>>` as the presenters for `WorkspaceMode::IdeFull` (`Board`, `Roadmap`, `Proposals`, `Plan`, `Debug`, `Tests`, `Notebooks`, `Problems`, `Output`, `DebugConsole`).
* **Shared workspace primitives:** Reuse `srx_proto::SurfaceKind`, `KeybindingResolver`, `CommandPalette::builtin_actions()`, `srx_kit::PartViewHost` (all six `PartRegion` slots), and `crates/srx-drive` for SLO verification.
* **Split `DaemonWorker` threads:** Run one persistent RPC dispatch thread plus one blocking push-subscription reader thread across UDS and Windows Named Pipes (`OwnedIpcHandle`). Route ingress through three lanes on one socket: Lane 0 non-droppable safety and input (`Cedar` decisions, `SESSION_WRITE`), Lane 1 latest-wins coalesced (`SESSION_RESIZE`, active fetch), and Lane 2 sheddable background (`sync`, rescans, `UiSlotTree` refreshes) with non-blocking `try_send`.
* **Scoped stream routing:** Route stateful PTY and daemon responses by `(WorktreeId, SessionId, stream_seq)` directly into owning state. Restrict `worktree_epoch` discarding to ephemeral view queries. Exempt global control-plane events (`Approvals`, `UiPressurePush`, `Settings`, `Schedules`).
* **IPC thread guard:** Enforce `ui.ipc.main_thread_calls_total == 0` at `srx-ui`'s IPC boundary (`DesktopDaemonClient` and `UiDaemonBridge`, never inside headless `srx-proto::LocalRpcClient`). Count in all builds and panic in debug/test only after UI-thread calls move off the main thread.
* **Approval and pill integrity:** Bind `payload_blake3: [u8; 32]` in `ApprovalDecideReq` and verify it in `srxd` before execution to prevent TOCTOU. Generate `<= 2 KiB` inline pill summaries and `blake3` CAS handles in `srxd` or `srx-agent`.
* **Off-thread raster decode and font epoch:** Decode local `v0.1.0` PNG, JPEG, and WebP rasters (`image 0.25`, `default-features = false`, `["png", "jpeg", "webp"]`) on GPUI's background executor within one shared `<= 32 MiB` decode and LRU cap (`<= 2048×2048`, `<= 16 MiB` RGBA8 per image). Read cached `doc.token_store` spans in `gpui/code.rs`, defer `EditorDocument::refresh_derived()` off file open, run `bg_font_verify` before `workspace.rescan()`, and tag terminal `ShapedLine` caches with a monotonic `font_profile_epoch`.
* **Build-safe deletion order:** Migrate callers and tests in the same phase that deletes each legacy enum (`BottomPanelTab`, `DockPanelKind`, `InspectorTab`, `BottomDrawerTab`, `AuxPaneTab`, legacy `DesktopTab` renderers).

### Wave 3 Risks and Mitigations

| Risk | Mitigation |
| :--- | :--- |
| `v1` rollback corruption | Keep `ui-state.v1.json` and `workbench-layout.v1.json` read-only; write `workbench-layout.v2.json` with `O_NOFOLLOW`, `flock`, atomic rename, and `.bak` rotation. |
| Stale `FocusRestoreStack` tokens | Validate focus target existence on pop; fall back to `MainStage` when a drawer closes or worktree switches. |
| `ApprovalReady` eviction on Mobile | Split `MobileSession::events` into a non-droppable Control lane and a coalescing Delta lane. |
| `DaemonWorker` queue saturation or `srxd` restart | Three-lane priority ingress, non-blocking `try_send`, zero auto-retry on non-idempotent mutations, and reconnect resync. |
| Approval payload TOCTOU | Verify `payload_blake3: [u8; 32]` server-side in `srxd` before execution and render Zone-0 opaque `alpha = 1.0` `SafetyCapsule`. |
| Local image decode PSS spike or UI stall | Decode off-thread on GPUI background executor, downscale to `<= 2048×2048` (`<= 16 MiB` RGBA8), and enforce one `<= 32 MiB` shared decode and LRU cap. |
| `NarrowDesktop` (`600–767 px`) split overflow | Swap `MainStage` instead of splitting on warm `srx edit` below `768 px`. |
| `srx-webview` version drift | Reconcile `specs/surfaces.md` §1.1, §1.4, §3.6, §6.1, and §6.4 with `ADR-0001` (`v0.1.0` zero embedded WebViews). |
| Security boundaries | Reuse `specs/surfaces.md` and `specs/sandbox.md` for `INV-GUI-07`, `O_NOFOLLOW`, `AirgapLocal`, `LinearSecretMatcher`, `TrustRank::UntrustedExternal`, and `Authorization: Bearer`. |

### Wave 3 Verification Commands

* Run `cargo fmt --check`.
* Run `cargo check -p srx-kit --no-default-features --features std`.
* Run `cargo check -p srx-mobile`.
* Run `cargo build -p srx-web --target wasm32-unknown-unknown --release --no-default-features`.
* Run `cargo deny check`.
* Run `cargo test --release -p srx-drive --features gpui-native --test drive`.
* Run `cargo xtask docs check`, `cargo xtask research check`, `cargo xtask track check`, `cargo xtask design check --strict`, and `cargo xtask site check --verify-target gh-pages --verify-target website`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Loop-Blinn curve rendering informs crisp GPU text and pane vector output. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | UI toolkit survey highlights maintenance risks in bespoke widget stacks. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Response-time thresholds (`100 ms`) motivate moving daemon IPC off the UI render thread. |
| [`2412.06090v1`](https://arxiv.org/abs/2412.06090v1) | `threat` | [terminal](../research/terminal.md) | Terminal CIA injection risks require `DropPasteGuard` and escape sanitization. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Trojan Source BiDi risks require stripping BiDi and control characters from untrusted snapshots. |
