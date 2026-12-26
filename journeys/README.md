# Developer Journeys and Six-Surface Wireframes

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active Executable Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [Journeys Synthesis](../design/journeys.md) | [Parallel Workflows](../design/workflows.md) | [Desktop Workbench](../design/workbench.md) | [Trinity Testing](../design/testing.md) | [Surfaces Spec](../specs/surfaces.md) | [Diagrams](./diagrams.md)

This directory stores machine-checkable YAML specifications for the 17 canonical Sharbh developer journeys (`J01`–`J17`) and reusable screen wireframes across all 6 surfaces (`desktop`, `tui`, `web`, `mobile`, `cli`, and `tv`).

It does not replace [design/workflows.md](../design/workflows.md) (Refinery parallel merge queues), `cargo xtask flow` (`srx-flow`), or `.github/workflows/` (CI pipelines).

## Authority Boundary

These contracts are subordinate to `principles/`, `adr/`, and `specs/`. They bind observable UI zones, state transitions, forbidden security transitions, and real-surface test receipts without adding any new runtime or tool crates.

## Generated Summary and Surface Matrix

<!-- srx:journeys:start:summary -->
* **Journeys:** `17` | **Surface cells:** `102` (`102` wired, `0` planned, `15` policy-denied) | **Wireframe SVGs:** `6` atlases

| ID | Journey | Desktop | TUI | Web | Mobile | CLI | TV |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `J01` | Cold Start, Repo Onboarding, and Trust Gate | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J02` | Next-Edit Prediction and Inline Refactor | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J03` | Spec and Plan Drafting with Approval Gate | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J04` | Multi-Worktree Parallel Swarm | `wired` | `wired` | `wired` | `wired` | `wired` | `wired` |
| `J05` | Diff Review, Line Comments, and Stacked PRs | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J06` | Debugging and Failing-Test Self-Correction | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J07` | Checkpointing, Rewind, Undo, and Session Forking | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J08` | Merge Conflicts and Refinery Queue Landing | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J09` | Long-Running AFK Execution and Mobile Remote Steering | `wired` | `wired` | `wired` | `wired` | `wired` | `wired` |
| `J10` | Voice, Browser QA, and Visual Design-to-Code | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J11` | Crash Recovery, Memory Hygiene, and Orphan Reaping | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J12` | Team Rules, Air-Gap Compliance, and Adaptive Fidelity | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J13` | Structured Output, Prompt Compilation, and Eval Gates | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J14` | Multi-Account Provider Failover and Airgap Switchover | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J15` | Compute Mesh and Proximity P2P Sync | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J16` | Offline Security Wedge and Containment Drill | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |
| `J17` | Sovereign Identity, PQC Vaults, and Multi-Profile Isolation | `wired` | `wired` | `wired` | `wired` | `wired` | `wired (deny)` |

### Generated Surface Wireframe Atlases

* [desktop.svg](./generated/svg/desktop.svg) — canonical `desktop` screen wireframes
* [tui.svg](./generated/svg/tui.svg) — canonical `tui` screen wireframes
* [web.svg](./generated/svg/web.svg) — canonical `web` screen wireframes
* [mobile.svg](./generated/svg/mobile.svg) — canonical `mobile` screen wireframes
* [cli.svg](./generated/svg/cli.svg) — canonical `cli` screen wireframes
* [tv.svg](./generated/svg/tv.svg) — canonical `tv` screen wireframes
<!-- srx:journeys:end:summary -->

## SRX-YAML-1 Subset Rules

`crates/srx-xtask/src/journeys/yaml.rs` parses all YAML files with zero external crates:

* UTF-8 text only; spaces only (tabs fail); 2-space block indentation.
* Empty collections (`[]`, `{}`) and simple inline string lists (`[a, b]`) are allowed.
* Anchors (`&`), aliases (`*`), merge keys (`<<`), block scalars (`|`, `>`), duplicate keys, Unicode BiDi controls, and symlinks fail with `file:line:col` errors.
* File cap: `256 KiB`, nesting depth cap: `32`, line cap: `8,192`.

## Contributor Runbook

1. Edit a reusable screen wireframe in `journeys/screens/<surface>.yaml` or a journey state machine in `journeys/flows/<word>.yaml`.
2. Run `cargo xtask journeys sync` to regenerate `journeys/generated/contracts.json`, `journeys/generated/svg/*.svg`, `journeys/diagrams.md`, and this summary table.
3. Run `cargo xtask journeys check` for fast static validation (`< 200 ms`, no workspace compile).
4. Promote a cell from `planned` to `wired` only in the same commit that adds its real-surface test and removes `milestone`/`gap_ref` in favor of `test_ref`.
5. Run `cargo xtask journeys verify` to execute real-surface tests and confirm passing JSONL coverage receipts.
