# Subscription Quota Tracking, Multi-Account Rotation, and Minimal Tool Canvas

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Implemented (`v0.1.0`)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Decision Record:** [ADR-0030](../adr/0030-quota.md)

## Overview

This document specifies Sharbh's subscription quota tracker, multi-account credential rotator, and minimal tool canvas across all six surfaces. The design replaces cluttered startup chrome with a calm worktree rail, a focused tool canvas, and one ambient quota pill.

Sharbh tracks rolling-window provider quotas (`Burst`, `5h`, `7d`, `30d`) with official rate-limit headers and local token accounting. It never scrapes private web endpoints or browser cookies.

## Goals

* Reduce default desktop chrome to a 3-tool canvas (`Terminal`, `Review`, `Files`) with one ambient quota pill and one conditional alert slot.
* Keep mobile navigation calm on a 4-tab shell (`Chat`, `Approvals`, `Workspace`, `Settings`) with `Files` and `Quota` inside `Workspace`.
* Pin sticky credential leases by `(provider, thread_id)` to retain upstream KV prompt caches across turns.
* Enforce `Cedar` Trust Equivalence Rings (`Org-ZDR`, `Personal`, `Local`, `Mesh`) and two-tier `Draining` soft-cap hysteresis.
* Persist quota state additively in `KERNEL_V9_DDL` without breaking frozen `v1` wire, layout, audit, or mobile C-ABI contracts.
* Stream media files with symlink-checked `O_NOFOLLOW` `pread` slices (`<= 4 MiB`) and validate full SVGs (`<= 1 MiB`) before slicing.
* Enforce `ReadOnlyKiosk` (`403 Forbidden`) server-side in both `srxd` and `srx-relay`.

## Non-Goals

* Do not scrape private consumer quota endpoints or steal browser session cookies.
* Do not link Chromium, CEF, `wry`, `tao`, `webkit2gtk`, or copyleft media decoders into `srx-ui`.
* Do not ship embedded `srx-webview` `Browser` or streaming `Media` in `v0.1.0` (deferred to `v0.2.0`).
* Do not enable `srx-mesh` spillover by default before `v0.4.0` ([ADR-0022](../adr/0022-mesh.md)).
* Do not perform silent mid-thread downgrade to local models, silent paid spillover, or silent cross-ring rotation.
* Do not modify frozen `UsageSummaryResp` (`0x006D`), `AuthProvider*` (`0x0094`), `WorkbenchLayoutV1`, `srx-audit.db` (`user_version = 1`), or 8-symbol `srx_mobile.h`.

## Technical Plan (Architecture)

```mermaid
flowchart LR
    UI["Desktop (srx-ui) / TUI / CLI"] -->|"CapFlags::QUOTA_POOL_V1 (0x032C-0x032E)"| SRXD["srxd (Lane::Pty / Lane::Quota)"]
    WEB["Zero-JS Web (srx-web)"] -->|"Local UDS / CSRF forms"| SRXD
    MOB["Apple & Android Companion"] -->|"HTTPS / SSE / SyncBatch under 256 KiB"| RELAY["srx-relay (ReadOnlyKiosk 403)"]
    RELAY -->|"quota_revision SSE + O_NOFOLLOW Range"| SRXD
    SRXD -->|"KERNEL_V9_DDL + token_epoch CAS"| DB["srx-kernel.db (v9)"]
    SRXD -->|"CMD_LLM_POOL_HYDRATE (0x032F)"| LLM["srx-llm serve (QuotaTracker + StickyCredentialPool)"]
    LLM -->|"2xx / 429 Official Headers"| QUOTA["Rolling Windows (up to 31 d)"]
```

### 1. Storage and Canonical Account Identity

* `srx-proto::llm` derives one deterministic 16-byte `account_id` using `ACCOUNT_ID_DOMAIN`, a non-PII 12-hex `account_fp`, and `scrub_handle_label`.
* `srx-store` migrates `srx-kernel.db` to `KERNEL_V9_USER_VERSION = 9` (`67` tables) after a `VACUUM INTO` `.pre-v9.bak` backup.
* New `STRICT` table `llm_account_quota_state` cascades on delete and guards updates with monotonic `pool_epoch`.
* `idx_llm_accounts_provider_label` enforces uniqueness on `(provider, handle_label)` while keeping `llm_accounts.status` inside its 4-value `CHECK` constraint.
* `cas_advance_llm_token_epoch` fences credential refresh races between `srxd` and `srx-llm serve`.

### 2. Wire Contracts and Non-Serial Lanes

