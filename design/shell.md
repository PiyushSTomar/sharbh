# Sharbh v0.1.0 Minimal Shell Delta (Superseded Pointer)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Superseded by [workbench.md](./workbench.md) Wave 3
* **Date:** 2026-12-26
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Workbench RFC](./workbench.md) | [Sublime Parity](./sublime.md) | [OpenCode Surfaces](./opencode.md) | [Unified Workbench](./unified.md) | [Zed Parity](./zed.md) | [Antigravity Workbench](./antigravity.md) | [Morph Design](./morph.md) | [Surfaces Spec](../specs/surfaces.md) | [Protocol Spec](../specs/proto.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0019](../adr/0019-licensing.md) | [Editor Research](../research/editor.md)

---

## Overview

This document records the reconciled decisions from the 5-stage EGM review of the earlier `design/shell.md` draft. [workbench.md](./workbench.md) Wave 3 is now the single authority for the `v0.1.0` default shell, `PartRegion` topology, `workbench-layout.v2.json`, `srx-webview` boundary, `srx-proto` drawer opcodes, and `srx-mobile` `postcard` tail order.

Editor parity (`FF-175`–`FF-178`, Waves 1–4, and Post-Wave 4 wiring errata) remains in [sublime.md](./sublime.md).

## Reconciled Decisions

| Topic | Earlier Draft (`shell.md`) | Authoritative Decision ([workbench.md](./workbench.md) Wave 3) |
| :--- | :--- | :--- |
| **Shell authority** | Standalone 2-zone shell spec | Single authority in [workbench.md](./workbench.md) Wave 3 across `shell.md`, `opencode.md`, `unified.md`, `zed.md`, and `antigravity.md`. |
| **Dock topology** | Single right `ToolDrawer` (conflicted with `ToolMountKind`) | Six `PartRegion` entities; orthogonal bottom `TerminalDock` (`Cmd+J`) and right `ToolDrawer` (`Review`, `Media`, `Browser`, `Plugins`, `Background Tasks`). |
| **`srx-kit` feature gate** | `PartRegion` inside unconditional `tools.rs` | Extract `PartRegion` IDs from `#[cfg(feature = "editor")]` so `srx-kit --no-default-features --features std` and `srx-mobile` compile. |
| **Layout persistence** | `shell-layout.v2.json` | Single additive `workbench-layout.v2.json` (`0o600`, `O_NOFOLLOW`, `flock`/`LockFileEx`, atomic rename, `.bak` rotation, `<= 16 KiB`). |
| **`CapFlags` and opcodes** | `1 << 28` and `0x00C2..=0x00C5` (collided with `opencode.md`) | `CapFlags::SHELL_DRAWER_V1 = 1 << 29` (after `QUOTA_POOL_V1 = 1 << 28`); disjoint `0x00C2..=0x00CD` table (`0x00B7` and `0x00CE..=0x00CF` free). |
| **`srx-webview` (`v0.1.0`)** | Live `srx-webview` + `srx-webview::pdf` | Honor [ADR-0001](../adr/0001-ui.md): zero embedded WebViews and zero DNS in `srxd` in `v0.1.0`. Use `@eN` snapshots + OS handoff (`pdf.rs` is a hash-stripe stub). |
| **Inline `Media` cap** | `<= 64 MiB` RGBA LRU in `srx-ui` | `<= 10 MiB` input (distinct from `MAX_MEDIA_FILE_BYTES = 512 MiB`), `<= 2048×2048`, `<= 16 MiB` decoded RGBA, evict on close. |
| **`srx-web` `0 B` JS media** | `<img src="blob:">` + `media-src 'self' blob:` | Same-origin `GET /api/v1/media/blob` with `Content-Security-Policy: sandbox`, `X-Content-Type-Options: nosniff`, and `img-src 'self'` (zero `blob:` URLs, zero `media-src`). |
| **`srx-mobile` wire queue** | Unordered `postcard` tails; single `pop_front()` queue | Ordered tails (`IngestDeltaChunk`, `SessionDeltaBatch`, `TerminalGridPatch`, then `BgTasksSummary`, `MediaMeta`, `WorkerHealth`) plus non-droppable Control lane for `ApprovalReady`. |
| **Shortcuts and pacing** | `Tools / Cmd+K`, `Primary+K Primary+K`, `Cmd+E`, local `Dormant0Hz` | Inherit [surfaces.md](../specs/surfaces.md) §3.7 (`Cmd+Shift+P` launcher, `Cmd+P` `Open File`, `Cmd+Alt+M` morph, `Primary+K` chords) and [morph.md](./morph.md). |
| **Surfaces** | Five surfaces (omitted `CLI`) | Six native surfaces (`CLI`, `TUI`, `Desktop`, `Web`, `Mobile`, `TV`). |
| **Relay drift note** | Claimed `/api/v1/daemon/delta` missing | Verified present at `crates/srx-relay/src/gateway.rs:1375`. |

## Consolidation Policy

* Keep [sublime.md](./sublime.md) scoped to implemented `FF-175`–`FF-178` editor parity plus its Post-Wave 4 wiring errata.
* Route all future shell, drawer, persistence, and `srx-webview` milestone updates to [workbench.md](./workbench.md) Wave 3.
* Keep this file as an indexable pointer so `srx-site` and `srx-docgen` links remain valid.

---

## Research Evidence Base

| Paper | Authors / Year / Title | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- | :--- |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | Miller (1968), *Response time in man-computer conversational transactions* | `adopt` | [editor](../research/editor.md) | Grounds the `< 100 ms` cold-start Frame-0 threshold; `< 16 ms` comes from the 60 Hz frame budget. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | Boucher, Anderson (2021), *Trojan Source: Invisible Vulnerabilities* | `threat` | [editor](../research/editor.md) | Requires BiDi and control-character stripping on untrusted browser snapshots. |

---

*Drafted with EGM (Elephant and Goldfish Model)*
