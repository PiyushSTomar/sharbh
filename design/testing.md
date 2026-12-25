# Trinity TDD, Security Hardening, and Defect-Prevention Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed Amendment to Accepted [ADR-0026](../adr/0026-tdd.md) (Phase 0 complete; Phases 1–4 planned)
* **Date:** 2026-12-25
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

---

## Overview

This document revises `./testing.md` in place and defines a phased defect-prevention and test-driven development (TDD) architecture across `sharbh` (`44` workspace members plus `14` excluded first-party crates), `prangri`, and `shulni`. It amends accepted [ADR-0026](../adr/0026-tdd.md) via proposed `adr/0027-testing.md` (`prangri/adr/0008-testing.md` and `shulni/adr/0008-testing.md` remain the companion submodule slots).

Four defect classes drive bug reports and pull-request churn:
1. Security, I/O, and boundary gaps (`O_NOFOLLOW`, `O_NONBLOCK`, `fstat`, `0600` file modes, input bounds, and constant-time digest checks).
2. Functional regressions and broken invariants in core crates.
3. Stubbed or untested UI and surface flows across `srx-ui`, `srx-tui`, `srx-web`, the three arcades, `prangri`, and `shulni`.
4. Agent-written tests that pass trivially or exercise stubs instead of real behavior.

These defects enter through four paths: autonomous agent sessions (`/ship`, `/fix`, and direct `main` landings), GitHub pull requests, direct human pushes to `main`, and parallel `Refinery` worktree waves.

This design prevents defects at the earliest cheap boundary. It reuses `srx-sys`, `clippy.toml`, and `srx-verify` instead of adding duplicate engines or overloading `srx-lint`. It preserves [ADR-0019](../adr/0019-licensing.md) Decision #6 and [ADR-0024](../adr/0024-fix.md) Decision #3 unchanged: pull requests stay strictly for external contributors, while maintainer, agent, and `Refinery` commits pass Linux `CiTier 1` and `tdd-replay` on the staging branch (`refs/heads/refinery/verified`) before SSH-signed `/promote` fast-forwards `origin/main`.

All three repositories keep sole `Apache-2.0` licensing (`sn-base` adds `LLVM-exception`) and independent `std`-only `xtask` crates with zero cross-repository runtime crate dependencies.

### Glossary

* **`adversarial test template`:** A structured checklist or test scaffold stored outside agent doors that enumerates boundary inputs, symlink/TOCTOU attacks, `0600` mode checks, Unicode/RTL inputs, concurrency races, and `proptest` seeds for a target crate tier.
* **`AirgapLocal`:** An offline execution profile with zero network access and cached dependencies only.
* **`assertion-drop`:** A net decrease in effective test checks (or replacement with tautologies such as `assert!(true)` or `assert_eq!(x, x)`) inside modified test files, evaluated by `srx-verify` scanners rather than raw text line counts alone.
* **`behavior change`:** Any modification to observable return values, error variants, side effects, file modes, IPC wire frames, CLI outputs, panic conditions, or documented invariants.
* **`CiTier 1`:** Path-scoped, Linux-first pull-request and `refinery/verified` staging checks budgeted at `<= 4 min` p95 per shard and `< 5 min` total wall-clock time.
* **`CiTier 2`:** Asynchronous nightly, post-merge, or release-candidate checks, including mutation testing via `cargo-mutants` (`VerifyLane::Lane2`, `V-INV-19`) and deferred cross-OS or software-GPU checks.
* **`crate tier`:** Risk classification for `sharbh`'s `58` first-party crates:
  * **`Tier 1`:** Runtime, daemon, security, policy, IPC, and real-surface crates that require external `tests/*.rs` Red-First oracles (`srx`, `srxd`, `srx-ui`, `srx-tui`, `srx-web`, `srx-sandbox`, `srx-pty`, `srx-policy`, `srx-store`, `srx-agent`, `srx-collab`, `srx-mcp`, `srx-relay`, `srx-proto`, `srx-sys`, plus `prangri`/`shulni` runtime suites).
  * **`Tier 2`:** `*-sys` FFI wrappers, static/docs/brand/tooling crates (`srx-docgen`, `srx-dossier`, `srx-font`, `srx-icons`, `srx-pitch`, `srx-site`, `srx-track`, `srx-xtask`), and pure math helpers with zero `fs`, `net`, `process`, or `unsafe` code, where inline `#[cfg(test)]` tests are allowed.
* **`K-INV-15`:** The surface-crate dependency wall enforced by `crates/srx-xtask/src/gui.rs` that blocks forbidden async, HTTP, TLS, and test-support crates from production surface builds.
* **`MAX_DOOR_BYTES`:** The `3,500`-byte cap (`crates/srx-flow/src/doors.rs:100`) on each `.agents/doors/*.md` prompt file (`ADR-0024` caps `/fix` at `<= 2,800 B`).
* **`pure refactor`:** A code change that preserves all observable outputs, error variants, side effects, public schemas, and documented invariants while leaving existing `tests/*.rs` untouched.
* **`real-surface oracle`:** A test that executes the actual runtime boundary instead of a stub backend: `VisualTestContext` for `srx-ui`, `TestBackend` plus Unix PTY `AlacrittyVtBackend` for `srx-tui`, headless Chromium CSP/WebGL2 checks for `srx-web` and arcades, `OverlayDispatcher` hit-tests for `prangri`, `sn_diff.rs` for `shulni`, and real IPC/file/sandbox boundaries for `Tier 1` non-UI crates.
* **`Red-Compile`:** A bounded compile failure on `BASE_SHA + ΔT` accepted only for compiler codes (`E0425`, `E0432`, `E0599`, `E0609`, `E0616`) that reference newly added `pub` items in `HEAD`'s `src/` diff.
* **`Refactor-Only`:** A maintainer-reviewed classification indicating a `pure refactor` (`ΔP != ∅`, `ΔT == ∅`) whose unchanged `tests/*.rs` suite passes with zero dropped assertions or added `#[ignore]` markers.
* **`Refinery`:** The parallel worktree queue and wave-promotion flow defined in [workflows.md](./workflows.md).
* **`unverified main landing`:** Any commit on `refs/heads/main` whose exact commit SHA lacked green required `CiTier 1` checks (either on an external pull request or on `refinery/verified`), flagged by post-push audit on `main`.

## The Problem

Phase 0 desktop fixes and accepted [ADR-0026](../adr/0026-tdd.md) (`7678319b`) already landed on `origin/main`:
* `crates/srx-ui/Cargo.toml:25,48` defines `gpui-headless` and `proptest.workspace = true`.
* `crates/srx-ui/src/lib.rs:10-13` gates `gpui` and `gpui_app` on `any(feature = "gpui-native", feature = "gpui-headless")`.
* `crates/srx-ui/tests/gpui_headless_e2e.rs` exists with click-isolation and IME tests.
* `crates/srx-ui/src/gpui/palette.rs:114` (`palette-card`) and `crates/srx-ui/src/gpui/code.rs:99` (`code-tab-close-{rel}`) already call `cx.stop_propagation()`.
* `crates/srx-xtask/src/gui.rs:265-282` (`check_gpui_native_features_text`) already rejects `test-support` inside `srx-ui[gpui-native]`.

Four active root causes remain outside accepted [ADR-0026](../adr/0026-tdd.md) (which also kept stale references to `shulni/adr/0007-testing.md` — occupied by accepted `shulni/adr/0007-seam-contracts.md` — and `DeterministicMutationRunner`):

1. **Unverified direct `main` pushes and prose-only TDD.**
   `.agents/doors/land.md` and `.agents/doors/ship.md` push straight to `origin/main` without waiting for Linux staging CI.
   `crates/srx-flow/src/guard.rs:435-483` (`check_pre_push`) permits unverified fast-forward pushes to `refs/heads/main` while blocking `refs/heads/refinery/*` pushes (`guard.rs:450-458`).
   External pull requests have no `tdd-replay` check.
   `eval_hook_guard` (`guard.rs:212-254`) is explicitly best-effort UX hygiene and never claims fail-closed security.
   `crates/srx-xtask/src/hook.rs` runs zero code tests in `pre-commit` or `pre-push`.
   `.agents/doors/fix.md` asks for Red-First tests only in prose, and `.agents/doors/ship.md` (`3,433 B`, leaving `67 B` under `MAX_DOOR_BYTES = 3500`) does not mandate Red-First.

