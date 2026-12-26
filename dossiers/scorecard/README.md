# OpenSSF Scorecard

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ossf/scorecard](https://github.com/ossf/scorecard) *(`scorecard.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** automated repository security-health evaluator (`cmd/`, `pkg/`, `internal/`, `checker/`, `checks/`, `probes/`, `finding/`, `policy/`, `remediation/`, `clients/`, `cron/`, `e2e/`, `utests/`, `governance/`, `openspec/`, `options/`, `stats/`, `docs/`, `config/`, `main.go`, `.ko.yaml`, `security-insights.yml`, `ARCHITECTURE.md`, `CHARTER.md`, `SECURITY.md`, `AGENTS.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenSSF Scorecard** (`ossf/scorecard`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ossf/scorecard` | SPDX `Apache-2.0` | release `v5.7.0` | stars `5,968` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `scorecard` Go CLI built from `main.go` and `cmd/` scoring repositories and outputting structured findings. |
| **TUI** | None | No built-in full-screen terminal UI. |
| **Desktop GUI** | None | Headless CLI and batch scanner (`cron/`). |
| **IDE** | Partial | Ships `openspec/`, `security-insights.yml`, `AGENTS.md`, and `ARCHITECTURE.md`. |
| **Web** | None | No bundled web console inside `ossf/scorecard` (`scorecard.dev` hosts public docs). |
| **Mobile** | None | CI/security CLI tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,968` stars, `844` forks, and `277` open issues on `ossf/scorecard` (`main` branch).
* **Self-builds with `ko`:** Root includes `.ko.yaml` alongside `.goreleaser.yml` and `Dockerfile`.
* **Structured policy & insights:** Root ships `policy/`, `probes/`, `finding/`, `remediation/`, and `security-insights.yml`.
* **Release cadence:** Latest `v5.7.0` (`2026-11-19`), preceded by `v5.6.0` (`2026-10-12`) and `v5.5.0` (`2026-04-23`).

---

## Core Concepts and Technical Mechanisms

* **Modular security checks (`checks/`, `checker/`):** Evaluates repository posture across branch protection, pinning, fuzzing, SAST, licenses, and maintenance signals.
* **Reusable probe layer (`probes/`):** Separates raw evidence collection probes from scoring aggregation cleanly.
* **Structured findings (`finding/`):** Emits machine-readable findings supporting SARIF, JSON, and policy evaluation pipelines.
* **Policy and remediation engine (`policy/`, `remediation/`):** Maps check failures against score thresholds and actionable remediation advice.
* **Repository API clients (`clients/`):** Queries GitHub/GitLab APIs and local checkouts cleanly behind typed interfaces.
* **CLI and batch execution (`main.go`, `cmd/`, `cron/`, `options/`):** Supports single-repo CLI checks and scheduled ecosystem-wide sweeps.
* **Verification suites (`e2e/`, `utests/`):** Tests individual probes, checks, and scoring outputs deterministically.
* **Governance and specs (`governance/`, `openspec/`, `CHARTER.md`, `ARCHITECTURE.md`, `MAINTAINERS.md`):** Documents OpenSSF ownership and check specs.
* **Security insights (`security-insights.yml`, `SECURITY.md`, `codeql.js`):** Dogfoods machine-readable security metadata directly on itself.
* **Metrics and logging (`stats/`, `log/`, `errors/`, `config/`):** Tracks probe outcomes, API errors, and rate-limit behavior.
* **Why Sharbh uses it as Interop:** Sharbh runs pure-Rust local verification via `srx-verify` and `cargo xtask`. It interops optionally with **`Apache-2.0`** `OpenSSF Scorecard` to audit external third-party repositories before adopting or ranking them (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-verify (Pure Rust)"] --> Target["External Repo URL / Local Path"]
    Target --> Clients["clients/ (Git / Forges)"]
    Clients --> Probes["probes/ Evidence Collection"]
    Probes --> Checks["checks/ + checker/ Scoring"]
    Checks --> Out["finding/ + policy/ + remediation/"]
    Out --> Gate["srx-verify Supply-Chain Gate"]
```

---

## Release Notes and Feature Evolution

* **`v5.7.0` (`2026-11-19`, pushed `2026-12-25`, `5,968` stars, `Apache-2.0`):** Latest minor release of the OpenSSF security-health evaluator.
* **`v5.6.0` (`2026-10-12`) and `v5.5.0` (`2026-04-23`):** Steady OpenSSF minor cadence with continuous `main` commits.
* **Probe-based modularity:** Separates `probes/`, `checks/`, `finding/`, and `remediation/` cleanly for downstream reuse.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `config/`, `policy/`, `security-insights.yml`, `.ko.yaml`, `.goreleaser.yml`, `lychee.toml`, and `Makefile`.
* **Security controls:** Store read-only GitHub API tokens for `clients/` strictly inside `srx-vault`, enforce minimum policy thresholds in `policy/`, and verify binary digests via `srx-verify`.
* **Keybindings:** None; headless CLI tool.

---

## Developer Workflow Analysis

1. **Keep Sharbh checks pure Rust:** Enforce license, signature, doc, and architecture gates natively with `cargo xtask` (`srx-verify`, `ADR-0008`).
2. **Audit candidate dependencies:** Run external `Scorecard` against candidate OSS repos to gather structured `finding/` and `remediation/` signals.
3. **Vault read-only API tokens:** Keep GitHub/GitLab PATs used by `clients/` strictly inside `srx-vault`.
4. **Watch API rate limits:** Cache `Scorecard` outputs locally and respect forge REST rate limits cleanly.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,968` stars, `844` forks, and `277` open issues on `ossf/scorecard` (`Apache-2.0`).
* **Per-repo scan latency and API quota usage:** `Unmeasured` inside the Sharbh benchmark harness.
* **Cron sweep throughput (`cron/`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Token scope risk:** Running `Scorecard` with overly privileged write PATs violates least-privilege; use minimal read-only scopes stored in `srx-vault`.
* **Heuristic false signals:** Automated repo checks miss context (e.g., private CI runners or alternative signing workflows such as SSH vs. Sigstore).
* **User pain points:** Heavy GitHub REST API rate-limit consumption during batch scans, plus `277` open issues around probe edge cases.

---

## Architectural Trade-offs and Limitations

* **Automated ecosystem-wide risk signals vs. heuristic false positives:** Fast standardized scoring scales across thousands of repos, yet cannot replace deep manual license/code review (e.g., catching split `LICENSE` files).
* **External Go CLI vs. pure-Rust `srx-verify`:** Sharbh keeps workspace enforcement pure Rust and calls `Scorecard` strictly as an **`Interop`** signal source.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`Apache-2.0`** OpenSSF standard (`5,968` stars, `v5.7.0`). | REST API rate-limit pressure during batch scans. |
| Clean `probes/` -> `checks/` -> `finding/` -> `remediation/` design. | Heuristics can miss split licenses or non-GitHub CI controls. |

| Opportunities | Threats |
| :--- | :--- |
| Strong complement to Sharbh dossier audits and `srx-verify` gating. | Over-reliance on numeric scores without reading `LICENSE` text. |
| Structured `security-insights.yml` aligns with machine-readable audits. | Excessive PAT scopes expose forge accounts if leaked. |

* **Strategic takeaway:** Pair **`Apache-2.0`** `OpenSSF Scorecard` signals with Sharbh's explicit `LICENSE` header inspection and pure-Rust `srx-verify` gates.

---

## Competitive Positioning and TCO

| Dimension | Scorecard (`v5.7.0`) | Sigstore Rekor (`v1.6.6`) | SLSA Verifier (`v2.7.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | `Apache-2.0` (**Archived**) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Disqualified`** | Core platform |
| Primary role | Repo health scoring | Transparency log | SLSA verifier (legacy) | Pure-Rust ADE (`srx-verify`) |
| Runtime | Go CLI / cron | Go + Trillian + DB | Archived Go CLI | Pure Rust |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund only read-only forge API quotas and CI runner minutes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants automated, reproducible repository health scoring (`checks/`, `probes/`) across third-party dependencies.
* **Platform developer:** Wants actionable `remediation/` guidance and machine-readable `finding/` outputs in CI.
* **Supply-chain operator:** Wants continuous monitoring of archival, branch-protection, and pinning signals.
* **Switching costs and lock-in:** Low — standard `finding/` and SARIF outputs integrate cleanly with any security gate.

---

## STRIDE Threat Model

| Category | Risk in Scorecard (`v5.7.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Manipulated repo metadata inflates score | Pair scores with explicit GraphQL & `LICENSE` review |
| **Tampering** | Overbroad PAT mutates scanned repositories | Use strictly read-only tokens inside `srx-vault` |
| **Repudiation** | Unrecorded policy threshold overrides | Commit `policy/` thresholds with SSH signing |
| **Information Disclosure** | Leaked forge PAT in CLI env/logs | Inject tokens strictly from `srx-vault` |
| **Denial of Service** | REST API secondary rate limits block sweeps | Cache scan results and respect rate-limit backoff |
| **Elevation of Privilege** | False-high score hides split copyleft `LICENSE` | Always run `srx-verify` root license header checks |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| REST API rate limit hit | Low | High | Delayed dependency scan | `stats/` / HTTP 403 log | Back off and read cached findings |
| Over-scoped write PAT leaked | Critical | Low | Forge repo compromise | Secret scanner | Revoke PAT and rotate in `srx-vault` |
| Score masks split-license trap | High | Medium | Copyleft code risk | Root `LICENSE` header audit | Disqualify per `AGENTS.md` Section 1 |
| Heuristic false negative | Low | Medium | Extra manual review | `remediation/` review | Document waiver explicitly in ADR |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open-source programs, enterprise AppSec teams, and package registries vetting dependency risk. |
| **Positioning & Messaging** | Markets "OpenSSF Scorecard - Security health metrics for Open Source." |
| **Distribution & Acquisition Channels** | Distributed via `ossf/scorecard` (`5,968` stars), `scorecard.dev`, `ko` images, and GitHub Actions. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); public API/data operated under OpenSSF community governance. |
| **Sales Motion & Adoption Loop** | Public OpenSSF badges and CI checks drive rapid organic repo adoption across GitHub. |
| **Ecosystem, Partnerships & Moats** | Linux Foundation / OpenSSF backing, `security-insights.yml`, and clean **`Apache-2.0`** governance. |
| **Retention, Expansion & Risks** | Policy gates retain enterprises; API rate limits and heuristic nuance remain key friction points. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust verification core:** Run license, citation, link, and doc checks natively inside `srx-verify` with zero API rate limits (`ADR-0008`).
* **Complementary `Interop`:** Consume **`Apache-2.0`** `Scorecard` findings as one input alongside explicit root `LICENSE` header checks.
* **Vaulted read-only tokens:** Store any forge API credentials strictly in `srx-vault`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenSSF Scorecard Effective Today

