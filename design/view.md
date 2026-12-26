# Sharbh v0.1.0 Desktop Tab Retirement and Unified Jump Routing

* **Author:** Sarvex ☠ Jatasra (`@sarvex`)
* **Version:** `0.0.1`
* **Status:** Implemented
* **Date:** 2026-12-26
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Workbench RFC](./workbench.md) | [Outliner Parity](./outliner.md) | [Shell Pointer](./shell.md) | [Antigravity Pointer](./antigravity.md) | [Sublime Parity](./sublime.md) | [OpenCode Surfaces](./opencode.md) | [T3 Code Parity](./t3code.md) | [Zed Parity](./zed.md) | [Adaptive Fidelity](./morph.md) | [Surfaces Spec](../specs/surfaces.md) | [Protocol Spec](../specs/proto.md) | [Kernel Spec](../specs/kernel.md) | [Feature Freeze](../features/freeze.md) | [Journeys Catalog](../journeys/README.md) | [Dossier Catalog](../dossiers/README.md) | [ADR-0001](../adr/0001-ui.md)

---

## Overview

This document defines the lean `v0.1.0` work to retire legacy desktop tabs and unify in-app jump routing. It builds directly on [workbench.md](./workbench.md) Wave 3 and leaves [outliner.md](./outliner.md) intact.

It introduces zero new `srx-proto` opcodes, zero new `CapFlags`, zero new ADRs, and zero new database schemas. It adds zero new runtime crates, zero new `srx-mobile` enum variants, and zero new `srx-web` routes.

---

## The Problem

1. **Unretired desktop tabs:** `crates/srx-ui/src/gpui_app.rs` (`14,421` lines) still defines 16 flat `DesktopTab` variants alongside `self.ag` and `self.zed_agent`.
2. **Duplicate layout types:** `crates/srx-kit/src/shell.rs` and `crates/srx-ui/src/state.rs` define two incompatible `WorkbenchLayoutV2` structs with `#[serde(deny_unknown_fields)]`. Four layout models overlap (`LayoutTree`, `EditorGrid`, `WorkspaceSplitState`, `CenterSplitMode`).
3. **Missing `"block_stack"` allowlist entry:** `crates/srx-ui/src/state.rs` rejects `"block_stack"` during cold-start sanitization of `active_drawer_tool`.
4. **Permissive mobile control lane fallback:** `crates/srx-mobile/src/ffi.rs` (`is_control_event`) ends with `_ => true`, which sends unknown future events to the unbounded Control lane.
5. **No single internal jump target enum:** Desktop, TUI, and CLI dispatch jumps across files, diffs, causal ops, threads, PTYs, and outliner notes through ad-hoc strings.
6. **Missing Logseq clean-room dossier:** `dossiers/logseq/README.md` (`AGPL-3.0`, `Disqualified`) does not exist yet on `origin/main`.

---

## Goals

* **Retire all 16 `DesktopTab` variants:** Route each variant to an existing `PartRegion`, `ToolId`, overlay, or `Settings` view on `DesktopShell`.
* **Consolidate chat and layout state:** Remove `self.ag` and `self.zed_agent` mocks so `self.oc` owns session state. Keep one `WorkbenchLayoutV2` struct in `srx-kit::shell`.
* **Fix two live safety defects:** Add `"block_stack"` to `state.rs` sanitization. Replace `_ => true` in `ffi.rs::is_control_event` with an explicit Control allowlist.
* **Add one pure jump enum:** Define `SrxRefUri` (`srx-ref://`) in `srx-kit` (`wasm32`-clean, `#![forbid(unsafe_code)]`, zero new dependencies). Dispatch locally to existing `srxd` RPCs.
* **Preserve existing authorities and invariants:** Keep [workbench.md](./workbench.md) Wave 3 and [outliner.md](./outliner.md) (`0x0810..=0x0817`) as active authorities. Keep `srx-kernel.db` at `user_version = 11`, `delta_state.json` at `schema_ver = 1`, and `96/96` wired journey tests.
* **Complete Logseq clean-room boundary:** Author `dossiers/logseq/README.md` (`Disqualified`, `AGPL-3.0`) with all six analytical frameworks.

## Non-Goals

