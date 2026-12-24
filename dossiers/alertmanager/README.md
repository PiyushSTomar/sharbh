# Alertmanager

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [prometheus/alertmanager](https://github.com/prometheus/alertmanager) *(`prometheus.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`) alert deduplication, grouping, silencing, and routing daemon (`alert/`, `api/`, `app/`, `cli/`, `cluster/`, `cmd/`, `config/`, `dispatch/`, `doc/`, `docs/`, `eventrecorder/`, `examples/`, `featurecontrol/`, `httpserver/`, `inhibit/`, `internal/`, `kafka/`, `labelset/`, `limit/`, `marker/`, `matcher/`, `nflog/`, `notify/`, `pkg/`, `proto/`, `provider/`, `scripts/`, `silence/`, `store/`, `template/`, `test/`, `timeinterval/`, `tracing/`, `ui/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Alertmanager** (`prometheus/alertmanager`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/alertmanager` | SPDX `Apache-2.0` | release `v0.35.1` | stars `8,766` | pushed `2026-12-19` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `alertmanager` server binary (`cmd/`) and `amtool` CLI (`cli/`) for silences, alerts, and config checks. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless alerting daemon with web UI. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Embedded web UI (`ui/`) for inspecting alerts, silences, and cluster status. |
| **Mobile** | None | Routes alerts externally to PagerDuty, Slack, email, or webhooks. |
| **Tablet** | Partial | Responsive browser status UI. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **HTTP idle-timeout fix (`v0.35.1`):** PR `#5744` raises the HTTP server idle timeout from `90s` to `6m` so it outlasts Prometheus's `5m` client idle timeout.
* **Connect-RPC + Protovalidate stack (`go.mod`):** Pulls `connectrpc.com/connect` (`v1.21.1`) and `buf.build/go/protovalidate` (`v1.4.1`).
* **CORS API v2 hazard (`GHSA-w5g2-x24w-p3fq`):** High-severity `2026-10-29` advisory exposes cross-origin reads, alert creation, and silence creation on API v2.
* **Gossip cluster mode (`cluster/`):** Coordinates silences and notification logs (`nflog/`) across HA replicas via mesh gossip.

---

## Core Concepts and Technical Mechanisms

* **Alert routing pipeline (`dispatch/`, `inhibit/`, `notify/`):** Deduplicates, groups, inhibits, and dispatches alerts from Prometheus, [Thanos](../thanos/README.md), and [Cortex](../cortex/README.md).
* **Silences and time intervals (`silence/`, `timeinterval/`):** Suppresses alerts declaratively during maintenance windows with `amtool` or API calls.
* **Notification log and HA mesh (`nflog/`, `cluster/`):** Gossips firing and notification state so HA clusters avoid duplicate paging.
* **Typed API and validation (`api/`, `proto/`, `go.mod`):** Adds `connectrpc.com/connect` (`v1.21.1`), `connectrpc.com/grpchealth` (`v1.5.0`), and `buf.build/go/protovalidate` (`v1.4.1`).
* **Memory limit awareness (`automemlimit`):** Pulls `KimMachineGun/automemlimit` (`v0.7.5`) for container-friendly Go GC limits.
* **Receiver integrations (`notify/`, `kafka/`):** Supports AWS SNS (`aws-sdk-go-v2/service/sns`), Kafka, Slack, PagerDuty, email, and generic webhooks.
* **HTTP keepalive alignment (`v0.35.1`, `#5744`):** Raises idle timeout from `90s` to `6m` to prevent failed alert POSTs after Prometheus `5m` keepalives.
* **Event recording and tracing (`eventrecorder/`, `tracing/`):** Emits structured telemetry spans and lifecycle records for alert pipelines.
* **API v2 CORS flaw (`GHSA-w5g2-x24w-p3fq`, `2026-10-29`):** High-severity advisory reports Alertmanager API v2 allows cross-origin reads, alert creation, and silence creation.
* **Stored XSS fix (`GHSA-v86x-5fm3-5p7j` / `CVE-2023-40577`):** High-severity `2023` advisory patched stored XSS via `/api/v1/alerts`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local alerts self-contained inside `srx-telemetry` and `srx-verify`, treating external Alertmanager instances strictly as optional `Apache-2.0` `Interop` targets behind authenticated reverse proxies (`srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Prom["Prometheus / Thanos / Cortex"] --> AM["Alertmanager v0.35.1 (Apache-2.0)"]
    AM --> Dest["Slack / PagerDuty / Webhook / SNS"]
    AM --> Srx["Sharbh srx-verify Config and CORS Audit"]
```

---

## Release Notes and Feature Evolution

* **`v0.35.1` (`2026-11-24`, pushed `2026-12-19`, `8,766` stars, `2,546` forks, `Apache-2.0`):** Raised HTTP server idle timeout from `90s` to `6m` (`#5744`) to outlast Prometheus's `5m` client idle timeout.
* **Previous release:** `v0.35.0` (`2026-11-09`) followed the `2026-10-29` API v2 CORS advisory (`GHSA-w5g2-x24w-p3fq`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/prometheus/alertmanager`, `go 1.26.0`, `connect v1.21.1`, `protovalidate v1.4.1`, `automemlimit v0.7.5`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `alert/`, `api/`, `app/`, `cli/`, `cluster/`, `cmd/`, `config/`, `dispatch/`, `eventrecorder/`, `httpserver/`, `inhibit/`, `kafka/`, `matcher/`, `nflog/`, `notify/`, `proto/`, `silence/`, `template/`, `timeinterval/`, `tracing/`, `ui/`.
* **Configuration surface:** YAML `alertmanager.yml` (`route`, `receivers`, `inhibit_rules`, `mute_time_intervals`), `amtool check-config`, and TLS/web config files.
* **Keybindings:** None (web UI and `amtool` CLI).

---

## Developer Workflow Analysis

1. **Pin `v0.35.1+`:** Prevent failed Prometheus alert POSTs (`#5744`) and keep API v2 behind authenticated ingress (`GHSA-w5g2-x24w-p3fq`).
2. **Never expose Alertmanager unauthenticated:** Restrict API v2/UI to private networks or authenticating proxies to block forged alerts and silences.
3. **Validate routing YAML in CI:** Run `amtool check-config` and audit template paths before deploy.
4. **Keep local Sharbh alerts native:** Avoid standing up a Go gossip cluster for single-machine ADE notifications (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,766` stars and `2,546` forks on `prometheus/alertmanager` (`Apache-2.0`), release `v0.35.1`.
* **Dispatch latency and daemon RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-w5g2-x24w-p3fq` (High, `2026-10-29`):** Alertmanager API v2 allows cross-origin reads, alert creation, and silence creation.
* **`GHSA-v86x-5fm3-5p7j` / `CVE-2023-40577` (High, `2023-08-23`):** Historical stored XSS via `/api/v1/alerts`; fixed upstream.
* **No built-in RBAC:** Relies on external reverse proxies or `web.config.file` basic auth/mTLS for access control.
* **User pain points:** Unauthenticated API/UI exposure, noisy routing-tree regexes, and subtle keepalive mismatch bugs (`#5744`).

---

## Architectural Trade-offs and Limitations

* **Focused alerting router vs. missing native authz:** Alertmanager handles grouping, inhibition, and HA deduplication superbly, yet ships minimal built-in authentication and relies on perimeter proxies.
* **External alerting target:** Sharbh never embeds Alertmanager inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated `Apache-2.0` alerting standard (`8,766` stars, `2,546` forks) tightly paired with Prometheus, Thanos, and Cortex. | API v2 CORS exposure (`GHSA-w5g2-x24w-p3fq`) and minimal built-in RBAC/authz. |
| Battle-tested grouping, inhibition, silences, HA gossip, and `v0.35.1` keepalive alignment (`#5744`). | Complex YAML route trees and template syntax (`text/template`) prone to subtle misconfiguration. |

| Opportunities | Threats |
| :--- | :--- |
| Cleanly consumes alerts from any `Apache-2.0` metrics backend (`Prometheus`, `Thanos`, `Cortex`). | SaaS incident-response platforms consolidate alert routing, on-call, and UI directly. |
| Connect-RPC and `protovalidate` improve typed API reliability. | Exposure without auth proxies invites forged silence attacks. |

* **Strategic takeaway:** Model Alertmanager strictly as external `Apache-2.0` `Interop` alerting infrastructure audited for auth and CORS posture inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Alertmanager (`v0.35.1`) | Prometheus (`v3.17.0`) | Sharbh Notify (`srx-telemetry`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Alert routing, silence, HA dedup | Metrics scraping & TSDB | Local ADE diagnostics/status |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Built-in RBAC | Minimal (proxy req.) | Minimal | `Cedar` policies (`srx-policy`) |

* **Operational TCO:** `$0` OSS license cost; receiver integrations and HA proxy auth maintenance dominate cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE operator:** Wants deduplicated, grouped paging alerts with maintenance silences across HA replicas.
* **Platform engineer:** Wants declarative `alertmanager.yml` routing shared across Prometheus, Thanos, and Cortex.
* **Security engineer:** Wants API v2 locked down against cross-origin reads and forged silences (`GHSA-w5g2-x24w-p3fq`).
* **Switching costs and lock-in:** Low to moderate; YAML routing trees and Go notification templates create mild migration friction, while churn triggers include incident-management consolidation or missing built-in RBAC.

---

## STRIDE Threat Model

| Category | Risk in Alertmanager (`v0.35.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Cross-origin alert/silence forgery (`GHSA-w5g2-x24w-p3fq`) | Require authenticating proxy + strict CORS |
| **Tampering** | Unauthorized silence hides real outage | Gate `/api/v2/silences` behind RBAC |
| **Repudiation** | Unattributed silence creation | Audit silences via external proxy logs |
| **Information Disclosure** | Cross-origin reads leak alert metadata | Block unauthenticated browser access |
| **Denial of Service** | `90s`/`5m` timeout mismatch drops POSTs (`< v0.35.1`) | Require `v0.35.1+` (`#5744`) |
| **Elevation of Privilege** | Historical XSS (`/api/v1/alerts`) | Keep `v0.35.1+` and isolate UI origin |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Forged silence hides outage (`GHSA-w5g2-x24w-p3fq`) | Critical | Medium | Blind incident response | Auth/CORS audit | Lock API v2 behind auth; remove CORS |
| Keepalive mismatch drops POSTs (`< v0.35.1`) | High | High | Missed alert delivery | Alert send-failure metric | Upgrade to `v0.35.1+` (`#5744`) |
| Bad YAML route drops receiver | High | Medium | Silent unpaged alerts | `amtool check-config` | Fix route PR; add dead-man alert |
| HA gossip split causes duplicate pages | Low | Medium | Pager fatigue | Cluster peer count alert | Restore gossip mesh connectivity |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Every Prometheus, Thanos, and Cortex user routing production infrastructure alerts. |
| **Positioning & Messaging** | Markets "Prometheus Alertmanager" (`prometheus.io`, `v0.35.1`) under CNCF `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/alertmanager` (`8,766` stars), kube-prometheus-stack, and CNCF ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Bundled pull: teams deploy Alertmanager automatically alongside Prometheus monitoring stacks. |
| **Ecosystem, Partnerships & Moats** | Default CNCF standard, broad receiver support, and `2,546` community forks. |
| **Retention, Expansion & Risks** | Routing templates anchor usage; SaaS on-call tools replace custom notification pipelines. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Audit `alertmanager.yml` and API v2 CORS posture read-only inside `srx-verify`.
* **Zero-lock-in land-and-expand path:** Keep Sharbh notifications local and self-contained without requiring Alertmanager.
* **Boundary messaging:** Require `v0.35.1+` (`#5744`), restrict API v2 CORS (`GHSA-w5g2-x24w-p3fq`), and keep Go daemons outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Alertmanager Effective Today

* Leads CNCF `Apache-2.0` alert grouping, inhibition, and HA deduplication (`8,766` stars, `v0.35.1`).

### 2. How Sharbh Outperforms or Uses It

* **Fail-closed CORS and auth posture:** Sharbh enforces explicit auth and strict origin rules on every local HTTP/RPC endpoint, avoiding `GHSA-w5g2-x24w-p3fq` (`srx-policy`, `srxd`, `ADR-0008`).
* **Config auditing:** `srx-verify` checks `alertmanager.yml` syntax, `v0.35.1+` floors, and proxy exposure.
* **Zero gossip weight:** Keeps single-machine ADE alerts free of external mesh daemons.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing cross-origin read/write alert and silence endpoints without mandatory auth (`GHSA-w5g2-x24w-p3fq`).
* Setting server idle timeouts shorter than upstream client keepalives (`#5744`).
* Shipping mutation APIs without built-in role-based authorization.

---

## Primary Sources

* [prometheus/alertmanager Repository (Apache-2.0)](https://github.com/prometheus/alertmanager)
* [Prometheus Official Website](https://prometheus.io)
* [Alertmanager `v0.35.1` Release Notes](https://github.com/prometheus/alertmanager/releases/tag/v0.35.1)
* [GHSA-w5g2-x24w-p3fq (API v2 CORS Read/Write)](https://github.com/prometheus/alertmanager/security/advisories/GHSA-w5g2-x24w-p3fq)
* [GHSA-v86x-5fm3-5p7j (`CVE-2023-40577`)](https://github.com/prometheus/alertmanager/security/advisories/GHSA-v86x-5fm3-5p7j)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Thanos Dossier](../thanos/README.md)
* [Cortex Dossier](../cortex/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
