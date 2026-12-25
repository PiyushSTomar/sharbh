# Kuma

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [kumahq/kuma](https://github.com/kumahq/kuma) *(`kuma.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** + **Envoy** multi-zone service mesh (`api/`, `app/`, `pkg/`, `deployments/`, `dashboards/`, `docs/`, `test/`, `tools/`, `mk/`, `go.mod`, `go.sum`, `buf.yaml`, `buf.lock`, `SECURITY-INSIGHTS.yml`, `SECURITY.md`, `.kube-linter.yaml`, `.syft.yaml`, `UPGRADE.md`, `AGENTS.md`, `CLAUDE.md`, `active-branches.json`, `versions.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kuma** (`kumahq/kuma`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kumahq/kuma` | SPDX `Apache-2.0` | release `v3.0.1` | stars `4,027` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kuma-cp`, `kuma-dp`, and `kumactl` Go binaries managing zones and policies. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Distributed Kubernetes/VM service mesh control plane. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `.claude/`, and `mise.toml`. |
| **Web** | Full | Ships built-in mesh GUI and Grafana `dashboards/` views. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Browser mesh UI renders on tablets. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,027` stars, `386` forks, and `62` open issues on `kumahq/kuma` (CNCF Sandbox project).
* **Active branch matrix:** Root tracks `active-branches.json`, `versions.yml`, and `UPGRADE.md` across `v3.0.1`, `v2.14.7`, and `v2.13.12`.
* **Supply-chain & lint files:** Ships `SECURITY-INSIGHTS.yml`, `.kube-linter.yaml`, `.syft.yaml`, `.clomonitor.yaml`, and `.golangci.yml`.
* **Note on repo history:** `Kong/kuma` does not resolve on GitHub (404); canonical upstream is `kumahq/kuma`.

---

## Core Concepts and Technical Mechanisms

* **Control plane & data plane (`app/`, `pkg/`, `api/`):** Generates Envoy xDS configs for Kubernetes, container, and VM workloads across multiple zones.
* **Protobuf API contracts (`buf.yaml`, `buf.lock`, `api/`):** Defines versioned mesh policies, traffic permissions, timeouts, and observability CRDs.
* **Kubernetes & VM deployments (`deployments/`):** Packages Helm charts, universal VM manifests, and zone ingress/egress configs.
* **Grafana dashboards (`dashboards/`):** Bundles pre-built Envoy latency, mTLS, and service-graph monitoring panels.
* **CNCF security manifests (`SECURITY-INSIGHTS.yml`, `SECURITY.md`, `.syft.yaml`):** Publishes structured SBOM and security posture metadata.
* **Kubernetes policy linting (`.kube-linter.yaml`):** Catches misconfigured pod security contexts and RBAC manifests during CI.
* **Upgrade & branch hygiene (`UPGRADE.md`, `active-branches.json`, `versions.yml`):** Tracks `v2.x -> v3.x` policy transitions and Envoy version pins.
* **Developer & CI tooling (`mk/`, `tools/`, `mise.toml`, `skaffold.yaml`):** Coordinates local Kind tests, codegen, and release packaging.
* **Verification suites (`test/`, `renovate.json`, `.clomonitor.yaml`):** Runs multi-zone E2E mesh tests and automated dependency updates.
* **Agent guidance (`AGENTS.md`, `CLAUDE.md`, `.claude/`, `GOVERNANCE.md`, `OWNERS.md`):** Documents CNCF governance and AI contributor rules.
* **Why Sharbh uses it as Interop:** Sharbh leaves Envoy service meshes outside `srxd`; it inspects mesh status/policy read-only via `srx-policy`, requires mTLS across zones, isolates `kumactl` admin tokens in `srx-vault`, and checks `.kube-linter.yaml` / `v3.x` compatibility inside `srx-verify` (`ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / srx-policy"] --> API["kuma-cp REST API (Read-Only)"]
    API --> xDS["Envoy xDS Config Push"]
    xDS --> DP["kuma-dp Sidecars (mTLS)"]
    Vault["srx-vault kumactl Tokens"] --> API
    Verify["srx-verify (.kube-linter)"] --> API
```

---

## Release Notes and Feature Evolution

* **`v3.0.1` (`2026-10-30`, pushed `2026-12-24`, `4,027` stars, `Apache-2.0`):** Latest patch in the `3.0.x` multi-zone service mesh line.
* **`v2.14.7` (`2026-10-30`) and `v2.13.12` (`2026-10-30`):** Parallel `2.x` maintenance branches released alongside `3.0.1`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace & build config:** `go.mod`, `go.sum`, `buf.yaml`, `buf.lock`, `mise.toml`, and `skaffold.yaml`.
* **Security & ops config:** `SECURITY-INSIGHTS.yml`, `.kube-linter.yaml`, `.syft.yaml`, `UPGRADE.md`, and `active-branches.json`.
* **Trust scope:** Enforce mTLS across every zone, separate read-only GUI/API viewers from `kumactl` admin tokens, and isolate tokens in `srx-vault`.
* **Keybindings:** Browser navigation inside the mesh GUI only.

---

## Developer Workflow Analysis

1. **Provision control plane:** Deploy `kuma-cp` (`v3.0.1`) via `deployments/` Helm charts with zone mTLS enabled.
2. **Audit manifests:** Run `.kube-linter.yaml` and verify `active-branches.json` pin hygiene inside `srx-verify`.
3. **Protect admin tokens:** Store `kumactl` credentials inside `srx-vault` and grant agents read-only status scopes.
4. **Consume read-only from Sharbh:** Keep Envoy/Go service meshes external from `srxd` (`srx-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,027` stars, `386` forks, and `62` open issues on `kumahq/kuma` (`Apache-2.0`).
* **Envoy sidecar overhead and control-plane RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md`, `SECURITY-INSIGHTS.yml`, CNCF advisories, and NVD for current CVEs (no CVEs invented).
* **Control-plane & token exposure:** Compromised `kuma-cp` API tokens allow injecting arbitrary Envoy routing or disabling mTLS policies across zones.
* **User pain points:** Multi-branch Envoy upgrade matrix (`2.13`, `2.14`, `3.0`), sidecar memory overhead on small nodes, and debugging cross-zone xDS policy conflicts.

---

## Architectural Trade-offs and Limitations

* **Multi-zone Kubernetes + VM Envoy mesh vs. sidecar/ops weight:** Supporting both VMs and K8s with clean `SECURITY-INSIGHTS.yml` hygiene is strong, yet adds Envoy sidecar and control-plane operational complexity.
* **External service mesh:** Sharbh keeps Kuma strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF Sandbox `Apache-2.0` Envoy mesh (`4,027` stars, `v3.0.1`) spanning K8s and VMs. | Sidecar resource overhead and `v2.x -> v3.x` policy migration work. |
| Strong `SECURITY-INSIGHTS.yml`, `.syft.yaml`, `.kube-linter.yaml`, and low `62` issues. | Smaller community footprint than `Istio`, `Linkerd2`, or `Cilium`. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with multi-cluster remote runner topologies behind `srx-policy`. | Ambient/eBPF meshes (`Cilium`, `Istio`) reduce sidecar appetite. |
| `Apache-2.0` + CNCF governance avoids vendor license drift. | Exposed `kuma-cp` admin tokens risk mesh-wide policy tampering. |

* **Strategic takeaway:** Keep Kuma as an external `Apache-2.0` `Interop` service mesh, enforcing mTLS, read-only agent API access, and `srx-vault` token isolation.

---

## Competitive Positioning and TCO

| Dimension | Kuma (`v3.0.1`) | Linkerd2 (`edge-26.12.4`) | Apache ActiveMQ (`6.4.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | K8s + VM Envoy mesh | Lightweight Rust K8s mesh | Multi-protocol JMS broker | Multi-surface Rust ADE |
| Runtime | Go + Envoy | Go + Rust proxy | Java (JVM) | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund Envoy sidecar RAM/CPU overhead, control-plane DBs (PostgreSQL for universal mode), and `v2 -> v3` upgrade ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants unified mTLS and traffic policy across both Kubernetes clusters and legacy VMs.
* **Backend developer:** Wants automatic retries, timeouts, and tracing without changing app code.
* **Security operator:** Wants verified multi-zone mTLS, locked `kumactl` tokens, and SBOM/lint hygiene.
* **Switching costs and lock-in:** Moderate for custom Kuma CRDs and multi-zone ingress rules; Envoy/Gateway API standards ease transitions.

---

## STRIDE Threat Model

| Category | Risk in Kuma (`v3.0.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen `kumactl` admin tokens | Store tokens in `srx-vault`; rotate regularly |
| **Tampering** | Unauthorized traffic-policy CRD edits | Give agents read-only API access via `srx-policy` |
| **Repudiation** | Unaudited control-plane mutations | Log external mesh actions in `srx-telemetry` |
| **Information Disclosure** | Disabled mTLS allows plaintext east-west sniffing | Enforce strict mTLS across every zone |
| **Denial of Service** | Bad xDS push drops mesh traffic | Validate manifests via `.kube-linter.yaml` + staging |
| **Elevation of Privilege** | Overbroad `kuma-cp` RBAC roles | Separate viewer, zone-operator, and admin roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `kumactl` admin token leak | Critical | Low | Mesh-wide traffic hijack | Auth/token audit | Revoke token + rotate signing keys |
| Misconfigured permissive mTLS fallback | High | Medium | Plaintext east-west traffic | Mesh policy scan | Enable strict mTLS mode across zones |
| Sidecar RAM overhead on dense nodes | Medium | High | Pod evictions / OOM | `dashboards/` metrics | Tune proxy limits or use eBPF mesh |
| `v2 -> v3` policy upgrade mismatch | Medium | Medium | Broken traffic routing | Staging upgrade check | Follow `UPGRADE.md` migration order |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams running hybrid Kubernetes + VM Envoy service meshes. |
| **Positioning & Messaging** | Markets "The multi-zone service mesh for containers, Kubernetes and VMs" (`kuma.io`). |
| **Distribution & Acquisition Channels** | Distributed via CNCF, `kumahq/kuma` (`4,027` stars), Helm, and Kong Mesh. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Kong Mesh enterprise pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Free CNCF mesh adoption feeds enterprise multi-zone support into Kong Mesh. |
| **Ecosystem, Partnerships & Moats** | Kong backing, CNCF Sandbox status, and hybrid VM + Kubernetes reach. |
| **Retention, Expansion & Risks** | Multi-zone CRDs retain teams; `Istio`, `Linkerd2`, and `Cilium` compete strongly. |

### Sharbh Counter-GTM Playbook

* **Zero sidecar tax locally:** Sharbh uses pure-Rust `iroh` QUIC P2P + TLS transport directly (`ADR-0008`).
* **Policy-gated mesh checks:** Enforce read-only API scopes via `srx-policy` and `srx-vault`.
* **Light pure-Rust core:** Keep Envoy and Go control planes strictly outside `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kuma Effective Today

* Provides a CNCF `Apache-2.0` multi-zone Envoy mesh (`4,027` stars, `v3.0.1`) spanning Kubernetes, containers, and VMs with `SECURITY-INSIGHTS.yml` hygiene.

### 2. How Sharbh Outperforms or Uses It

* **Read-only external interop:** Inspects mesh health and policies via `srx-policy` with `kumactl` tokens protected in `srx-vault` (`ADR-0008`).
* **Manifest hygiene checks:** Audits `.kube-linter.yaml` and `v3.x` version pins inside `srx-verify`.
* **Native Rust transport:** Uses `iroh` QUIC + TLS locally without Envoy sidecars.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring Envoy sidecar proxies for local developer P2P or daemon transport.
* Holding long-lived `kumactl` admin tokens in plaintext shell configs.
* Allowing permissive plaintext fallback when mTLS policies misconfigure.

---

## Primary Sources

* [kumahq/kuma Repository (Apache-2.0)](https://github.com/kumahq/kuma)
* [Kuma Official Site](https://kuma.io/install)
* [Kuma `v3.0.1` Release Notes](https://github.com/kumahq/kuma/releases/tag/v3.0.1)
* [Kuma `SECURITY-INSIGHTS.yml`](https://github.com/kumahq/kuma/blob/master/SECURITY-INSIGHTS.yml)
* [Kuma `UPGRADE.md`](https://github.com/kumahq/kuma/blob/master/UPGRADE.md)

---

## Cross-References

* [Linkerd2 Dossier](../linkerd2/README.md)
* [Istio Dossier](../istio/README.md)
* [Cilium Dossier](../cilium/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
