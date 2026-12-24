# Knative Serving

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [knative/serving](https://github.com/knative/serving) *(`knative.dev/docs/serving/`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`) Kubernetes scale-to-zero request-driven compute runtime (`.github/`, `cmd/`, `community/`, `config/`, `docs/`, `hack/`, `pkg/`, `sample/`, `support/`, `test/`, `third_party/`, `vendor/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Knative Serving** (`knative/serving`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `knative/serving` | SPDX `Apache-2.0` | release `knative-v1.24.2` | stars `6,137` | pushed `2026-12-21` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Control-plane binaries (`cmd/`) paired with Kubernetes CRDs and external `kn` CLI tooling. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes serverless control plane. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in admin web dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Coordinated maintenance lines:** Upstream published `knative-v1.24.2` and `knative-v1.23.2` on the same day (`2026-12-08`).
* **DNS label matching fix (`#16882`):** `IsClusterLocal` now compares cluster domains strictly on whole DNS labels rather than raw suffix substrings.
* **IPv6 scrape bracketing (`#16885`):** Autoscaler wraps IPv6 pod IPs in brackets when building scrape URLs.
* **External ingress coupling:** Requires a separate networking layer (such as Kourier, Istio, or Contour) for HTTP routing.

---

## Core Concepts and Technical Mechanisms

* **Four core CRDs (`config/`, `pkg/`):** Orchestrates `Service`, `Route`, `Configuration`, and immutable `Revision` objects for request-driven workloads.
* **Scale-to-zero request path (`cmd/`, `pkg/`):** Coordinates `activator`, `autoscaler`, `queue-proxy` sidecar, and admission `webhook` binaries.
* **Concurrency-based autoscaling:** Scrapes per-pod `queue-proxy` metrics to burst from zero replicas and drain idle pods cleanly.
* **Pod scrape cancellation race fix (`knative-v1.24.2`, `#16880`):** Resolves a cancellation accounting race in pod scrape tests.
* **Whole-label `IsClusterLocal` match (`knative-v1.24.2`, `#16882`):** Prevents substring suffix spoofing on cluster-local DNS domain checks.
* **IPv6 scrape URL fix (`knative-v1.24.2`, `#16885`):** Brackets IPv6 pod IP literals inside autoscaler scrape URLs for dual-stack clusters.
* **OpenTelemetry stack (`go.mod`):** Pulls `go.opentelemetry.io/otel` (`v1.47.0`), `otelhttp` (`v0.72.0`), `otel/sdk/metric` (`v1.47.0`), and `uber/zap` (`v1.28.0`) on `go 1.26.0`.
* **TLS and registry dependencies (`go.mod`):** Pulls `cert-manager` (`v1.16.3`) and `google/go-containerregistry` (`v0.20.3`) for webhook certs and digest resolution.
* **Load-testing dependency (`go.mod`):** Includes `tsenart/vegeta/v12` (`v12.13.0`) and `influxdb-client-go/v2` (`v2.14.0`).
* **Autoscaler pod DoS advisory (`CVE-2023-48713`, `GHSA-qmvj-4qr9-v547`):** Medium-severity `2023-11-27` advisory warns an attacker-controlled pod can trigger autoscaler DoS.
* **Why Sharbh uses it as Interop:** Sharbh checks Knative `Service` manifests, `IsClusterLocal` rules, and image digest pins read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping serverless Kubernetes controllers external.

```mermaid
flowchart LR
    Req["HTTP Request"] --> Act["Knative activator / ingress"]
    Act --> QP["queue-proxy sidecar + Revision Pod"]
    QP --> AS["autoscaler (OTel v1.47.0)"]
    Svc["Knative Service YAML"] --> Srx["Sharbh srx-verify Manifest Audit"]
```

---

## Release Notes and Feature Evolution

* **`knative-v1.24.2` (`2026-12-08`, pushed `2026-12-21`, `6,137` stars, `Apache-2.0`):** Fixed cancellation accounting race in pod scrape tests (`#16880`), whole DNS-label matching in `IsClusterLocal` (`#16882`), and IPv6 pod IP bracketing in autoscaler scrape URLs (`#16885`).
* **Parallel maintenance releases:** `knative-v1.23.2` (`2026-12-08`) and `knative-v1.24.1` (`2026-12-01`) shipped alongside `knative-v1.24.2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `knative.dev/serving`, `go 1.26.0`, `go.opentelemetry.io/otel v1.47.0`, `cert-manager v1.16.3`, `go-containerregistry v0.20.3`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `cmd/`, `community/`, `config/`, `docs/`, `hack/`, `pkg/`, `sample/`, `support/`, `test/`, `third_party/`, `vendor/`.
* **Configuration surface:** Kubernetes `ConfigMap` objects (`config-autoscaler`, `config-network`, `config-domain`), `Service` CRDs, and `IsClusterLocal` visibility labels.
* **Keybindings:** None (Kubernetes CRD and HTTP routing workflow).

---

## Developer Workflow Analysis

1. **Pin `knative-v1.24.2+`:** Pick up whole-label `IsClusterLocal` checks (`#16882`) and IPv6 scrape bracketing (`#16885`).
2. **Isolate autoscaler scrape endpoints:** Mitigate malicious pod metric DoS (`CVE-2023-48713`) with strict scrape limits and network policies.
3. **Separate ingress choice cleanly:** Validate Kourier, Istio, or Contour routing rules alongside Knative `Route` specs.
4. **Emit OpenTelemetry consistently:** Align `srx-telemetry` spans with Knative's `go.opentelemetry.io/otel` `v1.47.0` signals (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,137` stars on `knative/serving` (`Apache-2.0`), release `knative-v1.24.2`.
* **Cold-start latency and `queue-proxy` RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2023-48713` / `GHSA-qmvj-4qr9-v547` (Medium, `2023-11-27`):** Attacker-controlled pod can cause denial of service of the autoscaler.
* **Domain-suffix fix (`#16882`, `2026-12-08`):** Tightens `IsClusterLocal` to match whole DNS labels instead of arbitrary suffixes.
* **User pain points:** Extra `queue-proxy` sidecar per pod, external ingress plugin dependency, and cold-start tuning under bursty traffic.

---

## Architectural Trade-offs and Limitations

* **Portable scale-to-zero on Kubernetes vs. sidecar and ingress stack:** Delivers revision traffic splitting and scale-to-zero on any cluster, at the cost of `queue-proxy` sidecars, webhooks, and a separate ingress layer.
* **External deployment target:** Sharbh never embeds Go serverless controllers inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature CNCF `Apache-2.0` serverless standard (`6,137` stars, `knative-v1.24.2`) with immutable `Revision` rollbacks. | Requires external ingress controller (Kourier/Istio/Contour) plus `queue-proxy` sidecar in every pod. |
| Active dual-branch maintenance (`v1.24.2` and `v1.23.2` on `2026-12-08`) with OTel `v1.47.0` instrumentation. | Autoscaler depends on pod-exposed metrics (`CVE-2023-48713` DoS risk if unguarded). |

| Opportunities | Threats |
| :--- | :--- |
| Complements [KEDA](../keda/README.md) and [Dapr](../dapr/README.md) on [k3s](../k3s/README.md) or [kind](../kind/README.md) clusters. | Cloud-managed serverless platforms and Gateway API HTTP autoscaling reduce self-hosted demand. |
| Dual-stack IPv6 fix (`#16885`) supports modern IPv6-only clusters. | Extra control-plane layers slow debugging for small teams. |

* **Strategic takeaway:** Model Knative Serving strictly as external `Apache-2.0` `Interop`, auditing `IsClusterLocal` visibility and autoscaler limits in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Knative Serving (`v1.24.2`) | KEDA (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Scaling model | HTTP request + scale-to-zero | Event/queue scalers | Local daemon worker pool |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Extensibility | CRDs + ingress plugins | ScaledObject scalers | Rust traits + `WASI` |

* **Operational TCO:** `$0` OSS license cost; ingress controller maintenance, `cert-manager`, and `queue-proxy` overhead drive ops effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants scale-to-zero HTTP services and canary traffic splits on existing Kubernetes clusters.
* **Application developer:** Wants immutable `Revision` rollbacks without writing HPA or Ingress YAML.
* **Security team:** Wants exact DNS-label `IsClusterLocal` isolation (`#16882`) and resilient autoscaler scraping (`CVE-2023-48713`).
* **Switching costs and lock-in:** Low for standard container HTTP apps, moderate for Knative `Service` CRDs and `ConfigMap` tuning; ingress coupling and cold-start friction can push teams toward plain Deployments plus [KEDA](../keda/README.md).

---

## STRIDE Threat Model

| Category | Risk in Knative Serving (`v1.24.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Partial domain match in `IsClusterLocal` (`< v1.24.2`) | Require `knative-v1.24.2+` (`#16882`) |
| **Tampering** | Mutable image tags in `Revision` specs | Audit digest-pinned images in `srx-verify` |
| **Repudiation** | Untracked traffic-split shifts | Track Knative `Service` YAML in Git PRs |
| **Information Disclosure** | Exposed internal services via domain mismatch | Validate `cluster-local` labels in `srx-policy` |
| **Denial of Service** | Malicious pod breaks autoscaler (`CVE-2023-48713`) | Isolate scrape endpoints and patch builds |
| **Elevation of Privilege** | Over-broad webhook or controller RBAC | Audit controller ClusterRoles read-only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Autoscaler scrape DoS (`CVE-2023-48713`) | Medium | Low | Stalled scaling cluster-wide | Autoscaler error metrics | Restrict pod scrape responses; patch |
| `IsClusterLocal` suffix bug (`< v1.24.2`) | Medium | Low | Internal route misclassification | DNS/route audit | Upgrade to `knative-v1.24.2+` (`#16882`) |
| IPv6 scrape URL failure (`< v1.24.2`) | Medium | Medium | Broken IPv6 autoscaling | Scrape failure logs | Upgrade to `knative-v1.24.2+` (`#16885`) |
| Cold-start spike timeout | Low | Medium | Elevated HTTP latency | OTel latency alerts | Set `minScale` on critical Services |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform teams offering internal developer platforms with scale-to-zero HTTP workloads. |
| **Positioning & Messaging** | Markets "Kubernetes-based, scale-to-zero, request-driven compute" (`knative.dev`, `v1.24.2`). |
| **Distribution & Acquisition Channels** | Distributed via `knative/serving` (`6,137` stars), CNCF ecosystem, and YAML/operator installs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Ecosystem pull: teams build self-hosted Cloud Run equivalents on top of Kubernetes. |
| **Ecosystem, Partnerships & Moats** | CNCF governance, OTel `v1.47.0` native metrics, and pluggable networking layers. |
| **Retention, Expansion & Risks** | Developer simplicity retains teams; sidecar weight and plain K8s + KEDA remain alternatives. |

### Sharbh Counter-GTM Playbook

* **Read-only CRD audit:** Inspect Knative `Service`, `IsClusterLocal`, and image digest rules inside `srx-verify`.
* **Zero control-plane sprawl:** Keep Go serverless controllers outside developer hosts (`srxd`, `ADR-0008`).
* **Shared telemetry:** Emit compatible `OTLP` metrics/traces so Knative workloads and Sharbh share one collector.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Knative Serving Effective Today

* Provides portable scale-to-zero HTTP compute and immutable `Revision` rollbacks under `Apache-2.0` (`knative-v1.24.2`, `6,137` stars).

### 2. How Sharbh Outperforms or Uses It

* **Manifest and policy checks:** `srx-verify` audits `IsClusterLocal` settings, digest pins, and scrape exposure (`srx-policy`, `srxd`, `ADR-0008`).
* **Whole-label validation standard:** Sharbh parsers match DNS domains on whole labels only — matching `#16882`.
* **Zero sidecar tax locally:** Local Sharbh runs native Rust workers instead of Kubernetes `queue-proxy` sidecars.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* String-suffix domain comparisons instead of whole DNS-label validation (`#16882`).
* Unbounded trust in pod-supplied metrics endpoints causing controller DoS (`CVE-2023-48713`).
* Mandatory per-pod sidecar injection for basic request concurrency metrics.

---

## Primary Sources

* [knative/serving Repository (Apache-2.0)](https://github.com/knative/serving)
* [Knative Serving Official Documentation](https://knative.dev/docs/serving/)
* [Knative Serving `knative-v1.24.2` Release Notes](https://github.com/knative/serving/releases/tag/knative-v1.24.2)
* [GHSA-qmvj-4qr9-v547 (`CVE-2023-48713`)](https://github.com/knative/serving/security/advisories/GHSA-qmvj-4qr9-v547)

---

## Cross-References

* [KEDA Dossier](../keda/README.md)
* [Dapr Dossier](../dapr/README.md)
* [k3s Dossier](../k3s/README.md)
* [kind Dossier](../kind/README.md)
* [OpenTelemetry Operator Dossier](../opentelemetry-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
