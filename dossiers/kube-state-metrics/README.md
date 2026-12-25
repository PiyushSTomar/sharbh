# kube-state-metrics

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [kubernetes/kube-state-metrics](https://github.com/kubernetes/kube-state-metrics) *(`kubernetes.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`) Kubernetes cluster-level object-state Prometheus exporter (`.github/`, `.openvex/`, `docs/`, `examples/`, `hack/`, `internal/`, `jsonnet/`, `pkg/`, `scripts/`, `tests/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kube-state-metrics** (`kubernetes/kube-state-metrics`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes/kube-state-metrics` | SPDX `Apache-2.0` | release `v2.21.0` | stars `6,255` | pushed `2026-12-21` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kube-state-metrics` Go binary (`pkg/`, `internal/`) configured with flags and `--config` YAML file. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes state-metrics exporter. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Exposes HTTP `/metrics` and `/telemetry` endpoints; dashboards run externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `--config` YAML decoding (`v2.21.0`, `#3187`):** Rejects unknown keys and multi-document YAML files; removes deprecated `custom_resource_config_file` in favor of `custom_resource_state_config_file`.
* **v3 roadmap label cleanup (`v2.21.0`, `#3118`):** Drops redundant labels from several experimental metrics — query the paired `_info` metric via PromQL joins instead.
* **Startup CLI validation (`v2.21.0`):** Invalid command-line flags now fail fast at process startup.
* **OpenVEX disclosures (`.openvex/`):** Ships machine-readable `.openvex/` vulnerability statements directly in the repository.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes API state listener (`pkg/`, `internal/`):** Watches Pods, Deployments, Nodes, StatefulSets, CronJobs, and custom resources to expose object state as Prometheus metrics.
* **Custom resource state metrics (`custom_resource_state_config_file`):** Generates metrics from arbitrary CRDs without writing custom Go exporters.
* **Strict YAML options decoding (`v2.21.0`, `#3187`):** Rejects unknown keys and multi-document YAML streams, catching typos early.
* **Removed legacy key (`v2.21.0`):** Drops deprecated `custom_resource_config_file` key entirely.
* **Experimental metric label trimming (`v2.21.0`, `#3118`):** Reduces cardinality by shifting redundant labels onto `_info` metrics for PromQL joins.
* **Memory limit awareness (`go.mod`):** Pulls `KimMachineGun/automemlimit` (`v1.0.2`) for container-friendly Go GC bounds.
* **Prometheus toolkit stack (`go.mod`):** Uses `prometheus/client_golang` (`v1.25.0`), `prometheus/common` (`v0.74.0`), `prometheus/exporter-toolkit` (`v0.21.0`), and `klauspost/compress` (`v1.21.0`).
* **CLI and filesystem watch deps (`go.mod`):** Pulls `spf13/cobra` (`v1.10.2`), `fsnotify/fsnotify` (`v1.10.1`), and `netresearch/go-cron` (`v0.19.0`).
* **Jsonnet mixins (`jsonnet/`):** Provides reusable Jsonnet alert/dashboard definitions for cluster monitoring.
* **Security advisory status:** GitHub Security Advisories returns `[]` (`0` published GHSAs; `.openvex/` tracks VEX status).
* **Why Sharbh uses it as Interop:** Sharbh checks `--config` strict YAML, RBAC read scopes, and `v2.21.0+` metric migrations read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping Go Kubernetes exporters external.

```mermaid
flowchart LR
    K8s["Kubernetes API Server"] --> KSM["kube-state-metrics v2.21.0 (Apache-2.0)"]
    Cfg["--config (Strict YAML)"] --> KSM
    KSM --> Prom["Prometheus / Alertmanager"]
    Cfg --> Srx["Sharbh srx-verify Config and RBAC Audit"]
```

---

## Release Notes and Feature Evolution

* **`v2.21.0` (`2026-12-09`, pushed `2026-12-21`, `6,255` stars, `Apache-2.0`):** Removed deprecated `custom_resource_config_file` (`#3187`), enforced strict single-document YAML decoding, trimmed redundant experimental metric labels toward v3 (`#3118`), and added startup CLI option validation.
* **Earlier releases:** `v2.20.0` (`2026-08-18`) and `v2.19.1` (`2026-06-12`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `k8s.io/kube-state-metrics/v2`, `go 1.27.0`, `automemlimit v1.0.2`, `prometheus/client_golang v1.25.0`, `exporter-toolkit v0.21.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.github/`, `.openvex/`, `docs/`, `examples/`, `hack/`, `internal/`, `jsonnet/`, `pkg/`, `scripts/`, `tests/`.
* **Configuration surface:** `--config` strict YAML file (`custom_resource_state_config_file`), resource/namespace allowlists, sharding flags, and exporter-toolkit TLS config.
* **Keybindings:** None (Kubernetes Deployment and `/metrics` server).

---

## Developer Workflow Analysis

1. **Migrate to `custom_resource_state_config_file`:** Remove legacy `custom_resource_config_file` keys before upgrading to `v2.21.0+` (`#3187`).
2. **Update experimental PromQL queries:** Join onto `_info` metrics where redundant labels moved per `#3118`.
3. **Inspect `.openvex/` during supply-chain checks:** Verify triaged dependency advisories automatically.
4. **Keep Kubernetes exporters external:** Validate `--config` YAML and RBAC read rules inside `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,255` stars on `kubernetes/kube-state-metrics` (`Apache-2.0`), release `v2.21.0`.
* **API-server watch memory and scrape latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs as of `2026-12-25`; `.openvex/` documents VEX triage).
* **Strict config hardening (`v2.21.0`, `#3187`):** Rejecting unknown YAML keys and multi-document files prevents silent config-drift bugs.
* **User pain points:** High memory usage on massive clusters without sharding, cluster-wide read RBAC surface, and `v2.21.0` experimental metric label changes (`#3118`).

---

## Architectural Trade-offs and Limitations

* **Complete object-state visibility vs. cluster-wide read RBAC and RAM:** Tracks exact desired vs. actual Kubernetes object counts, yet requires broad API-server list/watch permissions and sharding on large clusters.
* **External target only:** Sharbh embeds zero Kubernetes watch agents inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Canonical Kubernetes `Apache-2.0` state exporter (`6,255` stars, `v2.21.0`) with `.openvex/` disclosures. | Broad cluster-wide read RBAC requirement increases metadata exposure if scraped publicly. |
| Strict YAML decoding (`#3187`), startup CLI validation, and `automemlimit` container tuning. | Breaking experimental label removals (`#3118`) require PromQL/dashboard updates. |

| Opportunities | Threats |
| :--- | :--- |
| Essential signal source for [Prometheus](../prometheus/README.md) and [Alertmanager](../alertmanager/README.md) on [k3s](../k3s/README.md)/[kind](../kind/README.md). | Large clusters need horizontal sharding to bound API watch memory. |
| `custom_resource_state_config_file` exposes CRD health without custom Go code. | Alternate agents bundle overlapping Kubernetes object collectors. |

* **Strategic takeaway:** Model `kube-state-metrics` strictly as external `Apache-2.0` `Interop`, enforcing strict config checks and least-privilege resource allowlists in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | kube-state-metrics (`v2.21.0`) | OTel Operator (`v0.165.0`) | Node Exporter (`v1.13.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | K8s API object metrics | Collector + injection op | Host OS kernel metrics | Pure-Rust ADE daemon |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Mirror 9+ agent images | Supported | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; sharding tuning and PromQL dashboard upkeep represent main effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Cluster operator:** Wants exact desired vs. ready replica counts for Deployments, StatefulSets, and Jobs.
* **SRE engineer:** Wants alertable CRD state metrics via `custom_resource_state_config_file` and low-cardinality `_info` joins (`#3118`).
* **Security team:** Wants strict YAML validation (`#3187`) and `.openvex/` supply-chain transparency.
* **Switching costs and lock-in:** Low for standard Prometheus format; moderate for dashboards and alerts relying on `kube_*` metric names and `v2.21.0` `_info` label joins.

---

## STRIDE Threat Model

| Category | Risk in kube-state-metrics (`v2.21.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated `/metrics` scrape | Protect via `exporter-toolkit` TLS / mesh |
| **Tampering** | Typo or multi-doc YAML injection (`< v2.21.0`) | Enforce strict single-doc decoding (`#3187`) |
| **Repudiation** | Silent config drift on startup | Validate CLI flags strictly (`v2.21.0`) |
| **Information Disclosure** | Cluster-wide secret/annotation label leaks | Restrict resource/annotation allowlists |
| **Denial of Service** | Unsharded watch OOM on huge clusters | Shard instances + `automemlimit` |
| **Elevation of Privilege** | Over-broad ServiceAccount ClusterRole | Audit read-only verb list in `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Startup failure on legacy YAML key (`#3187`) | Medium | High | Missing cluster alerts on upgrade | CrashLoopBackOff logs | Rename to `custom_resource_state_config_file` |
| Broken PromQL after `#3118` label drop | Medium | Medium | Silent/blank dashboards | Alert/dashboard audit | Join on paired `_info` metric |
| Unsharded watch OOM | Medium | Low | Exporter restart loop | Memory alert | Enable sharding flags |
| Sensitive annotation exposed as label | High | Low | Metadata leak in TSDB | Label allowlist audit | Strip sensitive keys from config |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform and SRE teams running Prometheus-based cluster observability. |
| **Positioning & Messaging** | Markets "Add-on agent to generate and expose cluster-level metrics" (`kubernetes.io`, `v2.21.0`). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes/kube-state-metrics` (`6,255` stars), Helm (`kube-prometheus-stack`), and registry.k8s.io. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Standard add-on shipped inside virtually every Kubernetes Prometheus monitoring bundle. |
| **Ecosystem, Partnerships & Moats** | Official Kubernetes SIG Instrumentation governance and universal `kube_*` alert mixins. |
| **Retention, Expansion & Risks** | Deep alert-rule inertia retains it; label-removal upgrades require coordinated rollouts. |

### Sharbh Counter-GTM Playbook

* **Strict-decode standard:** Mirror `#3187` by rejecting unknown config keys and multi-document YAML everywhere in Sharbh (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).
* **External read-only feed:** Consume `kube_*` metrics externally without bundling Kubernetes watch clients.
* **OpenVEX discipline:** Adopt machine-readable VEX disclosure habits alongside Cargo license checks.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes kube-state-metrics Effective Today

* Exposes canonical Kubernetes object-state metrics under `Apache-2.0` (`v2.21.0`, `6,255` stars) with `.openvex/` transparency.

### 2. How Sharbh Outperforms or Uses It

* **Strict config parsing:** Rejects unknown keys, multi-doc files, and invalid CLI flags at startup — matching `#3187` (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).
* **Zero API-watch bloat locally:** Keeps Kubernetes list/watch loops outside Sharbh developer daemons.
* **Annotation-leak guard:** Flags over-broad annotation/label export rules in cluster audits.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Silently ignoring unknown keys in security- or monitoring-relevant config files (`< v2.21.0`).
* Deferring CLI option validation until after runtime startup begins.
* Exporting sensitive Kubernetes annotations unfiltered into shared metric stores.

---

## Primary Sources

* [kubernetes/kube-state-metrics Repository (Apache-2.0)](https://github.com/kubernetes/kube-state-metrics)
* [Kubernetes `kube-state-metrics` Documentation](https://kubernetes.io/docs/concepts/cluster-administration/kube-state-metrics/)
* [`kube-state-metrics` `v2.21.0` Release Notes](https://github.com/kubernetes/kube-state-metrics/releases/tag/v2.21.0)
* [`kube-state-metrics` `go.mod`](https://github.com/kubernetes/kube-state-metrics/blob/main/go.mod)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Alertmanager Dossier](../alertmanager/README.md)
* [OpenTelemetry Operator Dossier](../opentelemetry-operator/README.md)
* [k3s Dossier](../k3s/README.md)
* [kind Dossier](../kind/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
