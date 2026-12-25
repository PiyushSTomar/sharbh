# cAdvisor

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [google/cadvisor](https://github.com/google/cadvisor) *(`github.com/google/cadvisor`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`; GitHub API returns `NOASSERTION`)
* **Language / Stack:** **Go** (`go 1.25.0`) container resource usage and performance analyzer (`.github/`, `build/`, `client/`, `cmd/`, `collector/`, `container/`, `deploy/`, `devicemapper/`, `docs/`, `events/`, `fs/`, `info/`, `integration/`, `lib/`, `nvm/`, `perf/`, `resctrl/`, `summary/`, `utils/`, `validate/`, `zfs/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cAdvisor** (`google/cadvisor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/cadvisor` | SPDX `NOASSERTION` | release `v0.62.0` | stars `19,616` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cadvisor` standalone binary (`cmd/`) or Go library embedded directly inside Kubernetes `kubelet`. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless container metrics daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Built-in local web UI and HTTP `/metrics` + REST API endpoints. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **SPDX `NOASSERTION` quirk:** Root `LICENSE` contains standard `Apache-2.0` text, while GitHub's classifier reports `NOASSERTION`.
* **Default branch `master`:** Repository uses `master` as its default Git branch.
* **Hung `statfs` bounding (`v0.62.0`, `#3938`):** Fixes `fs/vfs` `statfs` data race and bounds `statfs` calls so hung mounts do not wedge collection.
* **Sandbox-free pod network stats (`v0.62.0`, `#3992`):** Reports `containerd` pod network stats even without a sandbox container.

---

## Core Concepts and Technical Mechanisms

* **Container telemetry engine (`container/`, `collector/`, `summary/`):** Samples CPU, memory, filesystem, network, `perf/`, and `resctrl/` metrics for running containers.
* **Kubelet embedded library:** Powers Kubernetes' built-in `/metrics/cadvisor` scrape endpoint across [k3s](../k3s/README.md) and standard clusters.
* **Storage driver probes (`fs/`, `devicemapper/`, `zfs/`):** Inspects block/overlay/ZFS usage via `moby/sys/mountinfo` (`v0.8.0`) and `mistifyio/go-zfs`.
* **Container runtime dependencies (`go.mod`):** Pulls `opencontainers/cgroups` (`v0.1.1`), `opencontainers/runc` (`v1.4.3`), `opencontainers/runtime-spec` (`v1.3.0`), `moby/moby/api` (`v1.54.1`), and `moby/moby/client` (`v0.4.0`).
* **Prometheus output models (`go.mod`):** Uses `prometheus/client_model` (`v0.6.2`) and `prometheus/common` (`v0.64.0`).
* **Root stats error fix (`v0.62.0`, `#3969`):** Returns an explicit error from `GetFsInfo` when the root container has no stats instead of silent zeros.
* **`mountinfo.MountOf` switch (`v0.62.0`, `#3981`):** Uses `mountinfo.MountOf` inside `GetDirFsDevice` for accurate device mapping.
* **Vanished cgroup resilience (`v0.62.0`, `#3933`):** Ignores vanished cgroup create events cleanly during rapid container churn.
* **Bounded `statfs` fix (`v0.62.0`, `#3938`):** Fixes a `fs/vfs` `statfs` data race and bounds calls against hung filesystems.
* **Containerd network stats (`v0.62.0`, `#3992`):** Reports pod network stats when no sandbox container exists.
* **Why Sharbh uses it as Interop:** Sharbh consumes external container `/metrics` feeds read-only and keeps privileged host/cgroup daemons outside `srxd` (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Cgroups["Linux cgroups / containerd / ZFS"] --> CA["cAdvisor v0.62.0 (Apache-2.0)"]
    CA --> Prom["Prometheus / Grafana Alloy"]
    CA --> Srx["Sharbh srx-verify Metric Audit"]
```

---

## Release Notes and Feature Evolution

* **`v0.62.0` (`2026-12-24`, pushed `2026-12-24`, `19,616` stars, `Apache-2.0`):** Fixed `GetFsInfo` missing root stats error (`#3969`), switched `GetDirFsDevice` to `mountinfo.MountOf` (`#3981`), ignored vanished cgroup create events (`#3933`), fixed `fs/vfs` `statfs` data race and bounded hung `statfs` calls (`#3938`), and reported `containerd` pod network stats without sandbox containers (`#3992`).
* **Earlier releases:** `v0.61.1` (`2026-11-18`) and `v0.61.0` (`2026-11-16`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/google/cadvisor`, `go 1.25.0`, `opencontainers/cgroups v0.1.1`, `opencontainers/runc v1.4.3`, `moby/sys/mountinfo v0.8.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `build/`, `client/`, `cmd/`, `collector/`, `container/`, `deploy/`, `devicemapper/`, `docs/`, `events/`, `fs/`, `info/`, `integration/`, `lib/`, `nvm/`, `perf/`, `resctrl/`, `summary/`, `utils/`, `validate/`, `zfs/`.
* **Configuration surface:** CLI flags (housekeeping interval, enabled/disabled metrics, storage driver options, listening port).
* **Keybindings:** None (HTTP `/metrics` and web status UI).

---

## Developer Workflow Analysis

1. **Pin `v0.62.0+`:** Pick up bounded `statfs` calls (`#3938`) and sandbox-free `containerd` network stats (`#3992`).
2. **Disable noisy per-container labels:** Control Prometheus cardinality on dense clusters.
3. **Restrict standalone `:8080` exposure:** Bind `/metrics` and built-in web UI privately behind auth/TLS.
4. **Consume metrics externally from Sharbh:** Keep cgroup/host scraping out of `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `19,616` stars on `google/cadvisor` (`Apache-2.0`), release `v0.62.0`.
* **Collection CPU overhead and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs as of `2026-12-25`).
* **Host-privilege footprint:** Standalone deployments mount host `/`, `/sys`, `/var/run`, and `/var/lib/docker` read-only, requiring careful pod security policies.
* **User pain points:** High CPU/memory cost on high-churn clusters, `statfs` hangs on stale NFS mounts (mitigated by `#3938`), and metric cardinality spikes.

---

## Architectural Trade-offs and Limitations

* **Deep Linux cgroup/filesystem telemetry vs. privileged mounts:** Essential container resource visibility (used natively inside kubelet), yet requires broad read-only host mounts and generates high-cardinality metrics.
* **External scraper only:** Sharbh avoids privileged host-cgroup daemons inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Foundational `Apache-2.0` container metrics engine (`19,616` stars, `v0.62.0`) embedded in kubelet. | Requires privileged read-only host mounts when run standalone. |
| Active `2026-12` fixes for hung `statfs` calls (`#3938`) and vanished cgroups (`#3933`). | High metric cardinality and CPU overhead on dense, ephemeral container hosts. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with [Node Exporter](../node-exporter/README.md) and [kube-state-metrics](../kube-state-metrics/README.md) for complete cluster visibility. | Kubelet already embeds it, reducing need for standalone DaemonSets. |
| Sandbox-free network stats (`#3992`) support evolving containerd topologies. | eBPF profilers/exporters compete on low-overhead telemetry. |

* **Strategic takeaway:** Model cAdvisor strictly as external `Apache-2.0` `Interop`, reading metrics safely via [Prometheus](../prometheus/README.md) or [Grafana Alloy](../alloy/README.md).

---

## Competitive Positioning and TCO

| Dimension | cAdvisor (`v0.62.0`) | Node Exporter (`v1.13.1`) | kube-state-metrics (`v2.21.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Container cgroup/FS metrics | Host OS kernel metrics | K8s API object metrics | Pure-Rust ADE daemon |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; TSDB cardinality and privileged-mount audits represent main ops effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kubernetes platform engineer:** Wants accurate per-container CPU, memory, and network usage for autoscaling and alerts.
* **SRE operator:** Wants resilient `statfs` handling on hung mounts (`#3938`) and vanished cgroups (`#3933`).
* **Security team:** Wants minimal standalone host mounts and private `/metrics` binding.
* **Switching costs and lock-in:** Low for standard Prometheus format; moderate for dashboards relying on `container_*` metric names.

---

## STRIDE Threat Model

| Category | Risk in cAdvisor (`v0.62.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated `:8080` scrape | Bind privately / use kubelet authz |
| **Tampering** | Writable host mounts if misconfigured | Enforce read-only mounts strictly |
| **Repudiation** | Silent zero stats on missing root (`< v0.62.0`) | Require `v0.62.0+` explicit errors (`#3969`) |
| **Information Disclosure** | Host/container metadata exposed on `:8080` | Restrict network access in `srx-policy` |
| **Denial of Service** | Hung `statfs` / data race (`< v0.62.0`) | Upgrade to `v0.62.0+` (`#3938`) |
| **Elevation of Privilege** | Privileged standalone DaemonSet | Prefer kubelet-embedded endpoint |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Hung `statfs` freezes collector (`< v0.62.0`) | High | Medium | Node metric blackout | Scrape timeout alerts | Upgrade to `v0.62.0+` (`#3938`) |
| Vanished cgroup churn crash/noise | Medium | Medium | Noisy error logs | Daemon log check | Upgrade to `v0.62.0+` (`#3933`) |
| Metric cardinality spike | Medium | High | Prometheus OOM | Series count alerts | Drop unused `container_*` metrics |
| Public `:8080` web UI exposure | Medium | Low | Container inventory leak | Port scan | Disable standalone web UI / bind private |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes and container platform teams tracking per-container CPU, memory, and disk telemetry. |
| **Positioning & Messaging** | Markets "Analyzes resource usage and performance characteristics of running containers" (`v0.62.0`). |
| **Distribution & Acquisition Channels** | Distributed via `google/cadvisor` (`19,616` stars) and bundled natively inside Kubernetes kubelet. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Built-in ubiquity: ships inside nearly every Kubernetes node via kubelet. |
| **Ecosystem, Partnerships & Moats** | De-facto standard `container_*` metric schema consumed across monitoring tools. |
| **Retention, Expansion & Risks** | Kubelet embedding guarantees persistence; high cardinality drives careful metric filtering. |

### Sharbh Counter-GTM Playbook

* **Bounded-syscall lesson:** Apply `v0.62.0`'s `#3938` lesson — always bound blocking filesystem stat calls with timeouts (`srx-verify`, `srx-policy`, `ADR-0008`).
* **External read-only metrics:** Consume `container_*` series externally without host-privileged daemons in `srxd`.
* **Explicit error reporting:** Mirror `#3969` by returning explicit errors instead of silent zero stats.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cAdvisor Effective Today

* Powers universal `Apache-2.0` container telemetry (`19,616` stars, `v0.62.0`) directly inside Kubernetes kubelet.

### 2. How Sharbh Outperforms or Uses It

* **Bounded filesystem probes:** Mirrors `#3938` by timing out blocking `statfs` checks cleanly (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).
* **Explicit missing-stat errors:** Never masks missing data as silent zero counters (`#3969`).
* **No privileged daemon locally:** Keeps host-cgroup collectors outside Sharbh desktop/daemon processes.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Unbounded `statfs` calls that can stall metric collection on hung filesystems (`#3938`).
* Returning silent zero metrics when root container stats are absent (`#3969`).
* Exposing unauthenticated container inventory web UIs by default.

---

## Primary Sources

* [google/cadvisor Repository (Apache-2.0)](https://github.com/google/cadvisor)
* [cAdvisor `v0.62.0` Release Notes](https://github.com/google/cadvisor/releases/tag/v0.62.0)
* [cAdvisor `LICENSE`](https://github.com/google/cadvisor/blob/master/LICENSE)
* [cAdvisor `go.mod`](https://github.com/google/cadvisor/blob/master/go.mod)

---

## Cross-References

* [Prometheus Node Exporter Dossier](../node-exporter/README.md)
* [kube-state-metrics Dossier](../kube-state-metrics/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Grafana Alloy Dossier](../alloy/README.md)
* [k3s Dossier](../k3s/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