* Offers the leading **`Apache-2.0`** automated repo security evaluator (`5,968` stars, `v5.7.0`) with clean `probes/`, `checks/`, `finding/`, `policy/`, and `remediation/` layers.

### 2. How Sharbh Outperforms or Uses It

* **Optional dependency-audit interop:** Runs external `Scorecard` as an **`Interop`** signal source during external repository vetting (`ADR-0008`).
* **Zero-API local verification:** Keeps Sharbh's own repo gates pure Rust (`srx-verify`, `srx-xtask`) with no forge rate-limit dependency.
* **Explicit license-header depth:** Catches split `LICENSE` files and archival flags that numeric scores alone can miss.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Heavy forge REST API rate-limit exposure during routine batch checks.
* Treating automated heuristic scores as a substitute for direct `LICENSE` inspection.
* Running security scanners with write-scoped forge tokens.

---

## Primary Sources

* [ossf/scorecard Repository (Apache-2.0)](https://github.com/ossf/scorecard)
* [OpenSSF Scorecard Official Site](https://scorecard.dev)
* [Scorecard `v5.7.0` Release Notes](https://github.com/ossf/scorecard/releases/tag/v5.7.0)
* [Scorecard `SECURITY.md`](https://github.com/ossf/scorecard/blob/main/SECURITY.md)

---

## Cross-References

* [Sigstore Rekor Dossier](../rekor/README.md)
* [Sigstore Fulcio Dossier](../fulcio/README.md)
* [SLSA Verifier Dossier](../slsa-verifier/README.md)
* [Cosign Dossier](../cosign/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