2. **Live CI and multi-crate configuration blind spots.**
   `.github/workflows/ci.yml:356-357` runs `gpui-headless` clippy and `gpui_headless_e2e` only inside `if: matrix.os == 'macos-latest'`, while private pull requests run only `ubuntu-latest` (`ci.yml:29`).
   `ci.yml` runs workspace checks sequentially in one job and duplicates `K-INV-15` in inline bash that drifted from `crates/srx-xtask/src/gui.rs` (omitting `postage` and `futures-concurrency`).
   `deny.toml` checks in `ci.yml` skip `srx-ui --features gpui-headless` and excluded crates such as `srx-arcade*` and `srx-island*`.
   `track-b-sn` keeps `continue-on-error: true` (`.github/workflows/ci.yml:462-465`).
   Root `Cargo.toml` covers `44` workspace members, leaving `14` excluded standalone first-party crates (`58` total), `prangri`, and `shulni` outside root `[workspace.lints]` and any future root `clippy.toml`.

3. **Class 1 security, I/O, and constant-time defects rely on memory instead of types and lints.**
   No root `clippy.toml` exists today to ban unsafe raw `fs`, path, or mode calls via `disallowed-methods`.
   `clippy::disallowed_methods` cannot catch non-constant-time binary `==` / `!=` comparisons on digests or tokens, so type-level wrappers omitting `PartialEq`/`Eq` are required.
   `crates/srx-sys` already provides `ConfinedDir`, `NativeFs` (`openat`, `O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC`, `fstat`, atomic writes), and `AdvisoryFileLock`, yet `crates/srx-verify/src/main.rs:125-272` and `crates/srx-verify/src/lanes.rs:28-52` duplicate raw `O_NOFOLLOW` helpers inline.

4. **Unwired anti-cheat scanners and incomplete surface oracles.**
   `crates/srx-verify` already implements `StructuralAssertionScanner`, `compute_file_assertion_delta` (with a line-prefix defect in `is_real_assertion_line` at `lanes.rs:403-409`), `evaluate_assertion_balance`, and `evaluate_bug_refutation` (`V-INV-21`), but none are exposed as CLI subcommands.
   `DeterministicMutationRunner` (`crates/srx-verify/src/lanes.rs:947-1051`) is an in-memory line-based text replacer with a caller-supplied closure; it does not parse Rust AST or execute `cargo test`.
   `crates/srx-tui/Cargo.toml` lacks `srx-pty` and `srx-pty-sys` in `[dev-dependencies]`, `crates/srx-xtask/src/cdp.rs` does not exist yet to verify `srx-web` CSP headers and WebGL2 arcades, and `prangri/.github/workflows/ci.yml:75` still hardcodes `SHULNI_SHA`.

## Goals

* **External-only PRs plus CI-gated staging promotion:** Block all non-maintainer direct pushes to `main` via GitHub ruleset so external contributors strictly use pull requests gated by `CiTier 1` and `tdd-replay`. Route maintainer, agent, and `Refinery` commits through the CI-gated staging branch (`refs/heads/refinery/verified`), verify green checks for that exact commit SHA inside `.githooks/pre-push` before SSH-signed `/promote` fast-forwards `origin/main`, and run a post-push CI audit on `main` to flag any `--no-verify` bypass (target: `0` unverified `main` landings; server-side GitHub rulesets cannot physically block a maintainer SSH key using `--no-verify`).
* **Proactive Class 1 prevention:** Reuse `srx-sys`, add constant-time newtypes (`subtle::ConstantTimeEq` + `zeroize::ZeroizeOnDrop`), remove duplicate `O_NOFOLLOW` helpers in `srx-verify`, and enforce a shrink-only `clippy.toml` baseline ratchet across all `44` workspace members, `14` excluded crates, `prangri`, and `shulni`.
* **Close live CI blind spots:** Run `gpui-headless` and `cargo deny` on Linux (`ubuntu-latest`) pull requests and staging runs, consolidate bash `K-INV-15` into `srx-xtask/src/gui.rs`, cover excluded crates in `deny.toml`, add `srx-tui` real-PTY smoke tests, add a single `std`-only `crates/srx-xtask/src/cdp.rs` runner (starting with static `--dump-dom` and CSP checks), and remove `continue-on-error: true` from `track-b-sn` after `14` consecutive green runs.
* **Tier-1 Red-First replay without duplication:** Fix and expose existing `srx-verify` anti-cheat and refutation checks via CLI; deploy a thin `std`-only `crates/srx-xtask/src/tdd.rs` runner calling `srx-verify` for `Tier 1` crates, keyed by change type (`fix:`, `feat:`, `refactor:`) and hardened against untrusted PR execution.
* **Fast budgets and usable diagnostics:** Keep local checks under `30 s`, each `CiTier 1` shard at `<= 4 min` p95, and total staging/PR wall-clock time under `5 min`. Emit one `< 20`-line `[LAYER:CODE]` failure envelope ordered cheapest-to-slowest, with an exact fix pointer and one reproduction command.
* **Door hygiene and offline parity:** Keep adversarial test templates outside `.agents/doors/{ship,fix}.md` (preserving `MAX_DOOR_BYTES = 3500` and `/fix <= 2,800 B`), and provide an `--offline` `AirgapLocal` command that stages verified work on `queue/local` and emits `blocked_missing_prereq` when caches are absent.
* **Normalized quality outcome:** Freeze a `30`-to-`60`-day pre-rollout baseline and reduce the escaped defect rate per `100` merged landings and per `10k` non-doc LOC by `>= 70%` over a `60`-to-`90`-day rolling window, alongside reopened `Bug` timeline rate and guardrail metrics (landing lead time, CI p95, and revert rate).

## Non-Goals

* Do not amend [ADR-0019](../adr/0019-licensing.md) Decision #6 or [ADR-0024](../adr/0024-fix.md) Decision #3.
* Do not require GitHub pull requests or `web-flow` merge commits for maintainer, agent, or `Refinery` commits.
* Do not depend on GitHub Merge Queues (`merge_group:`).
* Do not run mutation testing inside synchronous PR-blocking or staging `CiTier 1` (run external `cargo-mutants` nightly or on opt-in labels feeding `srx-verify lane2 --mutation-json`).
* Do not build an automated `new pub item has behavioral test` AST checker in `std`-only `srx-xtask`.
* Do not require external `tests/*.rs` Red-First replay for `Tier 2` crates (`*-sys`, static/docs/brand/tooling crates, and pure math helpers with zero `fs`, `net`, `process`, or `unsafe`).
* Do not overload `srx-lint` with Rust static analysis (`srx-lint` remains strictly the ASD-STE100 Markdown prose linter).
* Do not duplicate `srx-sys` safe I/O helpers or `srx-verify` anti-cheat scanners inside `srx-xtask`.
* Do not embed full adversarial test templates inline inside `.agents/doors/{ship,fix}.md`.
* Do not add Node.js, Playwright, `chromiumoxide`, whole-screen reference PNG diffs, or shared cross-repository runtime crates across `sharbh`, `prangri`, and `shulni`.
* Do not claim that `eval_hook_guard` or client-side Git hooks provide fail-closed security boundaries.

## Open Questions

* **Question 1 (Phase 0 Linux build gate):** Does `crates/srx-ui` with `--features gpui-headless` compile cleanly on `ubuntu-latest` without native display libraries, and do all transitive crates pass `cargo deny check --config deny.toml --features srx-ui/gpui-headless`? If either fails, isolate headless tests in an excluded `crates/srx-ui-harness` crate.
* **Question 2 (Phase 0 replay timing gate):** What are the measured cold and warm wall-clock timings for `BASE_SHA + ΔT` replay on `srx-ui`, `srxd`, and `srx-proto` on `ubuntu-latest`? Use those numbers to size read-only build caching (`sccache` or target seeding) before flipping `TDD_GATE_MODE=enforce`.

## Critical User Journeys (CUJs)

### CUJ 1: Maintainer or Agent Fixes a `Tier 1` Bug Red-First via `refinery/verified`

* **Given:** The maintainer or an autonomous agent fixes a bug in a `Tier 1` crate (for example, `srxd`, `srx-collab`, or `srx-ui`) inside a dedicated worktree.
* **When:** They add a failing external test in `tests/*.rs`, apply the minimal fix using `srx-sys` helpers and constant-time newtypes, run the fast local check (`< 30 s`), sign and push the commit to `refs/heads/refinery/verified`, wait for green `CiTier 1` and `tdd-replay`, and run `/promote`.
* **Then:** `.githooks/pre-push` confirms green staging CI check runs for that exact commit SHA before fast-forwarding `origin/main` with zero `web-flow` commits and zero PR round-trip.

