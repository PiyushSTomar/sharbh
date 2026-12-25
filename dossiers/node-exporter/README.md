# Prometheus Node Exporter

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [prometheus/node_exporter](https://github.com/prometheus/node_exporter) *(`prometheus.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`) hardware and OS kernel metrics exporter (`.github/`, `collector/`, `docs/`, `examples/`, `text_collector_examples/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prometheus Node Exporter** (`prometheus/node_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/node_exporter` | SPDX `Apache-2.0` | release `v1.13.1` | stars `14,073` | pushed `2026-12-19` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `node_exporter` single Go binary controlled via flags (`--collector.*`, `--web.*`) exposing HTTP `/metrics`. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless machine-metrics daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Serves plain `/metrics` text endpoint and minimal landing HTML; dashboards run externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **`textfile` collector examples (`text_collector_examples/`):** Supports drop-in `.prom` metric files written atomically by cron/systemd jobs.
* **Host-level read surface:** Linux collectors inspect `/proc`, `/sys`, netlink, D-Bus systemd, `btrfs`, `ethtool`, and `selinux` interfaces.
* **Textfile panic fix (`v1.13.1`, `#3866`):** Fixes panic on metrics lacking `HELP` after inconsistent help texts appear.
* **`btrfs` shrink bug fix (`v1.13.1`, `#3827`):** Fixes `device_unused_bytes` wraparound during filesystem shrink.

---

## Core Concepts and Technical Mechanisms

* **Modular OS collector suite (`collector/`):** Exposes CPU, memory, disk, filesystem, network, load, and kernel metrics over HTTP `/metrics`.
* **Cross-OS support (`go.mod`):** Integrates Linux netlink (`mdlayher/netlink` `v1.11.2`, `jsimonetti/rtnetlink/v2` `v2.3.0`), systemd (`go-systemd/v22` `v22.8.0`), illumos (`go-kstat`), and `power-devops/perfstat`.
* **Network and hardware probes (`go.mod`):** Uses `mdlayher/ethtool` (`v0.7.0`), `mdlayher/wifi` (`v0.10.0`), `ema/qdisc` (`v1.0.0`), and `beevik/ntp` (`v1.6.0`).
* **Filesystem and SELinux collectors (`go.mod`):** Pulls `dennwc/btrfs` and `opencontainers/selinux` (`v1.15.1`).
* **D-Bus and perf integration (`go.mod`):** Uses `godbus/dbus/v5` (`v5.2.4`) and `hodgesds/perf-utils` (`v0.7.0`).
* **Extensible `textfile` collector (`text_collector_examples/`):** Ingests custom host `.prom` files without rebuilding the exporter binary.
* **`btrfs` wraparound fix (`v1.13.1`, `#3827`):** Prevents underflow wraparound in `device_unused_bytes` during volume shrink operations.
* **`textfile` panic fix (`v1.13.1`, `#3866`):** Stops malformed `.prom` help-text collisions from crashing the scrape handler.
* **Low-dependency Go CLI (`go.mod`):** Uses `alecthomas/kingpin/v2` (`v2.4.0`) and `hashicorp/go-envparse` (`v0.1.0`) with zero external database dependency.
* **Security advisory status:** GitHub Security Advisories returns `[]` (`0` published GHSAs; primary risks are unauthenticated `/metrics` exposure and writable `textfile` directories).
* **Why Sharbh uses it as Interop:** Sharbh consumes external `node_exporter` `/metrics` feeds read-only and keeps host kernel scraping agents outside `srxd` (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Host["Linux / BSD / macOS Kernel (/proc, /sys)"] --> NE["node_exporter v1.13.1 (Apache-2.0)"]
    Text["textfile/*.prom"] --> NE
    NE --> Prom["Prometheus / Alloy Scrape"]
    Prom --> Srx["Sharbh srx-verify Metric Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.13.1` (`2026-11-19`, pushed `2026-12-19`, `14,073` stars, `Apache-2.0`):** Fixed `btrfs` `device_unused_bytes` wraparound during shrink (`#3827`) and `textfile` panic on metrics without `HELP` after inconsistent help texts (`#3866`).
* **Earlier releases:** `v1.13.0` (`2026-11-18`) and `v1.12.1` (`2026-07-14`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/prometheus/node_exporter`, `go 1.26.0`, `go-systemd/v22 v22.8.0`, `mdlayher/netlink v1.11.2`, `opencontainers/selinux v1.15.1`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.github/`, `collector/`, `docs/`, `examples/`, `text_collector_examples/`, `tools/`.
* **Configuration surface:** CLI flags (`--collector.disable-defaults`, `--collector.textfile.directory`, `--web.config.file` for TLS/basic auth).
* **Keybindings:** None (HTTP metrics exporter).

---

## Developer Workflow Analysis

1. **Pin `v1.13.1+`:** Avoid `textfile` scrape panics (`#3866`) and `btrfs` counter wraparound (`#3827`).
2. **Restrict `textfile` directory permissions:** Allow writes only by trusted root/service accounts via atomic rename.
3. **Protect `/metrics` with TLS or private networks:** Never bind unauthenticated `node_exporter` directly to the public internet.
4. **Consume metrics externally from Sharbh:** Keep host-level kernel collectors independent of `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,073` stars on `prometheus/node_exporter` (`Apache-2.0`), release `v1.13.1`.
* **Scrape latency and RSS per host:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs as of `2026-12-25`).
* **Operational security boundaries:** Unauthenticated `/metrics` leaks host kernel/systemd/filesystem metadata; writable `textfile` directories allow arbitrary metric spoofing.
* **User pain points:** High cardinality from enabling noisy collectors (`systemd`, `filesystem`), container host-PID/proc mount permissions, and manual TLS web-config setup.

---

## Architectural Trade-offs and Limitations

* **Focused UNIX host exporter vs. unified agent:** Tiny, rock-solid single binary for OS metrics, yet covers zero logs, traces, or Windows metrics (separate exporter required).
* **External host agent:** Sharbh never bundles host-scraping daemonsets inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Industry-standard `Apache-2.0` host exporter (`14,073` stars, `v1.13.1`) covering Linux, BSD, macOS, and illumos. | Exposes metrics only — requires separate agents for logs, traces, and Windows hosts. |
| Minimal footprint, battle-tested collectors, and simple atomic `textfile` extensibility. | Default unauthenticated HTTP `/metrics` leaks host metadata if bound publicly. |

| Opportunities | Threats |
| :--- | :--- |
| Feeds [Prometheus](../prometheus/README.md), [Grafana Alloy](../alloy/README.md), and [OTel Collector](../otel-collector/README.md) cleanly. | Unified agents ([Grafana Alloy](../alloy/README.md), [Vector](../vector/README.md)) reduce per-host daemon counts. |
| Atomic `textfile` hooks emit custom build/hardware health metrics easily. | Over-broad `systemd`/mount collectors can blow up TSDB cardinality. |

* **Strategic takeaway:** Keep `node_exporter` strictly as external `Apache-2.0` `Interop`, enforcing TLS/private binding and restricted `textfile` ACLs in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Node Exporter (`v1.13.1`) | Grafana Alloy (`v1.23.0`) | Vector (`Interop`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MPL-2.0` (external) | Clean-room `Apache-2.0` core |
| Signal scope | Host OS metrics only | Metrics/logs/traces/profiles | Logs + metrics | ADE local `/metrics` + OTLP |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; tiny per-host ops overhead outside TSDB cardinality management.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants battle-tested CPU, disk, memory, and network metrics on every UNIX host.
* **SRE operator:** Wants reliable `btrfs` metrics (`#3827`) and panic-free `textfile` scraping (`#3866`).
* **Security team:** Wants private/TLS-protected `/metrics` endpoints and root-owned `textfile` dirs.
* **Switching costs and lock-in:** Low — standard Prometheus metric names are widely reused by [Grafana Alloy](../alloy/README.md) and [OTel Collector](../otel-collector/README.md); multi-agent sprawl creates modest ops friction.

---

## STRIDE Threat Model

| Category | Risk in Node Exporter (`v1.13.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged `.prom` files in writable `textfile` dir | Restrict `textfile` dir ownership strictly |
| **Tampering** | Inconsistent `HELP` crashes scrape (`< v1.13.1`) | Pin `v1.13.1+` (`#3866`) |
| **Repudiation** | Unauthenticated scrapes on open port | Enforce `--web.config.file` TLS + basic auth |
| **Information Disclosure** | Host metadata leak on public `:9100` | Bind `:9100` to loopback or private mesh |
| **Denial of Service** | High-cardinality collector floods TSDB | Disable unused collectors explicitly |
| **Elevation of Privilege** | Over-privileged host mounts in DaemonSet | Mount host `/proc` and `/sys` read-only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `textfile` scrape panic (`< v1.13.1`, `#3866`) | Medium | Low | Host monitoring blind spot | Scrape failure alert | Upgrade to `v1.13.1+`; fix `.prom` header |
| `btrfs` counter wraparound (`#3827`) | Low | Low | False disk-free alerts | Alert anomaly review | Upgrade to `v1.13.1+` |
| Public `:9100` exposure | Medium | Medium | Host info disclosure | Port/audit scan | Bind privately + enable TLS config |
| TSDB cardinality explosion | Medium | Low | Prometheus memory spike | Series count alert | Filter noisy collectors |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE and Linux/infrastructure teams running Prometheus-compatible monitoring. |
| **Positioning & Messaging** | Markets "Exporter for machine metrics" (`prometheus.io`, `v1.13.1`) under CNCF `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/node_exporter` (`14,073` stars), distro packages, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Default ecosystem pairing: almost every Prometheus fleet deploys `node_exporter` automatically. |
| **Ecosystem, Partnerships & Moats** | De-facto standard metric names (`node_cpu_seconds_total`, etc.) powering thousands of dashboards. |
| **Retention, Expansion & Risks** | Universal dashboard reuse retains it; unified collectors bundle it directly. |

### Sharbh Counter-GTM Playbook

* **Read-only metric consumer:** Read standard `node_*` metrics externally without bundling host scrapers into `srxd`.
* **Fail-safe parser rule:** Reject malformed `HELP` lines gracefully instead of panicking (`#3866`, `ADR-0008`).
* **Private-bind default:** Audit `:9100` exposure and `textfile` permissions in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Prometheus Node Exporter Effective Today

* Ships the canonical `Apache-2.0` OS/hardware metrics exporter (`14,073` stars, `v1.13.1`) with tiny per-host overhead.

### 2. How Sharbh Outperforms or Uses It

* **External scrape target:** Consumes host metrics optionally while keeping kernel-scraping binaries outside `srxd` (`srx-verify`, `srx-policy`, `ADR-0008`).
* **Crash-free metric parsing:** Pure-Rust parsers avoid panics on inconsistent input headers (`#3866`).
* **Zero underflow counters:** Checked arithmetic prevents wraparound bugs like `btrfs` `device_unused_bytes` (`#3827`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Binding unauthenticated diagnostic endpoints on all interfaces by default.
* Panicking scrape handlers on malformed `.prom` input text (`#3866`).
* Unsigned arithmetic wraparound in filesystem free-space counters (`#3827`).

---

## Primary Sources

* [prometheus/node_exporter Repository (Apache-2.0)](https://github.com/prometheus/node_exporter)
* [Prometheus Official Website](https://prometheus.io/)
* [Node Exporter `v1.13.1` Release Notes](https://github.com/prometheus/node_exporter/releases/tag/v1.13.1)
* [Node Exporter `go.mod`](https://github.com/prometheus/node_exporter/blob/master/go.mod)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Alertmanager Dossier](../alertmanager/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [Grafana Dossier](../grafana/README.md)
* [Vector Dossier](../vector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
