# Feature Spec: Auth Rotation and Provider Routing

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx-sandbox` host credential proxy, `srx-llm`, `srxd`
* **ADRs:** [ADR-0006](../adr/0006-transport.md), [ADR-0014](../adr/0014-platforms.md)
* **References:** [Feature Matrix](./matrix.md) | [Dedicated Platforms](../design/platforms.md) | [OpenCode Auth Plugins](../dossiers/opencode-auth-plugins/README.md) | [OpenCode Zen / Go](../dossiers/opencode-zen/README.md) | [Hugging Face](../dossiers/huggingface/README.md) | [OmO](../dossiers/omo/README.md) | [Bifrost](../dossiers/bifrost/README.md) | [CLIProxyAPI](../dossiers/cliproxyapi/README.md) | [Portkey](../dossiers/portkey-gateway/README.md)

Sharbh combines sealed multi-account credential pools, cache-aware failover, and intent fallback ladders inside pure Rust.

---

## 1. Source Gaps Fixed from OpenCode `v2.6.4` and `OmO`

Local inspection of `opencode/` (`v2.6.4`, `MIT`) identified three core gaps that Sharbh eliminates:

* `opencode/packages/core/src/account/sql.ts` stores `access_token` and `refresh_token` as plaintext `text().notNull()` SQLite columns with one `active_account_id`.
* `opencode/packages/ai/src/route/auth.ts` falls back only on `MissingCredentialError`, never on HTTP `429`, `529`, or quota exhaustion.
* `opencode/packages/ai-rs/crates/opencode-ai/src/auth/` holds `aws_sigv4.rs` and `google_adc.rs` only, with no pool manager or cooldown timers.
* `OmO` (`SUL-1.0`) defines intent fallback chains (`Capable`, `Deep Work`), yet relies on external plugins or proxies for credential rotation.

---

## 2. Routing and Rotation Architecture

```mermaid
flowchart TD
    Req["Agent LLM Request (Intent + Session Hash)"] --> Gate["Cedar Policy and 5 SQLite Breakers"]
    Gate --> Ladder["Intent Fallback Ladder (Quick / Standard / Deep / Verify / Local-Private)"]
    Ladder --> Pool["Credential Pool (sticky-cache default)"]
    Pool --> Refresh["Single-Flight OAuth PKCE/DPoP Refresher"]
    Refresh --> Proxy["Host Local-CA Credential Proxy (OS Keyring)"]
    Proxy --> Upstream["Official Provider API (38 opencode-ai Providers)"]
    Upstream -->|"200 OK + rate-limit headers"| State["Update Quota Telemetry and Cache Hit Stats"]
    Upstream -->|"429 / 529 / 5xx"| Quar["Cooldown Quarantine + Retry-After Jitter"]
    Upstream -->|"401 / 402"| Dead["Single Refresh Attempt or Mark Account Dead"]
    Quar --> Pool
    Dead --> Ladder
    Ladder -->|"All cloud exhausted or Airgap-Local"| Local["Local LLM Spillback (mistral.rs / llama-server / mlx-lm)"]
