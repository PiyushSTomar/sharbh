# Sharbh Swarm Command Lifecycle and Functional Role Architecture

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Date:** 2026-12-21
* **Status:** Resolved (Audited with `/egm-review` and `/egm-resolve`; Ready for Phase 1)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Canonical Agents](../.agents/README.md) | [Orchestration Feature Specification](../features/orchestration.md) | [Plan Feature Specification](../features/plan.md) | [Feature Freeze](../features/freeze.md) | [Agent Specification](../specs/agent.md) | [Kernel Specification](../specs/kernel.md) | [Sandbox Specification](../specs/sandbox.md) | [Proto Specification](../specs/proto.md) | [OmO Dossier](../dossiers/omo/README.md) | [Workflows](./workflows.md)

---

## Overview

This document defines the Sharbh swarm command lifecycle, six built-in functional role profiles, two optional roles, and user-global model presets. It covers the development workflow plane (`v0.0.1`) and the pure-Rust product runtime plane (`v0.1.0` and `v0.2.0`).

* **Development Workflow Plane (`v0.0.1`):** Add three read-only doors (`.agents/doors/{hyperplan,brainstorm,map}.md`) as lean prompt templates. The total rises from `9` to `12` doors (`72` projected files: `2` files per door under `.agents/skills/<door>/` plus `4` harness command directories).
* **Product Runtime Plane (`v0.1.0`):** Protect the `v0.1.0` feature freeze inside the planned `44`-crate workspace (`30` active `v0.1.0` members at Checkpoint `0F`). Keep `46` `v0.1.0` tables in `srx-kernel.db` (`54` cumulative through `user_version = 4`) and `7` tables (`14` triggers) in `srx-audit.db`. Ship read-only `AgentMode::Plan` proposals, `srx-index` `/map`, and durable limits through current tables.
* **Product Runtime Plane (`v0.2.0`):** Define interfaces for `/work`, unified `/loop` (`FF-023` `/goal`), `/brainstorm`, opt-in `--council`, `UserGlobal` presets, generic `[aliases]`, and live DAG panes. Defer Operations Research swarm primitives to `## Future Improvements` until post-`v0.2.0` telemetry exists.

---

## Terminology

This engineering specification uses internal terms that do not appear in `PUBLIC_DOCS` (`README.md`, `CONTRIBUTING.md`, `SUPPORT.md`, and `design/sharbh.md`). Public documents state *"cold-context independent audit"* instead of `EGM` or `Goldfish`.

| Term | Definition |
| :--- | :--- |
| `Doors` and `ux_hygiene` | Canonical Markdown slash-command templates in `.agents/doors/*.md` that provide prompt-level guidance across the Core 6 harnesses. |
| `EGM`, `Goldfish`, `egm_lenses` | Internal cold-context audit protocol (`egm-review`) where fresh subagents (`Goldfish`) evaluate a draft across independent review lenses. |
| `Bucket D` | Deterministic verification gate (compiler, linter, or test exit code `0`) that rejects LLM self-certification. |
| `Refinery` and `RefineryMerge` | Serial merge queue and `NodeKind::RefineryMerge` gate that integrates verified worker branches onto `main` after human approval. |
| `Lane-C` and `TrustRank` | Isolated external network lane (`srx-proxy`) that tags fetched bytes at `TrustRank::UntrustedExternal` (`0`), below `RepoUnverified` (`1`). |
| `Zone 0` | Fixed prefix of the system prompt (`<= 8` inline skill stubs and `< 1,000` startup tokens) preserved for prompt-cache hits. |
| `Checkpoint 0F` | Milestone in `v0.1.0` that adds `srx-index-sys`, `srx-onnx`, and `srx-index` (bringing active workspace members to `30` of `44` planned). |
| `AirgapLocal` and `LocalPrivate` | `AirgapLocal` disables all network egress by default; `LocalPrivate` selects a resident local model provider with zero external API calls. |
| `AvailabilityHold` | Non-fatal status recorded when optional scouts or fresh subagents are absent (`SingleFamilyLocal` or `SingleSessionDegraded`); it never increments `SystemicFaultStreak`. |
| `ProviderRelay` | Planned `v0.2.0` event stream that delivers `OSC 7501` and `AdeSpanEvent` progress updates with lossy backpressure (`K-INV-16`). |

---

## Decision Summary

| Axis | Decision | Summary |
| :--- | :--- | :--- |
| `A` | `A3` (Hybrid Phased Scope) | Ship three read-only doors (`hyperplan`, `brainstorm`, `map`) in `v0.0.1`. Protect `v0.1.0` freeze. Stage `/work`, `/loop`, and `--council` in `v0.2.0`. |
| `B` | `B2` (Two-Stage Default) | Default `/hyperplan` to Stage 1 parallel scouts and Stage 2 blind cold audit. Gate opt-in `--council` behind `v0.2.0` benchmarks. |
| `C` | `C1` (Primitive Unification) | Unify `FF-023` `/goal` into `/loop` in `v0.2.0`. Keep `/map` on `srx-index`. Declare `hyperplan` as a Technical Name (`TN`). |
| `D` | `D1` (Generic Aliases) | Allow strictly generic `[aliases]` only in `ConfigLayer::UserGlobal` (`~/.config/srx/config.toml`). Exclude rival `SUL-1.0` mnemonics from the repository. |
| `E` | `E1` (Role Compression) | Compress 13 `OmO` personas into six built-in functional roles plus two opt-in roles (`Observer` and `Council`). Pair roles with named `ModelIntent` presets. |
| `F` | Deferred (`Future Improvements`) | Defer Operations Research swarm intelligence (`MMAS`, `RCPSP`, Quorum Sensing, Tabu Search, `UCB1`, `ABC`) until post-`v0.2.0` telemetry justifies it. |

---

## The Problem

Sharbh developers and end users face five operational gaps today:

1. **No read-only swarm planning door in the development workflow:** Developers have nine doors (`start`, `fix`, `land`, `promote`, `triage`, `review`, `report`, `scout`, `ship`). They lack dedicated read-only doors for parallel research scouts, interactive ideation, and codebase maps across the Core 6 harnesses.
2. **External orchestrators carry license and runtime defects:** `OmO` (`oh-my-openagent`) uses `SUL-1.0` and runs on TypeScript and Bun without OS sandboxes. It splits routing across 13 personas (`Sisyphus`, `Atlas`, `Sisyphus-Junior`, `Prometheus`, `Metis`, `Momus`, `Hephaestus`, `Oracle`, `Explore`, `Librarian`, `Multimodal-Looker`, `Frontend-UI-UX-Engineer`, `Kibitzer`). `oh-my-opencode-slim` (`MIT`) lowers role count, yet keeps Bun overhead, zero OS confinement, zero `Cedar` policies, and no durable spend limits.
3. **Uncontrolled multi-agent spend and prompt-injection exposure:** Five uncached scouts at `150,000` input tokens each (for example, `` `$3.00` `` to `` `$12.00` `` per million tokens) can exceed `` `$5.00` `` `TaskUsdCap`. External web content enters at `TrustRank::UntrustedExternal` (`0`). Without Lane-C quarantine and human declassification, it risks taint escalation into `plan/**` (`RepoUnverified = 1`).
4. **Control-plane gaps in current specifications:** `baseline.cedar` Invariant `9` blocks disk and plan writes in `Plan` and `Explore` mode. It does not block write MCP tools, arbitrary tool calls, or non-LLM secret injection. `PlanOp::CreateTask` lacks DAG metadata and `CAS` body digest fields for atomic proposals. `GoalLoopGuard` and `LoopThrashGuard` live only in memory and reset across restarts.
5. **Skill budget overflow and eight documentation contradictions:** `.agents/skills/` holds `12` skills, which exceeds `PromptAssembler`'s `MAX_INLINE_SKILL_STUBS = 8` cap. Eight contradictions span repository documents:
   * `dossiers/omo/README.md` omits 6 of the 13 `OmO` agents and uses stale `MIT OR Apache-2.0` text instead of `MIT`.
   * `dossiers/omo/README.md:47` and `features/orchestration.md:35` write `released_at` instead of `released_ns`.
   * `design/sharbh.md:92` disagrees with the hybrid phased scope (`A3`) and two-stage default (`B2`).
   * `design/roadmap.md:50, 73, 145-148, 195` conflicts with Checkpoint `0F` `srx-index` and the frozen `7`-table `srx-audit.db`.
   * `.agents/README.md` and `design/workflows.md` hardcode `9` doors instead of `12`.
   * `features/matrix.md` references legacy `./scripts/track.sh` and stale `MIT OR Apache-2.0` text.
   * `features/freeze.md` omits reconciliation between `FF-017` (`srx-index` `v0.2.0`) and `0F`, and between `FF-023` (`/goal`) and `/loop`.
   * `specs/agent.md:891` and `specs/agent.md:914` disagree on the canonical `Auto-Wiki` Git reference prefix.

