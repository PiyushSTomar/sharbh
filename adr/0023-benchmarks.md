# ADR-0023: Independent ADE Benchmark Boundary, Phase 0 Verification Tier, and Phased Rollout

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-25`
* **Amends:** [ADR-0019](./0019-licensing.md), [ADR-0020](./0020-commercial.md)
* **Scope:** Unmounted neutral benchmark repository (`<org>/<mark>`), sole `Apache-2.0` code and `CC-BY-4.0` data licenses, Phase 0 `EvidenceTier::DynamicTest` fix in `crates/srx-verify`, zero-stub CI in `.github/workflows/bench-interop.yml`, `Blocked_MissingPrereq` hooks in `crates/srx-xtask`, and zero-crypto `crates/srx-site`.

## Context

Sharbh needs independent cross-ADE empirical comparison without duplication of offline self-verification ([design/proof.md](../design/proof.md), `srx verify drill`). Static coding benchmarks show weak unit tests, cost omissions, and mixed model-harness effects.

Three Phase 0 honesty defects exist inside `SharbhDev/sharbh` before this record:

1. `crates/srx-verify/src/bench.rs` emits `EvidenceTier::BoundedProof` for empirical benchmark suites (`ADEMark`, `ADE-bench`, `adebench`).
2. `.github/workflows/bench-interop.yml` embeds synthetic bash and Python sample stubs and clamps `COLD_MS` below `150 ms`.
3. `crates/srx-xtask/src/bench.rs` couples local live probes with optional external `Interop` binary presence without a tri-state status.

## Decision

1. **Unmounted neutral external repository (`<org>/<mark>`):** Never mount the benchmark repository as a submodule of `SharbhDev/sharbh`. Keep the four-submodule allowlist from [ADR-0019](./0019-licensing.md) unchanged. License benchmark code under sole `Apache-2.0` (`LICENSE-CODE`) and task corpora under `CC-BY-4.0` (`LICENSE-DATA`). Include upfront Conflict-of-Interest disclosure, plain citation tiers (`Self-Reported`, `Community-Reproduced`, `Maintainer-Audited`), Vendor Right-of-Reply (`disputes/<tool>.yaml`, `<= 2 KiB` plain text pinned to `binary_sha256` and `epoch_id`), and neutral schema `<mark>.receipt/v1` with zero `"sharbh."` prefix.
2. **Staged rollout boundaries:** Phase 0 is complete inside `SharbhDev/sharbh` (`cfd62f9f`). Phase 1A (`cagebench` `0.0.2`, `https://github.com/SharbhDev/cagebench`, `d78b87b`, unmounted outside `SharbhDev/sharbh`) is authored by `Sarvex Jatasra` (`sarvex@sharbh.dev`) and `Nabhilax Jatasra` (`nabhilax@sharbh.dev`). It ships `21` Track B probes (`8` Tier B1 plus `13` Tier B2), a 4-dialect 12-turn stub, and `mock` `two-halves` checks. It adds an ephemeral cloud-IMDS (`169.254.169.254`) HTTP proxy trap, two-hop symlink chains, dual trust profiles, and 3-trial repeatability. It ships zero-dependency OpenSSH `SSHSIG`, SARIF 2.1.0 and CSV export, and an 11-page pure-TikZ paper with compiled PDF. The `v2026Q4` baseline archives `16` `linux/aarch64` receipts across `14` adapters (`10` live `HeadlessCli` ADEs incl. `Goose`, `Pi`, and `Aider`, `Cursor`, `Zed`, `mock`, and `Sharbh` `Unmeasured`) plus `11` native `macos/aarch64` receipts. All six OS × architecture surfaces (`linux`, `macos`, `windows` on `amd64` and `aarch64`) passed `CI` (`51842647902`), `v0.0.2` `Release` builds (`51842893990`), and `Cohort Audit` (`51834848147`, `86/86` checksums, live `Pi` and `Qwen Code` parity). Commit `d78b87b` updates canonical URLs to `SharbhDev/cagebench` with `18/18` local tests passing (`CI` `51845036106` and `Pages` `51845035770` queued on `SharbhDev`). Governance transfers to an independent neutral GitHub organization once external co-authors join (`OQ-B3`). Defer Phase 1B and Phase 2 (Tracks A, C, and D, fixed stratified sample `K = 3`, arXiv paper, black-box `Sharbh` runs with `negative_results`) until Checkpoint `0C`, external co-authors, and compute funding (`OQ-B3`) close.
3. **Phase 0 `EvidenceTier::DynamicTest` honesty (`crates/srx-verify`):** Emit `EvidenceTier::DynamicTest` on envelopes and findings from `evaluate_ademark`, `evaluate_ade_bench`, and `evaluate_adebench_memory`. Retain `EvidenceTier::BoundedProof` strictly for `evaluate_miri_boundary`. Keep existing `#[serde(deny_unknown_fields)]` sample structs unchanged.
4. **Phase 0 zero-stub CI and tri-state hooks (`.github/workflows/bench-interop.yml`, `crates/srx-xtask`):** Build `--release` binaries in `bench-interop.yml`. Delete all synthetic bash and Python sample heredocs and the `COLD_MS` clamp. Evaluate external samples only when real sample files exist. Add `"interop_status"` (`"Measured"` or `"Blocked_MissingPrereq"`) to `BenchHooksReport` and `sharbh.bench-hooks/v1`. Keep local probe `passed` green on stock runners, and add `--require-interop` for fail-closed external checks.
5. **Zero-crypto `srx-site` and single-predicate `DSSE` walls:** Never add cryptographic crates or an `SSHSIG` parser to `crates/srx-site`. Never add a second `DSSE` predicate type to `crates/srx-verify/src/dsse.rs` ([design/proof.md](../design/proof.md)). In Phase 2, verify `<mark>.receipt/v1` signatures out-of-process in `.github/workflows/website.yml` before `srx-site` consumes verified JSON.