### CUJ 2: External Contributor PR or Staging Push Blocked by Defect Gates

* **Given:** An external contributor opens a PR, or a `refinery/verified` push introduces a raw `std::fs::write` outside `srx-sys`, deletes assertions, adds `#[ignore]`, uses `assert!(true)`, or submits a `tests/*.rs` bug-fix test that passes on `BASE_SHA`.
* **When:** `CiTier 1` runs ordered checks from cheapest to slowest.
* **Then:** The earliest failing gate stops the PR merge or `/promote`, prints a `< 20`-line `[LAYER:CODE]` report naming the exact file, rule, fix pointer, and one copy-paste reproduction command, and agents halt after `2` consecutive failures on the same gate code.

### CUJ 3: Land a `pure refactor` or `Tier 2` Helper Without Artificial `pub` Bloat

* **Given:** A contributor refactors internal code in a `Tier 1` crate (`ΔP != ∅`, `ΔT == ∅`) or fixes a pure math helper inside a `Tier 2` crate.
* **When:** They classify the change as `refactor:` (leaving `tests/*.rs` untouched with zero public schema or error-code changes) or add an inline `#[cfg(test)]` test in the `Tier 2` crate.
* **Then:** CI verifies existing `tests/*.rs` pass unchanged (zero dropped assertions or added `#[ignore]`), requires zero fake `pub` exports, and completes within `< 5 min`.

### CUJ 4: Parallel `Refinery` Wave and `AirgapLocal` Offline Staging

* **Given:** Multiple autonomous worker branches run in parallel under `Refinery`, or the maintainer works offline under `AirgapLocal`.
* **When:** Each worker runs `tdd-replay` on its own branch before wave consolidation onto `refs/heads/refinery/verified`, or offline work runs `cargo xtask check --offline --base <sha>` and stages verified commits on `queue/local`.
* **Then:** One valid Red-First test in Task 1 cannot mask four weak tests in Tasks 2–5. Offline runs report `passed`, `failed`, or `blocked_missing_prereq` per rule without pushing to unverified `main`; once online, `queue/local` pushes to `refs/heads/refinery/verified`, waits for green `CiTier 1`, and promotes linearly via SSH-signed `/promote`.

### CUJ 5: Triage a Real-Surface Regression Under 2 Minutes

* **Given:** An external PR or `refinery/verified` push breaks `srx-ui` layout/IME, `srx-tui` cell clipping or PTY output, `srx-web` CSP headers, an arcade WebGL2 frame, `prangri` `OverlayDispatcher` hit-tests, or `shulni` `sn_diff.rs` differential checks.
* **When:** Only the path-scoped Linux `CiTier 1` shard executes.
* **Then:** The failing shard prints a `< 20`-line `[T1:*]` counterexample, saves diagnostics under `target/ui-artifacts/<surface>/<test-id>/`, and prints one reproduction command.

## Technical Plan (Architecture)

```mermaid
flowchart LR
    EXT["External Contributor PR"] --> CI["Linux CiTier 1 Shards"]
    DEV["Maintainer, Agent, or Refinery Wave"] --> STG["refs/heads/refinery/verified"]
    AIR["AirgapLocal queue/local"] --> STG
    STG --> CI
    CI -->|"Green on exact SHA"| PROMOTE["SSH-signed /promote + pre-push SHA check"]
    EXT_OK["Rebased + SSH-signed locally"] --> PROMOTE
    CI -->|"Fail"| REPORT["Counterexample under 20 lines"]
    PROMOTE --> MAIN["origin/main (linear SSH-signed)"]
    MAIN --> AUDIT["Post-push audit flags bypassed SHAs"]
    MAIN --> LANE2["Nightly CiTier 2 (cargo-mutants to lane2)"]
```

### 1. Landing Boundary, Rulesets, and Honest Local Hygiene

This design preserves [ADR-0019](../adr/0019-licensing.md) Decision #6 and [ADR-0024](../adr/0024-fix.md) Decision #3 unchanged. Pull requests stay strictly for external contributors.

* **External contributor PRs:** A GitHub ruleset on `refs/heads/main` blocks all non-maintainer direct pushes. External contributors open pull requests that run `CiTier 1` and `tdd-replay` after maintainer approval for first-time or untrusted forks. After approval, the maintainer rebases and SSH-signs commits locally (zero `web-flow` commits).
* **Maintainer, agent, and `Refinery` path (`refs/heads/refinery/verified`):**
  * Update `crates/srx-flow/src/guard.rs:450-458` (`check_pre_push`): keep `refs/refinery/staging/*` blocked from remote push (unsigned worker branches stay local), and permit SSH-signed candidate pushes to `refs/heads/refinery/verified`.
  * Run `tdd-replay` on each worker branch *before* `Refinery` squashes tasks into one wave commit, so one valid Red-First test in Task 1 cannot mask four tautological tasks in Tasks 2–5.
  * When `refs/heads/refinery/verified` receives a push, GitHub Actions runs path-scoped `CiTier 1` shards and `tdd-replay` against that exact commit SHA.
  * Extend `check_pre_push` (`guard.rs:435-483`) so fast-forward pushes to `refs/heads/main` query GitHub check runs for `local_oid` (via the existing `gh` adapter pattern in `srx-flow`) and refuse promotion unless every required `CiTier 1` check is green on that exact SHA.
  * Add a lightweight post-push CI job on `push: branches: [main]` that audits the landed commit SHA and opens a tracking alert if a maintainer `--no-verify` push bypassed green `refinery/verified` or PR checks.
* **`AirgapLocal` offline profile:**
  * Add `cargo xtask check --offline --base <sha>`, invoking `cargo` with `--offline --locked`.
  * Report each rule as `passed`, `failed`, or `blocked_missing_prereq` when caches are absent.
  * Stage verified offline commits on local `queue/local`, never directly on unverified `main`. When online, push `queue/local` to `refs/heads/refinery/verified` and promote after green `CiTier 1`.
* **Local hook boundaries:** Keep `eval_hook_guard` (`guard.rs:212-254`) documented strictly as best-effort checkout isolation. Keep `pre-commit` fast (`< 30 s`, docs/agents/metadata only; preserve `SRX_WORKER=1` skip for `Refinery`).

### 2. Class 1 Security, I/O, and Constant-Time Hardening

Prevent Class 1 defects before tests run by enforcing types and static bans across `44` workspace members, `14` excluded standalone crates, `prangri`, and `shulni`.

* **Reuse `crates/srx-sys` (no new helper crate):**
  * Existing `ConfinedDir`, `NativeFs` (`openat`, `O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC`, `fstat`, `write_atomic_under`, `write_atomic_batch_under`), and `AdvisoryFileLock` remain the single safe I/O layer for all `44` workspace crates.
  * Add missing `Mode0600` and bounded-read helpers inside `crates/srx-sys/src/fs.rs` where call sites currently hand-roll flags.
  * Add a `SecretDigest` (or `SecretBytes`) newtype backed by `subtle::ConstantTimeEq` and `zeroize::ZeroizeOnDrop` (both already in `[workspace.dependencies]`). Omit `PartialEq` and `Eq`; expose only `ct_eq(&self, other: &Self) -> bool`.
  * Delete duplicated raw `O_NOFOLLOW`/`O_NONBLOCK`/`read_capped_file` helpers in `crates/srx-verify/src/main.rs:125-272` and `crates/srx-verify/src/lanes.rs:28-52` in favor of `srx-sys`.
  * Keep standalone `std`-only `srx-xtask` and `srx-flow` free of `srx-sys` imports; retain their compact `std`-only `O_NOFOLLOW` helpers and standardize Linux `O_NONBLOCK` notation (`0o4000` or `0x0800`).
