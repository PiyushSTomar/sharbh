# Phase 0A Testing and Defect Baseline

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Baseline (Phase 0A snapshot; Linux CI items pending)
* **Date:** `2026-12-25`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Testing Design](../design/testing.md) | [ADR-0026](../adr/0026-tdd.md) | [ADR-0028](../adr/0028-testing.md)

This document records the measured Phase 0A baseline at commit `66ee35c3c` on `SharbhDev/sharbh` (`origin/main`).
All numbers below come directly from live local commands or GitHub API queries on `2026-12-25` UTC.
Items that require an `ubuntu-latest` CI runner are marked pending.

## 1. Thirty-Day Repository Activity Snapshot

| Metric | Measured Value | Command / Source |
| :--- | :--- | :--- |
| Commits in last `30` days (`origin/main`) | `2799` | `git log --since="30 days ago" --oneline` |
| Commits starting with `fix` in last `30` days | `580` | `git log --since="30 days ago" --grep="^fix" --oneline` |
| Open issues (`SharbhDev/sharbh`) | `565` | `gh api search/issues (type:issue is:open)` |
| Closed issues (`SharbhDev/sharbh`) | `5` | `gh api search/issues (type:issue is:closed)` |
| Open / closed issues with label `Bug` | `0` / `0` | `gh api search/issues (label:Bug)` — issues do not use `Bug` labels yet; Phase 4 must query native Issue Types |
| Open pull requests | `256` | `gh api search/issues (type:pr is:open)` |
| Merged pull requests | `9` | `gh api search/issues (type:pr is:merged)` |
| Closed unmerged pull requests | `446` | `gh api search/issues (type:pr is:closed is:unmerged)` |

## 2. Raw Filesystem API Lexical Pre-Count (Phase 1 `clippy.toml` Input)

Lexical `rg` scan over `crates/*/src/**/*.rs` excluding `srx-sys` and the `14` excluded standalone crates (`srx-docgen`, `srx-dossier`, `srx-flow`, `srx-font`, `srx-pitch`, `srx-research`, `srx-site`, `srx-track`, `srx-xtask`, `srx-pqc-sys`, `srx-arcade`, `srx-arcade-sys`, `srx-island`, `srx-island-sys`):

* **Files searched:** `530`
* **Files with matches:** `116`
* **Matched lines:** `844` (`876` total matches)
* **Note:** This lexical scan includes inline `#[cfg(test)]` code inside `src/*.rs` (for example, `crates/srx-ui/src/gpui/tests.rs` has `78` matches). Exact production violation counts require Phase 1 `clippy.toml`.
* **Phase 1 decision:** Counts exceed `0` across dozens of crates, so Phase 1 must create `.srx/lint-baseline.yaml` (`{ crates: { <crate>: { <method>: <u32> } } }`) and burn down counts per crate.

Top hotspot files by matched lines:

| File | Matched Lines |
| :--- | :--- |
| `crates/srx-ui/src/gpui/tests.rs` | `78` (test file; exempt from production ban) |
| `crates/srxd/src/lib.rs` | `69` |
| `crates/srx-llm/src/fit.rs` | `47` |
| `crates/srx/src/hub.rs` | `47` |
| `crates/srxd/src/antigravity.rs` | `42` |
| `crates/srx-llm/src/cas.rs` | `29` |
| `crates/srx/src/main.rs` | `29` |
| `crates/srx/src/gateway.rs` | `21` |
| `crates/srx-collab/src/bin/blob.rs` | `20` |
| `crates/srx-ui/src/workspace.rs` | `19` |
| `crates/srx-drive/src/workloads.rs` | `17` |
| `crates/srxd/src/orchestration.rs` | `16` |

## 3. Local Tooling and `srx-ui` `gpui-headless` Measurement (macOS Host)

| Check | Status | Measured Result |
| :--- | :--- | :--- |
| `cargo test -p srx-ui --features gpui-headless --test gpui_headless_e2e --offline` | Pass | `7` passed, `0` failed, `0` ignored (`1m 20s` cold compile, `0.27s` test runtime) |
| `cargo deny check --config deny.toml --manifest-path crates/srx-ui/Cargo.toml --features gpui-headless` | Unavailable locally | `cargo-deny` is not installed on this macOS host (`exit 101`) |
| `tokei` non-doc LOC count | Unavailable locally | `tokei` is not installed on this macOS host |

## 4. Pending `ubuntu-latest` CI Runner Measurements

These Phase 0A items remain open until executed on an `ubuntu-latest` GitHub Actions runner:

* `cargo deny check --config deny.toml --manifest-path crates/srx-ui/Cargo.toml --features gpui-headless` on `ubuntu-latest`.
* `cargo test -p srx-ui --features gpui-headless` on `ubuntu-latest` (determines whether headless tests need excluded `crates/srx-ui-harness`).
* Cold and warm `merge_base + ΔT` replay timings on `srx-ui`, `srxd`, and `srx-proto` on `ubuntu-latest`.
* `CiTier 1` runner-minute delta and GitHub `10 GB` cache usage baseline.
* Exact Clippy `disallowed_methods` count per crate after Phase 1 adds root `clippy.toml`.