* `CapFlags::QUOTA_POOL_V1` (`1 << 28`) gates `CMD_QUOTA_SUMMARY` (`0x032C`), `CMD_POOL_STATUS` (`0x032D`), `CMD_POOL_ACTION` (`0x032E`), and `CMD_LLM_POOL_HYDRATE` (`0x032F`).
* `srxd::rpc_lanes` routes session I/O to `Lane::Pty` (`8` permits), quota/pool calls to `Lane::Quota` (`4` permits), and hydration to `Lane::Relay`.
* `srx-llm` captures official `2xx` and `429` rate-limit headers into `QuotaTracker` (`MAX_QUOTA_WINDOW_MS = 31 d`) and tracks provenance (`OfficialHeader`, `LocalLedger`, `Reconciled`).
* `srx-llm` keeps a 256-entry `RotationDecisionRecord` ring for `srx llm pool explain` and propagates `EXT_TAG_TRACE_CTX`.

### 3. Surface Implementations

* **Desktop (`srx-ui`):** Ships the 3-tool switcher (`Terminal`, `Review`, `Files`), ambient quota pill, and `0 px`-when-nominal alert slot. Persists drawer preferences in sidecar `quota-panel.v1.json` (`<= 32 KiB`, `O_NOFOLLOW`) and sorts diffs by a 4-tier risk manifest before display.
* **CLI and TUI:** Exposes `srx llm pool {status,explain,switch,reset,drain,ring}` and `srx-tui` `/quota` and `/accounts` slash commands.
* **Relay (`srx-relay`):** Exposes `/api/v1/quota/summary`, `/api/v1/auth/pool`, `/api/v1/auth/pool/action` (`<= 16 KiB`), confined `/api/v1/files(/<rel>)`, `O_NOFOLLOW` `pread` `Range` `/api/v1/media(/<rel>)` (full-SVG validation `<= 1 MiB`), and `POST /api/v1/worktrees/apply-patch`. Preserves upstream `/api/v1/files/list`, `/api/v1/files/read`, and `/api/v1/media/stat`. Downgrades `X-Srx-Surface: tv|tv_kiosk` to `ReadOnlyKiosk` (`403`) fail-closed.
* **Web (`srx-web`):** Exposes `GET /api/v1/daemon/quota`, `GET /api/v1/daemon/pool`, operator-only `POST /workspace/daemon/pool/action`, and a zero-JS, zero-inline-style quota pill and pool card.
* **Mobile (`srx-mobile`, `app/apple`, `app/android`):** Appends tail-only `postcard` frames (`SyncQuotaPool`, `GetQuotaPool`, `PollSyncBatch`, `QuotaRevisionChanged`) after existing discriminants. Keeps `srx_mobile.h` frozen at `8` symbols (`SRX_MOBILE_ABI_VERSION = 1`) and cursor-paginates `SyncBatch` strictly under `256 KiB`.

## SWOT Analysis

| Axis | Assessment |
| :--- | :--- |
| **Strengths** | Zero private scraping, deterministic cache-preserving thread pinning, strict `TrustRing` boundaries, and `0 B` JS web parity. |
| **Weaknesses** | Off-device provider usage drifts local `Estimated` counters until the next official rate-limit header or `429` arrives. |
| **Opportunities** | Teams with multi-org seats, BYOK keys, and local fallbacks gain predictable spend and unified recovery UX. |
| **Threats** | Provider header renames trigger parse fallbacks; hostile workspaces can attempt path traversal, XSS SVGs, or kiosk privilege escalation. |

## STRIDE Threat Model

| Threat | Vector | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Forged `account_id` or stolen kiosk token attempting pool mutations | Deterministic `ACCOUNT_ID_DOMAIN` IDs; `srxd` and `srx-relay` enforce `ReadOnlyKiosk` `403` and `X-Srx-Surface` fail-closed downgrade. |
| **Tampering** | Stale `token_epoch` refresh overwrite, SVG script injection via `Range`, or `../` patch headers | `cas_advance_llm_token_epoch` CAS guard; full-SVG validation (`<= 1 MiB`) before slicing; strict patch path validator with `git apply --check`. |
| **Repudiation** | Silent account switches or quarantine overrides without audit trail | 256-entry `RotationDecisionRecord` ring, `EXT_TAG_TRACE_CTX`, and `srx llm pool explain`. |
| **Information Disclosure** | Raw emails, `keyring_ref`, or API keys leaked over relay, web, mobile, or telemetry | Non-PII 12-hex `account_fp`, `scrub_handle_label`, BiDi/control stripping, and `LinearSecretMatcher` redaction. |
| **Denial of Service** | `512 MiB` media buffers, `1 Hz` 7-RPC SSE storms, or `Lane::Serial` starvation | `O_NOFOLLOW` `pread` `<= 4 MiB` chunks, `quota_revision`-gated SSE, `Lane::Pty`/`Lane::Quota`, and `< 256 KiB` mobile `SyncBatch`. |
| **Elevation of Privilege** | Cross-trust-ring rotation (`Org-ZDR` to `Personal`) or untrusted workspace weakening defaults | `Cedar`-enforced `TrustRing` equality, `allow_paid_spillover = false`, and `tighten_only` clamping. |

## Competitive Positioning and TCO

