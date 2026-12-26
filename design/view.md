# Sharbh Universal View

* **Author:** Sarvex ☠ Jatasra (`@sarvex`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-26
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Workbench Pointer](./workbench.md) | [Shell Pointer](./shell.md) | [Outliner Parity](./outliner.md) | [Adaptive Fidelity](./morph.md) | [Sublime Parity](./sublime.md) | [OpenCode Surfaces](./opencode.md) | [T3 Code Parity](./t3code.md) | [Zed Parity](./zed.md) | [Surfaces Spec](../specs/surfaces.md) | [Protocol Spec](../specs/proto.md) | [Kernel Spec](../specs/kernel.md) | [Feature Freeze](../features/freeze.md) | [Journeys Catalog](../journeys/README.md) | [ADR-0001](../adr/0001-ui.md) | Proposed `adr/0031-view.md` (note: `design/codemode.md` also proposes `ADR-0031`; assign next free ADR slot on creation)

---

## Overview

Developers switch between terminals, code editors, agent threads, diff reviewers, and project notes dozens of times each hour. Sharbh currently splits these workflows across 16 flat desktop tabs, three separate chat state models, four layout trees, and five overlapping shell documents.

**Universal View** (`design/view.md`, `adr/0031-view.md`, `crates/srx-kit/src/view.rs`) replaces that fragmentation with one semantic view model across all six Sharbh surfaces (`Desktop`, `TUI`, `Web`, `Mobile`, `CLI`, and `TV`). Each surface renders its own native Universal View with local layout geometry while sharing one pure-data `srx-kit` contract and zero-duplication references (`srx-ref://`) over existing `srxd` and `srx-vcs` stores.

The design derives clean-room `Apache-2.0` user workflows from eight reference tools:

* **Logseq (`AGPL-3.0`, clean-room UX only):** Addressable blocks, scope-in breadcrumbs, bidirectional links, read-only inline embeds, plain-Markdown notes, and typed filter queries.
* **RSCode (`Apache-2.0`):** Disciplined split workbench, isolated `PartViewHost` redraws, and zero feature bloat.
* **T3 Code:** Thread hub (`steer`/`queue`), turn checkpoints, guarded revert, and pending device approvals.
* **Sublime Text:** Zero-chrome resting state, `Cmd+P` `Goto Anything`, progressive tabs, distraction-free focus, multi-cursor editing, and delta hot-exit.
* **Orca:** Worktree-scoped tiled PTYs, raw terminal pass-through, and background worker rollups.
* **OpenCode:** Thin resting shell, isolated tool routing, and five-sheet mobile drawer over SSE v2.
* **Zed (`GPL-3.0`, clean-room UX only):** Editable `MultiBuffer` excerpts, collapsible docks, and inline code workflows.
* **Zed Delta (Proprietary / `AGPL-3.0`, clean-room UX only):** `DeltaLog` causal provenance, `Agent Blame`, virtual worktrees, immutable rewind, and line-anchored comments.

Delivery splits into two phases so `v0.1.0` ships cleanly without second-system scope creep:

1. **Phase 1 (`v0.1.0` Core Universal View Shell & Retirement):** Complete Wave 0 runtime and schema hygiene, ship the unconditional `srx-kit::view` IR and stateless `srx-ref://` jump router, render six surface-native Universal Views with opt-in cross-surface handoff, and retire all 16 legacy `DesktopTab` variants.
2. **Phase 2 (`v0.2.0` Virtual Reference Graph & Outliner Extensions):** Extend the existing lazy `srx-index` graph engine (`crates/srx-index/src/{graph,query,vault}.rs`, `0x0810..=0x0817`) for cross-entity `RefSpan` edges, private Markdown outliner notes, read-only inline `RefSpan` embeds, closed `FilterExpr` queries, and deterministic replay diagnostics.

## The Problem

1. **Fragmented view models and unretired legacy tabs:** `crates/srx-ui/src/gpui_app.rs` (`12,480` lines) still renders 16 flat `DesktopTab` variants alongside three separate chat models (`self.ag`, `self.oc`, `self.zed_agent`) and four overlapping layout trees (`LayoutTree`, `EditorGrid`, `WorkspaceSplitState`, `CenterSplitMode`).
2. **Competing shell authorities and live schema drift:** `design/shell.md` and `design/antigravity.md` point to `design/workbench.md` Wave 3, while `design/workbench.md` claims `0x00CE..=0x00CF` are free even though `crates/srx-proto/src/daemon_rpc.rs` already bound them. `crates/srx-kit/src/shell.rs` and `crates/srx-ui/src/state.rs` define two incompatible `WorkbenchLayoutV2` structs (`#[serde(deny_unknown_fields)]`), while `gpui_app.rs` still loads `workbench-layout.v1.json`.
3. **Disconnected workflows across eight rival paradigms:** Users cannot jump from an `Agent Blame` chip, diff hunk, terminal command block, or Markdown note to its owning file, thread turn, or worktree through one consistent reference grammar and keyboard flow.
4. **Surface distortion and cross-device friction:** Forcing a Desktop split-pane layout onto an `80x24` SSH TUI, a `0 B JS` web page, a thumb-driven phone, a CLI pipe, or a `2 Hz` read-only TV breaks usability. Conversely, syncing one global cursor automatically across devices causes viewport hijacking, breaks `Dormant0Hz`, and risks leaking raw code or PTYs onto TV kiosks (`INV-SURF-10`).
5. **Untracked clean-room boundary for Logseq:** Seven of the eight reference tools have dossiers in `dossiers/`, whereas Logseq (`AGPL-3.0`) has no audited dossier yet.

## Goals

### Phase 1 (`v0.1.0` Core Universal View Shell & Retirement)

* **Wave 0 hygiene complete before UI cutover:** Land Wave 3 P0 runtime fixes (`DaemonWorker`, batched GPUI `alacritty_terminal` element, deferred Frame-0 boot), reconcile the duplicate `WorkbenchLayoutV2` definitions, switch `crates/srx-mobile/src/ffi.rs::is_control_event` to an explicit control-lane allowlist with golden `postcard` byte-vector tests, and author `dossiers/logseq/README.md` (`Disqualified`, `AGPL-3.0`, all six frameworks).
* **Single unconditional view contract in `srx-kit`:** Define `crates/srx-kit/src/view.rs` outside `#[cfg(feature = "editor")]`, `wasm32`-clean, `#![forbid(unsafe_code)]`, and `K-INV-15` clean. Provide a disjoint `srx-ref://` jump router, priority-ranked `ViewFacet` projection compiler, and deterministic navigation reducer.
* **Six surface-native Universal Views with local geometry:** Project `ViewFacet` cleanly onto Desktop (`srx-ui`, 6 `PartRegion` hosts + generalized `WorkspaceSplitState` + wired `MultiBuffer`), TUI (`srx-tui`, `>= 100` col 2-pane / `80x24` `tui_mini`), Web (`srx-web`, `0 B JS` strict-CSP SSR + `/editor` `wasm32` island `<= 2.0 MiB` gzip), Mobile (`srx-mobile`, frozen 8-symbol `srx_mobile.h` C-ABI), CLI (`srx view`), and TV (`--kiosk-tv`, `<= 2 Hz` read-only 2×2 `NormalizedTileGrid` inside `5%` overscan).
* **Zero-chrome resting ergonomics and hard safety boundaries:** Keep Sublime-minimal resting chrome with a slim 1-line `Zone 0` strip (`Workspace / Worktree` breadcrumb, `Goto (Cmd+P)` pill, and `Esc`-immune `Alt+A` Approval Beacon). Enforce the 4-Mode Input Domain Contract (`NAV`, `OUTLINE`, `CODE`, `PTY RAW`), `Cmd+P` prefix-steered omnibar, `Primary+K` two-stroke chords, and per-client focus presence with explicit opt-in `TransferManifest` handoff.
* **Zero-regression tab retirement and authority consolidation:** Retire all 16 legacy `DesktopTab`s, `self.ag`, and `self.zed_agent` via a Strangler Fig facade while maintaining `96/96` wired `journeys/` contracts (`cargo xtask journeys check --base-ref origin/main` and `verify`). Establish a 1-hop Authority Pyramid (`adr/0031-view.md`, `design/view.md`, `specs/surfaces.md`, `specs/proto.md`).
* **Strict resource and compatibility budgets:** Preserve `< 100 ms` Frame 0, `Dormant0Hz` (`0` idle wakeups/min), `< 50 MiB` `srxd` idle RSS, `<= 180 MiB` Desktop base PSS, frozen `38` `v0.1.0` runtime crates (`44` total), untouched `srx-kernel.db` (`user_version = 10`), untouched `delta_state.json` (`schema_ver = 1`), and lossless rollback via additive `universal-layout.v1.json`.