This design fixes those gaps with a clean-room `Apache-2.0` lifecycle and six functional roles plus two opt-in roles. Frozen crate and table counts do not change.

---

## Goals

* Deliver three read-only development workflow doors (`hyperplan`, `brainstorm`, `map`) across the Core 6 harnesses at `<= 3,500 B` per door with zero drift under `cargo xtask flow agents check`.
* Preserve the planned `44`-crate workspace (`30` active `v0.1.0` crates at `0F`), `46` `v0.1.0` kernel tables (`54` cumulative), and `7`-table `srx-audit.db` (`14` triggers). Keep `ProtoVersion {1, 0}`, four-value `AgentMode`, and four-value `dag_edges.kind` unchanged.
* Exclude manual slash commands (`disable-model-invocation: true`) from `Zone 0` inline stubs so `PromptAssembler` stays at `<= 8` inline stubs and `< 1,000` startup tokens.
* Default `/hyperplan` to two stages (Stage 1 parallel scouts and Stage 2 blind cold audit). Gate the two-round Debate-to-Artifact Firewall behind opt-in `--council` in `v0.2.0`.
* Compress `OmO`'s 13 personas into six built-in roles plus two disabled opt-ins (`Observer` and `v0.2.0` `Council`). Disabled opt-ins cost `0` `Zone 0` tokens.
* Enforce fail-closed read-only planning (`Cedar` Invariant `9b`), atomic `PlanProposalBatch` (`rpc_kind::PLAN_PROPOSE`, `0x0133`), single-hop Lane-C extraction, `K-INV-12` secret scrub, and `DeclassificationReceipt` before `plan/**` writes.
* Enforce deterministic `Bucket D` checks for unified `/loop` (`v0.2.0`), durable spend and iteration caps in `srx-audit.db` and `srx-kernel.db`, and offline `AirgapLocal` execution with `AvailabilityHold`.
* Support generic `ConfigLayer::UserGlobal` `[aliases]` and named `ModelIntent` presets in `~/.config/srx/config.toml` with zero `SUL-1.0` rival mnemonics in repository files.
* Expand `dossiers/omo/README.md` to all 13 `OmO` agents and add `dossiers/oh-my-opencode-slim/README.md` as an `MIT` clean-room dossier.

---

## Non-Goals

* Sharbh does not add a `45th` workspace crate, a `10th` `specs/` file, a `21st` `features/` file, or `ADR-0009`.
* Sharbh does not run `ALTER TABLE` on `srx-audit.db`, add new `breaker_events.kind` SQL values, or add a fifth `AgentMode` or `dag_edges.kind`.
* Sharbh does not model `OmO`'s 13 personas one-to-one as built-in prompts.
* Sharbh does not allow `/hyperplan` or `/brainstorm` to edit `plan/**` or source files without explicit human confirmation.
* Sharbh does not allow `/loop` to self-certify completion through LLM judgment without a deterministic `Bucket D` `--verify` gate.
* Sharbh does not generate `AGENTS.md` files inside repository subdirectories.
* Sharbh does not accept repo-scoped alias overrides in `.srx/config.toml` or include `SUL-1.0` rival abbreviations in docs or code.
* Sharbh does not poll SQLite from live DAG UI panes or raise `srxd` idle RSS above the `50 MB` budget target.
* Sharbh does not add `SRX_FLOW_READONLY=1`, `cargo xtask flow aliases install`, or Operations Research swarm metaheuristics in `v0.0.1` or `v0.1.0`.

---

## Open Questions

None.

---

## Critical User Journeys (CUJs)

### CUJ 1: Development Workflow `/hyperplan` Across Core 6 Harnesses (`v0.0.1`)

* **Given:** A maintainer works in a Sharbh worktree with any Core 6 harness (`Antigravity`, `Claude Code`, `Codex`, `Gemini CLI`, `OpenCode`, or `Cursor`) and rendered `12`-door templates.
* **When:** The maintainer runs `/hyperplan <goal>` to evaluate a design change.
* **Then:** The root harness dispatches parallel read-only scouts that write redacted YAML claims under `.srx/runs/<run_id>/stage1/`. It builds `decision-brief.md` and `proposed-plan-ops.yaml` and runs a Stage 2 blind cold audit without raw `stage1/` logs. Each output records `isolation_mode: isolated_cold | single_session_degraded` (plus `AvailabilityHold` if degraded). Tracked repository files stay clean until the maintainer approves a write.

### CUJ 2: Offline `AirgapLocal` `/map` and `/hyperplan` (`v0.1.0`)

* **Given:** A user starts Sharbh in default `AirgapLocal` mode with a `LocalPrivate` model and no network access.
* **When:** The user runs `/map` and then `/hyperplan <goal>`.
* **Then:** `/map` calls Checkpoint `0F` `srx-index` over IPC (`0x0800..=0x08FF`) with zero LLM tokens. It returns a `<= 1,500`-token `CodeGraphResponse` stamped with `indexed_tree_oid` and `GraphCompleteness::Partial` (full semantic call graph arrives with `FF-017` in `v0.2.0`), and writes zero `AGENTS.md` files. `/hyperplan` runs Local Scouts and blind local audit, skips Optional External Scouts without `SystemicFaultStreak` increase, sets `compute_receipts.availability_hold = 1` (`SingleFamilyLocal`), and outputs a read-only `PlanProposalBatch`.

### CUJ 3: Tainted External Scout to Human-Confirmed `PlanProposalBatch` (`v0.1.0`)

* **Given:** Online egress is active through `srx-proxy`, and the user grants one upfront `ApprovalReceipt` for single-hop `ActionRisk::NetworkRead` (`3`).
* **When:** `/hyperplan` invokes a Lane-C `External Scout` to read public specifications or RFCs.
* **Then:** The External Scout receives zero private repository files and zero `/map` symbols. `srx-proxy` enforces `PinnedAllowRule { max_redirects: 0, credential_slot: "" }` and stores raw bytes in `CAS` Lane C tagged `TrustRank::UntrustedExternal` (`0`). A zero-tool extractor returns `<= 1,500`-token facts scrubbed by `SecretMatcher` (`K-INV-12`: secret detection). `PlanProposalBatch` (`0x0133`) stores task prose in `body_cas`, lists `tainted_sources`, passes `PlanEngine::validate_graph` (Tarjan SCC), and shows one approval card that binds `DeclassificationReceipt` (`source_digest = bundle_blake3`) before `srxd` writes `plan/**`.

### CUJ 4: Multi-Task `/work` DAG Fan-Out and Unified `/loop` Convergence (`v0.2.0`)

* **Given:** A human approved an epic DAG whose tasks declare disjoint file-ownership globs and deterministic `Bucket D` checks.
* **When:** The user approves one batch manifest and starts `/work --epic <key>`. Tasks dispatch to `Builder` (`Quick` or `Deep`) workers that run `/loop --verify "<cmd>"`.
* **Then:** `srx-kernel` enforces single-active leases (`UNIQUE WHERE released_ns IS NULL`), clamps concurrency to `max(1, min(3, free_ram_gb / 4))` (warning below `4 GB`), and keeps `plan/**` read-only inside worker sandboxes. Each `/loop` iteration advances `DagNode.generation` (`10..50` max) in a fresh `SessionId`, while inner retries use `attempt` (`AttemptCap = 3` per `(TaskId, Generation)`). Only terminal loop outcomes enter `rolling_clean_window`. Execution halts on exit code `0`, `3` equal error hashes, `4` edit-revert cycles, `V01_GOAL_MAX_STALLS = 3`, or `TaskUsdCap`.

### CUJ 5: `UserGlobal` Model Preset Switch and Opt-In `Observer` or `--council` (`v0.2.0`)

* **Given:** A user defines `local-airgap`, `balanced`, and `deep-audit` presets in `~/.config/srx/config.toml` and leaves `Observer` and `Council` off.
* **When:** The user switches `active_preset` and runs `/hyperplan --council` or inspects a UI screenshot with `Observer`.
* **Then:** Default sessions incur `0` `Zone 0` tokens for `Observer` and `Council`. Under `--council`, `Stage 1b` runs at most two rounds (`<= 2` seats and `<= 4` `egm_lenses` under `LocalPrivate`). Reserve `30%` of budget and time for Stage 2 Cold Audit. The deterministic zero-LLM Debate-to-Artifact Firewall strips speaker IDs and transcripts, logs `input_cas_digests` and `excluded_debate_digests` in `verify_receipts.ext_jcs`, and rejects repo-level overrides with `ConfigWeakenDenied`.

