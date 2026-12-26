# Timoni

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [stefanprodan/timoni](https://github.com/stefanprodan/timoni) *(`timoni.sh`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `DCO` verified)
* **Language / Stack:** **Go** CUE-powered Kubernetes package manager (`api/`, `cmd/`, `internal/`, `blueprints/`, `schemas/`, `actions/`, `examples/`, `skills/`, `test/`, `docs/`, `.mcp.json`, `AGENTS.md`, `proto-plugin.toml`, `DCO`, `SECURITY.md`, `.goreleaser.yml`, `.golangci.yml`, `go.mod`, `go.sum`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Timoni** (`stefanprodan/timoni`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stefanprodan/timoni` | SPDX `Apache-2.0` | release `v0.38.0` | stars `2,034` | pushed `2026-12-21` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `timoni` Go CLI (`cmd/`, `internal/`) builds, pushes, validates, and applies CUE-typed Kubernetes modules. |
| **TUI** | None | Standard CLI commands and structured status output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.mcp.json`, `AGENTS.md`, `skills/`, and `schemas/` for AI/editor validation. |
| **Web** | None | Documentation hosted at `timoni.sh`. |
| **Mobile** | None | Workstation/CI Kubernetes packaging CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,034` stars, `93` forks, and `31` open issues on `stefanprodan/timoni` (`main` branch).
* **Verified release cadence:** `v0.38.0` (`2026-11-25`), preceded by `v0.37.0` (`2026-10-30`) and `v0.36.0` (`2026-10-21`), pushed `2026-12-21`.
* **Agent-native repo assets:** Root explicitly includes `.mcp.json`, `AGENTS.md`, `skills/`, and `proto-plugin.toml`.
* **DCO-only open posture:** Ships `DCO`, `SECURITY.md`, `schemas/`, `blueprints/`, and `actions/`.

---

## Core Concepts and Technical Mechanisms

* **CUE-typed Kubernetes modules (`api/`, `schemas/`, `blueprints/`):** Replaces brittle Go-template YAML generation with strict CUE type checking and schema validation.
* **OCI module distribution (`cmd/`, `internal/`):** Packages, signs, and distributes versioned Kubernetes modules directly through standard OCI registries.
* **Composable instance actions (`actions/`, `examples/`):** Standardizes reusable multi-module bundle operations and CI workflows cleanly.
* **Agent skills & MCP config (`.mcp.json`, `AGENTS.md`, `skills/`):** Exposes validated module-authoring workflows directly to AI coding assistants.
* **Toolchain pin metadata (`proto-plugin.toml`):** Integrates cleanly with reproducible developer toolchain pinning (`proto`).
* **Automated Go release pipeline (`.goreleaser.yml`, `.golangci.yml`, `Makefile`):** Ships cross-platform static binaries consistently every ~3–4 weeks.
* **Comprehensive test harness (`test/`):** Exercises CUE module compilation, diffing, OCI push/pull, and cluster apply paths.
* **Low backlog (`31` open issues):** Crisp single-maintainer focus from Flux creator Stefan Prodan.
* **Clean governance (`DCO`, `SECURITY.md`, `CONTRIBUTING.md`, `LICENSE`):** Matches Sharbh's zero-CLA DCO-only **`Apache-2.0`** model cleanly.
* **Why Sharbh uses it as Interop:** Sharbh keeps core ADE crates pure Rust with zero CUE/Go runtime embedding, and invokes **`Apache-2.0`** `timoni` strictly out-of-process for CUE-typed Kubernetes module delivery (`ADR-0008`).

```mermaid
flowchart LR
    Dev["Developer / Agent (.mcp.json + skills/)"] --> CUE["CUE Module + schemas/ + blueprints/"]
    CUE --> CLI["timoni CLI (cmd/ + internal/, v0.38.0, Apache-2.0)"]
    CLI --> OCI["OCI Registry (Signed Module Artifacts)"]
    CLI --> K8s["Target Kubernetes Cluster"]
    Sharbh["Sharbh / srx-vault"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.38.0` (`2026-11-25`, pushed `2026-12-21`, `2,034` stars, `Apache-2.0`):** Steady monthly release train (`v0.38.0`, `v0.37.0`, `v0.36.0`).
* **AI-ready developer tooling:** Added `.mcp.json`, `AGENTS.md`, and `skills/` directly in `main`.
* **Tight issue hygiene (`31` open issues, `93` forks):** Exceptionally crisp scope and fast iteration.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `schemas/`, `blueprints/`, `.mcp.json`, `proto-plugin.toml`, `DCO`, and `go.mod`.
* **Security scope:** Quarantine untrusted `.mcp.json` servers inside `srx-sandbox`, store OCI push/signing keys strictly inside `srx-vault`, and pin pre-1.0 `v0.38.x` versions explicitly.
* **Keybindings:** None; headless CLI package manager.

---

## Developer Workflow Analysis

1. **Validate CUE module schemas:** Type-check `blueprints/` and values against `schemas/` before pushing OCI artifacts.
2. **Pin OCI module digests:** Sign and reference immutable module digests recorded in `srx-verify`.
3. **Vault registry & cluster creds:** Inject kubeconfigs and signing keys dynamically from `srx-vault`.
4. **Apply via reviewed diffs:** Require `srx-policy` review before mutating target namespaces.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,034` stars, `93` forks, and `31` open issues on `stefanprodan/timoni` (`Apache-2.0`).
* **CUE evaluation latency vs. Helm rendering:** `Unmeasured` inside the Sharbh benchmark harness.
* **OCI module pull time:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Pre-1.0 API stability (`v0.38.0`):** Rapid monthly releases require CI pinning to avoid unexpected module schema churn.
* **Personal-namespace bus factor:** Strong craft from `stefanprodan`, yet single-maintainer personal ownership concentrates governance risk compared to CNCF org-hosted peers.
* **CUE learning curve:** Teams fluent in Helm Go-templates face upfront onboarding friction learning CUE constraints and unification rules.

---

## Architectural Trade-offs and Limitations

* **Type-safe CUE vs. Helm ubiquity:** Dramatically cuts whitespace/typo bugs inherent to Helm templates at the cost of a smaller third-party chart catalog.
* **OCI-native distribution vs. legacy chart repos:** Modernizes packaging cleanly while requiring OCI-compatible registries (`zot`, `distribution`).
* **External Go CLI vs. embedded Rust:** Sharbh keeps zero Go/CUE engines inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Type-safe CUE + OCI **`Apache-2.0`** + `DCO` (`2,034` stars, `31` issues). | Smaller ecosystem than Helm; CUE learning curve. |
| Modern `.mcp.json`, `AGENTS.md`, `skills/`, `proto-plugin.toml`. | Pre-1.0 churn (`v0.38.0`) and single-maintainer risk. |

| Opportunities | Threats |
| :--- | :--- |
| Type-safe schemas reduce AI-agent YAML hallucination errors cleanly. | Helm v4 / Kustomize dominate existing enterprise pipelines. |
| Direct synergy with `Flux` and OCI registries (`zot`). | Personal-namespace ownership slows regulated procurement. |

* **Strategic takeaway:** Highlight `Timoni`'s CUE schema discipline and `.mcp.json`/`skills/` ergonomics as great **`Apache-2.0`** **`Interop`** design patterns for typed agent config generation.

---

## Competitive Positioning and TCO

| Dimension | Timoni (`v0.38.0`) | Kluctl (`v2.28.2`) | ytt (`v0.56.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + CUE | Go | Go + Starlark | Pure Rust (`srx-xtask`) |
| Packaging model | Signed OCI modules | Helm/Kustomize glue | YAML AST overlays | Cargo / YAML |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund only OCI registry storage and CUE onboarding time.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants type-checked, schema-enforced Kubernetes modules distributed cleanly via OCI registries.
* **Developer:** Wants clear CUE validation errors before broken YAML ever touches a cluster.
* **Security operator:** Needs signed OCI module provenance, sandboxed `.mcp.json` tools, and vaulted signing keys.
* **Switching costs and lock-in:** Medium — standard Kubernetes manifests run anywhere, while CUE module authoring requires conversion if returning to Helm.

---

## STRIDE Threat Model

| Category | Risk in Timoni (`v0.38.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unsigned third-party OCI module pulled | Verify module signatures & digests in `srx-verify` |
| **Tampering** | Mutated module values bypass review | Validate against `schemas/` in Git CI |
| **Repudiation** | Unrecorded module push/apply | Archive bundle SHAs & versions in `srx-verify` |
| **Information Disclosure** | Signing key or kubeconfig in env | Vault keys exclusively inside `srx-vault` |
| **Denial of Service** | Unbounded CUE constraint recursion | Bound CLI eval timeouts inside `srx-policy` |
| **Elevation of Privilege** | Untrusted `.mcp.json` server runs unsandboxed | Quarantine MCP servers inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Pre-1.0 release breaks module syntax | Medium | Medium | CI package fail | Pinned `v0.38.0` | Roll back pin cleanly and update schema |
| Missing third-party module vs. Helm | Low | High | Manual authoring | Catalog check | Wrap or migrate needed charts cleanly |
| Untrusted `.mcp.json` leaks host env | High | Low | Secret exposure | `srx-sandbox` gate | Run MCP isolated with `srx-vault` |
| Signing key lost or rotated improperly | Medium | Low | Module verify fails | Signature check | Re-sign with rotated key from `srx-vault` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Modern Kubernetes platform teams and Flux users migrating off brittle Helm Go-templates. |
| **Positioning & Messaging** | Markets "a package manager for Kubernetes, powered by CUE and inspired by Helm" (`timoni.sh`). |
| **Distribution & Acquisition Channels** | Distributed via `stefanprodan/timoni` (`2,034` stars), OCI registries, and `.goreleaser.yml`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); DCO-only open governance with no proprietary paywall. |
| **Sales Motion & Adoption Loop** | Strong author credibility (Flux) and clean CUE ergonomics drive rapid developer trials. |
| **Ecosystem, Partnerships & Moats** | Tight `Flux`/OCI synergy, `.mcp.json`/`skills/`, and `proto-plugin.toml` modern DX. |
| **Retention, Expansion & Risks** | Strict CUE type safety retains adopters; Helm ecosystem inertia slows broad replacement. |

### Sharbh Counter-GTM Playbook

* **Zero CUE/Go runtime bloat:** Keep Sharbh core pure Rust while interoperating cleanly with `timoni` modules.
* **Sandboxed MCP tooling:** Isolate `.mcp.json` integrations strictly inside `srx-sandbox`.
* **Signed OCI receipts:** Store signing keys in `srx-vault` and verify module digests inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Timoni Effective Today

* Delivers a sharp **`Apache-2.0`** + `DCO` CUE Kubernetes package manager (`2,034` stars, `31` issues, `v0.38.0`) with signed OCI modules, `.mcp.json`, `AGENTS.md`, `skills/`, and `proto-plugin.toml`.

### 2. How Sharbh Outperforms or Uses It

* **Typed-packaging `Interop`:** Calls `timoni` out-of-process for CUE module repos while keeping `srxd` pure Rust (`ADR-0008`).
* **Sandbox & vault defaults:** Quarantines `.mcp.json` servers inside `srx-sandbox` and protects signing keys in `srx-vault`.
* **Receipt-backed pins:** Tracks `v0.38.x` versions and OCI digests inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Single-maintainer personal-repo governance for critical platform dependencies.
* Running unverified `.mcp.json` tool servers outside an OS sandbox.
* Pre-1.0 schema churn without strict version pinning.

---

## Primary Sources

* [stefanprodan/timoni Repository (Apache-2.0)](https://github.com/stefanprodan/timoni)
* [Timoni Official Site](https://timoni.sh)
* [Timoni `v0.38.0` Release Notes](https://github.com/stefanprodan/timoni/releases/tag/v0.38.0)
* [Timoni `LICENSE` (Apache-2.0)](https://github.com/stefanprodan/timoni/blob/main/LICENSE)

---

## Cross-References

* [ytt Dossier](../ytt/README.md)
* [Kluctl Dossier](../kluctl/README.md)
* [KubeVela Dossier](../kubevela/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
