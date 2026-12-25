# Sharbh 0.1.0 T3 Code Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented
* **Date:** 2026-12-24
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Feature Freeze](../features/freeze.md) | [Roadmap](./roadmap.md) | [Surfaces Spec](../specs/surfaces.md) | [Settings Matrix](./settings.md) | [T3 Code Dossier](../dossiers/t3code/README.md)

---

## Overview

This guide specifies full T3 Code parity inside Sharbh `v0.1.0` Checkpoint `0J` (`FF-187`–`FF-194`). It adds zero new crates beyond the frozen `38` `v0.1.0` (`44` total) workspace crates.

Sharbh delivers complete parity with T3 Code (`https://github.com/pingdotgg/t3code` and `https://t3.codes`) across seven dimensions. Those dimensions are Views, Workflows, UI, UX, DX, Settings, and Website documentation. All runtime code stays pure Rust under `Apache-2.0` (`ADR-0019`) with `#![forbid(unsafe_code)]`.

## Architecture

```mermaid
flowchart LR
    CLI["srx up / serve / status / connect --qr"] --> SRXD["srxd Control Plane (127.0.0.1:3773)"]
    IMP["srx import-t3 t3.json (Fail-Closed)"] --> SRXD
    SRXD --> DB["SQLite STRICT Tables (threads, queue, checkpoints)"]
    SRXD --> GIT["Worktree Git Engine (commit, push, pr-draft)"]
    SRXD --> GUI["Desktop GUI (srx-ui GPUI)"]
    SRXD --> TUI["SSH TUI (srx-tui Ratatui)"]
    SRXD --> WEB["Web Companion (srx-web, 0 B JS)"]
    SRXD --> RLY["Opt-In Relay (srx-relay / iroh P2P)"]
```

## Seven-Dimension Parity Matrix

| Dimension | T3 Code (`t3.codes`) | Sharbh `v0.1.0` (`0J`) |
| :--- | :--- | :--- |
| **Views** | Desktop, Web, iOS, Android threads and diffs | Thread Hub, Checkpoints, PR Drafts, and Pending Approvals across Desktop, TUI, and Web |
| **Workflows** | `t3 up`, thread swaps, worktrees, PR actions | Create, swap, steer, queue, handoff, checkpoint, revert, commit, push, PR draft, and `t3.json` import |
| **UI** | Electron + Chromium + Node.js (`t3` server) | Native GPUI desktop, Ratatui SSH TUI, and zero-JS HTML web companion |
| **UX** | Command menu, quick pairing, diff preview | `Cmd+K` palette entries, TUI slash commands, `srx up --yes`, and QR pairing approval |
| **DX** | `t3 up`, `serve`, `status`, `connect`, env vars | `srx up --yes`, `serve`, `status`, `connect --qr`, `thread inspect`, `thread steer`, `import-t3` |
| **Settings** | Per-repo `t3.json` and global preferences | Shared `WorkspaceSettingsModel` with tighten-only untrusted repo precedence |
| **Website** | `https://t3.codes` product documentation | Published `0 B JS` pages at `/t3code/`, `/migrate/t3code/`, `/guides/t3code/`, and `/docs/guides/t3code/` |

## Views

### Desktop GUI (`srx-ui`)

* **Left Rail Thread Hub:** Displays thread count, `+ New`, active thread selection, provider/model badges, turn counts, and queue depth.
* **Quick Action Strip:** Exposes `Swap`, `Ckpt`, `Handoff`, and `PR Draft` buttons directly inside the sidebar for non-kiosk sessions.
* **Sessions Tab Card:** Shows provider filter chips, clickable Thread Hub inbox, composer-wired `Steer` and `Queue`, per-checkpoint `Revert`, `Archive`, queued prompts, `Commit`, `Push`, and `PR Draft`.
* **Settings Modal:** Exposes all ten persisted T3 Code settings as interactive chips (`PR Base`, `Port`, `Device Approval`, `Hooks`, `Auto Checkpoint`, `Quota`).
* **Latest PR Draft Preview:** Shows the offline PR draft title, head branch, and base branch after generation.
* **Three-State Pairing Console:** Distinguishes `pending approval`, `active`, and `revoked` devices and exposes a clickable `Approve` button.

