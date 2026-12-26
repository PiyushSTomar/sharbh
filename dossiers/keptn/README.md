# Keptn (Lifecycle Toolkit)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [keptn/lifecycle-toolkit](https://github.com/keptn/lifecycle-toolkit) *(`keptn.sh`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF cloud-native application lifecycle toolkit (`lifecycle-operator/`, `metrics-operator/`, `keptn-cert-manager/`, `runtimes/`, `chart/`, `dashboards/`, `examples/`, `docs/`, `test/`, `SECURITY-INSIGHTS.yml`, `.chainsaw.yaml`, `.trivyignore`, `release-please-config.json`, `renovate.json`, `mkdocs.yml`, `CHANGELOG.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Keptn** (`keptn/lifecycle-toolkit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `keptn/lifecycle-toolkit` | SPDX `Apache-2.0` | release `keptn-v2.5.0` | stars `428` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Driven via Kubernetes CRDs, Helm (`chart/`), and Chainsaw test manifests (`.chainsaw.yaml`). |
| **TUI** | None | Headless Kubernetes operators only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor extension inside the repository. |
| **Web** | Partial | Ships `dashboards/` observability configs and docs hosted at `keptn.sh`. |
| **Mobile** | None | Cluster operator suite only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `428` stars, `131` forks, and `28` open issues on `keptn/lifecycle-toolkit` (`main` branch).
* **Release gap note:** Latest tagged release is `keptn-v2.5.0` (`2025-03-19`), alongside `metrics-operator-v2.1.0` (`2025-03-19`) and `keptn-v2.4.0` (`2024-11-11`), while repo maintenance pushes continue through `2026-12-25`.
* **Operator split:** Houses `lifecycle-operator/`, `metrics-operator/`, and `keptn-cert-manager/` in one monorepo.
* **Security & release files:** Root tracks `SECURITY-INSIGHTS.yml`, `.trivyignore`, `.chainsaw.yaml`, `release-please-config.json`, and `renovate.json`.

---

## Core Concepts and Technical Mechanisms

* **Pre/post-deployment lifecycle hooks (`lifecycle-operator/`):** Gates Kubernetes workload rollouts with declarative pre- and post-deployment checks and evaluations.
* **Unified metrics adapter (`metrics-operator/`):** Queries external observability providers to feed SLO evaluations back into deployment gates.
* **Internal certificate controller (`keptn-cert-manager/`):** Rotates admission webhook TLS certificates cleanly without mandatory external cert-manager dependencies.
* **Task execution runtimes (`runtimes/`):** Abstracts containerized pre/post-deploy evaluation tasks cleanly across supported languages.
* **Helm packaging (`chart/`):** Consolidates operator CRDs, RBAC, and webhook configurations into versioned deployment charts.
* **Observability dashboards (`dashboards/`):** Exports DORA-style deployment telemetry and lifecycle metrics visually.
* **Declarative E2E testing (`.chainsaw.yaml`, `.chainsaw-local.yaml`, `test/`):** Verifies operator reconciliation behavior continuously with Chainsaw.
* **OpenSSF transparency (`SECURITY-INSIGHTS.yml`, `.trivyignore`):** Tracks vulnerability metadata and documented scanner exceptions.
* **Automated maintenance (`release-please-config.json`, `renovate.json`, `.golangci.yml`):** Keeps dependencies updated continuously even between tagged releases.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer builds free of Kubernetes operators, and interacts with **`Apache-2.0`** `Keptn` strictly out-of-process for cluster-side deployment gates and SLO checks (`ADR-0008`).

```mermaid
flowchart LR
    Deploy["K8s Workload Deploy"] --> Hook["lifecycle-operator (keptn-v2.5.0, Apache-2.0)"]
    Hook --> Met["metrics-operator (SLO Checks)"]
    Hook --> Task["runtimes/ (Pre/Post Tasks)"]
    Hook --> Cert["keptn-cert-manager (Webhook TLS)"]
    Sharbh["Sharbh / srx-verify (Read-Only Interop)"] --> Hook
```

