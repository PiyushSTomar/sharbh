# Sharbh Git-Native Project Management (Markdown and Mermaid)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Features Index](./README.md) | [Feature Freeze](./freeze.md) | [Collaboration Spec](./collaboration.md) | [Proto Spec](../specs/proto.md) | [Kernel Spec](../specs/kernel.md) | [Sandbox Spec](../specs/sandbox.md) | [Surfaces Spec](../specs/surfaces.md) | [Collab Spec](../specs/collab.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Release Roadmap](../design/roadmap.md)

This specification defines the Git-native project manager inside the frozen `44`-crate architecture (zero `45`th crate).
Teams and agents manage work items as plain-text Markdown files under `plan/`.
Deterministic, guarded Mermaid `flowchart` diagrams and Kanban tables render on GitHub, GitLab, and Sharbh surfaces.
Live agent state overlays from `srx-kernel.db` and leaves Git worktrees clean.

```mermaid
flowchart LR
    Files["Git Plane: plan/tasks/*.md and plan/epics/*.md"] --> Sys["srx-sys (Confined OsFs, 8 KiB Slice, Atomic Write)"]
    Sys --> Kernel["srx-kernel (PlanEngine, Tarjan SCC, Mermaid Emit)"]
    Db["Runtime Plane: srx-kernel.db (dag_nodes, task_leases)"] --> Join["Overlay Join (plan_exec_links)"]
    Kernel --> Join
    Join --> Policy["srx-policy (Cedar 3c/3e/4/8/9 + DeclassificationReceipt)"]
    Join --> Kit["srx-kit (PlanBoardModel + Sugiyama Layout)"]
    Kit --> Surfaces["srx-ui / srx-tui / srx-mobile / srx CLI"]
    Kernel -->|"Merge Boundary Only (Refinery / srx plan sync)"| Index["plan/README.md (max 40 Nodes, Guarded Markers)"]
```

---

## 1. On-Disk Layout and Metadata Contract

### 1.1 Directory Structure

* `plan/tasks/<key>.md`: One Markdown file per task, bug, or chore.
* `plan/epics/<key>.md`: One Markdown file per epic that stores its L1 scoped Mermaid DAG and task table.
* `plan/README.md`: Generated L0 dashboard with milestone summary, epic rollup DAG, active-frontier DAG, and Kanban tables.

Item keys are lowercase, immutable, collision-free slugs that match `^[a-z][a-z0-9-]{1,31}$` (for example, `t-7k3m9p`, `e-4c8x2q`).
Reject Windows reserved device names (`con`, `prn`, `aux`, `nul`, `com1`–`com9`, `lpt1`–`lpt9`).
Require `filename_stem == key`.
Do not use sequential integer filenames (`PLAN-001.md`) or title slugs in paths.

### 1.2 Canonical Metadata Block (`<!-- srx:plan:meta -->`)

Place a fenced ```` ```toml ```` block at the top of the file after `<!-- srx:plan:meta -->`.
This format renders on GitHub and GitLab and requires no YAML parser in `srx-kernel`.

````markdown
<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a7b"
key = "t-7k3m9p"
kind = "task"
title = "Implement pure-Rust Sugiyama DAG layout"
status = "todo"
priority = "p1"
epic = "e-4c8x2q"
depends_on = ["t-2m9k4a"]
labels = ["ui", "dag"]

[ext]
# Reserved forward-compat table preserved verbatim across versions.
```

# Implement pure-Rust Sugiyama DAG layout

Human- or agent-authored specification body (tagged `TrustRank::RepoUnverified`).
````

Rules for the metadata block:

* Scan raw bytes for line-1 `<!-- srx:plan:meta -->`, line-2 ```` ```toml ````, and a closing ```` ``` ```` line before UTF-8 decode.
* Reject duplicate keys and unknown top-level keys (`#[serde(deny_unknown_fields)]`).
* Map lowercase TOML strings (`"task"`, `"todo"`, `"p1"`) through an internal `srx-kernel` DTO onto `srx-proto` `u8` wire enums.
* Bound `[ext]` to depth `<= 4`, `<= 32` keys, and `<= 2 KiB`. Preserve `[ext]` verbatim across rewrites and drop it from `srxd` RAM after parse.
* Cap `title <= 256 B`, `labels <= 16 x 48 B`, and `depends_on <= 64`.
* Preserve raw Markdown body bytes and original `CRLF` or `LF` line endings verbatim (`FF-124`).
* Apply recursive `K-INV-13` checks that forbid security-axis, arbitrary URL, hook, or command keys inside metadata.
* Permit structured `[ext].external_ref = { provider, id, url }` solely for `https://` URLs on user-global allowlisted tracker hosts. Disable auto-fetch and show `INV-SURF-24` Punycode warnings.
* Cap frontmatter slices at `8 KiB` and total item files at `256 KiB` (`OsFs::read_capped_under`).
* Reject `schema_version > BINARY_MAX` for writes. Show a read-only degraded view and an upgrade notice.