### SSH TUI (`srx-tui`)

* **Header Status Bar:** Displays `Threads: N` and `Pending Devices: M` alerts beside active mode and theme badges.
* **Sessions Pane:** Lists Thread Hub summary counts and top active threads with `*` selection markers and turn/queue counters.
* **Agents Overlay:** Reports live thread count and pending device approvals alongside subagents and swarm events.
* **Settings Overlay:** Renders all shared T3 Code settings directly from `WorkspaceSettingsModel`.

### Web Companion (`srx-web`)

* **Zero-JS Strict CSP:** Ships `0 B` JavaScript, zero inline `style` attributes, and zero browser storage tokens (`INV-SURF-06`).
* **Pending Device Approvals Panel:** Renders unapproved devices with one-click `Approve` forms for Operator sessions and read-only badges for Observers.
* **Thread Hub Forms:** Provides Operator POST routes for create, swap model, steer, queue, handoff, checkpoint, revert, and archive.
* **Checkpoints and Queue Views:** Lists up to four checkpoints per thread with guarded `Revert` forms and queued prompt badges.
* **Worktree Git Actions:** Provides Operator POST routes for commit, policy-gated push, and offline PR draft generation.
* **BYO Quota Telemetry:** Shows model name, token counts, cost versus task cap, and breaker state when `show_byo_quota_telemetry` is true.
* **Control-Plane Settings Form:** Displays live `CMD_SETTINGS_GET` values and edits all ten T3 Code keys, including port and port offset.
* **Zero-JS Provider Filter:** Filters thread cards by `All`, `claude`, `codex`, `opencode`, or `local` with pure CSS `:has()` rules.
* **Prefilled Defaults:** Pre-selects provider, `env_mode`, prompt delivery mode, and PR base branch from live persisted settings.

## Workflows

1. Start the local control plane with `srx up --yes --no-browser`.
2. Verify daemon state, thread count, pending device approvals, and `t3.json` migration hints with `srx status`.
3. Preview an existing `t3.json` file safely with `srx import-t3 t3.json`.
4. Create a worktree-isolated thread with `srx thread create "Auth fix" --provider claude --model default`.
5. Send an immediate follow-up instruction with `srx thread steer <id> "Keep existing API signatures"`.
6. Inspect combined thread metadata, queue depth, and checkpoints with `srx thread inspect <id>`.
7. Save a Git tree checkpoint and guard rollbacks with `--expected-tree` to prevent silent overwrites.
8. Issue a pairing card with `srx connect --qr` and approve the device with `srx pair approve <device_id>`.

## UI and UX

### `Cmd+K` Command Palette (`srx-ui`)

* `Thread Hub: New Thread`
* `Thread Hub: Cycle Provider / Model`
* `Thread Hub: Save Turn Checkpoint`
* `Thread Hub: Revert Latest Checkpoint`
* `Thread Hub: Handoff to Next Provider`
* `Thread Hub: Archive Active Thread`
* `Worktree: Commit Staged Changes`
* `Worktree: Push Branch (Policy-Gated)`
* `Worktree: Draft Pull Request`
* `Pairing: Approve Pending Device`

### TUI Slash Commands (`srx-tui`)

* `/thread [new <title>|steer <prompt>|queue <prompt>|send <prompt>|archive [id]|filter <provider>]`
* `/model <provider> [model]`
* `/handoff <provider> [model]`
* `/checkpoint [label]`
* `/checkpoints`
* `/queue`
* `/revert <checkpoint_id> [tree_oid]`
* `/commit <worktree_id> <message>`
* `/push <worktree_id> [remote]`
* `/pr <worktree_id> [base_branch]`
* `/connect`

## DX

Sharbh mirrors T3 Code environment overrides with fail-closed validation:

* `SRX_HOST` defaults to `127.0.0.1`. Non-loopback bindings require `--lan`.
* `SRX_PORT` defaults to `3773`.
* `SRX_PORT_OFFSET` adds a bounded instance offset up to `1000`.
* `SRX_INSTANCE` isolates daemon state directories under `instances/<slug>`.
* `srx up --yes` performs non-interactive startup and preserves fail-closed sandbox, hook, and device-approval defaults.
* `srx status` prints actionable hints when devices wait for approval or when `t3.json` exists in the current directory.