### Phase 2 (`v0.2.0` Virtual Reference Graph & Outliner Extensions)

* **Derived rebuildable graph index:** Extend the existing `srx-index` graph tables (`crates/srx-index/src/{graph,query,vault}.rs`, `0 B` idle RSS when dormant, `< 4 MiB` integer-interned adjacency target) with zero content duplication and zero duplicate database files.
* **Clean-room outliner notes and safe inline embeds:** Store private Markdown outliner notes in `$XDG_DATA_HOME/srx/notes/` (`0o600`), anchor repo Markdown by `(rel_path, heading_or_symbol_slug, content_blake3)`, default inline `RefSpan` embeds to Read-Only Peek with explicit `Edit Source`, and enforce cycle detection (`MAX_TRANSCLUSION_DEPTH = 3`, `<= 64` blocks/viewport, `TrustRank` taint propagation, `LinearSecretMatcher` + BiDi stripping).
* **Closed typed queries and replay diagnostics:** Ship non-recursive `FilterExpr` queries (`<= 50 ms`, `<= 200` rows, `<= 48 KiB` wire cap), `srx view doctor`, and deterministic `JSONL` event-tape replay (`srx view replay`).

## Non-Goals

* **No Turing-complete query DSL:** Exclude Datalog, DataScript, recursive graph rules, and repo-supplied query scripts.
* **No Git-polluting block UUIDs:** Never auto-inject Logseq `id:: <uuid>` properties into tracked repository Markdown files.
* **No incompatible-license code or schemas:** Exclude all `AGPL-3.0` (`Logseq`, `delta-claude`), `GPL-3.0` (`Zed`), and proprietary (`DeltaDB`) source code, prompts, templates, and schemas.
* **No auto-hijacking global focus cursor:** Never force remote viewports to jump on another device's click, and never expose raw files, notes, or PTYs on TV kiosks.
* **No 2D infinite pan/zoom canvas:** Exclude Figma- or Obsidian-Canvas-style freeform 2D whiteboards in `v0.1.0` and `v0.2.0`.
* **No crate, schema, C-ABI, or Web CSP breaks:** Add zero new runtime crates, keep `srx-kernel.db` at `user_version = 10`, keep `delta_state.json` at `schema_ver = 1`, keep `srx_mobile.h` at 8 symbols, and allow zero JavaScript or browser storage on `srx-web` SSR chrome.

## Open Questions

None. Step 3 resolved both prior questions:

* **Opcode block (`CapFlags::UNIVERSAL_VIEW_V1 = 1 << 34`):** Allocate `0x00D5..=0x00D8` immediately after `CMD_COLLAB_PEER_CURSORS = 0x00D4` in `crates/srx-proto/src/daemon_rpc.rs`, reuse existing `0x0810..=0x0817` (`CMD_GRAPH_*`, `CMD_OUTLINER_PATCH_FILE`), and keep `0x0121..=0x012F` free for tab-reference extensions.
* **`srx-mobile` positional `postcard` tail:** Freeze existing variants through `GetQuotaPool` / `QuotaPoolState` / `QuotaRevisionChanged` with golden byte-vector tests, then append one versioned `UniversalViewFrame { version: u16, payload: Vec<u8> }` tail variant rather than six unlanded enum variants.

## Critical User Journeys (CUJs)

### CUJ 1: Zero-Chrome Prefix Jump Across Worktree, Code, Blame, and Terminal (Desktop `v0.1.0`)

* **Given:** A developer opens a trusted Git repository in `srx-ui` with two worktrees, one active `self.oc` thread, and one running PTY session. The resting canvas shows zero tab strips and a 1-line `Zone 0` strip (`Workspace / Worktree`, `Goto (Cmd+P)`, `Alt+A`).
* **When:** The developer presses `Cmd+P`, types `@auth` to preview a symbol and its `Agent Blame` turn, jumps to the file in `MultiBuffer`, then presses `Cmd+P` and types `#pty` to focus the worktree terminal and presses `Enter` to enter `PTY RAW` mode.
* **Then:** Frame 0 paints in `< 100 ms`; `MultiBuffer` opens with zero content copy; raw `Ctrl+C` passes directly to the PTY shell without triggering workbench shortcuts; `Shift+Esc` returns cleanly to `NAV` mode with a dual-encoded mode badge; idle windows drop to `Dormant0Hz`.

### CUJ 2: `Zone 0` `Tier-3` `Cedar` Approval Immune to Scope-In and Overlay Dismissal (Desktop & Mobile `v0.1.0`)

* **Given:** A developer scopes into a single code or diff block on Desktop (`Scope In`) while a background agent requests a `Tier-3` `Cedar` approval.
* **When:** The approval arrives while the developer presses `Esc` repeatedly inside an open `Cmd+P` omnibar or collapses side panels.
* **Then:** `OverlayDispatcher` dismisses the omnibar on the first `Esc` and leaves the `Zone 0` Approval Beacon (`alpha = 1.0`, `Alt+A`) un-dismissed and visible above all scoped blocks. On Mobile, `ApprovalReady` arrives on the non-droppable Control lane even under high-frequency viewport delta traffic.

### CUJ 3: Opt-In Cross-Surface Handoff Without Viewport Hijacking (Desktop -> Mobile / Web / TUI `v0.1.0`)

* **Given:** Desktop, an `80x24` SSH `srx-tui` session, a `0 B JS` `srx-web` tab, and a paired Mobile companion connect to the same `srxd`.
* **When:** The developer inspects a diff hunk on Mobile, then explicitly triggers `Send to Desktop` (`TransferManifest`), while a TV kiosk (`--kiosk-tv`) displays the same daemon's wallboard.
* **Then:** Browsing on Mobile does not move Desktop's viewport or trigger echo loops (`Dormant0Hz` stays intact). Explicit `Send to Desktop` opens the exact `srx-ref://` target on Desktop with its `cursor_epoch`. The `0 B JS` Web view navigates via opaque session tokens and `<a href>` links with zero JavaScript, `tui_mini` keeps indentation `<= 2` levels with ASCII leader chords, and TV kiosk stays strictly read-only at `<= 2 Hz` showing only `P0`/`P3` summary tiles.

### CUJ 4: Private Outliner Note, Safe Read-Only Inline Embed, and Typed Query (All Surfaces `v0.2.0`)

* **Given:** Lazy `srx-index` maintains its rebuildable graph index (`crates/srx-index/src/{graph,query,vault}.rs`, `0 B` idle RSS when dormant) over existing `srxd`/`srx-vcs` stores and private notes under `$XDG_DATA_HOME/srx/notes/`.
* **When:** The developer writes a private note referencing `((srx-ref://file/src/auth.rs#verify))`, runs `?kind:diff worktree:feat-auth` in `Cmd+P`, and clicks `Edit Source` on the embedded code block.
* **Then:** No `id::` UUID is written to any Git-tracked file; the embed renders read-only by default with a `Live File` badge until `Edit Source` routes mutations through `BufferRev` CAS + `CMD_DELTA_RECORD_OP` + `LinearSecretMatcher`. Untrusted repo Markdown attempting to embed `Approval`, `Pty`, `.env`, or `relay=` URIs is denied fail-closed, cyclic embeds halt at depth `3`, and `srxd` stays below `< 50 MiB` idle RSS.