* **Root `clippy.toml` and shrink-only ratchet (`.srx/lint-baseline.yaml`):**
  * Keep `crates/srx-lint` strictly as the ASD-STE100 Markdown prose linter (`harper-core`). Do not add Rust AST parsing to `srx-lint`.
  * Add a root `clippy.toml` using `disallowed-methods` and `disallowed-types` for named risky production calls (raw `std::fs::File::open`, `std::fs::read`, `std::fs::write`, `std::fs::create_dir_all`, and direct `Permissions::from_mode` outside `srx-sys`). Every entry's `reason` string names the exact `srx-sys` replacement.
  * Do not attempt to ban binary `==` / `!=` via `disallowed-methods` (Clippy cannot match operators); rely on `SecretDigest` newtypes.
  * Forbid `#[allow(clippy::disallowed_methods)]` outside named `srx-sys` and test modules.
  * Roll out via a **shrink-only baseline ratchet** stored in `.srx/lint-baseline.yaml` (following `check_deferred_ratchet` at `crates/srx-verify/src/lanes.rs:933`): block *new* violations above baseline immediately, burn down security-critical crates (`srx-policy`, `srx-sandbox`, `srxd`, `srx-relay`, `srx-mcp`, `srx-ui`) to `0`, and flip each crate to `deny`.
* **Excluded-crate and submodule parity:**
  * Root `clippy.toml` and `[workspace.lints]` do not apply automatically to the `14` excluded first-party crates, `prangri`, or `shulni`.
  * Extend `check_workspace_hygiene` in `crates/srx-xtask/src/validate.rs:146-243` (which already inspects all `58` `crates/*` manifests) to verify `clippy.toml` and lint parity across root, all `14` excluded crates, `prangri`, and `shulni`.

### 3. Reusing `srx-verify` and Stateless `tdd-replay` (`Tier 1`, Commit-Type-Keyed)

Avoid duplicating anti-cheat scanning or refutation logic inside `std`-only `srx-xtask`.

* **Expose existing `srx-verify` engines via CLI:**
  * Fix `is_real_assertion_line` (`crates/srx-verify/src/lanes.rs:403-409`) so it recognizes `debug_assert!` and `prop_assert!`, ignores comments and string literals, and stops matching `Option::expect(`.
  * Expose `StructuralAssertionScanner`, `compute_file_assertion_delta` (`lanes.rs:527-555`), `evaluate_assertion_balance` (`gates.rs:170-220`), and `evaluate_bug_refutation` (`V-INV-21`, `lanes.rs:843-900`) as CLI subcommands on `crates/srx-verify`.
  * Keep `crates/srx-xtask/src/tdd.rs` strictly `std`-only (zero `srx-verify` linkage). It prepares ephemeral Git worktrees, runs `cargo test`, and invokes a cached `srx-verify` binary under `target/srx-tools/` (keyed by `Cargo.lock`, `rustc --version`, and `crates/srx-verify/` hashes).
* **Commit-type-keyed replay contract (`cargo xtask tdd verify-range --base <sha>`):**
  * Compute `merge_base` via `git merge-base <base> <head>`, never raw `base.sha`.
  * Exempt doc-only edits, `plan/`, `CHANGELOG.d/`, `dossiers/`, `srx-docgen sync` output, and `Cargo.lock`-only bumps.
  * Classify changes strictly by `crate tier` and change type:
    * **`Tier 1` + `fix:`:** Require at least one external test change under `tests/*.rs` (`ΔT`). Create a temporary `merge_base` worktree, apply `ΔT` (plus matching `tests/common/`, fixtures, and `[dev-dependencies]`), run the affected crate integration test with discovered required features (for example `--features gpui-headless`), and require failure (`Fail(base_oid)`). Then run on `HEAD` and require exit `0` (`Pass(head_oid)`).
    * **`Tier 1` + `feat:`:** Require external `tests/*.rs` covering new public behavior with zero tautologies (`assert!(true)`, `assert_eq!(x, x)`) or `#[ignore]` additions. Skip base-SHA compile replay when new symbols do not exist on `merge_base`; accept `Red-Compile` only when compiler codes (`E0425`, `E0432`, `E0599`, `E0609`, `E0616`) reference newly added `pub` items in `HEAD`'s `src/` diff.
    * **`Tier 1` + `refactor:` (`Refactor-Only`):** Lock existing `tests/*.rs` read-only (`ΔT == ∅`), reject `refactor:` when public error codes or schemas change, and require unchanged tests to pass with zero assertion drops or added `#[ignore]` markers. Require maintainer label/review to override.
    * **`Tier 2` crates:** Allow inline `#[cfg(test)]` tests with zero forced `pub` exports; still run assertion-balance checks on modified test files.
  * Handle concrete Git edge cases:
    * Track renames with `git diff -M` so moved tests count per crate instead of triggering false `assertion-drop` errors.
    * Detect newly added crates (`crates/srx-new/` absent at `merge_base`), exempt them from base replay, and require `HEAD` pass plus assertion-balance pass.
    * For `160000` submodule gitlink bumps (`prangri`, `shulni`), validate pin match and run cross-repo smoke tests; replay runs inside the submodule's own CI.
    * Distinguish `[T1:TDD]` (code/test defect) from `[T1:TDD-INFRA]` (apply conflict, OOM `137`, timeout, or `AirgapLocal` cache miss).
* **Untrusted PR safety:**
  * Run `tdd-replay` on `pull_request` (never `pull_request_target`) with `permissions: contents: read`, zero secrets, `persist-credentials: false`, and cache writes disabled (`save-if: false`).
  * Require maintainer approval before running CI on first-time or untrusted external fork PRs.
  * Bound per-step timeouts and stdout/stderr capture sizes so malicious `build.rs`, proc-macros, or `tests/*.rs` cannot stall runners or spoof status text.

### 4. Real-Surface Oracles, Consolidated `K-INV-15`, and Nightly Mutation (`CiTier 2`)

* **Desktop (`srx-ui`):** Move `gpui-headless` clippy and `tests/gpui_headless_e2e.rs` off the `macos-latest`-only block (`.github/workflows/ci.yml:356-357`) onto `ubuntu-latest` PR and staging CI once Phase 0 confirms Linux build and `cargo deny` pass. Add `srx-ui --features gpui-headless` to the `supply-chain` `cargo deny` job. Keep `check_gpui_native_features_text` (`crates/srx-xtask/src/gui.rs:265-282`) blocking `test-support` in `srx-ui[gpui-native]`.
* **Terminal (`srx-tui`):** Add `srx-pty` and `srx-pty-sys` to `crates/srx-tui/Cargo.toml` `[dev-dependencies]` (checked against `FORBIDDEN_TUI_CRATES` at `gui.rs:154`). Keep `TestBackend` cell-grid assertions plus `2`–`3` Unix real-PTY `AlacrittyVtBackend` smoke tests with predicate waits, bounded timeouts, and process-group cleanup.
* **Web and Arcades (`crates/srx-xtask/src/cdp.rs`):** Keep one `std`-only headless-browser runner inside `crates/srx-xtask/src/cdp.rs` covering `srx-web`, `srx-arcade`, `pn-arcade`, and `sn-arcade` (zero duplication in `pn-xtask` or `sn-xtask`). Deliver incrementally: Phase 1 verifies static `--dump-dom` and exact per-route CSP headers (`DOCUMENT_CSP` re-exported at `crates/srx-web/src/security.rs:37` from `csp.rs:12` vs `script-src 'none'` on `0 B` JavaScript routes); interactive `Input.dispatch*` and WebGL2 SwiftShader checks graduate once flake rate stays below threshold.
* **Prangri and Shulni:** Add `OverlayDispatcher` pointer hit-tests in `prangri/crates/pn-shell/tests/hittest_and_overlay.rs`, replace hardcoded `SHULNI_SHA` (`prangri/.github/workflows/ci.yml:75`) with `prangri/.srx/shulni.lock`, and remove the duplicate cache key (`ci.yml:69`). Extend `shulni/crates/sn-xtask/src/sn_diff.rs` with SSA IR comparison, compiler/triple tags, OS-gated sanitizers, and `10 s` timeouts. Remove `continue-on-error: true` from `track-b-sn` (`.github/workflows/ci.yml:462-465`) after `14` consecutive green runs.
* **Consolidate `K-INV-15` and parallelize `CiTier 1`:** Move the full `44`-crate inline bash `K-INV-15` check in `.github/workflows/ci.yml` into `crates/srx-xtask/src/gui.rs` (restoring omitted `postage` and `futures-concurrency` checks), cover excluded crates (`srx-arcade*`, `srx-island*`) in `deny.toml` jobs, and split the sequential `workspace-check` job into path-scoped parallel Linux shards (`tdd-replay`, `ui-headless-desktop`, `ui-tui-pty`, `ui-web-cdp`, `pn-surface`, `sharbh-sn-differential`).
* **Nightly Mutation (`CiTier 2`, `VerifyLane::Lane2`, `V-INV-19`):** Keep mutation testing out of synchronous PR and staging `CiTier 1`. Run external MIT-licensed `cargo-mutants` on a nightly schedule (or opt-in PR label) against high-risk crates (`srx-policy`, `srx-sandbox`, `srx-proto`, `srxd`), feeding JSON reports into `srx-verify lane2 --mutation-json` (`crates/srx-verify/src/main.rs:1932-1938`). Do not use `DeterministicMutationRunner` (`lanes.rs:947-1051`) as a test executor (supersedes the deferred note in [ADR-0026](../adr/0026-tdd.md)).

