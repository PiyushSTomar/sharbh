# HyperDX (ClickStack)

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ClickHouse/ClickStack](https://github.com/ClickHouse/ClickStack) *(`clickhouse.com/clickstack`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`)
* **Language / Stack:** **TypeScript** observability platform on **ClickHouse** and **OpenTelemetry** (`packages/`, `proxy/`, `docker/`, `docs/`, `scripts/`, `smoke-tests/`, `agent_docs/`, `brand/`, `MCP.md`, `.mcp.json`, `AGENTS.md`, `CLAUDE.md`, `SECURITY.md`, `DEPLOY.md`, `LOCAL.md`, `nx.json`, `knip.json`, `oxlint/`, `docker-compose.yml`, `package.json`, `yarn.lock`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **HyperDX / ClickStack** (`ClickHouse/ClickStack`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ClickHouse/ClickStack` | SPDX `MIT` | release `@hyperdx/app@2.49.0` | stars `10,184` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@hyperdx/cli@0.9.3` plus Docker Compose deployment scripts (`DEPLOY.md`, `LOCAL.md`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Multi-container web observability application. |
| **IDE** | Partial | Ships `MCP.md`, `.mcp.json`, `agent_docs/`, `AGENTS.md`, `CLAUDE.md`, `.claude/`, and `.cursor/`. |
| **Web** | Full | `@hyperdx/app@2.49.0` unifies logs, metrics, traces, errors, and session replays. |
| **Mobile** | None | No mobile operator app. |
| **Tablet** | Partial | Responsive browser viewing. |
| **TV** | Partial | Shareable dashboards suit monitoring displays. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `hyperdxio/hyperdx` redirects on GitHub to `ClickHouse/ClickStack`.
* **Verified repository scale:** `10,184` stars, `551` forks, and `142` open issues on `ClickHouse/ClickStack`.
* **Built-in MCP support:** Repository root ships `MCP.md`, `.mcp.json`, and `agent_docs/` for AI assistant observability queries.
* **Package version suite:** Publishes `@hyperdx/app@2.49.0`, `@hyperdx/api@2.49.0`, `@hyperdx/otel-collector@2.49.0`, `@hyperdx/common-utils@0.38.0`, and `@hyperdx/cli@0.9.3`.

---

## Core Concepts and Technical Mechanisms

* **Unified ClickHouse + OTel stack (`packages/`, `docker/`):** Correlates session replays, logs, metrics, traces, and errors inside one `MIT` platform powered by ClickHouse.
* **OpenTelemetry collector package (`@hyperdx/otel-collector@2.49.0`):** Ingests standard **`OTLP`** telemetry without proprietary agent lock-in.
* **Application & API packages (`@hyperdx/app@2.49.0`, `@hyperdx/api@2.49.0`):** Serves search, trace waterfalls, alerts, and dashboard queries.
* **CLI package (`@hyperdx/cli@0.9.3`):** Automates developer tooling and stack interaction workflows.
* **MCP server integration (`MCP.md`, `.mcp.json`):** Lets AI coding agents query logs and traces directly; gate read-only via `srx-mcp` and `srx-policy`.
* **Reverse proxy layer (`proxy/`):** Routes HTTP ingestion and UI endpoints cleanly inside containerized deployments.
* **Monorepo & lint setup (`nx.json`, `knip.json`, `oxlint/`, `tsconfig.base.json`):** Coordinates TypeScript packages, dead-code checks, and formatting (`.oxfmtrc.json`, `.oxlintrc.json`).
* **Smoke tests & Compose profiles (`smoke-tests/`, `docker-compose.yml`, `docker-compose.ci.yml`, `docker-compose.dev.yml`):** Verifies end-to-end ingestion and query paths.
* **Agent documentation (`agent_docs/`, `AGENTS.md`, `CLAUDE.md`, `.opencode/`):** Supplies structured engineering guidance for automated tools.
* **Security & deploy docs (`SECURITY.md`, `DEPLOY.md`, `LOCAL.md`, `CHANGELOG.md`):** Documents self-hosted setup, upgrades, and vulnerability reporting.
* **Why Sharbh uses it as Interop:** Sharbh prefers permissive **`MIT`** **`ClickStack`/`HyperDX`** over `AGPL-3.0` `OpenObserve` and `FSL-1.1` `Sentry`; `srx-telemetry` emits scrubbed **`OTLP`**, `srx-mcp` gates `MCP.md` read-only, and `srx-vault` protects ClickHouse credentials (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-telemetry"] --> OTel["@hyperdx/otel-collector (OTLP)"]
    OTel --> CH["ClickHouse Storage (srx-vault Creds)"]
    CH --> API["@hyperdx/api + app (MIT)"]
    Agent["Sharbh / srx-mcp"] --> MCP["MCP.md Endpoint (Read-Only)"]
    MCP --> API
```

---

## Release Notes and Feature Evolution

* **`@hyperdx/app@2.49.0` (`2026-12-14`, pushed `2026-12-24`, `10,184` stars, `MIT`):** Co-released with `@hyperdx/api@2.49.0`, `@hyperdx/otel-collector@2.49.0`, `@hyperdx/common-utils@0.38.0`, and `@hyperdx/cli@0.9.3`.
* **ClickHouse acquisition integration:** Canonical repository lives under `ClickHouse/ClickStack` (`clickhouse.com/clickstack`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace & deploy files:** `docker-compose.yml`, `DEPLOY.md`, `LOCAL.md`, `nx.json`, `package.json`, `yarn.lock`, and `MCP.md`.
* **Trust scope:** Enforce auth on `@hyperdx/otel-collector` and `@hyperdx/api`, store ClickHouse creds inside `srx-vault`, and keep `MCP.md` read-only.
* **Keybindings:** Browser log/trace explorer shortcuts inside `@hyperdx/app`.

---

## Developer Workflow Analysis

1. **Launch stack externally:** Deploy `ClickStack` (`docker-compose.yml` or Kubernetes) with auth enabled and ClickHouse creds stored in `srx-vault`.
2. **Emit scrubbed `OTLP`:** Configure `srx-telemetry` to export traces, metrics, and errors over TLS **`OTLP`** to `@hyperdx/otel-collector`.
3. **Gate MCP read-only:** Expose `MCP.md` queries to Sharbh agents strictly through `srx-mcp` and `srx-policy`.
4. **Keep local core lean:** Leave ClickHouse and Node/TypeScript observability stacks outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,184` stars, `551` forks, and `142` open issues on `ClickHouse/ClickStack` (`MIT`).
* **ClickHouse ingestion throughput and stack RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md` and NVD for current CVEs (no CVEs invented).
* **MCP & replay exposure:** Unscoped MCP endpoints or unredacted session replays risk exposing sensitive tokens or user inputs to AI agents and operators.
* **User pain points:** Multi-container deployment overhead (ClickHouse + OTel Collector + Mongo/API + UI) and disk sizing for high-volume trace/replay retention.

---

## Architectural Trade-offs and Limitations

* **Permissive `MIT` `OTLP` + ClickHouse power vs. multi-container ops:** Open `MIT` license and native `MCP.md` beat `AGPL-3.0` `OpenObserve` and `FSL-1.1` `Sentry`, yet running ClickHouse + Collector + App requires real server resources.
* **External observability target:** Sharbh keeps `ClickStack` strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`MIT`** license (`10,184` stars, `2.49.0`) backed by ClickHouse. | Multi-container stack footprint (ClickHouse + OTel Collector + App). |
| Native `OTLP`, unified logs/metrics/traces/replays, and built-in `MCP.md`. | Unredacted replays or open MCP endpoints widen sensitive-data risk. |

| Opportunities | Threats |
| :--- | :--- |
| Preferred `MIT` backend for Sharbh `srx-telemetry` `OTLP` and `srx-mcp`. | Managed SaaS platforms (`Datadog`, `Sentry`) compete on zero-ops convenience. |
| ClickHouse backing accelerates high-cardinality analytics adoption. | Overbroad agent MCP queries risk exposing production PII logs. |

* **Strategic takeaway:** Route Sharbh `OTLP` telemetry and read-only observability MCP queries to **`MIT`** **`ClickStack`/`HyperDX`** over `AGPL-3.0` `OpenObserve` and `FSL-1.1` `Sentry`.

---

## Competitive Positioning and TCO

| Dimension | HyperDX / ClickStack (`2.49.0`) | OpenObserve (`v1.3.0`) | Sentry (`api@4.14.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `MIT` | `AGPL-3.0` (`Disqualified`) | `FSL-1.1-Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | OTel + ClickHouse stack | Single-binary observability | Error tracking & APM | Multi-surface Rust ADE |
| MCP native | `MCP.md` / `.mcp.json` | No | `.mcp.json` internal | First-class MCP Apps |
| Pricing / cost | `$0` OSS (`MIT`) | `$0` AGPL / paid EE | `FSL` / paid SaaS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund ClickHouse storage/compute, OTel Collector nodes, and optional ClickHouse Cloud managed tiers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE engineer:** Wants unified `OTLP` logs, traces, metrics, and replays stored fast inside ClickHouse under **`MIT`**.
* **AI agent developer:** Wants `MCP.md` endpoints so coding agents diagnose production regressions quickly.
* **Security operator:** Wants scrubbed telemetry, private ClickHouse creds (`srx-vault`), and read-only MCP scopes.
* **Switching costs and lock-in:** Low for `OTLP` ingestion; moderate for saved dashboards, alert rules, and ClickHouse table tuning.

---

## STRIDE Threat Model

| Category | Risk in ClickStack (`2.49.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Exposed ClickHouse or API credentials | Store creds strictly in `srx-vault`; enforce TLS |
| **Tampering** | Unauthenticated `OTLP` ingestion spam | Authenticate collector endpoints and rate-limit |
| **Repudiation** | Unlogged MCP observability queries | Audit MCP calls in `srx-telemetry` |
| **Information Disclosure** | Session replays / logs leak PII or tokens | Scrub locally before export; gate MCP read-only |
| **Denial of Service** | Heavy SQL/log searches stall ClickHouse | Apply query timeouts and retention TTLs |
| **Elevation of Privilege** | Overbroad API keys grant admin deletes | Scope read-only keys via `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| PII/secret leaked in logs or replays | Critical | Medium | Sensitive data exposure | Client-side scrubber audit | Rotate secrets; tighten replay masking |
| Exposed unauth `MCP.md` or API port | High | Medium | Production log disclosure | Endpoint auth probe | Enforce auth + private subnet + read-only |
| ClickHouse disk exhaustion | Medium | High | Dropped `OTLP` ingestion | Disk quota telemetry | Shorten TTLs and prune old partitions |
| Collector/app version mismatch | Medium | Low | Parse or schema errors | Release pin check | Align `@hyperdx/*@2.49.0` suite |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps, SRE, and product teams adopting open-source `OTLP` + ClickHouse observability. |
| **Positioning & Messaging** | Markets "Resolve production issues, fast" with ClickHouse + OpenTelemetry (`clickhouse.com/clickstack`). |
| **Distribution & Acquisition Channels** | Distributed via `ClickHouse/ClickStack` (`10,184` stars), npm/Docker, and ClickHouse Cloud. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); ClickHouse Cloud commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open `MIT` ClickStack quickstarts convert high-scale users to managed ClickHouse Cloud. |
| **Ecosystem, Partnerships & Moats** | ClickHouse backing, pure `MIT` license, native `OTLP`, and built-in `MCP.md`. |
| **Retention, Expansion & Risks** | Stored telemetry and alerts retain orgs; heavy ops drive managed cloud migration. |

### Sharbh Counter-GTM Playbook

* **Zero proprietary telemetry lock-in:** Emit pure **`OTLP`** from `srx-telemetry` so `ClickStack` stays cleanly swappable (`ADR-0008`).
* **Read-only MCP discipline:** Restrict observability MCP tools to read-only scopes via `srx-policy`.
* **Light local daemon:** Keep `srxd` pure Rust without embedding ClickHouse or Node stacks.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes HyperDX / ClickStack Effective Today

* Offers a permissive **`MIT`** observability suite (`10,184` stars, `2.49.0`) uniting ClickHouse, `OTLP`, logs/metrics/traces/replays, and `MCP.md`.

### 2. How Sharbh Outperforms or Uses It

* **Preferred `OTLP` & MCP target:** Exports scrubbed **`OTLP`** from `srx-telemetry` and gates `MCP.md` read-only via `srx-mcp` and `srx-policy` (`ADR-0008`).
* **Vaulted backend secrets:** Protects ClickHouse and collector keys inside `srx-vault`.
* **Pure-Rust core:** Avoids embedding ClickHouse or TypeScript runtimes inside `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring multi-container ClickHouse + Collector + App stacks for local developer diagnostics.
* Exposing unredacted session replays or raw secrets inside shared log indexes.
* Granting overly broad API/MCP query scopes by default.

---

## Primary Sources

* [ClickHouse/ClickStack Repository (MIT)](https://github.com/ClickHouse/ClickStack)
* [ClickStack Official Site](https://clickhouse.com/clickstack)
* [ClickStack `@hyperdx/app@2.49.0` Release](https://github.com/ClickHouse/ClickStack/releases/tag/%40hyperdx%2Fapp%402.49.0)
* [ClickStack `MCP.md`](https://github.com/ClickHouse/ClickStack/blob/main/MCP.md)
* [ClickStack `SECURITY.md`](https://github.com/ClickHouse/ClickStack/blob/main/SECURITY.md)

---

## Cross-References

* [OpenObserve Dossier](../openobserve/README.md)
* [Sentry Dossier](../sentry/README.md)
* [SigNoz Dossier](../signoz/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