---

## Technical Plan (Architecture)

### 1. System Topology and Authority Pyramid

One pure-data semantic layer (`crates/srx-kit/src/view.rs`) compiles references and view facets without owning storage, threads, SQLite, or pixel geometry. Authoritative data remains in existing owners (`srx-kernel.db` `v10`, `delta_state.json` `v1`, `srx-vcs`, `srx-pty`, and Git files). Six surface presenters render native views and keep local layout geometry in `universal-layout.v1.json`.

```mermaid
flowchart LR
  Store["Existing Truth (srx-kernel.db v10, delta_state.json v1, Git, srxd PTYs)"] --> Daemon["srxd Control Plane (0x00D5..0x00D8, 0x0810..0x0817, 0x00CE)"]
  Index["Lazy srx-index (existing graph/query/vault, 0 B idle)"] --> Daemon
  Kit["srx-kit::view (srx-ref://, RefSpan, ViewFacet, pure reducer)"] --> Desktop["srx-ui GPUI (6 PartRegion, SplitNode, MultiBuffer)"]
  Kit --> Tui["srx-tui Ratatui (2-pane or 80x24 Mini)"]
  Kit --> Web["srx-web (0 B JS SSR + /editor wasm32)"]
  Kit --> Mobile["srx-mobile (8-symbol C-ABI, postcard tail)"]
  Kit --> Cli["srx CLI (srx view open/links/query/doctor)"]
  Kit --> Tv["TV Kiosk (--kiosk-tv, 2 Hz read-only)"]
  Daemon --> Desktop
  Daemon --> Tui
  Daemon --> Web
  Daemon --> Mobile
  Daemon --> Cli
  Daemon --> Tv
```

**1-Hop Authority Pyramid:**

* `adr/0031-view.md` — Locks the two-phase Universal View architecture, `DesktopTab` retirement, `srxd` presence model, and Track B `Prangri` `StranglerSeam` boundary.
* `specs/surfaces.md` — Owns normative `srx-kit::view` contracts, 4-Mode Input Domain rules, 6-surface degradation rules, and ASD-STE100 UI glossary.
* `specs/proto.md` — Sole authoritative registry for `CapFlags` (`UNIVERSAL_VIEW_V1 = 1 << 34`) and opcodes (`0x00D5..=0x00D8`, reusing `0x0810..=0x0817`).
* `design/view.md` — Single design authority; `design/workbench.md`, `design/shell.md`, and `design/antigravity.md` collapse to 1-hop pointers.

### 2. Core Data Model (`crates/srx-kit/src/view.rs`)

Placed **unconditionally** outside `#[cfg(feature = "editor")]` and `#[cfg(not(target_arch = "wasm32"))]` with `#![forbid(unsafe_code)]` and zero new crate dependencies so `srx-mobile` (`--no-default-features --features std`) and `srx-web` (`wasm32`) compile unchanged:

* **Disjoint Internal Reference Scheme (`SrxRefUri` — `srx-ref://`):**
  * Strictly separate from external `srx://thread/<id>?relay=<url>` and `sharbh://v1/` deep links guarded by `DeepLinkGuard` / `Osc8LinkGuard`.
  * Closed variants: `File { worktree_id, rel_path, anchor }`, `DiffHunk { worktree_id, rel_path, hunk_hash }`, `DeltaOp { op_id }`, `ThreadTurn { session_id, turn }`, `Pty { session_id, block_id }`, `EvalGate { gate_id }`, `PlanTask { key }`, `Note { scope: Private | Repo, path, slug_hash }`, and `Query { expr_hash }` (`v0.2.0`).
  * Bounded hand-written lexer (`<= 1,024 B`, rejects traversal `..`, absolute paths, Windows drive colons, BiDi `Cf` chars, control chars, and `relay=` parameters).
* **Zero-Copy `RefSpan` Descriptor (Phase 1 routing, Phase 2 embeds/backlinks):**
  * Fields: `target: SrxRefUri`, `rev: ContentRev` (`BufferRev` or `ChangeId` or `blake3_8`), `span: AnchorRange`, `edge: EdgeKind` (`Excerpt | Embed | CausedBy | Mentions | Reviews`), `trust: TrustRank`.
  * Collapses `Zed` `MultiBuffer` excerpts, `Logseq` read-only inline embeds, and `Zed Delta` `Agent Blame` lookups into one pure descriptor.
* **Priority-Ranked `ViewFacet` & `SurfaceCapabilityContract`:**
  * Facet priority classes: `P0` (`Zone 0` `ApprovalFacet`, un-collapsible), `P1` (active `ThreadFacet`, `MultiBufferFacet`, `DiffHunkFacet`, `PtyPortalFacet`, `NoteFacet`), `P2` (`BacklinkFacet`, `ToolFacet`, `QueryResultFacet`), `P3` (`AmbientRollupFacet` for status strips and TV wallboards).
  * `ProjectionCompiler::fold(&GraphSlice, &LocalFocusState, &SurfaceCapabilityContract) -> UniversalViewPlan` emits surface-native primitives without pixel coordinates, GPUI entities, or CSS strings (preserving Track B `Prangri` `StranglerSeam` compatibility).
* **Pure Deterministic Reducer:**
  * `reduce(state: UniversalViewState, event: ViewEvent, tick_ms: u64) -> (UniversalViewState, Vec<ViewEffect>)` — zero wall-clock or OS I/O, enabling `JSONL` event-tape replay tests in `cargo test -p srx-kit`.

### 3. Split-Frequency Rendering, 4-Mode Input Domain, and Unified Omnibar

* **Anchor / Portal Split:** Slow topological anchors (`0–5 Hz`) never reflow when high-frequency portals tick. Live PTYs render inside the single batched GPUI `alacritty_terminal` `Element` (`<= 2` base / `<= 4` ceiling active mounted portals, `2,000`-line cap). Code/diff files reuse a shared `BufferPool` keyed by `(WorktreeId, rel_path, BufferRev)` and materialize lazily through prefix-sum `HeightIndex` virtualization (`<= 64 KiB` slices). Off-screen or collapsed blocks release live render state and keep `<= 256 B` headers.
* **Orthogonal `Zone 0` Plane:** `Tier-3` `Cedar` approvals keep causal links in the graph model, but render solely on the post-process-exempt `Zone 0` plane (`alpha = 1.0`, `Esc`-blocked, `Alt+A` minimize-only). No block collapse, `Scope In`, or overlay stack can hide an approval.
* **4-Mode Input Domain Contract (Dual-Encoded Frame + Icon + Label):**
  * `NAV` (block selection): arrow keys traverse blocks; `Enter` enters active mode; `Backspace` unembeds with undo (never merges heterogeneous blocks).
  * `OUTLINE` (Markdown notes only): `Enter` = sibling, `Shift+Enter` = newline, `Tab`/`Shift+Tab` = indent/outdent.
  * `CODE` (file/`MultiBuffer`): `Enter` = newline, `Tab` obeys `TabArbitrationPolicy` (`LSP`/`Zeta2`/indent).
  * `PTY RAW` (explicit `Enter`/click only — never entered by scrolling): `Ctrl+*` and single `Esc` pass raw to shell; `Shift+Esc` exits to `NAV`.
* **Shortcut Alignment (`specs/surfaces.md` §3.7):**
  * `Cmd+P` / `Ctrl+P`: Unified prefix-steered omnibar (`bare` = files/blocks, `@` = symbols/`Agent Blame`, `#` = worktrees/PTYs/threads, `[[` or `?` = links/queries, `:` = `MultiBuffer` line/excerpt, `/` = tools/docks).
  * `Cmd+Shift+P` / `Ctrl+Shift+P`: Command Palette.
  * `Primary+K`: Strictly reserved for two-stroke Sublime chords and macOS terminal clear-scrollback.
  * `Alt+Left` / `NavHistory::back()`: Unscope (`Scope Out`); `Cmd+Shift+Enter`: `Maximize Pane`; `Cmd+=`/`Cmd+-`: `Text Scale`.