---

## Technical Plan (Architecture)

### Dual-Plane Architecture and Graduation Flow

Sharbh shares one contract across two planes. Thin `v0.0.1` developer doors operate across the Core 6 harnesses today and graduate into pure-Rust product crates in `v0.1.0` and `v0.2.0`.

```mermaid
flowchart LR
    subgraph DevPlane["Development Workflow Plane (v0.0.1)"]
        Doors[".agents/doors/ (12 Doors)"] --> Flow["crates/srx-flow (std-only)"]
        Flow --> Core6["Core 6 Harnesses (ux_hygiene)"]
        Core6 --> Runs[".srx/runs/run_id (0700, gitignored)"]
    end
    subgraph ProductPlane["Product Runtime Plane (v0.1.0 and v0.2.0)"]
        Surfaces["srx CLI / srx-tui / srx-ui / srx-kit"] --> Proto["srx-proto (IPC and Slash Dispatch)"]
        Proto --> Agent["srx-agent (6+2 Roles and Orchestrator)"]
        Agent --> Kernel["srx-kernel (Task DAG and PlanEngine)"]
        Agent --> Index["srx-index (IPC 0x0800..=0x08FF)"]
        Agent --> Policy["srx-policy (Cedar Inv 3/3c/3e/4/8/9/9b)"]
        Kernel --> Store["srx-store (46 v0.1.0 Kernel + 7 Audit Tables)"]
        Kernel --> Relay["ProviderRelay (v0.2.0 Prerequisite)"]
        Relay --> Surfaces
    end
    Core6 -.->|"1-to-1 Graduation (v0.1.0 / v0.2.0)"| Proto
```

* `srx`, `srx-tui`, `srx-kit`, and `srx-ui` never depend on `srx-agent`. They parse slash commands through `srx-proto` and `srx-kit` and send IPC requests to `srxd`.
* `srx-agent` never depends on `srx-index` or `tree-sitter`. `/map` crosses IPC (`0x0800..=0x08FF`) through a `MapProvider` trait seam.
* `srx-kernel` keeps pure in-memory control logic with zero filesystem, SQLite, or `tree-sitter` imports (`K-INV-15`).
* Development Plane doors enforce `ux_hygiene` prompts only. Product Plane enforces `Cedar` policies and OS sandboxes (`Landlock`, `Seatbelt`, `AppContainer`).

### Five-Command Lifecycle and `/hyperplan` Pipeline

| Command | Plane and Release | `AgentMode` | Default Roles | Write Authority | Next Step |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `/brainstorm` | Dev `v0.0.1`, Product `v0.2.0` | `Plan` | `Planner` | Read-only | `/hyperplan` or formal draft |
| `/hyperplan` | Dev `v0.0.1`, Product `v0.1.0` (`--council` `v0.2.0`) | `Plan` | `Scout` (Local and Lane-C) and `Auditor` | Read-only (`PlanProposalBatch`) | Human confirm to `/ship` or `/work` |
| `/map` | Dev `v0.0.1`, Product `v0.1.0` (`0F` `srx-index`) | `Explore` | Zero-LLM `srx-index` (`Partial` until `FF-017`) | Read-only (`srx-index.db` cache only) | `/hyperplan` Round 0 digest |
| `/work` | Product `v0.2.0` (Dev keeps `/ship`) | `Build` | `Conductor` and `Builder` (`Quick` or `Deep`) | Isolated worktree; `plan/**` read-only | `Refinery` to human `done` write |
| `/loop` *(Claude Code: `/srx:loop`)* | Product `v0.2.0` (merges `FF-023` `/goal`) | `Build` | `Builder` and `Bucket D` gate | Isolated worktree; fresh `SessionId` | `Refinery` or `LoopThrashGuard` stop |
| `/ship` *(existing)* | Dev `v0.0.1` | `Build` | Single-task cold audit | Worktree and guarded release | `origin/main` and signed tag |
| `/scout` *(existing)* | Dev `v0.0.1` maintainer only | `Explore` | Competitive dossier search | `design/<slug>/` dossiers | `cargo xtask scout sync` |

`/hyperplan` runs two stages by default (`B2`). Opt-in `--council` (`v0.2.0`) inserts `Stage 1b` and a deterministic zero-LLM Debate-to-Artifact Firewall before `Stage 2` Cold Audit runs.

```mermaid
flowchart TD
    Goal["Operator Goal or Epic Key"] --> R0["Round 0: Zero-LLM /map Digest (CAS)"]
    R0 --> S1L["Stage 1: Local Scouts (Repo, Specs, Plan)"]
    R0 --> S1E["Stage 1: External Scouts (Lane-C, No Private Context)"]
    S1L --> Synth["Synthesis Intermediary (Scrubs K-INV-12)"]
    S1E -->|"CAS Stub max 1500 tok (UntrustedExternal)"| Synth
    Synth -->|"Default B2 (30% Budget Ring-Fence)"| Cold["Stage 2: Blind Cold Audit (CacheRetention::None)"]
    Synth -->|"Opt-in --council Stage 1b (v0.2.0)"| C1["Round 1: Council Positions (max 3 Seats)"]
    C1 -->|"Disputed Claims Only"| C2["Round 2: Cross-Critique (Serial on Local VRAM)"]
    C2 --> FW["Debate-to-Artifact Firewall (Zero-LLM Strip)"]
    FW --> Cold
    Cold --> Batch["PlanProposalBatch (0x0133, Tarjan SCC)"]
    Batch --> Human["Single Human ApprovalCard and DeclassificationReceipt"]
```

* **Development Plane artifacts (`v0.0.1`):** Gitignored `.srx/runs/<run_id>/` (`0700`, `K-INV-12` redacted) stores `map.yaml`, `stage1/scout-<lens>.yaml`, optional `stage1b/round-<1|2>.yaml`, `decision-brief.md`, and `proposed-plan-ops.yaml`. It also stores `stage2/egm-input.md` (without raw `stage1/` or `stage1b/` logs), `stage2/egm-<lens>.yaml`, and `stage2/egm-synthesis.yaml`. Each YAML output carries `isolation_mode: isolated_cold | single_session_degraded`.
* **Product Plane artifacts (`v0.1.0` and `v0.2.0`):** Store stage payloads in local `CAS` pinned with `cas_pins (owner_kind = 'hyperplan_run', owner_id = run_id)` and canonical RFC 8785 `JCS` summaries in `audit_events`. Unpin `hyperplan_run` entries on batch settle or discard, and sweep stale pins after a `7 d` TTL inside `run_orphan_gc`.
* **Budget protection:** Reserve `30%` of `usd_cap` and `wall_timeout_s` for Stage 2 Cold Audit and Synthesis. Warn before dispatch if remaining `CampaignUsdCap` falls below the projected run cost.

### Six Built-In Functional Role Profiles and Two Opt-Ins

