# Capsule

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [projectcapsule/capsule](https://github.com/projectcapsule/capsule) *(`projectcapsule.dev`; formerly `clastix/capsule`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** multi-tenancy and policy-based framework for Kubernetes (`api/`, `cmd/`, `internal/`, `pkg/`, `charts/`, `e2e/`, `playground/`, `security/`, `hack/`, `go.mod`, `go.sum`, `.ko.yaml`, `.fossa.yml`, `devbox.json`, `devbox.lock`, `Taskfile.yml`, `SELF_ASSESSMENT.md`, `security-insights.yml`, `AGENTS.md`, `GOVERNANCE.md`, `ADOPTERS.md`, `SECURITY.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Capsule** (`projectcapsule/capsule`, alias `clastix/capsule`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `projectcapsule/capsule` | SPDX `Apache-2.0` | release `v0.16.1` | stars `2,240` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Driven through Kubernetes `Tenant` CRDs, Helm (`charts/`), and `kubectl` workflows. |
| **TUI** | None | Headless Kubernetes multi-tenancy operator. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md`, `devbox.json`, and `devbox.lock` developer metadata. |
| **Web** | None | Docs hosted at `projectcapsule.dev`; no bundled UI inside the core repo. |
| **Mobile** | None | Cluster multi-tenancy operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,240` stars, `237` forks, and `17` open issues on `projectcapsule/capsule` (`main` branch).
* **Verified redirect alias:** `clastix/capsule` redirects to `projectcapsule/capsule`.
* **Verified release cadence:** `v0.16.1` (`2026-12-18`), preceded by `v0.16.0` (`2026-12-15`) and `v0.15.2` (`2026-10-26`), pushed `2026-12-26`.
* **Exemplary security posture files:** Root ships `SELF_ASSESSMENT.md`, `security-insights.yml`, `security/`, `.fossa.yml`, `.ko.yaml`, and `GOVERNANCE.md`.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes-native Tenant CRD (`api/`, `internal/`, `pkg/`):** Groups multiple namespaces cleanly under one `Tenant` abstraction with shared quotas, RBAC, and ingress policies without virtualizing etcd.
* **Operator & admission webhooks (`cmd/`):** Intercepts namespace creation and mutations to enforce tenant boundaries continuously.
* **Security self-assessment (`SELF_ASSESSMENT.md`, `security/`, `security-insights.yml`):** Publishes formal OpenSSF/CNCF threat-model and security metadata right inside the repo.
* **License audit automation (`.fossa.yml`):** Tracks transitive dependency licenses continuously in CI.
* **Distroless Go image builds (`.ko.yaml`, `.goreleaser.yml`):** Produces minimal `ko` container images without shell bloat.
* **Reproducible dev environment (`devbox.json`, `devbox.lock`, `Taskfile.yml`):** Pins contributor toolchains deterministically via Devbox.
* **Helm packaging (`charts/`):** Bundles CRDs, RBAC, and webhook TLS settings cleanly for GitOps deploys.
* **Interactive playground & E2E (`playground/`, `e2e/`):** Verifies tenant isolation rules and webhook enforcement end to end.
* **Neutral governance (`GOVERNANCE.md`, `ADOPTERS.md`, `MAINTAINERS.md`, `ROADMAP.md`):** Moved from `clastix/capsule` to neutral `projectcapsule/capsule`.
* **Why Sharbh uses it as Interop:** Sharbh executes local dev loops in pure Rust with zero Kubernetes operators, and interacts with **`Apache-2.0`** `Capsule` strictly out-of-process for namespace-based Kubernetes multi-tenancy (`ADR-0008`).

```mermaid
flowchart LR
    Admin["Platform Admin (srx-policy)"] --> CRD["Tenant CRD + Quotas (v0.16.1, Apache-2.0)"]
    CRD --> Hook["Capsule Operator + Webhooks (cmd/ + pkg/)"]
    Hook --> NS1["Tenant A Namespaces"]
    Hook --> NS2["Tenant B Namespaces"]
    Sharbh["Sharbh / srx-vault"] --> CRD
```

---

## Release Notes and Feature Evolution

* **`v0.16.1` (`2026-12-18`, pushed `2026-12-26`, `2,240` stars, `Apache-2.0`):** Fast patch follow-up after `v0.16.0` (`2026-12-15`) and `v0.15.2` (`2026-10-26`).
* **Ultra-low open backlog (`17` open issues, `237` forks):** Crisp stewardship across security and tenancy features.
* **Neutral org transition:** `clastix/capsule` redirects seamlessly to `projectcapsule/capsule`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `charts/`, `devbox.json`, `devbox.lock`, `Taskfile.yml`, `.ko.yaml`, `.fossa.yml`, and `security-insights.yml`.
* **Security scope:** Restrict `Tenant` CRD edit rights exclusively to cluster admins (`srx-policy`), store kubeconfigs inside `srx-vault`, and pin pre-1.0 `v0.16.x` chart versions cleanly.
* **Keybindings:** None; Kubernetes CRD operator.

---

## Developer Workflow Analysis

1. **Validate `Tenant` specs in Git:** Review quotas, ingress hosts, and allowed StorageClasses before apply.
2. **Test isolation in `playground/`:** Verify admission webhooks block cross-tenant namespace leaks inside staging.
3. **Vault cluster credentials:** Keep admin and tenant kubeconfigs strictly segregated inside `srx-vault`.
4. **Archive version receipts:** Log `v0.16.x` operator digests and tenant policies inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,240` stars, `237` forks, and `17` open issues on `projectcapsule/capsule` (`Apache-2.0`).
* **Admission webhook latency overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, `SELF_ASSESSMENT.md`, `security-insights.yml`, and NVD for current CVEs (no CVEs invented).
* **Shared-cluster soft multi-tenancy:** Tenants still share the Kubernetes API server and cluster-scoped CRDs, offering weaker isolation than dedicated VMs or hosted control planes (`Kamaji`).
* **Webhook availability risk:** Misconfigured `failurePolicy` or operator downtime can block namespace creation cluster-wide.
* **Pre-1.0 cadence (`v0.16.1`):** Active minor releases require staging checks before upgrading production clusters.

---

## Architectural Trade-offs and Limitations

* **Zero-overhead namespace tenancy vs. hard control-plane isolation:** Cheaper and simpler than `Kamaji` or `vcluster`, yet shares cluster-scoped CRDs across tenants.
* **Admission webhooks vs. cluster-wide blast radius:** Enforces policies synchronously at API time at the cost of webhook operational criticality.
* **External `Interop` vs. embedded Rust:** Sharbh avoids pulling Go Kubernetes operators into `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** tenancy (`2,240` stars, `17` issues, `v0.16.1`). | Shared API server yields softer isolation than `Kamaji`/`vcluster`. |
| Top-tier security docs (`SELF_ASSESSMENT.md`, `security-insights.yml`, `.fossa.yml`, `.ko.yaml`). | Webhook outage risks blocking namespace lifecycle. |

| Opportunities | Threats |
| :--- | :--- |
| Strong lightweight companion for enterprise shared clusters. | `vcluster`, `Kamaji`, and `Kyverno` cover overlapping tenancy niches. |
| Neutral `projectcapsule` org builds enterprise procurement trust. | Pre-1.0 upgrades (`v0.16.x`) require disciplined staging validation. |

* **Strategic takeaway:** Highlight `Capsule`'s `SELF_ASSESSMENT.md`, `.fossa.yml`, and `.ko.yaml` hygiene as gold-standard **`Apache-2.0`** **`Interop`** practices for namespace-level multi-tenancy.

---

## Competitive Positioning and TCO

| Dimension | Capsule (`v0.16.1`) | Kamaji (`26.12.4-edge`) | kcp (`v0.34.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`.ko.yaml`) | Go (`.ko.yaml`) | Go (API server) | Pure Rust (`srxd`) |
| Isolation unit | Grouped namespaces | Hosted CP Pods | Logical API workspaces | OS `srx-sandbox` |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; very low cluster overhead relative to running separate control planes per team.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants self-service multi-namespace tenant provisioning with guardrails inside one shared Kubernetes cluster.
* **Developer:** Wants freedom to create namespaces cleanly within assigned tenant quotas and ingress rules.
* **Security operator:** Needs formal `SELF_ASSESSMENT.md` transparency, `.fossa.yml` audits, and strict tenant RBAC isolation.
* **Switching costs and lock-in:** Low — workloads remain ordinary Kubernetes namespaces with `Tenant` metadata removable cleanly if migrating away.

---

## STRIDE Threat Model

| Category | Risk in Capsule (`v0.16.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Tenant token impersonates sibling namespace | Keep tenant kubeconfigs separate inside `srx-vault` |
| **Tampering** | Tenant edits `Tenant` CRD quota limits | Lock `Tenant` CRD writes strictly to admin `srx-policy` |
| **Repudiation** | Unrecorded tenant quota change | Commit `Tenant` YAML in Git verified by `srx-verify` |
| **Information Disclosure** | Shared CRD metadata leaks tenant names | Restrict cluster-scoped list RBAC strictly |
| **Denial of Service** | Webhook downtime blocks namespace creation | Run HA operator replicas + scoped failure policy |
| **Elevation of Privilege** | Tenant binds privileged cluster role | Pair with policy engine + unprivileged defaults |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Webhook outage blocks new namespaces | High | Low | Provisioning halt | Webhook metric | Restore HA Pods and verify TLS secret |
| Shared-CRD conflict between tenants | Medium | Medium | Upgrade collision | Admission log | Isolate conflicting tenants via `Kamaji`/`vcluster` |
| Pre-1.0 minor changes CRD schema | Medium | Medium | Policy mismatch | `e2e/` staging gate | Pin `v0.16.1` and test upgrades first |
| Legacy `clastix/capsule` URL drifts | Low | Low | Broken fetch | Alias check | Update links to `projectcapsule/capsule` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams sharing Kubernetes clusters across internal squads without paying for extra control planes. |
| **Positioning & Messaging** | Markets "Multi-tenancy and policy-based framework for Kubernetes" (`projectcapsule.dev`). |
| **Distribution & Acquisition Channels** | Distributed via `projectcapsule/capsule` (`2,240` stars), `clastix/capsule` redirect, and Helm `charts/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral governance with no proprietary paywall. |
| **Sales Motion & Adoption Loop** | Low-overhead Helm install + `playground/` accelerates internal multi-tenancy rollouts. |
| **Ecosystem, Partnerships & Moats** | Neutral org, `SELF_ASSESSMENT.md`, `security-insights.yml`, `.fossa.yml`, and `17`-issue quality. |
| **Retention, Expansion & Risks** | Policy ergonomics retain shared-cluster teams; hard-isolation buyers upgrade to `Kamaji`/`vcluster`. |

### Sharbh Counter-GTM Playbook

* **Mirror security transparency:** Match Capsule's `SELF_ASSESSMENT.md` and `security-insights.yml` rigor inside Sharbh docs.
* **Vaulted tenant auth:** Segregate per-tenant kubeconfigs strictly inside `srx-vault`.
* **Policy-reviewed `Tenant` specs:** Require Git commits and `srx-policy` checks for quota changes.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Capsule Effective Today

* Offers a crisp **`Apache-2.0`** Kubernetes multi-tenancy operator (`2,240` stars, `17` issues, `v0.16.1`) with `SELF_ASSESSMENT.md`, `security-insights.yml`, `.fossa.yml`, `.ko.yaml`, and `devbox.lock`.

### 2. How Sharbh Outperforms or Uses It

* **Shared-cluster `Interop`:** Keeps `srxd` operator-free while supporting safe namespace-tenant auditing (`ADR-0008`).
* **Strict tenant-token hygiene:** Segregates creds inside `srx-vault` and blocks unreviewed `Tenant` edits via `srx-policy`.
* **Receipt-backed policies:** Tracks `v0.16.x` versions and policy hashes inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Treating namespace soft multi-tenancy as equivalent to hard VM/kernel isolation.
* Allowing unreviewed tenant self-service edits to quota or cluster-scoped CRDs.
* Running unmonitored synchronous webhooks without HA failover.

---

## Primary Sources

* [projectcapsule/capsule Repository (Apache-2.0)](https://github.com/projectcapsule/capsule)
* [Capsule Official Site](https://projectcapsule.dev/)
* [Capsule `v0.16.1` Release Notes](https://github.com/projectcapsule/capsule/releases/tag/v0.16.1)
* [Capsule `LICENSE` (Apache-2.0)](https://github.com/projectcapsule/capsule/blob/main/LICENSE)

---

## Cross-References

* [Kamaji Dossier](../kamaji/README.md)
* [kcp Dossier](../kcp/README.md)
* [vcluster Dossier](../vcluster/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
