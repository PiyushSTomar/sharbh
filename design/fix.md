# Unified `/fix` Workflow and Issue/PR Pipeline

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-24
* **Standard:** ASD-STE100 Issue 9
* **Cross-References:** [workflows.md](./workflows.md) | [testing.md](./testing.md) | [0019-licensing.md](../adr/0019-licensing.md) | [AGENTS.md](../AGENTS.md)

---

## Overview

This document specifies a lean `/fix` workflow and pure-Rust issue and pull-request pipeline for `SharbhDev/sharbh`, `SharbhDev/prangri`, and `SharbhDev/shulni`.
One `/fix` door runs issue intake checks, stale-claim reclaim, read-only pull-request (PR) review, and clean-room Red-First local fixes.
Standalone doors `/triage`, `/review`, and `/land` stay separate.
All four modified doors, along with the other eight unchanged canonical doors in [workflows.md](./workflows.md), stay at most `3,500` bytes (`MAX_DOOR_BYTES`).

One canonical zero-dependency Rust binary ([srx-flow](../crates/srx-flow/Cargo.toml)) owns worktrees, Refinery queues, door output, issue commands, and read-only PR commands.
`prangri` and `shulni` invoke that binary through `flow` dispatchers inside `pn-xtask` and `sn-xtask`.
At `v0.0.1`, issue intake uses aligned GitHub Issue Forms (`type: Bug` and `type: Feature`) plus lazy validation inside `srx-flow` with static repository profiles.
Automated external-fork `pr merge`, `ADR-0019` Decision #6 amendments, persistent EGM receipt files, custom YAML parsers, and `issues` Actions workflows stay deferred past `v0.1.0`.

## Terminology

* **`.agents/doors/*`:** Markdown command templates capped at `3,500` bytes by [doors.rs](../crates/srx-flow/src/doors.rs).
* **`AdeSpanEvent`:** Structured JSONL audit schema owned by [queue.rs](../crates/srx-flow/src/queue.rs) in `<common_git_dir>/srx-flow/events.jsonl`.
* **`ADR-0019`:** Accepted licensing and custody record ([0019-licensing.md](../adr/0019-licensing.md)) for sole `Apache-2.0` (`sn-base` adds `LLVM-exception`), DCO 1.1, and linear SSH-signed `main`.
* **`AirgapLocal`:** Offline startup mode with zero network access (defined in [workflows.md](./workflows.md)).
* **`AvailabilityHold`:** Non-passing gate state when a required check or remote API is unreachable.
* **`BiDi`:** Unicode bidirectional override and zero-width characters (`U+202A..U+202E`, `U+2066..U+2069`, `U+200B..U+200F`, `U+061C`, `U+FEFF`).
* **`Bucket D` / `Bucket N`:** Deterministic tool and CI checks (`Bucket D`) that govern heuristic LLM reviews (`Bucket N`, max disposition `Hold`).
* **`Checkpoint 0C`:** Planned Track A runtime milestone in `specs/agent.md` where `srx-flow` adapters move behind `ForgeProvider`.
* **`Core 6`:** Six projected agent runtimes (`Claude`, `Gemini`, `Codex`, `Cursor`, `OpenCode`, and canonical `.agents/`).
* **`DCO 1.1`:** Developer Certificate of Origin trailer (`Signed-off-by: Name <email>`) required on every commit.
* **`EGM`:** Elephant-Goldfish Model zero-context review (four focused lenses: `egm-design`, `egm-codebase-details`, `egm-implementation-readiness`, `egm-style`; four additional full lenses: `egm-zoom-out`, `egm-comprehension`, `egm-inventive-catalyst`, `egm-structural`).
* **`IssueType`:** GitHub organization issue type (`Bug` or `Feature`).
* **`K-INV-12`:** Secret redaction invariant enforced across logs, stderr, and public comments.
* **`Red-First`:** Practice of a test that fails before code edits and passes after the fix (defined in [testing.md](./testing.md)).
* **`Refinery`:** Single-writer merge queue defined in [workflows.md](./workflows.md).
* **`REUSE.toml`:** License compliance manifest verified by `reuse lint`.
* **`srx-track` / `plan/`:** Local task and backlog ledgers inspected by `/triage`.
* **`symptom_kind`:** Defect class (`crash`, `wrong-result`, `regression`, `doc-or-spec-defect`, `security-policy`).
* **`Track A`:** Pure-Rust Sharbh ADE runtime workspace.
* **`Workflow Labels`:** Four mutually exclusive open-issue labels (`claimed`, `verifying`, `clarify`, `blocked`). Do not use `under-review`.

---

## The Problem

Maintainers across `sharbh`, `prangri`, and `shulni` switch manually between GitHub issues, external pull requests, worktrees, and mismatched templates.
Three concrete gaps reduce throughput and safety:

1. **Four live bugs in [issue.rs](../crates/srx-flow/src/issue.rs):**
   * `claim_issue` compares literal `"@me"` against resolved GitHub logins, so maintainers cannot re-claim their own issues.
   * `claim_issue --reclaim` checks zero timestamps and replaces active claims younger than 4 hours.
   * `ci_status` fails on un-fetched commits, treats `skipped` or `neutral` alone as `Green`, ignores Check Runs and Commit Statuses, drops `gh issue edit` errors, and prints raw `gh` stderr.
   * `fetch_issues` filters `claimed` and `clarify` client-side after 50 items, hides unclaimed bugs, and omits `issueType`, `body`, and linked PRs.
2. **Zero read-only PR inspection or fork execution boundary:** `srx-flow` has no `pr inspect` or `pr review` commands. Local checkout of an external fork executes untrusted `.cargo/config.toml`, `build.rs`, proc-macros, `.gitmodules`, or IDE `rust-analyzer` hooks on the maintainer host.
3. **Cross-repository drift across `sharbh`, `prangri`, and `shulni`:**
   * `sharbh/.github/ISSUE_TEMPLATE/bug.yml` omits `type: Bug` and `symptom_kind` and differs from `report.rs`.
   * `prangri` uses legacy Markdown issue forms (`bug_report.md`, `feature_request.md`), and `shulni` has no issue or PR templates.
   * `pn-xtask` and `sn-xtask` duplicate an outdated copy of [doors.rs](../crates/srx-flow/src/doors.rs) without `MAX_DOOR_BYTES`, `manual: true`, or Gemini `BeforeTool`.
   * [worktree.rs](../crates/srx-flow/src/worktree.rs) hardcodes `sharbh-{slug}` and [queue.rs](../crates/srx-flow/src/queue.rs) hardcodes `sharbh-refinery-stage`.

---

## Goals

* **Single-command issue and PR flow:** One `/fix` door handles intake checks, stale-claim reclaim, read-only PR review, or Red-First local fixes across all three repositories.
* **Four separate doors at most `3,500` bytes:** Keep `/triage`, `/review`, `/land`, and `/fix` separate. Bare `/fix` and `--plan-only` never write to GitHub or Git.
* **Fixed `issue.rs` bugs and unified helpers:** Fix all four bugs in [issue.rs](../crates/srx-flow/src/issue.rs). Reuse `queue::emit_event`, `guard::redact_secrets`, `report::sha256_hex`, and unified `BiDi` checks.
* **Read-only PR inspection and pinned review:** Add `srx-flow pr inspect` and `srx-flow pr review` with zero local fork checkout, full-diff `Bucket D` scans, and REST `commit_id` review pins.
* **Uniform issue and PR templates:** Align `.github/ISSUE_TEMPLATE/{config,bug,feature,dossier}.yml` and `.github/PULL_REQUEST_TEMPLATE.md` (`Refs #n`, DCO 1.1, accurate license terms) across all three repositories.
* **One canonical binary for both `flow` and `agents`:** Parameterize [doors.rs](../crates/srx-flow/src/doors.rs), [worktree.rs](../crates/srx-flow/src/worktree.rs), and [queue.rs](../crates/srx-flow/src/queue.rs). Delegate `flow` and `agents` from `pn-xtask` and `sn-xtask` to `srx-flow`.

---

## Non-Goals

