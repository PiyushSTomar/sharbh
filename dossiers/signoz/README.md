# SigNoz

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [SigNoz/signoz](https://github.com/SigNoz/signoz) *(`signoz.io`)*
* **Access & License:** Split: **`MIT`** core / **Proprietary** `ee/LICENSE` (`ee/`, `cmd/enterprise/`)
* **Language / Stack:** **Go** / **TypeScript** (`frontend/`) + **ClickHouse** + **MCP** OpenTelemetry-native observability platform (`.claude/`, `.devenv/`, `.github/`, `.versions/`, `.vscode/`, `cmd/`, `conf/`, `deploy/`, `docs/`, `ee/`, `frontend/`, `grammar/`, `pkg/`, `scripts/`, `templates/`, `tests/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **SigNoz** (`SigNoz/signoz`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SigNoz/signoz` | SPDX `NOASSERTION` | release `v0.157.2` | stars `32,896` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Go server binaries (`cmd/`), SQL migrations, and Helm/Docker deployment scripts (`deploy/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Browser-based observability platform. |
| **IDE** | Partial | Ships `.claude/`, `.vscode/`, and **SigNoz MCP** integration for AI agents. |
| **Web** | Full | TypeScript APM, distributed tracing, logs, metrics, and alert dashboard (`frontend/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive browser console; desktop-oriented UX. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Split proprietary EE license (`LICENSE`, `ee/LICENSE`):** All code under `ee/` and `cmd/enterprise/` requires a paid SigNoz Enterprise subscription (`hello@signoz.io`); remaining code uses `MIT`.
* **No `SigNoz/signoz-otel-collector` redirect:** Collector fork remains a separate repository on GitHub.
* **Agentic observability surface:** Upstream markets **SigNoz MCP** plus a native AI teammate inside commercial SigNoz Cloud.
* **Rapid patch cadence:** `v0.157.2` (`2026-12-23`) followed `v0.157.1` (`2026-12-23`) on the same day.

---

## Core Concepts and Technical Mechanisms

* **OpenTelemetry-native LMT platform (`pkg/`, `frontend/`):** Stores logs, metrics, and traces unified inside ClickHouse behind Go query services and a TypeScript UI.
* **Split proprietary EE boundary (`ee/LICENSE`):** Production use of `ee/` and `cmd/enterprise/` requires a commercial subscription assigning modification rights back to SigNoz Inc.
* **SigNoz MCP integration:** Exposes observability querying to coding agents alongside commercial SigNoz Cloud AI workflows.
* **Auth redirect validation (`v0.157.2`, `#14064`):** Adds `authtypes` validation for auth client redirect URIs.
* **Log pipeline migration fix (`v0.157.2`, `#14165`):** Preserves telemetry selectors during `sqlmigration` upgrades.
* **Critical SSRF advisory (`GHSA-6h9w-5w6x-28w4` / `CVE-2026-155144`, `2026-12-17`):** Critical authenticated server-side request forgery via SigNoz notification channels.
* **Five ClickHouse SQLi advisories (`2026-09`–`2026-12`):** High-severity injections hit `v3`/`v4` query-range/autocomplete (`CVE-2026-155143`), Kafka messaging-queues (`CVE-2026-154484`), `v1` rule-history (`CVE-2026-57955`), `v5` querier field keys (`CVE-2026-93426`), and trace-funnel (`CVE-2026-93292`).
* **Pre-auth JWT forgery (`GHSA-c26w-g4j8-39m2` / `CVE-2026-97055`, `2026-09-23`):** High-severity advisory reports pre-auth session token forgery via an empty default JWT signing secret.
* **Session expiration flaw (`GHSA-xrgp-3fq4-xg83` / `CVE-2026-97056`, `2026-09-23`):** Medium-severity advisory reports insufficient session expiration after password reset or user deletion.
* **Clean-room boundary:** Zero SigNoz code, `ee/` directories, grammars, or schemas enter Sharbh.
* **Why Sharbh disqualifies it:** Sharbh excludes SigNoz due to its **split proprietary EE license (`ee/LICENSE`)** (`ADR-0008`), routing open `OTLP` observability `Interop` to pure `Apache-2.0` [OpenTelemetry Collector](../otel-collector/README.md), [Jaeger](../jaeger/README.md), and [ClickHouse](../clickhouse/README.md).

```mermaid
flowchart LR
    OTel["OTLP Telemetry"] --> SZ["SigNoz v0.157.2 (Split MIT / Proprietary ee/)"]
    SZ --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-telemetry (OTLP)"] --> Alt["OTel Collector + Jaeger + ClickHouse (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v0.157.2` (`2026-12-23`, pushed `2026-12-24`, `32,896` stars, `2,678` forks, split `MIT`/EE):** Validated auth client redirect URIs (`#14064`) and preserved telemetry selectors in log pipeline migration (`#14165`).
* **Rapid `v0.157.x` cadence:** Followed `v0.157.1` (`2026-12-23`) and the `2026-12-16`/`17` SSRF and SQLi advisories.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifests:** `LICENSE` (split map), `ee/LICENSE` (proprietary Enterprise Terms for `ee/` and `cmd/enterprise/`).
* **Repository layout:** `.claude/`, `.devenv/`, `.github/`, `.versions/`, `.vscode/`, `cmd/`, `conf/`, `deploy/`, `docs/`, `ee/`, `frontend/`, `grammar/`, `pkg/`, `scripts/`, `templates/`, `tests/`.
* **Configuration surface:** Helm/Docker configs, ClickHouse schema migrations, notification channels, and MCP settings (documented for exclusion review only).
* **Keybindings:** Browser dashboard shortcuts only.

---

## Developer Workflow Analysis

1. **Enforce split-license exclusion:** Do not copy SigNoz code, `ee/`, `cmd/enterprise/`, or query grammars into Sharbh.
2. **Route open `OTLP` `Interop` elsewhere:** Use `Apache-2.0` [OpenTelemetry Collector](../otel-collector/README.md), [Jaeger](../jaeger/README.md), and [ClickHouse](../clickhouse/README.md) (`ADR-0008`).
3. **Never ship empty default signing secrets:** Learn from `CVE-2026-97055` by failing startup closed when secrets are unset.
4. **Always parameterize analytical SQL:** Learn from five ClickHouse SQLi CVEs by banning string interpolation of field keys or filter values.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `32,896` stars and `2,678` forks on `SigNoz/signoz` (split `MIT`/EE), release `v0.157.2`.
* **ClickHouse storage footprint and query latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-6h9w-5w6x-28w4` / `CVE-2026-155144` (Critical, `2026-12-17`):** Authenticated SSRF via notification channels.
* **`GHSA-f942-xx3j-q8vj` / `CVE-2026-155143` (High, `2026-12-17`):** ClickHouse SQLi in legacy `v3`/`v4` query-range and `v3` autocomplete.
* **`GHSA-gj55-r5x2-926r` / `CVE-2026-154484` (High, `2026-12-16`):** ClickHouse SQLi in legacy Kafka messaging-queues endpoints.
* **`GHSA-3xvg-5v9f-gqwm` / `CVE-2026-57955` (High, `2026-10-23`):** ClickHouse SQLi in `v1` rule-history endpoints.
* **`GHSA-c26w-g4j8-39m2` / `CVE-2026-97055` (High, `2026-09-23`):** Pre-auth session token forgery via empty default JWT signing secret.
* **`GHSA-q3h7-gpc9-2rxc` / `CVE-2026-93426` (High, `2026-09-17`):** ClickHouse SQLi via `v5` querier field key names.
* **`GHSA-w5pf-xwjh-vr5v` / `CVE-2026-93292` (High, `2026-09-17`):** ClickHouse SQLi in trace-funnel analytics endpoints.
* **`GHSA-xrgp-3fq4-xg83` / `CVE-2026-97056` (Medium, `2026-09-23`):** Insufficient session expiration after password reset and user deletion.
* **User pain points:** Five recurring ClickHouse SQLi CVEs in three months, empty default JWT secret, proprietary `ee/` split inside the main repo, and heavy ClickHouse cluster ops.

---

## Architectural Trade-offs and Limitations

* **All-in-one OTel UI vs. split EE & SQLi surface:** SigNoz unifies traces, metrics, and logs over ClickHouse, yet mixes proprietary `ee/` code inside its repo and suffered repeated SQLi/SSRF/JWT flaws in `2026`.
* **Open-protocol `Interop`:** Sharbh emits standard `OTLP` and avoids coupling to proprietary-EE dashboards.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast-growing OTel-native APM (`32,896` stars, `2,678` forks) combining logs, metrics, traces, and SigNoz MCP over ClickHouse. | **Split proprietary EE tree** (`ee/LICENSE`) disqualifies Sharbh code, schema, or runtime reuse. |
| Unified UI eliminates stitching separate Prometheus, Jaeger, and Loki tools together. | Repeated `2026` advisories: 1 Critical SSRF + 5 ClickHouse SQLi + pre-auth empty JWT secret forgery. |

| Opportunities | Threats |
| :--- | :--- |
| Strong observability UX benchmarks future clean-room Sharbh telemetry panes. | Pure `Apache-2.0` [OpenTelemetry Collector](../otel-collector/README.md) + [Jaeger](../jaeger/README.md) + [ClickHouse](../clickhouse/README.md) avoid proprietary EE splits. |
| Native `OTLP` keeps developers portable across backends. | Security-sensitive teams pause adoption during repeated SQLi waves. |

* **Strategic takeaway:** Keep SigNoz strictly `Disqualified` due to its split proprietary `ee/` license and route `OTLP` `Interop` to pure `Apache-2.0` components.

---

## Competitive Positioning and TCO

| Dimension | SigNoz (`v0.157.2`) | Jaeger (`v2.23.0`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- |
| Primary license | Split `MIT` / EE (`Disqualified`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | All-in-one OTel APM + MCP | Distributed tracing + MCP | Local bounded `/metrics` + OTLP |
| Pricing / cost | `$0` OSS (EE per-seat) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Heavy ClickHouse stack | Supported | Fail-closed local-first default |
| Security trend (`2026`) | 1 Crit SSRF + 5 SQLi + JWT | Active CNCF patching | Fail-closed pure Rust |

* **Operational TCO:** Proprietary EE seats, ClickHouse sizing, and intensive security patching raise TCO relative to lean `Apache-2.0` `OTLP` stacks.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Engineering team:** Wants unified logs, metrics, and traces on OpenTelemetry without Datadog seat bills.
* **SRE operator:** Wants fast trace/log correlation backed by ClickHouse and AI/MCP querying.
* **Security / compliance team:** Blocks proprietary `ee/` trees and flags repeated SQLi/SSRF/JWT flaws.
* **Switching costs and lock-in:** Low for `OTLP` instrumented apps, high for custom dashboards, alert rules, and ClickHouse retention; churn triggers include split-license bans and `2026` SQLi velocity.

---

## STRIDE Threat Model

| Category | Risk in SigNoz (`v0.157.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Empty default JWT secret (`CVE-2026-97055`) | Fail startup closed if secret is empty |
| **Tampering** | 5 ClickHouse SQLi flaws (`2026-09`–`12`) | Parameterize every query; ban raw interp |
| **Repudiation** | Stale sessions after reset/delete (`CVE-2026-97056`) | Revoke tokens immediately on identity change |
| **Information Disclosure** | Critical notification SSRF (`CVE-2026-155144`) | Block outbound SSRF in `srx-policy` |
| **Denial of Service** | Unbounded ClickHouse analytical scans | Cap query timeouts and row budgets |
| **Elevation of Privilege** | Split EE license boundary confusion | Zero SigNoz code/templates in Sharbh |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Pre-auth JWT forgery (`CVE-2026-97055`) | Critical | High | Full auth takeover if secret empty | Startup secret gate | Set random secret; rotate sessions |
| Notification SSRF (`CVE-2026-155144`) | Critical | Medium | Internal metadata/network probe | Egress policy audit | Patch + allowlist webhook URLs |
| ClickHouse SQLi (`5` CVEs) | High | High | Cross-tenant telemetry read | Query-builder audit | Replace string concat with params |
| Proprietary `ee/` contamination | High | Low | Legal/commercial breach | `cargo xtask` check | Remove copied files immediately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Growth startups and enterprises replacing expensive SaaS APM (Datadog/New Relic) with self-hosted or cloud OTel. |
| **Positioning & Messaging** | Markets "open-source, OpenTelemetry-native observability platform for your team and their AI agents" (`signoz.io`). |
| **Distribution & Acquisition Channels** | Distributed via `SigNoz/signoz` (`32,896` stars), Helm/Docker, SigNoz MCP, and SigNoz Cloud. |
| **Pricing, Packaging & Monetization** | Open-core `MIT` + paid proprietary `ee/` and usage-based SigNoz Cloud (`Undisclosed` ARR). |
| **Sales Motion & Adoption Loop** | Cost-displacement pull: engineers escape Datadog bills with self-hosted SigNoz, then convert to Cloud/EE. |
| **Ecosystem, Partnerships & Moats** | Massive `32,896`-star OTel brand, ClickHouse performance, and early MCP positioning. |
| **Retention, Expansion & Risks** | Dashboards and alert history anchor teams; `2026` SQLi wave and `ee/` split test enterprise trust. |

### Sharbh Counter-GTM Playbook

* **Unencumbered `Apache-2.0` `OTLP` stack:** Recommend [OpenTelemetry Collector](../otel-collector/README.md), [Jaeger](../jaeger/README.md), and [ClickHouse](../clickhouse/README.md).
* **Parameterized, fail-closed security:** Never ship empty default secrets (`CVE-2026-97055`) or interpolated SQL queries (`srx-verify`, `ADR-0008`).
* **Clean-room boundary:** Zero SigNoz code, `ee/`, or schemas enter Sharbh.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SigNoz Effective Today

* Unifies OpenTelemetry logs, metrics, traces, and MCP querying (`32,896` stars, `v0.157.2`) over ClickHouse.

### 2. How Sharbh Outperforms or Uses It

* **Zero proprietary `ee/` exposure:** Excludes split `MIT`/`ee/LICENSE` repositories completely (`srx-telemetry`, `srx-policy`, `ADR-0008`).
* **Fail-closed secrets and parameterized SQL:** Prevents both `CVE-2026-97055` and ClickHouse SQLi patterns by construction.
* **Lightweight local telemetry:** Stores local spans cleanly inside embedded SQLite without requiring ClickHouse locally.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing proprietary Enterprise directories (`ee/`, `cmd/enterprise/`) inside an OSS repository.
* Interpolating untrusted query field names directly into ClickHouse SQL (five `2026` CVEs).
* Allowing startup with an empty default JWT signing secret (`CVE-2026-97055`).

---

## Primary Sources

* [SigNoz/signoz Repository (Split MIT / Proprietary ee/)](https://github.com/SigNoz/signoz)
* [SigNoz Official Website](https://signoz.io)
* [SigNoz `v0.157.2` Release Notes](https://github.com/SigNoz/signoz/releases/tag/v0.157.2)
* [SigNoz Enterprise License (`ee/LICENSE`)](https://github.com/SigNoz/signoz/blob/main/ee/LICENSE)
* [GHSA-6h9w-5w6x-28w4 (`CVE-2026-155144` SSRF)](https://github.com/SigNoz/signoz/security/advisories/GHSA-6h9w-5w6x-28w4)
* [GHSA-f942-xx3j-q8vj (`CVE-2026-155143` SQLi)](https://github.com/SigNoz/signoz/security/advisories/GHSA-f942-xx3j-q8vj)
* [GHSA-gj55-r5x2-926r (`CVE-2026-154484` SQLi)](https://github.com/SigNoz/signoz/security/advisories/GHSA-gj55-r5x2-926r)
* [GHSA-c26w-g4j8-39m2 (`CVE-2026-97055` Empty JWT Secret)](https://github.com/SigNoz/signoz/security/advisories/GHSA-c26w-g4j8-39m2)
* [GHSA-q3h7-gpc9-2rxc (`CVE-2026-93426` SQLi)](https://github.com/SigNoz/signoz/security/advisories/GHSA-q3h7-gpc9-2rxc)
* [GHSA-w5pf-xwjh-vr5v (`CVE-2026-93292` SQLi)](https://github.com/SigNoz/signoz/security/advisories/GHSA-w5pf-xwjh-vr5v)
* [GHSA-xrgp-3fq4-xg83 (`CVE-2026-97056` Session Expiry)](https://github.com/SigNoz/signoz/security/advisories/GHSA-xrgp-3fq4-xg83)

---

## Cross-References

* [ClickHouse Dossier](../clickhouse/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [Jaeger Dossier](../jaeger/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
