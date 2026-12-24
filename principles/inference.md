# P-13: Airgap-Capable Lease-Bounded Local Inference

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** Pure-compute airgap-capable inference, Two-Tier Residency on 16 GB hosts, positive weight allowlist, post-decode security, and scrubbed local adaptation.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [ADR-0006 Transport](../adr/0006-transport.md) | [ADR-0011 Inference](../adr/0011-inference.md) | [Compute Feature Spec](../features/compute.md)

---

## 1. Normative Rule

Core coding, search, edit-prediction, and voice workflows operate offline on commodity laptops with zero mandatory cloud accounts and zero silent remote fallback. Model engines run strictly as disposable pure-compute workers—never as embedded authority inside the control plane.

* **Pure compute, never authority:** Keep model runtimes and weights out of the resident daemon and core HTTP transport. Disable built-in engine tool loops so all shell, file, and network actions pass solely through the external policy gate (`P-02`).
* **Two-Tier Residency on 16 GB hosts:** Arbitrate RAM and unified memory through the host broker using two tiers: **Tier A** (small CPU/typing-resident slots kept warm with hysteresis to avoid reload thrash) and **Tier B** (one exclusive heavy accelerator slot—coding LLM, compactor, or active voice—with quantized KV cache and hard ceilings denying oversized models). Reclaim idle workers cleanly via soft unload notice and OS process exit.
* **Cold-airgap graceful degradation:** Ship zero bundled model weights in release archives. Without local weights, operate editor, terminal, FTS5 search, and deterministic verification normally, with explicit digest-verified offline import.
* **Closed positive weight allowlist:** Curated default manifests permit only `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `CC0-1.0`, or attributed `CC-BY-4.0` weights with SHA-256 and `O_NOFOLLOW` checks. Operator BYO weights remain outside Sharbh manifests with license warnings.
* **Grammar is syntax, never security:** Treat grammar-constrained decoding strictly as an untrusted syntax serializer for narrow schemas. Enforce policy, taint, human consent, and `Bucket D` checks strictly after decoding.
* **Consent-gated offline adaptation:** Run weight fine-tuning or adaptation only on capable hosts (`>= 32 GB` unified memory, discrete `>= 16 GB` VRAM, or remote GPU targets) using scrubbed, non-holdout, license-clean traces with cryptographic evaluation gates before promotion.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-llm`, `srx-agent`, `srx-kernel`, `srx-index`, `srx-onnx`, `srx-voice`, and `srx-telemetry`.
* **Milestone staging (non-normative, no 45th crate):**
  * `v0.1.0`: lean `< 25 MB` `srx-llm` transport (`HyperLocalClient` `hyper 1.x` over TCP/UDS per [ADR-0011](../adr/0011-inference.md)) plus loopback `Interop` probe (`llama-server`, `mlx-lm`, `Ollama`, `lm-studio`, `vllm` with operator-only `127.0.0.1` SSRF allowlist); `srx-onnx` INT8 embeddings (`0F`).
  * `v0.2.0+`: gated `srx-llm-local` (`srx-llm --features local-infer`, optional `local-infer-metal`) embeds pure-Rust `candle-core`, `candle-transformers`, `tokenizers` (`fancy-regex`), `llguidance`, and `MappedWeightFile` (excluding `mistralrs-core`, `hf-hub`, `reqwest`, `onig`/`onig_sys`, `openssl-sys`, `native-tls`, and built-in tool loops).
  * `v0.4.0`: `srx-voice` half-duplex `Parakeet`/`Kokoro` (`ort::RunOptions::terminate()` `< 5 ms` reclaim).
* **Two-Tier Residency (`V-LLM-12`):** Tier A `<= 1.7 GB` (`embed_small <= 120 MB`, `Silero VAD 10–15 MB`, `predict_tiny <= 1.5 GB`, `30 s` hysteresis); Tier B exclusive `<= 6.0 GB` on 16 GB hosts (`code_local` `<= 8B Q4` with `Q8_0` KV, `compact_small <= 4 GB`, or `voice_active`; deny `>= 14B Q4`).
* **Out-of-scope / owned elsewhere:** Weight/crate SPDX rules live in `P-01`; `Cedar`/loopback SSRF guards live in `P-02`; `Bucket D` verification lives in `P-04`; broker priority lives in `P-07`.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| Zero `onig`, `openssl-sys`, and `native-tls` | Live | `deny.toml` and `cargo tree` `K-INV-15` wall (`ci.yml`) |
| `srx-llm` `.no_auth()` and loopback SSRF policy | Live | `crates/srx-llm/` and `crates/srx-sandbox/tests/sandbox.rs` |
| `srx-onnx` integrity guard and offline fallback | Live | `crates/srx-onnx/tests/onnx.rs` and `K-INV-15` wall (`ci.yml`) |
| `srx-voice` offline weights, `AirgapLocal` audio wall, and half-duplex `ResourceGrant` reclaim (`FF-107`) | Live | `crates/srx-voice/tests/voice.rs` and `srx-voice --self-test` (`ci.yml`) |
| `V-LLM-12` Two-Tier Residency and VRAM unload tests | Live | `crates/srx-llm/tests/llm.rs` (`v_llm_05_and_12_vram_unload_and_16gb_residency`) |
| Gated `srx-llm-local` Candle GGUF engine and `llguidance` masking | Live | `crates/srx-llm/tests/ipc_dst.rs` and `TREE_LOCAL_INFER` wall (`ci.yml`) |
| `AgentIpcClient` cancel, host headroom telemetry, and full-stack GGUF E2E | Live | `crates/srx-agent/tests/contract_dispatch.rs`, `crates/srx-llm/tests/ipc_dst.rs` |
| `DistillationRecord` scrub and `sigstore` eval gate | Live | `crates/srx-telemetry/tests/distillation.rs` and `crates/srx-verify/tests/dsse.rs` (`V-INV-14`, `V-INV-21`) |

