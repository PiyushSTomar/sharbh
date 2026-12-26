# KubeVela

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubevela/kubevela](https://github.com/kubevela/kubevela) *(`kubevela.io`; formerly `oam-dev/kubevela`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF modern application delivery platform (`apis/`, `cmd/`, `pkg/`, `references/`, `vela-templates/`, `charts/`, `config/`, `design/`, `docs/`, `e2e/`, `test/`, `version/`, `go.mod`, `go.sum`, `.clomonitor.yml`, `.krew.yaml`, `security-insights.yml`, `Dockerfile`, `Dockerfile.cli`, `GOVERNANCE.md`, `SECURITY.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KubeVela** (`kubevela/kubevela`, alias `oam-dev/kubevela`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubevela/kubevela` | SPDX `Apache-2.0` | release `v1.12.0` | stars `7,950` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `vela` Go CLI (`cmd/`, `Dockerfile.cli`, `.krew.yaml`) delivers OAM applications and addons. |
| **TUI** | None | Standard CLI output and watch commands. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | No bundled editor extension inside the core repository. |
| **Web** | Partial | Portal docs at `kubevela.io`; VelaUX dashboard lives outside the core controller repo. |
| **Mobile** | None | Cloud-native delivery platform only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,950` stars, `1,111` forks, and `191` open issues on `kubevela/kubevela` (`master` branch).
* **Verified redirect alias:** `oam-dev/kubevela` redirects to `kubevela/kubevela`.
* **Verified release cadence:** `v1.12.0` (`2026-12-14`), preceded by `v1.12.0-alpha.4` (`2026-12-04`) and `v1.12.0-alpha.3` (`2026-11-26`), pushed `2026-12-26`.
* **OpenSSF & CNCF hygiene:** Ships `.clomonitor.yml`, `security-insights.yml`, `GOVERNANCE.md`, `SECURITY.md`, and `ISSUE_TRIAGE.md`.

---

## Core Concepts and Technical Mechanisms

* **OAM Application CRDs (`apis/`, `config/`):** Models multi-component cloud applications, traits, and policies cleanly using Open Application Model abstractions.
* **Core controller & CLI (`cmd/`, `pkg/`, `references/`):** Reconciles application definitions continuously while packaging the `vela` CLI binary (`Dockerfile.cli`, `.krew.yaml`).
* **Reusable delivery blueprints (`vela-templates/`):** Standardizes trait, component, and workflow step templates across engineering teams.
* **Packaging & Helm charts (`charts/`, `Dockerfile`, `version/`):** Ships versioned control-plane charts synchronized with `v1.12.0`.
* **Design specs & documentation (`design/`, `docs/`, `CHANGELOG/`):** Records architectural decisions and release evolution transparently.
* **End-to-end & unit suites (`e2e/`, `test/`, `hack/`):** Validates application rollouts, traits, and CLI flows inside Kubernetes clusters.
* **Static analysis & coverage (`.golangci.yml`, `staticcheck.conf`, `codecov.yml`, `.goreleaser.yaml`):** Enforces Go code quality and automated multi-arch releases.
* **CNCF compliance checks (`.clomonitor.yml`, `security-insights.yml`):** Publishes automated scorecard and security metadata continuously.
* **Community governance (`GOVERNANCE.md`, `COMMUNITY.md`, `OWNERS_ALIASES`, `ISSUE_TRIAGE.md`):** Documents open maintainer rotation and triage workflows.
* **Why Sharbh uses it as Interop:** Sharbh focuses on fast pure-Rust local authoring and verification (`srxd`, `srx-verify`), and treats **`Apache-2.0`** `KubeVela` strictly as an optional external **`Interop`** delivery target for OAM-based Kubernetes fleets (`ADR-0008`).

```mermaid
flowchart LR
    Dev["Developer / Platform Eng"] --> Spec["OAM Application + vela-templates/ (v1.12.0, Apache-2.0)"]
    Spec --> CLI["vela CLI (cmd/ + .krew.yaml)"]
    CLI --> Ctrl["KubeVela Controller (apis/ + pkg/)"]
    Ctrl --> K8s["Target Kubernetes Clusters + Helm"]
    Sharbh["Sharbh / srx-verify (Read-Only Interop)"] --> Spec
```

---

## Release Notes and Feature Evolution

* **`v1.12.0` (`2026-12-14`, pushed `2026-12-26`, `7,950` stars, `Apache-2.0`):** Active minor release following rapid alpha testing (`v1.12.0-alpha.4` `2026-12-04`, `v1.12.0-alpha.3` `2026-11-26`).
* **Strong open community:** `1,111` forks and `191` open issues backed by `.clomonitor.yml` and `security-insights.yml`.
* **Consistent pre-release discipline:** Multiple alpha milestones precede each minor release to curb regressions.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `charts/`, `vela-templates/`, `config/`, `apis/`, `.krew.yaml`, `.clomonitor.yml`, and `security-insights.yml`.
* **Security scope:** Restrict `KubeVela` controller RBAC narrowly rather than granting wildcard cluster-admin permissions blindly; store deployment kubeconfigs in `srx-vault` and gate rollouts in `srx-policy`.
* **Keybindings:** None; declarative Kubernetes delivery engine and `vela` CLI.

---

## Developer Workflow Analysis

1. **Validate OAM specs locally:** Lint Application YAML and `vela-templates/` before committing to Git.
2. **Preview & diff rollouts:** Run `vela` dry-run checks using scoped creds from `srx-vault`.
3. **Deliver via GitOps:** Let the `KubeVela` controller reconcile committed manifests inside target clusters.
4. **Archive delivery receipts:** Record release version `v1.12.0` and image digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,950` stars, `1,111` forks, and `191` open issues on `kubevela/kubevela` (`Apache-2.0`).
* **Controller reconciliation latency and RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **CUE/template rendering throughput:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, `security-insights.yml`, and NVD for current CVEs (no CVEs invented).
* **Broad controller RBAC:** General-purpose application delivery engines often accumulate wide cluster permissions so arbitrary `vela-templates/` can create resources — elevating blast radius if a template is poisoned.
* **Abstraction complexity:** OAM layers (`components`, `traits`, `policies`, `workflows`) add learning overhead relative to plain Helm or Kustomize for small teams.
* **External addon trust:** Pulling community addons without digest pinning exposes delivery pipelines to supply-chain drift.

---

## Architectural Trade-offs and Limitations

* **Portable OAM abstraction vs. raw Kubernetes simplicity:** Simplifies developer self-service across big fleets while adding an extra CRD layer to debug during outages.
* **Extensible `vela-templates/` vs. RBAC blast radius:** High flexibility requires strict template code review and scoped service accounts.
* **Out-of-process `Interop` vs. embedded Rust:** Sharbh avoids pulling Go/Kubernetes delivery controllers into `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** CNCF platform (`7,950` stars, `191` issues, `v1.12.0`). | OAM adds debugging abstraction over plain Helm/Kustomize. |
| Strong hygiene (`.clomonitor.yml`, `security-insights.yml`, `.krew.yaml`). | Wide controller RBAC widens blast radius of malicious templates. |

| Opportunities | Threats |
| :--- | :--- |
| Fits platform teams exposing simple app specs to developers. | `Argo Rollouts`, `Backstage`, and pure GitOps compete directly. |
| Active `v1.12.0` cadence and `oam-dev/kubevela` redirect continuity. | Smaller teams skip OAM entirely for lighter CI templates. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `KubeVela` as a clean external **`Interop`** delivery target for OAM teams, validating specs in Git and gating credentials inside `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | KubeVela (`v1.12.0`) | Backstage (`v1.58.0`) | Argo Rollouts (`argo-rollouts`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (OAM controller) | TypeScript (IDP portal) | Go (progressive delivery) | Pure Rust (`srx-verify`) |
| Primary focus | App delivery abstraction | Software catalog + templates | Canary/blue-green rollouts | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund Kubernetes control-plane resources and OAM template maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants reusable `vela-templates/` that standardize multi-environment Kubernetes delivery for product teams.
* **Application developer:** Wants one concise OAM manifest instead of juggling raw Deployments, Services, and Ingress YAML.
* **Security operator:** Needs reviewed templates, pinned addons, and strictly scoped controller RBAC.
* **Switching costs and lock-in:** Medium — OAM Application specs require conversion back to raw Helm/Kustomize when exiting `KubeVela`.

---

## STRIDE Threat Model

| Category | Risk in KubeVela (`v1.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue addon registry serves spoofed template | Pin verified digests and check inside `srx-verify` |
| **Tampering** | Poisoned `vela-templates/` injects sidecar | Require Git code review and `srx-policy` gates |
| **Repudiation** | Unrecorded manual `vela` applies | Drive deploys via Git commits tracked by `srx-verify` |
| **Information Disclosure** | Template leaks namespace secrets | Vault credentials strictly inside `srx-vault` |
| **Denial of Service** | Bad rollout loop thrashes cluster API | Enforce rollout timeouts and alpha-tested versions |
| **Elevation of Privilege** | Broad controller RBAC abused by app spec | Restrict controller RBAC to allowlisted namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Poisoned template exploits wide RBAC | Critical | Low | Cluster takeover | Git review + policy scan | Roll back template and tighten RBAC |
| OAM template render error stalls deploy | Medium | Medium | Failed rollout | CI dry-run | Fix template spec and re-apply |
| Unpinned addon breaks on upgrade | Medium | Medium | Control-plane drift | Release check | Pin exact `v1.12.x` addon version |
| CRD upgrade blocks old Application | Medium | Low | Reconciliation halt | `e2e/` staging gate | Test alpha upgrades before production |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering organizations running multi-cluster Kubernetes app delivery at scale. |
| **Positioning & Messaging** | Markets "The Modern Application Platform" powered by OAM (`kubevela.io`). |
| **Distribution & Acquisition Channels** | Distributed via `kubevela/kubevela` (`7,950` stars), `oam-dev/kubevela` redirect, Helm, and `.krew.yaml`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Platform teams adopt `vela-templates/` once and roll simplified specs out to many product squads. |
| **Ecosystem, Partnerships & Moats** | CNCF governance, `.clomonitor.yml`/`security-insights.yml` rigor, and rich trait ecosystem. |
| **Retention, Expansion & Risks** | Custom OAM templates retain large orgs; abstraction fatigue pushes small teams toward plain Helm. |

### Sharbh Counter-GTM Playbook

* **Zero mandatory delivery plane:** Keep Sharbh local authoring fast without forcing OAM onto small repos.
* **Vaulted & scoped deploys:** Broker `vela` kubeconfigs via `srx-vault` and require reviewed Git commits before rollout.
* **Digest-locked receipts:** Log OAM template versions and target cluster digests inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KubeVela Effective Today

* Offers an active **`Apache-2.0`** CNCF delivery engine (`7,950` stars, `1,111` forks, `191` issues, `v1.12.0`) with OAM CRDs, `vela-templates/`, `.clomonitor.yml`, `security-insights.yml`, and `.krew.yaml`.

### 2. How Sharbh Outperforms or Uses It

* **Optional OAM `Interop`:** Connects cleanly to teams standardized on `KubeVela` without adding Go/OAM complexity to `srxd` (`ADR-0008`).
* **Policy-gated template safety:** Requires reviewed Git manifests and `srx-policy` gates before triggering cluster rollouts.
* **Vaulted creds & receipts:** Keeps kubeconfigs inside `srx-vault` and records delivery digests inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting broad cluster-admin RBAC to generic template reconciliation loops.
* Forcing extra CRD abstraction layers on small local-first repositories.
* Unpinned community addons bypassing immutable supply-chain verification.

---

## Primary Sources

* [kubevela/kubevela Repository (Apache-2.0)](https://github.com/kubevela/kubevela)
* [KubeVela Official Site](https://kubevela.io)
* [KubeVela `v1.12.0` Release Notes](https://github.com/kubevela/kubevela/releases/tag/v1.12.0)
* [KubeVela `LICENSE` (Apache-2.0)](https://github.com/kubevela/kubevela/blob/master/LICENSE)

---

## Cross-References

* [Backstage Dossier](../backstage/README.md)
* [Argo Rollouts Dossier](../argo-rollouts/README.md)
* [OpenEBS Dossier](../openebs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