### 5. External Adversarial Templates, Failure Envelope, and Gate Controls

* **Door size discipline:** Keep `.agents/doors/ship.md` (`3,433 B`, `67 B` headroom), `fix.md` (`2,502 B`, `ADR-0024` cap `<= 2,800 B`), `land.md` (`1,946 B`), and `promote.md` (`1,775 B`) under `MAX_DOOR_BYTES = 3500`. Store full adversarial test templates in [specs/verify.md](../specs/verify.md) (or a linked template doc), optionally surfaced dynamically via `srx-verify hint --diff`, and place only `1`–`2` short ASD-STE100 pointer lines inside `fix.md` and `ship.md`. Re-render with `cargo xtask flow agents render` and verify with `cargo xtask flow agents check`.
* **Unified `< 20`-line failure envelope:** Order all gates cheapest-to-slowest (`clippy.toml` ratchet -> assertion-balance/tautology scan -> local crate tests -> `tdd-replay` -> surface shards). Every failure emits `[LAYER:CODE]` (`[T1:TDD]`, `[T1:TDD-INFRA]`, `[T1:CLIPPY]`, `[T1:LAYOUT]`, `[T1:HITTEST]`, `[T1:IME]`, `[T1:PTY]`, `[T1:CDP]`, `[T1:SHULNI]`), affected file/symbol, exact rule broken, one fix pointer, and one copy-paste reproduction command, capped at `< 20` lines. Surface bundles write under `target/ui-artifacts/<surface>/<test-id>/`. Agents halt and escalate after `2` consecutive failures on the same gate code.
* **Rollback switches:** Store `TDD_GATE_MODE`, `CLIPPY_RATCHET_MODE`, `CDP_GATE_MODE`, and `MUTATION_GATE_MODE` (`off | warn | enforce`) strictly as maintainer-only GitHub repository variables, never in PR-editable repository config files (`AGENTS.md` untrusted-config rule).
* **Normalized metric instrumentation:** Freeze a `30`-to-`60`-day pre-rollout baseline normalized per `100` merged landings and per `10k` non-doc LOC. Track regressions via `Regressed-Commit:` trailers, `git revert`, and GitHub `Bug` issue `regression` labels; track reopened-bug rate via GitHub issue timeline events; track unverified `main` landings via the post-push audit job. Pair with guardrail metrics: landing lead time, CI p95 latency, and revert rate.

## Alternatives Considered

### Alternative A: Strict PR-Only Ruleset on `main` for Maintainer and `Refinery` (Amending `ADR-0019` #6)

* **Pros:** Enforces server-side `0` unverified direct `main` landings across every actor, including a maintainer SSH key using `--no-verify`.
* **Cons:** Requires GitHub pull requests for maintainer and `Refinery` commits, introduces `web-flow` merge signatures on `main`, and amends both [ADR-0019](../adr/0019-licensing.md) Decision #6 and [ADR-0024](../adr/0024-fix.md) Decision #3.
* **Reason for Rejection:** Rejected by author: pull requests stay strictly for external contributors. Maintainer, agent, and `Refinery` commits use CI-gated `refs/heads/refinery/verified` plus SSH-signed `/promote` and post-push audit to preserve `ADR-0019` Decision #6 and `ADR-0024` Decision #3.

### Alternative B: Direct Maintainer Pushes to `main` With Local Hooks Only

* **Pros:** Lowest push latency with zero staging-branch round-trip.
* **Cons:** Local hooks can be skipped with `--no-verify`, offline/macOS environments diverge from Linux CI, and heavy `Tier 1` regressions break `main` before post-push CI reports them.
* **Reason for Rejection:** Rejected by author: maintainer, agent, and `Refinery` commits must pass remote Linux `CiTier 1` and `tdd-replay` on `refs/heads/refinery/verified` before `/promote` fast-forwards `origin/main`.

### Alternative C: Local Hash-Bound `session.yaml` Receipt Database and Commit Trailers

* **Pros:** Gives local Red-First proof without a `merge_base` worktree in CI.
* **Cons:** Autonomous agents can spoof local files, and local hashes break under `git rebase`, `cargo fmt`, `srx-docgen sync`, and `Refinery` wave commits.
* **Reason for Rejection:** Rejected during ideation (`./testing.md`): high spoof risk and maintenance churn; replaced by stateless CI replay on `merge_base + ΔT`.

### Alternative D: Prose-Only TDD Rules in `.agents/doors/*`

* **Pros:** Zero implementation code and zero CI runtime cost.
* **Cons:** `.agents/doors/fix.md` already requests failing tests first, yet stubbed tests and live `srx-ui` bugs passed existing gates.
* **Reason for Rejection:** Rejected during ideation: prose alone does not stop tautological, weakened, or skipped tests under automated edits.

### Alternative E: Mergeable `--visual-spike` and Free-Form PR-Body Bypass Flags

* **Pros:** Reduces friction for visual experiments, new APIs, and refactors.
* **Cons:** Autonomous agents select exemption flags whenever tests are hard to write, turning safety gates into bypasses.
* **Reason for Rejection:** Rejected during ideation and brainstorm review: use `spike/*` branches and draft PRs for experiments, compiler-code-verified `Red-Compile` for new `pub` APIs, and maintainer-reviewed `Refactor-Only` checks for pure refactors.

### Alternative F: Mandatory External `tests/*.rs` and `pub`-Item AST Checks Across All `58` Crates

* **Pros:** Uniform single rule across the entire repository.
* **Cons:** Forces artificial `pub` exports for private helpers and `Tier 2` crates (`*-sys`, `srx-icons`, `srx-pitch`, `srx-docgen`), cannot be parsed reliably inside `std`-only `srx-xtask`, and invites trivial `let _ = fn(); assert!(true);` smoke calls.
* **Reason for Rejection:** Rejected during brainstorm review: scope external `tests/*.rs` replay to `Tier 1` crates, allow `#[cfg(test)]` for `Tier 2` and pure math helpers, and drop the `new pub item` AST check.

### Alternative G: Diff-Scoped Mutation Testing Inside Synchronous PR `CiTier 1` (or Reusing `DeterministicMutationRunner`)

* **Pros:** Detects weak assertions synchronously before merge.
* **Cons:** `DeterministicMutationRunner` (`crates/srx-verify/src/lanes.rs:947-1051`) is an in-memory line-based text replacer with a caller-supplied closure (zero Rust AST parser and zero `cargo test` runner). Running mutant rebuilds on PRs breaks the `< 5 min` `CiTier 1` budget.
* **Reason for Rejection:** Rejected during brainstorm review: move mutation testing to nightly or opt-in `CiTier 2` (`VerifyLane::Lane2`, `V-INV-19`) using external MIT-licensed `cargo-mutants` feeding `srx-verify lane2 --mutation-json`.

### Alternative H: `clippy::disallowed_methods` for Constant-Time Equality and Overloading `srx-lint`

* **Pros:** Attempts to handle all Class 1 security checks in one lint mechanism.
* **Cons:** `clippy::disallowed_methods` cannot match binary `==` / `!=` operators, and banning `PartialEq::eq` breaks the workspace. `crates/srx-lint` is the ASD-STE100 Markdown prose linter (`harper-core`) with zero Rust parser.
* **Reason for Rejection:** Rejected during brainstorm review: enforce constant-time equality via `SecretDigest` newtypes (`subtle::ConstantTimeEq` + `zeroize::ZeroizeOnDrop`), keep `srx-lint` prose-only, and use root `clippy.toml` strictly for named risky production calls.

### Alternative I: Whole-Screen Reference PNG Diffs, Third-Party Browser Stacks, and Per-Submodule CDP Clients