* **No new protocol surface:** Add zero opcodes, zero `CapFlags`, zero daemon focus-presence brokers, and zero `CMD_VIEW_*` RPCs.
* **No new persistence file:** Add zero `universal-layout.v1.json` files and zero new SQLite tables. Keep `workbench-layout.v2.json`.
* **No new mobile or web surface:** Add zero `srx-mobile` `postcard` enum variants and zero `srx-web` `/view` token routes.
* **No duplicate outliner or embed engine:** Keep all Logseq-style notes, backlinks, queries, and future embeds inside [outliner.md](./outliner.md).
* **No new `OUTLINE` or block-unembed modal layer:** Keep existing `KeymapMode` (`CUA`, `Vim`, `Helix`), `FocusRegionRing`, and `PTY Raw Lock` (`Shift+Esc`).

---

## Critical User Journeys (CUJs)

### CUJ 1: Prefix Jump Across File, Symbol, Worktree, and Terminal

* **Given:** A developer opens a repository on Desktop with active `self.oc` threads and a PTY session.
* **When:** The developer presses `Cmd+P` (macOS) or `Ctrl+P` (Linux/Windows) and enters a `QuickAccessPrefix` query (`>`, `@`, `#`, `:`, `term `, `view `, `debug `, `ext `).
* **Then:** `SrxRefUri` dispatches locally to the matching `PartRegion`, `ToolId`, or existing `srxd` RPC. `Primary+K` stays reserved for two-stroke chords.

### CUJ 2: `Zone 0` Approval Visibility and Raw PTY Safety

* **Given:** A `Tier-3` `Cedar` approval arrives while the developer works in `PTY RAW` mode or opens `Cmd+Shift+P`.
* **When:** The developer presses `Esc` repeatedly or presses `Ctrl+C` inside the terminal.
* **Then:** `OverlayDispatcher` closes the palette first and keeps the `Zone 0` Approval Beacon (`Alt+A`) visible. `Ctrl+C` goes raw to the shell; `Shift+Esc` exits `PTY RAW` to `NAV`.

### CUJ 3: Safe Tab Retirement With Zero Journey Regressions

* **Given:** Automated tests cover `16` journeys across `6` surfaces (`96/96` wired) and `11` desktop screens (`25` unique anchors).
* **When:** Vertical retirement slices delete the 16 `DesktopTab` renderers, `self.ag`, and `self.zed_agent`.
* **Then:** Every slice updates its `journeys/screens/desktop.yaml` anchors and tests atomically. `cargo xtask journeys check` reports `96/96` wired after every commit.

---

## Technical Plan (Architecture)

```mermaid
flowchart LR
  Input["QuickAccessPrefix (Cmd+P) / Cmd+Shift+P"] --> Ref["srx-kit::ref_uri (SrxRefUri, pure enum)"]
  Ref --> Shell["DesktopShell (6 PartRegion hosts, 8 ToolId values)"]
  Ref --> Tui["srx-tui (existing panes and outliner)"]
  Ref --> Cli["srx CLI (local open dispatch)"]
  Shell -.->|"existing RPCs"| Daemon["srxd (unchanged 0x00C2..=0x00D7, 0x0810..=0x0817, 0x000C)"]
  Tui -.->|"existing RPCs"| Daemon
  Cli -.->|"existing RPCs"| Daemon
```

### 1. Six `PartRegion` Hosts and Eight `ToolId` Values

Reuse `crates/srx-kit/src/shell.rs` as-is:

* **`PartRegion` (6 hosts):** `TopBar` (hosts `Zone 0` Approval Beacon `Alt+A`), `WorkspaceRail`, `MainStage`, `DiffDrawer`, `TerminalDock`, `StatusBar`.
* **`ToolId` (8 tools):** `OpenFile`, `Review`, `Terminal`, `Browser`, `Media`, `Plugins`, `BackgroundTasks`, `BlockStack`.
* **Single state host:** Reuse `crates/srx-ui/src/shell.rs` (`DesktopShell`). Add zero `UniversalViewController` or `ProjectionCompiler` layers.

### 2. Pure Jump Enum (`crates/srx-kit/src/ref_uri.rs`)

Add one unconditional, `wasm32`-clean module outside `#[cfg(feature = "editor")]` (`#![forbid(unsafe_code)]`, zero new dependencies, no `blake3`, no `srx-policy`):

