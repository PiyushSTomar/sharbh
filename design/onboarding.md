# Trika Open-Source Developer Onboarding (`sharbh`, `prangri`, `shulni`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-26
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **References:** [Master Architecture](./architecture.md) | [Tier-2 Flagship Arcade](./flagship.md) | [Arcade Design](./arcade.md) | [Web Platform Design](./portal.md) | [Roadmap](./roadmap.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This design defines Phase 1A open-source developer onboarding across the three Trika repositories: **Sharbh** (`sharbh`), **Prangri** ([SharbhDev/prangri](https://github.com/SharbhDev/prangri)), and **Shulni** ([SharbhDev/shulni](https://github.com/SharbhDev/shulni)). It covers `learn/` handbooks, root `README.md` entrypoints, `CONTRIBUTING.md`, `.agents/doors/` front-doors, zero-dependency `cargo xtask` hooks, and static websites (`srx-site`, `pn-site`, `sn-site`).

Each repository serves three audiences on the first screen through three separate entry paths:

1. **Tool adopters:** Run one local offline smoke command in under 5 minutes.
2. **External open-source contributors:** Clone, test, and open a DCO pull request from a standard GitHub fork.
3. **AI-assisted developers:** Start work through contributor-safe `.agents/doors/` templates across the Core 6 agent runtimes.

Phase 1B (local kata runner and `/onboard` door) and Phase 2 (`Tier-2 Flagship` conversion links) defer to `## Future Improvements` until Checkpoint `0A` crates and [design/flagship.md](./flagship.md) stabilize.

### Key Terms

| Term | Plain-English Definition |
| :--- | :--- |
| **Trika** | The three standalone repositories: `sharbh` (pure-Rust agent environment), `prangri` (GUI toolkit), and `shulni` (systems language). |
| **DCO (`Signed-off-by:`)** | Developer Certificate of Origin commit trailer that confirms `Apache-2.0` contribution rights with zero CLA. |
| **Front-Door** | A canonical command prompt under `.agents/doors/*.md` (such as `/start` or `/land`) rendered across six agent runtimes. |
| **`manual: true`** | Frontmatter flag in `.agents/doors/*.md` that prevents an agent from auto-invoking a command without user intent. |
| **ASD-STE100** | Simplified Technical English Issue 9 style standard enforced on authored Markdown docs and front-doors. |
| **Cedar** | Fail-closed policy engine (`cedar-policy`) that checks Sharbh agent actions against explicit allow and forbid rules. |
| **CAS** | Content-Addressable Storage that stores immutable file and agent snapshots by cryptographic hash. |
| **Ghost Snapshot** | Internal Git snapshot commit created by `srx-flow` (`write_ghost_snapshot`) to preserve temporary worktree state. |
| **Route-Scoped CSP Airlock** | Static-site isolation where hub routes and `gh-pages` emit `0 B` JS and `0 B` WASM under `script-src 'none'`, while game routes load SRI-pinned WASM only on `--verify-target website`. |
| **Stage-8 Arcade** | Existing 18 corridor triage games in `crates/{srx,pn,sn}-arcade` (`<= 2,500` SLOC, `<= 5 KiB` GLSL, frozen in maintenance mode). |
| **Tier-2 Flagship** | Excluded clean-room WebGL2 PBR multi-genre crates specified in [design/flagship.md](./flagship.md) (deferred from Phase 1A). |
| **Active Pointer** | An HTTPS link in `sharbh` that points to canonical artifacts owned by `SharbhDev/prangri` or `SharbhDev/shulni`. |
| **`REUSE.toml`** | Repository license metadata manifest that maps file globs to SPDX license identifiers. |

---

## The Problem

External developers who clone `sharbh`, `prangri`, or `shulni` today hit five concrete failures before their first commit:

1. **Maintainer identity and path lock-in:** Front-doors (`.agents/doors/{start,land}.md`), intern guides (`prangri/learn/intern.md`, `shulni/learn/intern.md`), `CONTRIBUTING.md`, and `crates/srx-flow/src/worktree.rs` hardcode `sarvex.jatasra@gmail.com`, `~/Knowledge/worktrees/`, or mandatory SSH signing. External fork contributors fail on their first commit.
2. **Broken standalone Prangri hooks:** `prangri/crates/pn-xtask/src/agents.rs` delegates `agents render` and `agents check` to `flow.rs`, which requires an external `srx-flow` binary. Standalone `prangri` clones fail `cargo xtask hook pre-commit`.
3. **Drifted and asymmetric documentation:** `sharbh/learn/` lacks `README.md` and `quickstart.md`. `shulni/learn/` lacks `quickstart.md`. `sharbh/CONTRIBUTING.md` lacks an ASD-STE100 header. `sharbh/learn/intern.md` cites `MIT` instead of `Apache-2.0`, stale ADR and crate counts, and inaccurate `0 B` JS claims across all three sites. Root `README.md` files omit local `learn/` entrypoints.
4. **Audience collision and jargon wall:** First-screen pages pile up undefined internal terms and force tool adopters, bug-fix contributors, and AI users through one serial governance checklist.
5. **Unscoped pre-commit overhead:** `crates/srx-xtask/src/hook.rs` runs global doc sync, strict research audits, and journey checks on every commit regardless of staged paths.

This design fixes all five failures in Phase 1A across all three standalone repositories.

---

## Goals

* **Fork-ready contributor flow:** External contributors pass `/start`, pre-commit hooks, and CI on standard GitHub fork branches with any non-empty Git identity and a DCO `Signed-off-by:` trailer.
* **Path-scoped local hooks:** Local `pre-commit` hooks select checks by staged file paths instead of author identity. Server-side CI and branch protection enforce full repository checks and maintainer SSH signatures on `main` and release tags.
* **Standalone repository autonomy:** `sharbh`, `prangri`, and `shulni` each pass `docs check`, `agents check`, `hook pre-commit`, and `site check` offline on a standalone clone with zero cross-submodule binaries. `pn-xtask` and `sn-xtask` share one byte-identical zero-dependency agent renderer verified by SHA-256 parity.
* **Symmetric `learn/`, `README.md`, and `CONTRIBUTING.md`:** All three repositories ship identical `learn/` sets (`README.md`, `quickstart.md`, `intern.md`, `developer.md`, `architect.md`, `manager.md`) with ASD-STE100 headers, plain-English glosses, zero license drift, and HTTPS Active Pointers. Each root `README.md` links `./learn/README.md`, `./learn/quickstart.md`, `./CONTRIBUTING.md`, `/start`, and the live `/learn/` portal.
* **Three-door static websites:** `srx-site` (`sharbh.dev`), `pn-site` (`prangri.dev`), and `sn-site` (`shulni.dev`) render the three-door `/learn/` hub and `/learn/quickstart/`, cross-link sibling portals, and emit `0 B` JS and `0 B` WASM on hubs and `gh-pages` with `site.css <= 32 KiB` gzip.
* **Automated fork verification:** CI in all three repositories runs an `external-fork-smoke` job with a non-maintainer Git identity, standard branch, DCO commit without SSH signing, and (for `prangri`) unset `SRX_FLOW_BIN` plus isolated empty `HOME`.

---

## Non-Goals

* Do not build `cargo xtask learn`, `learn/katas.yaml`, `/learn/katas/`, or `/onboard` in Phase 1A. Defer them to a post-Checkpoint `0A` RFC.
* Do not couple Phase 1A onboarding to unbuilt `pn-flagship` or `sn-flagship` crates or Draft `WorldPack` traits in [design/flagship.md](./flagship.md).
* Do not modify Stage-8 Arcade crates (`srx-arcade`, `pn-arcade`, `sn-arcade`) or raise their CI ceilings.
* Do not add external Cargo dependencies to `srx-xtask`, `pn-xtask`, or `sn-xtask`.
* Do not weaken server-side maintainer SSH signature checks on `main` or release tags.
* Do not weaken `0 B` JS or `0 B` WASM enforcement on hub pages or `gh-pages`.

---

## Open Questions

None. All design questions for Phase 1A are closed:

1. **Hook validation gating:** Gate local `pre-commit` checks by staged file paths instead of a client-side `ExecutionMode` or `SRX_MAINTAINER=1` toggle. Keep founder SSH-key checks tied to `.srx/allowed_signers` (`is_using_founder_signing_key`).
2. **`pn-xtask` and `sn-xtask` agent renderer parity:** Mirror one byte-identical `agents_core.rs` module across `pn-xtask` and `sn-xtask` with a SHA-256 parity check and thin repo-config shims.
3. **Prangri website URL compatibility:** Add `/learn/` on `prangri.dev`, keep `/docs/learn/` intact, and emit `<link rel="canonical">` on legacy `/docs/learn/` pages.

---

## Critical User Journeys (CUJs)

### CUJ 1: External Developer Runs a 5-Minute Smoke Check

* **Given:** A developer clones `sharbh`, `prangri`, or `shulni` standalone with stable Rust `1.92.0+` and zero maintainer setup or sibling submodules.
* **When:** The developer opens `README.md`, follows `learn/quickstart.md`, and runs the verbatim smoke command:
  * `sharbh`: `cargo run -p srx -- demo --json`
  * `prangri`: `cargo run --bin srx-gui -- gates --json`
  * `shulni`: `cargo run -p srx-sn -- check crates/srx-sn/probes/blood/main.sn`
* **Then:** The command exits `0` in under 5 minutes without Git worktrees, DCO setup, SSH keys, or `$SN_BIN`.

### CUJ 2: External Fork Contributor Opens a Verified DCO Pull Request

* **Given:** An external contributor forks `sharbh`, `prangri`, or `shulni`, checks out a feature branch, configures their own Git `user.name` and `user.email`, has no SSH signing key, and has no `srx-flow` binary installed.
* **When:** The contributor runs `cargo xtask install-hooks`, edits a documentation file, and commits with `git commit -s`.
* **Then:** `pre-commit` runs only checks relevant to staged paths and passes. `commit-msg` rejects commits without `Signed-off-by:` and accepts `git commit -s` without requiring `sarvex.jatasra@gmail.com` or SSH signing.

### CUJ 3: AI-Assisted Developer Starts a Task With `/start`

* **Given:** A contributor opens `sharbh`, `prangri`, or `shulni` in Claude Code, Codex, Cursor, Gemini CLI, OpenCode, or Antigravity.
* **When:** The contributor runs `/start <slug>`.
* **Then:** `/start` checks only a non-empty Git identity and uses a portable branch or worktree path (`$SRX_WORKTREE_ROOT` or `<repo-parent>/worktrees`), never failing on `sarvex.jatasra@gmail.com` or `~/Knowledge/worktrees/`.

### CUJ 4: Web Visitor Uses the Three-Door `/learn/` Hub

* **Given:** A developer visits `https://sharbh.dev/learn/`, `https://prangri.dev/learn/`, or `https://shulni.dev/learn/`.
* **When:** The visitor chooses one of the three entry doors (`Run it in 5 minutes`, `Submit your first PR`, `Work with an AI agent`) or visits legacy `https://prangri.dev/docs/learn/`.
* **Then:** The hub loads with `0 B` JS, `0 B` WASM, and `site.css <= 32 KiB` gzip. Legacy `/docs/learn/` routes resolve with `<link rel="canonical">` to `/learn/`. `gh-pages` mirrors emit `0 B` JS and `0 B` WASM on every route.

---

## Technical Plan (Architecture)

Each Trika repository (`sharbh`, Active Pointer [SharbhDev/prangri](https://github.com/SharbhDev/prangri), and Active Pointer [SharbhDev/shulni](https://github.com/SharbhDev/shulni)) stays standalone-cloneable. Shared contracts hold through identical file layouts, path-scoped hooks, and one byte-identical zero-dependency `agents_core.rs` module checked by SHA-256 parity.

### 1. Component Topology and Data Flow

```mermaid
flowchart LR
    Readme["Root README.md"] --> LearnHub["learn/README.md (3-Door Table)"]
    LearnHub --> Quick["learn/quickstart.md (5-Min Smoke)"]
    LearnHub --> Contrib["CONTRIBUTING.md (DCO + Fork Rules)"]
    LearnHub --> Doors[".agents/doors/ (/start, /land)"]
    Doors --> CoreRender["srx-flow doors.rs / agents_core.rs"]
    CoreRender --> Core6["Core 6 Agent Runtimes"]
    LearnHub --> Site["srx-site / pn-site / sn-site"]
    Site --> WebHub["/learn/ + /learn/quickstart/ (0 B JS)"]
    Site --> Airlock["/learn/play/slug/ (CSP Airlock, website only)"]
```

### 2. Contributor-First Identity and Path-Scoped Hooks

`crates/srx-flow/src/guard.rs` (`check_commit_env_with`) already enforces `REQUIRED_SHARBH_EMAIL` (`sarvex.jatasra@gmail.com`) only when `is_using_founder_signing_key` matches the SSH key payload in `.srx/allowed_signers`. Non-founder identities already pass without SSH signing. Phase 1A keeps that key-based check intact and removes client-side email matching from all docs and doors.

* **Path-scoped `pre-commit`:** Instead of branching by author email, `srx-xtask/src/hook.rs`, `pn-xtask/src/hook.rs`, and `sn-xtask/src/hook.rs` inspect `git diff --cached --name-only` and run each check only when matching paths are staged:
  * Always: `check-commit` (non-empty `user.email`, no override env vars, founder key check when active).
  * Staged `.agents/` or projected agent directories: `agents check`.
  * Staged Markdown docs or `VERSION`: `docs sync` (when not in `SRX_WORKER=1`) and `docs check`.
  * Staged `research/`, `design/`, `specs/`, `adr/`, `principles/`, or `features/` (`sharbh` only): `srx-research check --strict`, `audit-citations`, and `audit-coverage --strict`.
  * Staged `plan/`: `backlog::check_repo` / `plan::check`.
  * Staged `journeys/` (`sharbh` only): `journeys::check_static`.
  * Staged files (`prangri` only): `check_reuse_coverage`.
* **Commit message DCO:** `commit-msg` enforces `Signed-off-by:` unconditionally on every commit in all three repositories.
* **Server-side enforcement:** Full repository validation runs in CI (`ci.yml`, `docs.yml`) on every pull request. Branch protection enforces maintainer SSH signatures on `main` and release tags.
* **Portable `worktree.rs`:** In `crates/srx-flow/src/worktree.rs`, update `write_ghost_snapshot` to read repository `user.name` and `user.email` with fallback `"Sharbh Snapshot" <srx-snapshot@localhost>`. Remove the `~/Knowledge` branch from `resolve_worktree_root` (`$SRX_WORKTREE_ROOT`, else `<repo-parent>/worktrees`) and update the `validate_worktree_root` error message.

### 3. Byte-Identical `agents_core.rs` Across `pn-xtask` and `sn-xtask`

Resolves Open Question 2:

* Extract the zero-dependency Core-6 projection logic from `shulni/crates/sn-xtask/src/agents.rs` into a shared pure-Rust module `agents_core.rs` parameterized by a small repo struct (`rule_name`, `cursor_desc`, `repo_label`).
* Upgrade `agents_core.rs` to match `srx-flow/src/doors.rs`: `manual: true` passthrough, generated-file header markers, `MAX_DOOR_BYTES = 3_500`, ASD-STE100 contraction and filler-verb checks, and projection of `AGENTS.md`, `GEMINI.md`, `.claude/{rules,commands,skills}`, `.cursor/{rules,commands}`, `.opencode/commands`, `.gemini/commands`, and `.agents/skills`.
* Mirror `agents_core.rs` byte-identically into `prangri/crates/pn-xtask/src/agents_core.rs` and `shulni/crates/sn-xtask/src/agents_core.rs`. Replace `prangri/crates/pn-xtask/src/agents.rs` with a 15-line shim calling `agents_core`.
* Enforce SHA-256 parity of `agents_core.rs` in CI via an embedded expected digest test (matching the `src/core/` parity pattern in [design/flagship.md](./flagship.md)). Keep `pn-xtask/src/flow.rs` strictly for explicit optional `cargo xtask flow` commands.

### 4. Symmetric `learn/`, `README.md`, `CONTRIBUTING.md`, and Front-Doors

* **Canonical `learn/` tree in all three repositories:** `README.md`, `quickstart.md`, `intern.md`, `developer.md`, `architect.md`, and `manager.md`.
  * `learn/README.md`: First-screen three-door entry table (`Run it in 5 minutes`, `Submit your first PR`, `Work with an AI agent`), plain-English glosses, role handbook table, and HTTPS Active Pointers to the two sibling repositories.
  * `learn/quickstart.md`: One standalone offline smoke command (see CUJ 1) with zero worktree, DCO, SSH, or `$SN_BIN` prerequisites.
  * `learn/{intern,developer,architect,manager}.md`: Fix `MIT` -> `Apache-2.0`, stale counts (synced via existing `srx-docgen` markers), and site JS/WASM wording in `sharbh`. Audit all four role guides in `prangri` and `shulni` to remove `~/Knowledge/worktrees/`, mandatory SSH signing, and duplicated `CONTRIBUTING.md` checklists.
* **`CONTRIBUTING.md` and root `README.md`:** Add an ASD-STE100 header to `sharbh/CONTRIBUTING.md`. Document fork DCO rules versus maintainer SSH rules in all three `CONTRIBUTING.md` files. Add a **Start Here (5 Minutes)** section to `sharbh/README.md`, `prangri/README.md`, and `shulni/README.md`.
* **Contributor-first `.agents/doors/{start,land}.md`:** Update `/start` and `/land` in all three repositories (adding `manual: true` in `prangri` and `shulni`) so external contributors need only a valid Git identity, portable branch or worktree, and `Signed-off-by:`.

### 5. Static Websites (`srx-site`, `pn-site`, `sn-site`)

* **CSP boundary clarity:** Hub routes (`/learn/`, `/learn/quickstart/`, `/learn/play/`) and all `gh-pages` routes emit `0 B` JS and `0 B` WASM under `script-src 'none'`. Individual game routes (`/learn/play/<slug>/` on `sharbh.dev`, `/learn/<slug>/` on `shulni.dev`, `/play/<slug>/` on `prangri.dev`) run behind route-scoped CSP airlocks on `--verify-target website` only (per [design/portal.md](./portal.md)).
* **`srx-site` (`sharbh.dev`):** Ingest `learn/README.md` and `learn/quickstart.md`, emit `/learn/quickstart/`, render the three-door entry table at the top of `/learn/`, and link `https://prangri.dev/learn/` and `https://shulni.dev/learn/`.
* **`pn-site` (`prangri.dev`):** Add `/learn/` and `/learn/quickstart/` hubs with Trika cross-links. Keep `/docs/learn/` and `/docs/learn/<slug>/` intact and emit `<link rel="canonical" href="https://prangri.dev/learn/...">` on legacy `/docs/learn/` pages (resolves Open Question 3).
* **`sn-site` (`shulni.dev`):** Ingest `learn/quickstart.md`, emit `/learn/quickstart/`, add the three-door entry table at the top of `/learn/` beside existing `drills/*.yaml` and `/learn/studio/`, and link `https://sharbh.dev/learn/` and `https://prangri.dev/learn/`.

---

## Alternatives Considered

### Alternative A: Gate Local Hooks by Client-Side `ExecutionMode` (`SRX_MAINTAINER=1` or Email Match)

* **Pros:** Allows one switch to skip heavy local checks for external contributors.
* **Cons:** `.srx/allowed_signers` stores SSH public keys, not email addresses. Unverified `user.email` matching is spoofable and silently drops maintainers with config typos into reduced checks.
* **Reason for Rejection:** Decision: Rejected. Scoping local `pre-commit` checks by staged file paths eliminates unnecessary checks for contributors without an honor-system identity toggle.

### Alternative B: Maintain Independent `agents.rs` Renderers Verified Only by Manual Test Vectors

* **Pros:** Avoids cross-repo SHA-256 sync commits when editing `pn-xtask` or `sn-xtask`.
* **Cons:** Three separate renderers (`srx-flow/src/doors.rs`, `pn-xtask/src/agents.rs`, `sn-xtask/src/agents.rs`) drift silently when Core-6 door syntax or validation rules change.
* **Reason for Rejection:** Decision: Rejected. Mirroring one byte-identical `agents_core.rs` module between `pn-xtask` and `sn-xtask` with a SHA-256 check catches drift automatically.

### Alternative C: Ship Phase 1B (`cargo xtask learn`) and Phase 2 (`*-flagship`) Inside Phase 1A

* **Pros:** Combines docs, local katas, `/onboard`, and flagship game links in one specification.
* **Cons:** `srx-proto` and `srx-policy` start at Checkpoint `0A` ([design/roadmap.md](./roadmap.md)), synthetic `[workspace]` injection fails on workspace-inherited crates, and `design/flagship.md` remains `Draft` with unbuilt `pn-flagship`/`sn-flagship` crates.
* **Reason for Rejection:** Decision: Deferred. Shipping Phase 1A alone unblocks external contributors immediately while Phase 1B and Phase 2 wait on their upstream prerequisites.

### Alternative D: Require SSH Signing and `~/Knowledge/worktrees/` for External Contributors

* **Pros:** Enforces one uniform local Git setup for all contributors.
* **Cons:** External developers on standard GitHub forks without SSH signing keys fail before their first commit.
* **Reason for Rejection:** Decision: Rejected. External pull requests require only a valid Git identity and DCO `Signed-off-by:`; SSH signing stays enforced for maintainer commits and server-side release gates.

---

## Risks and Mitigations

Scope note: `AGENTS.md` Section 3 reserves the six strategic frameworks (`SWOT`, `STRIDE`, `TCO`, `JTBD`, `FMEA`, `GTM`) for tool dossiers and strategic documents. This operational onboarding specification uses the focused risk table below.

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Path-scoped `pre-commit` skips a cross-file check locally | Invalid cross-document link reaches a pull request | CI (`docs.yml`, `ci.yml`) runs full global `docs check`, `agents check`, and `site check` on every PR. |
| `agents_core.rs` drifts between `prangri` and `shulni` | Divergent Core-6 door projections across standalone repos | CI runs an inline SHA-256 digest test on `agents_core.rs` and verifies rendered output against `agents check`. |
| New `/learn/` hub on `prangri.dev` breaks bookmarks or SEO | 404 links or duplicate search indexing | Keep `/docs/learn/` routes live and emit `<link rel="canonical">` to `/learn/`. |
| Maintainer laptop drops SSH signing silently | Unsigned commit pushed toward `main` | Keep `is_using_founder_signing_key` in `guard.rs` and enforce SSH signatures via server-side branch protection. |

---

## Non-Functional Requirements

* **Security and Privacy:** Hub pages (`/learn/`, `/learn/quickstart/`, `/learn/play/`) and all `gh-pages` routes emit `0 B` JS and `0 B` WASM under `script-src 'none'`, with zero cookies and zero third-party telemetry.
* **Performance and Budgets:** Cold-clone quickstart smoke commands finish in `< 5 min`. Static `site.css` stays `<= 32 KiB` gzip across `sharbh.dev`, `prangri.dev`, and `shulni.dev`.
* **Backward Compatibility and Rollback:** Existing `learn/*.md` paths and `prangri.dev/docs/learn/` URLs remain valid. Each repository lands Phase 1A in independent atomic commits.
* **Standards and Accessibility:** All authored Markdown docs and `.agents/doors/*.md` files (`<= 3,500 B`) pass ASD-STE100 Issue 9, `docs check`, and `agents check`. Website cards pair status labels with non-color icons and meet contrast floors (`4.5:1` text, `7:1` focus rings).

---

## Additional Resources

* [Tier-2 Flagship Arcade Design](./flagship.md)
* [Web Platform Design](./portal.md)
* [Master Architecture](./architecture.md)
* [Release Roadmap](./roadmap.md)
* [Workspace Rules](../AGENTS.md)
* [Prangri Repository](https://github.com/SharbhDev/prangri) and [Shulni Repository](https://github.com/SharbhDev/shulni)

---

## Future Improvements

* **Phase 1B (Follow-Up RFC After Checkpoint `0A`):** Add a read-only `/onboard` door, a zero-dependency `cargo xtask learn` runner using a workspace overlay or standalone non-workspace crates (with exact test-failure signature assertions and honest Git-cleanliness scratch framing rather than false OS-sandbox claims), and a static `0 B` JS `/learn/katas/` web catalog.
* **Phase 2 (Follow-Up After `design/flagship.md` Approval):** Wire `Under the Hood` quickstart and kata links on airlocked `Tier-2 Flagship` routes (`sharbh.dev/learn/play/`, `shulni.dev/learn/`, `prangri.dev/play/`) via static metadata in `*-site` without coupling `srx-site` across the excluded-crate boundary.

---

## Detailed Implementation Plan

Each Trika repository (`sharbh`, standalone submodule `prangri/` at [SharbhDev/prangri](https://github.com/SharbhDev/prangri), and standalone submodule `shulni/` at [SharbhDev/shulni](https://github.com/SharbhDev/shulni)) lands its own atomic Phase 1A pull requests.

### Target Files to Create or Modify

#### A1. Sharbh (`sharbh`)

1. **`crates/srx-flow/src/worktree.rs` (Modify)**
   * **Type / Scope:** Rust library (`srx-flow`).
   * **Proposed Changes:** Update `write_ghost_snapshot` to read repository `user.name` and `user.email` with fallback `"Sharbh Snapshot" <srx-snapshot@localhost>`. Remove the `~/Knowledge` branch from `resolve_worktree_root` and update the `validate_worktree_root` error string.
2. **`crates/srx-xtask/src/hook.rs` (Modify)**
   * **Type / Scope:** Zero-dependency automation (`srx-xtask`).
   * **Proposed Changes:** Keep `srx-flow check-commit` and `commit-msg` DCO checks unconditional. Gate `srx-flow agents check`, `srx-docgen sync`/`check`, `srx-research` (`check --strict`, `audit-citations`, `audit-coverage --strict`), `backlog::check_repo`, and `journeys::check_static` by staged file paths (`git diff --cached --name-only`). Add unit tests for path-scoped commits.
3. **`.agents/doors/start.md` and `.agents/doors/land.md` (Modify) + rendered Core-6 outputs**
   * **Type / Scope:** Canonical front-doors.
   * **Proposed Changes:** Remove `user.email == sarvex.jatasra@gmail.com`, `~/Knowledge/worktrees/`, and mandatory SSH signing requirements for external contributors. Run `cargo xtask flow agents render` to update `AGENTS.md`, `GEMINI.md`, `.claude/`, `.codex/hooks.json`, `.cursor/`, `.gemini/`, `.opencode/`, and `.agents/skills/`.
4. **`learn/README.md` and `learn/quickstart.md` (Create)**
   * **Type / Scope:** ASD-STE100 onboarding documentation.
   * **Proposed Changes:** Create `learn/README.md` with the three-door entry table, plain-English glosses, role index, and HTTPS Active Pointers to `SharbhDev/prangri` and `SharbhDev/shulni`. Create `learn/quickstart.md` with `cargo run -p srx -- demo --json` (alias for `srx verify drill`) and zero worktree or DCO prerequisites.
5. **`learn/intern.md`, `learn/developer.md`, `learn/architect.md`, `learn/manager.md` (Modify)**
   * **Type / Scope:** ASD-STE100 role handbooks.
   * **Proposed Changes:** Replace `MIT` with `Apache-2.0`. Sync ADR and crate counts with existing `srx-docgen` markers. Clarify static hubs versus CSP-airlocked game routes. Remove hardcoded `~/Knowledge/worktrees/` paths and link `../CONTRIBUTING.md`.
6. **`CONTRIBUTING.md` and `README.md` (Modify)**
   * **Type / Scope:** Root repository entrypoints.
   * **Proposed Changes:** Add an ASD-STE100 metadata header and fork-DCO rules to `CONTRIBUTING.md`. Add a **Start Here (5 Minutes)** section to `README.md` that links `./learn/README.md`, `./learn/quickstart.md`, `./CONTRIBUTING.md`, `/start`, and `https://sharbh.dev/learn/`.
7. **`crates/srx-site/src/ingest.rs`, `crates/srx-site/src/learn.rs`, `crates/srx-site/src/routes.rs`, `crates/srx-site/src/verify.rs` (Modify)**
   * **Type / Scope:** Static portal generator (`sharbh.dev`).
   * **Proposed Changes:** Ingest `learn/README.md` and `learn/quickstart.md`. Emit `/learn/quickstart/`. Render the three-door entry table at the top of `/learn/` with links to `https://prangri.dev/learn/` and `https://shulni.dev/learn/`. Assert `0 B` JS and `0 B` WASM on hubs and `gh-pages`, plus `site.css <= 32 KiB` gzip.
8. **`.github/workflows/ci.yml` (Modify)**
   * **Type / Scope:** CI verification.
   * **Proposed Changes:** Add an `external-fork-smoke` job. Verify a non-maintainer Git identity, standard branch, `cargo xtask install-hooks`, DCO rejection without `-s`, and `git commit -s` without SSH signing.

#### A2. Prangri (`prangri/` — [SharbhDev/prangri](https://github.com/SharbhDev/prangri))

9. **`prangri/crates/pn-xtask/src/agents_core.rs` (Create) and `prangri/crates/pn-xtask/src/agents.rs` (Modify)**
   * **Type / Scope:** Zero-dependency automation (`pn-xtask`).
   * **Proposed Changes:** Add byte-identical `agents_core.rs` synced with `shulni/crates/sn-xtask/src/agents_core.rs` (`manual: true`, generated headers, `MAX_DOOR_BYTES = 3_500`, ASD-STE100 checks, and SHA-256 parity test). Replace `agents.rs` with a thin shim calling `agents_core` instead of `flow::run`.
10. **`prangri/crates/pn-xtask/src/hook.rs` (Modify)**
    * **Type / Scope:** Zero-dependency automation (`pn-xtask`).
    * **Proposed Changes:** Keep `crate::agents::check` local (no `srx-flow` call exists here). Scope `pre-commit` checks (`agents::check`, `docs::check`, `check_reuse_coverage`) by staged paths and keep `commit-msg` DCO unconditional.
11. **`prangri/.agents/doors/start.md` and `prangri/.agents/doors/land.md` (Modify) + rendered Core-6 outputs**
    * **Type / Scope:** Canonical front-doors.
    * **Proposed Changes:** Add `manual: true`. Remove `~/Knowledge/worktrees/` and mandatory SSH signing for contributors. Run `cargo xtask agents render`.
12. **`prangri/learn/{README,quickstart,intern,developer,architect,manager}.md`, `prangri/CONTRIBUTING.md`, `prangri/README.md` (Modify)**
    * **Type / Scope:** Onboarding documentation and root entrypoints.
    * **Proposed Changes:** Add the three-door entry table and Active Pointers to `learn/README.md`. Make `learn/quickstart.md` standalone with `cargo run --bin srx-gui -- gates --json` (no `$SN_BIN`). Remove maintainer path and SSH lock-in from all four role handbooks and `CONTRIBUTING.md`. Add **Start Here (5 Minutes)** links to `prangri/README.md`.
13. **`prangri/crates/pn-site/src/prangri/routes.rs`, `prangri/crates/pn-site/src/prangri/ingest.rs`, `prangri/crates/pn-site/src/core/verify.rs` (Modify)**
    * **Type / Scope:** Static portal generator (`prangri.dev`).
    * **Proposed Changes:** Add `0 B` JS `/learn/` and `/learn/quickstart/` routes with Trika cross-links. Keep `/docs/learn/` and `/docs/learn/<slug>/` live with `<link rel="canonical">` to `/learn/`. Assert `0 B` JS and `0 B` WASM on hubs and `gh-pages`, plus `site.css <= 32 KiB` gzip.
14. **`prangri/.github/workflows/ci.yml` (Modify)**
    * **Type / Scope:** CI verification.
    * **Proposed Changes:** Add an `external-fork-smoke` job with unset `SRX_FLOW_BIN` and isolated empty `HOME`. Verify `cargo xtask install-hooks`, `cargo xtask agents check`, and a DCO commit without SSH signing.

#### A3. Shulni (`shulni/` — [SharbhDev/shulni](https://github.com/SharbhDev/shulni))

15. **`shulni/crates/sn-xtask/src/agents_core.rs` (Create) and `shulni/crates/sn-xtask/src/{agents,hook}.rs` (Modify)**
    * **Type / Scope:** Zero-dependency automation (`sn-xtask`).
    * **Proposed Changes:** Extract canonical `agents_core.rs` (byte-identical to `pn-xtask` with SHA-256 parity test) and wire `agents.rs` as a thin shim. Scope `hook.rs` (`pre-commit` and `commit-msg`; no `pre-push` hook exists in `shulni`) by staged paths with unconditional DCO checks.
16. **`shulni/.agents/doors/start.md` and `shulni/.agents/doors/land.md` (Modify) + rendered Core-6 outputs**
    * **Type / Scope:** Canonical front-doors.
    * **Proposed Changes:** Add `manual: true`. Remove `~/Knowledge/worktrees/` and mandatory SSH signing for contributors. Run `cargo xtask agents render`.
17. **`shulni/learn/quickstart.md` (Create) and `shulni/learn/{README,intern,developer,architect,manager}.md`, `shulni/CONTRIBUTING.md`, `shulni/README.md` (Modify)**
    * **Type / Scope:** Onboarding documentation and root entrypoints.
    * **Proposed Changes:** Create `learn/quickstart.md` with `cargo run -p srx-sn -- check crates/srx-sn/probes/blood/main.sn`. Add the three-door entry table and Active Pointers to `learn/README.md`. Remove maintainer path and SSH lock-in from all four role handbooks and `CONTRIBUTING.md`. Add **Start Here (5 Minutes)** links to `shulni/README.md`.
18. **`shulni/crates/sn-site/src/routes.rs`, `shulni/crates/sn-site/src/ingest.rs`, `shulni/crates/sn-site/src/verify.rs` (Modify)**
    * **Type / Scope:** Static portal generator (`shulni.dev`).
    * **Proposed Changes:** Ingest `learn/quickstart.md` and emit `/learn/quickstart/`. Render the three-door entry table on `/learn/` beside `drills/*.yaml` and `/learn/studio/` with Trika cross-links. Assert `0 B` JS and `0 B` WASM on hubs and `gh-pages`, plus `site.css <= 32 KiB` gzip.
19. **`shulni/.github/workflows/ci.yml` (Modify)**
    * **Type / Scope:** CI verification.
    * **Proposed Changes:** Add an `external-fork-smoke` job. Verify standalone clone, `cargo xtask install-hooks`, and a DCO commit without SSH signing.

---

### Verification Plan

Run these checks independently inside each standalone repository (`sharbh`, `prangri`, `shulni`):

* **Workspace and Excluded `*-xtask` Builds and Tests:**
  * `cargo check --workspace` and `cargo test --workspace` (must exit `0`).
  * Because `srx-xtask`, `pn-xtask`, and `sn-xtask` sit in `[workspace].exclude`, test each directly via `--manifest-path`:
    * `sharbh`: `cargo test --manifest-path crates/srx-xtask/Cargo.toml` and `cargo test -p srx-flow`
    * `prangri`: `cargo test --manifest-path crates/pn-xtask/Cargo.toml`
    * `shulni`: `cargo test --manifest-path crates/sn-xtask/Cargo.toml`
* **Formatting, Linting, Docs, and Agents:**
  * `cargo fmt --all -- --check` and `cargo fmt --manifest-path crates/<xtask>/Cargo.toml -- --check`.
  * `cargo clippy --workspace --all-targets -- -D warnings` and `cargo clippy --manifest-path crates/<xtask>/Cargo.toml --all-targets -- -D warnings` (confirm `#![forbid(unsafe_code)]`, `unwrap_used = "deny"`, and `expect_used = "deny"` in `*-xtask`).
  * `cargo xtask docs check` in all three repositories.
  * `cargo xtask flow agents check` (`sharbh`) and `cargo xtask agents check` (`prangri` with unset `SRX_FLOW_BIN` and isolated empty `HOME`; `shulni`).
  * `cargo xtask validate` (`sharbh`) and `REUSE.toml` coverage check (`prangri`).
* **External Fork E2E Smoke:**
  * Create a temporary branch with a non-maintainer Git identity and no SSH signing key. Run `cargo xtask install-hooks`. Confirm `git commit` without `-s` fails on DCO and `git commit -s` exits `0`.
* **Static Websites:**
  * `sharbh`: `cargo xtask site check --verify-target website --verify-target gh-pages`.
  * `prangri` and `shulni`: `cargo xtask site check`.
  * Confirm `/learn/`, `/learn/quickstart/`, `/learn/play/` hub, and all `gh-pages` routes emit `0 B` JS and `0 B` WASM under `script-src 'none'`, `site.css <= 32 KiB` gzip, and `prangri.dev/docs/learn/` emits `<link rel="canonical">`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (Proc. IEEE 1975), [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `adopt` | [security](../research/security.md) | Fail-safe defaults and separation of privilege ground `script-src 'none'` hub routes and server-side SSH signature enforcement. |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds Sharbh policy concepts explained in `learn/README.md` and `learn/quickstart.md`. |
| Jimenez et al., *SWE-bench: Can Language Models Resolve Real-World GitHub Issues?* (ICLR 2024), [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | Repository-level engineering workflows ground contributor-first `.agents/doors/` front-doors (`/start`, `/land`). |
| Ahmed, Ganhotra, Shinnar et al., *Investigating Test Overfitting on SWE-bench* (2025), [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test-overfitting risks motivate path-scoped local checks paired with full mandatory server-side CI gates. |

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