* **Pros:** Reuses third-party automation packages or captures full-window pixel snapshots.
* **Cons:** Reference PNGs flake on font hinting and inflate Git history; Node.js, Playwright, and `chromiumoxide` violate zero-dependency `xtask` and `K-INV-15` walls; separate CDP clients in `pn-xtask` and `sn-xtask` triple protocol maintenance.
* **Reason for Rejection:** Rejected during ideation (`./testing.md`): use structural surface invariants, one `std`-only `crates/srx-xtask/src/cdp.rs` runner (static `--dump-dom`/CSP first), and pixel `.ppm` bundles strictly on software pixel backends.

### Alternative J: Embedding Adversarial Test Templates Inline in `.agents/doors/{ship,fix}.md`

* **Pros:** Places checklists directly in always-loaded agent prompts.
* **Cons:** `.agents/doors/ship.md` is already `3,433 B` (`67 B` under `MAX_DOOR_BYTES = 3500`), and `fix.md` is `2,502 B` (`ADR-0024` caps `/fix` at `<= 2,800 B`). Inline templates break `cargo xtask flow agents check` and add prompt noise across six agent runtimes.
* **Reason for Rejection:** Rejected during brainstorm review: keep templates in [specs/verify.md](../specs/verify.md) (or a dedicated linked doc / `srx-verify hint --diff`) and place only `1`–`2` short pointer lines in doors.

### Alternative K: Duplicating Safe I/O or Anti-Cheat Scanners Inside `srx-xtask`

* **Pros:** Avoids invoking `srx-verify` from `srx-xtask`.
* **Cons:** `crates/srx-sys` already provides confined `O_NOFOLLOW` I/O and locks, and `crates/srx-verify` already implements `StructuralAssertionScanner`, `compute_file_assertion_delta`, and `evaluate_bug_refutation`. Duplicating them drifts rules and duplicates security code.
* **Reason for Rejection:** Rejected during brainstorm review: reuse `srx-sys` across the `44` workspace crates and invoke cached `srx-verify` CLI subcommands from thin `std`-only `crates/srx-xtask/src/tdd.rs`.

### Alternative L: Treating `eval_hook_guard` or Client-Side Git Hooks as Fail-Closed Security

* **Pros:** Suggests a hard local boundary before network push.
* **Cons:** `crates/srx-flow/src/guard.rs:212-254` states explicitly that `eval_hook_guard` is best-effort UX hygiene, and Git hooks can be bypassed with `--no-verify` or API pushes.
* **Reason for Rejection:** Rejected during brainstorm review: keep local hooks honest as fast ergonomics, enforce non-maintainer PR rules server-side via GitHub rulesets, and audit `origin/main` post-push.

---

## Non-Functional Requirements

* **Security and Privacy:**
  * Run `tdd-replay` strictly on `pull_request` (never `pull_request_target`) and `push` to `refs/heads/refinery/verified`, with `permissions: contents: read`, zero secrets, `persist-credentials: false`, and cache writes disabled (`save-if: false`) on PR runs.
  * Require maintainer approval before executing CI on first-time or untrusted external fork PRs.
  * Control all gate switches (`TDD_GATE_MODE`, `CLIPPY_RATCHET_MODE`, `CDP_GATE_MODE`, `MUTATION_GATE_MODE` set to `off | warn | enforce`) strictly via maintainer-only GitHub repository variables, never PR-editable repository files.
  * Preserve `srx-web` `DOCUMENT_CSP` (`script-src 'self' 'wasm-unsafe-eval'`, re-exported at `crates/srx-web/src/security.rs:37` from `csp.rs:12`) and static `0 B` JavaScript `script-src 'none'`.
  * Keep `crates/srx-xtask/src/cdp.rs` confined to `--remote-debugging-pipe` on Unix (or ephemeral `127.0.0.1:0` loopback on non-Unix), temporary profiles, and RAII kill-on-drop process-group cleanup.
  * Preserve sole `Apache-2.0` (`ADR-0019`, `sn-base` adds `LLVM-exception`), `deny.toml`, `K-INV-15`, zero-dependency `std`-only `xtask` crates (`unsafe_code = "forbid"`, `unwrap_used` / `expect_used` = `"deny"`), and `ADR-0019` Decision #6 linear SSH-signed history on `main`.
* **Performance and Latency:**
  * Local inner loop (`cargo xtask check --offline --base <sha>` fast checks and `pre-commit`): `< 30 s`.
  * Each `CiTier 1` shard: `<= 4 min` p95; total PR and `refinery/verified` wall-clock time: `< 5 min` across `20` consecutive runs.
  * Inline failure output: capped at `< 20` lines per gate with one reproduction command.
  * Cached `srx-verify` tool binary under `target/srx-tools/` keyed by `Cargo.lock`, `rustc --version`, and `crates/srx-verify/` hashes.
* **Rollout and Rollback:**
  * Roll out in five gated phases (`Phase 0` through `Phase 4`), promoting one control at a time from `warn` to `enforce` only after `14` consecutive green runs and `< 5%` false-positive rate.
  * Roll back any single gate independently by flipping its GitHub repository variable (`*_GATE_MODE`) back to `warn` or `off`, with zero code revert or schema migration.
  * Preserve instant `AirgapLocal` offline usability (`blocked_missing_prereq` instead of hard failure when caches are absent).

---

## Additional Resources

* [Design Index](./README.md) — Sharbh technical design document index (`testing.md` registered at line `45`).
* [Parallel Workflows](./workflows.md) — Worktree and `Refinery` parallel execution rules.
* [ADR-0026: Trinity TDD and Real-Surface UI Testing](../adr/0026-tdd.md) — Accepted baseline ADR amended by proposed `adr/0027-testing.md`.
* [Verification Specification](../specs/verify.md) — Risk-tiered lanes (`VerifyLane 0/1/2`), `V-INV-17` through `V-INV-21`, and `VerificationEnvelope`.
* [Surfaces Specification](../specs/surfaces.md) — Surface contracts across desktop, TUI, web, and mobile.
* [ADR Index](../adr/README.md) — Canonical ADR registry.
* [ADR-0019: Sole Apache-2.0 Licensing, DCO, and Sovereignty Boundary](../adr/0019-licensing.md) — Decision #6 linear SSH-signed history preserved unchanged.
* [ADR-0024: Lean Unified /fix Workflow](../adr/0024-fix.md) — Decision #3 and `/fix <= 2,800 B` door budget preserved unchanged.
* [Core Principles](../principles/README.md) — `P-01`, `P-02`, `P-04`, `P-06`, `P-09`, `P-11`, `P-12`, and `P-15`.
* [Research Index](../research/README.md) — Verified academic literature catalog and `12` domain briefs.

## Future Improvements

* **Runtime mutant schemata:** If nightly `cargo-mutants` runtimes grow too long, evaluate single-compile runtime mutant schemata inside `srx-verify` (`VerifyLane::Lane2`).
* **Deferred `CiTier 2` suite:** Hosted nightly software-GPU runners (Lavapipe, WARP, macOS offscreen), off-Git SHA-256 visual baselines, and signed maintainer hardware pre-release attestation in `crates/srx-xtask/src/release.rs`.
* **Interactive CDP expansion:** Graduate `crates/srx-xtask/src/cdp.rs` from static `--dump-dom` and CSP checks to interactive `Input.dispatch*` and WebGL2 SwiftShader verification once flake rates meet threshold.
* **Cross-surface frame auditor:** Extract shared layout and focus checks only after `srx-ui` invariants run with zero false positives.
* **Windows ConPTY and `prangri` OS-leaf checks:** Add ConPTY smoke tests and live OS-window tests once `pn-platform` stabilizes.

---

## Detailed Implementation Plan

### Target Files to Create or Modify

All phases are listed in one ordered sequence. Land cross-repository changes inside-out (`shulni`, then `prangri`, then `sharbh`). Keep `sharbh` modifications in a dedicated worktree under `~/Knowledge/worktrees/sharbh-<slug>`.

#### Phase 0 — Re-Baseline Specs, ADRs, and Benchmarks (Zero Breaking Changes)

