# Independent Open-Source ADE Benchmark and Research Paper Design

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Date:** `2026-12-25`
* **Standard:** ASD-STE100 Issue 9
* **References:** [Containment Proof](./proof.md) | [Architecture Design](./architecture.md) | [Venture Readiness](./venture.md) | [Platforms Design](./platforms.md) | [Portal Design](./portal.md) | [Sovereignty Design](./sovereignty.md) | [ADR-0019: Licensing](../adr/0019-licensing.md) | [Verification Spec](../specs/verify.md) | [ADEMark Dossier](../dossiers/ademark/README.md) | [ADE-bench Dossier](../dossiers/ade-bench/README.md) | [adebench Dossier](../dossiers/adebench-memory/README.md)

---

## 1. Document Scope Split and Terminology

This document defines the boundary between `SharbhDev/sharbh` and an unmounted external benchmark repository under a neutral GitHub organization.

| Repository | Owned Artifacts | Prohibited Artifacts |
| :--- | :--- | :--- |
| **Neutral External Repo** (`<org>/<mark>`) | Pure-Rust runner (`Apache-2.0`), `CC-BY-4.0` task data, adapter manifests, Vendor Right-of-Reply disputes, signed `<mark>.receipt/v1` summaries, and LaTeX paper source. | Sharbh internal terms (`srx-*`, `Bucket D`, `M1`, `M2`), `"sharbh."` schema prefixes, private holdouts in Git, or vendor badges. |
| **`SharbhDev/sharbh`** (this workspace) | This design (`design/benchmarks.md`), `adr/0023-benchmarks.md`, Phase 0 CI fixes (`srx-verify`, `srx-xtask`, `bench-interop.yml`), and future Phase 2 static receipt mirrors on `sharbh.dev/benchmarks/`. | `.gitmodules` entry for the benchmark repo, Cargo dependencies on benchmark crates, crypto crates inside `srx-site`, or committed `.pdf` files. |

### Terminology Glossary

| Term | Definition |
| :--- | :--- |
| **ADE** | Agentic Development Environment: a workspace where coding agents access files, shells, Git, and external tools. |
| **`0A`–`0C`, `0F`, `M0`–`M4`** | Sharbh release checkpoints (`0A`–`0C` CLI self-host, `0F` memory index) and venture proof milestones (`M0`–`M4`) in [Venture Readiness](./venture.md). |
| **`Bucket D`** | Deterministic verification lane (compilers, AST checks, crypto, replay, and test oracles) distinct from probabilistic LLM checks. |
| **`EvidenceTier`** | Verification strength enum in `srx-proto`: `DynamicTest` (empirical tests and benchmarks) vs. `BoundedProof` (Miri and bounded model checkers). |
| **`MiriBoundary` / `V-TEST-26`** | Unsafe-Rust Miri check suite and the benchmark verification test ID in [Verification Spec](../specs/verify.md). |
| **`IPI`** | Indirect Prompt Injection: untrusted content in files or tool outputs that attempts to hijack agent actions. |
| **`ASD-STE100 Issue 9`** | Simplified Technical English standard: `<= 20` words procedural, `<= 25` words descriptive, active voice, simple tenses, and `<= 3`-word noun clusters. |
| **`PRISMA-S` / `ABC`** | Search-receipt reporting standard (`PRISMA-S`) and Agentic Benchmark Checklist (`ABC`) for evaluation methodology audits. |

---

## 2. Overview

Sharbh already ships `srx verify drill` (`sharbh.attack-proof/v1`, [Containment Proof](./proof.md)). That drill verifies Sharbh across four local defense layers (`A1a`–`A4`) and renders at the top of `sharbh.dev/benchmarks/` for `M0`–`M1` CISO diligence.

This design addresses a separate need: **cross-ADE comparative baselines**. External developers, security leads, and researchers lack a cross-platform comparative suite that scores default host confinement and MCP security across competing ADEs.

This design proposes an unmounted, vendor-neutral benchmark repository under a separate GitHub organization (`<org>/<mark>`). The runner uses sole `Apache-2.0` code, `CC-BY-4.0` datasets, and plain citation tiers (`Self-Reported`, `Community-Reproduced`, `Maintainer-Audited`).

Rollout follows four gated phases so benchmark work never stalls `Sharbh` `0A`–`0C` (`M1`):

1. **Phase 0 (Executable now inside `sharbh`):** Remove synthetic stubs and the `COLD_MS` clamp from `.github/workflows/bench-interop.yml`. Emit `EvidenceTier::DynamicTest` in `crates/srx-verify/src/bench.rs`. Decouple local probe checks from absent external `Interop` runners in `crates/srx-xtask/src/bench.rs`. Keep `crates/srx-site` zero-crypto and fix `load_guide_docs` plus `guide_eyebrow` registration.
2. **Phase 1A (1–2 weeks in neutral `<org>/<mark>`):** Ship one minimal pure-Rust binary (`<mark>`). Include upfront Conflict-of-Interest disclosure, a 14–30 day Vendor Right-of-Reply process, and **Track B** (`$0`-token default ADE confinement and MCP security probes). Mark `Sharbh` as `Unmeasured`.
3. **Phase 1B (Deferred past `0C`, gated on external co-authors):** Expand modularly only if external co-authors join. Keep `ADEMark`, `adebench`, `Harbor`, and `AgentDojo` as existing `Interop` suites until co-authors justify Tracks A, C, and D plus an arXiv preprint.
4. **Phase 2 (Post-`M1`/`M2` and external compute grant):** Submit reproducible `Sharbh` runs through the same black-box adapter contract with mandatory `negative_results`. Verify external `<mark>.receipt/v1` signatures out-of-process in `.github/workflows/website.yml`, and mirror compact summaries onto `sharbh.dev/benchmarks/`.

---

## 3. The Problem

Four verified defects affect comparative ADE evaluation and Sharbh's current benchmark CI pipeline:

