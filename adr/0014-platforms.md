# ADR-0014: Dedicated Platforms, Signed Hub, and Aggregator Interop

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** 2026-12-23
* **Amends:** [ADR-0006](./0006-transport.md), [ADR-0011](./0011-inference.md)
* **Scope:** `Sharbh Hub`, `Sharbh Gateway`, `Sharbh Catalog`, sibling-repo topology, `DSSE`/`TUF` manifest trust, `ZdrAssurance`, and Hugging Face / OpenCode Zen & Go `Interop`

## Context

Sharbh needs verified model and skill catalogs, optional managed routing, and safe bridges to external platforms such as Hugging Face (`router.huggingface.co/v1`) and OpenCode Zen / Go (`opencode.ai/zen/v1`, `opencode.ai/zen/go/v1`).

Four constraints shape the architecture:

1. Root `crates/srx-docgen` checks lock every `crates/*/Cargo.toml` to root `VERSION`, and root `deny.toml` bans server TLS crates (`aws-lc-rs`, `openssl-sys`, `native-tls`).
2. `srx-llm` must stay `< 25 MiB` idle RSS, `#![forbid(unsafe_code)]`, and free of `hf-hub` and `reqwest` ([ADR-0011](./0011-inference.md)).
3. Operating multi-tenant SaaS billing, moderation, and multi-petabyte weight hosting before `v0.1.0` GA risks schedule slip and weakens `P-08` sovereignty.
4. External aggregators can hop hosts mid-session, lack wire-verifiable `ZDR`, and exhaust rolling 5-hour or 7-day subscription windows that `pool.rs` previously treated as permanent quarantine.

## Decision

Sharbh adopts a staged, sibling-repository platform architecture and strict client-side aggregator hardening:

1. **Dedicated sibling repositories outside the 44-crate partition:** Package `Sharbh Hub` in `SharbhDev/hub` (linked as submodule `hub`), `Sharbh Gateway` in `SharbhDev/gateway` (linked as submodule `gateway`, pure-Rust `Apache-2.0`, `hyper 1.x`, `rustls`, `ring`), and `Sharbh Catalog` in `SharbhDev/catalog` (linked as submodule `catalog`, zero-secret `Apache-2.0` source repo for `catalog.json`, `shulni.json`, and `prangri.json`). `SharbhDev/hub` builds all six Trinity Hub and Marketplace origins (`hub.{sharbh,shulni,prangri}.dev` and `market.{sharbh,shulni,prangri}.dev`) from `SharbhDev/catalog`. Hub and Gateway share `#![no_std]` DTOs via `srx-proto` and canonical RFC 8785 JCS golden vectors. Hosted multi-tenant `api.sharbh.dev` and `console.sharbh.dev` wait until after `v0.1.0` GA.
2. **Static signed `Sharbh Hub` pre-GA (`hub.sharbh.dev`):** Serve a `< 2 MiB` static signed catalog snapshot (Git sparse-index and Cloudflare Pages) and federate multi-gigabyte weight blobs across R2, `OCI` 1.1, S3, and Hugging Face mirrors. Public Hub hosts public smoke and regression eval suites only; blind `srx-oracle` holdouts remain local or private (`P-04`).
3. **Single `DSSE` + `TUF` trust contract and no persistent unsigned bypass:** Standardize on **DSSE v1 PAE with Ed25519** in shared `srx-policy` and `srx-proto` under a `TUF`-aligned delegated hierarchy (offline M-of-N Root, per-class Targets, Snapshot/Timestamp, Revocation Epoch). Replace persistent `--allow-unsigned-mirror` with per-invocation `ModelWeight`-only immutable-commit + `--sha256` local pinning (`TrustRank::UserPinned`, blocked under `OrgMdm`, forbidden for executable artifacts). Keep `WeightSidecar` (`sidecar.json`) unchanged by writing provenance to sibling `<sha256>/provenance.json`.
4. **Non-colliding `Sharbh Gateway` modes (`metered` and `pack`):** Name Gateway profiles `metered` (prepaid PAYG with pre-flight worst-case reservations and bill-on-disconnect) and `pack` (monthly open-weight tier denominated in `wholesale_usd_micros`, `0.1x` cache-hit weight, 5h + monthly caps, `<= 2` concurrent streams, and `75–95%` amber backpressure).
5. **Fail-closed upstream `Interop` and rolling-window quotas:** Add `huggingface` (`hf-weights` vs. `hf-inference`), `opencode-zen`, `opencode-go`, and `gateway` catalog entries and separate Track 9 `Interop` dossiers (`dossiers/huggingface/README.md`, `dossiers/opencode-zen/README.md`). Enforce 3-tier `ZdrAssurance`, block `:fastest`/`:cheapest`/`:auto` by default, inspect JSON request bodies inside `srx-proxy` (Phase 1), reject repo-level provider/hub overrides (`ConfigWeakenDenied`), normalize `family_for_model()` across `<org>/<model>[:<provider>]`, and map `QuotaWindowExhausted` to timed auto-recovering `QuarantineState::QuotaDepleted` (`status = 'cooldown'`, `reason_code = "quota_*"`, `consecutive_faults = 0`) with `allow_paid_spillover = false`.

