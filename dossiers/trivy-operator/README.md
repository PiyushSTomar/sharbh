# Trivy Operator

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [aquasecurity/trivy-operator](https://github.com/aquasecurity/trivy-operator) *(`aquasecurity.github.io/trivy-operator`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.4`) Kubernetes-native security operator wrapping Trivy `0.77.0` (`.github/`, `build/`, `cmd/`, `deploy/`, `docs/`, `hack/`, `misc/`, `pkg/`, `tests/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Trivy Operator** (`aquasecurity/trivy-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aquasecurity/trivy-operator` | SPDX `Apache-2.0` | release `v0.37.0` | stars `2,059` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Operator binary (`cmd/`) driven via Helm chart (`deploy/`) and `kubectl` CRD queries. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes controller. |
| **IDE** | None | No official IDE plugin. |
| **Web** | None | Exposes Prometheus metrics; findings are consumed via external portals or CRDs. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **No `aquasecurity/starboard` redirect:** `aquasecurity/starboard` stays a separate repository on GitHub and does not redirect to `trivy-operator`.
* **Embedded Trivy pin (`v0.37.0`):** PR `#3162` bumps bundled Trivy to `0.77.0` (`trivy-checks v1.12.2`, `trivy-kubernetes v0.9.1`).
* **Base image cadence (`v0.37.0`):** Regularly bumps `ubi9/ubi-minimal` inside `/build/trivy-operator` (`#3136`, `#3157`).
* **Dedicated security CRDs:** Stores scan outputs as cluster objects (`VulnerabilityReport`, `ConfigAuditReport`, `SbomReport`, `ExposedSecretReport`, `RbacAssessmentReport`).

---

## Core Concepts and Technical Mechanisms

* **Event-driven K8s security controller (`cmd/`, `pkg/`):** Watches pods, workloads, and RBAC objects to trigger automated security scan jobs.
* **Trivy `0.77.0` engine (`go.mod`):** Pulls `aquasecurity/trivy` (`v0.77.0`), `trivy-checks` (`v1.12.2`), `trivy-db`, and `trivy-kubernetes` (`v0.9.1`).
* **Structured report CRDs:** Persists `VulnerabilityReport`, `ConfigAuditReport`, `SbomReport`, `ExposedSecretReport`, and `RbacAssessmentReport` directly in Kubernetes etcd.
* **CycloneDX SBOM output (`go.mod`):** Uses `CycloneDX/cyclonedx-go` (`v0.12.0`) for machine-readable software bills of materials.
* **Cloud registry scanning (`aws-sdk-go-v2`):** Bundles AWS SDK v2 (`v1.48.0`) to authenticate against ECR and private registries.
* **Continuous drift detection:** Re-scans workloads automatically when image digests, manifests, or vulnerability DBs update.
* **Go `1.27.4` runtime:** Ships operator builds on `ubi9/ubi-minimal` (`#3136`, `#3157`) with frequent Renovate/Dependabot refreshes.
* **Separate DB licensing note:** Inherits [Trivy](../trivy/README.md) vulnerability database distribution terms separately from the `Apache-2.0` operator code.
* **No admission enforcement:** Reports posture asynchronously; pair with [Kyverno](../kyverno/README.md) (`Apache-2.0`) to block non-compliant workloads at admission.
* **Why Sharbh uses it as Interop:** Sharbh reads exported CRD/SARIF snapshots inside `srx-verify` and `srx-sandbox` (`srx-policy`, `srxd`, `ADR-0008`), avoiding Go operator and Trivy DB bloat inside the ADE.

```mermaid
flowchart LR
    K8s["Pods / Images / RBAC"] --> TO["Trivy Operator v0.37.0 (Apache-2.0)"]
    TO --> CRD["Vulnerability / ConfigAudit / SbomReport CRDs"]
    CRD --> Srx["Sharbh srx-verify Read-Only Review"]
```

---

## Release Notes and Feature Evolution

* **`v0.37.0` (`2026-12-07`, pushed `2026-12-23`, `2,059` stars, `317` forks, `Apache-2.0`):** Bumped Trivy to `0.77.0` (`#3162`) and updated `ubi9/ubi-minimal` base images (`#3136`, `#3157`).
* **Earlier release:** `v0.36.1` (`2026-10-29`) preceded `v0.37.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/aquasecurity/trivy-operator`, `go 1.27.4`, `trivy v0.77.0`, `trivy-checks v1.12.2`, `cyclonedx-go v0.12.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.github/`, `build/`, `cmd/`, `deploy/`, `docs/`, `hack/`, `misc/`, `pkg/`, `tests/`.
* **Configuration surface:** Helm chart (`deploy/`), scan-job RBAC, target namespaces, report TTLs, Trivy server mode vs. standalone mode, and Prometheus metrics.
* **Keybindings:** None (operator and CRD workflow).

---

## Developer Workflow Analysis

1. **Pin `v0.37.0+`:** Stay aligned with Trivy `0.77.0` (`#3162`) and updated `ubi9/ubi-minimal` images.
2. **Watch etcd storage size:** Cap `SbomReport` and `VulnerabilityReport` retention in large clusters to avoid etcd exhaustion.
3. **Pair with admission policy:** Combine read-only report CRDs with [Kyverno](../kyverno/README.md) rules when blocking deploys.
4. **Consume snapshots in Sharbh:** Review exported CRD JSON/SARIF inside `srx-verify` without embedding cluster operators (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,059` stars and `317` forks on `aquasecurity/trivy-operator` (`Apache-2.0`), release `v0.37.0`.
* **Cluster scan CPU/RAM and etcd growth:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `aquasecurity/trivy-operator` as of `2026-12-24`.
* **Broad cluster RBAC risk:** Operator reads cluster workloads, RBAC, and secrets metadata to produce reports.
* **etcd pressure risk:** Large clusters with many images generate oversized `SbomReport` and `VulnerabilityReport` CRDs in etcd.
* **User pain points:** Separate Trivy DB air-gap management, noisy duplicate CVE reports across replicas, and etcd bloat without report tuning.

---

## Architectural Trade-offs and Limitations

* **In-cluster continuous scanning vs. etcd/job weight:** Storing scan results as Kubernetes CRDs integrates cleanly with GitOps and Prometheus, yet burdens etcd and spawns transient scan pods.
* **External cluster operator:** Sharbh runs local Cargo/SBOM checks natively via `cargo xtask` and never embeds Trivy Operator inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` Kubernetes-native wrapper (`2,059` stars, `317` forks) emitting typed `VulnerabilityReport`, `SbomReport`, and `ConfigAuditReport` CRDs. | etcd storage bloat on large fleets and broad cluster-read RBAC footprint. |
| Fast Trivy `0.77.0` sync (`#3162`) and regular `ubi9/ubi-minimal` base refreshes. | Report-only posture (no admission blocking) and separate Trivy DB air-gap updates. |

| Opportunities | Threats |
| :--- | :--- |
| Feeds structured Kubernetes posture directly into Sharbh `srx-verify` dashboards. | [Kubescape](../kubescape/README.md) (`12,076` stars) and [Kyverno](../kyverno/README.md) (`8,469` stars) overlap on compliance/policy. |
| Pairs with [Trivy](../trivy/README.md) CLI for unified CI-to-cluster CVE tracking. | Cloud registry scanners reduce demand for in-cluster scan jobs. |

* **Strategic takeaway:** Treat Trivy Operator strictly as external `Apache-2.0` `Interop` emitting read-only CRD snapshots into `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Trivy Operator (`v0.37.0`) | Kubescape (`v4.0.23`) | Sharbh Review (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` (DB separate) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | In-cluster Trivy CRD reports | Compliance (`NSA`/`MITRE`/`CIS`) | Unified local SARIF/policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Requires mirrored Trivy DB | Requires local rule bundle | Fail-closed local-first default |
| Extensibility | Trivy checks + CRDs + metrics | Custom rules + plugins | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` OSS license cost; cluster CPU for scan jobs and etcd memory for report CRDs drive real cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform security engineer:** Wants continuous cluster CVE, SBOM, and RBAC reports stored natively as Kubernetes CRDs.
* **SRE:** Wants Prometheus metrics tracking unpatched image findings per namespace.
* **Developer:** Wants concise, pre-triaged findings inside PR or review panes without logging into clusters.
* **Switching costs:** Low; report CRDs are read-only outputs decoupled from runtime app traffic.

---

## STRIDE Threat Model

| Category | Risk in Trivy Operator (`v0.37.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged scan-job reports in shared namespaces | Isolate operator namespace via RBAC |
| **Tampering** | Poisoned remote Trivy DB download | Pin offline mirrored DB digests |
| **Repudiation** | Deleted `VulnerabilityReport` CRDs | Export immutable JSON/SARIF snapshots |
| **Information Disclosure** | `ExposedSecretReport` leaks secret locations | Restrict report-CRD read RBAC strictly |
| **Denial of Service** | `SbomReport` CRDs exhaust etcd quota | Cap report sizes and scan concurrency |
| **Elevation of Privilege** | Broad operator SA reads secrets/RBAC | Keep operator external to `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| etcd quota exhaustion from reports | High | Medium | Cluster API instability | etcd size alert | Disable large `SbomReport` CRDs or offload |
| Stale Trivy DB misses new CVEs | Medium | Medium | False-negative security view | DB age metric | Automate mirrored DB refresh |
| `ExposedSecretReport` read by dev pods | High | Low | Secret discovery across NS | RBAC audit | Restrict CRD read permissions |
| Scan jobs spike node CPU | Low | High | Noisy-neighbor throttling | Job quota metrics | Cap `concurrentScanJobsLimit` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform and AppSec teams already using Trivy in CI who want matching in-cluster visibility. |
| **Positioning & Messaging** | Markets a "Kubernetes-native security toolkit" (`v0.37.0`) delivering Trivy reports as CRDs under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `aquasecurity/trivy-operator` (`2,059` stars), Helm charts, and Trivy community docs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream Aqua commercial offerings report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Companion pull: teams adopt Trivy CLI first, then install Trivy Operator for continuous cluster monitoring. |
| **Ecosystem, Partnerships & Moats** | Tight `Trivy` `0.77.0` alignment, CycloneDX SBOM CRDs, and Prometheus metric integration. |
| **Retention, Expansion & Risks** | Competes with Kubescape (`12,076` stars) and commercial CNAPP platforms; etcd bloat limits giant fleets. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Consume exported Trivy Operator CRDs read-only inside `srx-verify`.
* **Zero-lock-in land-and-expand path:** Run fast local Rust/Cargo checks inside `cargo xtask` with zero cluster dependency.
* **Boundary messaging:** Guard `ExposedSecretReport` RBAC, cap etcd report CRDs, and keep Go operators outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Trivy Operator Effective Today

* Turns `Trivy` `0.77.0` into continuous `Apache-2.0` Kubernetes security CRDs (`2,059` stars, `v0.37.0`) with Prometheus metrics.

### 2. How Sharbh Outperforms or Uses It

* **Read-only report ingestion:** `srx-verify` consumes exported report CRDs and SARIF without embedding Go operators (`srx-policy`, `srxd`, `ADR-0008`).
* **Local-first supply-chain checks:** Runs native Cargo/license/audit gates inside `cargo xtask` before container build time.
* **Zero etcd risk:** Keeps local Sharbh state compact inside SQLite rather than bloating cluster etcd.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Persisting unbounded SBOM payloads inside control-plane etcd.
* Mixing `ExposedSecretReport` metadata into broadly readable namespace objects.
* Coupling local developer scans to in-cluster container jobs.

---

## Primary Sources

* [aquasecurity/trivy-operator Repository (Apache-2.0)](https://github.com/aquasecurity/trivy-operator)
* [Trivy Operator Official Documentation](https://aquasecurity.github.io/trivy-operator/latest)
* [Trivy Operator `v0.37.0` Release Notes](https://github.com/aquasecurity/trivy-operator/releases/tag/v0.37.0)

---

## Cross-References

* [Trivy Dossier](../trivy/README.md)
* [Kubescape Dossier](../kubescape/README.md)
* [Kyverno Dossier](../kyverno/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
