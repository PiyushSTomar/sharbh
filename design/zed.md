# Sharbh v0.1.0 Zed Editor and Zed Delta Full Multi-Surface Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9

This document specifies clean-room `Apache-2.0` parity for **Zed Editor** and **Zed Delta** across every Sharbh surface (`FF-155`–`FF-166`, `FF-204`–`FF-207`).
It excludes all `GPL-3.0` and `AGPL-3.0` code (`zed`, `delta-claude`), proprietary `DeltaDB`, Zed Cloud billing, and telemetry.

```mermaid
flowchart LR
    Cfg["Passive .zed JSONC (srx-kit)"] --> Ui["Desktop GPUI (srx-ui)"]
    Cfg --> Tui["Terminal TUI (srx-tui)"]
    Cfg --> Web["Zero-JS Web /delta (srx-web)"]
    Daemon["srxd DeltaDaemonState (0x00B8..0x00BF)"] --> Ui
    Daemon --> Tui
    Daemon --> Web
    Daemon --> Mobile["Mobile Companion (srx-mobile)"]
    Vcs["srx-vcs DeltaLog"] --> Cli["CLI srx zed / srx delta"]
    Site["sharbh.dev /zed and /migrate/zed"] --> Docs["design/zed.md"]
```

## 1. Surface Coverage

| Surface | Crate | Capabilities | Security Boundary |
| --- | --- | --- | --- |
| Core Configs | `srx-kit` | Passive JSONC importers for `settings.json`, `keymap.json`, `debug.json`, `snippets/*.json`, `themes/*.json`. | Tighten-only merge. Strip unsafe keys, env overrides, and cloud URLs. |
| Provenance Engine | `srx-vcs` | Causal `DeltaLog` keyed on `ChangeId` and `patch_hash`, `ACP v2` event bridge, `Agent Blame`, virtual worktrees, immutable rewind. | Keyed BLAKE3 prompt digests only. Refuse `delta.dev`, `zed.dev`, and `zed.industries`. |
| Daemon RPC | `srx-proto`, `srxd` | Live `CMD_DELTA_*` opcodes (`0x00B8`–`0x00BF`): snapshot, record op, fork, switch, rewind, blame, comment, share. Atomic `delta_state.json` persistence (`0600`, `O_NOFOLLOW`, keyed HMAC key only). | Worker plane denied on mutations. Zero `gix` linkage in `srxd`. Zero raw prompts on disk. |
| Desktop GPUI | `srx-ui` | Relative line numbers, Git gutter marks, inline Edit Prediction, Inline Assistant, EOL `Agent Blame`, Classic/Delta toggle, Zed theme `players` peer cursor colors, full 8/8 `CMD_DELTA_*` live write-through (incl. `CMD_DELTA_RECORD_OP`), thread bar `Switch`/`Rewind`/live `Resolve`, virtual worktree and comment lists. | `K-INV-15` clean. Fail-closed workspace trust with TV kiosk guard. `TvKioskReadOnly` enforced. |
| Terminal TUI | `srx-tui` | `/zed` config import, style toggles, trust-gated task/debug, live `srxd` `/delta` fork/switch/rewind/blame/comment/resolve/share with offline fallback, Delta status badge. | Read-only kiosk guard. Secret and BiDi scrubbing on all lines. |
| Web Surface | `srx-web` | Workspace nav links to `/delta`. Zero-JS strict-CSP `GET /delta` and `GET /delta/thread` with `?thread=`, `?worktree=`, and `?blame=` filters and Virtual Worktrees list. Authenticated `/api/v1/daemon/delta{,/record,/fork,/switch,/rewind,/blame,/comment,/share}` JSON endpoints (8/8 RPCs). | `POST /delta` returns `405`. Unauthenticated API returns `401`. Strict blame path validation blocks traversal. |
| Mobile Companion | `srx-mobile`, `app/apple`, `app/android` | `MobileDeltaHubState` plus native SwiftUI and Jetpack Compose Delta views, `GatewayClient` `/api/v1/daemon/delta*` calls, and `srx://thread/` validation. | Frozen 8-symbol `srx_mobile.h` C-ABI unchanged. TV mutations blocked. Cloud hosts refused. |
| CLI DX | `srx` | `srx zed {import,audit}`, `srx delta {record,worktrees,comments,share,audit,status,log,blame,fork,switch,rewind,comment}`, plus `srx [path[:line[:col]]]`, `--diff`, `--wait`, `--add`, `--new`. | Typed `argv` validation. No shell interpolation. |
| Website | `srx-site` | Zero-JS, zero-WASM `/zed/`, `/migrate/zed/`, `/docs/guides/zed/`, `/schema/zed-settings.json`, and `/schema/delta-rpc.json` on `sharbh.dev`. | Strict CSP. `Full`-mode dossier link guards. |

## 2. Live Delta RPC Contract (`0x00B8`–`0x00BF`)

| Opcode | Name | Plane | Purpose |
| --- | --- | --- | --- |
| `0x00B8` | `CMD_DELTA_SNAPSHOT` | Read | Return active virtual worktree, causal ops, worktrees, and anchored comments. |
| `0x00B9` | `CMD_DELTA_RECORD_OP` | Control | Append scrubbed causal op and remap line-anchored comments. |
| `0x00BA` | `CMD_DELTA_WORKTREE_FORK` | Control | Fork lightweight virtual worktree at an existing op ID. |
| `0x00BB` | `CMD_DELTA_WORKTREE_SWITCH` | Control | Change the active virtual worktree pointer. |
| `0x00BC` | `CMD_DELTA_REWIND` | Control | Rewind worktree head pointer without deleting immutable ops. |
| `0x00BD` | `CMD_DELTA_BLAME` | Read | Resolve latest causal op for `file_path:line_1based`. |
| `0x00BE` | `CMD_DELTA_COMMENT` | Control | Add or resolve a line-anchored review comment. |
| `0x00BF` | `CMD_DELTA_SHARE` | Control | Emit `srx://thread/<id>?relay=<url>` for self-hosted relays only. |

## Research Evidence Base

* Causal provenance for untrusted IDE extensions informs strict `.zed/` trust gates and passive JSONC loading ([VSGuard](https://arxiv.org/abs/2612.22547v1)).
* Agent change review and risk signals inform `Agent Blame` and anchored review comments ([SmartLens](https://arxiv.org/abs/2611.34377v1)).
* Inline edit prediction research informs single-word accept workflows and minimal interruption ([Next Edit Prediction](https://arxiv.org/abs/2508.10074v2)).
* Invisible Unicode and BiDi attack research mandates control-character scrubbing on every surface ([Trojan Source](https://arxiv.org/abs/2111.00169v2)).
* Causal operation ordering and fine-grained differencing inform `DeltaLog` and comment offset remapping ([Chronofold](https://doi.org/10.1145/3380787.3393680), [Fine-Grained Differencing](https://doi.org/10.1145/2642937.2642982)).