* **Resting Strip & Whisper Metadata:** Resting canvas keeps zero tab strips and a slim 1-line `Zone 0` strip (`Workspace / Worktree` + scope breadcrumb, `Goto (Cmd+P)` pill, pinned `Alt+A` Approval Beacon). Focused-block ambient metadata (`2 backlinks · Turn 4 · wt/fix`) renders as a non-reflowing end-of-line whisper backed by `< 2 ms` local LRU caches.

### 4. Six Surface-Native Projections

| Surface | Container & Layout | `v0.1.0` Capabilities | `v0.2.0` Extensions | Hard Constraints |
| :--- | :--- | :--- | :--- | :--- |
| **Desktop (`srx-ui`)** | 6 `PartRegion` hosts + generalized `WorkspaceSplitState` (`SplitNode`) | Zero-chrome resting view, wired `MultiBuffer`, batched PTY portal, `Cmd+P` omnibar, 4-Mode focus | Private outliner pane, Read-Only Peek embeds, `Edit Source` CAS | `<= 180 MiB` PSS, `< 100 ms` Frame 0, `Dormant0Hz`, `K-INV-15` |
| **TUI (`srx-tui`)** | 2-zone (`>= 100` cols) / 1-pane `tui_mini` (`80x24`) | Breadcrumb header, 1-char gutter markers, `Ctrl+K`/`SPC` ASCII leader chords | Outliner indent capped at depth `2`, read-only link preview | `< 30 MiB` RSS, zero box-border bloat on `80x24` |
| **Web (`srx-web`)** | `DOCUMENT_CSP` SSR + `/editor` `wasm32` island | Opaque per-session token URLs, `<a href>` scoping, `<details>` folding, `<form>` POST | SSR backlink tables, `?return=` round-trip to `/editor` | `0 B JS` SSR (`script-src 'none'`), `<= 2.0 MiB` gzip WASM, zero browser storage |
| **Mobile (`srx-mobile`)** | Single-column feed + thumb bar + 5 sheets | `>= 44 pt` targets, 4–6 line non-scrolling Code/PTY cards, explicit `Send to Desktop` | Read-only note & backlink sheets via `UniversalViewFrame` | Frozen 8-symbol `srx_mobile.h` C-ABI, explicit Control-lane allowlist |
| **CLI (`srx`)** | Line/TTY/JSON/YAML stdout | `srx view open <ref>` (shorthands `@last`, `turn:4`, `wt:<name>`, `path:line`) | `srx view links`, `query`, `doctor`, `replay` | Zero side-effect focus mutation unless `srx view focus` is passed |
| **TV (`--kiosk-tv`)** | 2×2 `NormalizedTileGrid` inside `5%` overscan | `P0` + `P3` summary tiles only, opaque claim QR | None (static contract) | `INV-SURF-10` read-only, `<= 2 Hz`, zero code/notes/PTYs |

### 5. Focus Presence, Wire Protocol (`srx-proto`), and Storage

* **Per-Client Focus Presence (No Global Hijacking):** `srxd` stores a map keyed by `(ClientSessionId, WindowId)` holding `FocusPresence { worktree_id, scope_uri, active_uri, cursor_epoch, origin_client_id }`. Cross-surface sync is strictly opt-in (`Follow`, `Pull Focus`, or `Send to Device` via existing `TransferManifest` / `CMD_ADOPT_HANDOVER` `0x000C`). Clients drop frames where `origin_client_id == self.client_id` or `cursor_epoch <= self.last_applied_epoch`. Server enforces `TvKioskReadOnly`.
* **`CapFlags` & Disjoint Opcodes (`crates/srx-proto`):**
  * Add `CapFlags::UNIVERSAL_VIEW_V1 = 1 << 34` (after `COLLAB_LIVE_V1 = 1 << 31`, `OUTLINER_GRAPH_V1 = 1 << 32`, and `PTC_V2 = 1 << 33`).
  * Allocate `0x00D5..=0x00D8` (after `CMD_COLLAB_PEER_CURSORS = 0x00D4`), gated on `UNIVERSAL_VIEW_V1`:
    * `0x00D5` `CMD_VIEW_RESOLVE` (batch header resolve, `<= 48 KiB`/page, `v0.1.0`)
    * `0x00D6` `CMD_VIEW_FOCUS_SET` (publish caller presence, `v0.1.0`)
    * `0x00D7` `CMD_VIEW_FOCUS_GET` (read caller/target presence, `v0.1.0`)
    * `0x00D8` `CMD_VIEW_HANDOFF` (opt-in `TransferManifest` target dispatch, `v0.1.0`)
  * Reuse existing `0x0810..=0x0817` (`CMD_GRAPH_STATUS`, `CMD_GRAPH_REINDEX_PATH`, `CMD_GRAPH_PAGE_LIST`, `CMD_GRAPH_BACKLINKS`, `CMD_GRAPH_RESOLVE_REF`, `CMD_GRAPH_QUERY`, `CMD_GRAPH_NEIGHBORS`, `CMD_OUTLINER_PATCH_FILE`) for `v0.2.0` outliner/backlink/query/index operations.
  * Reuse existing `CMD_EVENTS_SUBSCRIBE` (`0x00CE`) with topics `view.focus` and `view.delta` (never broadcast to peers missing `UNIVERSAL_VIEW_V1`).
* **Additive Layout Persistence & Immutable Legacy Schemas:**
  * Leave `ui-state.v1.json`, `workbench-layout.v1.json`, `workbench-layout.v2.json`, `srx-kernel.db` (`user_version = 10`), and `delta_state.json` (`schema_ver = 1`) untouched for lossless rollback.
  * Reconcile the split-brain `srx_kit::WorkbenchLayoutV2` (`u16`, no `repo_root_hash`) vs `srx_ui::state::WorkbenchLayoutV2` (`f32`, `repo_root_hash`) structs in Wave 0.
  * Persist per-surface Universal View local geometry in repo-keyed `universal-layout.v1.json` (map keyed by `repo_root_hash` hex so concurrent multi-repo windows never clobber `.bak` files; `0o600`, `O_NOFOLLOW`, `flock`/`LockFileEx`, atomic temp+`sync_all`+rename, `<= 32 KiB`, `schema_ver = 1`).
* **`v0.2.0` Derived Index (`srx-index` Graph Extension) & Security:**
  * Owned exclusively by lazy, Rank-1 evictable `srx-index` (`0 B` idle RSS when dormant), extending existing `crates/srx-index/src/{graph,query,vault}.rs` (`WAL`, `STRICT`, `0o600`, `O_NOFOLLOW`) rather than adding a duplicate database file.
  * Stores integer-interned `(src_id, dst_id, edge_kind, span_meta)` adjacency rows (`~24 B/edge`, `< 4 MiB` target) plus FTS5 tokens over `LinearSecretMatcher`-scrubbed and BiDi-stripped text. Zero duplicated source-file or PTY content bytes.
  * Tracked repo Markdown blocks anchor by `(rel_path, heading_or_symbol_slug, content_blake3)`; private notes reside in `$XDG_DATA_HOME/srx/notes/` (`0o600`).
  * Fail-closed rules for repo-local Markdown (`TrustRank::UntrustedExternal`): deny embedding `Approval`, `Pty`, sensitive paths (`.env`, `.ssh`, `.git/config`, `*.pem`), or `relay=` URIs; cap depth `<= 3`, fan-out `<= 64` blocks/viewport; propagate `UntrustedExternal` taint.