* **Scheme separation:** Use `srx-ref://` strictly for in-app jumps. Keep external `srx://thread/<id>?relay=` and `sharbh://v1/` deep links inside `DeepLinkGuard` and `Osc8LinkGuard`.
* **Closed `SrxRefUri` variants:**
  * `File { worktree_id: String, rel_path: String, line: Option<u32>, col: Option<u32> }`
  * `DiffHunk { worktree_id: String, rel_path: String, hunk_hash: [u8; 32] }` (uses unconditional `sha2` if hashed client-side)
  * `DeltaOp { op_id: String }`
  * `ThreadTurn { session_id: String, turn: Option<u32> }`
  * `Pty { session_id: String }`
  * `Note { page: String, block_id: Option<String> }` (routes to `0x0814` `CMD_GRAPH_RESOLVE_REF`)
  * `Tool { tool: ToolId }`
* **Lexer bounds:** Reject inputs `> 1,024` bytes, `..`, leading `/`, `\`, `%`, whitespace, control characters, BiDi `Cf` characters, and `relay=` parameters.
* **Local dispatch:** Map each variant directly to existing RPCs (`CMD_WORKSPACE_FILE_READ`, `CMD_WORKTREE_DIFF_FILE`, `CMD_DELTA_BLAME`, `CMD_SESSION_READ`, `CMD_GRAPH_RESOLVE_REF`, `CMD_ADOPT_HANDOVER`).

### 3. Input Model and `QuickAccessPrefix` Reuse

* **Three `v0.1.0` input states:** `NAV` (pane focus ring via `FocusRegionRing`), `CODE` (normal editor keys, `Vim`/`Helix`/`CUA`), and `PTY RAW` (explicit `Enter`/click entry; `Ctrl+*` and single `Esc` pass raw to shell). `Shift+Esc` exits `PTY RAW` to `NAV`.
* **Omnibar prefixes:** Reuse `crates/srx-kit/src/workbench.rs` (`QuickAccessPrefix`: bare file, `>` command, `@` doc symbol, `#` workspace symbol, `:` line, `term `, `view `, `debug `, `ext `). Do not repurpose `#` or `/`.
* **Chords:** Preserve `specs/surfaces.md` §3.7. Reserve `Primary+K` for two-stroke chords; keep macOS `Cmd+K` clear-scrollback scoped strictly to focused `PTY RAW`.
* **Cross-device handoff:** Reuse existing `CMD_ADOPT_HANDOVER` (`0x000C`) and `TransferManifest`. Add zero continuous focus sync.

### 4. `DesktopTab` (16 Variants) Retirement Map

| Legacy `DesktopTab` | Replacement Target (`v0.1.0`) | Surface Location |
| :--- | :--- | :--- |
| `Board` | `Command` (`> Board`) | `MainStage` overlay |
| `Chat` | Unified `self.oc` thread view | `MainStage` (default `ThreadFirst`) |
| `Editor` | `ToolId::OpenFile` (`MultiBuffer`) | `MainStage` |
| `Preview` | `ToolId::Media` | `DiffDrawer` (right tool drawer) |
| `Sessions` | Thread & session list | `WorkspaceRail` |
| `Diff` | `ToolId::Review` | `DiffDrawer` |
| `Roadmap` | `Command` (`> Roadmap`) | `MainStage` overlay |
| `Proposals` | `Command` (`> Proposals`) | `MainStage` overlay |
| `Approvals` | `Zone 0` Approval Beacon (`Alt+A`) | `TopBar` (always visible, `Esc`-blocked) |
| `Pairing` | `Settings` > Pairing section | Modal overlay (`Cmd+,`) |
| `Report` | `Command` (`> Report`) | `MainStage` overlay |
| `Schedules` | `ToolId::BackgroundTasks` | `DiffDrawer` |
| `Plugins` | `ToolId::Plugins` | `DiffDrawer` |
| `Browser` | `ToolId::Browser` (`@eN` snapshot) | `DiffDrawer` |
| `Eval` | `Command` (`> Eval`) | `MainStage` overlay |
| `Settings` | `Settings` modal (`Cmd+,`) | Modal overlay |

### 5. Single `WorkbenchLayoutV2` Schema

* Make `crates/srx-kit/src/shell.rs::WorkbenchLayoutV2` the sole struct (using `u16` pixel dimensions plus `repo_root_hash: [u8; 32]` and `"block_stack"` in the `active_drawer_tool` allowlist).
* Keep a one-way legacy reader in `crates/srx-ui/src/state.rs` to decode prior `f32` or `v1` files into the canonical `srx-kit` type.
* Persist strictly to `workbench-layout.v2.json` (`0o600`, `O_NOFOLLOW`, atomic rename, `.bak` rotation). Leave `ui-state.v1.json`, `srx-kernel.db` (`user_version = 11`), and `delta_state.json` (`schema_ver = 1`) untouched.