1. **`design/testing.md` (Modify):** Updated in place by this draft; records `Tier 1` / `Tier 2` crate classifications, external-PR-only plus `refs/heads/refinery/verified` staging, and verified `HEAD` line references.
2. **`adr/0027-testing.md` (Create) and `adr/README.md` (Modify):** Record the amendment to accepted [ADR-0026](../adr/0026-tdd.md) (`Amends: ADR-0026`), fixing stale `shulni/adr/0007-testing.md` and `DeterministicMutationRunner` references, and preserving `ADR-0019` Decision #6 and `ADR-0024` Decision #3. Register via `cargo xtask docs sync`.
3. **`shulni/adr/0008-testing.md` (Create), `shulni/adr/README.md`, `shulni/specs/sn.md`, `shulni/.srx/ste-glossary.toml` (Modify):** Add thin adoption ADR linked to `sharbh/adr/0027-testing.md` (preserving accepted `shulni/adr/0007-seam-contracts.md`), specify differential checks, and register terms. Keep `shulni/.srx/gates.yaml` (`18 + 7`) and `tasks.yaml` (`30`) unchanged.
4. **`prangri/adr/0008-testing.md` (Create), `prangri/adr/README.md`, `prangri/specs/renderer.md`, `prangri/.srx/shulni.lock` (Create), `prangri/.srx/ste-glossary.toml` (Modify):** Add thin adoption ADR linked to `sharbh/adr/0027-testing.md`, specify `OverlayDispatcher` hit-test invariants, pin `shulni.lock` (`sha=<40-hex-sha>`), and register terms. Keep `prangri/.srx/gates.yaml` (`20 + 8`) unchanged.
5. **`specs/verify.md`, `specs/surfaces.md`, `principles/determinism.md`, `principles/toolkit.md`, `.srx/ste-glossary.toml` (Modify):** Align `V-INV-17` through `V-INV-21` and `VerifyLane 0/1/2` terminology, document commit-type-keyed replay (`fix:`, `feat:`, `refactor:`), define the unified `< 20`-line `[LAYER:CODE]` failure envelope, add full adversarial test templates in `specs/verify.md`, and register `CiTier`, `CdpOracle`, `TddReplay`, and `SecretDigest`. Do not create `P-16`.
6. **Phase 0 baseline and benchmark receipts (No code change):** Freeze the `30`-to-`60`-day pre-rollout baseline (escaped regressions per `100` merged landings and `10k` non-doc LOC, reopened `Bug` timeline rate, unverified `main` landings). Measure cold and warm `BASE_SHA + ΔT` replay timings on `srx-ui`, `srxd`, and `srx-proto` on `ubuntu-latest`. Verify Linux `gpui-headless` build and `cargo deny check --config deny.toml --features srx-ui/gpui-headless` (fallback: excluded `crates/srx-ui-harness`).

#### Phase 1 — Proactive Safety, CI Blind-Spot Fixes, and Reusable Engines (`warn`-First)

7. **`crates/srx-sys/src/fs.rs` and `crates/srx-sys/src/lib.rs` (Modify):** Add `Mode0600` and bounded-read helper wrappers where production crates hand-roll flags, plus a `SecretDigest` newtype (`subtle::ConstantTimeEq` and `zeroize::ZeroizeOnDrop`, omitting `PartialEq`/`Eq`, exposing `ct_eq`). Add property tests in `crates/srx-sys/tests/` covering symlink swaps, `0644` rejections, oversized reads, and constant-time equality.
8. **`crates/srx-verify/src/main.rs` and `crates/srx-verify/src/lanes.rs` (Modify):** Delete duplicate raw `O_NOFOLLOW`/`O_NONBLOCK`/`read_capped_file` helpers (`main.rs:125-272`, `lanes.rs:28-52`) and route them through `srx-sys`. Fix `is_real_assertion_line` (`lanes.rs:403-409`) to recognize `debug_assert!` and `prop_assert!`, ignore comments and strings, and stop matching `Option::expect(`. Expose `StructuralAssertionScanner`, `compute_file_assertion_delta`, `evaluate_assertion_balance`, and `evaluate_bug_refutation` (`V-INV-21`) as CLI subcommands on `srx-verify`.
9. **`clippy.toml` (Create), `.srx/lint-baseline.yaml` (Create), `crates/srx-xtask/src/validate.rs` (Modify), and excluded crate `clippy.toml` parity:** Add root `clippy.toml` with `disallowed-methods` and `disallowed-types` naming `srx-sys` replacements in `reason` strings (zero `==` operator rules). Seed `.srx/lint-baseline.yaml` with current per-crate counts (`CLIPPY_RATCHET_MODE=warn`). Extend `check_workspace_hygiene` (`validate.rs:146-243`) to enforce `clippy.toml` and lint parity across root, all `14` excluded crates, `prangri`, and `shulni`, and forbid `#[allow(clippy::disallowed_methods)]` outside named `srx-sys` and test modules. Standardize Linux `O_NONBLOCK` notation between `crates/srx-xtask/src/hook.rs` and `crates/srx-verify`.
10. **`crates/srx-xtask/src/gui.rs` and `crates/srx-xtask/src/main.rs` (Modify):** Consolidate the full `44`-crate bash `K-INV-15` dependency wall from `.github/workflows/ci.yml` into `gui.rs` (restoring omitted `postage` and `futures-concurrency` bans). Keep `check_gpui_native_features_text` (`gui.rs:265-282`) active. Update `print_usage()` (`main.rs:48`) to list `tier0` and `linked-libs <binary>`.
11. **`crates/srx-tui/Cargo.toml` (Modify) and `crates/srx-tui/tests/grid_and_pty.rs` (Create):** Add `srx-pty` and `srx-pty-sys` to `[dev-dependencies]` (verified against `FORBIDDEN_TUI_CRATES` at `gui.rs:154`). Implement `TestBackend` cell-grid assertions plus `2`–`3` Unix real-PTY `AlacrittyVtBackend` smoke tests with predicate waits, bounded timeouts, and process-group cleanup.
12. **`crates/srx-xtask/src/cdp.rs` (Create) and `crates/srx-xtask/src/{main.rs,lib.rs}` (Modify):** Add one `std`-only headless-browser smoke runner covering `srx-web`, `srx-arcade`, `pn-arcade`, and `sn-arcade`. Start with static `--dump-dom` and exact per-route CSP assertions (`DOCUMENT_CSP` at `crates/srx-web/src/security.rs:37` / `csp.rs:12` vs `script-src 'none'` on `0 B` JS routes); keep `--remote-debugging-pipe`, RAII kill-on-drop, and `Input.dispatch*` behind clean flags for staged activation.
13. **`prangri/crates/pn-shell/tests/hittest_and_overlay.rs` (Create) and `prangri/.github/workflows/ci.yml` (Modify):** Add pointer hit-tests across `OverlayDispatcher`, scroll viewports, focus traversal, and IME checks against `pn-render::SoftwareCompositor` and `pn-diff`. Read `prangri/.srx/shulni.lock` instead of hardcoded `SHULNI_SHA` (`ci.yml:75`) and delete the duplicate cache key (`ci.yml:69`).
14. **`shulni/crates/sn-xtask/src/sn_diff.rs` and `shulni/.github/workflows/ci.yml` (Modify):** Extend existing `sn_diff.rs` with SSA IR interpreter comparison where absent, target-triple and compiler tags, OS-gated `-fsanitize=undefined,address` (`ASAN_OPTIONS=detect_leaks=0` where unsupported; omitted on MSVC), `10 s` timeouts, and `[T1:SHULNI]` minimal `.sn` reproducers. Keep `hook pre-tool` intact.
15. **`.agents/doors/{fix.md,ship.md,land.md,promote.md}` (Modify):** Add only `1`–`2` short ASD-STE100 pointer lines in `fix.md` and `ship.md` referencing the adversarial test templates in `specs/verify.md` (keep `ship.md <= 3,500 B` and `fix.md <= 2,800 B`). Update `land.md`, `ship.md`, and `promote.md` to push SSH-signed candidates to `refs/heads/refinery/verified` and promote to `origin/main` via `/promote` after green `CiTier 1`. Re-render across Core `6` runtimes with `cargo xtask flow agents render` and verify with `cargo xtask flow agents check`.

#### Phase 2 — Dry-Run Replay, `guard.rs` Staging Check, and CI Shards (`14` Consecutive Runs)