* **`srx-mobile` Safety Fixes:**
  * Freeze `MobileRequest` / `MobileResponse` / `MobileEvent` discriminants through `QuotaPool` with golden `postcard` byte-vector tests.
  * Append one tail variant: `UniversalViewFrame { version: u16, payload: Vec<u8> }`.
  * Change `crates/srx-mobile/src/ffi.rs::is_control_event` to an explicit allowlist (`ApprovalReady`, `LifecycleChanged`, `NetworkResetRequired`, `SuspendedCleanly`, and `alert_active` quota alerts) so all `UniversalViewFrame` deltas route to the bounded coalescing Delta lane and never starve `ApprovalReady`.

### 6. Observability & Rollback Safety

* Propagate `EXT_TAG_TRACE_CTX` (`0x0001`) and `EXT_TAG_REQ_ID` (`0x0002`) on every `0x00D5..=0x00D8` and `0x0810..=0x0817` RPC and `CMD_EVENTS_SUBSCRIBE` frame.
* Add a dedicated bounded `view_events: VecDeque<ViewDebugRecord>` (`64` entries, metadata-only hashes, `LinearSecretMatcher`-checked) in `SrxCapRing` to bypass the `1/s` non-pinned limiter.
* Counters: `view.resolve_us`, `view.focus_echo_suppressed_total`, `view.focus_stale_dropped_total`, `view.dangling_ref_total`, `view.embed_cycle_breaks_total`, `view.ipc_main_thread_calls_total` (assert `0`).
* Rollback safety: reverting binaries drops back cleanly to untouched `v1`/`v2` layout files, `srx-kernel.db` `v10`, and `delta_state.json` `v1`; rebuilding the derived `srx-index` graph store recovers cleanly without data loss.

---

## Alternatives Considered

### Alternative A: Reject Universal View Permanently and Keep Minimal `ResourceRef` Only

* **Pros:** Lowest scope and smallest code delta on top of `design/workbench.md` Wave 3; zero outliner, embed, or query index surface area.
* **Cons:** Permanently drops the roadmap for derived backlinks, private Markdown outliner notes, read-only inline `RefSpan` embeds, and typed cross-entity `FilterExpr` queries.
* **Reason for Rejection:** Rejected by author: the two-phase split keeps `v0.1.0` just as lean while preserving the `v0.2.0` roadmap for extended `srx-index` graph edges, private notes, inline embeds, and typed queries.

### Alternative B: Ship Full Single-Track Universal View in `v0.1.0` (Waves 0–5 Together)

* **Pros:** Delivers outliner notes, inline embeds, and `FilterExpr` queries in the first GA release without staging a second release milestone.
* **Cons:** Couples `v0.1.0` release readiness and legacy `DesktopTab` retirement to a new derived SQLite index, Markdown anchor parser, cycle-bounded embed renderer, and query engine.
* **Reason for Rejection:** Rejected by author: combining Wave 3 runtime fixes, 16-tab retirement, and the full graph/outliner engine in one release creates second-system risk and stalls `v0.1.0`.

### Alternative C: Store Universal Graph Tables Inside `srx-kernel.db` (`user_version = 11`)

* **Pros:** Reuses the existing daemon SQLite connection and file handle with zero extra database files.
* **Cons:** `KernelStore::init` fails closed when `user_version > 10` (`crates/srx-store/src/kernel_db.rs`), deletes migration backups after `10 s`, and exposes `Cedar` approvals and `AuditOutbox` to single-writer WAL contention inside `srxd` (`< 50 MiB` idle RSS cap).
* **Reason for Rejection:** Rejected during architecture audit: placing rebuildable derived graph data in lazy `srx-index` (`crates/srx-index/src/{graph,query,vault}.rs`) preserves zero-risk rollback and `< 50 MiB` `srxd` idle RSS.

### Alternative D: Reuse `srx://` External Deep-Link Scheme for Internal Block References

* **Pros:** Uses a single URI scheme across external thread shares and internal block jumps.
* **Cons:** Live code already binds `srx://thread/<id>?relay=<url>` to `DeepLinkGuard` (`AirgapLocal`-blocked, `500 ms` dwell throttle); mixing internal refs and external deep links enables confused-deputy secret exfiltration from untrusted repo Markdown and bypasses `DeepLinkGuard`.
* **Reason for Rejection:** Rejected during architecture audit: internal block routing uses the disjoint non-routable `srx-ref://` scheme while `srx://thread/` stays strictly guarded.

### Alternative E: Single Auto-Synced Global `srxd` Focus Cursor Across All Six Surfaces

* **Pros:** Zero manual handoff step when switching devices.
* **Cons:** Multi-window and multi-device use causes viewport hijacking ("ghost jumping"), echo loops that break `Dormant0Hz`, SSE v2 replay-ring overflows (`256` events), and `INV-SURF-10` leak risks on TV kiosks.
* **Reason for Rejection:** Rejected during architecture audit: per-`(ClientSessionId, WindowId)` presence with explicit opt-in `TransferManifest` handoff prevents hijacking and protects `Dormant0Hz` and TV isolation.

### Alternative F: Bind `Cmd+K` to `Goto Anything`

* **Pros:** Matches generic command-bar habits in some web apps.
* **Cons:** Directly collides with `specs/surfaces.md` §3.7 (`Primary+K` = two-stroke Sublime chords, `Cmd+P` / `Ctrl+P` = `Goto Anything`), macOS Terminal clear-scrollback, and POSIX Readline kill-to-EOL.
* **Reason for Rejection:** Rejected during architecture audit: `Cmd+P` / `Ctrl+P` owns the unified prefix-steered omnibar and `Primary+K` stays reserved for two-stroke chords.

### Alternative G: Mutable Fourth Database or CRDT-First Block Store in `v0.1.0`

* **Pros:** Supports peer-to-peer sync of unified note/code/thread blocks out of the box.
* **Cons:** Duplicates authoritative code, diff, thread, and PTY state across two stores, creates split-brain conflict debt, pulls `loro`/`iroh` coupling toward `srx-ui` (`K-INV-15`), and threatens `srxd` `< 50 MiB` RSS and Desktop `<= 180 MiB` PSS.
* **Reason for Rejection:** Rejected by author: Sharbh uses a virtual reference graph over existing `srxd` and `srx-vcs` stores with zero content duplication.

### Alternative H: Allocate Universal View Opcodes at `0x0121..=0x012F`

* **Pros:** Places Universal View opcodes adjacent to `TAB_REF_RESOLVE = 0x0120`.
* **Cons:** Splits daemon RPC definitions away from `crates/srx-proto/src/daemon_rpc.rs` (`0x00C2..=0x00D4`) and consumes the slot range reserved for tab-reference extensions.
* **Reason for Rejection:** Rejected in Step 3/6 reconciliation: contiguous allocation at `0x00D5..=0x00D8` immediately after `CMD_COLLAB_PEER_CURSORS = 0x00D4` keeps daemon RPC tables contiguous, reuses `0x0810..=0x0817`, and leaves `0x0121..=0x012F` free.

### Alternative I: Add Six Separate Wave 3 Tail Variants to `srx-mobile` Enums Before `UniversalViewFrame`

* **Pros:** Gives each unlanded Wave 3 payload a top-level enum discriminant in `crates/srx-mobile/src/types.rs`.
* **Cons:** Propagates the unlanded `workbench.md` vs. `opencode.md` tail-order contradiction into positional `postcard` wire discriminants and forces repeated enum-tail coordination for every future payload.
* **Reason for Rejection:** Rejected in Step 3 (`Technical Plan`): freezing discriminants through `QuotaPool` with golden byte-vector tests and appending one versioned `UniversalViewFrame { version: u16, payload: Vec<u8> }` tail variant isolates `N-4` App Store compatibility.

---

## Non-Functional Requirements

