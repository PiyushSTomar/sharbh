# Chaos Mesh

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [chaos-mesh/chaos-mesh](https://github.com/chaos-mesh/chaos-mesh) *(`chaos-mesh.org`; formerly `pingcap/chaos-mesh`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF Kubernetes chaos engineering platform (`api/`, `cmd/`, `controllers/`, `pkg/`, `workflow/`, `ui/`, `helm/`, `manifests/`, `config/`, `e2e-test/`, `test/`, `examples/`, `env-images.yaml`, `go.mod`, `go.sum`, `security-insights.yml`, `AGENTS.md`, `CLAUDE.md`, `GOVERNANCE.md`, `ADOPTERS.md`, `SECURITY.md`, `ROADMAP.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chaos Mesh** (`chaos-mesh/chaos-mesh`, alias `pingcap/chaos-mesh`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `chaos-mesh/chaos-mesh` | SPDX `Apache-2.0` | release `v2.8.10` | stars `8,028` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cmd/` binaries and Helm/kubectl CRD manifests drive automated fault-injection runs. |
| **TUI** | None | Managed via CRDs, CLI, and web dashboard rather than a TUI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Partial | Ships `AGENTS.md` and `CLAUDE.md` contributor guidance. |
| **Web** | Full | Dedicated Chaos Dashboard frontend inside `ui/` for scheduling and inspecting experiments. |
| **Mobile** | None | Cluster operator UI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `8,028` stars, `1,072` forks, and `317` open issues on `chaos-mesh/chaos-mesh` (`master` branch).
* **Verified redirect alias:** `pingcap/chaos-mesh` redirects to `chaos-mesh/chaos-mesh`.
* **Verified release cadence:** `v2.8.10` (`2026-12-15`, Helm chart tag `chart-2.8.10`), preceded by `v2.8.9` (`2026-11-28`) and `v2.7.4` (`2026-11-17`).
* **CNCF governance & security:** Ships `GOVERNANCE.md`, `ADOPTERS.md`, `ROADMAP.md`, `SECURITY.md`, and `security-insights.yml`.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes CRD API (`api/`, `config/`, `manifests/`):** Models pod, network, disk, DNS, time, and JVM faults declaratively as Kubernetes Custom Resources.
* **Reconciliation controllers (`controllers/`, `pkg/`):** Orchestrates fault scheduling, steady-state enforcement, and automatic cleanup inside target namespaces.
* **Chaos workflow engine (`workflow/`):** Chains multi-step sequential and parallel fault experiments into reproducible resilience tests.
* **Dashboard UI (`ui/`):** Exposes experiment creation, live status graphs, and audit history over RBAC-scoped APIs.
* **Packaging & charts (`helm/`, `env-images.yaml`, `build/`):** Publishes synchronized Helm releases (`chart-2.8.10`) and helper image manifests.
* **End-to-end verification (`e2e-test/`, `test/`, `examples/`):** Validates fault injection and recovery semantics across live Kubernetes clusters.
* **Code quality gates (`revive.toml`, `.prettierrc`, `codecov.yml`):** Enforces Go linting, formatting, and test coverage across `1,072` forks.
* **Security transparency (`security-insights.yml`, `SECURITY.md`):** Publishes machine-readable OpenSSF security posture metadata.
* **Open CNCF governance (`GOVERNANCE.md`, `ADOPTERS.md`, `MAINTAINERS.md`, `ROADMAP.md`):** Prevents single-vendor lock-in and guides multi-org stewardship.
* **Agent contributor docs (`AGENTS.md`, `CLAUDE.md`):** Documents repo conventions cleanly for AI-assisted maintenance.
* **Why Sharbh uses it as Interop:** Sharbh executes local ADE tasks cleanly without fault-injection daemons, and invokes **`Apache-2.0`** `Chaos Mesh` strictly inside staging/CI Kubernetes clusters (`k3d`, `containerlab` peers) under `srx-policy` guardrails (`ADR-0008`).

```mermaid
flowchart LR
    SRE["SRE / CI (srx-policy)"] --> CRD["Chaos CRDs + workflow/ (v2.8.10, Apache-2.0)"]
    UI["Chaos Dashboard (ui/)"] --> API["Kubernetes API + RBAC"]
    CRD --> API
    API --> Ctrl["Chaos Controllers (controllers/ + pkg/)"]
    Ctrl --> Target["Isolated Staging / CI Cluster Pods"]
```

---

## Release Notes and Feature Evolution

* **`v2.8.10` (`2026-12-15`, pushed `2026-12-25`, `8,028` stars, `Apache-2.0`):** Active maintenance across both `v2.8.x` and `v2.7.x` (`v2.7.4` `2026-11-17`).
* **Synchronized Helm tags (`chart-2.8.10`, `chart-2.8.9`):** Keeps operator images and chart versions aligned cleanly for GitOps deploys.
* **Active AI-contributor hygiene:** Maintains `AGENTS.md`, `CLAUDE.md`, and `security-insights.yml` directly inside `master`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `helm/`, `manifests/`, `config/`, `env-images.yaml`, `security-insights.yml`, and `go.mod`.
* **Security scope:** Restrict Chaos Dashboard and CRD RBAC strictly to non-production test namespaces; never store cluster-admin kubeconfigs outside `srx-vault`, and gate experiment runs through `srx-policy`.
* **Keybindings:** None; Kubernetes CRD operator and browser dashboard.

---

## Developer Workflow Analysis

1. **Provision isolated test cluster:** Use `k3d` or a dedicated staging cluster separate from production.
2. **Author declarative fault CRDs:** Define pod/network/I/O faults inside `workflow/` YAML committed to Git.
3. **Execute gated experiment:** Run `Chaos Mesh` strictly inside allowlisted namespaces verified by `srx-policy`.
4. **Verify rollback & record receipts:** Confirm automatic fault cleanup and store pass/fail receipts inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,028` stars, `1,072` forks, and `317` open issues on `chaos-mesh/chaos-mesh` (`Apache-2.0`).
* **Fault-injection latency and daemon overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller reconciliation RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, `security-insights.yml`, and NVD for current CVEs (no CVEs invented).
* **High-privilege chaos daemon:** Fault injection (network tc, DNS, time skew, kernel kills) requires privileged node daemons (`chaos-daemon`); a compromised dashboard token can trigger severe outages.
* **Blast-radius misconfiguration:** Overbroad namespace selectors can accidentally impact shared staging or production services.
* **Operational backlog:** `317` open issues reflect broad multi-fault Kubernetes kernel and CNI compatibility demands.

---

## Architectural Trade-offs and Limitations

* **Deep kernel/pod fault coverage vs. privileged daemon risk:** Offers broader native fault types than user-space proxies at the cost of running privileged daemons on target nodes.
* **Built-in `ui/` dashboard vs. RBAC hardening:** Simplifies SRE workflows while adding a sensitive browser-facing attack surface requiring tight auth.
* **Kubernetes-only operator vs. pure-Rust ADE:** Sharbh keeps `srxd` unprivileged and treats `Chaos Mesh` strictly as CI/staging **`Interop`**.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** CNCF platform (`8,028` stars, `v2.8.10`, `chart-2.8.10`). | Requires privileged node daemons to inject faults. |
| Rich `workflow/`, `ui/`, `security-insights.yml`, and dual `v2.7`/`v2.8` support. | Dashboard misconfiguration can cause severe blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| Automated agent-driven resilience verification inside staging clusters. | Competing CNCF peer `Litmus` holds strong ChaosHub mindshare. |
| Strong OpenSSF posture (`security-insights.yml`) builds enterprise trust. | CNI and kernel changes create recurring compatibility bugs (`317` issues). |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Chaos Mesh` scoped strictly to isolated staging/CI resilience checks gated by `srx-policy` and never installed on workstations or unfiltered production namespaces.

---

## Competitive Positioning and TCO

| Dimension | Chaos Mesh (`v2.8.10`) | Litmus (`3.33.0`) | Containerlab (`v0.83.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`BSD-3-Clause`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s operator + UI) | Go (ChaosCenter + hub) | Go (network labs) | Pure Rust (`srx-verify`) |
| Fault surface | Pod/Net/IO/DNS/Time/JVM | K8s + cloud ChaosHub | L2/L3 `netem` labs | Unit/fault test harnesses |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license cost; teams fund isolated staging cluster capacity and RBAC governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / platform operator:** Wants repeatable declarative fault injection to prove SLO resilience before incidents occur.
* **Backend engineer:** Wants fast staging `workflow/` tests proving retry and circuit-breaker behavior.
* **Security engineer:** Needs strict RBAC isolation, tokenless read-only dashboards, and guaranteed namespace scoping.
* **Switching costs and lock-in:** Low-to-medium — **`Apache-2.0`** licensing keeps code open, while custom CRD workflows require translation if switching to `Litmus`.

---

## STRIDE Threat Model

| Category | Risk in Chaos Mesh (`v2.8.10`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen Chaos Dashboard token | Keep dashboard disabled/VPN-gated; store tokens in `srx-vault` |
| **Tampering** | Broad CRD selector mutates prod pods | Enforce namespace allowlist inside `srx-policy` |
| **Repudiation** | Unlogged manual fault injection | Commit all CRDs in Git and record receipts in `srx-verify` |
| **Information Disclosure** | Dashboard leaks pod topology metadata | Restrict RBAC read scopes and disable anonymous access |
| **Denial of Service** | Stuck network fault leaves cluster degraded | Require short TTLs and automatic recovery checks |
| **Elevation of Privilege** | Privileged `chaos-daemon` abused by agent | Forbid agents from mutating cluster-admin CRDs directly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Overbroad selector hits shared namespace | Critical | Low | Service outage | Admission check | Delete CRD immediately and verify pod health |
| Dashboard exposed without auth | Critical | Low | Arbitrary cluster chaos | Port/RBAC audit | Bind internal VPN and enable strict RBAC |
| CNI upgrade breaks network fault | Medium | Medium | Experiment fails | `e2e-test/` check | Upgrade to matching `v2.8.x` chart |
| Uncleaned fault persists after crash | High | Low | Degraded staging cluster | Post-run health probe | Restart affected pod and inspect controller logs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native SRE teams, database operators (TiDB/PingCAP heritage), and Kubernetes platform groups. |
| **Positioning & Messaging** | Markets "A Chaos Engineering Platform for Kubernetes" (`chaos-mesh.org`). |
| **Distribution & Acquisition Channels** | Distributed via `chaos-mesh/chaos-mesh` (`8,028` stars), `pingcap/chaos-mesh` redirect, and Helm (`chart-2.8.10`). |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Low-friction Helm install + visual `ui/` dashboard encourage quick staging adoption. |
| **Ecosystem, Partnerships & Moats** | CNCF governance, broad CRD fault library, and `security-insights.yml` hygiene. |
| **Retention, Expansion & Risks** | Deep `workflow/` suites retain SRE teams; `Litmus` splits open-source mindshare. |

### Sharbh Counter-GTM Playbook

* **Policy-gated CI chaos:** Require namespace-scoped, Git-committed CRDs approved via `srx-policy` before running `Chaos Mesh`.
* **Vaulted kubeconfigs:** Isolate staging cluster credentials strictly inside `srx-vault`.
* **Receipt-backed resilience:** Archive experiment definitions and steady-state verification outcomes in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Chaos Mesh Effective Today

* Offers a mature **`Apache-2.0`** CNCF chaos operator (`8,028` stars, `1,072` forks, `v2.8.10`, `chart-2.8.10`) with declarative CRDs, `workflow/` chaining, `ui/`, and `security-insights.yml`.

### 2. How Sharbh Outperforms or Uses It

* **Staging-only `Interop`:** Drives `Chaos Mesh` strictly inside isolated staging/CI Kubernetes clusters under `srx-policy` (`ADR-0008`).
* **Zero workstation daemon bloat:** Keeps `srxd` pure Rust and unprivileged on developer laptops.
* **Vaulted RBAC & receipts:** Stores cluster credentials inside `srx-vault` and logs verified rollback receipts inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running privileged fault-injection daemons without strict namespace allowlists.
* Exposing browser-facing chaos dashboards with weak RBAC or anonymous access.
* Triggering untracked ad-hoc experiments disconnected from Git-reviewed manifests.

---

## Primary Sources

* [chaos-mesh/chaos-mesh Repository (Apache-2.0)](https://github.com/chaos-mesh/chaos-mesh)
* [Chaos Mesh Official Site](https://chaos-mesh.org)
* [Chaos Mesh `v2.8.10` Release Notes](https://github.com/chaos-mesh/chaos-mesh/releases/tag/v2.8.10)
* [Chaos Mesh `LICENSE` (Apache-2.0)](https://github.com/chaos-mesh/chaos-mesh/blob/master/LICENSE)

---

## Cross-References

* [Litmus Dossier](../litmus/README.md)
* [Containerlab Dossier](../containerlab/README.md)
* [k3d Dossier](../k3d/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