---

## 2. Guarded Sync Markers and Bounded Mermaid Export

### 2.1 Disjoint `srx-docgen` Marker Namespace

Use `<!-- srx:plan:start:<block_id> -->` and `<!-- srx:plan:end:<block_id> -->` in `plan/README.md` and `plan/epics/<key>.md`.
Canonical block IDs are `summary`, `dag`, `kanban`, and `epics`.
Ignore markers inside fenced code blocks (```` ``` ```` or `~~~`).
Do not reuse `<!-- srx:sync:start:* -->` so `srx-docgen` never emits `SYNC_UNKNOWN_ID`.

### 2.2 Merge-Boundary Projection Only

* Feature branches and agent worktrees edit only their isolated `plan/tasks/<key>.md` or `plan/epics/<key>.md` file.
* Worker branches never rewrite `plan/README.md`.
* Materialize `plan/README.md` strictly at the merge boundary (`Refinery` land step, `srx plan sync` on `main`, or CI check).
* Provide an opt-in Git merge driver (`srx plan resolve`, `merge=srx-plan`). It merges non-guarded prose only.
* Regenerate guarded blocks inside `srx plan resolve` only when all `plan/tasks/*` index entries sit at stage `0`. Otherwise write a stale marker and defer to `Refinery` or `srx plan sync`.

### 2.3 Bounded Mermaid and Table Rules

* Emit `flowchart TD` (or `flowchart LR`) on line 1. Omit `%%{init}%%`, `click` directives, HTML tags, and `<`/`>`.
* Map node IDs deterministically as `n_<key>` with `-` replaced by `_` (injective because `_` stays outside the key regex).
* Strip `"`, `` ` ``, `<`, `>`, `#`, `&`, `\r`, `\n`, ANSI escapes, and Unicode Bidi controls from all node and subgraph labels.
* Wrap each label in double quotes and truncate at `64` graphemes.
* Prefix non-color status tags (`[BKLG]`, `[TODO]`, `[WIP]`, `[REV]`, `[BLK]`, `[DONE]`, `[CANC]`).
* Escape `|`, `\`, `[`, `]`, `<`, `>`, newlines, and `<!--` in Kanban, summary, and epic Markdown tables.
* Sort all subgraphs, nodes, edges, and table rows with `BTreeMap`/`BTreeSet` for byte-deterministic diffs.
* Cap each Mermaid block at `40` nodes and `32 KiB` (`plan/README.md` total `<= 256 KiB`). Print a plain truncation line and CLI drilldown command when a block reaches the cap.
* In `FF-051` preview render, ignore `click`, `href`, `%%{init}%%`, external `classDef` URLs, and raw HTML tags.
* Never parse hand-edited Mermaid syntax back into structured task state.

---

## 3. Two-Plane State Split and Security Rules

| Plane | Owner | Stored State | Write Rule |
| :--- | :--- | :--- | :--- |
| **Durable Git Plane** | `plan/tasks/*.md`, `plan/epics/*.md` | `title`, `epic`, `depends_on`, `priority`, coarse `status` (`backlog`, `todo`, `in_progress`, `in_review`, `blocked`, `done`, `cancelled`) | Surgical `toml_edit` patch with `expected_blake3` check and atomic temp-`fsync`-`rename` via `srx-sys`. |
| **Ephemeral Runtime Plane** | `srx-kernel.db` (`plan_exec_links`) | `plan_item_id`, `workspace_id`, `campaign_id`, `task_id`, `run_id`, `task_leases`, `frontmatter_sha256`, `content_blake3`, `link_state` | `srxd` updates this table and writes zero agent heartbeats or raw logs to Git files. |

* **Derived badge:** Surfaces display `git_status` and `live_overlay_state` separately. Emit `PlanOverlayMismatch` if frontmatter or body digests drift while a lease stays active.
* **No automatic done-writes:** When an agent completes a task, show `[Review & Mark Done]` on the card instead of automatic worktree writes.
* **`Cedar` Invariant 3c:** Add `plan/**` to `protectedPath` and gate both `WriteFile` and `MutatePlan`. For non-existent targets, walk ancestors with `O_NOFOLLOW` and fail closed to `protectedPath = true`.
* **OS-sandbox confinement:** Mount `plan/**` read-only in `srx-jail`, `Landlock`, `Seatbelt`, and `AppContainer` for all agent and BYO sessions.
* **Hash-pinned dispatch (`Invariant 3e`):** On `DispatchPlanTask`, read `<= 256 KiB` once via confined `OsFs`, pin those bytes in CAS, and bind `DeclassificationReceipt.source_digest` to `content_blake3`. Preview `(plan_item_id, body, content_blake3)`. Only `User` or verified biometric non-`TvKiosk` `Peer` may dispatch.
* **Voice and mobile gates:** `Cedar` Invariants 4 and 8 block voice-only and non-biometric `Peer` invocations of `MutatePlan` and `DispatchPlanTask`.
* **`AgentMode::Plan` proposal rule:** Invariant 9 blocks `WriteFile`, `MutatePlan`, and `DispatchPlanTask` in `Plan` and `Explore` modes. Agents in those modes emit `PlanOp` proposals that `srxd` writes after human confirmation.
* **Closed mutable fields:** `PlanOp::SetScalarField` accepts the closed `PlanScalarField` enum (`Title`, `Status`, `Priority`, `Epic`, `Labels`). `id`, `key`, and `schema_version` stay immutable.
* **External tracker taint:** Imported `v0.2.0` GitHub, Linear, and Jira items stay clamped at `TrustRank::UntrustedExternal` (`0`). Run `SecretMatcher` (`K-INV-12`) to redact or quarantine pre-write.
* **Safe cross-process writes:** Stage atomic temp files with `O_CREAT | O_EXCL | O_NOFOLLOW` in `.git/srx-tmp/` outside `plan/`. Share advisory `FileLock` `$XDG_RUNTIME_DIR/srx/<profile_hash>/<repo_hash>.plan.lock` between CLI and `srxd`.
* **Fault isolation:** Malformed files, duplicate keys, unresolved edges, and dependency cycles render as `PlanDiagnostic` quarantine cards with `file:line:col` links. They never crash the board.
* **`srxd` RSS ceiling:** Read only `<= 8 KiB` metadata slices on demand with zero boot-time scan. Keep task bodies out of `srxd` RAM (`< 2 MB` at `5,000` tasks).

---

## 4. `srx plan` CLI Surface

All file-backed commands run when `srxd` is offline (`INV-SURF-16`). They support `--json`, `--ascii-icons`, `NO_COLOR`, and `TERM=dumb`.

| Command | Daemon Required? | Behavior |
| :--- | :--- | :--- |
| `srx plan new "<title>" [--epic <key>] [--depends-on <key>...]` | No | Creates `plan/tasks/<key>.md` with UUIDv7 `id` and collision-free `key`. |
| `srx plan list [--ready] [--blocked] [--epic <key>] [--json]` | No (overlay if live) | Lists tasks; `--ready` prints the unblocked frontier. |
| `srx plan show <key> [--json]` | No (overlay if live) | Prints Git metadata and live `srx-kernel.db` overlay separately. |
| `srx plan move <key> <status>` | No | Patches `status` atomically with `expected_blake3` guard and shared `FileLock`. |
| `srx plan dep add\|rm <key> <blocker-key>` | No | Edits `depends_on`; rejects cycles before write. |
| `srx plan dag [--epic <key>] [--format mermaid\|tree\|json]` | No | Prints bounded Mermaid, topological tree, or JSON graph. |
| `srx plan sync [--check]` / `srx plan resolve` | No | Regenerates guarded blocks in `plan/README.md` and `plan/epics/*.md`. |
| `srx plan check [--sarif\|--json]` | No | Checks schema, duplicate IDs, unresolved edges, cycles, and README drift. |
| `srx plan inspect <key> --json` | Optional | Dumps metadata, `plan_exec_links`, active lease, verdict, and breaker state. |
| `srx plan dispatch <key> [--plan-only]` | Yes (`srxd`) | Evaluates `Cedar` `DispatchPlanTask` and submits `TaskSubmission`. |

---

## 5. Release Staging and Zero-45th-Crate Ownership

* **`v0.1.0` (Lean Wedge):** Ship the `plan/` file format, `<!-- srx:plan:meta -->` parser, `srx plan` CLI, and `Refinery` `plan/README.md` sync. Include `plan_exec_links` (`user_version = 1`), `Cedar` Invariants 3c/3e/4/8/9, `ICONOGRAPHY.md` §5.5 glyphs, and the `FF-051` viewer in `srx-ui`. Keep `srx-mobile` view and biometric-approval only.
* **`v0.2.0` (Interactive UI and One-Way Trackers):** Add Desktop/TUI Kanban and off-thread Sugiyama + Manhattan DAG canvas in `srx-kit` (`< 4 ms` frustum-culled `PartView`). Include `80x24` tree/tabbed TUI fallback, `F6`/`SPC p` keyboard parity, and `srx-index.db` plan cache. Support one-way GitHub, Linear, and Jira import via `srx-proxy --broker` (`<= 100` items per batch, deduplicated by `(provider, external_id)`, human-confirmed pre-write). Ship clickable `external_ref` links. Omit bidirectional sync and WebView Gantt.
* **`v0.3.0` (CRDT Unification):** Ship sharded `loro` CRDT over `plan/` (`1` `plan-index:<genesis_oid_hex>` doc + `<= 8` hot `LoroText` prose docs). Pin `PeerID(0)` genesis to one immutable `genesis_commit_oid`. Quarantine entire nontrivial Tarjan SCCs (`PlanEdge.cycle_conflict = true`) without wall-clock `hlc_ts`. Sync `plan-index` snapshots via `iroh-blobs` under `CLB-10`. Require full shard, `SSHSIG`, and `K-INV-12`/`13` checks before `srx plan export --materialize`. Subsume `refs/sharbh/{issues,boards}/*` COBs into one sole CRDT authority.

### Cross-Crate Ownership (Zero `45`th Crate)

| Crate | Plan Ownership |
| :--- | :--- |
| `srx-proto` | `PlanItemId`, `PlanScalarField`, `PlanOp` (`body_cas: Option<ContentDigest>` on `CreateTask`), `PlanProposalBatch`, `PlanMutateRequest`, `PlanOverlayMismatch`, `0x0130..=0x013F`, `CapFlags::PLAN_V1` bit `15`. |
| `srx-kernel` | Pure `PlanEngine` (zero `PathBuf`, zero HTTP, zero YAML; internal TOML DTO, `blake3`, `toml_edit`). |
| `srx-sys` | Root-confined `OsFs`, `ConfinedDir`, shared `FileLock`, atomic `.git/srx-tmp/` writes, `75 ms` `EventCoalescer`. |
| `srx-vcs` | `HEAD` reads, `Refinery` merge-boundary `plan/README.md` sync, `srx plan resolve` driver. |
| `srx-store` | `plan_exec_links` (`STRICT` DDL, FKs, `link_state`, `content_blake3`). |
| `srx-policy` | `Cedar` Invariants 3c, 3e, 4, 8, 9, and `9b` (`inv-9b-plan-explore-write-tools`, `MutatePlan`, and `DispatchPlanTask`; see [design/swarm.md](../design/swarm.md) and `FF-133`). |
| `srx-kit`, `srx-icons` | `PlanBoardModel`, off-thread Sugiyama layout, and §5.5 status glyphs. |
| `srx-agent`, `srx-bots`, `srx-sandbox` (`srx-proxy`) | `v0.2.0` one-way tracker import, `SecretMatcher` scrub, read-only OS-sandbox `plan/**` mounts. |
| `srx-collab` | `v0.3.0` sharded `loro` CRDT, `iroh-blobs` snapshots, `export --materialize`. |

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`2611.35056v1`](https://arxiv.org/abs/2611.35056v1) | `validate` | [orchestration](../research/orchestration.md) | Design-intent capture supports Git-native `plan/` specs written before code. |
| [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | SWE-bench ties executable task criteria directly to repository changes. |
| [`2407.01489v2`](https://arxiv.org/abs/2407.01489v2) | `counterpoint` | [agents](../research/agents.md) | `Agentless` supports staged localization, repair, and verification gates. |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657v3) | `threat` | [orchestration](../research/orchestration.md) | Multi-agent drift and lease failures motivate strict plan overlay checks. |
