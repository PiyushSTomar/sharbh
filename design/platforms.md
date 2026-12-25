# Sharbh Dedicated Platforms (`hub.sharbh.dev`, `api.sharbh.dev`, and Aggregator Interop)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted (Phases 0–4 landed; `SharbhDev/hub`, `SharbhDev/gateway`, and `SharbhDev/catalog` linked; hosted SaaS post-`v0.1.0` GA)
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9
* **References:** [ADR-0006](../adr/0006-transport.md) | [ADR-0011](../adr/0011-inference.md) | [ADR-0014](../adr/0014-platforms.md) | [Marketplace Design](./marketplace.md) | [Local Inference Design](./inference.md) | [Web Portal Design](./portal.md) | [GTM Strategy](./gtm.md) | [Business Model](./business.md) | [Auth Rotation](../features/auth.md) | [Hugging Face Dossier](../dossiers/huggingface/README.md) | [OpenCode Zen Dossier](../dossiers/opencode-zen/README.md) | [OpenRouter Dossier](../dossiers/openrouter/README.md)

---

## 1. Overview

Sharbh stays local-first under `P-08` with `AirgapLocal` defaults, zero mandatory accounts, and zero default telemetry. Some developers also need verified ecosystem catalogs, managed cloud routing, and direct bridges to external platforms.

This document specifies two opt-in, self-hostable pure-Rust (`Apache-2.0`) platforms packaged in dedicated sibling repositories outside the frozen `38 + 3 + 0 + 3 = 44` ADE runtime crate partition:

1. **Sharbh Hub (`hub.sharbh.dev`, `SharbhDev/hub`):** A signed manifest catalog for `WeightCasStore` model weights, `SKILL.md` skills, `Cedar` policy packs, brand themes, public smoke evaluation suites, and future `WASI 0.3` plugins. Multi-gigabyte weight blobs federate to external mirrors (Cloudflare R2, `OCI` 1.1 registries, S3, or Hugging Face mirrors). Pre-GA Hub runs as a static signed catalog snapshot (`< 2 MiB`).
2. **Sharbh Gateway (`api.sharbh.dev` and `console.sharbh.dev`, `SharbhDev/gateway`):** A stateless pure-Rust inference router with two non-colliding billing modes: **`metered`** (prepaid pay-as-you-go with pre-flight reservations) and **`pack`** (quota-capped monthly open-weight tier denominated in `wholesale_usd_micros`). Hosted multi-tenant operation waits until after `v0.1.0` GA.

Canonical `Apache-2.0` themes, skills, `Cedar` policy packs, and Trinity catalog files (`catalog.json`, `shulni.json`, `prangri.json`) live in `SharbhDev/catalog` (linked as submodule `catalog`).

This document also specifies user-global `Interop` rules for **Hugging Face** (`hf-weights` passive mirror and `hf-inference` at `https://router.huggingface.co/v1`), **OpenCode Zen** (`https://opencode.ai/zen/v1`), and **OpenCode Go** (`https://opencode.ai/zen/go/v1`).

Commercial pricing and unit economics live in [business.md](./business.md); acquisition funnels live in [gtm.md](./gtm.md). This document owns technical boundaries, wire contracts, trust models, and origin isolation.

### Non-Goals

* **No multi-petabyte blob hosting:** Sharbh Hub never stores raw multi-gigabyte model weights directly.
* **No pre-GA hosted SaaS billing:** Hosted `api.sharbh.dev` and `console.sharbh.dev` payment processing, tax handling, and 24/7 operations wait until after `v0.1.0` GA.
* **No uncapped GPU subsidies:** Monthly `pack` subscriptions enforce hard rolling-window `wholesale_usd_micros` caps and stream concurrency limits.
* **No public blind holdouts:** `srx-oracle` blind holdouts stay local or inside private organization storage (`P-04`). Public Hub hosts public smoke and regression suites only.
* **No repository config overrides:** Untrusted `.srx/config.toml` files never set `base_url`, Hub mirrors, `zdr_required`, `allow_dynamic_routing`, `allow_paid_spillover`, or `allow_unsigned_mirror`.
* **No persistent unsigned bypass:** Sharbh forbids persistent config opt-outs for weight integrity and forbids unsigned installs for executable artifacts.
* **No `crates/*` server packages:** Root `srx-docgen` checks lock every `crates/*/Cargo.toml` to root `VERSION`, and root `deny.toml` bans server TLS crates. Server packages live in sibling repositories.