* **Security & Privacy:**
  * Disjoint `srx-ref://` parser enforces `<= 1,024 B`, rejects `..`, absolute paths, Windows drive colons, BiDi `Cf` chars, control chars, and `relay=` parameters.
  * Repo-local Markdown (`TrustRank::UntrustedExternal`) cannot embed `Approval`, `Pty`, sensitive paths (`.env`, `.ssh`, `.git/config`, `*.pem`), or `relay=` URIs (`v0.2.0`).
  * `Zone 0` `Tier-3` `Cedar` approvals remain post-process-exempt (`alpha = 1.0`, `Esc`-blocked, `Alt+A` minimize-only) above every block scope and overlay.
  * TV kiosks enforce `TvKioskReadOnly` on both client and `srxd` (`INV-SURF-10`, `<= 2 Hz`, `P0`/`P3` summary tiles only).
  * `srx-web` SSR chrome enforces `script-src 'none'`, opaque per-session tokens (no paths or queries in URL history), zero raw HTML, and zero browser storage (`FF-185`).
  * Private Markdown notes and `universal-layout.v1.json` persist with `0o600` and `O_NOFOLLOW`; `srx-index` graph entries and `SrxCapRing` debug records pass `LinearSecretMatcher`.
* **Performance & Latency:**
  * Frame 0 `< 100 ms`; active session/ref switch `< 16 ms`; `Dormant0Hz` (`0` wakeups/min when idle or unfocused).
  * `srxd` idle RSS `< 50 MiB`; Desktop base PSS `<= 180 MiB`; TUI RSS `< 30 MiB`; lazy `srx-index` `0 B` idle RSS when dormant; `srx-web` `/editor` WASM `<= 2.0 MiB` gzip.
  * Active live PTY portals capped at `<= 2` base / `<= 4` ceiling (`2,000`-line scrollback). Focus-whisper metadata LRU lookups `< 2 ms`.
  * `v0.2.0` `FilterExpr` queries bounded at `<= 50 ms`, `<= 200` rows, `<= 48 KiB` inline RPC page; embeds bounded at depth `<= 3` and `<= 64` blocks/viewport.
  * `ui.ipc.main_thread_calls_total == 0` for all `CMD_VIEW_*` RPCs.
* **Rollout & Rollback:**
  * All `CMD_VIEW_*` opcodes and `view.focus`/`view.delta` pushes are gated on negotiated `CapFlags::UNIVERSAL_VIEW_V1 = 1 << 34` inside `DaemonRuntime::handshake`.
  * `ui-state.v1.json`, `workbench-layout.v1.json`, `workbench-layout.v2.json`, `srx-kernel.db` (`user_version = 10`), and `delta_state.json` (`schema_ver = 1`) remain untouched for lossless binary downgrade.
  * `DesktopTab::select_tab` remains a `#[deprecated]` Strangler compatibility facade emitting all existing `debug_selector` anchors until the atomic retirement commit updates `journeys/screens/*.yaml`, tests, and `cargo xtask journeys sync` together (holding `96/96` wired at every commit).
  * Rebuilding the derived `srx-index` graph store (`v0.2.0`) runs non-blocking atomic swap from authoritative sources without data loss.

---

## Detailed Implementation Plan

> [!NOTE]
> **Live `origin/main` Reconciliation (Discovered Before Step 5):** On current `origin/main` (`5f0cd8c6`), `adr/0030-quota.md`, `design/outliner.md` (`FF-227`–`FF-230`), `crates/srx-kit/src/logseq.rs`, `crates/srx-kit/src/outliner.rs`, `crates/srx-index/src/{graph,query,vault}.rs`, `crates/srx/src/notes.rs`, and opcodes `CMD_GRAPH_STATUS..=CMD_OUTLINER_PATCH_FILE` (`0x0810..=0x0817`) already exist. This plan reuses those live modules directly instead of duplicating them, moves the ADR slot to `adr/0031-view.md`, and shrinks new `CMD_VIEW_*` opcodes to `0x00D5..=0x00D8` (`0x0810..=0x0817` already cover status, reindex, pages, backlinks, ref resolution, queries, neighbors, and hash-guarded patch writes). Step 6.1 formally reconciles every divergence against `concepts_brief.md`.

### Target Files to Create/Modify

#### Wave 0 — Hygiene, Clean-Room Dossier, and Authority Pyramid

1. **`dossiers/logseq/README.md`** (**Create**)
   * **Type / Scope:** Clean-room dossier (`Disqualified`, `AGPL-3.0`)
   * **Proposed Changes:** Document Logseq (`AGPL-3.0` clean-room IP quarantine; observable UX concepts only) with `## How Sharbh Surpasses or Uses This` and all six analytical frameworks (`SWOT`, `STRIDE`, `TCO`, `JTBD`, `FMEA`, `GTM`). Register in `dossiers/README.md` and `dossiers/sources.md`.
2. **`adr/0031-view.md`** (**Create**) and **`adr/README.md`** (**Modify**)
   * **Type / Scope:** Architecture Decision Record (next free slot after `adr/0030-quota.md`)
   * **Proposed Changes:** Lock the two-phase Universal View architecture (`v0.1.0` shell + `srx-ref://` router + 16-tab retirement; `v0.2.0` outliner/embed/query unification over existing `0x0810..=0x0817`), per-client focus presence, `universal-layout.v1.json`, and Track B `Prangri` `StranglerSeam` boundary. Update `adr/0001-ui.md` to drop its stale `design/shell.md` link.
3. **`design/view.md`** (**Create**), **`design/README.md`** (**Modify**), and **`design/{workbench,shell,antigravity,outliner,opencode,t3code,zed,sublime}.md`** (**Modify**)
   * **Type / Scope:** 1-hop Authority Pyramid documentation consolidation
   * **Proposed Changes:** Publish `design/view.md` as single design authority; convert `workbench.md`, `shell.md`, and `antigravity.md` to 1-hop pointers to `design/view.md`; update parity docs (`outliner.md`, `opencode.md`, `t3code.md`, `zed.md`, `sublime.md`) to reference `design/view.md`, `specs/surfaces.md`, and `specs/proto.md` without duplicating opcode or region tables.
4. **`crates/srx-kit/src/shell.rs`** and **`crates/srx-ui/src/state.rs`** (**Modify**)
   * **Type / Scope:** Reconcile split-brain `WorkbenchLayoutV2`
   * **Proposed Changes:** Unify the two incompatible `WorkbenchLayoutV2` definitions (`u16` without `repo_root_hash` in `srx-kit` vs. `f32` with `repo_root_hash` in `srx-ui`) into one canonical schema type kept strictly read-only for `v1`/`v2` migration. Add repo-keyed `universal-layout.v1.json` load/save (`0o600`, `O_NOFOLLOW`, `flock`/`LockFileEx`, atomic temp + `sync_all` + rename, `.bak` rotation, `<= 32 KiB`, `schema_ver = 1`).
5. **`crates/srx-mobile/src/ffi.rs`**, **`crates/srx-mobile/src/types.rs`**, and **`crates/srx-mobile/tests/abi_parity.rs`** (**Modify**)
   * **Type / Scope:** Mobile Control-lane safety and golden `postcard` tests
   * **Proposed Changes:** Replace `_ => true` in `is_control_event` with an explicit allowlist (`ApprovalReady`, `LifecycleChanged`, `NetworkResetRequired`, `SuspendedCleanly`, and `alert_active` quota alerts) so new view events always land in the bounded coalescing Delta lane. Add golden `postcard` byte-vector tests locking all existing variants through `GetQuotaPool` / `QuotaPoolState` / `QuotaRevisionChanged`.

#### Wave 1 — Unconditional View IR & Wire Protocol (`v0.1.0`)

