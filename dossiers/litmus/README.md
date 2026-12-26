# Litmus (LitmusChaos)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [litmuschaos/litmus](https://github.com/litmuschaos/litmus) *(`litmuschaos.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE.md` verified)
* **Language / Stack:** **Go** cloud-native chaos engineering platform (`chaoscenter/`, `chaos-engineering/`, `monitoring/`, `proposals/`, `resources/`, `adopters/`, `community/`, `demo/`, `mkdocs/`, `scripts/`, `translations/`, `okteto-pipeline.yaml`, `ignore.rego`, `CHAOS_EXPERIMENT_MATURITY.md`, `GOVERNANCE.md`, `ADOPTERS.md`, `SECURITY.md`, `ROADMAP.md`, `NOTICE.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Litmus** (`litmuschaos/litmus`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `litmuschaos/litmus` | SPDX `Apache-2.0` | release `3.33.0` | stars `5,766` | pushed `2026-12-22` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Kubernetes manifests, scripts, and companion CLI flows manage experiments and probes. |
| **TUI** | None | Browser- and manifest-driven workflow rather than a terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | No bundled editor extension inside the primary repo. |
| **Web** | Full | `chaoscenter/` hosts the Litmus ChaosCenter web portal for multi-cluster experiments and ChaosHub browsing. |
| **Mobile** | None | Cluster operator web console only. |
| **Tablet** | None | No native tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,766` stars, `922` forks, and `369` open issues on `litmuschaos/litmus` (`master` branch).
* **Verified release cadence:** `3.33.0` (`2026-10-15`), preceded by `3.32.0` (`2026-09-17`) and `3.31.0` (`2026-07-15`), pushed `2026-12-22`.
* **Security/policy tooling in root:** Ships `.gitleaksignore`, `.hadolint.yaml`, `.trivyignore`, `ignore.rego`, and `fossa.md`.
* **Experiment catalog ecosystem:** Publishes reusable community experiments via ChaosHub (`hub.litmuschaos.io`).

---

## Core Concepts and Technical Mechanisms

* **ChaosCenter control plane (`chaoscenter/`):** Centralizes experiment scheduling, GitOps syncing, RBAC, and team collaboration across target clusters.
* **Chaos engineering framework (`chaos-engineering/`):** Holds core experiment workflows, maturity tracking, and architecture resources.
* **Monitoring integrations (`monitoring/`):** Connects fault-injection timelines directly with observability dashboards to validate SLO impact.
* **Experiment maturity taxonomy (`CHAOS_EXPERIMENT_MATURITY.md`):** Classifies community experiments by verification rigor and production readiness.
* **Policy-as-code exceptions (`ignore.rego`):** Uses Rego rules alongside `.trivyignore`, `.hadolint.yaml`, and `.gitleaksignore` for CI security gating.
* **License audit hygiene (`fossa.md`, `NOTICE.md`, `LICENSE`):** Tracks third-party attributions cleanly under **`Apache-2.0`**.
* **Community proposals & roadmap (`proposals/`, `ROADMAP.md`, `GOVERNANCE.md`):** Documents open CNCF feature evolution and contributor roles (`community-roles.md`).
* **Adopter registry & demos (`adopters/`, `ADOPTERS.md`, `USERS.md`, `demo/`):** Provides onboarding examples and real-world deployment references.
* **Documentation & translations (`mkdocs/`, `translations/`, `SETUP.md`):** Publishes localized setup guides and training materials (`TRAINING_AND_COURSES.md`).
* **Dev pipeline config (`okteto-pipeline.yaml`, `scripts/`, `resources/`):** Automates preview environments and shared Kubernetes manifests.
* **Why Sharbh uses it as Interop:** Sharbh keeps local ADE runtime clean and unprivileged, and invokes **`Apache-2.0`** `Litmus` strictly out-of-process in staging/CI clusters when SREs rely on ChaosHub workflows (`ADR-0008`).

```mermaid
flowchart LR
    SRE["SRE / Platform Team (srx-policy)"] --> Center["ChaosCenter (chaoscenter/, 3.33.0, Apache-2.0)"]
    Center --> Hub["ChaosHub Catalog"]
    Center --> Exec["Staging Cluster Agents"]
    Exec --> Mon["monitoring/ + SLO Probes"]
    Exec --> Sec["ignore.rego + Trivy / Hadolint Gates"]
```

---

## Release Notes and Feature Evolution

* **`3.33.0` (`2026-10-15`, pushed `2026-12-22`, `5,766` stars, `Apache-2.0`):** Latest minor release maintaining a predictable 1–2 month cadence.
* **`3.32.0` (`2026-09-17`) and `3.31.0` (`2026-07-15`):** Steady refinement of `chaoscenter/`, monitoring templates, and security gates.
* **Established CNCF community:** `922` forks, `GOVERNANCE.md`, `ADOPTERS.md`, and `COMMERCIAL_SUPPORT.md` confirm durable ecosystem backing.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `chaoscenter/`, `monitoring/`, `ignore.rego`, `.trivyignore`, `.hadolint.yaml`, `.gitleaksignore`, and `okteto-pipeline.yaml`.
* **Security scope:** Restrict `chaoscenter/` authentication behind corporate SSO/VPN, keep admin credentials inside `srx-vault`, and isolate experiment runners strictly from production namespaces.
* **Keybindings:** Browser navigation inside ChaosCenter only.

---

## Developer Workflow Analysis

1. **Browse ChaosHub templates:** Select experiments vetted against `CHAOS_EXPERIMENT_MATURITY.md`.
2. **Run strictly in staging:** Point `chaoscenter/` agents at isolated non-production Kubernetes clusters gated by `srx-policy`.
3. **Evaluate SLO probes:** Inspect `monitoring/` metrics to verify resilience thresholds automatically.
4. **Archive verification receipts:** Commit experiment manifests in Git and record outcomes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,766` stars, `922` forks, and `369` open issues on `litmuschaos/litmus` (`Apache-2.0`).
* **ChaosCenter memory footprint and probe latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Experiment execution overhead:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Centralized control-plane risk:** `chaoscenter/` coordinates multi-cluster agents; compromising its admin auth exposes every connected staging or prod cluster.
* **Suppression-file sprawl:** Maintaining `.trivyignore`, `.gitleaksignore`, and `ignore.rego` demands periodic review so stale waivers do not hide live CVEs.
* **Monorepo breadth:** `369` open issues and extensive docs/community assets can blur finding specific core operator binaries quickly.

---

## Architectural Trade-offs and Limitations

* **Rich `chaoscenter/` + ChaosHub UX vs. lighter CRD-only operators:** Great for enterprise teams sharing catalogs, heavier to host than minimal declarative `Chaos Mesh` manifests.
* **Multi-cluster portal vs. blast radius:** Centralized management eases cross-team governance while raising the value of `chaoscenter/` credentials.
* **External Go/web platform vs. pure-Rust ADE:** Sharbh avoids hosting portal infrastructure inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** CNCF platform (`5,766` stars, `3.33.0`) + ChaosHub. | Heavier `chaoscenter/` stack than minimal CLI/CRD tools. |
| Strong CI hygiene (`ignore.rego`, `.trivyignore`, `fossa.md`, `NOTICE.md`). | `369` open issues and ignore-file maintenance burden. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs well with GitOps pipelines for automated resilience gates. | `Chaos Mesh` (`8,028` stars) captures strong Go/CRD mindshare. |
| Experiment maturity guide aligns cleanly with `srx-verify` rigor. | Weak SSO/RBAC setups turn `chaoscenter/` into a high-risk target. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Litmus` available as a clean staging/CI **`Interop`** target for teams standardized on ChaosHub and `chaoscenter/`, while protecting credentials inside `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | Litmus (`3.33.0`) | Chaos Mesh (`v2.8.10`) | Containerlab (`v0.83.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`BSD-3-Clause`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Control plane | `chaoscenter/` + ChaosHub | Operator + `ui/` | Local YAML CLI | Local `srxd` daemon |
| Governance | CNCF (`GOVERNANCE.md`) | CNCF (`GOVERNANCE.md`) | Nokia / community | Open `Apache-2.0` DCO |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; optional vendor help listed in `COMMERCIAL_SUPPORT.md`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / chaos operator:** Wants reusable ChaosHub experiments and shared `chaoscenter/` dashboards across multiple teams.
* **Developer:** Wants automated steady-state probes confirming resilience regressions before merging releases.
* **Security engineer:** Needs strict RBAC isolation, clean `fossa.md` license audits, and audited `.trivyignore` waivers.
* **Switching costs and lock-in:** Low-to-medium — **`Apache-2.0`** code stays open; migrating saved ChaosCenter workflows to `Chaos Mesh` requires manifest conversion.

---

## STRIDE Threat Model

| Category | Risk in Litmus (`3.33.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen `chaoscenter/` admin session | Keep tokens exclusively in `srx-vault`; enforce SSO |
| **Tampering** | Untrusted ChaosHub experiment pulled mutable | Pin experiment digests and check `CHAOS_EXPERIMENT_MATURITY.md` |
| **Repudiation** | Ad-hoc UI runs lack Git review trail | Require Git-backed experiment specs in `srx-verify` |
| **Information Disclosure** | Connected cluster metadata exposed in portal | Restrict RBAC scopes and isolate staging networks |
| **Denial of Service** | Unbounded multi-cluster fault storm | Enforce concurrency and TTL caps via `srx-policy` |
| **Elevation of Privilege** | Over-privileged agent mutates host namespaces | Keep agents strictly scoped away from prod clusters |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale `.trivyignore` hides real CVE | High | Medium | Vulnerable portal image | Periodic audit | Re-scan and expire waivers cleanly |
| `chaoscenter/` connected to prod by mistake | Critical | Low | Prod disruption | Cluster policy check | Disconnect agent and restrict `srx-policy` |
| Unpinned ChaosHub experiment changes | Medium | Medium | Flaky resilience test | Git digest diff | Pin immutable experiment version tag |
| High portal resource usage on small lab | Low | Medium | Memory pressure | Node metrics | Use lightweight `k3d` / CLI tests locally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise SRE platforms standardizing chaos testing across multiple Kubernetes teams. |
| **Positioning & Messaging** | Markets cloud-native chaos engineering for SREs and developers backed by ChaosHub (`litmuschaos.io`). |
| **Distribution & Acquisition Channels** | Distributed via `litmuschaos/litmus` (`5,766` stars), ChaosHub (`hub.litmuschaos.io`), and Helm. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); commercial support ecosystem noted in `COMMERCIAL_SUPPORT.md`. |
| **Sales Motion & Adoption Loop** | Ready-made ChaosHub templates accelerate initial staging trials into multi-team `chaoscenter/` rollouts. |
| **Ecosystem, Partnerships & Moats** | CNCF credibility, ChaosHub catalog breadth, and `ADOPTERS.md` references. |
| **Retention, Expansion & Risks** | Team collaboration in `chaoscenter/` retains users; `Chaos Mesh` competes strongly on lightweight CRD simplicity. |

### Sharbh Counter-GTM Playbook

* **Zero portal sprawl:** Avoid bundling browser control planes inside workstation `srxd` installs.
* **Vaulted experiment auth:** Store `chaoscenter/` and kubeconfig secrets strictly inside `srx-vault`.
* **Receipt-backed probes:** Record experiment hashes and SLO verification outcomes in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Litmus Effective Today

* Combines **`Apache-2.0`** CNCF governance (`5,766` stars, `3.33.0`), `chaoscenter/`, ChaosHub catalog, `CHAOS_EXPERIMENT_MATURITY.md`, and CI policy files (`ignore.rego`, `fossa.md`, `NOTICE.md`).

### 2. How Sharbh Outperforms or Uses It

* **Staging-only `Interop`:** Connects out-of-process to teams standardized on ChaosHub without bloating `srxd` (`ADR-0008`).
* **Policy-gated cluster safety:** Prevents agents from reaching production clusters via fail-closed `srx-policy`.
* **Vaulted creds & receipts:** Isolates portal tokens inside `srx-vault` and tracks probe results inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Centralizing multi-cluster fault-injection credentials inside a broad web portal without strict SSO/network isolation.
* Allowing indefinite `.trivyignore`/`.gitleaksignore` suppressions without expiry review.
* Heavy multi-service portal footprints required solely to verify basic resilience logic.

---

## Primary Sources

* [litmuschaos/litmus Repository (Apache-2.0)](https://github.com/litmuschaos/litmus)
* [Litmus Official Site](https://litmuschaos.io)
* [Litmus `3.33.0` Release Notes](https://github.com/litmuschaos/litmus/releases/tag/3.33.0)
* [Litmus `LICENSE` (Apache-2.0)](https://github.com/litmuschaos/litmus/blob/master/LICENSE)

---

## Cross-References

* [Chaos Mesh Dossier](../chaos-mesh/README.md)
* [Containerlab Dossier](../containerlab/README.md)
* [k3d Dossier](../k3d/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