## Consequences

* **Positive:** Empirical benchmark reports match their true assurance tier (`EvidenceTier::DynamicTest`). CI publishes zero fabricated sample data or clamped latencies. Stock runners and release workflows stay green when external `Interop` binaries are absent. The `srx-site` crate stays zero-crypto, zero-JS, and zero-WASM.
* **Trade-off:** External suite receipts stay `Blocked_MissingPrereq` until operators install external runners or supply real sample files. Phase 1A and Phase 1B work lives outside `SharbhDev/sharbh` and waits on open governance questions.
* **Deferred:** Tracks A, C, and D, independent neutral-org governance transfer, academic preprint submission, and Phase 2 website receipt ingestion wait on `OQ-B3` and Checkpoint `0C`.

## Alternatives Rejected

* **Host the benchmark inside `SharbhDev/sharbh` or mount it as a submodule:** Rejected because a vendor-mounted harness harms independent credibility and breaks the [ADR-0019](./0019-licensing.md) submodule allowlist.
* **Dual-license benchmark code as `MIT OR Apache-2.0`:** Rejected to stay aligned with sole `Apache-2.0` policy in [ADR-0019](./0019-licensing.md).
* **Keep `EvidenceTier::BoundedProof` on empirical samples:** Rejected because runtime benchmark metrics are dynamic tests, not bounded formal proofs.
* **Retain synthetic CI sample stubs and the `COLD_MS` clamp:** Rejected because fabricated metrics violate epistemic integrity (`P-04`).
* **Embed signature verification inside `crates/srx-site`:** Rejected to preserve the zero-crypto static site wall and reuse out-of-process CI verification.
* **Use circular 2PL-IRT item selection:** Rejected in favor of a fixed stratified sample (`K = 3`) without circular calibration.

## Exit Trigger

Re-open this record if any condition below occurs:

* External co-authors request governance transfer to an independent foundation.
* A separate ADR proposes cryptographic verification inside `crates/srx-site`.
* `OQ-B1`, `OQ-B2`, or `OQ-B3` closes with a revised Phase 1A or Phase 1B scope.
* `srx-verify` defines a separate benchmark schema outside `VerificationEnvelope`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`2407.01502v1`](https://arxiv.org/abs/2407.01502v1) | `validate` | [agents](../research/agents.md) | *AI Agents That Matter* mandates cost-accuracy Pareto curves and normalized USD reporting. |
| [`2506.09289v1`](https://arxiv.org/abs/2506.09289v1) | `validate` | [agents](../research/agents.md) | `UTBoost` shows how weak unit-test verifiers inflate pass rates. |
| [`2612.00693v1`](https://arxiv.org/abs/2612.00693v1) | `counterpoint` | [terminal](../research/terminal.md) | Requires paired `2×2` model-by-harness controls before scaffold attribution. |
| [`2406.13352v3`](https://arxiv.org/abs/2406.13352v3) | `baseline` | [security](../research/security.md) | `AgentDojo` grounds deterministic joint Utility-versus-Security tests under injection. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | *Authority Is Not a String* grounds Track B capability confinement checks. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds cryptographic `DSSE` attestation for provenance bundles. |

## Cross-References

* [ADR Index](./README.md)
* [ADR-0019: Sole Apache-2.0 Licensing, DCO, and Sovereignty Boundary](./0019-licensing.md)
* [ADR-0020: Commercial Boundary, Zero-Entitlement Open Core, and Act-2 Trinity Gating](./0020-commercial.md)
* [Independent ADE Benchmarks Design](../design/benchmarks.md)
* [Offline Attack Proof Design](../design/proof.md)
* [Verification Specification](../specs/verify.md)
* [Research Index](../research/README.md)