## Consequences

### Positive

* Preserves the frozen `38 + 3 + 0 + 3 = 44` ADE runtime partition, `< 25 MiB` `srx-llm` idle RSS, and `AirgapLocal` default (`P-08`).
* Eliminates multi-petabyte blob egress risk and premature pre-`v0.1.0` SaaS operations.
* Prevents silent paid overage, permanent quarantine on rolling-window `429` limits, and cross-class Hub key escalation.
* Lets enterprises self-host wire-identical Hub mirrors and Gateways with `Apache-2.0` Rust binaries.

### Trade-offs and Mitigations

* External aggregators cannot prove `ZDR` cryptographically on the wire. Mitigate with 3-tier `ZdrAssurance`, `srx-proxy` JSON-body inspection, and Ed25519 `X-Srx-Route-Attestation` on `Sharbh Gateway`.
* Day-zero upstream Hugging Face GGUF files lack Sharbh signatures. Mitigate with per-invocation `UserPinned` (`--sha256` + immutable commit OID), canonical `chat_template` overrides, and `SupervisedAirgap` execution.
* Sibling repositories add cross-repo schema coordination. Mitigate with shared `#![no_std]` `srx-proto` DTOs and canonical JCS golden vectors.

## First-Party Library and Fork Path

Client `Interop` stays inside `crates/srx-llm` using `hyper 1.x` and `srx-proxy` (`tokio-rustls`, `rustls`, `ring`). `DSSE` verification generalizes `crates/srx-verify/src/dsse.rs` (`ed25519-dalek`) into shared `srx-policy` and `srx-proto`. Server implementations (`SharbhDev/hub`, `SharbhDev/gateway`) stay pure-Rust `Apache-2.0` with zero `hf-hub`, `reqwest`, or `aws-sdk-s3` dependencies.

## Future Enhancements