6. **`crates/srx-kit/src/view.rs`** (**Create**) and **`crates/srx-kit/src/lib.rs`** (**Modify**)
   * **Type / Scope:** Pure-data Universal View IR (`wasm32`-clean, unconditional outside `#[cfg(feature = "editor")]`, `#![forbid(unsafe_code)]`, zero new deps)
   * **Proposed Changes:** Define `SrxRefUri` (`srx-ref://` closed enum + bounded `<= 1,024 B` hand-written parser rejecting `..`, absolute paths, colons, BiDi `Cf`, control chars, and `relay=`), `RefSpan` (`target`, `rev`, `span`, `edge`, `trust`), `ViewFacet` (`P0`–`P3`), `InputMode` (`Nav`, `Outline`, `Code`, `PtyRaw`), `SurfaceCapabilityContract`, `ProjectionCompiler::fold`, `FocusPresence` (`origin_client_id`, `cursor_epoch`), and pure reducer `reduce(state, event, tick_ms)`. Reuse `srx_kit::outliner::OutlinerFrameRequest` / `OutlinerFrameResponse` for outliner facets without duplicating DTOs.
7. **`crates/srx-kit/src/workspace_layout.rs`** and **`crates/srx-kit/src/palette.rs`** (**Modify**)
   * **Type / Scope:** Layout and omnibar generalization
   * **Proposed Changes:** Generalize `EditorTabItem` target from bare `rel_path: String` to typed `SrxRefUri` while preserving existing `SplitNode` / `PaneGroup` bounds (`MAX_SPLIT_DEPTH = 8`, `MAX_PANES = 32`). Add unified `Cmd+P` prefix routing (`bare`, `@`, `#`, `[[`, `?`, `:`, `/`) and 1-line omnibar footer legend.
8. **`crates/srx-kit/src/mcp_host.rs`** (**Modify**)
   * **Type / Scope:** Bounded `SrxCapRing` view diagnostics
   * **Proposed Changes:** Add `view_events: VecDeque<ViewDebugRecord>` (`MAX = 64`, metadata-only BLAKE3 ref hashes, `LinearSecretMatcher`-checked) bypassing the `1/s` non-pinned limiter, plus `ShellPerfMetric` variants (`ViewResolveUs`, `FocusSyncLagUs`, `EmbedNodes`).
9. **`crates/srx-proto/src/version.rs`**, **`crates/srx-proto/src/daemon_rpc.rs`**, **`specs/proto.md`**, and **`specs/surfaces.md`** (**Modify**)
   * **Type / Scope:** Wire protocol and normative specs
   * **Proposed Changes:** Reserve `CapFlags::UNIVERSAL_VIEW_V1 = 1 << 34` (after `COLLAB_LIVE_V1 = 1 << 31`, `OUTLINER_GRAPH_V1 = 1 << 32`, and `PTC_V2 = 1 << 33`) and opcodes `0x00D5..=0x00D8` (`CMD_VIEW_RESOLVE`, `CMD_VIEW_FOCUS_SET`, `CMD_VIEW_FOCUS_GET`, `CMD_VIEW_HANDOFF`), reusing existing `0x0810..=0x0817` (`CMD_GRAPH_*`, `CMD_OUTLINER_PATCH_FILE`) and `0x00CE` (`CMD_EVENTS_SUBSCRIBE` topics `view.focus`, `view.delta`). Update `specs/proto.md` as sole opcode/CapFlags registry and `specs/surfaces.md` with the 4-Mode Input Domain Contract, ASD-STE100 glossary, and 6-surface degradation matrix.

#### Wave 2 — Daemon Focus Presence & CLI (`v0.1.0`)

10. **`crates/srxd/src/view.rs`** (**Create**), **`crates/srxd/src/lib.rs`**, **`crates/srxd/src/server.rs`**, and **`crates/srxd/src/shell.rs`** (**Modify**)
    * **Type / Scope:** `srxd` Universal View handlers and per-client presence broker
    * **Proposed Changes:** Handle `0x00D5..=0x00D8` with `EXT_TAG_TRACE_CTX` / `EXT_TAG_REQ_ID` propagation, enforce `CapFlags::UNIVERSAL_VIEW_V1` negotiation before pushing `view.focus` / `view.delta` frames, store per-`(ClientSessionId, WindowId)` `FocusPresence` in bounded RAM (no `srx-kernel.db` or `delta_state.json` mutation), enforce server-side `TvKioskReadOnly`, and delegate `srx-ref://` resolution to existing `srxd` / `delta` / `index_worker` (`0x0810..=0x0817`) stores.
11. **`crates/srx/src/view.rs`** (**Create**), **`crates/srx/src/main.rs`**, and **`crates/srx/tests/journeys_cli.rs`** (**Modify**)
    * **Type / Scope:** CLI Universal View surface and tests
    * **Proposed Changes:** Add `srx view open <ref>` (accepting `@last`, `turn:4`, `wt:<name>`, `path:line`, and `srx-ref://`), `srx view focus <ref>` (explicit presence publish), `srx view doctor` (presence/index status), and `srx view replay <tape.jsonl>` (deterministic reducer verification). Delegate `links` / `query` directly to existing `crates/srx/src/notes.rs` (`0x0810..=0x0817`).

#### Wave 3 — Desktop Strangler Facade & Block Presenters (`v0.1.0`)

12. **`crates/srx-ui/src/shell.rs`**, **`crates/srx-ui/src/security.rs`**, **`crates/srx-ui/src/gpui_app.rs`**, and **`crates/srx-ui/src/gpui/*.rs`** (**Modify**)
    * **Type / Scope:** Desktop GPUI Universal View host and Wave 3 runtime completion
    * **Proposed Changes:** Complete Wave 3 P0 runtime fixes (`DaemonWorker` off-main-thread RPC, batched `alacritty_terminal` GPUI `Element`, deferred Frame-0 boot). Keep `srx-ref://` disjoint from `DeepLinkGuard` (`srx://thread/` and `sharbh://v1/`) and guard `Osc8LinkGuard` against forged internal refs. Mount `UniversalViewController` inside `DesktopShell`, persist `universal-layout.v1.json`, render the slim 1-line `Zone 0` strip + dual-encoded 4-Mode focus frames + `< 2 ms` cached whisper metadata + wired `srx_editor::MultiBuffer` + `<= 2` base / `<= 4` ceiling live PTY portals. Keep `DesktopTab` / `select_tab()` as a `#[deprecated]` Strangler facade emitting all 27 existing `debug_selector` anchors during migration.

#### Wave 4 — Cross-Surface Universal Views (`TUI`, `Web`, `Mobile`, `TV`) (`v0.1.0`)

13. **`crates/srx-tui/src/app.rs`**, **`crates/srx-tui/src/render.rs`**, **`crates/srx-tui/src/runtime.rs`**, and **`crates/srx-tui/tests/journeys_tui.rs`** (**Modify**)
    * **Type / Scope:** SSH TUI projection (`Full` `>= 100` cols / `Mini` `80x24`)
    * **Proposed Changes:** Project `ViewFacet` onto 2-pane or single-pane `tui_mini` with breadcrumb header, 1-char gutter markers, indent depth cap `<= 2`, pure-ASCII `Ctrl+K` / `SPC` leader parity, and `SrxRefUri` jump routing.
14. **`crates/srx-web/src/ui.rs`**, **`crates/srx-web/src/server.rs`**, **`crates/srx-web/src/wasm_client.rs`**, and **`crates/srx-web/tests/journeys_web.rs`** (**Modify**)
    * **Type / Scope:** Zero-JS SSR hypertext projection + `/editor` WASM integration
    * **Proposed Changes:** Add `GET /view` (`DOCUMENT_CSP`, `script-src 'none'`) addressing blocks via bounded server-side opaque per-session tokens (zero paths/queries in URLs, `<a href>` scoping, `<details>` folding, `<form>` POST, BiDi-stripped escaped HTML, zero browser storage) and `?return=` round-trip links into `/editor` (`wasm32`, `<= 2.0 MiB` gzip).