---

## 2. Six-Origin Surface Responsibility Matrix

Each web or API origin serves one isolated role. Origins share zero cookies, zero Web Storage, zero `ServiceWorker` registrations, and disjoint WebAuthn `rpId` values.

| Origin | Owner Doc | Role | Auth / Cookie Scope | Default State |
| :--- | :--- | :--- | :--- | :--- |
| `sharbhdev.github.io/sharbh` | [portal.md](./portal.md) | Static engineering specs, ADRs, research, audit (`0 B` JS, `0 B` WASM) | None | External read-only |
| `sharbh.dev` | [portal.md](./portal.md) | Static product site, tool filter, `/learn/`, signed release downloads | None | External read-only |
| `app.sharbh.dev` | [renderer.md](./renderer.md) | Origin-isolated `srx-web` live workspace (`v0.3.0`) | `PairingTicket` (`__Host-` cookie if used) | Opt-in (`v0.3.0`) |
| `hub.sharbh.dev` | `platforms.md` (this doc) | Static signed catalog snapshot (`< 2 MiB`), mirror manifest index, and `0 B JS` `/marketplace/` shards (`FF-173`) | Public read-only; signed publish offline | Opt-in (`srx hub sync`) |
| `api.sharbh.dev` | `platforms.md` (this doc) | `Sharbh Gateway` OpenAI-compatible blind-streaming API | Bearer API key (`srx_gw_*`), no cookies | Opt-in (post-`v0.1.0` GA) |
| `console.sharbh.dev` | `platforms.md` (this doc) | Optional self-serve key, credit, and quota console | `__Host-` session, disjoint `rpId` | Opt-in (post-`v0.1.0` GA) |

Fresh Sharbh installations stay in `AirgapLocal` with zero outbound requests to any of these six origins.

Any future `H4` `DEP-CLOUD` control-plane origin ([enterprise.md](./enterprise.md)) sits on a disjoint registrable domain outside `sharbh.dev` with `__Host-` cookies and per-tenant WebAuthn `rpId` pinning.

Future community merchandise binds off-`eTLD+1` to `sharbh.shop` (`Interop` Merchant of Record, zero shared cookies or scripts with `*.sharbh.dev`) per [shop.md](./shop.md). Optional `shop.sharbh.dev` runs strictly as a `0 B JS` Cloudflare Pages `302`/`307` redirector after Checkpoint `0C`.

---

## 3. Architecture Topology

```mermaid
flowchart LR
    User["Developer (AirgapLocal Default)"] -->|"Explicit UserGlobal opt-in"| Srx["srx / srxd / srx-llm (under 25 MiB)"]
    Srx -->|"Reads local verified snapshot"| Index["Signed Hub Snapshot (TUF + DSSE)"]
    Srx -->|"Single-hop IPC + JSON body checks"| Proxy["srx-proxy (hyper + tokio-rustls + Keyring)"]
    Proxy -->|"4 MiB Range chunks with SHA-256"| Mirrors["Mirrors (R2 / OCI 1.1 / S3 / HF LFS)"]
    Proxy -->|"Sticky pin + ZDR + BillingClass guard"| Interop["Upstream Interop (HF Router / OpenCode Zen & Go)"]
    Proxy -->|"Optional self-hosted or post-GA"| Gateway["Sharbh Gateway (SharbhDev/gateway)"]
    Mirrors -->|"Verify digest + write provenance.json"| Cas["WeightCasStore (0400, O_NOFOLLOW)"]
```

---

## 4. Sharbh Hub (`hub.sharbh.dev`)

