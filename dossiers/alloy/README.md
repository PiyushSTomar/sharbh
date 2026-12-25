# Grafana Alloy

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [grafana/alloy](https://github.com/grafana/alloy) *(`grafana.com/oss/alloy`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) programmable OpenTelemetry Collector distribution (`.cursor/`, `.docs/`, `.github/`, `.idea/`, `.mise/`, `build-tools/`, `collector/`, `docs/`, `example/`, `extension/`, `flowcmd/`, `integration-tests/`, `internal/`, `operations/`, `packaging/`, `scripts/`, `skills/`, `syntax/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Grafana Alloy** (`grafana/alloy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `grafana/alloy` | SPDX `Apache-2.0` | release `v1.23.0` | stars `3,802` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `alloy` collector daemon (`run`, `convert`, `fmt`, `validate`) built on Go `1.27.5` (`collector/`, `flowcmd/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless telemetry pipeline agent. |
| **IDE** | Partial | Repository includes `.cursor/`, `.idea/`, and `skills/` contributor assets; no official IDE extension. |
| **Web** | Partial | Built-in local debug UI displaying component DAGs and live pipeline status. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **HTTP keep-alive breaking change (`v1.23.0`):** `keep_alives_enabled = false` now fails config validation across `otelcol.receiver.otlp`, `zipkin`, `jaeger`, `splunkhec`, `faro`, `influxdb`, `datadog`, and `jaeger_remote_sampling`.
* **New `max_connections` default (`v1.23.0`):** `otelcol.receiver.fluentforward` defaults `max_connections` to `100` instead of unlimited (`0` restores unlimited).
* **Converter schema shift (`alloy convert`):** Flat HTTP client keep-alive keys changed in `v1.23.0`.
* **Local syntax submodule (`go.mod`):** Uses `replace github.com/grafana/alloy/syntax => ./syntax` synced from `collector/builder-config.yaml`.

---

## Core Concepts and Technical Mechanisms

* **Programmable telemetry DAG (`syntax/`, `collector/`):** Connects declarative River/Alloy HCL-like components for metrics, logs, traces, and profiles.
* **OpenTelemetry Collector core:** Embeds `otelcol.*` receivers, processors, exporters, and extensions directly alongside Prometheus scrape components.
* **Multi-backend routing:** Forwards streams to [Prometheus](../prometheus/README.md), [Loki](../loki/README.md), [Tempo](../tempo/README.md), and [Grafana](../grafana/README.md) or generic `OTLP` endpoints.
* **Config migration tool (`alloy convert`):** Translates legacy Collector/Promtail YAML configs into Alloy syntax.
* **Go `1.27.5` dependency graph (`go.mod`):** Pulls `connectrpc.com/connect` (`v1.20.0`), `KimMachineGun/automemlimit` (`v1.0.0`), `IBM/sarama` (`v1.50.3`), `99designs/gqlgen` (`v0.17.91`), and `Azure/azure-sdk-for-go`.
* **HTTP keep-alive mandate (`v1.23.0`):** Removes support for `keep_alives_enabled = false` across eight `otelcol` HTTP server components.
* **Bounded Fluentforward connections (`v1.23.0`):** Caps `otelcol.receiver.fluentforward` at `max_connections = 100` by default to reduce unbounded socket growth.
* **Agentic repo assets:** Tracks `.cursor/` and `skills/` alongside `integration-tests/` and `operations/`.
* **Packaging and operations (`packaging/`, `operations/`):** Ships Linux packages, Helm/Kubernetes assets, and Grafana mixin dashboards.
* **Security advisory status:** GitHub Security Advisories returns `[]` (`0` published GHSAs; track Grafana Labs external notices too).
* **Why Sharbh uses it as Interop:** Sharbh keeps Go telemetry collectors outside `srxd`, emits standard `OTLP`, and validates Alloy `syntax/` configs read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Src["OTLP / Prometheus / Logs"] --> Alloy["Grafana Alloy v1.23.0 (Apache-2.0)"]
    Alloy --> Back["Prometheus / Loki / Tempo / OTLP"]
    Cfg["Alloy syntax/ Config"] --> Srx["Sharbh srx-verify Config Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.23.0` (`2026-12-14`, pushed `2026-12-24`, `3,802` stars, `Apache-2.0`):** Disallowed `keep_alives_enabled = false` across eight `otelcol` HTTP server receivers/extensions, set `otelcol.receiver.fluentforward` `max_connections = 100` by default, and changed `alloy convert` flat HTTP client keep-alive keys.
* **Earlier releases:** `v1.23.0-rc.0` (`2026-12-10`) and `v1.22.1` (`2026-12-10`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/grafana/alloy`, `go 1.27.5`, `connectrpc.com/connect v1.20.0`, `automemlimit v1.0.0`, `IBM/sarama v1.50.3`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.cursor/`, `build-tools/`, `collector/`, `docs/`, `example/`, `extension/`, `flowcmd/`, `integration-tests/`, `internal/`, `operations/`, `packaging/`, `scripts/`, `skills/`, `syntax/`, `tools/`.
* **Configuration surface:** `.alloy` component graphs, `max_connections`, `otelcol.receiver.*`, `prometheus.scrape`, and `alloy convert`.
* **Keybindings:** None (CLI agent and local debug web view).

---

## Developer Workflow Analysis

1. **Remove `keep_alives_enabled = false`:** Update eight `otelcol` HTTP receiver blocks before moving to `v1.23.0+`.
2. **Verify `fluentforward` connection caps:** Confirm `max_connections = 100` matches ingress load without dropping bursts.
3. **Run `alloy validate` in CI:** Catch breaking `syntax/` shifts before fleet rollouts.
4. **Emit clean `OTLP` from Sharbh:** Keep `srx-telemetry` collector-agnostic so teams can choose Alloy, [OTel Collector](../otel-collector/README.md), or [Vector](../vector/README.md) (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,802` stars on `grafana/alloy` (`Apache-2.0`), release `v1.23.0`.
* **Pipeline throughput and agent RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs as of `2026-12-25`).
* **Bounded-connection hardening (`v1.23.0`):** `otelcol.receiver.fluentforward` introduces `max_connections = 100` default.
* **User pain points:** Frequent `otelcol` breaking config changes (`v1.23.0`), heavy Go dependency tree (hundreds of receivers), and proprietary `AGPL-3.0` backend ecosystem coupling when paired with Grafana stack backends.

---

## Architectural Trade-offs and Limitations

* **All-in-one collector convenience vs. large binary and config churn:** Unifies metrics, logs, traces, and profiles under one syntax, yet pulls large receiver dependency trees and introduces breaking config changes (`v1.23.0`).
* **External collector only:** Sharbh emits `OTLP` directly and never bundles Alloy inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` programmable collector (`3,802` stars, `v1.23.0`) combining OTel, Prometheus, and log shipping. | Large multi-cloud dependency tree (`go.mod`) increases binary size and rebuild cadence. |
| Expressive component DAG syntax, local debug UI, and `alloy convert` migration tooling. | Breaking `otelcol` config changes (`keep_alives_enabled`, `max_connections`) require upgrade audits. |

| Opportunities | Threats |
| :--- | :--- |
| Unified edge agent feeding [Prometheus](../prometheus/README.md), [Loki](../loki/README.md), [Tempo](../tempo/README.md), and [Grafana](../grafana/README.md). | Upstream [OpenTelemetry Collector](../otel-collector/README.md) and pure-Rust [Vector](../vector/README.md) offer simpler or leaner footprints. |
| Default `max_connections = 100` sets safer socket bounds out of the box. | Smaller community star base than [Fluent Bit](../fluent-bit/README.md) or [Vector](../vector/README.md). |

* **Strategic takeaway:** Keep Grafana Alloy strictly as external `Apache-2.0` `Interop`, feeding it standard `OTLP` from `srx-telemetry` without coupling to Alloy syntax.

---

## Competitive Positioning and TCO

| Dimension | Grafana Alloy (`v1.23.0`) | OTel Collector (`Interop`) | Vector (`Interop`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MPL-2.0` (external) | Clean-room `Apache-2.0` core |
| Language | Go (`1.27.5`) | Go | Rust | Pure Rust |
| Config format | Alloy HCL-like DAG | YAML | TOML/YAML/VRL | TOML + `OTLP` |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; syntax migrations and multi-receiver resource sizing drive maintenance cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Observability engineer:** Wants one collector binary replacing separate Prometheus, Promtail, and OTel agents.
* **SRE operator:** Wants safe default connection bounds (`max_connections = 100`) and visual pipeline debugging.
* **Platform team:** Wants declarative `alloy convert` migration paths across cluster fleets.
* **Switching costs and lock-in:** Low when emitting standard `OTLP`, moderate for Alloy `syntax/` component graphs; breaking `otelcol` config churn creates friction during upgrades.

---

## STRIDE Threat Model

| Category | Risk in Grafana Alloy (`v1.23.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated `otelcol` receivers | Enforce TLS/mTLS tokens on external endpoints |
| **Tampering** | Unreviewed `.alloy` pipeline edits | Track configs in Git PRs + `alloy validate` |
| **Repudiation** | Silent dropped spans/logs on backpressure | Monitor receiver drop metrics |
| **Information Disclosure** | Exposed debug UI port | Bind Alloy debug UI to loopback only |
| **Denial of Service** | Unlimited `fluentforward` sockets (`< v1.23.0`) | Use `v1.23.0+` (`max_connections = 100`) |
| **Elevation of Privilege** | Host log/proc mount over-grants | Restrict daemonset volume mounts read-only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Rejected `keep_alives_enabled = false` | Medium | High | Agent fails startup on `v1.23.0` | `alloy validate` / pod crash | Remove deprecated argument |
| `fluentforward` cap hits burst (`100`) | Medium | Medium | Dropped log connections | Receiver error metrics | Tune `max_connections` explicitly |
| Missing external Grafana advisory check | Low | Low | Unpatched receiver bug | Vendor release watch | Pin latest Go `1.27.5` release |
| Memory spike across large DAG | Medium | Low | Agent OOM kill | `automemlimit` metrics | Split heavy pipelines across pods |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Grafana-ecosystem and OpenTelemetry teams consolidating telemetry agents into one runtime. |
| **Positioning & Messaging** | Markets "OpenTelemetry Collector distribution with programmable pipelines" (`grafana.com/oss/alloy`, `v1.23.0`). |
| **Distribution & Acquisition Channels** | Distributed via `grafana/alloy` (`3,802` stars), Helm, Linux packages, and Grafana Cloud docs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); funnels users into Grafana Cloud (`Undisclosed` Alloy-only ARR). |
| **Sales Motion & Adoption Loop** | Open-source pull: replaces deprecated Promtail/Grafana Agent and feeds Grafana Cloud smoothly. |
| **Ecosystem, Partnerships & Moats** | Deep integration with Prometheus, Loki, Tempo, and Pyroscope ecosystems. |
| **Retention, Expansion & Risks** | `.alloy` pipeline configs retain fleets; upstream [OTel Collector](../otel-collector/README.md) and [Vector](../vector/README.md) remain strong alternatives. |

### Sharbh Counter-GTM Playbook

* **Standard `OTLP` neutrality:** Emit pure-Rust `OTLP` compatible with Alloy, [OTel Collector](../otel-collector/README.md), and [Vector](../vector/README.md).
* **Bounded-socket discipline:** Mirror `v1.23.0`'s `max_connections = 100` default across Sharbh listeners (`ADR-0008`).
* **Zero Go collector bloat:** Keep Alloy strictly outside developer host memory budgets (`srxd`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Grafana Alloy Effective Today

* Consolidates OpenTelemetry, Prometheus, and log-shipping pipelines behind one `Apache-2.0` programmable DAG (`v1.23.0`, `3,802` stars).

### 2. How Sharbh Outperforms or Uses It

* **Pure-Rust `OTLP` emitter:** Avoids Go collector binary weight on developer workstations (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).
* **Strict connection defaults:** Enforces bounded listener connection counts out of the box, mirroring Alloy `v1.23.0`'s `max_connections = 100`.
* **Read-only config audit:** Checks `keep_alives_enabled` removals and debug-UI binding inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping network receivers without a default `max_connections` cap (`< v1.23.0`).
* Pulling hundreds of cloud/database exporter SDKs into one monolithic agent binary.
* Breaking config schemas frequently across minor collector upgrades.

---

## Primary Sources

* [grafana/alloy Repository (Apache-2.0)](https://github.com/grafana/alloy)
* [Grafana Alloy Official Page](https://grafana.com/oss/alloy)
* [Grafana Alloy `v1.23.0` Release Notes](https://github.com/grafana/alloy/releases/tag/v1.23.0)
* [Grafana Alloy `go.mod`](https://github.com/grafana/alloy/blob/main/go.mod)

---

## Cross-References

* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [OpenTelemetry Operator Dossier](../opentelemetry-operator/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Loki Dossier](../loki/README.md)
* [Tempo Dossier](../tempo/README.md)
* [Grafana Dossier](../grafana/README.md)
* [Vector Dossier](../vector/README.md)
* [Fluent Bit Dossier](../fluent-bit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