## Settings

`WorkspaceSettingsModel` in `srx-kit` shares all T3 Code preferences across Desktop, TUI, Web, and Mobile:

| Setting Key | Default | Untrusted Repo Rule |
| :--- | :--- | :--- |
| `default_thread_provider` | `claude` | Override allowed |
| `default_thread_env_mode` | `worktree` | Override allowed |
| `default_prompt_delivery` | `steer` | Override allowed |
| `auto_checkpoint_per_turn` | `true` | Override allowed |
| `default_pr_base_branch` | `main` | Override allowed |
| `control_plane_port` | `3773` | Global only |
| `control_plane_port_offset` | `0` | Global only |
| `t3_untrusted_hooks_blocked` | `true` | Tighten-only |
| `require_approval_for_new_devices` | `true` | Tighten-only |
| `show_byo_quota_telemetry` | `true` | Global only |

All keys are indexed in `search_settings()`. Users can search `3773`, `t3.json`, `steer`, `worktree`, or `device` from the Settings modal.

Sharbh persists all ten keys inside `<state_dir>/antigravity_settings.yaml` through `CMD_SETTINGS_GET` and `CMD_SETTINGS_UPDATE`. Desktop, Web, and TUI synchronize these persisted defaults on each refresh. Untrusted projects cannot weaken hook checks or device approval, and cannot change global port or quota keys. Live `srxd` RPC handlers enforce `require_approval_for_new_devices`, `default_thread_provider`, `default_pr_base_branch`, and `auto_checkpoint_per_turn` automatically.

## Mobile, TV Wallboard, and Website Product Pages

### Mobile Surfaces (`srx-mobile`, `app/apple`, `app/android`)

* **Pure-Rust Core (`srx-mobile`):** Tracks `MobileThreadHubState` (`MAX_MOBILE_THREADS = 64`), pending device counts, provider cycling, and fail-closed defaults inside the frozen 8-symbol C-ABI boundary.
* **Apple SwiftUI (`app/apple`):** Ships provider filter, per-checkpoint `Revert`, `Archive`, BYO quota caption, pending device approvals with `Approve`, and all ten editable settings.
* **Android Compose (`app/android`):** Mirrors Apple with provider filter chips, `Archive`, per-checkpoint `Revert`, live `UsageSummary` quota telemetry, device approvals, and `Port Offset`.

### 10-Foot TV Wallboard (`srx-web /tv`)

* Renders a read-only `Thread Hub` KPI counter and up to four active thread titles sanitized with `TvSanitizedView`.
* Emits zero `<form>` elements, zero session tokens, zero secrets, zero `<script>` tags, and zero inline `style` attributes.

### Website Product Pages (`srx-site`)

* Publishes `/t3code/`, `/migrate/t3code/`, `/guides/t3code/` (`gh-pages`), `/docs/guides/t3code/` (`sharbh.dev`), and `/schema/t3code.json`.
* Adds cross-links through `PARITY_HUB_LINKS` in `/`, `/docs/`, `/surfaces/`, `/workflows/`, `/config/`, and `llms.txt` with `0 B` JavaScript and `0` broken links.

## Security and Clean-Room Boundary

* **No Electron or Node.js:** Sharbh replaces the Electron shell and Node.js server with native pure-Rust binaries.
* **No Unsandboxed `t3.json` Hooks:** `srx import-t3` neutralizes lifecycle hooks by default and rejects untrusted execution.
* **No Hosted Relay Default:** `AirgapLocal` stays the default egress tier; remote pairing requires opt-in self-hosted `srx-relay` or LAN mode.
* **Mandatory Device Approval:** Newly paired devices default to `approved = false` until an Operator approves them.
* **Secret-Scrubbed Handoffs:** Cross-agent handoffs redact sensitive tokens through `LinearSecretMatcher` before target context injection.
* **Role Separation:** Web companion routes require valid session tokens and return `403` (`SRX-WEB-E05`) for Observer writes.

## Research Evidence Base

Sharbh evaluates multi-agent thread workflows and repository patch correctness against public software-engineering benchmarks, including [SWE-bench](https://arxiv.org/abs/2310.06770) and [SWE-bench Goes Live!](https://arxiv.org/abs/2505.23419).