| Sharbh Role Profile | Default `AgentMode` | Default `ModelIntent` | `ActionRisk` and `CacheRetention` | `Zone 0` Cost | Supersedes (`OmO` 13 and `slim`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Session Root / Conductor** | `Build` or `General` | `Standard` | Policy-gated / `Default` (`StickyCache`) | Built-in | `Sisyphus`, `Atlas` / `Orchestrator` |
| **Planner** | `Plan` | `Deep` | `ReadOnly` (`0`) / `Default` (`StickyCache`) | Built-in (`0` stub) | `Prometheus` / `/interview` |
| **Scout (Local / Lane-C External)** | `Explore` or `Plan` | `Quick` or `Standard` | `0` or single-hop `3` / `None` | Built-in (`0` stub) | `Explore`, `Metis`, `Librarian` / `Explorer`, `Librarian` |
| **Auditor (Cold Verify / Advisor)** | `Explore` or `Plan` | `Verify` or `Deep` | `ReadOnly` (`0`) / `None` | Built-in (`0` stub) | `Momus`, `Oracle` / `Oracle` |
| **Builder (Quick / Deep)** | `Build` | `Quick` or `Deep` | Worktree-confined / `Default` (`StickyCache`) | Built-in (`0` stub) | `Sisyphus-Junior`, `Hephaestus`, `Frontend-UI-UX-Engineer` / `Fixer`, `Designer` |
| **Advisory Sidecar** | `Explore` | `Quick` | `ReadOnly` (`0`, zero net) / `None` | Built-in (`0` stub) | `Kibitzer` / memory sidecar |
| **Observer** *(opt-in, off)* | `Explore` | `Standard` (vision) | `ReadOnly` (`<= 1,500 tok`) / `None` | `0` when off | `Multimodal-Looker` / `Observer` |
| **Council Seat** *(opt-in `v0.2.0`, off)* | `Plan` | `Deep` or `Verify` | `ReadOnly` (`0`) / `None` (serial VRAM) | `0` when off | `hyperplan` seats / `Council`, `councillor-*` |

* `CacheRetention` uses only `Default` and `None` (`crates/srx-llm/src/types.rs:44-48`). `StickyCache` belongs to `RotationStrategy` (`types.rs:71-77`).
* Frontend and documentation rules live in `.srx/rules/*.md` and `brand/tokens.toml`, not in persona prompts.

### Wire, Schema, Policy, Prompt-Budget, and Config Contracts

* **`srx-proto` (frozen `ProtoVersion {1, 0}`):**
  * Reuse existing `rpc_kind::PLAN_PROPOSE` (`0x0133`) and existing `CapFlags::PLAN_V1 = 1 << 15` (`version.rs:194, 210`). Defer `CapFlags::SWARM_V1 = 1 << 16` to `v0.2.0`.
  * Define `PlanProposalEntry { expected_blake3: Option<ContentDigest>, op: PlanOp }` with no duplicate wrapper fields. Place optional create metadata and `body_cas: Option<ContentDigest>` inside `PlanOp::CreateTask` to stay below `INLINE_PAYLOAD_CAP = 64 KiB` (`version.rs:18`).
  * Define `PlanProposalBatch { entries, tainted_sources: Vec<ContentDigest>, bundle_blake3: ContentDigest }` and apply or conflict responses that include `DeclassificationReceipt`. Serialize writes under `.plan.lock` with `NativeFs::write_atomic_under` (zero custom WAL or SHM).
  * Require interactive `select` or `edit` actions to run `PlanEngine::validate_graph` (Tarjan SCC) and `SecretMatcher` again, then compute a fresh `bundle_blake3` before `DeclassificationReceipt` bind.
  * Define `no_std` TLV extension tags in `crates/srx-proto/src/codec.rs` (not `#[cfg(feature = "std")]` `ipc.rs`): `0x0010` (`trace_id`, `16 B`), `0x0011` (`parent_span_id`, `8 B`), `0x0012` (`campaign_id`, `16 B`), and `0x0013` (`run_id`, `16 B`).
  * Map swarm nodes onto `Plan | Review | Edit | Verify | RefineryMerge` and mark `NodeKind` `#[non_exhaustive]` before `v0.1.0` freeze. Keep `AgentMode` and `dag_edges.kind` frozen at four variants each.
* **`srx-policy` (`crates/srx-policy/policies/baseline.cedar`):**
  * `context.actionRisk` is `Long` (`0..=5`, where `ReadOnly = 0` and `NetworkRead = 3`; `srx.cedarschema:16`, `engine.rs:358`).
  * Add `inv-9b-plan-explore-write-tools`:
    * Forbid `CallMcp`, `InvokeTool`, and `CallA2a` in `Plan` and `Explore` when `context.actionRisk > 0`, unless pinned in `McpScopePolicy::plan_readonly_allowlist`. Never trust external MCP `readOnlyHint` annotations.
    * Forbid `EgressHttp` and `InjectSecret` in `Plan` and `Explore` unless `(context.targetIsPinnedLlmProvider && context.actionRisk == 3)` or an upfront `ApprovalReceipt` binds a Lane-C `PinnedAllowRule { max_redirects: 0, credential_slot: "" }` (`actionRisk == 3`, zero secrets).
    * Forbid private repository files and `/map` symbol context inside External Scout prompts.
    * Update `srx.cedarschema` and `engine.rs` only if `inv-9b` requires a new boolean context attribute.
  * Retain Invariants `3`, `3c` (`plan/**` read-only), `3e` (hash-pinned `DispatchPlanTask`), `4`, and `8`.
* **`srx-store` and `srx-kernel` (frozen `7` audit + `46` `v0.1.0` kernel tables):**
  * Keep `srx-audit.db` frozen (`table_count() == 7`, `trigger_count() == 14`, zero `ALTER TABLE`). Keep `srx-kernel.db` at `46` `v0.1.0` tables (`54` cumulative through `user_version = 4`).
  * Keep `spend_reservations` in `srx-kernel.db` (`ddl.rs:477-492`). Checkpoint-revert reconciliation preserves spent and reserved rows.
  * Use `task_leases.released_ns` (not `released_at`, `ddl.rs:93-98`) and `nesting_depth CHECK (0..=4)`. Pass `nesting_depth` and `parent_dispatch_id` into `claim_lease`.
  * Map `/loop` iterations onto `DagNode.generation` (`max_generations = 10..50`) and inner retries onto `attempt` (`AttemptCap = 3` per `(TaskId, Generation)`). Record only terminal `/loop` outcomes in `rolling_clean_window`.
  * Create a synthetic `NodeKind::Plan` `dag_nodes` row for standalone `/hyperplan` runs so `BreakerLedger` uses typed `(CampaignId, TaskId)` keys. Avoid unbounded `audit_events` full-table scans on startup or hot paths.
  * Persist `GoalLoopGuard` and `LoopThrashGuard` across restarts in both `v0.1.0` (`/goal`) and `v0.2.0` (`/loop`).
  * Keep `v0.1.0` file-overlap checks static; reserve `file_edit_intents` for a `v0.2.0` `user_version = 2` kernel table.
* **`srx-agent`, `srx-index`, and Client Dispatch:**
  * Add `manual_only: bool` on `SkillStub` (`crates/srx-agent/src/prompt.rs:74-86`). Filter `!manual_only` before `inline_skills` and `overflow_skill_count` math so `Zone 0` stays at `<= 8` inline stubs (`<= 600` tokens, `< 1,000` startup tokens).
  * Place slash-command parse logic and metadata in `srx-proto` and `srx-kit`; dispatch requests over IPC to `srxd` (`srx-agent`).
  * Call Checkpoint `0F` `srx-index` over IPC (`0x0800..=0x08FF`) behind a `MapProvider` trait seam in `srx-agent`. Return `GraphCompleteness::Partial` until `FF-017` adds full semantic call graphs in `v0.2.0`. Standardize `Auto-Wiki` on `refs/sharbh/wiki/<branch-slug>` across `specs/agent.md:891` and `specs/agent.md:914`.
* **User-Global Config (`~/.config/srx/config.toml`, `0600`, `ConfigLayer::UserGlobal`):**
  * Validate in `crates/srx-kernel/src/config.rs` with `#[serde(deny_unknown_fields)]`. Reject `[aliases]`, `[presets]`, and `[roles]` inside untrusted `.srx/config.toml` with `ConfigWeakenDenied` (`K-INV-13`: untrusted config cannot weaken security).
  * Expand `[aliases]` before `Cedar` evaluation. Forbid `--autonomy`, `--sandbox`, `--egress`, and `--tier3-override` inside alias values. Show the expanded command verbatim on `ApprovalCard`. Obey `OrgMdm` (`ConfigLayer = 4`) tighten-only locks.

```toml
# Strictly ConfigLayer::UserGlobal. Rejected in .srx/config.toml (ConfigWeakenDenied).
active_preset = "balanced"

[aliases]
# Generic user-defined shortcuts only; depth <= 1, zero cycles, reserved names blocked.

[presets.balanced]
rotation = "sticky-cache" # sticky-cache | fill-first | weighted-tier | least-loaded
quick = ["local:fast"]
standard = ["provider:standard", "local:default"]
deep = ["provider:deep", "provider:standard"]
verify = ["provider:verify", "provider:deep"]
local_private = ["local:default"]

[roles]
observer_enabled = false
council_enabled = false
```

### Core 6 Harness Matrix and `K-INV-13` Quota Baseline

#### Core 6 Harness Projection Matrix

In `v0.2.0`, Claude Code projects `/loop` under `.claude/commands/srx/loop.md` (`/srx:loop`) so it does not shadow Claude Code's built-in `/loop`. `srx-agent` keeps `/loop` canonical. `crates/srx-flow/src/doors.rs` adds recursive orphan checks under `.claude/commands/srx/` in `v0.2.0`.

| Harness | Rendered Target (`v0.0.1`, `12` Doors = `72` Files) | Hook Guard (`doors.rs`) | Blind Audit Mode |
| :--- | :--- | :--- | :--- |
| **Antigravity** | `.agents/skills/<door>/SKILL.md` | `.agents/hooks.yaml` (`srx-flow hook-guard --runtime antigravity`) | Root flat fan-out (depth `1`) |
| **Claude Code** | `.claude/commands/<door>.md` (`v0.2.0` `/loop`: `srx/loop.md`) | `.claude/settings.json` (`PreToolUse`, `15 s`) | Root flat fan-out (depth `1`) |
| **Codex** | `.agents/skills/<door>/agents/openai.yaml` | `.codex/hooks.json` (`PreToolUse`, `15 s`) | `SingleSessionDegraded` if no subagents |
| **Gemini CLI** | `.gemini/commands/<door>.toml` | `.gemini/settings.json` (`BeforeTool`, `15 s`) | `SingleSessionDegraded` if no subagents |
| **OpenCode** | `.opencode/commands/<door>.md` | None generated (`ux_hygiene` prompt-only) | Host-dependent; `ux_hygiene` only |
| **Cursor** | `.cursor/commands/<door>.md` | `.cursor/hooks.json` (`preToolUse` and `beforeShellExecution`) | `SingleSessionDegraded` if no subagents |

#### `K-INV-13` Default Quota Baseline

| Parameter | `v0.1.0` Default | `v0.2.0` Default | Hard Ceiling (`BuiltIn`) | Enforcement Primitive |
| :--- | :--- | :--- | :--- | :--- |
| `/hyperplan` `scout_count` | `3` | `4` | `5` | `task_leases` and `audit_events.ext_jcs` |
| `/hyperplan` `debate_rounds` | `0` (two-stage default) | `0` default (`2` with `--council`) | `2` (`--council` only) | `srx-kernel` council FSM (`B2`) |
| `/hyperplan` `council_seats` | `0` | `0` default (`<= 2` `LocalPrivate`) | `3` (`--council` only) | `srx-kernel` council FSM |
| `/hyperplan` `egm_lenses` | `4` (`--full`: `8`, `<= 4` `LocalPrivate`) | `4` (`--full`: `8`, `<= 4` `LocalPrivate`) | `8` | `verify_receipts.ext_jcs` |
| `/hyperplan` `wall_timeout_s` | `300 s` (`30%` Stage 2 reserve) | `600 s` (`30%` Stage 2 reserve) | `900 s` | `BreakerLedger` |
| `/hyperplan` `usd_cap` | `` `$1.50` `` (`30%` Stage 2 reserve) | `` `$2.50` `` (`30%` Stage 2 reserve) | `` `$5.00` `` (`TaskUsdCap`) | `spend_reservations` and `breaker_events` |
| `/hyperplan` soft-land watermark | `70%` | `70%` | `85%` | Partial cited brief and `AvailabilityHold` |
| `/work` `max_parallel_workers` | N/A (`v0.2.0`) | `max(1, min(3, free_ram_gb / 4))` | `6` | `ResourceLeaseBroker` and `task_leases` |
| `/loop` `max_generations` / stalls | `10` (`/goal`) / `3` | `10` (`50` max) / `3` | `50` / `3` | `GoalLoopGuard` and `V01_GOAL_MAX_STALLS` |
| `/loop` `wall_timeout` / `usd_cap` | `45 min` / `` `$5.00` `` | `45 min` / `` `$5.00` `` | `45 min` / `` `$5.00` `` | `(campaign_id, task_id)` and `AttemptCap = 3` |
| `/map` inline / timeout | `<= 1,500 tok` / `60 s` | `<= 1,500 tok` / `60 s` | `1,500 tok` / `120 s` | `srx-index` (`0x0800..=0x08FF`) |

### `v0.2.0` Extension Contracts (Architectural Seams Only)

File-level plans for `v0.2.0` wait until `v0.1.0` ships and `--council` benchmarks complete. These interface seams keep `v0.1.0` forward-compatible:

* **`CapFlags::SWARM_V1` (bit `16`):** Gate `v0.2.0` `/work`, `/loop`, and `--council` RPC extensions behind `CapFlags::SWARM_V1`.
* **`verify_receipts.ext_jcs`:** Record `{ input_cas_digests, excluded_debate_digests, isolation_mode, council_rounds }` as canonical RFC 8785 `JCS`.
* **`/work` (`user_version = 2`):** Add `file_edit_intents` inside `srx-kernel.db` (`v0.2.0`). Require disjoint `[ext].owns` globs or explicit `depends_on` edges before lease dispatch.
* **`/loop` (merges `FF-023` `/goal`):** Advance `DagNode.generation` (`10..50`) and keep inner retries on `attempt` (`AttemptCap = 3`). Pass a `<= 1,500`-token Failure-Digest Handoff (`task_blake3`, `diff --stat`, `Oid`, exit code, stderr digest, thrash ring) and require deterministic `--verify`.
* **`ProviderRelay` push panes:** Stream DAG and council state through `OSC 7501` and `AdeSpanEvent` with lossy backpressure (`K-INV-16`). Do not poll SQLite.
* **`srx` CLI flags:** Reserve `--council`, `--verify`, `--epic`, `--budget`, `--max-rounds`, `--dry-run`, and `--json`.
* **Graduated doors:** Add `.agents/doors/{work,loop}.md` (`<= 3,500 B`) as thin shims over native `srx` commands; project Claude Code `/loop` to `.claude/commands/srx/loop.md`.

---

## Alternatives Considered

### Alternative A1: Full Five-Command Development Family and Expanded `v0.1.0` Scope

* **Pros:** Exposes all five lifecycle commands immediately across both planes.
* **Cons:** Creates `30` extra projected files (`54 -> 84`) and wraps unbuilt `/work` and `/loop` engines in prompts. It causes early Claude Code `/loop` collisions and widens the `30`-crate `v0.1.0` baseline.
* **Reason for Rejection:** Hybrid phased scope (`A3`) adds only three read-only doors now. It protects the `v0.1.0` freeze until `/work` and `/loop` ship in `v0.2.0`.

### Alternative A2: Minimal Single `/plan` Door and Zero New `v0.1.0` Commands

* **Pros:** Limits projected files (`9 -> 10` doors) and adds zero `v0.1.0` command surfaces.
* **Cons:** Delays Development Plane `/hyperplan`, `/brainstorm`, and `/map` and delays `v0.1.0` product `/hyperplan` and `/map`.
* **Reason for Rejection:** `A3` delivers read-only planning and map doors now without changes to frozen `v0.1.0` invariants.

### Alternative B1: Three-Stage Debate-to-Artifact Firewall by Default

* **Pros:** Surfaces cross-lens conflicts through bounded two-round cross-examination before cold audit runs.
* **Cons:** Adds `2` to `3` extra full-context LLM rounds per `/hyperplan` without benchmark proof, conflicts with `features/orchestration.md:39`, and shifts semantics between `v0.1.0` and `v0.2.0`.
* **Reason for Rejection:** `B2` keeps two-stage blind-only as the stable default and gates `--council` behind `v0.2.0` benchmarks.

### Alternative C2: Keep Separate `/goal --fresh` and `srx index codemap`

* **Pros:** Avoids a rename of `FF-023` `/goal`, avoids `runtime.rs` edits, and avoids Claude Code `/loop` name collisions.
* **Cons:** Breaks single-word command symmetry and splits convergence and map commands across inconsistent CLI shapes.
* **Reason for Rejection:** `C1` unifies `FF-023` `/goal` into `/loop` in `v0.2.0`, keeps `/map` on `srx-index`, and declares `hyperplan` as a Technical Name (`TN`).

### Alternative D2: Generic `UserGlobal` `[aliases]` Plus Rival-Mnemonic Migration Note

* **Pros:** Gives operators who migrate from external tools copy-paste alias examples.
* **Cons:** Places indirect references to external `SUL-1.0` rival abbreviations inside Sharbh documentation.
* **Reason for Rejection:** `D1` keeps `[aliases]` strictly generic to protect the clean-room IP boundary.

### Alternative E2: Thirteen-Persona One-to-One Role Design (`OmO` Parity)

* **Pros:** Matches `OmO` names one-to-one for users who migrate from `OmO`.
* **Cons:** Bloats prompts, overlaps routing (`Sisyphus`/`Atlas`/`Sisyphus-Junior` and `Prometheus`/`Metis`/`Momus`), breaks ASD-STE100 single-term rules, and turns compiled Rust subsystems into fragile prompts.
* **Reason for Rejection:** `E1` compresses the roster into six built-in functional roles plus two opt-ins paired with `UserGlobal` `ModelIntent` presets.

### Alternative F2: Operations Research Swarm Metaheuristics in `v0.2.0`

* **Pros:** Explores bounded stigmergy, RCPSP scheduling, Quorum Sensing, Tabu memory, and `UCB1` bandit routing inside `srx-kernel`.
* **Cons:** No current problem gap requires makespan solvers, pheromones, or bandits. Three primitives overlap `LoopThrashGuard`, `GoalLoopGuard`, `ResourceLeaseBroker`, and `sticky-cache`. Continuous metaheuristics (`PSO`, Firefly, Cuckoo) fail on discrete patches and blow spend caps.
* **Reason for Rejection:** Defer Operations Research swarm primitives to `## Future Improvements` until post-`v0.2.0` telemetry shows a concrete need.

---

## Non-Functional Requirements

* **Security and Privacy:** Lane-C fetches stay single-hop and credential-free through `srx-proxy` SSRF checks. `SecretMatcher` (`K-INV-12`) scrubs every brief, run artifact, and `PlanProposalBatch`. Untrusted `.srx/config.toml` cannot widen budgets, disable `Cedar`, or declare `[aliases]` or `[presets]` (`ConfigWeakenDenied`). `PUBLIC_DOCS` (`README.md`, `CONTRIBUTING.md`, `SUPPORT.md`, `design/sharbh.md`) omit internal `EGM` and `Goldfish` terms.
* **Performance, VRAM, and Memory:** `/map` runs with zero LLM tokens and returns `<= 1,500` inline tokens (`CAS` overflow). One-shot scouts and cold auditors use `CacheRetention::None` to protect warm `StickyCache` prefixes. Under `LocalPrivate`, opt-in `--council` serializes turns on one resident model (`<= 2` seats, `<= 4` `egm_lenses`) to prevent `16 GB` Apple Silicon VRAM pressure (`V-LLM-12`). Live panes subscribe to `ProviderRelay` push streams with lossy backpressure (`K-INV-16`). This keeps `srxd` idle RSS under the `50 MB` benchmark budget.
* **Observability:** Propagate `(trace_id, parent_span_id, campaign_id, run_id)` across all roles with `codec.rs` TLV tags `0x0010..=0x0013`. Emit redacted `AdeSpanEvent` fields (`command`, `phase`, `round_index`, `isolation_mode`, `airgap_degraded`). Keep errors in plain ASD-STE100 text with one next command.
* **Rollout, `AirgapLocal`, and Rollback:** Under `AirgapLocal`, `/map` succeeds offline, External Scouts skip without `SystemicFaultStreak` increase, and `/hyperplan` sets `compute_receipts.availability_hold = 1`. Development Plane rollback removes the three new doors and runs `cargo xtask flow agents render`. Product rollback uses `VACUUM INTO`, unchanged `srx-audit.db` hash chains, and startup `run_orphan_gc` / `reclaim_expired`.

---

## Risks, Limits, and Mitigations

| Risk or Limit | Impact | Mitigation |
| :--- | :--- | :--- |
| Prompt injection and taint escalation | Untrusted web text could alter `plan/**` tasks. | Lane-C `CAS` quarantine, zero-tool extractor, zero private context on External Scouts, `SecretMatcher`, and `DeclassificationReceipt`. |
| Unbounded multi-agent spend | Scouts or `--council` could exhaust `TaskUsdCap` before cold audit. | Atomic `spend_reservations`, `30%` budget and time reserve for Stage 2 Cold Audit, and `CampaignUsdCap` preflight warning. |
| Local `16 GB` VRAM pressure | Concurrent council seats cause swap or timeouts. | Serial turns on one resident model, `LocalPrivate` clamp (`<= 2` seats, `<= 4` `egm_lenses`), and `CacheRetention::None` for one-shots. |
| `AirgapLocal` offline operation | External scouts cannot reach the network. | Skip optional External Scouts without `SystemicFaultStreak` increase and record `AvailabilityHold` (`SingleFamilyLocal`). |
| Stale `/map` graph | Scouts may read outdated symbols. | Stamp `indexed_tree_oid` and `GraphCompleteness::Partial` on every `CodeGraphResponse`. |
| `SingleSessionDegraded` audit bias | Harnesses without isolated subagents share context. | Tag `isolation_mode: single_session_degraded` in YAML outputs and record `AvailabilityHold`. |
| Alias privilege escalation | User aliases could inject bypass flags. | Expand aliases before `Cedar`, forbid `--autonomy`, `--sandbox`, `--egress`, and `--tier3-override`, and obey `OrgMdm` locks. |
| `cas_pins` storage growth | Abandoned `/hyperplan` runs hold `CAS` blobs. | Unpin on batch settle or discard, and sweep stale `hyperplan_run` pins after `7 d` in `run_orphan_gc`. |
| SQLite lock or idle RSS growth | Full-table scans could exceed `150 ms` startup or `50 MB` RSS. | Zero unbounded `audit_events` scans on hot paths, typed `(CampaignId, TaskId)` keys, and `srxd` RSS benchmark gate. |

---

## Additional Resources

* [AGENTS.md](../AGENTS.md) — clean-room `Apache-2.0` license allowlist, ASD-STE100 Issue 9 standard, and Git workflow rules.
* [.agents/README.md](../.agents/README.md) — canonical agent instructions, doors, skills, and Core 6 projections.
* [orchestration.md](../features/orchestration.md) — Task DAG orchestration, single-active leases, and cold-context audit posture.
* [plan.md](../features/plan.md) — Git-native `plan/` format, `<!-- srx:plan:meta -->`, and `Cedar` Invariants `3c`, `3e`, `4`, `8`, and `9`.
* [freeze.md](../features/freeze.md) — reconciled `FF-001`–`FF-131` feature freeze ledger (including `FF-017` and `FF-023`).
* [agent.md](../specs/agent.md) — `srx-agent` prompt budget, `ModelIntent`, `RotationStrategy`, `GoalLoopGuard`, and `LoopThrashGuard`.
* [kernel.md](../specs/kernel.md) — frozen `46` `v0.1.0` (`54` cumulative) `srx-kernel.db` tables, `7`-table `srx-audit.db`, `spend_reservations`, and `K-INV-13`.
* [sandbox.md](../specs/sandbox.md) — `Cedar` invariants, Lane-C taint rules, `srx-proxy`, and `AirgapLocal` egress tiers.
* [proto.md](../specs/proto.md) — frozen `ProtoVersion {1, 0}`, `CapFlags`, and `codec.rs` TLV rules.
* [omo/README.md](../dossiers/omo/README.md) — `OmO` (`SUL-1.0`) clean-room `Supersede` dossier.
* [workflows.md](./workflows.md) — parallel Refinery workflow and `srx-flow` graduation map.
* [oh-my-opencode-slim](https://github.com/alvinunreal/oh-my-opencode-slim) — `MIT` reference for `6+2` role compression, `Observer`, `codemap.md`, `/interview`, and `/preset`.

---

## Future Improvements

* **Operations Research Swarm Intelligence (`F1`, opt-in in `srx-kernel`, telemetry-gated wiring):** Pure-Rust module `crates/srx-kernel/src/swarm.rs` implements six opt-in primitives behind `SwarmOrConfig { enabled: false }`. Primitives cover bounded MMAS stigmergy (`H = 50`, `rho = 0.2`, `[0.05, 1.0]`), RCPSP glob-lock scheduling (`PlanPriority`), and quorum sensing. They also cover Tabu memory (`worktree_tree_oid`, `diff_hunk_fingerprint`), `AirgapLocal`-filtered `UCB1` routing, and ABC budget allocation (`30%` reserve). Runtime wiring into `/work`, `/loop`, and `--council` remains deferred until post-`v0.2.0` telemetry shows a need.
* **Empirical `--council` evaluation harness:** Compare two-stage blind-only `/hyperplan` against opt-in `--council` on defect recall per dollar before any default change.
* **`OpenCode` pre-tool hook adapter:** Add native OpenCode hook generation in `crates/srx-flow/src/doors.rs` beyond prompt guidance.
* **Collaborative `/hyperplan` board (`v0.3.0`):** Layer multi-user sharded `loro` CRDT proposals over `plan/` after `v0.3.0` CRDT unification ships.

---

## Detailed Implementation Plan

Scope covers **Phase 1 (`v0.0.1`)** and **Phase 2 (`v0.1.0`)** only. `v0.2.0` interfaces stay in `## Technical Plan (Architecture)`.

### Target Files to Create or Modify

#### Phase 1 — `v0.0.1` Development Doors, Tooling, Hygiene, Dossiers, and Specification Reconciliations

##### 1. `.agents/doors/hyperplan.md` (Create)
* **Type and Scope:** Canonical door template (`<= 3,500 B`, `description` and `manual: true` frontmatter, ASD-STE100).
* **Proposed Changes:** Define the read-only two-stage `/hyperplan` workflow: Round 0 `/map` digest, Stage 1 parallel scouts in `.srx/runs/<run_id>/stage1/`, `decision-brief.md`, and `proposed-plan-ops.yaml`. Run Stage 2 blind cold audit without raw `stage1/` logs. Tag `isolation_mode: isolated_cold | single_session_degraded` plus `AvailabilityHold`. Require human confirmation before any `plan/` write.

##### 2. `.agents/doors/brainstorm.md` (Create)
* **Type and Scope:** Canonical door template (`<= 3,500 B`, `description` and `manual: true`).
* **Proposed Changes:** Define the read-only ideation workflow that narrows scope and hands off to `/hyperplan` or formal draft work without repository edits.

##### 3. `.agents/doors/map.md` (Create)
* **Type and Scope:** Canonical door template (`<= 3,500 B`, `description` and `manual: true`).
* **Proposed Changes:** Define the read-only codebase map door that writes `.srx/runs/<run_id>/map.yaml`. Forbid any create or edit action on `AGENTS.md` files.

##### 4. `.agents/doors/scout.md` (Modify)
* **Type and Scope:** Existing door template.
* **Proposed Changes:** Replace stale `research/catalog.json` on line `16` with `research/catalog.yaml`.

##### 5. `.agents/hooks.yaml` (Modify)
* **Type and Scope:** Canonical Antigravity `PreToolUse` hook config.
* **Proposed Changes:** Replace legacy `./scripts/flow.sh hook-guard --runtime antigravity` on line `6` with the pre-installed `srx-flow hook-guard --runtime antigravity` binary (avoiding `cargo xtask` Cargo lock contention).

##### 6. `.gitignore` (Modify)
* **Type and Scope:** Repository ignore rules.
* **Proposed Changes:** Add `.srx/runs/` so ephemeral redacted `/hyperplan` and `/map` outputs never enter Git.

##### 7. `crates/srx-flow/src/doors.rs` (Modify)
* **Type and Scope:** Pure-Rust (`std`-only) door renderer and unit tests.
* **Proposed Changes:** Render and check `12` doors (`72` files: `SKILL.md` with `disable-model-invocation: true` plus `agents/openai.yaml` under `.agents/skills/<door>/`, and `4` files across `.claude/commands/`, `.gemini/commands/`, `.opencode/commands/`, and `.cursor/commands/`).

##### 8. `crates/srx-docgen/src/scan.rs` and `crates/srx-docgen/src/render.rs` (Modify)
* **Type and Scope:** Pure-Rust (`std`-only) documentation sync generator.
* **Proposed Changes:** Add an `agent_doors_summary` block that scans `.agents/doors/*.md` sorted by stem and emits link-free backticked rows (`| \`/<stem>\` | <description> |`). No change is required in `crates/srx-docgen/src/check.rs`.

##### 9. `.srx/ste-glossary.toml` and `specs/README.md` (Modify)
* **Type and Scope:** Controlled vocabulary and configuration registry.
* **Proposed Changes:** Insert alphabetical Technical Names (`AgentMode`, `AvailabilityHold`, `hyperplan`, `PlanOp`) in `.srx/ste-glossary.toml` and `specs/README.md` §5. Register `~/.config/srx/config.toml` `[aliases]`, `[presets.<name>]`, and `[roles]` under `ConfigLayer::UserGlobal` in `specs/README.md` §6.

##### 10. `.agents/README.md` and `design/workflows.md` (Modify)
* **Type and Scope:** Canonical Development Plane documentation and graduation map.
* **Proposed Changes:** Replace the hardcoded 9-door table in `.agents/README.md` with `<!-- srx:sync:start:agent_doors_summary -->` (`12` doors). Update door count and graduation rows in `design/workflows.md`, and keep its separate 4-column table intact.

##### 11. `dossiers/oh-my-opencode-slim/README.md` (Create)
* **Type and Scope:** 12-section clean-room `Apache-2.0` `Supersede` dossier.
* **Proposed Changes:** Document `alvinunreal/oh-my-opencode-slim`: `6+2` role compression, dynamic `councillor-*` seats, `Observer`, `codemap.md`, `/interview`, `/preset`, `_modelArray` fallbacks, and Rust `oh-my-opencode-companion` monitor under `## How Sharbh Surpasses or Uses This`.

##### 12. `dossiers/omo/README.md`, `design/sharbh.md`, `design/roadmap.md`, `dossiers/README.md`, and Synced Docs (Modify)
* **Type and Scope:** Design dossiers, concept brief, roadmap, index, and generated outputs (`README.md`, `CONTRIBUTING.md`, `SUPPORT.md`, `design/landscape.md`).
* **Proposed Changes:** Expand `dossiers/omo/README.md` to all 13 `OmO` agents, fix `released_at` to `released_ns` at line `47`, and align license strings to `MIT`. Reconcile `design/sharbh.md:92` with `A3` and `B2`. Reconcile `design/roadmap.md:50, 73, 145-148, 195` with `0F` `srx-index` and `46`/`7` tables. Run `cargo xtask docs sync` for generated outputs.

##### 13. `features/orchestration.md`, `features/plan.md`, `features/freeze.md`, `features/matrix.md`, `features/README.md`, `features/ledger.yaml`, and `features/unified.md` (Modify)
* **Type and Scope:** Product capability specifications and freeze ledger.
* **Proposed Changes:** Fix `released_at` to `released_ns` in `features/orchestration.md:35`. Reconcile `FF-017` (`0F` `Partial` vs `v0.2.0` full graph) and `FF-023` (`/goal` merged into `/loop` in `v0.2.0`). Fix legacy `./scripts/track.sh` and `MIT OR Apache-2.0` in `features/matrix.md`. Append rows `FF-132` through `FF-136` in `features/freeze.md`:
  * `FF-132`: Development Plane `/hyperplan`, `/brainstorm`, and `/map` doors (`v0.0.1`).
  * `FF-133`: `PlanProposalBatch` (`0x0133`) and `Cedar` `inv-9b` read-only planning (`v0.1.0`).
  * `FF-134`: `6+2` functional role profiles and `SkillStub.manual_only` (`v0.1.0`).
  * `FF-135`: Multi-task `/work` DAG fan-out and unified persistent `/loop` (`v0.2.0`).
  * `FF-136`: Opt-in `--council` firewall, `Observer`, and `UserGlobal` presets and aliases (`v0.2.0`).

##### 14. `specs/proto.md` (Modify)
* **Type and Scope:** Normative wire-protocol specification.
* **Proposed Changes:** Record `PlanProposalBatch` (`0x0133`), `body_cas`, `codec.rs` TLV tags `0x0010..=0x0013`, `CapFlags::SWARM_V1` reserved for `v0.2.0`, and `#[non_exhaustive]` `NodeKind`.

##### 15. `specs/kernel.md` (Modify)
* **Type and Scope:** Normative kernel and database specification.
* **Proposed Changes:** Align `46` `v0.1.0` (`54` cumulative) tables, `released_ns`, `spend_reservations` revert rule, `DagNode.generation` vs `attempt`, `GoalLoopGuard` persistence, and `UserGlobal` config validation (`ConfigWeakenDenied`).

##### 16. `specs/agent.md` (Modify)
* **Type and Scope:** Normative agent specification.
* **Proposed Changes:** Record `SkillStub.manual_only` (`!manual_only` overflow count), `6+2` functional roles, `MapProvider` IPC seam, and unified `refs/sharbh/wiki/<branch-slug>` at lines `891` and `914`.

##### 17. `specs/sandbox.md` (Modify)
* **Type and Scope:** Normative policy and sandbox specification.
* **Proposed Changes:** Specify `inv-9b-plan-explore-write-tools` with `Long` `actionRisk`, `InjectSecret` guard, `McpScopePolicy::plan_readonly_allowlist`, and Lane-C `PinnedAllowRule`.

##### 18. `specs/surfaces.md` (Modify)
* **Type and Scope:** Normative client surface specification.
* **Proposed Changes:** Record `srx-proto` and `srx-kit` IPC slash dispatch, `PlanProposalBatch` diff review UX, and `v0.2.0` `ProviderRelay` push seam.

##### 19. `adr/0006-transport.md` and `adr/0007-sandbox.md` (Modify)
* **Type and Scope:** Architecture decision addenda (zero `ADR-0009`).
* **Proposed Changes:** Append brief notes on `PlanProposalBatch` (`0x0133`), IPC `/map` (`0x0800..=0x08FF`), and `inv-9b-plan-explore-write-tools`.

#### Phase 2 — `v0.1.0` Freeze-Safe Product Runtime (Zero 45th Crate, Zero `srx-audit.db` `ALTER TABLE`)

##### 20. `crates/srx-proto/src/plan.rs`, `crates/srx-proto/src/version.rs`, and `crates/srx-proto/src/codec.rs` (Modify)
* **Type and Scope:** Wire-protocol types (`no_std`-compatible).
* **Proposed Changes:** Define `PlanProposalEntry { expected_blake3, op }`, `body_cas: Option<ContentDigest>` inside `PlanOp::CreateTask`, and `PlanProposalBatch` under existing `rpc_kind::PLAN_PROPOSE` (`0x0133`) and `CapFlags::PLAN_V1`. Define apply and conflict responses with `DeclassificationReceipt`. Add `no_std` TLV tags `0x0010..=0x0013` inside `codec.rs`.

##### 21. `crates/srx-policy/policies/baseline.cedar` (Modify)
* **Type and Scope:** Fail-closed `Cedar` baseline and policy tests.
* **Proposed Changes:** Add `inv-9b-plan-explore-write-tools` with `Long` `context.actionRisk` (`0..=5`). Block `CallMcp`, `InvokeTool`, and `CallA2a` when `actionRisk > 0` unless in `McpScopePolicy::plan_readonly_allowlist`. Block `EgressHttp` and `InjectSecret` unless pinned LLM (`targetIsPinnedLlmProvider && actionRisk == 3`) or Lane-C `PinnedAllowRule { max_redirects: 0, credential_slot: "" }`. Touch `srx.cedarschema` and `engine.rs` only if a new boolean attribute is added.

##### 22. `crates/srx-store/src/audit_db.rs` and `crates/srx-store/src/kernel_db.rs` (Modify)
* **Type and Scope:** Frozen SQLite store implementations (`7` audit + `46` `v0.1.0` kernel tables).
* **Proposed Changes:** Expose `ext_jcs`, `verify_receipts`, and `compute_receipts` APIs on `AuditStore`. Expose `spend_reservations` (surviving revert), `cas_pins` (settle/discard unpin and `7 d` TTL), `rolling_clean_window`, `resource_grants`, and `claim_lease` (`nesting_depth`, `parent_dispatch_id`, `released_ns`) on `KernelStore`.

##### 23. `crates/srx-kernel/src/plan.rs`, `crates/srx-kernel/src/dag.rs`, `crates/srx-kernel/src/breaker.rs`, `crates/srx-kernel/src/audit.rs`, and `crates/srx-kernel/src/config.rs` (Modify)
* **Type and Scope:** Pure in-memory control plane (`K-INV-15`).
* **Proposed Changes:** Validate `PlanProposalBatch` with Tarjan SCC and static glob checks; re-validate on `select` or `edit` and recompute `bundle_blake3`. Mark `NodeKind` `#[non_exhaustive]`. Create synthetic `NodeKind::Plan` `dag_nodes` row for `/hyperplan` runs. Map retries to `attempt` (`AttemptCap = 3`) and iterations to `generation`. Add `#[serde(deny_unknown_fields)]` `UserGlobal` `[aliases]`, `[presets]`, and `[roles]` checks (`ConfigWeakenDenied`) and forbid privilege flags in aliases inside `config.rs`.

##### 24. `crates/srx-agent/src/prompt.rs`, `crates/srx-agent/src/types.rs`, and `crates/srx-agent/src/runtime.rs` (Modify)
* **Type and Scope:** Agent prompt assembler, role registry, and `v0.1.0` command runtime.
* **Proposed Changes:** Add `manual_only: bool` on `SkillStub` and filter `!manual_only` before `inline_skills` and `overflow_skill_count`. Register the `6+2` role descriptors (`Observer` and `Council` off). Implement `v0.1.0` `/hyperplan` (two-stage blind default, zero private context to External Scouts, `SecretMatcher`), `MapProvider` IPC to `0F` `srx-index`, durable `GoalLoopGuard` and `LoopThrashGuard` (`V01_GOAL_MAX_STALLS`), and `AirgapLocal` `AvailabilityHold`.

##### 25. `crates/srx-kit/src/plan.rs`, `crates/srx-kit/src/types.rs`, `crates/srx/src/main.rs`, `crates/srx-tui/src/app.rs`, `crates/srx-ui/src/shell.rs`, and `crates/srx-ui/src/lib.rs` (Modify)
* **Type and Scope:** Shared UI models, CLI, TUI, and Desktop dispatch (zero dependency on `srx-agent`).
* **Proposed Changes:** Add slash-command parse logic and IPC dispatch through `srx-proto` and `srx-kit`. Support `--dry-run`, `--json`, `--epic`, `--budget`, and `--max-rounds`. Build `PlanProposalBatch` diff review (`apply all`, `select` or `edit`, `discard`) that displays `tainted_sources`, expanded alias text, and `DeclassificationReceipt` confirm.

---

### Verification Plan

* **Compilation:** `cargo check --workspace`, `cargo check --no-default-features -p srx-proto`.
* **Static Analysis and Sync Checks:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo xtask flow agents check`, `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask research check`, `cargo xtask validate`.
* **Unit Tests:** `cargo test --workspace`, `cargo test --manifest-path crates/srx-flow/Cargo.toml`, `cargo test --manifest-path crates/srx-docgen/Cargo.toml`.
* **Integration and Negative Detectors (`Bucket D`, fail on planted fault and pass on clean fixture):**
  * **`FLW-SWM-01`** (`crates/srx-flow/src/doors.rs`, `crates/srx-docgen/src/render.rs`): `12`-door render (`72` files), `disable-model-invocation: true` in all `12` `SKILL.md` files, `<= 3,500 B`, `.agents/hooks.yaml` invokes `srx-flow hook-guard`, and synced `agent_doors_summary`. Planted fault: stale `9`-door block or missing `disable-model-invocation`.
  * **`V-SWM-01`** (`crates/srx-policy/src/engine.rs`): `inv-9` and `inv-9b` block disk, `plan/**`, write MCP/tool/A2A, and non-LLM `InjectSecret` in `Plan` and `Explore`, yet permit pinned LLM `actionRisk == 3`. Planted fault: unpinned write MCP tool with `actionRisk = 2`.
  * **`V-SWM-02`** (`crates/srx-agent/src/runtime.rs`): canary token in raw scout transcript yields zero hits in the Stage 2 cold audit prompt and `verify_receipts.ext_jcs` `input_cas_digests`. Planted fault: leaked raw `stage1/` transcript.
  * **`V-SWM-03`** (`crates/srx-store/src/kernel_db.rs`, `crates/srx-store/src/audit_db.rs`): spend reservations, `DagNode.generation`, `AttemptCap = 3`, and `GoalLoopGuard` persist across daemon restart and worktree revert; `table_count() == 7` and `trigger_count() == 14`. Planted fault: reservation erased after revert.
  * **`V-SWM-04`** (`crates/srx-agent/src/runtime.rs`, `crates/srx-index/src/store.rs`): under `AirgapLocal`, `/map` returns `CodeGraphResponse` offline (`GraphCompleteness::Partial`) and `/hyperplan` sets `availability_hold = 1` without `SystemicFaultStreak` increase. Planted fault: offline skip increases `SystemicFaultStreak`.
  * **`V-SWM-05`** (`crates/srx-kernel/src/plan.rs`, `crates/srx-kernel/src/dag.rs`): `PlanProposalBatch` rejects cyclic DAGs, enforces `released_ns` single-active leases, rejects glob overlap, and runs checks again after `select` or `edit`. Planted fault: 2-node cycle or stale `bundle_blake3`.
  * **`V-SWM-06`** (`crates/srx-kernel/src/config.rs`, `crates/srx-policy/src/engine.rs`): `SecretMatcher` (`K-INV-12`) scrubs Lane-C output, requires `DeclassificationReceipt`, and blocks private context on External Scouts. `ConfigLoader` rejects repo-scoped `[aliases]` or `[presets]` (`ConfigWeakenDenied`) and privilege flags in aliases. Planted fault: `.srx/config.toml` `[aliases]` or `--sandbox` alias flag.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Swarm Design |
| :--- | :--- | :--- | :--- |
| [`2308.00352v7`](https://arxiv.org/abs/2308.00352v7) | `baseline` | [orchestration](../research/orchestration.md) | MetaGPT supplies the baseline for SOP-guided multi-agent task coordination. |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657v3) | `threat` | [orchestration](../research/orchestration.md) | Multi-agent failure taxonomy motivates single-active-lease DAGs and `Refinery` gates. |
| [`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) | `validate` | [orchestration](../research/orchestration.md) | WorkflowArena validates executable workflow checks across coordinated task graphs. |
| [`2611.19140v1`](https://arxiv.org/abs/2611.19140v1) | `validate` | [orchestration](../research/orchestration.md) | Coordination-overhead analysis bounds parallel worker fan-out inside swarms. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Capability isolation separates untrusted worker inputs from control-plane authority. |

---

<!-- Provenance: Resolved via /egm-resolve after 10-reviewer /egm-review audit. -->

*Drafted and resolved with EGM*