### 6. Legacy Layout Tree Disposition

| Existing Layout Type | Crate / File | Disposition |
| :--- | :--- | :--- |
| `WorkspaceSplitState` | `crates/srx-kit/src/workspace_layout.rs` | Keep as canonical recursive split model |
| `CenterSplitMode` | `crates/srx-ui/src/gpui_app.rs` | Delete in final retirement slice |
| `EditorGrid` | `crates/srx-kit/src/workbench.rs` | Replace with thin adapter over `WorkspaceSplitState` |
| `LayoutTree` | `crates/srx-kit/src/breakpoints.rs` | Keep strictly for responsive breakpoint presets |

---

## Alternatives Considered

### Alternative A: Full Two-Phase Universal View With New Opcodes (`0x00D5..=0x00D8`), `FocusPresence`, `GET /view`, and `UniversalViewFrame`

* **Pros:** Designs multi-device presence pub/sub, web hypertext tokens, mobile framing, and Phase 2 outliner embeds in one specification.
* **Cons:** Collides with live `origin/main` `CapFlags::INLINE_EDIT_V1 = 1 << 34` and `0x00D5..=0x00D7` (`CMD_INLINE_EDIT_*`). Duplicates `workbench.md` Wave 3, `outliner.md` (`0x0810..=0x0817`), and `CMD_ADOPT_HANDOVER` (`0x000C`). Creates mobile `postcard` tail risk and `srx-web` `INV-SURF-06` conflicts.
* **Reason for Rejection:** Technical scope and collision risk: cutting speculative `v0.1.0` subsystems removes those failure classes and keeps `v0.1.0` focused on tab retirement and jump routing.

### Alternative B: Add a Fourth Layout File (`universal-layout.v1.json`)

* **Pros:** Isolates new fields from `WorkbenchLayoutV2`.
* **Cons:** Multiplies on-disk layout formats at `VERSION = 0.0.1` and introduces POSIX `flock`+`rename` race risks across concurrent windows.
* **Reason for Rejection:** Unifying the two `WorkbenchLayoutV2` structs into `workbench-layout.v2.json` solves the root duplication with zero extra files.

### Alternative C: Duplicate `QuickAccessPrefix` Inside `crates/srx-kit/src/palette.rs`

* **Pros:** Places all omnibar routing logic in one file.
* **Cons:** `palette.rs` is gated behind `#[cfg(feature = "editor")]`, which excludes non-editor consumers such as `srx-mobile`. Repurposing `#` and `/` breaks `WorkspaceSymbol` and path queries.
* **Reason for Rejection:** Reusing `QuickAccessPrefix` preserves existing shortcut semantics and avoids feature-gate duplication.

---

## Risks & Mitigations

| Risk / Limit | Failure Mode | Mitigation |
| :--- | :--- | :--- |
| **`journeys/` ratchet regression** | Deleting a `DesktopTab` breaks one of `25` unique anchors in `desktop.yaml`. | Retire tabs in 3 vertical slices; update `desktop.yaml` and tests inside each slice; run `journeys check --base-ref origin/main`. |
| **Forged `srx-ref://` via OSC 8** | Untrusted terminal output triggers an internal jump or external relay. | Restrict `Osc8LinkGuard` to explicit safe schemes; reject `relay=`, `%`, `\`, and BiDi `Cf` in `ref_uri.rs`. |
| **`WorkbenchLayoutV2` deserialize failure** | Existing `f32` `v2` layout fails `#[serde(deny_unknown_fields)]` on `u16` struct. | Parse via one-way legacy shim; clamp values; rotate unreadable files to `.bak` and load defaults. |
| **Mobile Control-lane starvation** | Future `MobileEvent` variants hit `_ => true` and flood `control_events`. | Replace `_ => true` with an explicit allowlist keeping `EditorViewportUpdated`, `SessionDeltaBatch`, and `TerminalGridPatch` on Delta. |
| **`gpui-headless` false green** | Running `cargo test -p srx-ui` without `--features gpui-headless` executes `0` tests. | Require `--features gpui-headless` in the Verification Plan and CI checks. |

---

## Non-Functional Requirements