### 4.1 Static Signed Catalog Snapshot (Phase 2)

Pre-GA and `v0.2.0` Sharbh Hub publishes a deterministic signed snapshot (`< 2 MiB` compressed) over a Git sparse-index and Cloudflare Pages (`srx-site` pattern). At inference time, `srx-llm` never contacts `hub.sharbh.dev`. Users update the local verified cache explicitly with `srx hub sync` or airgap media import.

A dynamic `srx-hub` server binary in `SharbhDev/hub` becomes active only after community publishing demand justifies a write API and moderation queue.

In `v0.2.0` (`FF-173`), `SharbhDev/hub` emits static HTML display shards at `hub.sharbh.dev/marketplace/` (`0 B JS`, `0 B WASM`, `connect-src 'none'`). Each shard caps at `100` rows and `120 KiB` gzip, with inline `<details id="<slug>">` and CSS `:target`. Display shard metadata stays separate from the `< 2 MiB` trust snapshot, which commits shard digests only; see [marketplace.md](./marketplace.md).

`SharbhDev/hub` builds six static Trika origins (`hub.{sharbh,shulni,prangri}.dev` and `market.{sharbh,shulni,prangri}.dev`) from `SharbhDev/catalog`. Every CI run verifies ephemeral-key publish and `0 B JS` invariants across `catalog.json`, `shulni.json`, and `prangri.json`.

`SharbhDev/hub` also builds dedicated `0 B JS`, `0 B WASM`, `connect-src 'none'` Cloudflare Pages origins for the Sharbh Trika: `hub.sharbh.dev` (`sharbh-hub`), `market.sharbh.dev` (`sharbh-market`), `hub.shulni.dev` (`shulni-hub`), `market.shulni.dev` (`shulni-market`), `hub.prangri.dev` (`prangri-hub`), and `market.prangri.dev` (`prangri-market`). These static mirrors share zero cookies and zero Web Storage, and fresh installs stay in `AirgapLocal`.

### 4.2 `TUF`-Aligned Hierarchy and Single Wire Signature

Sharbh locks one signature wire format across Hub manifests and local verification: **DSSE v1 PAE with Ed25519**, implemented in shared `srx-policy` and `srx-proto` (generalized from `crates/srx-verify/src/dsse.rs`).

`TUF`-aligned metadata prevents rollback, freeze, and cross-class key escalation:

1. **Root (offline M-of-N threshold):** Delegates separate signing keys to each artifact class.
2. **Targets (delegated per class):** Isolated roles for `weights/`, `skills/`, `policies-cedar/`, `themes/`, `evals-smoke/`, and `plugins-wasi/` (`v0.4.0`). A compromised theme key cannot sign a `Cedar` policy pack.
3. **Snapshot and Timestamp (short TTL):** Monotonic version numbers and expiry bounds stop freeze and rollback attacks.
4. **Revocation Epoch:** Revoked key IDs and compromised manifest digests propagate with every `srx hub sync`.

Curated Hub manifests enforce the `P-13` closed SPDX allowlist for bundled metadata and reject incompatible licenses.

### 4.3 Federated Chunk-Verified Mirror Ingest

Multi-gigabyte weight files download through `srx-proxy` using standard HTTPS `GET` and `Range` requests (no native Xet protocol pre-`v0.4.0`):

* **Chunk Merkle verification:** A `< 4 KiB` signed `WeightManifest` lists `4 MiB` chunk SHA-256 hashes, total byte ceiling, and immutable 40-hex Git commit OIDs across one or more mirror URLs.
* **Redirect and SSRF bounds:** `srx-proxy` allows at most `5` redirect hops, pins DNS-resolved IPs at dial time, strips `Authorization` on cross-origin redirects, and aborts if `bytes_written > expected_bytes`.
* **Backward-compatible `WeightCasStore`:** Sharbh keeps `WeightSidecar` (`sidecar.json`, `#[serde(deny_unknown_fields)]`) unchanged. Hub metadata (`manifest_sha256`, `dsse_key_id`, `mirror_origin`, `license_spdx`, `trust_rank`) writes atomically to sibling `<sha256>/provenance.json` (`0400`).
* **Untrusted `chat_template` override:** GGUF files from external mirrors can carry prompt-injection Jinja2 templates. Sharbh overrides untrusted `tokenizer.chat_template` values with canonical Sharbh templates by default and rejects pickle/`.bin` formats.