16. **`crates/srx-flow/src/guard.rs` (Modify):** Update `check_pre_push` (`guard.rs:435-483`): keep `refs/refinery/staging/*` blocked, allow SSH-signed pushes to `refs/heads/refinery/verified`, and verify green `CiTier 1` check runs for the exact `local_oid` (via existing `gh` adapter pattern) before allowing fast-forward pushes to `refs/heads/main`. Keep `eval_hook_guard` (`guard.rs:212-254`) documented strictly as best-effort UX hygiene.
17. **`crates/srx-xtask/src/tdd.rs` (Create), `crates/srx-xtask/src/{main.rs,lib.rs,hook.rs}` (Modify):** Add thin `std`-only `cargo xtask tdd verify-range --base <sha>` (zero `srx-verify` linkage) invoking a cached `srx-verify` binary under `target/srx-tools/`. Implement `git merge-base`, `git diff -M` renames, `Tier 1`/`Tier 2` routing, `fix:`/`feat:`/`refactor:` rules, `Red-Compile` error-code filtering (`E0425`/`E0432`/`E0599`/`E0609`/`E0616`), new-crate and submodule-gitlink handling, `Cargo.lock`/doc-sync exemptions, `[T1:TDD]` vs `[T1:TDD-INFRA]` separation, and `cargo xtask check --offline --base <sha>` (`AirgapLocal`, `queue/local`, `blocked_missing_prereq`).
18. **`.github/workflows/ci.yml` (Modify) and `.github/workflows/audit-main.yml` (Create):**
    * Split sequential `workspace-check` into path-scoped parallel Linux `CiTier 1` shards (`tdd-replay`, `ui-headless-desktop`, `ui-tui-pty`, `ui-web-cdp`, `pn-surface`, `sharbh-sn-differential`), replacing inline bash `K-INV-15` with `cargo xtask gui wall`.
    * Trigger `CiTier 1` on `pull_request` (never `pull_request_target`, `permissions: contents: read`, zero secrets, `persist-credentials: false`, `save-if: false`) and `push: branches: [refinery/verified]`.
    * Move `gpui-headless` clippy and `tests/gpui_headless_e2e.rs` (`ci.yml:356-357`) onto `ubuntu-latest` PR and staging runs once Phase 0 confirms build and `cargo deny`.
    * Add `srx-ui --features gpui-headless`, `srx-arcade*`, and `srx-island*` to the `supply-chain` `cargo deny` job.
    * Deploy `tdd-replay` with repo variable `TDD_GATE_MODE=warn` initially.
    * Add `audit-main.yml` on `push: branches: [main]` to flag any landed SHA lacking green `refinery/verified` or external-PR `CiTier 1` checks.
19. **`.github/workflows/nightly-mutants.yml` (Create):** Schedule nightly (or opt-in label) `cargo-mutants` (`MIT`, external CI tool) across `srx-policy`, `srx-sandbox`, `srx-proto`, and `srxd`, feeding reports into `srx-verify lane2 --mutation-json` (`MUTATION_GATE_MODE=warn`).

#### Phase 3 — Staged Enforcement Cutover

20. **GitHub Ruleset and Repository Variables (Admin Configuration):**
    * Enable ruleset on `refs/heads/main` blocking all non-maintainer direct pushes (external contributors strictly use PRs gated by `CiTier 1` + `tdd-replay`).
    * After `14` consecutive green runs and `< 5%` false positives: flip `CLIPPY_RATCHET_MODE=enforce` (burn down security crates to `0` and promote crate-by-crate to `deny`), flip `TDD_GATE_MODE=enforce`, remove `continue-on-error: true` from `track-b-sn` (`.github/workflows/ci.yml:462-465`), and promote `CDP_GATE_MODE=enforce` once flake rate stays below threshold.

#### Phase 4 — `60`-to-`90`-Day Evaluation

21. **Baseline Comparison Audit (No Code Change):** Compare escaped defect rate per `100` merged landings and per `10k` non-doc LOC, reopened `Bug` timeline rate, and `audit-main.yml` bypass count against the Phase 0 baseline, paired with guardrails (landing lead time, CI p95 latency, and revert rate). Audit commits for prefix renaming (`fix:` reclassified as `chore:`/`refactor:`).

### Verification Plan

* **Compilation and Dependency Isolation:**
  * `cargo check --workspace --offline`
  * `cargo check -p srx-ui --features gpui-headless --offline`
  * Confirm `test-support` is absent from `cargo tree --prefix none -p srx-ui --features gpui-native`
  * `cargo build --manifest-path prangri/Cargo.toml --offline` and `cargo build --manifest-path shulni/Cargo.toml --offline`
* **Unit, Integration, and Standalone Crate Tests:**
  * `cargo test -p srx-sys -p srx-verify -p srx-tui -p srx-web --offline`
  * `cargo test -p srx-ui --features gpui-headless --test gpui_headless_e2e --offline`
  * `cargo test --manifest-path crates/srx-xtask/Cargo.toml --offline`
  * `cargo test --manifest-path crates/srx-flow/Cargo.toml --offline`
  * `cargo test --manifest-path crates/srx-arcade/Cargo.toml --offline`
  * `cargo test --manifest-path prangri/Cargo.toml -p pn-shell --offline`
  * `cargo test --manifest-path prangri/crates/pn-xtask/Cargo.toml --offline`
  * `cargo test --manifest-path prangri/crates/pn-arcade/Cargo.toml --offline`
  * `cargo test --manifest-path shulni/Cargo.toml -p srx-sn --offline`
  * `cargo test --manifest-path shulni/crates/sn-xtask/Cargo.toml --offline`
  * `cargo test --manifest-path shulni/crates/sn-arcade/Cargo.toml --offline`
* **Static Analysis, License, and Policy Gates:**
  * `cargo fmt --all -- --check`
  * `cargo clippy --workspace --all-targets --offline -- -D warnings`
  * `cargo deny check --config deny.toml --features srx-ui/gpui-headless`
  * `cargo xtask gui wall`, `cargo xtask validate`, `cargo xtask docs check`, `cargo xtask research check`, `cargo xtask backlog check`, and `cargo xtask flow agents check`
  * `docs check`, `agents check`, and `gates check` inside `prangri` and `shulni`
* **End-to-End Smoke, Staging, and Replay Checks:**
  * Run `srx-xtask` `cdp` smoke checks against `srx-web`, `srx-arcade`, `pn-arcade`, and `sn-arcade`.
  * Verify `cargo xtask tdd verify-range --base origin/main` rejects `1` seeded tautological test, rejects `1` assertion-drop edit, passes `1` real `Tier 1` fix, passes `1` `refactor:` PR, passes `1` new-crate PR, passes `1` doc-sync commit, and passes `1` submodule bump.
  * Verify `check_pre_push` refuses a push to `refs/heads/main` for an unverified SHA and permits promotion after green `refs/heads/refinery/verified` checks.
  * Confirm `CiTier 1` shards finish in `<= 4 min` p95 and `< 5 min` total across `20` consecutive runs.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) (*Investigating Test Overfitting on SWE-bench*) | `threat` | [agents](../research/agents.md) | Test overfitting motivates stateless CI Red-First replay (`merge_base + ΔT` fails, `HEAD` passes) and assertion-balance checks. |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) (*Who Checks the Model Checkers: Hardened Testing of TLA+ Tools*) | `adopt` | [verification](../research/verification.md) | Differential oracle checks across independent implementations ground `sn_diff.rs` SSA IR vs. strict ISO C11 tests. |
| [`10.1145/351240.351266`](https://doi.org/10.1145/351240.351266) (*QuickCheck*) | `adopt` | [fuzzing](../research/fuzzing.md) | Property-based testing grounds `proptest` sweeps across viewports, DPI, font scales, `srx-sys` inputs, and RTL/CJK/IME text. |
| [`2612.11350v1`](https://arxiv.org/abs/2612.11350v1) (*SWE-Fuzz: Coding Agents Are Autonomous Software Fuzzers*) | `baseline` | [fuzzing](../research/fuzzing.md) | Automated fuzz workflows inform structured `< 20`-line counterexample reports for agent repair loops. |
| [`2612.00173v1`](https://arxiv.org/abs/2612.00173v1) (*TerminalWorld Multimodal: Agentic Terminal Use Is Visual*) | `baseline` | [terminal](../research/terminal.md) | Visual terminal layout motivates parsed cell-grid assertions (`TestBackend` and `AlacrittyVtBackend`) over empty smoke strings. |
| [`2608.03743v1`](https://arxiv.org/abs/2608.03743v1) (*Can LLMs Test Terminal User Interfaces?*) | `adopt` | [terminal](../research/terminal.md) | TUI test findings motivate `(row, col)` cell-grid counterexamples and live Unix PTY smoke tests. |

---

*Drafted with EGM*