* **Security:** `srx-ref://` rejects `> 1,024` bytes, `..`, `/`, `\`, `%`, whitespace, control characters, BiDi `Cf` characters, and `relay=`. `Zone 0` approvals remain `Esc`-blocked. `srx-web` keeps `script-src 'none'` and zero browser storage. `srx-mobile` keeps the frozen 8-symbol `srx_mobile.h` C-ABI.
* **Performance:** Reuse landed Wave 3 `DaemonWorker`, `TerminalGridElement`, and `with_workspace_deferred` paths. Maintain `< 100 ms` Frame 0, `Dormant0Hz`, `< 50 MiB` `srxd` idle RSS, `<= 180 MiB` Desktop base PSS, and `< 30 MiB` TUI RSS.
* **Compatibility & Rollback:** Keep `srx-kernel.db` at `user_version = 11`, `delta_state.json` at `schema_ver = 1`, `ui-state.v1.json` immutable, and `0x0810..=0x0817` owned by [outliner.md](./outliner.md).

---

## Detailed Implementation Plan

### Target Files to Create/Modify

#### Slice 1 — Clean-Room Dossier & Safety Fixes

1. **`dossiers/logseq/README.md`** (**Create**), **`dossiers/README.md`** (**Modify**), **`dossiers/sources.md`** (**Modify**): Add Logseq (`Disqualified`, `AGPL-3.0`) with `## How Sharbh Surpasses or Uses This` and all six analytical frameworks.
2. **`crates/srx-kit/src/shell.rs`** (**Modify**) and **`crates/srx-ui/src/state.rs`** (**Modify**): Unify `WorkbenchLayoutV2` in `srx-kit::shell`. Add `"block_stack"` to `active_drawer_tool` allowlist. Add one-way legacy `f32`/`v1` reader in `state.rs`.
3. **`crates/srx-mobile/src/ffi.rs`** (**Modify**) and **`crates/srx-mobile/tests/abi_parity.rs`** (**Modify**): Replace `_ => true` in `is_control_event` with an explicit Control allowlist. Keep `EditorViewportUpdated`, `SessionDeltaBatch`, and `TerminalGridPatch` on Delta. Add a unit test verifying future/delta lane routing.

#### Slice 2 — Pure `SrxRefUri` Jump Enum

4. **`crates/srx-kit/src/ref_uri.rs`** (**Create**) and **`crates/srx-kit/src/lib.rs`** (**Modify**): Define `SrxRefUri`, strict `<= 1,024`-byte parser, and unit tests. Keep module unconditional (`wasm32`-clean, zero `blake3`, zero `srx-policy`).
5. **`crates/srx-ui/src/security.rs`** (**Modify**): Verify `DeepLinkGuard` and `Osc8LinkGuard` reject forged `srx-ref://` payloads from untrusted sources.
6. **`crates/srx/src/open_cli.rs`** (**Modify**) and **`crates/srx/tests/open_cli.rs`** (**Modify**): Parse `srx-ref://` targets in CLI open dispatch. Route `Note` targets to `crates/srx/src/notes.rs` (`0x0814`).

#### Slice 3 — Vertical Retirement of 16 `DesktopTab`s (3 Commits)

7. **`crates/srx-ui/src/gpui_app.rs`**, **`crates/srx-ui/src/gpui/thread.rs`**, **`crates/srx-ui/src/gpui/tests.rs`**, **`crates/srx-ui/tests/journeys_desktop.rs`**, **`journeys/screens/desktop.yaml`** (**Modify** — Chat Slice): Delete `self.ag` and `self.zed_agent` mock models. Unify chat on `self.oc`. Keep `96/96` wired journey tests green.
8. **`crates/srx-ui/src/gpui_app.rs`**, **`crates/srx-ui/src/gpui/code.rs`**, **`crates/srx-ui/src/gpui/pty.rs`**, **`crates/srx-ui/src/gpui/rail.rs`**, **`crates/srx-ui/src/gpui/splits.rs`**, **`crates/srx-ui/tests/live_desktop.rs`**, **`journeys/screens/desktop.yaml`** (**Modify** — Core Tabs Slice): Retire `Chat`, `Editor`, `Sessions`, `Diff`, `Preview`, and `CenterSplitMode` onto `PartRegion` and `WorkspaceSplitState`.
9. **`crates/srx-ui/src/gpui_app.rs`**, **`crates/srx-ui/src/gpui/chrome.rs`**, **`crates/srx-ui/src/gpui/inspector.rs`**, **`crates/srx-ui/src/gpui/palette.rs`**, **`crates/srx-ui/src/gpui/plugins.rs`**, **`crates/srx-ui/src/gpui/tests.rs`**, **`crates/srx-ui/tests/journeys_desktop.rs`**, **`journeys/screens/desktop.yaml`**, **`journeys/generated/desktop.svg`**, **`journeys/generated/contracts.json`** (**Modify** — Secondary Tabs Slice): Retire remaining `DesktopTab` variants (`Board`, `Roadmap`, `Proposals`, `Approvals`, `Pairing`, `Report`, `Schedules`, `Plugins`, `Browser`, `Eval`, `Settings`) and delete `DesktopTab` and `SharbhDesktopView::select_tab`. Run `cargo xtask journeys sync`.
10. **`crates/srx-ui/src/gpui/outliner.rs`** and **`crates/srx-tui/src/outliner.rs`** (**Modify**): Accept `SrxRefUri::Note` targets alongside existing `0x0814` calls.