```

---

## 3. Rotation Policies and Failure State Machine

### Account Selection Strategies
* **`sticky-cache` (Default):** Pins a session and prompt-prefix hash to one account. Preserves `80–90%` server-side prompt KV-cache discounts.
* **`fill-first`:** Consumes one tier or monthly allocation completely before rollover to the next account.
* **`weighted-tier`:** Distributes new sessions (not mid-session turns) proportionally by remaining quota weight.
* **`least-loaded`:** Routes stateless batch tasks to the healthy account with the lowest in-flight request count.

### Failure Classification and Quarantine
* **HTTP `429` / `529`:** Parse `Retry-After` and `x-ratelimit-reset-*` headers. Move the account into timed cooldown with bounded jitter. Rotate cleanly to the next healthy account or ladder tier.
* **HTTP `500` / `502` / `503` / `504`:** Retry transient upstream faults with short exponential backoff before failover.
* **HTTP `401` / `403`:** Trigger one mutex-guarded single-flight OAuth PKCE/DPoP refresh. Mark the credential degraded if refresh fails so sibling workers stop looping.
* **HTTP `402` / billing cap:** Mark the account exhausted until manual reset. Never treat a billing failure as a transient `429`.

### Intent-to-Model Fallback Ladder
* **`Quick`:** Fast low-cost models or local quantized models for routing, summaries, and edits.
* **`Standard`:** Balanced coding models for routine implementation loops.
* **`Deep`:** High-reasoning frontier models for architecture and tricky debugging.
* **`Verify`:** Distinct model family from the author model for cold EGM or adversarial review.
* **`Local-Private`:** Zero-egress local inference (`mistral.rs`, `llama-server`, `mlx-lm`, or `Exo`) enforced automatically under `Airgap-Local`.

### Rolling-Window Quotas, `BillingClass`, and `ZdrAssurance` (`ADR-0014`)
* **`QuotaWindowExhausted`:** Monthly open-weight plans (`OpenCode Go`, `Sharbh Gateway` `pack`) exhaust rolling `5h`, `7d`, or `30d` windows. `srx-llm` moves these accounts into timed `QuarantineState::QuotaDepleted` (persisted backward-compatibly as `llm_accounts.status = 'cooldown'` with `reason_code = "quota_*"` and `consecutive_faults = 0`). The pool recovers automatically when `now_ns >= until_ns`.
* **Fail-closed spillover (`allow_paid_spillover = false`):** When a `BillingClass::QuotaPack` account depletes its window, `LlmRouter` skips `MeteredPayg` and `ByokDirect` candidates by default. It falls back only to `LocalFree` (or another configured `QuotaPack`) and maps `Refinery` stalls to `AvailabilityHold`.
* **Sticky aggregator pins and `ZdrAssurance`:** External aggregators (`huggingface`, `openrouter`, `opencode-zen`, `opencode-go`) run from `UserGlobal` or `OrgMdm` configs only. Sharbh tags every route with `ContractualDpaPinned`, `SelfReportedAggregator`, or `Unverified` and blocks `:fastest`, `:cheapest`, and `:auto` suffixes unless `allow_dynamic_routing = true`.

---

## 4. Security and Terms of Service Boundary

* **OS-keyring vault:** Seal every API key, refresh token, and client secret in the macOS Keychain or Linux Secret Service. Store only opaque key handles inside `srx-kernel.db`.
* **Zero child-env secrets:** Workers pass requests through `srx-llm` using `opencode-ai`'s `.no_auth()` mode (per [ADR-0006](../adr/0006-transport.md)). Only the host egress proxy attaches auth headers.
* **Official ToS boundary:** Accept official API keys, enterprise OIDC/STS/`SPIRE` JWT-SVIDs, and sanctioned OAuth flows only. Reject unofficial IDE scraping proxies such as `CLIProxyAPI`.
* **Optional BYO `ACP` escape hatch:** Run user-owned vendor CLIs out-of-process through official `ACP` bridges without extracting OAuth tokens.
* **Five SQLite breakers:** Persist per-provider spend caps, failure rates, and latency limits inside `srx-audit.db` so daemon restarts never clear tripped breakers.

---

## 5. Verification Targets

* Test single-flight refresh concurrency under `turmoil` so 16 parallel workers trigger exactly 1 token refresh.
* Assert `sticky-cache` keeps cache affinity on healthy turns and rotates only on proactive quota threshold, `429`, `529`, or `401`.
* Confirm zero plaintext keys appear in SQLite files, logs, or child `/proc/<pid>/environ` during `Tier 0` tests.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`2406.18665v4`](https://arxiv.org/abs/2406.18665v4) | `adopt` | [decoding](../research/decoding.md) | `RouteLLM` validates cost-aware routing across local and remote provider pools. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar enforces fail-closed authorization above account-pool token injection. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Capability isolation keeps bearer credentials out of untrusted worker contexts. |