### 4.4 Replacing `--allow-unsigned-mirror`

Sharbh does not provide a persistent `--allow-unsigned-mirror` flag or config setting. Instead, weight ingest applies a three-tier trust lattice:

| Trust Tier | Requirement | Allowed Artifact Classes | Config Persistence |
| :--- | :--- | :--- | :--- |
| `SignedManifest` | Valid `TUF` + `DSSE` Ed25519 signature and `SHA-256` | All classes | Default policy |
| `DigestPinnedUnsigned` (`TrustRank::UserPinned`) | Per-invocation immutable commit OID + explicit `--sha256` | Passive `ModelWeight` only | Never persistable; blocked under `OrgMdm` |
| `Blocked` | Floating URL, missing digest, or executable class | Denied | Hard fail |

---

## 5. Sharbh Gateway (`api.sharbh.dev` and `console.sharbh.dev`)

### 5.1 Non-Colliding Modes (`metered` and `pack`)

To avoid name collisions with `OpenCode Zen`, `OpenCode Go`, and ASD-STE100 rules, Sharbh Gateway names its two billing modes **`metered`** and **`pack`**:

* **`metered` (Prepaid PAYG):** Prepaid credits only for self-serve users. Every request runs an atomic pre-flight worst-case reservation (`prefill_estimate + max_output * out_price`) with `Idempotency-Key` deduplication. Mid-stream client disconnects settle consumed prefill and generated tokens (bill-on-disconnect).
* **`pack` (Quota-Capped Monthly Open-Weight Tier):** Denominated in weighted compute units (`wholesale_usd_micros`), never raw request or token counts. Applies `0.1x` weight to prompt-cache hits, `1.0x` to interactive turns, and `0.35x` to off-peak preemptible batch jobs. Enforces a three-layer cap (burst RPM/TPM, 5-hour rolling cap, and hard monthly cap) plus `<= 2` concurrent streams. Bulk `DarkFactory` and `Refinery` fan-out jobs cannot run on `pack` and prompt the user to switch to local models or `metered`.

### 5.2 Backpressure, Blind Streaming, and Attestations

* **Amber backpressure (`75–95%` window):** Gateway emits `X-Srx-Quota-State: amber`. `srxd` throttles new fan-out to 1–2 slots and routes `Quick` and `EditPredict` turns to local models so active waves finish cleanly.
* **Canonical response headers:** Gateway returns `X-Srx-Upstream-Provider`, `X-Srx-Sticky-Hit`, `X-Srx-Zdr-Assurance`, `X-Srx-Cost-Micros`, `X-Srx-Quota-Remaining-Micros`, `X-Srx-Quota-Reset-At`, and `X-Srx-Limit-Kind` (`burst`, `rolling_5h`, `rolling_7d`, `rolling_30d`).
* **Signed route attestations:** Gateway signs `(request_id, upstream_provider, model_id, zdr_contract_id, cache_hit_tokens, cost_micros)` with Ed25519 inside `X-Srx-Route-Attestation`. `srxd` stores verified receipts in `compute_receipts.ext_jcs`.
* **Blind streaming and key sharding:** Gateway retains zero prompt or completion bodies across edge, reverse proxy, and panic logs. It injects per-tenant HMAC `prompt_cache_key` values and shards upstream keys by risk tier to prevent single-tenant abuse from suspending vetted accounts.
* **Quantization canaries:** Scheduled temperature-0 grammar and AST canary probes quarantine upstream hosts that silently degrade model quantization.

### 5.3 Sibling Repository Governance