## 4. Refused Anti-Patterns

* Promising 14B Q4 coding models or full QLoRA training inside a 16 GB laptop budget.
* Bundling weights inside release installers or allowing non-OSI licenses (`OpenMDW-1.1`, `FunASR`, `NVIDIA Open Model`, `Llama`/`Gemma` terms) in curated manifests ([features/freeze.md](../features/freeze.md) Section 12).
* Pulling `unsloth`'s `AGPL-3.0` `studio/*` or `unsloth_cli/*` directories.
* Trusting constrained decoding as a safety guard or letting untrusted repo configs point loopback probes at arbitrary hosts.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Slot swapping incurs cold-wake latency and can evict GPU KV caches. Offline small models hit `EscalationRequired` or `Unknown` more often on complex multi-file edits when cloud escalation is disabled.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-13` sits in Rank 3. `P-02` enforces post-decode `Cedar` gates and loopback SSRF isolation; `P-04` keeps all local model outputs as `Bucket N`; `P-07` arbitrates unified memory against active `P-12` GPU UI frames (`Interactive > Foreground > Batch`).

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-13` |
| :--- | :--- | :--- | :--- |
| [`2502.05111v2`](https://arxiv.org/abs/2502.05111v2) | arXiv 2025 | [decoding](../research/decoding.md) | Grounds fast grammar-constrained decoding for structured tool outputs in `llguidance`. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | arXiv 2024 | [decoding](../research/decoding.md) | `Cerberus` grounds entropy-gated adaptive parallel decoding for local `srx-llm` speculative inference. |
| [`2406.18665v4`](https://arxiv.org/abs/2406.18665v4) | ICLR 2025 | [decoding](../research/decoding.md) | `RouteLLM` validates routing simple turns to smaller local models. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | arXiv 2024 | [decoding](../research/decoding.md) | `CachedAttention` motivates hysteresis and KV-cache reuse across turns. |
| [`2305.14314`](https://arxiv.org/abs/2305.14314) | arXiv 2023 | [decoding](../research/decoding.md) | `QLoRA` proves 4-bit adapter tuning works on high-VRAM hosts (`>= 24–48 GB`), grounding Sharbh's `>= 32 GB`/remote gate. |
| [`10.1109/asru57964.2023.10389701`](https://doi.org/10.1109/asru57964.2023.10389701) | IEEE ASRU 2023 | [voice](../research/voice.md) | Fast Conformer grounds efficient local speech-recognition inference (`Parakeet`). |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | arXiv 2026 | [decoding](../research/decoding.md) | Grammar-constrained decoding suppresses safety refusals and can jailbreak LLMs into malicious code; Sharbh enforces `Cedar`, taint, and `srx-sandbox` strictly post-decode. |
| [`2603.03305v2`](https://arxiv.org/abs/2603.03305v2) | arXiv 2026 | [decoding](../research/decoding.md) | Constrained decoding distorts token distributions and adds overhead; Sharbh keeps grammar masks minimal and aligned with prompts. |
| [`10.1038/s41586-024-07566-y`](https://doi.org/10.1038/s41586-024-07566-y) | Nature 2024 | [decoding](../research/decoding.md) | Shumailov et al. show recursive synthetic training causes model collapse; Sharbh gates optional local adaptation strictly on `Bucket D`-verified, clean, non-holdout traces with eval promotion gates. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [adr/0006-transport.md](../adr/0006-transport.md) · [adr/0011-inference.md](../adr/0011-inference.md) · [features/compute.md](../features/compute.md) · [features/voice.md](../features/voice.md) · [specs/agent.md](../specs/agent.md)