---

## Release Notes and Feature Evolution

* **`keptn-v2.5.0` (`2025-03-19`, pushed `2026-12-25`, `428` stars, `Apache-2.0`):** Latest formal tag shipped beside `metrics-operator-v2.1.0` (`2025-03-19`).
* **Post-tag maintenance gap:** Over 21 months elapsed without a new formal release tag despite active dependency/CI commits through `2026-12-25`.
* **Lean backlog (`28` open issues, `131` forks):** Small focused operator monorepo under CNCF stewardship.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `chart/`, `.chainsaw.yaml`, `SECURITY-INSIGHTS.yml`, `.trivyignore`, `release-please-config.json`, and `renovate.json`.
* **Security scope:** Store external metrics-provider API tokens strictly inside `srx-vault`, restrict `runtimes/` task RBAC, and audit `.trivyignore` waivers periodically.
* **Keybindings:** None; Kubernetes CRD operators.

---

## Developer Workflow Analysis

1. **Pin verified release tag:** Deploy `keptn-v2.5.0` / `metrics-operator-v2.1.0` with immutable container digests.
2. **Vault metrics credentials:** Keep observability provider tokens inside `srx-vault` rather than plain Secret YAML in Git.
3. **Test gates via Chainsaw:** Validate pre/post-deploy evaluation CRDs locally or in CI with `.chainsaw.yaml`.
4. **Archive lifecycle receipts:** Record gate outcomes and chart digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `428` stars, `131` forks, and `28` open issues on `keptn/lifecycle-toolkit` (`Apache-2.0`).
* **Admission webhook scheduling overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY-INSIGHTS.yml`, and NVD for current CVEs (no CVEs invented).
* **Stale release tag cadence:** No tagged release since `2025-03-19` risks accumulating unpatched transitive Go CVEs unless images are rebuilt cleanly from maintained commits.
* **Webhook outage risk:** Mutating/validating admission webhooks can block pod scheduling across annotated namespaces if `lifecycle-operator/` stalls.
* **Waiver review burden:** `.trivyignore` entries require regular audits so suppressed issues do not stay stale indefinitely.

---

## Architectural Trade-offs and Limitations

* **Admission-webhook lifecycle hooks vs. CI/CD gates:** Decouples deployment checks from specific CI tools, yet introduces cluster scheduling dependencies and debugging indirection.
* **Small focused toolkit vs. lower velocity:** Only `428` stars and zero formal releases since March 2025 limit momentum relative to `Argo Rollouts`.
* **External `Interop` vs. embedded Rust:** Sharbh avoids pulling Go Kubernetes operators into `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** CNCF toolkit (`28` open issues, `SECURITY-INSIGHTS.yml`). | Zero tagged releases since `2025-03-19` (`keptn-v2.5.0`). |
| Modular `lifecycle-operator/`, `metrics-operator/`, `keptn-cert-manager/`. | Small community (`428` stars) and admission-webhook blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| Fits teams adding OTel/SLO gates to existing GitOps tools. | `Argo Rollouts` and CI-native gates hold larger ecosystems. |
| Active `renovate.json` keeps main-branch deps maintained. | Stale release cadence deters conservative enterprise buyers. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Keptn` available as a scoped **`Interop`** option for teams running existing lifecycle CRDs while auditing `.trivyignore` and image rebuild freshness closely.

---

## Competitive Positioning and TCO

| Dimension | Keptn (`keptn-v2.5.0`) | Argo Rollouts (`argo-rollouts`) | Kluctl (`v2.28.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s operators) | Go (progressive delivery) | Go (CLI/controller) | Pure Rust (`srx-verify`) |
| Primary focus | Lifecycle/SLO gates | Canary/blue-green | Helm/Kustomize glue | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund cluster operator compute and periodic image rebuild checks.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized pre/post-deployment checks and SLO evaluations independent of CI vendor.
* **SRE / operator:** Wants automated DORA telemetry (`dashboards/`) and webhook TLS rotation (`keptn-cert-manager/`).
* **Developer:** Wants clear failed-gate diagnostics before broken rollouts complete.
* **Switching costs and lock-in:** Low — workloads stay plain Kubernetes manifests with annotations removed cleanly if migrating away.