* **Automated `srx-flow pr merge` and `ADR-0019` #6 amendment at `v0.0.1`:** [0019-licensing.md](../adr/0019-licensing.md) records zero external human contributors today. Keep linear SSH-signed `main` and single-writer Refinery intact.
* **Persistent `egm-receipt` store or merge gate:** `Bucket N` reviews stay advisory (`Hold` max) under [workflows.md](./workflows.md). Same-UID files offer zero tamper-proof custody.
* **Custom YAML parser or `.srx/intake.yaml`:** Static profiles inside `srx-flow` avoid hand-rolled YAML parsers and duplicate schemas.
* **GitHub Actions `issues` intake workflow or Project V2 sync at `v0.0.1`:** Native Issue Forms plus lazy `srx-flow issue validate-intake` keep CI cost at zero.
* **Comment-based claim leases or distributed locks:** GitHub comments have no compare-and-swap. Keep `issue claim` simple with `LABELED_EVENT` timestamps.
* **Python, Node, Ruby, Perl, or shell workflow scripts:** Workspace rules in [AGENTS.md](../AGENTS.md) require pure Rust.
* **Automatic local execution of external fork code:** Never check out untrusted fork branches or run `cargo` on the maintainer host without manual isolation.
* **Edits to frozen `specs/` documents at `v0.0.1`:** Graduation to `ForgeProvider` waits for Checkpoint `0C`.

---

## Critical User Journeys (CUJs)

### CUJ 1: Read-Only Queue Summary via Bare `/fix`

* **Given:** A maintainer works in `sharbh`, `prangri`, or `shulni` with open issues, fresh `claimed` issues, one stale `>4h` `claimed` issue, and one issue with an open linked PR.
* **When:** The maintainer runs `/fix` with no arguments (or `/fix --plan-only`).
* **Then:** `cargo xtask flow issue fetch --json` runs two read-only GraphQL/search queries. It hides fresh `claimed` and `clarify` issues, lists stale `>4h` claims and linked PRs, prints a queue table, and performs zero writes.

### CUJ 2: Read-Only External Fork PR Audit and Pinned Review

* **Given:** Open `Bug` issue `#42` in `SharbhDev/sharbh` has one open external fork PR `#43` with DCO 1.1 trailers and green GitHub Actions CI.
* **When:** The maintainer runs `/fix --issue 42`.
* **Then:** `cargo xtask flow pr inspect 43 --diff --json` scans the full diff (up to `10` MiB) for credentials, `BiDi` overrides, and forbidden scripts without local checkout or Cargo calls. `/review` audits the bounded diff slice cold. On `SAFE`, `cargo xtask flow pr review 43 --event approve --head-sha <40-hex> --body "<notes>"` posts an approval pinned to `commit_id`. The maintainer lands verified commits through the standard SSH-signed linear workflow.

### CUJ 3: Defective PR Feedback and Re-Eligibility

* **Given:** Open `Bug` issue `#51` has external PR `#52` at `head_oid = A` that lacks a Red-First test or fails DCO 1.1.
* **When:** The maintainer runs `/fix --issue 51`.
* **Then:** `cargo xtask flow pr review 52 --event request-changes --head-sha A --body "<findings>"` posts redacted feedback pinned to `A`, and `cargo xtask flow issue comment 51 --body "<note>" --clarify` adds `clarify`. When the author pushes `head_oid = B`, `issue fetch` marks `#51` re-eligible because `B` is newer than the last review commit.

### CUJ 4: Clean-Room Local Fix with Stale-Claim Reclaim

* **Given:** Open `Bug` issue `#60` has no open linked PR and a `claimed` `LABELED_EVENT` that is 6 hours old.
* **When:** The maintainer runs `/fix --issue 60`.
* **Then:** `issue validate-intake` confirms `Bug` type and `symptom_kind`. `issue claim 60 --reclaim` verifies `claim_age_secs > 14400` and assigns the resolved viewer login. `cargo xtask flow start fix-60-<slug>` creates `~/Knowledge/worktrees/sharbh-fix-60-<slug>`. The agent writes a Red-First test and minimal fix, runs cold EGM review, and hands off to `/land --reviewed-head <40-hex>`. Once `origin/main` CI turns green, `cargo xtask flow issue close 60 --class fix --commit <sha> --summary "<line>"` closes `#60`.

### CUJ 5: Cross-Trinity Flow in `prangri` and `shulni`

* **Given:** A developer works inside `SharbhDev/prangri` or `SharbhDev/shulni` with the canonical `srx-flow` binary installed.
* **When:** The developer runs `/fix --issue 12`.
* **Then:** `cargo xtask flow ...` validates `srx-flow --version`, loads the static `prangri` or `shulni` profile, creates `~/Knowledge/worktrees/<repo-prefix>-fix-12-<slug>`, and runs repository `Bucket D` checks without duplicated `srx-flow` or `doors.rs` code.

---

## Technical Plan (Architecture)

### 1. System Architecture and Execution Boundary

One canonical zero-dependency binary (`crates/srx-flow`) owns all deterministic workflow operations.
Agent doors stay short routers (at most `3,500` bytes) that call `cargo xtask flow` (`Bucket D`) and cold EGM lenses (`Bucket N`).
External fork diffs never enter local worktrees or Cargo builds.

```mermaid
flowchart TD
    User["Maintainer or Agent"] --> Fix["Door: /fix (max 2,800 B)"]
    User --> Triage["Door: /triage (max 3,500 B)"]
    User --> Review["Door: /review (read-only)"]
    User --> Land["Door: /land (local delivery)"]

    Fix --> Dispatch["cargo xtask flow (sharbh / pn-xtask / sn-xtask)"]
    Triage --> Dispatch
    Review --> Dispatch
    Land --> Dispatch

    Dispatch --> Flow["Canonical srx-flow binary (zero external crates)"]
    Flow --> GH["GitHub GraphQL and REST API via gh 2.65.0+"]
    Flow --> Audit["Queue audit log: common_git_dir/srx-flow/events.jsonl"]

    Fix --> BranchA["Branch A: Linked PR (read-only)"]
    BranchA --> Inspect["srx-flow pr inspect (full Bucket D scan)"]
    Inspect --> Review
    Review --> Feedback["srx-flow pr review (pinned commit_id)"]

    Fix --> BranchB["Branch B: No valid PR (clean-room)"]
    BranchB --> Worktree["Worktree: ~/Knowledge/worktrees/prefix-slug"]
    Worktree --> Land
```

### 2. Door Responsibility Matrix

All 12 canonical doors in [workflows.md](./workflows.md) stay at or below `MAX_DOOR_BYTES = 3500`.
Eight doors (`/start`, `/promote`, `/report`, `/scout`, `/ship`, `/brainstorm`, `/hyperplan`, `/map`) stay unchanged.
Four doors update:

| Door | Target Ceiling | Write Scope | Role |
| :--- | :--- | :--- | :--- |
| `/triage` | `<= 2,000 B` | Writes only after explicit approval | Queue review across `srx-track`, `plan/`, and GitHub issues. |
| `/review` | `<= 2,200 B` | Read-only (zero GitHub or Git writes) | Cold EGM audit of a commit SHA, branch range, or PR via `pr inspect --diff`. |
| `/land` | `<= 2,000 B` | Local Git commit, SSH sign, Refinery or `--direct` push, worktree cleanup | Single local delivery door for `<repo-prefix>-<slug>` worktrees; supports `--reviewed-head <40-hex>` to skip duplicate lenses when `HEAD` has not moved. |
| `/fix` | `<= 2,800 B` | Read-only when bare or `--plan-only`; orchestrated writes with `--issue <n>` or `--pr <n>` | Single-issue router across Branch A (read-only PR audit) and Branch B (clean-room Red-First fix). |

### 3. Canonical `srx-flow` CLI and JSON Contracts

All `srx-flow` modules use `std` only (`#![forbid(unsafe_code)]`, `rust_2018_idioms = "forbid"`, `unwrap_used = "deny"`, `expect_used = "deny"`).
Use `cargo xtask flow <subcommand>` as the canonical invocation across all three repositories.