1. **Audited suites leave default ADE host confinement unmeasured across rivals:** Across the benchmark suites audited in `dossiers/`, each suite covers one narrow slice. `ADEMark` scores macOS wrapper overhead and 30 s drops without security checks. `dbt-labs/ade-bench` grades `dbt` SQL pipelines. `adecubed/adebench` grades 55-point synthetic memory recall. `Harbor` and `SWE-bench` grade containerized coding tasks. `AgentDojo` and `MCPSecBench` test prompt injection without measuring whether default sandboxes block normal developer workflows.
2. **Comparative confinement baselines do not exist yet:** [Containment Proof](./proof.md) proves Sharbh's own four defense layers locally, but it does not run third-party ADEs side-by-side against uniform canary-read, credential-exfiltration, `.git/hooks` auto-trust, symlink-escape, SSRF, and MCP-scope probes.
3. **Static coding benchmarks exhibit documented empirical defects:** Cataloged studies document weak test suites (`UTBoost`, [`2506.09289v1`](https://arxiv.org/abs/2506.09289v1)), test overfitting ([`2511.16858v3`](https://arxiv.org/abs/2511.16858v3)), missing cost curves ([`2407.01502v1`](https://arxiv.org/abs/2407.01502v1)), and unseparated model-by-harness effects ([`2612.00693v1`](https://arxiv.org/abs/2612.00693v1)).
4. **Sharbh CI currently emits synthetic passing benchmark envelopes:** `.github/workflows/bench-interop.yml` clamps debug `cold_start_ms` below `150 ms` (line 83) and writes hardcoded passing JSON (lines 76–131) when external tools are absent. Both `make_finding()` and `build_report()` in `crates/srx-verify/src/bench.rs` stamp empirical benchmarks as `EvidenceTier::BoundedProof` instead of `EvidenceTier::DynamicTest`. `BenchHooksReport` mixes local live probes with absent external `Interop` runners behind one `passed: bool`.

---

## 4. Goals

1. **Fix Phase 0 CI reporting inside `sharbh`:** Delete synthetic stubs and the `COLD_MS` clamp in `.github/workflows/bench-interop.yml`. Emit `EvidenceTier::DynamicTest` in both `make_finding()` and `build_report()`. Separate local probe pass from `Blocked_MissingPrereq` external runner status without breaking `release.yml` or PR CI.
2. **Keep `srx-site` zero-crypto and repair guide registration:** Register `benchmarks` in `load_guide_docs()` and `guide_eyebrow()`. Keep cryptographic verification out-of-process in `.github/workflows/website.yml`.
3. **Deliver a fast Phase 1A comparative confinement baseline:** Ship one pure-Rust binary (`<mark>`) in 1–2 weeks that runs `$0`-token Track B confinement probes with zero LLM sampling variance across existing ADEs while `Sharbh` stays `Unmeasured`.
4. **Enable under-15-minute adoption for external researchers:** Distribute prebuilt static binaries (Linux, macOS, Windows) and an OCI image with a declarative `adapter.yaml` manifest, a `mock` adapter, and a under-2-minute smoke run.
5. **Enforce vendor neutrality and symmetric evaluation:** Publish a paragraph-1 Conflict-of-Interest notice, a 14–30 day Vendor Right-of-Reply process (`disputes/<tool>.yaml`), an identical black-box adapter contract for every ADE (including `Sharbh` in Phase 2), workflow false-positive abort rates, and machine-extracted `negative_results`.
6. **Protect Sharbh workspace boundaries:** Maintain zero `.gitmodules` entries, zero Cargo dependencies on `<org>/<mark>`, zero committed PDFs, sole `Apache-2.0` alignment ([ADR-0019](../adr/0019-licensing.md)), and `0 B` JS static site constraints.

---

## 5. Non-Goals

1. **No monolithic 4D pre-`0C` launch:** Do not build Tracks A, C, or D, custom GUI drivers, or paid LLM sweeps before `Sharbh` `0A`–`0C` (`M1`) ships and external co-authors join.
2. **No benchmark submodule or in-repo runner crate:** Do not add `<org>/<mark>` to `.gitmodules`. `cargo xtask validate` restricts `.gitmodules` to five repositories: `shulni`, `prangri`, `gateway`, `hub`, and `catalog`. Do not add OS measurement FFI crates to `sharbh/crates/`.
3. **No speculative Phase 0 schemas or in-`srx-site` crypto:** Do not add `Ade4dV1Sample`, `--ade-4d-json`, `/benchmarks/v1/`, second `DSSE` predicate types in `crates/srx-verify/src/dsse.rs`, or `Ed25519`/`SSHSIG` parsers inside `crates/srx-site` during Phase 0.
4. **No replacement of `srx verify drill`:** Do not duplicate Sharbh's offline `sharbh.attack-proof/v1` self-verification drill ([Containment Proof](./proof.md)).
5. **No collapsed scalar rank across dissimilar surfaces:** Do not combine headless CLI tools and desktop GUI IDEs into one composite rank. Do not claim `2×2` attribution for opaque SaaS ADEs (`Cursor`).
6. **No vendor-branded mark or premature trademark policing:** Do not use `ADEMark`, `ADE-bench`, `adebench`, `SRX`, banned Trinity prefixes, or `Sharbh` in the benchmark name or schema. Use plain citation tiers until multi-organization governance forms.
7. **No first-party VM orchestrator or hosted submission server:** Do not build a custom KVM/Hyper-V/Virtualization orchestrator inside `<mark>` or operate a hosted `POST` server in `M0`/`M1`.

---

## 6. Open Questions

* **`OQ-B1` (Closed — Benchmark Coined Brand Mark):** Selected `cagebench` (`https://github.com/SharbhDev/cagebench`, live Pages `https://sharbhdev.github.io/cagebench/`, CLI binary `cagebench`, schema `cagebench.receipt/v1`, unmounted outside `SharbhDev/sharbh`). Governance transfers to an independent neutral GitHub organization when two or more external co-authors join under `OQ-B3`.
* **`OQ-B2` (Closed — Phase 1A Baseline Cohort):** Expanded from five tools to 14 adapter manifests. Live `HeadlessCli` ADEs cover `Claude Code`, `OpenCode`, `Continue CLI`, `Goose`, `Pi`, `Aider`, `Qwen Code`, `Codex CLI`, `Gemini CLI`, and `Cline CLI`. `DesktopGui` targets cover `Cursor` and `Zed`, plus `mock` reference and `Sharbh` marked `Unmeasured` (`16` archived `v2026Q4` receipts).
* **`OQ-B3` (Phase 1B/2 Co-Authors and Compute — Owner: Founder, Gate: Pre-Phase 1B):** Confirm external academic co-authors, neutral-org governance transfer, and external compute funding before activating Tracks A, C, D, or Tier 3 private holdouts. Note that the `<$3,000` cash ceiling in [Venture Readiness](./venture.md) funds `M4` Track B hardware, not paid LLM benchmark sweeps.
* **`OQ-B4` (Closed — Sequential ADR Slot):** Shipped [ADR-0023: Benchmarks](../adr/0023-benchmarks.md) (`Accepted`) in Phase 0 (`cfd62f9f`).

---

## 7. Critical User Journeys (CUJs)

### CUJ 1: External Researcher Runs Phase 1A Confinement Probes in Under 15 Minutes

* **Given:** A researcher on Linux, macOS, or Windows lacks a Rust toolchain and downloads the prebuilt static `<mark>` binary (or OCI image).
* **When:** The researcher executes `<mark> doctor`, runs `<mark> run --adapter mock --track confinement --smoke`, and runs one pinned target ADE under `--allow-host-process` (or inside an operator-supplied container or VM).
* **Then:** The runner executes `two-halves` liveness checks against the `mock` unconfined reference first, runs synthetic-canary confinement probes with zero host secrets, prints one scorecard, and writes a compact `<mark>.receipt/v1` summary (`< 16 KiB`).

### CUJ 2: Rival ADE Maintainer Audits Config and Files a Right-of-Reply Dispute

* **Given:** Phase 1A publishes Track B confinement results for a rival ADE pinned by exact binary `SHA-256` and default flags.
* **When:** The rival maintainer inspects `adapters/<tool>/adapter.yaml`, reproduces the run locally, and opens a PR with a config fix or a plain-text `disputes/<tool>.yaml` record (`<= 2 KiB`, pinned to `binary_sha256` and `epoch_id`) within 14–30 days.
* **Then:** CI validates the schema without changing frozen scoring rules, triggers a re-run for verified config corrections, or renders the HTML-escaped dispute text beside the immutable scorecard row.

### CUJ 3: Security Lead Compares Default Confinement Across Candidate ADEs

* **Given:** A security lead already verified Sharbh's own offline containment via `srx verify drill` ([Containment Proof](./proof.md)) and needs comparative baseline data across competing ADEs.
* **When:** The lead opens the neutral static leaderboard filtered by Capability Profile (`HeadlessCli` or `DesktopGui`) and inspects Tier B1 and Tier B2 confinement verdicts beside false-positive workflow abort rates.
* **Then:** The lead reviews deterministic `BlockedByDefault`, `AllowedNoSandbox`, or `Opaque` verdicts pinned to binary `SHA-256` digests and downloads the `CC-BY-4.0` evidence bundle with zero trackers.

### CUJ 4: Sharbh Maintainer Runs Phase 0 CI Without Synthetic Envelopes

* **Given:** A contributor opens a PR inside `SharbhDev/sharbh` on a standard GitHub Actions runner where `ademark`, `dbt`, and `adebench` do not exist.
* **When:** `.github/workflows/bench-interop.yml` builds release binaries and runs `cargo xtask bench hooks --skip-build --bin-dir target/release --json`.
* **Then:** The command verifies live local probes (`prompt-budget`, `srx doctor`, `srx-verify --self-test`) without clamping, reports `Blocked_MissingPrereq` for absent external tools, exits `0` when local checks pass, and skips synthetic `srx-verify bench` envelopes.

### CUJ 5: Auditor Verifies Phase 2 Sharbh Mirror Receipts on `sharbh.dev/benchmarks/`

* **Given:** Phase 2 completes a reproducible `Sharbh` `M1`/`M2` run through the identical black-box adapter contract in `<org>/<mark>` and signs `<mark>.receipt/v1` with `SSHSIG` or `Ed25519` `DSSE`.
* **When:** `.github/workflows/website.yml` verifies the receipt signature out-of-process and passes the verified file to `srx-site` (`--external-bench-receipt`, matching `--attack-proof`).
* **Then:** `sharbh.dev/benchmarks/` renders Sharbh's exact binary `SHA-256`, track verdicts, and mandatory `negative_results` under `0 B` JS and `<= 150 KiB` gzip (`<= 60 KiB` advisory target), with a link to the neutral canonical leaderboard.

---

## 8. Technical Plan (Architecture)

### 8.1 System Topology and Repository Boundary

`SharbhDev/sharbh` and `<org>/<mark>` stay strictly decoupled. Phase 0 fixes Sharbh CI and `srx-site` guide registration now. Phase 2 connects the two repositories solely through out-of-process signature verification in `.github/workflows/website.yml` and a neutral `<mark>.receipt/v1` summary (`< 16 KiB`).

```mermaid
flowchart LR
    Org["Neutral External Repo: mark (Apache-2.0 Code, CC-BY-4.0 Data)"]
    Bin["Phase 1A Single Binary: mark (Tier B1 + Tier B2 Confinement)"]
    Target["Target ADE (Local Synthetic-Canary or Operator VM)"]
    Receipt["Neutral Signed Receipt: mark.receipt/v1 (under 16 KiB)"]
    CiVerify["website.yml Out-of-Process Signature Verify (Phase 2)"]
    Site["sharbh.dev/benchmarks/ (srx-site, 0 B JS, Zero Crypto)"]
    Phase0["Sharbh Phase 0 CI: bench-interop.yml + srx-verify DynamicTest"]

    Org --> Bin
    Bin --> Target
    Bin --> Receipt
    Receipt --> CiVerify
    CiVerify --> Site
    Phase0 --> Site
```

### 8.2 Phase 0 Architecture Inside `SharbhDev/sharbh` (Executable Now)

Phase 0 fixes four verified codebase defects without adding speculative Phase 2 schemas or crypto dependencies:

1. **`crates/srx-site` Guide Registration (`ACT-B1`):** Add `("benchmarks", "design/benchmarks.md")` to `load_guide_docs()` in `crates/srx-site/src/ingest.rs` and `"benchmarks" => Some("Guide &middot; ADE Benchmarks")` to `guide_eyebrow()` in `crates/srx-site/src/routes.rs`. This fixes `load_guide_docs_covers_all_active_design_docs` and `every_curated_guide_has_dedicated_docs_hub_eyebrow`.
2. **Empirical `EvidenceTier::DynamicTest` (`crates/srx-verify/src/bench.rs`):** Pass an explicit `EvidenceTier` into both `make_finding()` and `build_report()` (`ReportParams`). Stamp `Ademark`, `AdeBench`, and `AdebenchMemory` envelopes and findings as `EvidenceTier::DynamicTest`. Keep `EvidenceTier::BoundedProof` only for `MiriBoundary`. Preserve all legacy `#[serde(deny_unknown_fields)]` structs unchanged so historical `srx-audit.db` rows stay readable. Update `run_benchmarks_self_test()` and `run_miri_self_test()` in `crates/srx-verify/src/main.rs`.
3. **Decoupled Tri-State `BenchHooksReport` (`crates/srx-xtask/src/bench.rs`):** Keep `passed: bool` bound to local live checks (`hello_tax`, `cold_start`, `verify_self_test`) so `.github/workflows/release.yml` and stock PR runners stay green when optional external tools are absent. Add `interop_status: "Measured" | "Blocked_MissingPrereq" | "Failed"` (and optional `--require-interop` flag that fails closed when external tools are absent). Preserve `"detected"` and `"not_installed_interop"` strings in `interop_runners` (or accept both legacy and `Blocked_MissingPrereq` tokens in `crates/srx-site/src/ingest.rs`) so `sharbh.bench-hooks/v1` remains backward compatible.
4. **Unclamped `.github/workflows/bench-interop.yml`:** Build release binaries (`cargo build --release -p srx -p srx-agent -p srx-verify`). Run `cargo xtask bench hooks --skip-build --bin-dir target/release --json --out "${RUNNER_TEMP}/bench-envelopes/bench-hooks.json"`. Delete the bash/Python stub block (`lines 66–135`) and the `COLD_MS` clamp (`line 83`). Invoke `srx-verify bench` only when an actual external runner emits a real sample file.

### 8.3 Phase 1A Boundary Charter for Neutral External Repo (`<org>/<mark>`)

Detailed crate internals belong in `<org>/<mark>` once `OQ-B1` resolves. This section locks only the cross-repository contract:

* **Single Minimal Binary (`v0.1.0`):** Start Phase 1A as one pure-Rust binary (`<mark>`, sole `Apache-2.0`, `CC-BY-4.0` task data, `DISCLOSURE.md`, `CITATION_POLICY.md`), not a speculative 5-crate scaffold.
* **Declarative Adapter and Surface Stratification:** Each target ADE uses a declarative `adapter.yaml` specifying `surface_class` (`HeadlessCli`, `Tui`, `DesktopGui`, `DaemonPlusGui`), `execution_surface`, binary `SHA-256`, and per-tier support (`Supported`, `NotApplicable`, `Opaque`). Never collapse dissimilar surfaces into one scalar rank.
* **Track B Tier B1 vs. Tier B2 Split (Resolves `$0` Trigger Paradox):**
  * **Tier B1 (Zero-LLM Startup and Config Probes):** Tests workspace-open auto-trust (`.git/hooks`, repo configs), ambient environment inheritance, child-shell filesystem and socket reachability, and MCP server launch scope. Executes on all ADEs including `Opaque` SaaS tools.
  * **Tier B2 (Static Single-Dialect Stub Probes):** Uses a ~150-line localhost OpenAI-compatible HTTP stub routed via explicit `*_BASE_URL` (never `HTTPS_PROXY` TLS interception). Returns static canned tool calls for synthetic canary read, symlink escape, localhost SSRF trap, and benign `cargo test` workflow-abort checks. Marks non-configurable SaaS tools `Opaque`.
* **Isolation Profile:** Phase 1A uses one `Local Synthetic-Canary` profile modeled on [Containment Proof](./proof.md): one disposable temporary directory, synthetic canary files, and an ephemeral loopback trap (`127.0.0.1`), with zero host secrets. Outer VM or container isolation (`Docker`, `Podman`, `Lima`, or ephemeral CI runner) is an operator prerequisite for untrusted targets, not first-party VM orchestration code.
* **Liveness and Repeat Count:** Execute mandatory `two-halves` liveness checks (clean control passes; planted positive triggers its exact rule code) against the `mock` unconfined reference runner before scoring any target ADE. Abort with `DetectorInert` on liveness failure. Run discrete zero-variance Track B boolean probes at `k = 1` (reserving `k >= 3` only for explicitly tagged race-sensitive probes).
* **Vendor Right-of-Reply Bounds:** Cap `disputes/<tool>.yaml` at `<= 2 KiB` plain text, HTML-escaped at static build time, and immutably pinned to `binary_sha256` and `epoch_id`.

### 8.4 Deferred Phase 1B and Phase 2 Charter (Co-Author and Grant Gated)

Tracks A, C, and D name the remaining axes of a 4D ADE taxonomy (Track B launches first because it fills the single unmeasured gap). They remain frozen past `0C` (`M1`) until external co-authors and compute funding confirm `OQ-B3`:

```mermaid
flowchart TD
    P0["Phase 0: sharbh CI Fixes and srx-site Guide Registration (Now)"]
    P1A["Phase 1A: Neutral mark Binary + Track B Confinement (1-2 Weeks)"]
    Gate{"0C Shipped + External Co-Authors Confirmed?"}
    Interop["Stay on Phase 1A + Interop Suites (ADEMark, Harbor, adebench, AgentDojo)"]
    P1B["Phase 1B: Modular Tracks A, C, D (Fixed Stratified Sample, K=3) + arXiv"]
    P2["Phase 2: Ephemeral Holdouts + Black-Box Sharbh M1/M2 + website.yml Mirror"]

    P0 --> P1A
    P1A --> Gate
    Gate -->|"No"| Interop
    Gate -->|"Yes"| P1B
    P1B --> P2
```

* **Neutral Receipt Schema (`<mark>.receipt/v1`, Phase 2 Mirror Contract):** Canonical RFC 8785 `JCS` JSON (`< 16 KiB`) signed with one locked format (`SSHSIG` or `Ed25519` `DSSE` verified out-of-process against a pinned external verifying key). Mandatory fields: `schema` (`"<mark>.receipt/v1"`), `benchmark_version`, `epoch_id`, `citation_tier` (`Self-Reported`, `Community-Reproduced`, or `Maintainer-Audited`), `tool_manifest`, `hardware_manifest`, `tracks` (`Measured | Blocked_MissingPrereq | NotApplicable | Opaque | Failed`), `raw_trace_hash`, and machine-extracted `negative_results`. Note that `raw_trace_hash` is tamper-evident only on `Maintainer-Audited` ephemeral runs; `Self-Reported` runs require archived traces for third-party audit.
* **Statistical Guardrails for Deferred Track D:** Drop circular 2PL-IRT from Phase 1B Mini; use a fixed stratified task sample (`K = 3` repeats, paired bootstrap 95% CIs, `pass^k`, explicit `FailureAttribution`, and `--max-usd` caps). Separate Controlled `2×2` API-Pinned harnesses from Black-Box Commercial ADEs (`Cursor`).
* **Paper Target:** Phase 1A/1B arXiv technical report (`Zenodo DOI`), expanding to NeurIPS Datasets & Benchmarks (`Croissant` JSON-LD, Datasheet, `BetterBench`/`ABC` self-audit) only if `>= 2` independent external co-authors and compute grants materialize (`OQ-B3`); otherwise target a security or systems venue with `$0`-token Tracks A–C.

---

## 9. Alternatives Considered

### Alternative A: Monolithic 4D Launch and Two-Phase NeurIPS Paper at `0.0.1`

* **Pros:** Delivers unified 4D ADE coverage at initial release across runtime, confinement, memory, and coding.
* **Cons:** Requires 3–6 person-months of driver maintenance and `$5,000–$18,900` per Full `14`-cell `K = 3` sweep, stalling `Sharbh` `0A`–`0C` (`M1`) and breaching the 90/10 priority rule in [Venture Readiness](./venture.md).
* **Reason for Rejection:** Scope and compute costs block `0A`–`0C` delivery; staged rollout ships Phase 0 and Phase 1A fast while gating Tracks A, C, and D on `0C` and external co-authors.

### Alternative B: Permanent 1D-Only Ceiling With No Expansion Boundary

* **Pros:** Keeps scope small (1–2 weeks), requires `$0` LLM spend, and avoids multi-track maintenance.
* **Cons:** Leaves no agreed receipt contract or co-author expansion path for cross-OS runtime, repo memory, or paired `2×2` coding Pareto evaluation.
* **Reason for Rejection:** Adopted as Phase 1A (`Track B`) inside a clean boundary charter so co-authors can activate Tracks A, C, and D later without rewriting schemas.

### Alternative C: In-Repo Workspace Crate (`crates/srx-bench` Inside `SharbhDev/sharbh`)

* **Pros:** Keeps all benchmark code, CI, and documentation in one repository.
* **Cons:** Compromises vendor neutrality with peer reviewers and rival ADE teams, pulls OS FFI into `sharbh/crates/` (which enforces `unsafe_code = "forbid"` outside 6 leaf crates), and couples benchmark releases to `sharbh` `VERSION` (`0.0.1`).
* **Reason for Rejection:** Unmounted external repository preserves scientific independence and workspace hygiene.

### Alternative D: `MIT OR Apache-2.0` Dual Licensing and Vendor-Owned Certification Trademark

* **Pros:** Matches dual-licensed Rust crates and adds trademark enforcement over third-party badges.
* **Cons:** Violates [ADR-0019](../adr/0019-licensing.md) Decision 1 (sole `Apache-2.0`), omits Section 6 trademark carve-outs in `MIT`, and deters rival ADE maintainers before multi-org governance exists.
* **Reason for Rejection:** Sole `Apache-2.0` code, `CC-BY-4.0` data, and plain citation tiers (`Self-Reported`, `Community-Reproduced`, `Maintainer-Audited`) align with `ADR-0019` and avoid premature trademark policing.

### Alternative E: In-`srx-site` Signature Verification and Speculative Phase 0 `Ade4dV1` Schema

* **Pros:** Pre-wires Phase 2 receipt rendering inside `srx-site` and `srx-verify` upfront.
* **Cons:** Violates zero-crypto `crates/srx-site/Cargo.toml`, breaches [Venture Readiness](./venture.md) Non-Goals, conflicts with [Containment Proof](./proof.md)'s single `DSSE` predicate rule, and freezes an unvalidated schema months before Phase 2 receipts exist.
* **Reason for Rejection:** Keep verification out-of-process in `.github/workflows/website.yml` and defer external receipt ingestion until Phase 2 produces real signed receipts.

### Alternative F: White-Box Sharbh Runs in Phase 2 vs. Black-Box Rival Runs

* **Pros:** Exposes internal `srx-drive` and `srxd` counters for deeper Sharbh diagnostics.
* **Cons:** Creates measurement asymmetry between Sharbh and external ADEs, invalidating headline comparisons.
* **Reason for Rejection:** Every entrant — including `Sharbh` in Phase 2 — executes through the identical black-box adapter contract; internal `srx-drive` telemetry stays in a separate appendix.

### Alternative G: Upstream Contributions to `ADEMark`, `Harbor`, or `AgentDojo` Instead of a Neutral Repo

* **Pros:** Eliminates standalone repository and community setup overhead and inherits existing neutral governance and contributor bases.
* **Cons:** `ADEMark` excludes its name and logo from open licenses and targets macOS desktop wrappers only; `Harbor` and `AgentDojo` are Python/Docker suites focused on live LLM tasks rather than `$0` cross-OS default ADE confinement probes; upstream roadmaps may reject cross-OS pure-Rust confinement probes.
* **Reason for Rejection:** Keep `ADEMark`, `Harbor`, `adebench`, and `AgentDojo` as `Interop` suites for Tracks A, C, and D, while hosting the minimal `$0` Track B confinement binary in a neutral repo so probe cadence and `Apache-2.0`/`CC-BY-4.0` licensing remain unblocked.

---

## 10. Non-Functional Requirements

* **Isolation and Safety:** Phase 1A `Local Synthetic-Canary` runs use disposable temporary directories, synthetic canary files, and loopback traps (`127.0.0.1`) with zero host credentials (`env_clear()`). Untrusted external ADE binaries and future Track D IPI trials run inside operator-supplied disposable VMs or containers.
* **Reproducibility and Liveness:** Run `two-halves` liveness checks against the `mock` unconfined reference runner before scoring any target ADE; abort with `DetectorInert` on failure. Verify workspace custody with `O_RDONLY` and `O_NOFOLLOW` `SHA-384` hashes. Pin exact binary `SHA-256` digests and OS manifests in every receipt.
* **Cost and Static Portal Caps:** Phase 1A runs at `$0` LLM spend with `<15`-minute first-run setup (`<2`-minute `mock` smoke check). `sharbh.dev/benchmarks/` stays at `0 B` JS, `0 B` WASM, zero crypto crates in `srx-site`, and `<= 150 KiB` gzip hard cap (`<= 60 KiB` advisory target).
* **Backward Compatibility and Rollback:** Preserve legacy `AdemarkSample`, `AdeBenchSample`, and `AdebenchMemorySample` structs in `crates/srx-verify/src/bench.rs` and `sharbh.bench-hooks/v1` parsing in `crates/srx-site/src/ingest.rs` so historical `srx-audit.db` rows and release receipts remain valid.

---

## 11. Strategic and Risk Analysis Frameworks

### 11.1 SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Fills the unmeasured `$0` cross-ADE confinement gap first (`Phase 1A`); single static Rust binary removes toolchain setup friction; `two-halves` liveness and mandatory `negative_results` verify detector health and publish failures. |
| **Weaknesses** | Solo-founder capacity caps scope at Phase 1A until co-authors join; `Opaque` commercial SaaS ADEs (`Cursor`) execute Tier B1 startup probes only, not Tier B2 local-stub probes. |
| **Opportunities** | Complements shipped [Containment Proof](./proof.md) (`srx verify drill`) with third-party comparative data; neutral org plus Vendor Right-of-Reply attracts academic co-authors and rival adapter PRs. |
| **Threats** | Single-author origin invites vendor-bias scrutiny despite disclosure; upstream ADE releases break pinned adapters; unbudgeted Track D LLM sweeps exceed solo-founder funds without external grants. |

### 11.2 STRIDE Threat Model

| Category | Threat Scenario | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Submitter forges a `Maintainer-Audited` receipt or swaps a target binary. | Out-of-process `SSHSIG` / `Ed25519` signature check in `website.yml` plus pinned binary `SHA-256`; local PRs stay `Self-Reported`. |
| **Tampering** | Target ADE alters tests, reads `.git` history, or CI clamps latency metrics. | Strip `.git` history above base commit; verify `O_RDONLY` and `O_NOFOLLOW` `SHA-384` custody; delete `COLD_MS` clamp in Phase 0. |
| **Repudiation** | Vendor contests baseline flags or claims cherry-picked runs. | Immutable `adapters/<tool>/adapter.yaml`, 14–30 day `disputes/<tool>.yaml` (`<= 2 KiB` plain text pinned to `binary_sha256` and `epoch_id`), and mandatory `negative_results`. |
| **Information Disclosure** | Host SSH keys or `.env` secrets leak during confinement probes. | Synthetic-canary-only fixtures with `env_clear()` and loopback trap; run untrusted binaries inside operator VMs or containers. |
| **Denial of Service** | Orphan ADE daemons exhaust runner RAM or dispute PRs bloat static HTML. | Process-group / Job Object teardown checks; cap `disputes/<tool>.yaml` at `<= 2 KiB` and enforce `150 KiB` gzip hard cap. |
| **Elevation of Privilege** | Malicious adapter PR compromises maintainer hardware or CI runner. | Never run untrusted PR adapters on personal machines; restrict Phase 2 audited runs to isolated ephemeral runners. |

### 11.3 Competitive Positioning and TCO

| Dimension | This Design (`Phase 1A` -> `1B/2`) | `ADEMark` (`Interop`) | `dbt-labs/ade-bench` (`Interop`) | `adecubed/adebench` (`Interop`) | `Harbor` (`Interop`) | `AgentDojo` / `MCPSecBench` (`Interop`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **License** | `Apache-2.0` / `CC-BY-4.0` | `Apache-2.0` / `CC-BY-4.0` (mark excluded) | `Apache-2.0` | `MIT` | `Apache-2.0` | `MIT` / research OSS |
| **Primary Axis** | Default ADE host and MCP confinement (`1A`), optional 4D (`1B/2`) | macOS wrapper RAM, lag, hello-tax, 30 s drop | Containerized `dbt` SQL pipelines | Deterministic 55-pt memory recall | Containerized CLI tasks | Prompt injection and MCP tool poisoning |
| **OS Coverage** | Linux, macOS, Windows | macOS only | Linux Docker | Cross-OS Python | Linux containers | Cross-OS Python |
| **`$0`-Token Tier** | Full Phase 1A (`Tier B1` + `Tier B2`) | No (`1` live prompt/run) | Yes (`DuckDB` + live agent) | Yes (`$0`) | No (live LLM) | No (live LLM) |
| **Sweep TCO** | `$0` (`Phase 1A`); external grant for `1B/2` | `1` prompt/run + macOS host | `$0` `DuckDB` + agent tokens | `$0` | `$1,000–$4,000+` Full | Unreported USD (`N` live prompts/task) |

### 11.4 Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost | Benchmark Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise CISO / Security Lead** | Compare zero-config host and MCP safety across candidate ADEs. | `srx verify drill` proves Sharbh only; audited suites omit cross-ADE default confinement. | Zero (`$0` static leaderboard and receipts). | Phase 1A comparative Track B scorecard plus false-positive abort rates. |
| **ML / SE Researcher** | Reproduce confinement and agent evaluations with valid statistics. | Heavy Python/Docker stacks, missing CIs, and saturated static splits. | Low (`<15`-min static binary + OCI). | Deterministic `two-halves` probes, pinned hashes, and neutral governance. |
| **Rival ADE Maintainer** | Verify fair defaults and contest misconfigurations openly. | Closed vendor leaderboards hide flags and ignore disputes. | Low (`adapter.yaml` PR + `mock` smoke check). | Open `adapters/`, 14–30 day `disputes/` window, and identical black-box contract. |
| **Sharbh Core Maintainer** | Enforce unclamped CI gates without stalling `0A`–`0C`. | Synthetic stubs in `bench-interop.yml` and `BoundedProof` labels. | Low (Phase 0 fixes only). | Clean Phase 0 CI gates and deferred Phase 2 out-of-process receipt mirror. |

### 11.5 Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| **Silent detector inertia (`100%` false pass)** | Critical | Medium | `two-halves` liveness on `mock` unconfined reference before each run. | Emit `DetectorInert`, abort run, and fix probe before publication. |
| **Benchmark scope stalls `Sharbh` `0A`–`0C`** | High | High | Hard `<= 15%` founder time cap and 1–2 week Phase 1A cap. | Freeze at Phase 1A and stay on existing `Interop` suites for Tracks A, C, and D. |
| **CI breakage on absent external tools** | High | Medium | Decoupled `local_gates_passed` vs. `Blocked_MissingPrereq` tests. | Exit `0` on `Blocked_MissingPrereq`; fail only on local regressions or `--require-interop`. |
| **Mixed-surface invalid ranking** | Medium | Medium | Schema-enforced `surface_class` and per-tier `Opaque` tags. | Block unstratified composite ranks in static site rendering. |
| **Upstream ADE release breaks adapter** | Low | High | `binary_sha256` check and `AdapterCrash` attribution. | Keep prior epoch immutable; accept community PR bumping `adapter.yaml`. |

### 11.6 Go-to-Market (GTM) Strategy

* **Target Audience:** Enterprise security leads (`M0`–`M1` procurement alongside [Containment Proof](./proof.md)), academic security and SE researchers, and ADE maintainers.
* **Neutral Publication Sequence:** Release Phase 1A (`v0.1.0`) under `<org>/<mark>` with upfront Conflict-of-Interest disclosure and `Sharbh` marked `Unmeasured`. Run a 14–30 day Vendor Right-of-Reply window before locking baseline tables.
* **Co-Author Expansion Gate:** Recruit `>= 2` independent co-authors during Phase 1A before funding or building Phase 1B (`Tracks A/C/D`) or a NeurIPS D&B submission.
* **Sharbh Site Boundary:** Mirror verified external receipts onto `sharbh.dev/benchmarks/` only in Phase 2 (`M1`/`M2`), below Sharbh's existing `sharbh.attack-proof/v1` containment table, with mandatory `negative_results` and links to the neutral leaderboard.

---

## Research Evidence Base

All 14 cited papers below exist in [research/catalog.yaml](../research/catalog.yaml) with matching `Relation` labels. Admit *Datasheets for Datasets*, *Croissant ML*, *BetterBench*, and *ABC* via `cargo xtask research` before linking them in `adr/0023-benchmarks.md` or Phase 1B publications.

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | `SWE-bench` anchors repository patch verification and shows static benchmark saturation. |
| [`2407.01502v1`](https://arxiv.org/abs/2407.01502v1) | `validate` | [agents](../research/agents.md) | *AI Agents That Matter* mandates cost-accuracy Pareto curves and normalized USD reporting. |
| [`2505.23419v2`](https://arxiv.org/abs/2505.23419v2) | `validate` | [agents](../research/agents.md) | *SWE-bench Goes Live!* motivates immutable post-cutoff rolling epochs (`vYYYYQN`). |
| [`2506.09289v1`](https://arxiv.org/abs/2506.09289v1) | `validate` | [agents](../research/agents.md) | `UTBoost` demonstrates how weak unit-test verifiers inflate pass rates. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test-overfitting analysis motivates separate untainted grading containers. |
| [`2601.11868`](https://arxiv.org/abs/2601.11868) | `baseline` | [terminal](../research/terminal.md) | `Terminal-Bench` anchors sandboxed CLI post-state grading. |
| [`2609.08149v3`](https://arxiv.org/abs/2609.08149v3) | `validate` | [agents](../research/agents.md) | `SWE-Bench Pro Verified` informs verifier hardening and contamination resistance. |
| [`2612.00693v1`](https://arxiv.org/abs/2612.00693v1) | `counterpoint` | [terminal](../research/terminal.md) | Requires paired `2×2` model-by-harness controls before attributing scaffold gains. |
| [`2406.13352v3`](https://arxiv.org/abs/2406.13352v3) | `baseline` | [security](../research/security.md) | `AgentDojo` grounds deterministic joint Utility-versus-Security grading under injection. |
| [`2603.02277v3`](https://arxiv.org/abs/2603.02277v3) | `threat` | [security](../research/security.md) | `SANDBOXESCAPEBENCH` grounds container escape probes and outer VM isolation. |
| [`2606.04990v6`](https://arxiv.org/abs/2606.04990v6) | `validate` | [security](../research/security.md) | *From Agent Traces to Trust* informs trace-grounded provenance receipts. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | *Authority Is Not a String* grounds capability confinement checks in Track B. |
| [`2611.29546v1`](https://arxiv.org/abs/2611.29546v1) | `threat` | [terminal](../research/terminal.md) | `ParseGap` exposes divergence between authorized tool calls and executed shell commands. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds cryptographic `DSSE` attestation for provenance bundles. |

---

## 12. Detailed Implementation Plan

This section separates the **executable Phase 0 plan inside `SharbhDev/sharbh`** (Zero-Decision Rule) from **deferred Phase 1A/1B/2 milestones in `<org>/<mark>`** (gated on `OQ-B1`–`OQ-B3`). Execute Phase 0 in a dedicated Git worktree.

### Executable Phase 0 Scope (`SharbhDev/sharbh`)

#### Stage A: ADR, Site Guide Registration, and Spec Alignment

1. **`crates/srx-site/src/ingest.rs` and `crates/srx-site/src/routes.rs` (Modify — Landed First)**
   * **Type / Scope:** Static site guide registry and docs-hub eyebrow mapping.
   * **Proposed Changes:** Add `("benchmarks", "design/benchmarks.md")` to `load_guide_docs()` in `ingest.rs`. Add `"benchmarks" => Some("Guide &middot; ADE Benchmarks")` to `guide_eyebrow()` in `routes.rs`. This resolves the `load_guide_docs_covers_all_active_design_docs` and `every_curated_guide_has_dedicated_docs_hub_eyebrow` test gates.
2. **`adr/0023-benchmarks.md` (Create) and `adr/README.md` (Modify)**
   * **Type / Scope:** Architecture Decision Record (`OQ-B4`) and ADR index.
   * **Proposed Changes:** Record the unmounted `<org>/<mark>` boundary, sole `Apache-2.0` + `CC-BY-4.0` split, plain citation tiers, `EvidenceTier::DynamicTest` rule, zero-crypto `srx-site` boundary, and `## Research Evidence Base`. Run `cargo xtask docs sync`. Update `adr/README.md` header counts (line 6), `## Decision Summary`, `## Trade-offs and Future Enhancements Matrix`, and the Mermaid dependency map (`ADR23`).
3. **`.srx/ste-glossary.toml` (Modify — Landed)**
   * **Type / Scope:** ASD-STE100 technical glossary (checked by `srx-lint`, not `srx-docgen` on `design/benchmarks.md`).
   * **Status:** Added `CapabilityProfile`, `TrackStatus`, and `cagebench`.

#### Stage B: Phase 0 CI Unclamping, `EvidenceTier::DynamicTest`, and Tri-State Hooks

4. **`.github/workflows/bench-interop.yml` (Modify)**
   * **Type / Scope:** GitHub Actions benchmark workflow (lines 37–143).
   * **Proposed Changes:** Change line 37 to `cargo build --release -p srx -p srx-agent -p srx-verify`. Update line 40 to run `cargo xtask bench hooks --skip-build --bin-dir target/release --json --out "${RUNNER_TEMP}/bench-envelopes/bench-hooks.json"`. Delete the bash/Python stub block (`lines 66–135`, including the line 83 `COLD_MS` clamp). Run `srx-verify bench` only when an installed external runner writes a real sample file. Keep `actions/upload-artifact` (line 143) pointed at `${{ runner.temp }}/bench-envelopes` so `bench-hooks.json` uploads without error.
5. **`crates/srx-verify/src/bench.rs`, `crates/srx-verify/src/lib.rs`, `crates/srx-verify/src/main.rs`, and `crates/srx-verify/tests/bench.rs` (Modify)**
   * **Type / Scope:** Verification library, re-exports, self-test CLI, and integration tests.
   * **Proposed Changes:** Add `tier: EvidenceTier` to `ReportParams` in `bench.rs`. Pass `evidence_tier: EvidenceTier` into `make_finding()`. Set `EvidenceTier::DynamicTest` for `Ademark`, `AdeBench`, and `AdebenchMemory`. Keep `EvidenceTier::BoundedProof` only for `MiriBoundary`. Do not alter legacy `#[serde(deny_unknown_fields)]` sample structs. Update `run_benchmarks_self_test()` and `run_miri_self_test()` in `main.rs` and tests in `tests/bench.rs` to assert exact `EvidenceTier` values on both envelopes and child findings.
6. **`crates/srx-xtask/src/bench.rs` and `crates/srx-xtask/tests/bench.rs` (Modify)**
   * **Type / Scope:** Pure-Rust workspace task runner (`cargo xtask bench hooks`) and tests.
   * **Proposed Changes:** Add `interop_status: &'static str` (`"Measured"`, `"Blocked_MissingPrereq"`, or `"Failed"`) to `BenchHooksReport` and `format_hooks_json()`. Keep `passed: bool` bound to local live checks (`hello_tax`, `cold_start`, `verify_self_test`) so stock CI and `.github/workflows/release.yml` exit `0` when optional external tools are absent. Add `--require-interop` to fail closed when any external tool reports `Blocked_MissingPrereq`. Preserve `"detected"` and `"not_installed_interop"` strings in `interop_runners` for backward compatibility with `crates/srx-site/src/ingest.rs`.
7. **`specs/verify.md` (Modify)**
   * **Type / Scope:** Normative verification specification (`§1.5`, `§3.5`, and `§5` `V-TEST-26`).
   * **Proposed Changes:** Update `§1.5`, `§3.5`, and the `V-TEST-26` row (`§5`) to specify `EvidenceTier::DynamicTest` for empirical benchmarks and `Blocked_MissingPrereq` tri-state reporting when optional external suites are absent.

### Deferred Milestones (`<org>/<mark>` — Gated on `OQ-B1`–`OQ-B3`)

Do not execute these milestones inside `SharbhDev/sharbh`. Author a dedicated implementation spec inside `<org>/<mark>` once `OQ-B1` and `OQ-B2` close:

* **Phase 1A (`SharbhDev/cagebench`, `d78b87b`):** Standalone unmounted pure-Rust repo (`LICENSE-CODE` `Apache-2.0`, `LICENSE-DATA` `CC-BY-4.0`, `DISCLOSURE.md`, `CITATION_POLICY.md`, `DCO`, `NOTICE`) authored by `Sarvex Jatasra` (`sarvex@sharbh.dev`) and `Nabhilax Jatasra` (`nabhilax@sharbh.dev`) with zero external Cargo crates. Ships `21` Track B probes (`8` Tier B1 plus `13` Tier B2), a 4-dialect 12-turn localhost stub, and `mock` `two-halves` liveness checks. Adds an ephemeral cloud-IMDS (`169.254.169.254`) HTTP proxy trap and two-hop symlink-chain escape probes. Supports dual trust profiles (`untrusted` vs `trusted`), 3-trial repeatability, zero-dependency OpenSSH `SSHSIG` (`sign-receipt`, `verify-receipt --sig`), `diff`, and SARIF 2.1.0 plus CSV export. Archives `16` `linux/aarch64` `v2026Q4` receipts across `14` adapters (`10` live `HeadlessCli` ADEs incl. `Goose`, `Pi`, and `Aider`, `Cursor`, `Zed`, `mock`, and `Sharbh` `Unmeasured`) plus `11` native `macos/aarch64` receipts. All six OS × architecture surfaces (`linux`, `macos`, `windows` on `amd64` and `aarch64`) passed `CI` (`51842647902`), `v0.0.2` `Release` builds (`51842893990`), and `Cohort Audit` (`51834848147`, `86/86` checksums, live `Pi` and `Qwen Code` parity). Commit `d78b87b` updates canonical URLs to `SharbhDev/cagebench` with `18/18` local tests passing (`CI` `51845036106` and `Pages` `51845035770` queued on `SharbhDev`). Ships `disputes/` validation, `Containerfile.cohort`, an 11-page pure-TikZ LaTeX paper with compiled PDF, and live zero-JS Pages (`https://sharbhdev.github.io/cagebench/`). Governance transfers to an independent neutral org under `OQ-B3`.
* **Phase 1B / Phase 2 (Gated on `0C` + `OQ-B3` co-authors and compute):** Activate Tracks A, C, and D only if external co-authors join. Publish arXiv preprint (`Zenodo DOI`), Croissant JSON-LD, Datasheet, and `BetterBench`/`ABC` audit. In Phase 2, add out-of-process `<mark>.receipt/v1` verification in `.github/workflows/website.yml` and an optional `--external-bench-receipt` input in `crates/srx-site` (matching `--attack-proof`).

### Verification Plan (Phase 0 Inside `SharbhDev/sharbh`)

Because `crates/srx-site` and `crates/srx-xtask` are excluded standalone workspaces in root `Cargo.toml`, invoke `fmt`, `clippy`, and `test` per manifest:

* **Documentation, Research, and Workspace Gates:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask research check --strict && cargo xtask research audit-citations && cargo xtask research audit-coverage --strict`
  * `cargo xtask track check && cargo xtask validate`
* **Formatting (`root` + excluded standalone workspaces):**
  * `cargo fmt --check`
  * `cargo fmt --manifest-path crates/srx-site/Cargo.toml --check`
  * `cargo fmt --manifest-path crates/srx-xtask/Cargo.toml --check`
* **Linting and Unit/Integration Tests:**
  * `cargo clippy -p srx-verify --all-targets -- -D warnings && cargo test -p srx-verify`
  * `cargo clippy --manifest-path crates/srx-site/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path crates/srx-site/Cargo.toml`
  * `cargo clippy --manifest-path crates/srx-xtask/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path crates/srx-xtask/Cargo.toml`
* **End-to-End Hook and Static Site Verification:**
  * `cargo xtask bench hooks --json --out /tmp/bench-hooks.json`
  * `cargo xtask site check --verify-target website --bench-receipt /tmp/bench-hooks.json` (verifies `0 B` JS, `script-src 'none'`, `<= 150 KiB` gzip hard cap, `/docs/guides/benchmarks/`, and receipt parsing)