`SharbhDev/hub` and `SharbhDev/gateway` build independently with pure-Rust `hyper 1.x`, `rustls`, `ring`, clean-room SigV4 (`hmac` + `sha2`), and Ed25519 DSSE (`ed25519-dalek`). Both share `#![no_std]` DTOs from `srx-proto` and verify parity with canonical RFC 8785 JCS golden vectors. `SharbhDev/catalog` holds zero private keys and verifies every manifest digest and byte size in CI.

---

## 6. Upstream Aggregator `Interop` Contract

### 6.1 Credential Split and Trust Root

* **Hugging Face credential split:** `hf-weights` authorizes passive weight downloads with zero prompt egress. `hf-inference` authorizes cloud prompt calls to `https://router.huggingface.co/v1`.
* **OpenCode Zen and Go disclosure:** `opencode-zen` routes pay-as-you-go curated models across `/zen/v1/chat/completions`, `/zen/v1/messages`, and `/zen/v1/responses`. `opencode-go` routes flat-rate monthly open-weight plans (`Interop`, BYO account subject to upstream ToS). Sharbh sends an honest Sharbh `User-Agent` and surfaces `403` client blocks without spoofing.
* **User-global config only:** `[llm.providers.*]`, `[llm.aggregators.*]`, `[hub.*]`, `base_url`, `zdr_required`, `allow_dynamic_routing`, `allow_paid_spillover`, and `allow_unsigned_mirror` load only from `UserGlobal` or `OrgMdm`. Repo configs trigger `KernelError::ConfigWeakenDenied`.

### 6.2 Three-Tier `ZdrAssurance` and `srx-proxy` Body Inspection

Wire-level Zero-Data-Retention (`ZDR`) cannot be verified cryptographically on external aggregators. Sharbh models three explicit tiers in `srx-proto::ZdrAssurance`:

1. `ContractualDpaPinned`: Direct or enterprise endpoint bound by a signed DPA and pinned host.
2. `SelfReportedAggregator`: External aggregator that advertises a `ZDR` routing flag (for example OpenRouter or allowlisted Hugging Face `:provider` routes).
3. `Unverified`: Bare aggregator model IDs, dynamic suffixes (`:fastest`, `:cheapest`, `:auto`), or unknown providers.

By default, `srx-llm` blocks `:fastest`, `:cheapest`, and `:auto` suffixes with `LlmError::DynamicAggregatorSuffixBlocked` unless the operator sets `allow_dynamic_routing = true` in `UserGlobal`. In Phase 1 (`v0.1.0`), `srx-proxy` inspects JSON request body fields (`model`, `:subprovider`, and `provider.order`) before it accepts a `DeclassificationReceipt`.

### 6.3 Rolling-Window Quotas and `BillingClass` Spillover Guard

Rolling-window depletion differs from both transient HTTP `429` bursts and permanent HTTP `402` billing failures:

* **State machine:** `QuotaWindowExhausted { window, reset_at_ns }` moves the account into `QuarantineState::QuotaDepleted { until_ns, window }`. It clamps delays up to `31 days` (not `MAX_RETRY_WALL_MS`), leaves `consecutive_faults` unchanged, persists backward-compatibly as `llm_accounts.status = 'cooldown'` with `reason_code = "quota_burst|quota_5h|quota_7d|quota_30d"`, and recovers automatically when `now_ns >= until_ns`.
* **Spillover barrier:** `LlmRouter` defaults to `allow_paid_spillover = false`. When a `BillingClass::QuotaPack` account depletes its window, the router skips `MeteredPayg` and `ByokDirect` candidates and falls back only to `LocalFree` (or another configured `QuotaPack`), emitting an explicit notice and mapping `Refinery` stalls to `AvailabilityHold`.
* **Cross-family `Verify` normalization:** `StaticModelCatalog::family_for_model()` strips leading `<org>/` namespaces and trailing `:<provider>` tags so `deepseek-ai/DeepSeek-V3:together`, `zai-org/GLM-5:fastest`, `moonshotai/Kimi-K2`, and `minimax/MiniMax-M2` enforce `P-04` distinct-family exclusion.

---