---

## STRIDE Threat Model

| Category | Risk in Keptn (`keptn-v2.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Spoofed metrics provider endpoint | Validate TLS endpoints and vault tokens in `srx-vault` |
| **Tampering** | Mutated pre-deploy task image | Pin task image SHA-256 digests in `srx-verify` |
| **Repudiation** | Unrecorded lifecycle gate override | Track overrides inside Git and `srx-verify` |
| **Information Disclosure** | Metrics API token leaked in Secret YAML | Store tokens exclusively inside `srx-vault` |
| **Denial of Service** | Webhook outage stalls pod scheduling | Scope webhook strictly to opted-in namespaces |
| **Elevation of Privilege** | Pre-deploy task runs with wide RBAC | Enforce least-privilege ServiceAccounts via `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Webhook stalls annotated namespace | High | Low | Deploy blocked | Pod event timeout | Set failure policy and check operator logs |
| Unpatched transitive CVE in 2025 tag | High | Medium | Operator exposure | Trivy / `osv-scanner` | Rebuild from latest maintained commit or swap |
| Metrics provider unreachable | Medium | Medium | Gate hangs/fails | Metric probe error | Verify endpoint and timeout policy |
| `.trivyignore` hides stale finding | Medium | Medium | Blind spot | Periodic audit | Re-validate and remove expired waivers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CNCF platform teams adding OTel and SLO-based deployment gates atop existing GitOps tools. |
| **Positioning & Messaging** | Markets "Toolkit for cloud-native application lifecycle management" (`keptn.sh`). |
| **Distribution & Acquisition Channels** | Distributed via `keptn/lifecycle-toolkit` (`428` stars) and Helm `chart/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Lightweight annotation opt-in lets teams trial SLO gates without replacing Argo/Flux. |
| **Ecosystem, Partnerships & Moats** | CNCF lineage, `SECURITY-INSIGHTS.yml`, and built-in `keptn-cert-manager/`. |
| **Retention, Expansion & Risks** | Low migration friction works both ways; stalled formal releases weaken new adoption. |

### Sharbh Counter-GTM Playbook

* **Zero cluster webhook dependency:** Run local verification gates directly inside pure-Rust `srx-verify`.
* **Vaulted telemetry creds:** Store metrics tokens strictly inside `srx-vault`.
* **Freshness checks:** Flag stale `2025-03-19` tags explicitly inside `srx-verify` audits.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Keptn Effective Today

* Offers a modular **`Apache-2.0`** CNCF operator suite (`428` stars, `28` issues) separating `lifecycle-operator/`, `metrics-operator/`, `keptn-cert-manager/`, and `runtimes/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps `srxd` operator-free while reading lifecycle gate status safely (`ADR-0008`).
* **Vaulted creds & digest checks:** Keeps observability secrets in `srx-vault` and pins image digests inside `srx-verify`.
* **Explicit staleness disclosure:** Flags the `2025-03-19` release tag gap during security reviews.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on un-rebuilt `2025-03-19` release tags without freshness checks.
* Blocking cluster scheduling via overly broad admission webhooks.
* Carrying indefinite `.trivyignore` waivers without scheduled expiry review.

---

## Primary Sources

* [keptn/lifecycle-toolkit Repository (Apache-2.0)](https://github.com/keptn/lifecycle-toolkit)
* [Keptn Official Site](https://keptn.sh)
* [Keptn `keptn-v2.5.0` Release Notes](https://github.com/keptn/lifecycle-toolkit/releases/tag/keptn-v2.5.0)
* [Keptn `LICENSE` (Apache-2.0)](https://github.com/keptn/lifecycle-toolkit/blob/main/LICENSE)

---

## Cross-References

* [Kluctl Dossier](../kluctl/README.md)
* [Timoni Dossier](../timoni/README.md)
* [Argo Rollouts Dossier](../argo-rollouts/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
