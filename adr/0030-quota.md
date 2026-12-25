# ADR-0030: Subscription Quota Tracking and Multi-Account Rotation

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-26`
* **Amends:** [ADR-0006](./0006-transport.md), [ADR-0011](./0011-inference.md), [ADR-0014](./0014-platforms.md)
* **Scope:** `CapFlags::QUOTA_POOL_V1`, `0x032C..=0x032F` RPCs, `KERNEL_V9_DDL`, `TrustRing` routing, `Draining` hysteresis, `quota-panel.v1.json`, `srx-relay` `O_NOFOLLOW` range media, and tail-only `srx-mobile` `SyncBatch`.

## Context

Users run coding threads across multiple org seats, BYOK keys, and local endpoints. Prior Sharbh code carried three incompatible account ID schemes, clamped quota windows to `24 h`, left `srx-llm serve` unhydrated, buffered full media files in RAM, and exposed cluttered default chrome.

Existing `v1` wire, storage, layout, audit, and mobile C-ABI contracts must stay intact for rollback safety and `N-4` clients.

## Decision

1. **Canonical non-PII identity:** Derive one 16-byte `account_id` (`ACCOUNT_ID_DOMAIN`), one 12-hex `account_fp`, and scrubbed `handle_label` values in `srx-proto::llm`. Never emit emails or `keyring_ref` values across relay, web, mobile, TV, or telemetry.
2. **Additive storage (`KERNEL_V9_DDL`):** Upgrade `srx-kernel.db` to `user_version = 9` (`67` tables) with `.pre-v9.bak` backup, `UNIQUE(provider, handle_label)`, `STRICT` table `llm_account_quota_state`, monotonic `pool_epoch`, and `token_epoch` CAS fencing. Keep `srx-audit.db` frozen at `user_version = 1`.
3. **Additive RPCs and lanes:** Gate `CMD_QUOTA_SUMMARY` (`0x032C`), `CMD_POOL_STATUS` (`0x032D`), `CMD_POOL_ACTION` (`0x032E`), and `CMD_LLM_POOL_HYDRATE` (`0x032F`) behind `CapFlags::QUOTA_POOL_V1` (`1 << 28`). Route session I/O to `Lane::Pty` (`8` permits) and quota/pool RPCs to `Lane::Quota` (`4` permits). Freeze `UsageSummaryResp` (`0x006D`) and `AuthProvider*` (`0x0094`).
4. **Sticky Trust-Ring rotation:** Hydrate `srx-llm serve` from `srxd`, harvest official `2xx`/`429` headers across `31 d` rolling windows, pin leases by `(provider, thread_id)`, apply `Draining` soft-cap hysteresis, enforce `Cedar` `TrustRing` isolation (`allow_paid_spillover = false`), and log decisions in a 256-entry ring with `EXT_TAG_TRACE_CTX`.
5. **Minimal `v0.1` canvas and frozen boundaries:** Ship the 3-tool Desktop canvas (`Terminal`, `Review`, `Files`) with ambient quota pill, conditional alert slot, and sidecar `quota-panel.v1.json` (leaving `WorkbenchLayoutV1` untouched). Defer embedded `srx-webview` `Browser` and streaming `Media` to `v0.2.0` and `srx-mesh` spillover to `v0.4.0`.
6. **Relay, Web, and Mobile parity:** Serve confined `/api/v1/files(/<rel>)`, `O_NOFOLLOW` `pread` `Range` `/api/v1/media(/<rel>)` (full-SVG validation `<= 1 MiB`), and `POST /api/v1/worktrees/apply-patch` alongside `quota_revision`-gated SSE and server-side `ReadOnlyKiosk` `403` enforcement. Keep `srx-web` at `0 B` JS and zero inline styles. Append tail-only `postcard` quota/pool and cursor-paginated `SyncBatch` (`< 256 KiB`) frames inside frozen 8-symbol `srx_mobile.h` (`SRX_MOBILE_ABI_VERSION = 1`), keeping `Files` and `Quota` inside the 4-tab mobile shell's `Workspace` sheet.

## Consequences

### Positive

* Warm KV prompt caches persist across turns while `Draining` hysteresis moves new threads smoothly.
* No private web scraping, cookie theft, or cross-ring data leakage occurs.
* Rollbacks and `N-4` clients continue to work because all `v1` schemas, layouts, and C-ABI exports remain frozen.

### Negative

* Off-device usage outside Sharbh causes `Estimated` counters to drift until the next official header or `429` arrives.
* Users with mixed personal and org accounts must assign `TrustRing` tags once before automatic rotation runs inside each ring.

## Alternatives Considered

* **Scrape private consumer quota endpoints:** Rejected due to cookie theft risk, brittle parsers, and provider Terms of Service violations.
* **Per-request round-robin rotation:** Rejected because cold KV prompt writes multiply input cost up to `12.5x`.
* **Mutate `UsageSummaryResp` or `WorkbenchLayoutV1` directly:** Rejected because `deny_unknown_fields` clients break and rollbacks trigger destructive layout resets.
* **Buffer full `512 MiB` media files in RAM:** Rejected due to desktop PSS spikes and mobile OOM risk.

## Exit Trigger

Revisit this ADR when:

* `v0.2.0` introduces out-of-process `srx-webview` `Browser` and streaming `Media` tools.
* `v0.4.0` enables default-off `srx-mesh` spillover (`ADR-0022`).
* Mobile clients require `SRX_MOBILE_ABI_VERSION = 2` for native streaming media or background sync.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | *Cedar* enforces `TrustRing` equality and `ReadOnlyKiosk` denials. |
| [`2609.00006v1`](https://arxiv.org/abs/2609.00006v1) | `adopt` | [agents](../research/agents.md) | *Harness Engineering* grounds minimal default chrome and deterministic routing. |
| [`2611.40089v1`](https://arxiv.org/abs/2611.40089v1) | `counterpoint` | [editor](../research/editor.md) | Explicit quota provenance and rotation notices maintain clear control boundaries. |

## Cross-References

* [Subscription Quota and Minimal Canvas Design](../design/quota.md)
* [Protocol Specification](../specs/proto.md)
* [Kernel Specification](../specs/kernel.md)
* [Agent Specification](../specs/agent.md)
* [Surfaces Specification](../specs/surfaces.md)