## 7. Strategic Analysis Frameworks

### 7.1 SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Signed `TUF` + `DSSE` Ed25519 provenance; `4 MiB` chunk verification; zero-markup direct BYOK baseline; pure-Rust `Apache-2.0` sibling servers; `AirgapLocal` default with zero mandatory accounts. |
| **Weaknesses** | External aggregators lack verifiable wire-level `ZDR`; no native Xet download protocol pre-`v0.4.0`; hosted `api.sharbh.dev` and `console.sharbh.dev` remain gated post-`v0.1.0` GA. |
| **Opportunities** | Fill the trust gap left by unsigned model hubs and opaque SaaS gateways; let enterprises self-host wire-identical `Sharbh Hub` and `Sharbh Gateway` mirrors. |
| **Threats** | `pack` adverse selection under parallel `Refinery` waves; upstream ToS blocks on third-party clients (`opencode-go`); carding fraud on self-serve `metered` accounts; malicious GGUF `chat_template` payloads. |

### 7.2 STRIDE Threat Model

| Category | Threat Vector | Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Repo `.srx/config.toml` redirects `base_url` or Hub mirror | Reject repo `[llm.providers.*]`, `[llm.aggregators.*]`, `[hub.*]` with `ConfigWeakenDenied` | Low (requires `UserGlobal`/`OrgMdm` compromise) |
| **Tampering** | Rollback, freeze, or swapped mirror weight chunk | `TUF` monotonic Snapshot/Timestamp + `4 MiB` chunk SHA-256 + `DSSE` Ed25519 | Low (offline M-of-N Root) |
| **Repudiation** | Disputed upstream host swap or cost spike | `X-Srx-Route-Attestation` logged in `compute_receipts.ext_jcs` and `CacheMissReason::UpstreamHostChanged` | Medium on unattested external aggregators |
| **Information Disclosure** | Prompt leak via non-`ZDR` hop or logged Gateway bodies | 3-tier `ZdrAssurance`, `:fastest`/`:cheapest` block, `srx-proxy` body checks, zero-body logging | Medium on `SelfReportedAggregator` |
| **Denial of Service** | `429` retry storm, R2 Class B spike, or `metered` TOCTOU drain | `QuotaDepleted` timed backoff, immutable CDN headers, pre-flight reservation + bill-on-disconnect | Low |
| **Elevation of Privilege** | Theme key signs `Cedar` pack or unsigned GGUF injects tool delimiters | `TUF` per-class delegation, `ModelWeight`-only `UserPinned`, canonical `chat_template` override, `SupervisedAirgap` | Low |

### 7.3 Competitive Positioning and TCO

| Dimension | Hugging Face (`Interop`) | OpenCode Zen / Go (`Interop`) | `Sharbh Hub` + `Gateway` (`Apache-2.0`) |
| :--- | :--- | :--- | :--- |
| **Primary Artifact** | Raw weights + Inference Providers router | Curated PAYG (`Zen`) + open-weight plan (`Go`) | Signed manifests + blind-streaming router |
| **Platform Markup** | `0%` on Inference Providers; Pro credits | Usage pricing (`Zen`); ~$10–$40/mo (`Go`) | Self-hostable `Apache-2.0`; hosted pricing in [business.md](./business.md) |
| **Self-Hostable** | No (managed SaaS) | No (managed SaaS) | Yes (static index + pure-Rust sibling binary) |
| **Offline / Airgap** | Manual cache download only | Blocked (cloud-only) | Local snapshot + `WeightCasStore` offline mode |
| **Provenance** | Repository commit hashes | No signed per-turn route receipt | `TUF` + `DSSE` Ed25519 + `X-Srx-Route-Attestation` |

