# Sharbh Intern Handbook

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

---

## 1. Local-First Mental Model

Sharbh is a local-first, pure-Rust Agentic Development Environment (`ADE`). It combines a terminal multiplexer, GPU editor, OS sandbox, and policy-bound agent runtime in one workspace.

One local daemon, `srxd`, owns workspace state, snapshots, and policy enforcement. Six native surfaces connect to `srxd` through typed IPC without cloud lock-in:

| Surface | Role | Default Authority |
| :--- | :--- | :--- |
| `CLI` (`srx`) | Fast commands, scripts, and CI automation | Local workspace owner |
| `TUI` (`srx tui`) | Keyboard-first multiplexer inside any terminal | Local workspace owner |
| Desktop `GUI` (`srx-ui`) | Native GPU editor, panes, and visual review | Local workspace owner |
| Web (`app.sharbh.dev`, `v0.3.0`) | Origin-isolated remote browser client | Paired session ticket |
| Mobile and Tablet | Compact monitor and approval remote | Single-use QR pairing |
| `TV` Kiosk | Read-only 10-foot status wall | Read-only stream |

> [!NOTE]
> Hub routes on `sharbh.dev` and all routes on `sharbhdev.github.io/sharbh/` ship `0 B` JavaScript and `0 B` WebAssembly under `script-src 'none'`. Interactive routes (`/learn/studio/` and `/learn/play/<slug>/`) load SRI-pinned WebAssembly inside route-scoped CSP airlocks on `sharbh.dev` only. Live browser workspaces run on a separate origin starting at `v0.3.0`.

## 2. Key Terms You Need First

Learn these five terms before you open a runtime specification:

* **`ADE` (Agentic Development Environment):** One workspace that pairs code editing, terminals, sandboxes, and policy-bound AI agents.
* **`CAS` (Content-Addressable Storage):** Immutable object storage that records files and agent state together.
* **`HolisticCheckpoint`:** A two-phase snapshot that lets `/undo` revert file edits and agent context as one atomic step.
* **`Trishula Axes`:** Three independent safety controls for `Autonomy`, `Sandbox` (`Tier 1` to `Tier 3`), and `Egress` (`Airgap-Local`, `LAN/VPN-Mesh`, `Internet-Relay`).
* **`srxd` and `srx-relay`:** `srxd` executes policy checks locally; `srx-relay` forwards opaque end-to-end encrypted traffic without payload access.

## 3. Clean-Room Verdict Tiers

Every external project in the Sharbh audit carries exactly one verdict tier. Read the badge text, not color alone, when you scan tool tables:

| Verdict | Meaning | Action in Sharbh |
| :--- | :--- | :--- |
| `Supersede` | Core ADE surface or workflow | Build a first-party pure-Rust `Apache-2.0` replacement inside Sharbh. |
| `Foundation` | Permissive commodity building block | Wrap the crate or open protocol behind a first-party Sharbh trait. |
| `Interop` | Optional external ecosystem target | Invoke out-of-process only when a user requests that target. |
| `Disqualified` | Incompatible license, risk, or archive | Exclude all code, prompts, templates, and runtime linkage. |

Review the repository rules in [AGENTS.md](../AGENTS.md) before you add any dependency or dossier.

## 4. Brand and Iconography Rules

Sharbh uses non-color visual signals so status badges stay clear for all readers. Follow these rules in docs, UI views, and pull requests:

* Pair every status badge with a crisp icon and explicit text label.
* Use the seven polarity themes derived from `brand/tokens.toml` and verify contrast floors (`4.5:1` text, `3:1` icons, `7:1` focus rings).
* Never place text, badges, or gradients on top of `hero.jpg` or `face.jpg`.
* Use pure Mermaid `flowchart TD` or `flowchart LR` diagrams instead of ASCII art.

Read the full visual rules in [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md).

## 5. Safe First Contribution Workflow

Use this loop for your first change in the repository:

1. Fork the repository and check out a feature branch (or use a portable worktree via `$SRX_WORKTREE_ROOT`).
2. Run `cargo xtask install-hooks` to enable path-scoped checks.
3. Run `cargo xtask docs check` when you change Markdown files.
4. Keep each commit small, focused on one logical change, and add `-s` for DCO 1.1 (`Signed-off-by:`).
5. Push your branch to your fork and open a pull request. Read [CONTRIBUTING.md](../CONTRIBUTING.md) for maintainer SSH rules.

When an agent step makes a bad edit in a Sharbh workspace, run `/undo`. Two-phase `CAS` recovery restores both your files and agent state while the monotonic audit log keeps every event.

## 6. Recommended Next Steps

Play these interactive browser labs on `sharbh.dev` (route-scoped CSP airlock) to test your understanding:

* **[CAS `/undo` Time-Machine (`undo`)](https://sharbh.dev/learn/play/undo/):** Trace how snapshots revert code without erasing audit history.
* **[Trishula Matrix (`lattice`)](https://sharbh.dev/learn/play/lattice/):** Pair `Autonomy`, `Sandbox`, and `Egress` axes safely for common tasks.

After those drills, move on to the [Developer Handbook](developer.md) to explore token budgets and `Cedar` policy invariants.
