# Sharbh Minimalist Workbench and Tool Pane (Superseded Pointer)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Superseded by [workbench.md](./workbench.md) Wave 3
* **Date:** 2026-12-26
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Workbench RFC](./workbench.md) | [Shell Pointer](./shell.md) | [Unified Workbench](./unified.md) | [Sublime Parity](./sublime.md) | [Morph Design](./morph.md) | [Surfaces Spec](../specs/surfaces.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0019](../adr/0019-licensing.md) | [Editor Research](../research/editor.md)

---

## Overview

This document records the reconciled decisions from the six-reviewer design audit of the earlier `design/antigravity.md` draft. [workbench.md](./workbench.md) Wave 3 is the single authority for the Sharbh `v0.1.0` default shell, `PartRegion` topology, `workbench-layout.v2.json`, `DaemonWorker` contract, and `srx-webview` isolation boundary.

## Reconciled Review Decisions

| ID | Earlier Draft (`antigravity.md`) | Authoritative Decision ([workbench.md](./workbench.md) Wave 3) |
| :--- | :--- | :--- |
| `B-01` | Fourth competing workbench spec named after a rival tool | Consolidate authority into [workbench.md](./workbench.md) Wave 3; keep this file as a pointer only. |
| `B-02` | New `WorkbenchStore`, `IdeMode`, `SurfaceClass`, `SemanticActionId`, `xtask bench workbench`, 4 entities | Reuse `DesktopShell`, lazy-boxed `IdeWorkbenchController`/`IdeSubsystemsState`, `WorkspaceMode::IdeFull`, `srx_proto::SurfaceKind`, `KeybindingResolver`, `crates/srx-drive`, and all six `PartRegion` slots. |
| `B-03` | Single `srx-webview` process with `RLIMIT_AS 64 MiB`, no binary frame tag, `resvg` `text` off | For `v0.2.0`, split `--mode media` and `--mode browser`; use OS resident limits, `500 ms` supervisor kill, `0x01`/`0x02` frame tag, `FORBIDDEN_PDF_ACTIONS` scan, and `resvg` `features = ["text"]`. Pass confined local paths to OS A/V players. |
| `B-04` | Single-thread flat FIFO `DaemonWorker`, global `worktree_epoch`, guard in `srx-proto` | Split RPC and push-reader threads across UDS and Windows Named Pipes (`OwnedIpcHandle`). Use three priority lanes, `(WorktreeId, SessionId, stream_seq)` routing, and an `srx-ui`-boundary guard. |
| `B-05` | Phase 0 panic before Phase 2 migration; unnamed `IdeFull` presenter | Migrate callers and tests in the same phase that deletes each enum. Name `IdeWorkbenchController` and `IdeSubsystemsState` as `IdeFull` presenters. |
| `B-06` | Missing `Risks and Mitigations`; unlinked `"Rejected by author:"` lines | Add `DaemonWorker`, approval TOCTOU, and image-decode rows to Wave 3 Risks and Mitigations. Base rejections on technical trade-offs. |
| `B-07` | Long sentences, `-ing` verbs, `file:///` links, `*Drafted with EGM*` footer | Apply ASD-STE100 Issue 9 prose, IEC `MiB`/`KiB` units, repo-relative links, and zero internal workflow tags. |
| `M-01` | `4096×4096` (`64 MiB`) raster decode inside `srx-ui` LRU (`32 MiB`) | Decode local `v0.1.0` PNG/JPEG/WebP off-thread on GPUI's background executor within one shared `<= 32 MiB` cap (`<= 2048×2048`, `<= 16 MiB` RGBA8). |
| `M-02` | Hash-bound approvals without server check; UI-side LLM pill cap | Verify `payload_blake3: [u8; 32]` in `srxd` inside `ApprovalDecideReq`. Generate `<= 2 KiB` pill summaries and CAS handles in `srxd`/`srx-agent`. |
| `M-03` | Unauthenticated `srx-web` media route; omitted `Tablet` details | Reuse `GET /api/v1/media/blob` with `sandbox` CSP and `nosniff`, plus explicit six-surface bounds in [workbench.md](./workbench.md) Wave 3. |
| `M-04` | `WorkbenchLayoutV2` without `repo_root_hash` | Key `workbench-layout.v2.json` by `repo_root_hash` so concurrent windows never overwrite each other. |
| `M-05` | Redundant runtime `SurfaceCapabilities`; unaddressed `refresh_derived()` | Keep surface capability rules normative in [surfaces.md](../specs/surfaces.md) and defer `EditorDocument::refresh_derived()` off file open. |
| `M-06` | Range SLOs (`150–180 MiB`) and `< 150 ms` drift | Inherit `< 100 ms` Frame-0, `<= 180 MiB` PSS, `<= 2.0 MiB` WASM, and VRR `InteractiveNative` pacing from [workbench.md](./workbench.md) and [morph.md](./morph.md). |
| `M-07` | Undefined `INV-SURF-*`, `Cedar`, and `Track A/B` terms | Inherit canonical definitions and cross-references from [workbench.md](./workbench.md) and [surfaces.md](../specs/surfaces.md). |

## Consolidation Policy

* Route all shell, drawer, persistence, `DaemonWorker`, and `srx-webview` updates to [workbench.md](./workbench.md) Wave 3.
* Keep this file as a stable pointer so existing repository links stay valid.
* Name new canonical shell specifications after Sharbh subsystems, not external rival tools.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Loop-Blinn curve rendering informs antialiased GPU text and batched terminal output. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | UI toolkit survey supports one canonical shell authority over parallel tab taxonomies. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Response-time thresholds (`100 ms`) ground off-thread `DaemonWorker` IPC and deferred Frame-0 boot. |
