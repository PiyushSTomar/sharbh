# ADR-0006: Agent Runtime and LLM Transport

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** 2026-12-19
* **Scope:** `srx-agent` loop and `srx-llm` `LlmTransport`

## Context

Linking multiple LLM SDKs or agent frameworks creates duplicate HTTP stacks, mismatched retry logic, and inflated binaries. Sharbh keeps `<50 MiB` idle RSS, rolling MSRV `1.92.0+` (latest stable `1.100.x`), `rustls`-only TLS, and zero API keys in child environments.

Candidates include `opencode-ai` (`MIT`), `genai` (`MIT OR Apache-2.0`), `Goose` `oi-kit` (`Apache-2.0`), and a custom `reqwest` client.

## Decision

Sharbh builds a **first-party pure-Rust agent loop** inside `srx-agent`. Sharbh adopts **`opencode-ai`** (`MIT`, `packages/ai-rs/`) as the single **`LlmTransport`** backend inside `srx-llm`.

`srx-llm` patches `opencode-ai` `.no_auth()` to block ambient credential reads, disables `rustls-ring`/`websocket`, and supplies Sharbh's local-CA transport. It routes traffic strictly through the two-tier `srx-proxy` (`--broker` sole OS Keyring holder with `oo7` on Linux, `--session` stripping `x-srx-*`). It bundles the 38-provider `models.dev` snapshot and maps HTTP `529` to `Cooldown`. It updates `LlmTransport::stream()` to return an incremental `mpsc` receiver of `Result<StreamChunk, LlmError>` with `CancelToken` and `idempotency_key`. It keeps `v0.1.0` `srx-llm` lean (`<25 MiB` RSS), reserves an empty `cloud-transport = []` feature gate for optional `opencode-ai` linkage later, and isolates `mistralrs-core` + `llguidance` behind `srx-llm --features local-infer` (no 45th crate).

**Phase 1 `Interop` bootstrap:** Phase 1 does not link `opencode-ai`. It uses `HyperLocalClient` (`hyper 1.x` over TCP or `TokioIo` UDS) for local `Interop` engines (`llama-server`, `Ollama`, `mlx-lm`, `lm-studio`, `vllm`) and loopback `srx-proxy` calls (see [ADR-0011](./0011-inference.md)).

## Consequences

### Positive

* Ships 38 feature-gated providers (`all-providers`), bundled `models.dev` metadata, SSE/WebSocket/Bedrock framing, and prompt-cache deltas.
* Enforces Rust Edition 2024, Cargo resolver 3, rolling MSRV `1.92.0+` (above `opencode-ai` `1.88.0`), `#![forbid(unsafe_code)]`, `await_holding_lock = "deny"`, and `rustls` defaults.
* Includes deterministic `tear-pbt` property tests and `opencode-ai-replay` cassette fixtures for offline CI.
* Keeps Sharbh's Task DAG IR, `Cedar` policy, `CAS` compaction, and `srx-oracle` holdouts decoupled from external agent loops.

### Trade-offs and Mitigations

* `opencode-ai` is pre-1.0 (`0.1.1`) and iterates rapidly. Sharbh pins exact revisions and isolates signatures behind the `LlmTransport` trait.
* Optional `websocket` feature pulls `tokio-tungstenite 0.30` with `rustls-tls-native-roots`. CI verifies no `openssl-sys` enters the graph.
* Default `.from_env()` helpers conflict with secret-free worker rules. CI lints block `.from_env()` calls across worker crates.

## First-Party Library and Fork Path

If `opencode-ai` stalls, relaxes `unsafe` lints, or breaks proxy hooks, Sharbh may fork `MIT` `opencode-ai` with attribution. Sharbh may also build a first-party `srx-transport` crate over `reqwest`, `rustls`, `models.dev` catalog schemas, and `tear-pbt` cassette replay. Under [ADR-0009](./0009-shulini.md), Track B scopes `srx-agent` and `srx-llm` migration to Wave 2 and keeps `LlmTransport` behind `FoundationBridge`.

## Future Enhancements

* Add deterministic multi-provider rate-limit and outage fallback chains inside `srx-llm`.
* Pin prompt-cache prefixes (frozen Zone 0 `tools[]`) and use proportional compaction `clamp(round(effective * 0.20), 4_096, 60_000)`.
* Route intents across local (`mistral.rs`, `llama-server`, `mlx-lm`, `Exo`) and remote APIs by cost-per-clean-task.
* Pair native `CAS` tool-output compaction (`read_cas_span`) with `<1k`-token minimal prompts to cut `ADEMark` token tax.
* Add speculative draft-conditioned `llguidance` decoding informed by [`2603.03305v2`](https://arxiv.org/abs/2603.03305v2).

## Alternatives Rejected

* **`genai` (`MIT OR Apache-2.0`):** Solid standalone crate, but lacks `opencode-ai`'s coding-agent reasoning deltas, bundled `models.dev` catalog, and cassette replay fixtures.
* **`Goose` `oi-kit` (`Apache-2.0`):** Couples Sharbh's core loop to an external agent runtime rather than Sharbh's `Cedar` + `HolisticCheckpoint` kernel.
* **Custom `reqwest` stack initially:** Duplicates 38 provider parsers and streaming edge cases without differentiating Sharbh.
* **`async-openai` (`MIT`):** OpenAI-only coverage fails multi-provider and local-routing goals.

## Addendum (`2026-12-21`, `design/swarm.md`)

Read-only planning proposals reuse existing `rpc_kind::PLAN_PROPOSE` (`0x0133`) and `CapFlags::PLAN_V1` with `body_cas: Option<ContentDigest>` to stay under `INLINE_PAYLOAD_CAP = 64 KiB`. Trace metadata uses `no_std` TLV tags `0x0010..=0x0013` in `crates/srx-proto/src/codec.rs`, and `/map` crosses IPC (`0x0800..=0x08FF`) from `srx-agent` to `srx-index`.

## Exit Trigger

Fork `opencode-ai`, build `srx-transport`, or switch to `genai` if `opencode-ai` stalls for 90 days, weakens `#![forbid(unsafe_code)]`, or adds non-permissive dependencies.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Decision |
| :--- | :--- | :--- | :--- |
| [`2603.03305v2`](https://arxiv.org/abs/2603.03305v2) | `adopt` | [decoding](../research/decoding.md) | Constrained decoding limits restrict grammar masks to typed tool-call schemas. |
| [`RFC 9220`](https://www.rfc-editor.org/rfc/rfc9220) | `adopt` | [transport](../research/transport.md) | HTTP/3 WebSocket bootstrapping supports `srx-relay` fallback when proxies block WebTransport. |
| [`2608.02264v2`](https://arxiv.org/abs/2608.02264v2) | `threat` | [transport](../research/transport.md) | QUIC handshake-flood risks require rate limits and stateless Retry tokens on `srx-relay`. |

## Cross-References

* [ADR Index](./README.md)
* [ADR-0009: Two-Track Architecture](./0009-shulini.md)
* [ADR-0011: Local-First Hybrid LLM Inference](./0011-inference.md)
* [Transport Research Brief](../research/transport.md)
* [Decoding Research Brief](../research/decoding.md)
* [`opencode-ai` Dossier](../dossiers/opencode-ai/README.md)
* [OpenCode Dossier](../dossiers/opencode/README.md)
* [Constrained Decoding Paper (`2603.03305v2`)](https://arxiv.org/abs/2603.03305v2)
* [ADE Landscape Matrix](../design/landscape.md)