* Phases 0–4 and Waves A–AB landed across `SharbhDev/sharbh` (`srx-policy` weak Ed25519 key rejection across both route attestations and declassification receipts plus attestation field bounds, `srx-llm` bounded `AmberBackpressureController`, duplicate attestation dropping, live `X-Srx-*` capture with stale `last_gateway_meta` clearing, duplicate and non-UTF-8 `X-Srx-Route-Attestation` rejection, burst `429`/`529` millisecond and `X-Srx-Quota-Reset-*` retry-after mapping, `X-Srx-Quota-Reset-At` epoch-second parsing clamped to `31 d` with stale-header clearing, `srx-llm serve` `AmberBackpressureController` wiring and typed gateway/quota error codes, SSE `[DONE]` attribution, `Idempotency-Key` proxy emission, live Ed25519 `X-Srx-Route-Attestation` verification via `GatewayAttestationVerifier` bound to wire `x-request-id` with pre-flight revoked-key rejection and fail-closed `LlmError::RouteAttestationInvalid` in `LlmRouter`, `srx-kernel` `GatewayClientConfig` with Ed25519 key validation, monotonic `OrgMdm` tightening, and repo `.srx/config.toml` `[llm.gateway]` denial across `resolve()` and `resolve_llm()`, `srx-proxy` `CMP-18` response header stripping, strict `X-Request-Id`/`Idempotency-Key` validation, weak-key and Serve-mode `allow_lan_rfc1918` tier gating, Slowloris `header_read_timeout`/`max_headers(128)`, bounded `--broker-stdin-json` entries, bodyless read-only aggregator `GET`/`HEAD` discovery allowlist, duplicate `Content-Range`, non-identity `Content-Encoding`, and `Content-Length` checks in `hub_download` with LAN-tier and bearer env guards in `--hub-fetch-json`, incremental zero-buffering scrubbed SSE streaming, encoded and non-UTF-8 fail-closed line-scrub tests, signed `X-Srx-Route-Attestation` passthrough, `AmberBackpressureController` local `Quick`/`EditPredict` offload, `pack` bulk-wave router guard, `CacheMissReason::UpstreamHostChanged` attribution, `Red` candidate demotion, and `compute_receipts.ext_jcs` gateway metadata with verified attestation fields), `SharbhDev/hub` (`catalog-check`, `pack-keys`, 6-origin Trika catalog CI), `SharbhDev/gateway` (native `rustls` TLS, persistence, multi-upstream failover, 60-second half-open passive cooldown, `model_prices`, `allowed_models`, `model_map`, `/v1/models` allowlist filter, `SIGHUP` reload, `OnceLock` TLS cache, bounded keep-alive pool, Slowloris header and body timeouts, immediate keep-alive shutdown, `POST /v1/embeddings`, `max_rpm`, `max_tpm`, latency histogram, `x-request-id`/`nosniff`/`no-store` headers, URL validation, dial-time IMDS/link-local IP guard, `tenant-keygen`, label escaping, attestation validation, and fail-closed canary locks), `SharbhDev/catalog`, and `srx` CLI (`srx hub diff`, `--brand`, `srx gateway verify-attestation --config`, `check-config`, `parse-headers --config` with duplicate/empty attestation rejection, `probe --endpoint all` with histogram monotonicity, duplicate/`+Inf`/`_sum` checks, and `p95`/`avg`).
* Hosted multi-tenant `api.sharbh.dev` and `console.sharbh.dev` stay gated until after `v0.1.0` GA sign-off.
* Native Xet transport and hosted community write APIs stay deferred until post-`v0.4.0` demand justifies them.

## Alternatives Rejected

* **Dynamic `srx-hub` backend server pre-GA:** Unnecessary auth, database, and moderation cost for `< 2 MiB` of immutable signed manifests.
* **Server crates inside root `crates/`:** Triggers `srx-docgen` `VERSION` lockstep drift and conflicts with root `deny.toml` TLS bans.
* **Reusing `sharbh-zen` and `sharbh-go` names:** Collides with OpenCode products and ASD-STE100 single-meaning rules.
* **Merging OpenCode Zen / Go into `dossiers/opencode/README.md`:** Violates Verdict-Homogeneity (`opencode` is Track 4 `Supersede`; Zen / Go is Track 9 `Interop`).
* **Raw request or token caps on `pack`:** Ignores `3x–10x` cost variance between cached input, uncached input, and output tokens.
* **Mutating `WeightSidecar` or `llm_accounts.status CHECK`:** Breaks existing local stores and rollback safety.

## Exit Trigger

Hold hosted multi-tenant `Sharbh Gateway` rollout if `v0.1.0` GA readiness gates remain open or if `pack` pilot metrics show sustained negative margin under the `wholesale_usd_micros` cap and `<= 2` stream limit.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies formally analyzable authorization for `Sharbh Hub` classes and `Sharbh Gateway` routes. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability-scoped authority motivates `TrustRank::UserPinned`, `DSSE` manifests, and `UserGlobal` config isolation. |
| [`2502.05111v2`](https://arxiv.org/abs/2502.05111v2) | `adopt` | [decoding](../research/decoding.md) | Grammar-constrained decoding informs temperature-0 canary probes and structured tool-call checks. |
| [`10.1145/3714983.3714987`](https://doi.org/10.1145/3714983.3714987) | `adopt` | [decoding](../research/decoding.md) | AWQ grounds local quantized fallback weights delivered through `WeightCasStore` mirrors. |

## Cross-References

* [ADR Index](./README.md)
* [ADR-0006: Agent Runtime and LLM Transport](./0006-transport.md)
* [ADR-0011: Local-First Hybrid LLM Inference](./0011-inference.md)
* [Dedicated Platforms Design](../design/platforms.md)
* [Web Portal Design](../design/portal.md)
* [Auth Rotation Feature Spec](../features/auth.md)
* [Hugging Face Dossier](../dossiers/huggingface/README.md)
* [OpenCode Zen / Go Dossier](../dossiers/opencode-zen/README.md)