### 7.4 Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost | Sharbh Outcome |
| :--- | :--- | :--- | :--- | :--- |
| **Air-Gapped Security Lead** | Approve verified weights and `Cedar` packs offline | Unsigned mirrors and opaque SaaS gateways | Low (static mirror import) | `TUF` + `DSSE` snapshot + `SupervisedAirgap` |
| **Daily Coding Agent User** | Predictable monthly spend without surprise overages | Silent paid spillover and `429` quarantine loops | Low (drop-in `UserGlobal` config) | `BillingClass` barrier + local spillover notice |
| **Enterprise Platform Team** | Centralize team inference with zero payload logging | SaaS data-processing risk and fragmented keys | Low (single `srx-gateway` binary) | Self-hosted `Apache-2.0` gateway + `X-Srx-Route-Attestation` |

### 7.5 Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **First 5h `429` quarantines healthy `Go`/`pack` account** | High | High | Premature loss of paid tier | `status = 'cooldown'`, `reason_code = "quota_5h"` | Auto-recover at `until_ns`; zero fault increment |
| **`pack` adverse selection under `Refinery` waves** | High | Medium | Unbounded GPU loss | `wholesale_usd_micros` 5h/monthly meter | `amber` throttle + `<= 2` stream cap + local fallback |
| **Cross-origin mirror redirect leaks `hf_token`** | Critical | Low | Credential disclosure | `srx-proxy` redirect check | Strip `Authorization` on origin change; abort `> 5` hops |
| **Silent upstream quantization drift** | Medium | Medium | Degraded tool-call JSON | Temperature-0 canary probe | Quarantine degraded host; notify operator |
| **Untrusted HF GGUF injects prompt delimiters** | High | Medium | Unauthorized tool-call attempt | Manifest trust rank + `Cedar` gate | Canonical `chat_template` override + `SupervisedAirgap` |

---

## 8. Five-Phase Rollout Schedule