#### A. Existing `start` and Upgraded `issue` Subcommands

1. **`srx-flow start <slug> [--base <ref>] [--branch] [--owner <id>] [--repo <path>]`**
   * Existing command in [worktree.rs](../crates/srx-flow/src/worktree.rs).
   * Derives `<repo-prefix>` from the primary repository's `origin` remote name (fallback: sanitized lowercase directory basename) and creates `~/Knowledge/worktrees/<repo-prefix>-<slug>`.
   * Keeps `.srx-worktree.meta` lookup compatible with current `sharbh-*` worktrees.
   * Updates `STAGE_WORKTREE_NAME` in [queue.rs](../crates/srx-flow/src/queue.rs) to `<repo-prefix>-refinery-stage`.

2. **`srx-flow issue fetch`**
   ```text
   srx-flow issue fetch [--issue <n>]... [--label <name>]... [--type <Bug|Feature>]
                        [--include-claimed] [--include-clarify] [--stale-hours <u64=4>]
                        [--target-repo <owner/name>] [--json] [--repo <path>]
   ```
   * Runs two explicit read-only GraphQL/search queries:
     1. Unclaimed open issue search (`is:issue is:open -label:claimed -label:clarify`, paginated via `endCursor`, capped at GitHub's `1,000`-result search limit).
     2. Targeted query for `claimed` and `clarify` issues (plus explicit `--issue <n>` items) to collect `LABELED_EVENT` timestamps, `closedByPullRequestsReferences`, open `CROSS_REFERENCED_EVENT` / `CONNECTED_EVENT` PRs, and `reviews(last: 10)` on linked PRs.
   * Marks `claim_stale = true` when `claim_age_secs > stale_hours * 3600` (parsed by a `std`-only RFC-3339 helper inside `lock.rs`, clamping future timestamps to `0`).
   * Marks `re_eligible = true` on `clarify` issues when the linked PR's `headRefOid` differs from the latest `CHANGES_REQUESTED` or `COMMENTED` review `commit.oid` by the viewer or a repository member (`OWNER`, `MEMBER`, `COLLABORATOR`).
   * Sets `timeline_truncated = true` if `timelineItems.pageInfo.hasPreviousPage` is true. Fails closed on any non-empty GraphQL `"errors"` array.
   * Emits versioned JSON `srx.issue.fetch/v1` (`schema`, `repo`, `fetched_at_epoch`, `stale_threshold_secs`, `issues[]`, `stale_claims[]`).

3. **`srx-flow issue validate-intake`**
   ```text
   srx-flow issue validate-intake [--file <path> | --issue <n>]
                                  [--profile sharbh|prangri|shulni]
                                  [--target-repo <owner/name>] [--json] [--repo <path>]
   ```
   * Validates web Issue Forms and `/report` bodies against static `&[&str]` profile tables in `report.rs` (zero YAML parser).
   * Accepts both GraphQL `issueType.name` and REST `type.name`. Normalizes legacy display labels (`CLI / TUI` -> `cli`) and legacy `### Expected vs Actual Behavior` sections for pre-migration issues.
   * Checks `MAX_BODY_BYTES = 65_536` (aligned with `report.rs`), zero NUL or `BiDi` characters, `scan_secret_residue`, valid `IssueType` (`Bug` or `Feature`), absence of `under-review`, absence of `_No response_` or `TODO:`, and required headings.
   * Reuses `report.rs` rules for `symptom_kind == "security-policy"` (`security_redirect: true`).
   * Emits `srx.issue.intake/v1`. Exit codes: `0` valid, `1` invalid, `2` transport error, `3` `security_redirect`.

4. **`srx-flow issue claim` and `srx-flow issue comment`**
   ```text
   srx-flow issue claim <n> [--assignee <login>] [--reclaim] [--target-repo <owner/name>] [--repo <path>]
   srx-flow issue comment <n> --body <text> [--clarify | --blocked | --decision] [--target-repo <owner/name>] [--repo <path>]
   ```
   * Resolves `"@me"` via GraphQL `viewer { login }` before assignee checks.
   * Rejects closed issues. On foreign claims, requires `--reclaim` and enforces `claim_age_secs > 14400` from the latest `"claimed"` `LABELED_EVENT` (falls back to `updatedAt` with a warning only if no `LABELED_EVENT` exists).
   * Strips `clarify`, `blocked`, `verifying`, and `under-review` only when present in `current_labels` (bypasses `validate_gh_label` on `under-review` removal so cleanup never blocks itself).
   * Returns errors on failed `gh issue edit` calls (no `let _ = run_gh(...)`) and redacts all `gh` stderr with `guard::redact_secrets`.

5. **`srx-flow issue ci-status` and `srx-flow issue close`**
   ```text
   srx-flow issue ci-status --commit <40-hex|ref> [--target-repo <owner/name>] [--json] [--repo <path>]
   srx-flow issue close <n> --class <fix|already-fixed|working-as-designed|duplicate|wontfix>
                        [--commit <40-hex|ref>] --summary <text>
                        [--target-repo <owner/name>] [--repo <path>]
   ```
   * `ci-status` is strictly read-only: queries GitHub's compare API (`repos/{owner}/{repo}/compare/main...{sha}` for ancestry) and `commits/{sha}/check-runs` plus `commits/{sha}/status` (never runs `git fetch origin main`).
   * Extends `CiState` to `{Green, Pending, Failed, ActionRequired, AvailabilityHold, NotFound}`. Requires at least one non-skipped `SUCCESS` check run and zero failed, cancelled, timed-out, or `action_required` checks. Returns `AvailabilityHold` on network or `gh` auth outages.
   * `ci-status` exit codes: `0` for `Green`, `1` for `Pending`/`Failed`/`ActionRequired`/`NotFound`, `2` for `AvailabilityHold`.
   * `issue close` requires `--commit` and `CiState::Green` for code classes (`fix`, `already-fixed`). Non-code classes (`working-as-designed`, `duplicate`, `wontfix`) skip CI and close as `not planned`. If CI is not `Green`, `issue close` replaces `claimed` with `verifying` and exits non-zero.

#### B. New Read-Only `srx-flow pr` Subcommands (`crates/srx-flow/src/pr.rs`)

1. **`srx-flow pr inspect`**
   ```text
   srx-flow pr inspect <n> [--diff] [--max-diff-bytes <usize=131072>]
                       [--target-repo <owner/name>] [--json] [--repo <path>]
   ```
   * Read-only: never invokes `git checkout`, `gh pr checkout`, `cargo`, or Git hooks.
   * Queries PR metadata, `isCrossRepository`, `isDraft`, `baseRefName`, `headRefOid`, `mergeable`, `mergeStateStatus`, `reviewDecision`, `closingIssuesReferences`, `files`, `statusCheckRollup`, and commits (paginated up to GitHub's `250`-commit cap; sets `commits_truncated = true` above `250`).
   * Validates DCO 1.1 `Signed-off-by:` on every commit with one shared helper in `srx-flow` (blocks full `BiDi` range including zero-width/BOM, checks every `Signed-off-by:` line, drops editor scissors truncation on committed GitHub messages).
   * **Decoupled `Bucket D` scan vs. `Bucket N` slice:** Streams and hashes (`report::sha256_hex`) the full diff up to a hard `10_485_760`-byte ceiling to compute `diff_sha256`, `secret_hits` (via high-confidence `guard::redact_secrets`, never email heuristics), `bidi_hits`, `script_hits` (`.sh`, `.bash`, `.ps1` under `scripts/` or `benches/`, and `.py`/`.js`/`.sh` under `.github/`), and `sensitive_paths` (`.github/workflows/`, `.githooks/`, `.cargo/`, `**/build.rs`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `LICENSE`, `DCO`, `REUSE.toml`, `.gitmodules`, `.gitattributes`, `rust-toolchain.toml`, `.srx/`, `.agents/`, `.claude/`, `.codex/`, `.cursor/`, `.gemini/`, `.opencode/`, `AGENTS.md`). Checks both old and new paths on renames.
   * Clamps `--max-diff-bytes` to `131_072` bytes and `40` files for the diff text returned to LLM context (`diff_truncated = true` when exceeded). Redacts secret-matched substrings and `BiDi` characters from emitted metadata and diff text before stdout.
   * Emits `srx.pr.inspect/v1`.

2. **`srx-flow pr review`**
   ```text
   srx-flow pr review <n> --event <approve|request-changes|comment>
                      --head-sha <40-hex> --body <text>
                      [--target-repo <owner/name>] [--repo <path>]
   ```
   * Verifies `head_sha` matches live `headRefOid` and validates `pr_num > 0`.
   * Screens `body` with `prepare_comment_body` (size cap, NUL/`BiDi` ban, credential scan without email false positives).
   * Blocks self-review `approve` or `request-changes` when `author == viewer` and instructs `--event comment`.
   * Posts via REST `repos/{owner}/{repo}/pulls/{n}/reviews` with server-side `commit_id: <40-hex>`.

#### C. `srx-flow doctor`, Audit Logging, and `srx-flow report`

* **`srx-flow doctor` ([guard.rs](../crates/srx-flow/src/guard.rs)):** Verifies `gh >= 2.65.0`, active `gh auth status`, repository workflow labels (`claimed`, `verifying`, `clarify`, `blocked`), absence of `under-review`, and organization native Issue Types (`Bug`, `Feature`). Exit `0` when all checks pass or when offline under `AirgapLocal` (printing `[warn]`), exit `1` on missing/old `gh`, missing labels, or banned `under-review`.
* **Audit logging ([queue.rs](../crates/srx-flow/src/queue.rs)):** Reuse `queue::emit_event` directly (writing redacted JSONL entries to `worktree::common_git_dir(repo)/srx-flow/events.jsonl`). Do not invent a second `events.jsonl` schema.
* **`srx-flow report` ([report.rs](../crates/srx-flow/src/report.rs)):** Pass `--type Bug` or `--type Feature` in `file_report` (falling back to GraphQL `createIssue` if `gh` lacks `--type`), redact `gh` stderr via `guard::redact_secrets`, and align length checks on `MAX_BODY_BYTES = 65_536`.

### 4. Issue and PR State Machine

Rows evaluate top-to-bottom on open issues.
`validate_gh_label` rejects `under-review`, and mutating issue commands remove it if present in `current_labels`.

| Precedence | Current State | Condition | Action and Next State |
| :--- | :--- | :--- | :--- |
| 1 | `Open (none)` | `symptom_kind == security-policy` | Comment private [SECURITY.md](../SECURITY.md) redirect; add `blocked`; notify maintainer for private conversion. |
| 2 | `Open (none)` | `validate-intake` fails (`exit 1`) | Comment missing fields; add `clarify`. |
| 3 | `Open (none or stale claimed)` | Valid intake (`>4h` if foreign claim) | Run `issue claim` (`--reclaim` if stale); state `Open (claimed)`. |
| 4 | `Open (claimed)` + Linked PR | `is_draft == true` or `>1` open closing PR | Stop read-only; ask human for explicit `--pr <n>` or draft decision. |
| 5 | `Open (claimed)` + Linked PR | `Bucket D` fails (`dco_ok == false`, `commits_truncated`, `secret_hits`, `bidi_hits`, `script_hits`, `CONFLICTING`, or CI `failed`) | Post `pr review --event request-changes` (or `comment` if self-PR) pinned to `head_oid`; add `clarify` (re-eligible on new `head_oid`). |
| 6 | `Open (claimed)` + Linked PR | `ci_state == action_required` or `pending` | Run read-only `pr inspect --diff` + cold `/review`; wait for CI or ask human before approving fork CI runs. |
| 7 | `Open (claimed)` + Linked PR | `Bucket D` green + cold `/review` `CONCERN`/`DAMAGING` | Post `pr review --event request-changes` pinned to `head_oid`; add `clarify`. |
| 8 | `Open (claimed)` + Linked PR | `Bucket D` green + cold `/review` `SAFE`/`SAFE-WITH-NOTES` (never `AvailabilityHold`) | Post `pr review --event approve` (if non-self) pinned to `head_oid`; hand off to maintainer linear SSH-signed landing per `ADR-0019` #6. |
| 9 | `Open (claimed)` + No valid PR | Clean-room local fix | Create `<repo-prefix>-<slug>` worktree, write Red-First test and minimal fix, run cold EGM audit, land via `/land`, label `verifying`. |
| 10 | `Verifying` | `origin/main` `ci_status == green` | Run `issue close --class fix --commit <sha>`; strip workflow labels; state `Closed (completed)`. |
| 11 | `Open (*)` | Non-code resolution (`working-as-designed`, `duplicate`, `wontfix`) | Strip workflow labels; close with reason `not planned`. |

### 5. Trinity Multi-Repo Architecture (`sharbh`, `prangri`, `shulni`)

1. **Single Canonical Binary (`flow` and `agents`):**
   * `pn-xtask` (`prangri`) and `sn-xtask` (`shulni`) add a `flow.rs` dispatcher that resolves `srx-flow` in deterministic order: `$SRX_FLOW_BIN` (regular non-symlink executable check) -> `~/.local/bin/srx-flow` -> `~/.cargo/bin/srx-flow`.
   * On miss or version skew (`srx-flow --version < MIN_SRX_FLOW_VERSION`), exit non-zero and print: `cargo install --path crates/srx-flow --locked --force --root ~/.local`.
   * `flow.rs` never prepends `--repo` before the subcommand and appends `--repo <root>` only for subcommands that accept `--repo` (skipping `-h`, `--help`, `--version`, `check-ref-tx`, `report schema`, or calls that already pass `--repo`).
   * Parameterize [doors.rs](../crates/srx-flow/src/doors.rs) on repository profile (`sharbh`, `prangri`, `shulni`: rule filename, hook command, `.claude/skills/` mirror and orphan scan). Delegate both `cargo xtask flow` and `cargo xtask agents render|check` in `pn-xtask` and `sn-xtask` to `srx-flow`, deleting duplicated renderer code.
2. **Static Repository Profiles (Zero YAML Parser):**
   * `sharbh`: surfaces `[cli, tui, gui, web, mobile, tablet, tv, docs]`.
   * `prangri`: surfaces `[desktop, web, mobile, tablet, tv, sbc, docs]`; triage classes `[OracleDrift, AbiMismatch, SteViolation, BudgetExceeded, CspLeak, HardwarePending]` (advisory for `/triage`, not required on web bug forms).
   * `shulni`: surfaces `[compiler, stdlib, wasm32, c11-abi, xtask, docs]`; triage classes `[Mechanical, SignatureWidening, CapabilityChange, StaleHandle, SplitRequired, PqcUnsafe]`.
3. **Aligned Templates Across All Three Repositories:**
   * Deploy the same four-file structure in `.github/ISSUE_TEMPLATE/`: `config.yml` (`blank_issues_enabled: false` + private Security Advisory link), `bug.yml` (`type: Bug`, `surface`, `symptom_kind` with four web options `crash`/`wrong-result`/`regression`/`doc-or-spec-defect`, split `Expected Behavior` and `Actual Behavior`), `feature.yml` (`type: Feature`, `surface`, `problem`, `proposal`, `license_impact`, `acceptance`), and `dossier.yml` (research tool audit form with `labels: ["research"]`, excluded from `Bug`/`Feature` intake).
   * Align `.github/PULL_REQUEST_TEMPLATE.md` in all three repositories: use `Refs #n` (never `Fixes #n`, preventing premature auto-close before `origin/main` CI turns green), require DCO 1.1 `Signed-off-by:`, sole `Apache-2.0` (`shulni` notes `WITH LLVM-exception` strictly for `crates/sn-base`), and linear SSH-signed maintainer landing per [0019-licensing.md](../adr/0019-licensing.md).
4. **Repo-Specific Reconciliations:**
   * Preserve local gate-status `/report` in `prangri` and `shulni`; GitHub issue filing uses `cargo xtask flow report`.
   * `prangri/crates/pn-xtask/src/docs.rs` scans `AGENTS.md`, `GEMINI.md`, and `design/` (not `.agents/doors/*.md`) for `BANNED_WORKFLOW_TOKENS` (`goldfish`, `egm-zoom-out`, `egm-synthesizer`, `reviewed via egm`). Keep that check intact by avoiding those four tokens in `prangri/.agents/rules/prangri.md` and `prangri/design/workflows.md`. `shulni/crates/sn-xtask/src/docs.rs` has no `BANNED_WORKFLOW_TOKENS` conflict.
   * Align `prangri/.agents/hooks.yaml` and `shulni/.agents/hooks.yaml` to the `doors.rs` schema.
   * **Checkpoint `0C` Graduation:** At Checkpoint `0C`, `srx-flow` `issue` and `pr` adapters map onto `ForgeProvider` in `specs/agent.md` (extending existing `fetch_pull_request`, `search_open_issues`, and `create_issue` methods).

---

## Alternatives Considered

### Alternative A: Monolithic `/fix` Door Absorbing `/triage`, `/review`, and `/land`

* **Pros:** Exposes one command for all maintenance actions.
* **Cons:** Breaches `MAX_DOOR_BYTES = 3500`, mixes read-only untrusted PR inspection with local writes, and removes standalone doors for triage, review, and landing.
* **Reason for Rejection:** Keeping four separate doors at most `3,500` bytes preserves clear trust boundaries and single-purpose entrypoints.

### Alternative B: Automate External-Fork `pr merge` and Amend `ADR-0019` #6 at `v0.0.1`

* **Pros:** Merges contributor PRs directly from `/fix` with GitHub "Merged" status.
* **Cons:** Creates a dual-writer race against single-writer Refinery in [workflows.md](./workflows.md), breaks `allowed_signers` `SSHSIG` verification on `main` via GitHub `web-flow` commits, and adds squash-trailer/ruleset complexity despite zero external human contributors today ([0019-licensing.md](../adr/0019-licensing.md)).
* **Reason for Rejection:** Deferred past `v0.1.0`; read-only `pr inspect` and pinned `pr review` cover `v0.0.1` while keeping `ADR-0019` #6 intact.

### Alternative C: Persistent Local `egm-receipt` Merge Gate

* **Pros:** Deduplicates `/fix` and `/land` EGM runs automatically via `.git/srx-flow/egm-receipts/`.
* **Cons:** Same-UID agents can forge `SAFE` with one CLI call, violating [workflows.md](./workflows.md) (`Bucket D` governs `Bucket N`), and contradicts `/review`'s read-only boundary.
* **Reason for Rejection:** Removed; `/land --reviewed-head <40-hex>` avoids duplicate reviews without a spoofable receipt store.

### Alternative D: `.srx/intake.yaml` with a Custom `std`-Only YAML Parser

* **Pros:** Externalizes surface lists into per-repo YAML files.
* **Cons:** Violates [workflows.md](./workflows.md) Resolution #1 (no hand-rolled extra codecs) and creates a fourth copy of dropdowns already stored in `.github/ISSUE_TEMPLATE/bug.yml`.
* **Reason for Rejection:** Static profile slices inside `srx-flow` remove custom parser code and schema drift.

### Alternative E: Duplicate `doors.rs` into `pn-xtask/src/agents.rs` and `sn-xtask/src/agents.rs`

* **Pros:** Lets `prangri` and `shulni` render doors without `srx-flow`.
* **Cons:** Duplicates 843 lines of renderer and lint rules across three repositories (already drifted on `.claude/skills/` and Gemini `BeforeTool`).
* **Reason for Rejection:** Parameterizing [doors.rs](../crates/srx-flow/src/doors.rs) and delegating `agents render|check` via `flow.rs` keeps one audited renderer.

### Alternative F: Compile `srx-flow` or Run `intake.yml` in GitHub Actions on Every `issues` Event

* **Pros:** Posts automatic `clarify` comments right after issue creation.
* **Cons:** Adds `25-120` seconds of Cargo latency per edit, adds an `issues: write` Actions surface, and creates public-repo concurrency DoS exposure.
* **Reason for Rejection:** Deferred until invalid public issues exceed a maintainer-defined weekly rate; native Issue Forms plus lazy `validate-intake` cost zero CI minutes at `v0.0.1`.

### Alternative G: Use Python (`fix_ops.py`) or `actions/github-script`

* **Pros:** Reuses external script logic directly.
* **Cons:** Violates [AGENTS.md](../AGENTS.md) Section 1, which forbids Python, Node, Ruby, Perl, and shell workflow scripts.
* **Reason for Rejection:** Workspace rules mandate pure-Rust automation.

### Alternative H: Require GitHub Project V2 Board State or Comment-Based Claim Leases

* **Pros:** Tracks workflow columns and multi-session ownership inside GitHub UI.
* **Cons:** Default `GITHUB_TOKEN` lacks org `project` scope; GitHub comments lack compare-and-swap, turning claim leases into a brittle distributed lock manager.
* **Reason for Rejection:** Single-word labels, native Issue Types, and `LABELED_EVENT` timestamps satisfy `v0.0.1` without extra GraphQL scopes or lock races.

### Alternative I: Wait Synchronously Inside `/fix` for Full `origin/main` CI

* **Pros:** Closes the issue in one `/fix` turn.
* **Cons:** Full 3-OS Rust, Android, and Apple CI runs `15-35` minutes and triggers agent turn timeouts.
* **Reason for Rejection:** Labeling `verifying` and closing once `origin/main` CI passes avoids `15-35`-minute turn blocks.

---

## Risks, Limits, and Mitigations

| Risk or Limit | Impact | Mitigation |
| :--- | :--- | :--- |
| Untrusted external fork RCE (`.cargo/config.toml`, `build.rs`, `rust-analyzer`) | Host compromise with live SSH/`gh` credentials | `pr inspect` is read-only (zero checkout, zero Cargo). Compilation runs only on GitHub Actions runners. |
| Large PR diff padding past LLM slice (`131,072` bytes / `40` files) | Hidden secrets, `BiDi`, or scripts bypass review | `Bucket D` scans and hashes the full diff up to `10` MiB; `131,072`-byte cap slices only LLM context. |
| `report.rs` email heuristics blocking PR diffs | Valid `Signed-off-by:` or author emails fail PR audit | Use `guard::redact_secrets` (high-confidence tokens + PGP fix) for PR diffs; keep email checks in `report.rs`. |
| GitHub `250`-commit PR cap or `30`-item timeline cap | Missed DCO defect or hidden older linked PR | Set `commits_truncated` / `timeline_truncated` flags and fail closed for human review. |
| GitHub `1,000`-result Search API ceiling | Starved issue queue on huge backlogs | Two-query fetch with server-side `-label:claimed -label:clarify` keeps active open queue well below `1,000`. |
| `gh` CLI version drift (`< 2.65.0`) or `AirgapLocal` outage | Broken `--type` / `issueType` queries | `srx-flow doctor` checks `gh >= 2.65.0`; `ci-status` maps offline outages to `AvailabilityHold` (`exit 2`). |
| `events.jsonl` schema collision or `.git` file in worktrees | Corrupted Refinery telemetry or IO errors | Reuse `queue::emit_event` writing to `worktree::common_git_dir(repo)/srx-flow/events.jsonl`. |
| `srx-flow` version skew in `prangri` / `shulni` | CLI flag mismatch across repos | `flow.rs` checks `srx-flow --version` against `MIN_SRX_FLOW_VERSION` and fails with exact `cargo install` text. |

---

## Non-Functional Requirements

### Security and Privacy

* **Fork execution boundary:** `pr inspect` never calls `git checkout`, `gh pr checkout`, `cargo`, or Git hooks.
* **Prompt-injection containment:** `pr inspect --diff` removes `BiDi` overrides, redacts matched secret substrings from emitted text, caps LLM diff slices at `131,072` bytes and `40` files, and lists all `sensitive_paths`.
* **Review TOCTOU pin:** `pr review` verifies live `headRefOid` and posts REST `commit_id: <40-hex>`.
* **Secret redaction (`K-INV-12`):** `guard::redact_secrets` adds `-----BEGIN PGP PRIVATE KEY BLOCK-----` and `sk-live-`; every `gh` stderr string in `issue.rs`, `pr.rs`, and `report.rs` passes through `guard::redact_secrets`.
* **Zero-dependency custody:** `srx-flow`, `srx-xtask`, `pn-xtask`, and `sn-xtask` keep empty or absent `[dependencies]` tables under sole `Apache-2.0` (`REUSE.toml` compliant).

### Performance and Quota Economics

* **Bounded GitHub API calls:** Two GraphQL/search calls per `issue fetch` page replace `15-30` per-issue REST calls.
* **Bounded LLM tokens:** `/land --reviewed-head <40-hex>` avoids re-running 4 duplicate EGM subagents (`11` -> `7`) on unchanged commits; `131,072`-byte LLM slice prevents lockfile bloat from exhausting context.
* **Zero CI intake cost:** Native Issue Forms and lazy validation add `0` seconds to GitHub Actions queues.

### Rollout, Backward Compatibility, and Rollback

* **Ordered rollout:** Execute five sequential phases (`Phase 0` org metadata -> `Phase 1` `sharbh` -> `Phase 2` `prangri` -> `Phase 3` `shulni` -> `Phase 4` `sharbh` submodule pointers).
* **Backward compatibility:** `validate-intake` accepts legacy `CLI / TUI` and `### Expected vs Actual Behavior` sections for open pre-migration issues. `worktree.rs` keeps `.srx-worktree.meta` lookup compatible with existing `sharbh-*` worktrees. `fetch --json` uses versioned schema `srx.issue.fetch/v1`.
* **Rollback:** Phases `1`–`4` revert through normal Git commits. Phase `0` reverts manually via `gh label` and GitHub Organization Issue Type settings.

---

## Open Questions

* **Question 1 (Org Pre-Flight):** Confirm via `gh api /orgs/SharbhDev/issue-types` that `Bug` and `Feature` exist for `sharbh`, `prangri`, and `shulni` before Phase 1.
* **Question 2 (Sequential ADR Slot):** Confirm whether parked TDD ADR lands before this fix ADR on `origin/main` (which currently ends at `ADR-0023`), locking the exact path `adr/0024-fix.md` or `adr/0025-fix.md` before Phase 1 commit.

---

## Additional Resources

* Parallel worktree and Refinery rules: [workflows.md](./workflows.md)
* Trinity Red-First TDD and UI testing plan: [testing.md](./testing.md)
* Sole `Apache-2.0`, DCO 1.1, and `main` custody policy: [0019-licensing.md](../adr/0019-licensing.md)

## Future Improvements

* **Automated external PR merge (post-`v0.1.0`):** Revisit `srx-flow pr merge` and any `ADR-0019` #6 update once external contributor PR volume exists, reconciling single-writer Refinery and `allowed_signers`.
* **`<10s` pure-Rust `intake.yml` workflow (post-`v0.1.0`):** Add an `issues`-triggered prebuilt/single-file `rustc` workflow if invalid public issues exceed a maintainer-defined weekly rate.
* **Optional local Project V2 sync:** Skip Project V2 updates and print a warning when `project` scope is absent.
* **Cross-Trinity `/report` unification:** Rename local gate-status `/report` in `prangri` and `shulni` to `/status` so `/report` files GitHub issues identically across all three repositories.

---

## Detailed Implementation Plan

### Phase 0: GitHub Organization Pre-Flight (Operational)

1. Run `gh api /orgs/SharbhDev/issue-types` and confirm `Bug` and `Feature` exist. Abort Phase 1 if either type is missing.
2. Run `gh label create <name> --repo SharbhDev/<repo> --force` for `claimed` (`#0E8A16`), `verifying` (`#FBCA04`), `clarify` (`#D93F0B`), and `blocked` (`#B60205`) across `sharbh`, `prangri`, and `shulni`.
3. Run `gh label delete under-review --repo SharbhDev/<repo> --yes` across all three repositories if present.

### Phase 1: `SharbhDev/sharbh` (Canonical `srx-flow`, Templates, Doors, Docs, and ADR)

#### 1. `crates/srx-flow/src/lock.rs` (Modify)

* **Type / Scope:** Pure-Rust std-only utility module.
* **Proposed Changes:**
  * Add `parse_rfc3339_epoch_secs(ts: &str) -> Result<u64, String>` beside `now_epoch_secs`.
  * Handle fractional seconds, timezone offsets (`Z`, `+HH:MM`, `-HH:MM`), century leap years (`2000`, `2100`), and clamp future timestamps to `0` age.

#### 2. `crates/srx-flow/src/lib.rs` (Modify)

* **Type / Scope:** Rust library root.
* **Proposed Changes:** Export `pub mod pr;`.

#### 3. `crates/srx-flow/src/guard.rs` (Modify)

* **Type / Scope:** Secret redaction and pre-flight doctor module.
* **Proposed Changes:**
  * Fix `redact_secrets` to match `-----BEGIN PGP PRIVATE KEY BLOCK-----` and `sk-live-`.
  * Add high-confidence credential scan helper `scan_credentials(text: &str) -> Vec<String>` backed by `redact_secrets` (no email or variable-name PII heuristics).
  * Extend `run_doctor` to check `gh >= 2.65.0`, `gh auth status`, presence of `claimed`/`verifying`/`clarify`/`blocked`, absence of `under-review`, and org Issue Types `Bug`/`Feature`. Return exit `0` on pass or offline `AirgapLocal` (`[warn]`), and exit `1` on failed checks.

#### 4. `crates/srx-flow/src/worktree.rs` and `crates/srx-flow/src/queue.rs` (Modify)

* **Type / Scope:** Worktree path management and Refinery queue.
* **Proposed Changes:**
  * Consolidate `is_bidi_override` in `worktree.rs` (blocking `U+200B..U+200D`, `U+FEFF`, and all BiDi controls) and reuse it from `issue.rs` and `pr.rs`.
  * Derive `<repo-prefix>` from the primary repository's `origin` remote name (fallback: sanitized lowercase directory basename).
  * Update `worktree_path_for` signature, its caller in `queue.rs`, and `queue::STAGE_WORKTREE_NAME` (`<repo-prefix>-refinery-stage`). Keep `.srx-worktree.meta` lookup compatible with existing `sharbh-*` worktrees.
  * Reuse `queue::emit_event` (writing to `common_git_dir(repo)/srx-flow/events.jsonl`) from `issue.rs` and `pr.rs` for mutating workflow events.

#### 5. `crates/srx-flow/src/issue.rs` (Modify)

* **Type / Scope:** Pure-Rust GitHub issue engine.
* **Proposed Changes:**
  * Rewrite `fetch_issues` with two read-only GraphQL/search queries emitting `srx.issue.fetch/v1` (`issueType`, `body`, `LABELED_EVENT`, `closedByPullRequestsReferences`, open `CROSS_REFERENCED_EVENT`/`CONNECTED_EVENT` PRs, PR `reviews(last: 10)`, `claim_stale`, `re_eligible`, `timeline_truncated`). Fail closed on non-empty GraphQL `"errors"`.
  * Fix `claim_issue`: resolve `"@me"` via `viewer { login }`, reject closed issues, enforce `claim_age_secs > 14400` on `--reclaim`, and strip `clarify`/`blocked`/`verifying`/`under-review` only when present in `current_labels`.
  * Add `validate_intake` (`srx.issue.intake/v1`): validate against static `sharbh`/`prangri`/`shulni` profiles in `report.rs`, accept legacy `CLI / TUI` and `Expected vs Actual Behavior`, enforce `MAX_BODY_BYTES = 65_536`, reject `under-review`, and exit `3` on `security_redirect`.
  * Fix `ci_status` and `close_issue`: query read-only GitHub compare, check-runs, and commit-status APIs (never `git fetch`); add `CiState::{ActionRequired, AvailabilityHold}`; require at least one non-skipped `SUCCESS`; support code classes (`fix`, `already-fixed`) and non-code classes (`working-as-designed`, `duplicate`, `wontfix`).
  * Return errors on `gh issue edit` failures, redact all `gh` stderr via `guard::redact_secrets`, and log events via `queue::emit_event`.

#### 6. `crates/srx-flow/src/pr.rs` (Create)

* **Type / Scope:** Pure-Rust read-only PR inspector and pinned review poster.
* **Proposed Changes:**
  * Add `inspect_pr` (`srx.pr.inspect/v1`): read-only GraphQL + `gh pr diff` (zero checkout, zero Cargo); validate DCO 1.1 on all commits up to `250` (`commits_truncated` fail-closed, full `BiDi` check, no scissors truncation); scan full diff up to `10` MiB using `report::sha256_hex`, `guard::scan_credentials`, `worktree::is_bidi_override`, `script_hits`, and `sensitive_paths` (both old and new rename paths); slice LLM diff to `131_072` bytes / `40` files (`diff_truncated`); redact matched secrets and `BiDi` from stdout.
  * Add `review_pr`: verify live `headRefOid == head_sha`, screen body with `guard::scan_credentials` and `BiDi` check, block self-review `approve`/`request-changes`, and post REST `repos/{owner}/{repo}/pulls/{n}/reviews` with `commit_id: <40-hex>`. Log via `queue::emit_event`.

#### 7. `crates/srx-flow/src/report.rs` (Modify)

* **Type / Scope:** Issue report validator, static profile table, and filer.
* **Proposed Changes:**
  * Define static `PROFILE_SURFACES` for `sharbh`, `prangri`, and `shulni` shared with `issue::validate_intake`.
  * Align `MAX_BODY_BYTES = 65_536` across `report.rs` and `issue.rs`, fix PGP block check in `scan_secret_residue`, redact `gh` stderr in `file_report` via `guard::redact_secrets`, and pass `--type Bug` or `--type Feature` (with GraphQL `createIssue` fallback).

#### 8. `crates/srx-flow/src/doors.rs` (Modify)

* **Type / Scope:** Canonical Core 6 agent door renderer.
* **Proposed Changes:**
  * Parameterize rule source path (`.agents/rules/<repo>.md`), projected rule paths (`.claude/rules/<repo>.md`, `.cursor/rules/<repo>.mdc`), hook commands from `.agents/hooks.yaml`, and `.claude/skills/` mirror plus orphan cleanup across `sharbh`, `prangri`, and `shulni`.

#### 9. `crates/srx-flow/src/main.rs` (Modify)

* **Type / Scope:** CLI dispatcher and ASD-STE100 help output.
* **Proposed Changes:**
  * Add `issue validate-intake`, `pr inspect`, `pr review`, and `--version`.
  * Add `--type`, `--stale-hours`, `--include-claimed`, `--include-clarify`, `--profile`, `--file`, `--diff`, `--max-diff-bytes`, `--event`, `--head-sha`, `--body`, `--target-repo`, and `--json` flags to their respective subcommands.

#### 10. `crates/srx-flow/tests/integration.rs` (Modify)

* **Type / Scope:** Unit and mock-`gh` integration tests.
* **Proposed Changes:**
  * Update `report_prepare_validate_secret_scan_and_offline_file` for native `type: Feature` and update `TempGitFixture` for `<repo-prefix>-<slug>` worktrees.
  * Add concrete tests: RFC-3339 leap years/offsets/future clamp; `claim_age_secs == 14400` fail vs `14401` pass; `@me` self-claim; closed issue reject; GraphQL error fail-closed; `fetch` >50 claimed items + `re_eligible`; `validate-intake` valid/invalid/legacy/`security_redirect` (`exit 3`); `ci_status` `skipped`-only fail/`action_required`/`AvailabilityHold`; `pr inspect` full-diff secret past `131_072` B, `commits_truncated`, renamed sensitive path, DCO fail, zero `git checkout`/`cargo` calls; `pr review` self-review block and REST `commit_id`; PGP/`sk-live-` redaction; `doors.rs` multi-repo render.

#### 11. `crates/srx-xtask/src/validate.rs` (Modify)

* **Type / Scope:** Workspace script-policy validator.
* **Proposed Changes:**
  * Reject `.py`, `.js`, `.mjs`, `.cjs`, `.ts`, `.sh`, `.bash`, `.ps1`, `.rb`, `.pl`, `.php` under `.github/` with symlink-skip and `MAX_WALK_DEPTH = 64`.
  * Reject `python`, `python3`, `node`, `ruby`, `perl`, `php`, and `actions/github-script` inside `.github/workflows/*.{yml,yaml}` `run:`/`uses:` values (ignoring comments and keys like `python-version:`/`node-version:`). Add unit tests.

#### 12. `.github/ISSUE_TEMPLATE/` and `.github/PULL_REQUEST_TEMPLATE.md` in `sharbh` (Modify)

* **Files:** `.github/ISSUE_TEMPLATE/config.yml`, `.github/ISSUE_TEMPLATE/bug.yml`, `.github/ISSUE_TEMPLATE/feature.yml`, `.github/ISSUE_TEMPLATE/dossier.yml`, `.github/PULL_REQUEST_TEMPLATE.md`.
* **Proposed Changes:**
  * Update `bug.yml` (`type: Bug`, drop legacy `labels: ["bug"]`, add `surface` and `symptom_kind` dropdowns with `crash`, `wrong-result`, `regression`, `doc-or-spec-defect`, split `Expected Behavior` and `Actual Behavior`).
  * Update `feature.yml` (`type: Feature`, drop `labels: ["enhancement"]`, add `surface`).
  * Update `config.yml` (`six surfaces` copy fix) and `dossier.yml` (`research` only).
  * Update `PULL_REQUEST_TEMPLATE.md` to use `Refs #<issue>` instead of `Fixes #<issue>`.

#### 13. `.agents/doors/` and Core 6 Rendered Projections in `sharbh` (Modify)

* **Canonical Sources:** `.agents/doors/fix.md` (`<= 2,800 B`), `.agents/doors/triage.md`, `.agents/doors/review.md` (read-only), `.agents/doors/land.md` (`--reviewed-head <40-hex>`, `<repo-prefix>-<slug>`).
* **Generated Files (via `SRX_NO_PREBUILT=1 cargo xtask flow agents render`):** `AGENTS.md`, `GEMINI.md`, `.claude/rules/sharbh.md`, `.cursor/rules/sharbh.mdc`, `.claude/commands/{fix,triage,review,land}.md`, `.gemini/commands/{fix,triage,review,land}.toml`, `.opencode/commands/{fix,triage,review,land}.md`, `.cursor/commands/{fix,triage,review,land}.md`, `.agents/skills/{fix,triage,review,land}/SKILL.md`, `.agents/skills/{fix,triage,review,land}/agents/openai.yaml`, `.claude/skills/*/SKILL.md`, `.claude/settings.json`, `.gemini/settings.json`, `.codex/hooks.json`, `.cursor/hooks.json`.

#### 14. Governance Docs, Glossary, and ADR in `sharbh` (Create / Modify)

* **Files:**
  * `design/fix.md` (Create — this document) and `design/README.md` (Modify — add `[fix.md](./fix.md)` row).
  * `design/workflows.md` (Modify — update door table rows for `/fix`, `/triage`, `/review`, `/land`).
  * `CONTRIBUTING.md` (Modify — update `"Nine command templates"` to exact `12` canonical doors).
  * `.srx/ste-glossary.toml` (Modify — add `AdeSpanEvent`, `DcoTrailer`, `ForgeProvider`, `IssueType`, `LinkedPr`, `RedFirstGate`, `SymptomKind`).
  * `adr/0024-fix.md` (Create — or `adr/0025-fix.md` if parked TDD ADR lands first on `origin/main`) and `adr/README.md` (Modify — run `docs sync` and update `Decision Summary` and `Dependency Map` tables).

* **Phase 1 Install Checkpoint:** Run `cargo install --path crates/srx-flow --locked --force --root ~/.local` before executing Phases 2 and 3.

### Phase 2: `SharbhDev/prangri` (Independent Repository)

#### 15. `prangri/crates/pn-xtask/src/flow.rs` (Create), `lib.rs`, `main.rs`, and `agents.rs` (Modify)

* **Type / Scope:** Pure-Rust `srx-flow` dispatcher (`pn-xtask`).
* **Proposed Changes:**
  * Create `flow.rs` resolving `$SRX_FLOW_BIN` (regular non-symlink) -> `~/.local/bin/srx-flow` -> `~/.cargo/bin/srx-flow`, checking `srx-flow --version >= MIN_SRX_FLOW_VERSION`, and forwarding `--repo <root>` safely only on subcommands that accept it.
  * Wire `("flow", _)` and delegate `("agents", "render" | "check")` in `main.rs` via `flow.rs`; remove duplicated renderer code from `agents.rs`. Add unit tests for lookup, version check, and `--repo` forwarding.

#### 16. `prangri/.github/ISSUE_TEMPLATE/` and `PULL_REQUEST_TEMPLATE.md` (Create / Modify / Delete)

* **Files:** Create `bug.yml`, `feature.yml`, `dossier.yml`; Modify `config.yml` and `PULL_REQUEST_TEMPLATE.md` (`Refs #n`); Delete `bug_report.md` and `feature_request.md`.
* **Proposed Changes:** Align forms on `type: Bug` / `type: Feature`, Prangri `surface` dropdown, and four web `symptom_kind` values (`crash`, `wrong-result`, `regression`, `doc-or-spec-defect`).

#### 17. `prangri/.agents/`, Rendered Projections, and `prangri/design/workflows.md` (Modify)

* **Files:** `prangri/.agents/hooks.yaml`, `prangri/.agents/doors/{fix.md,triage.md,review.md,land.md}`, all regenerated Core 6 projections across all 13 `prangri` doors (`AGENTS.md`, `GEMINI.md`, `.claude/**`, `.gemini/**`, `.opencode/**`, `.cursor/**`, `.codex/**`, `.agents/skills/**`), and `prangri/design/workflows.md`.
* **Proposed Changes:** Align `hooks.yaml` to `doors.rs`, upgrade the four doors (`<= 3,500 B`, keep local `/report` door), keep `prangri/.agents/rules/prangri.md` and `prangri/design/workflows.md` free of `BANNED_WORKFLOW_TOKENS`, add HTTPS link `https://github.com/SharbhDev/sharbh/blob/main/design/fix.md` in `prangri/design/workflows.md` (with standardized ASD-STE100 header), and run `cargo xtask agents render`.

### Phase 3: `SharbhDev/shulni` (Independent Repository)

#### 18. `shulni/crates/sn-xtask/src/flow.rs` (Create), `lib.rs`, `main.rs`, and `agents.rs` (Modify)

* **Type / Scope:** Pure-Rust `srx-flow` dispatcher (`sn-xtask`).
* **Proposed Changes:** Mirror `pn-xtask/src/flow.rs` with `"flow"` and `"agents"` match arms in `main.rs`, remove duplicated renderer code from `agents.rs`, and add unit tests.

#### 19. `shulni/.github/ISSUE_TEMPLATE/` and `PULL_REQUEST_TEMPLATE.md` (Create)

* **Files:** Create `shulni/.github/ISSUE_TEMPLATE/{config.yml,bug.yml,feature.yml,dossier.yml}` and `shulni/.github/PULL_REQUEST_TEMPLATE.md`.
* **Proposed Changes:** Align forms on `type: Bug` / `type: Feature`, Shulni `surface` dropdown, and four web `symptom_kind` values (`crash`, `wrong-result`, `regression`, `doc-or-spec-defect`). In `PULL_REQUEST_TEMPLATE.md`, require `Refs #n`, DCO 1.1, sole `Apache-2.0` (`WITH LLVM-exception` strictly for `crates/sn-base`), and ASD-STE100 checks.

#### 20. `shulni/.agents/`, Rendered Projections, and `shulni/design/workflows.md` (Modify)

* **Files:** `shulni/.agents/hooks.yaml`, `shulni/.agents/doors/{fix.md,triage.md,review.md,land.md}`, regenerated Core 6 projections (`AGENTS.md`, `GEMINI.md`, `.claude/**`, `.gemini/**`, `.opencode/**`, `.cursor/**`, `.codex/**`, `.agents/skills/**`), and `shulni/design/workflows.md`.
* **Proposed Changes:** Align `hooks.yaml`, upgrade the four doors (`<= 3,500 B`, keep local `/report` door), add HTTPS link `https://github.com/SharbhDev/sharbh/blob/main/design/fix.md` in `shulni/design/workflows.md` (with standardized ASD-STE100 header), and run `cargo xtask agents render`.

### Phase 4: `SharbhDev/sharbh` (Submodule Pointer Sync)

#### 21. `prangri` and `shulni` Submodule Gitlinks in `SharbhDev/sharbh` (Modify)

* **Type / Scope:** Submodule pointer update.
* **Proposed Changes:** Advance `prangri` and `shulni` submodule gitlinks in one SSH-signed atomic commit after Phases 2 and 3 pass CI.

### Verification Plan

* **Format and Static Analysis (`sharbh`, `prangri`, `shulni`):**
  * Run `cargo fmt --manifest-path crates/srx-flow/Cargo.toml -- --check` and `cargo clippy --manifest-path crates/srx-flow/Cargo.toml --all-targets -- -D warnings`.
  * Run `cargo fmt --manifest-path crates/srx-xtask/Cargo.toml -- --check` and `cargo clippy --manifest-path crates/srx-xtask/Cargo.toml --all-targets -- -D warnings`.
  * Run `cargo fmt` and `cargo clippy --all-targets -- -D warnings` on `crates/pn-xtask/Cargo.toml` (in `prangri`) and `crates/sn-xtask/Cargo.toml` (in `shulni`).
  * Confirm absent or empty `[dependencies]` in `srx-flow`, `srx-xtask`, `pn-xtask`, and `sn-xtask` `Cargo.toml`.
* **Unit and Integration Tests (Red-First):**
  * Run `cargo test --manifest-path crates/srx-flow/Cargo.toml` and confirm all mock-`gh`, `lock`, `guard`, `worktree`, `queue`, `issue`, `pr`, `report`, and `doors` tests pass.
  * Run `cargo test --manifest-path crates/srx-xtask/Cargo.toml`, `crates/pn-xtask/Cargo.toml`, and `crates/sn-xtask/Cargo.toml`.
* **Repository Pre-Commit, Governance, and License Gates:**
  * In `sharbh`: run `SRX_NO_PREBUILT=1 cargo xtask docs check`, `cargo xtask track check`, `cargo xtask backlog check`, `SRX_NO_PREBUILT=1 cargo xtask flow agents check`, `cargo xtask validate`, `cargo xtask research check --strict`, and `reuse lint`.
  * In `prangri`: run `cargo xtask docs check`, `cargo xtask agents check`, `cargo xtask gates check`, `cargo xtask plan check`, `cargo xtask changelog check`, `cargo xtask abi check`, `cargo xtask sbom --check`, and `reuse lint`.
  * In `shulni`: run `cargo xtask docs check`, `cargo xtask agents check`, `cargo xtask gates check`, `cargo xtask plan check`, `cargo xtask changelog check`, and `reuse lint`.
* **Dry-Run End-to-End Checks (Online or Mocked Offline):**
  * Run `cargo xtask flow doctor` in all three repositories.
  * Run `cargo xtask flow issue fetch --json` and `cargo xtask flow issue validate-intake --file crates/srx-flow/tests/fixtures/valid_bug.json --profile <repo>` across all three profiles.
  * Run `cargo xtask flow pr inspect <n> --diff --json` on an open PR and confirm `git status --porcelain` stays empty.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | Repository-level issue resolution grounds the `/fix` workflow and Red-First verification loop. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test overfitting motivates deterministic `Bucket D` checks and independent PR review gates. |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657v3) | `threat` | [orchestration](../research/orchestration.md) | Multi-agent failure modes justify cold EGM reviews and keeping `Bucket D` above `Bucket N`. |

---

<!-- Provenance: Initial structural draft from EGM. -->

*Drafted with EGM*