| Capability | Typical Wrapper ADE | Sharbh `v0.1.0` |
| :--- | :--- | :--- |
| Quota source | Private web scraping or manual guesses | Official `2xx`/`429` headers fused with local ledger (`Measured` vs. `Estimated`) |
| Multi-account routing | Round-robin (breaks KV prompt cache) | Sticky `(provider, thread_id)` with `Draining` soft-cap hysteresis |
| Cross-org safety | Shared flat pool | `TrustRing` isolation (`Org-ZDR`, `Personal`, `Local`, `Mesh`) |
| Web / desktop footprint | Electron + Chromium (`> 500 MiB` RSS) | Native GPUI + `0 B` JS web + lazy `O_NOFOLLOW` `pread` media |
| Mobile wire safety | Unbounded JSON snapshots | Frozen 8-symbol C-ABI + cursor-paginated `postcard` `SyncBatch < 256 KiB` |

Retaining warm KV prompt caches avoids repeated cold-write penalties across multi-turn coding sessions, cutting token TCO while lowering idle RSS.

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-Seat Staff Engineer:** Wants uninterrupted work across org, BYOK, and local seats without manually copying tokens or losing prompt cache warmth.
* **Security-Conscious Team Lead:** Needs proof that work-org `Org-ZDR` threads never rotate into personal consumer accounts or leak emails in telemetry.
* **On-Call Reviewer (Mobile):** Needs quick approval, file, diff, and quota checks on a phone without downloading full files or risking TV kiosk mutations.
* **Switching Cost:** Low. Sidecar `quota-panel.v1.json`, additive `KERNEL_V9_DDL`, and `N-4` mobile fallback let existing users adopt `QUOTA_POOL_V1` without layout resets or breaking older daemons.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Mitigation |
| :--- | :--- | :--- | :--- |
| Provider omits or renames rate-limit header | Local estimate drifts from real cap | Medium | Increment `header_parse_fallbacks`; recalibrate on `429`/`Retry-After`; display `Estimated` provenance. |
| Symlink inserted under worktree `/api/v1/files` or `/api/v1/media` | File escape outside workspace | High | Walk components with `symlink_metadata`, require `canonical_target.starts_with(root)`, and open with `O_NOFOLLOW`. |
| Partial `Range` slice bypasses SVG `<script>` scan | Stored XSS in client preview | High | Enforce `<= 1 MiB` SVG cap and validate the full SVG file before serving any byte range. |
| Concurrent OAuth refresh invalidates sibling lease | Repeated `401` thrash | High | Fence updates with `cas_advance_llm_token_epoch` and quarantine on HTTP `403`. |
| Older daemon lacks `QUOTA_POOL_V1` | Mobile `refresh()` fails | Medium | Apple and Android clients wrap quota/pool fetches in non-fatal `N-4` fallback. |
| Mobile `SyncBatch` exceeds `1 MiB` FFI cap | Frame decode/drop failure | High | Clamp page budget strictly below `MAX_MOBILE_SYNC_BATCH_BYTES` (`256 KiB`) with `next_cursor`. |

## Go-to-Market (GTM) Strategy

* **Day-0 wedge:** Lead with calm, fast startup chrome (`Terminal | Review | Files`) and honest `Measured` vs. `Estimated` quota visibility with zero cookie scraping.
* **Enterprise trust:** Pair `TrustRing` isolation and non-PII `account_fp` logs with `ReadOnlyKiosk` wallboards for SOC 2 and ZDR reviews.
* **Staged rollout:** Ship `v0.1.0` core canvas and quota rotator first; unlock embedded `srx-webview` `Browser` and streaming `Media` in `v0.2.0`, and `srx-mesh` spillover in `v0.4.0`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | *Cedar* enforces `TrustRing` isolation and `ReadOnlyKiosk` policy denials. |
| [`2609.00006v1`](https://arxiv.org/abs/2609.00006v1) | `adopt` | [agents](../research/agents.md) | *Harness Engineering* grounds minimal default chrome and deterministic control-plane routing. |
| [`2611.40089v1`](https://arxiv.org/abs/2611.40089v1) | `counterpoint` | [editor](../research/editor.md) | Explicit quota provenance, rotation notices, and recovery actions prevent opaque control boundaries. |
| [`2612.26127v1`](https://arxiv.org/abs/2612.26127v1) | `threat` | [agents](../research/agents.md) | Indirect prompt injection grounds `tighten_only` clamping for untrusted workspaces. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | BiDi and control stripping sanitizes account labels, paths, and mobile sync summaries. |
| [`2612.34761v1`](https://arxiv.org/abs/2612.34761v1) | `adopt` | [agents](../research/agents.md) | *RAVEN* supports risk-manifest-first ordering in the `Review` diff canvas. |

## Cross-References

* [ADR-0030: Subscription Quota Tracking and Multi-Account Rotation](../adr/0030-quota.md)
* [Protocol Specification](../specs/proto.md)
* [Kernel Specification](../specs/kernel.md)
* [Agent Specification](../specs/agent.md)
* [Surfaces Specification](../specs/surfaces.md)