15. **`crates/srx-mobile/src/types.rs`**, **`crates/srx-mobile/src/ffi.rs`**, **`crates/srx-mobile/src/frames.rs`**, and **`crates/srx-mobile/tests/journeys_mobile.rs`** (**Modify**)
    * **Type / Scope:** Mobile companion projection behind frozen 8-symbol C-ABI
    * **Proposed Changes:** Tail-append one versioned `UniversalViewFrame { version: u16, payload: Vec<u8> }` variant to `MobileRequest`, `MobileResponse`, and `MobileEvent` (routed to coalescing Delta lane). Keep `SRX_MOBILE_ABI_VERSION = 1` and 8 exported C symbols unchanged. Expose non-scrolling 4–6 line Code/PTY cards opening full-screen sheets and explicit `Send to Desktop` handoff.
16. **`crates/srx-kit/src/tv.rs`**, **`crates/srx-ui/src/gpui/kiosk.rs`**, and **`crates/srx-ui/tests/tv_parity.rs`** (**Modify**)
    * **Type / Scope:** Read-only TV wallboard contract
    * **Proposed Changes:** Restrict TV projection strictly to `P0` + `P3` summary tiles inside `5%` overscan at `<= 2 Hz`; strip all interactive intents, raw code, notes, and PTY streams.

#### Wave 5 — Atomic Retirement of 16 `DesktopTab`s & Contract Sync (`v0.1.0`)

17. **`crates/srx-ui/src/gpui_app.rs`**, **`crates/srx-ui/src/gpui/tests.rs`**, **`crates/srx-ui/tests/live_desktop.rs`**, **`crates/srx-ui/tests/journeys_desktop.rs`**, **`journeys/screens/*.yaml`**, **`journeys/flows/*.yaml`**, and **`journeys/generated/*`** (**Modify**)
    * **Type / Scope:** Atomic legacy-tab deletion and journey contract promotion
    * **Proposed Changes:** Delete the 16 legacy `DesktopTab` renderers, `self.ag`, and `self.zed_agent` mock models (leaving `self.oc` unified); update `gpui/tests.rs`, `live_desktop.rs`, `journeys_desktop.rs`, and `journeys/screens/*.yaml` in one atomic commit; run `cargo xtask journeys sync` so all `96/96` wired cells stay green with zero ratchet downgrades.

#### Wave 6 — Phase 2 Extensions (`v0.2.0`, Building on Existing `0x0810..=0x0817` Outliner/Graph)

18. **`crates/srx-index/src/graph.rs`**, **`crates/srx-index/src/query.rs`**, **`crates/srx-index/src/vault.rs`**, and **`crates/srxd/src/index_worker.rs`** (**Modify**)
    * **Type / Scope:** Unify existing lazy outliner graph index with `RefSpan` / `srx-ref://`
    * **Proposed Changes:** Extend existing `srx-index` graph tables (keeping `srx-kernel.db` at `v10` and `0 B` idle RSS) to index `RefSpan` cross-entity edges (`Excerpt`, `Embed`, `CausedBy`, `Mentions`, `Reviews`) across `delta_state.json`, Git files, and private `$XDG_DATA_HOME/srx/notes/` (`0o600`), anchored by `(rel_path, heading_or_symbol_slug, content_blake3)` with zero `id::` UUID writes to Git-tracked Markdown. Enforce `LinearSecretMatcher` + BiDi stripping, `UntrustedExternal` embed denials, `MAX_TRANSCLUSION_DEPTH = 3`, `<= 64` blocks/viewport, and `FilterExpr` caps (`<= 50 ms`, `<= 200` rows, `<= 48 KiB`).
19. **`crates/srx-ui/src/gpui/`**, **`crates/srx-tui/src/render.rs`**, **`crates/srx-web/src/ui.rs`**, and **`crates/srx-mobile/src/frames.rs`** (**Modify**)
    * **Type / Scope:** Cross-surface Read-Only Peek inline embeds & `Edit Source` CAS
    * **Proposed Changes:** Render inline `RefSpan` embeds as Read-Only Peek by default with explicit `Edit Source` routed through `BufferRev` CAS + `CMD_DELTA_RECORD_OP` + `CMD_OUTLINER_PATCH_FILE`. Add SSR backlink tables in `srx-web` (`0 B JS`) and read-only note/backlink sheets in `srx-mobile`.

### Verification Plan

* **Build & Feature Matrix:**
  * `cargo check -p srx-kit --no-default-features --features std` (proves zero `srx-editor` leak into `srx-mobile`).
  * `cargo build -p srx-web --target wasm32-unknown-unknown --release --no-default-features` (verify gzip size `<= 2.0 MiB`).
  * `cargo check -p srx-mobile -p srx-tui -p srx-ui -p srx-proto -p srxd -p srx-index -p srx`.
* **Unit & Contract Tests:**
  * `cargo test -p srx-kit view` (`srx-ref://` parser fuzz/edge cases, cycle breaks, `ViewFacet` projection folding, deterministic `JSONL` reducer replay).
  * `cargo test -p srx-proto` (assert `CapFlags::UNIVERSAL_VIEW_V1 = 1 << 34`, `0x00D5..=0x00D8` disjoint from `0x00D0..=0x00D4` and `0x0810..=0x0817`).
  * `cargo test -p srx-mobile` (golden `postcard` byte-vector parity, explicit Control-lane allowlist under burst flood, 8-symbol `c_abi_harness.c`).
  * `cargo test -p srx-ui --test journeys_desktop --test gpui_headless_e2e --test tv_parity` (including `Alt+A` `Zone 0` immunity, 4-Mode focus transitions, and `view.ipc_main_thread_calls_total == 0`).
  * `cargo test -p srx-tui --test journeys_tui` (`80x24` `tui_mini` indent cap `<= 2` and ASCII leader parity).
  * `cargo test -p srx-web --test journeys_web` (`script-src 'none'`, zero `<script`/`style="`/storage, opaque URL tokens).
  * `cargo test -p srx --test journeys_cli` (shorthands, zero side-effect focus mutation, `replay` determinism).
* **Static Analysis, Walls & Repository Gates:**
  * `cargo fmt --all -- --check` and `cargo clippy --no-deps -p srx-kit -p srx-proto -p srx-mobile -p srx-tui -p srx-web -p srx --all-targets -- -D warnings`.
  * `cargo xtask gui wall` and `cargo xtask gui linked-libs` (`K-INV-15` preserved).
  * `cargo xtask journeys check --base-ref origin/main` and `cargo xtask journeys verify` (`96/96` wired, zero ratchet downgrades).
  * `cargo xtask design check --strict` (verifies `dossiers/logseq/README.md`), `cargo xtask docs sync && cargo xtask docs check`, and `cargo xtask research check`.
* **Latency & Memory Gates (`srx-drive`):**
  * Measure Frame 0 (`< 100 ms`), `Dormant0Hz` (`0` wakeups/min), `srxd` idle RSS (`< 50 MiB`), Desktop base PSS (`<= 180 MiB`), TUI RSS (`< 30 MiB`), and `srx-index` idle RSS (`0 B` when dormant).

--------------------------------------------------------------------------------

## Research Evidence Base

| Paper | Authors / Year / Title | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- | :--- |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | Miller (1968), *Response time in man-computer conversational transactions* | `adopt` | [editor](../research/editor.md) | Grounds the `< 100 ms` Frame-0 cold-start budget and `< 16 ms` active switch budget. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | Boucher, Anderson (2021), *Trojan Source: Invisible Vulnerabilities* | `threat` | [editor](../research/editor.md) | Mandates BiDi `Cf` and control-character stripping across `srx-ref://`, notes, and SSR web views. |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | Boehm, Atkinson, Plass (1995), *Ropes: an Alternative to Strings* | `adopt` | [editor](../research/editor.md) | Grounds zero-copy `RefSpan` excerpts over `ropey`-backed `MultiBuffer` without content duplication. |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | Liedtke (1995), *On Micro-Kernel Construction* | `adopt` | [orchestration](../research/orchestration.md) | Justifies keeping `srxd` under `< 50 MiB` RSS and delegating graph indexing to lazy `srx-index`. |

--------------------------------------------------------------------------------

*Drafted with EGM*