| Phase | Target | Deliverable and Acceptance Gate |
| :--- | :--- | :--- |
| **Phase 0 (Landed)** | `v0.0.1` | `design/platforms.md`, `adr/0014-platforms.md`, Track 9 `Interop` dossiers (`huggingface`, `opencode-zen`), `features/ledger.yaml` parity, `srx-proto`/`srx-policy`/`srx-kernel`/`srx-llm` hardening. |
| **Phase 1 (Landed)** | `v0.1.0` | `srx-proxy` outbound `tokio-rustls`, dial-time DNS IP pinning, OS-keyring injection, and JSON-body `model`/`:subprovider` checks for `DeclassificationReceipt`s; `srx-llm` OpenAI Responses API (`/v1/responses`), `upstream_path`/`wire_protocol`, honest `User-Agent`/`X-Request-Id`, and rolling-window `429` mapping. |
| **Phase 2 (Landed)** | `v0.1.x`–`v0.2.0` | Shared `TUF` + `DSSE` Ed25519 verifier in `srx-proto::hub` and `srx-policy::hub`, `4 MiB` chunk-verified streaming download in `srx-sandbox::hub_download`, sibling `provenance.json` in `srx-llm`, `srx hub` CLI (`verify`, `list`, `search`, `diff`, `pin-check`, `sync`, `pull`, `pin-pull`, `webseed-pull`) with `--brand` presets (`sharbh`, `shulni`, `prangri`) and compiled-in Trika `TUF` root backed by isolated `srx-proxy --hub-fetch-json`, and `SharbhDev/catalog` verified by `srx-hub catalog-check` and `pack-keys` across all six Trika Pages origins in `SharbhDev/hub` CI. |
| **Phase 3 (Landed)** | `v0.2.0`–`v0.3.0+` | Phase 3A client contracts (`srx-proto::gateway`, `srx-policy::gateway` with weak Ed25519 key rejection across both route attestations and declassification receipts plus attestation field bounds, `srx-llm::gateway` with bounded `AmberBackpressureController` and duplicate attestation dropping, provider slug `gateway`, Wave O–AB live `X-Srx-*` capture with stale `last_gateway_meta` clearing, duplicate and non-UTF-8 `X-Srx-Route-Attestation` rejection, burst `429`/`529` millisecond and `X-Srx-Quota-Reset-*` retry-after mapping, `X-Srx-Quota-Reset-At` epoch-second parsing clamped to `31 d` with stale-header clearing, `srx-llm serve` `AmberBackpressureController` wiring and typed gateway/quota error codes, SSE `[DONE]` attribution, `Idempotency-Key` proxy emission, live Ed25519 `X-Srx-Route-Attestation` verification via `GatewayAttestationVerifier` bound to wire `x-request-id` with pre-flight revoked-key rejection and fail-closed `LlmError::RouteAttestationInvalid` in `LlmRouter`, `srx-kernel` `GatewayClientConfig` with Ed25519 key validation, monotonic `OrgMdm` tightening, and repo `.srx/config.toml` `[llm.gateway]` denial across `resolve()` and `resolve_llm()`, `srx-proxy` `CMP-18` response header stripping, strict `X-Request-Id`/`Idempotency-Key` validation, weak-key and Serve-mode `allow_lan_rfc1918` tier gating, Slowloris `header_read_timeout`/`max_headers(128)`, bounded `--broker-stdin-json` entries, bodyless read-only aggregator `GET`/`HEAD` discovery allowlist, duplicate `Content-Range`, non-identity `Content-Encoding`, and `Content-Length` checks in `hub_download` with LAN-tier and bearer env guards in `--hub-fetch-json`, incremental zero-buffering scrubbed SSE streaming with per-frame idle timeout, encoded and non-UTF-8 fail-closed line-scrub tests, and signed `X-Srx-Route-Attestation` passthrough, `AmberBackpressureController` local offload, `pack` bulk-wave router guard, `CacheMissReason::UpstreamHostChanged` attribution, `Red` candidate demotion, and `compute_receipts.ext_jcs` gateway metadata with `route_attestation_sha256` and verified attestation fields), `srx gateway` CLI (`verify-attestation --config`, `check-admission`, `check-config`, `parse-headers --config` with duplicate/empty attestation rejection, `probe --endpoint all` with latency histogram monotonicity, duplicate/`+Inf`/`_sum` checks, and `p95`/`avg` bounds), and linked sibling submodule `SharbhDev/gateway` (`srx-gateway`: blind streams, `fallback_upstreams` with per-upstream shards and `model_map`, active transport and HTTP `502`/`503`/`504`/`529` failover, 60-second half-open passive cooldown, multi-upstream canary probes, per-tenant `max_rpm` and `max_tpm` with `Retry-After`, `POST /v1/embeddings`, `GET /v1/models` allowlist filter, `model_prices`, `allowed_models`, `SIGHUP` reload, `OnceLock` TLS cache, bounded keep-alive pool, Slowloris header and body timeouts, immediate keep-alive shutdown, upstream latency histogram, `x-request-id`/`nosniff`/`no-store` headers, URL scheme validation, dial-time IMDS/link-local IP guard, `tenant-keygen`, native TLS, persistence, `/metrics`, hardened Prometheus label escaping, strict attestation validation, and fail-closed canary lock handling). Hosted `api.sharbh.dev` and `console.sharbh.dev` wait for post-`v0.1.0` sign-off. |
| **Phase 4 (Landed)** | `v0.4.0` | Activated `WASI 0.3` plugin manifests and `Cedar` capability proofs (`WasiCapabilityProof`, `.wasm` mirror checks, `--allow-wasi-plugins` CLI flag) across `srx-proto`, `srx-policy`, `srx`, and linked sibling submodule `SharbhDev/hub`. |

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies formally analyzable authorization policies for Hub artifact classes and Gateway routes. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability-scoped authority motivates `TrustRank`, signed manifests, and strict `UserGlobal` config isolation. |
| [`2502.05111v2`](https://arxiv.org/abs/2502.05111v2) | `adopt` | [decoding](../research/decoding.md) | Grammar-constrained decoding informs temperature-0 canary probes and structured tool-call validation. |
| [`10.1145/3714983.3714987`](https://doi.org/10.1145/3714983.3714987) | `adopt` | [decoding](../research/decoding.md) | AWQ grounds local quantized fallback weights delivered through `WeightCasStore` mirrors. |