### Verification Plan

* **Slice 1 Checks:**
  * `cargo xtask design check --strict`
  * `cargo test -p srx-kit shell`
  * `cargo test -p srx-mobile`
  * `cargo tree -p srx-mobile -i srx-editor` (confirm `srx-editor` is absent from `srx-mobile`)
* **Slice 2 Checks:**
  * `cargo check -p srx-kit --no-default-features --features std`
  * `cargo build -p srx-web --target wasm32-unknown-unknown --release`
  * `cargo test -p srx-kit ref_uri`
  * `cargo test -p srx --test open_cli`
* **Slice 3 Checks:**
  * `cargo test -p srx-ui --features gpui-headless --test journeys_desktop --test gpui_headless_e2e`
  * `cargo test -p srx-ui --test tv_parity`
  * `cargo test -p srx-tui --test journeys_tui`
  * `cargo xtask journeys check --base-ref origin/main`
  * `cargo xtask journeys verify`
* **Global Checks:**
  * `cargo fmt --all -- --check`
  * `cargo clippy --no-deps -p srx-kit -p srx-mobile -p srx-tui -p srx-web -p srx --all-targets -- -D warnings`
  * `cargo xtask gui wall`
  * `cargo xtask docs check`
  * `cargo xtask research check`

---

## Delivery Ledger

All four slices landed on `origin/main`. Zero new opcodes, `CapFlags`, ADRs, schemas, runtime crates, mobile enum variants, or web routes were added.

| Slice | Commits | Summary |
| :--- | :--- | :--- |
| **Slice 1** | `2b8eca3b`, `360a6589`, `15614e1b` | Added `dossiers/logseq/README.md`, unified `WorkbenchLayoutV2` with `"block_stack"`, and set an explicit `is_control_event` allowlist in `srx-mobile`. |
| **Slice 2** | `b263af8e`, `ecaa00ee`, `9f7d48f7` | Added pure `SrxRefUri` (`srx-ref://`), blocked forged refs in `DeepLinkGuard` and `Osc8LinkGuard`, and routed CLI `open`. |
| **Slice 3** | `1849c537`, `eba13144`, `2df2efed` | Unified chat on `self.oc`, removed `self.ag`, `self.zed_agent`, `CenterSplitMode`, and all 16 `DesktopTab` variants, and synced `journeys/`. |
| **Slice 4** | `d102c932` | Wired `srx-ref://` jump dispatch into the Desktop `Cmd+P` palette and the TUI `/goto` command with unit tests. |

---

## Research Evidence Base

| Paper | Authors / Year / Title | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- | :--- |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | Miller (1968), *Response time in man-computer conversational transactions* | `adopt` | [editor](../research/editor.md) | Grounds the `< 100 ms` Frame-0 cold-start budget. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | Boucher, Anderson (2021), *Trojan Source: Invisible Vulnerabilities* | `threat` | [editor](../research/editor.md) | Requires BiDi `Cf` and control-character rejection in `srx-ref://`. |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | Boehm, Atkinson, Plass (1995), *Ropes: an Alternative to Strings* | `adopt` | [editor](../research/editor.md) | Grounds zero-copy buffer sharing inside `ToolId::OpenFile`. |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | Liedtke (1995), *On Micro-Kernel Construction* | `adopt` | [orchestration](../research/orchestration.md) | Supports minimal `srxd` surface area with zero new RPC layers. |
