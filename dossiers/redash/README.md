# Redash

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [getredash/redash](https://github.com/getredash/redash) *(`redash.io`)*
* **Access & License:** Open-source permissive, **`BSD-2-Clause`** (`LICENSE`)
* **Language / Stack:** **TypeScript** + **Python** SQL query, visualization, and dashboard web app (`redash/`, `client/`, `viz-lib/`, `migrations/`, `manage.py`, `compose.yaml`, `worker.conf`, `Dockerfile`, `pyproject.toml`, `package.json`, `pnpm-workspace.yaml`, `uv.lock`, `biome.json`, `webpack.config.js`, `tests/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Redash** (`getredash/redash`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getredash/redash` | SPDX `BSD-2-Clause` | release `v26.9.0` | stars `28,932` | pushed `2026-12-22` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Management CLI via `manage.py` for database setup, users, and worker ops. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | None | Browser-delivered web application. |
| **IDE** | None | No native IDE extension or built-in MCP server. |
| **Web** | Full | React/TypeScript SQL editor, visualization library (`viz-lib/`), alerts, and dashboards (`client/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | Partial | Responsive dashboard viewing in web browsers. |
| **TV** | Partial | Shareable fullscreen dashboard URLs suit wallboard monitors. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `EverythingMe/redash` redirects on GitHub to `getredash/redash`.
* **Verified repository scale:** `28,932` stars, `4,658` forks, and `820` open issues on `getredash/redash`.
* **Modernized toolchain:** Uses `uv.lock`, `pyproject.toml`, `pnpm-workspace.yaml`, and `biome.json` alongside legacy `webpack.config.js` and `worker.conf`.
* **Security notice file:** Ships `SECURITY.md` and `.oss-scanner/` configuration at repository root.

---

## Core Concepts and Technical Mechanisms

* **Query runner & scheduler (`redash/`, `worker.conf`):** Executes SQL and API queries asynchronously through worker processes and caches results.
* **Visualization library (`viz-lib/`):** Renders charts, pivots, tables, and custom JavaScript visualizations in the browser.
* **Web client (`client/`):** Provides schema browser, parameterized SQL editor, share links, and alert rules.
* **Migrations & packaging (`migrations/`, `compose.yaml`, `Dockerfile`):** Manages PostgreSQL metadata state and multi-container Docker Compose deployment.
* **Five verified `2026-09-24` advisories:** Released alongside `v26.9.0`, covering arbitrary SQL execution by view-only users (`GHSA-vf3c-8663-w8pf`, `GHSA-v5m6-3vvm-h6gc`), cross-query API key leaks (`GHSA-gcw6-vrqh-rpfg`), default-enabled custom JS visualizations (`GHSA-g5q6-jghf-254r`), and missing ACL checks (`GHSA-rpvq-m6v3-4qx3`).
* **Why Sharbh uses it as Interop:** Sharbh leaves BI dashboards outside `srxd`, invoking pinned `v26.9.0+` Redash instances only via read-only API calls with custom JS disabled and DB credentials isolated in `srx-vault` (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    User["Sharbh / Analyst Browser"] --> Web["client + viz-lib (TypeScript)"]
    Web --> API["redash Flask API"]
    API --> Workers["worker.conf Async Workers"]
    Workers --> DB["External SQL / OLAP Sources"]
    API --> Meta["PostgreSQL Metadata + Cache"]
```

---

## Release Notes and Feature Evolution

* **`v26.9.0` (`2026-09-24`, pushed `2026-12-22`, `28,932` stars, `BSD-2-Clause`):** Coordinated security release addressing five GitHub advisories across query annotations, parameters, dropdown API key scoping, custom JS visualizations, and ACL listing.
* **Preceding tags:** `v26.3.0` (`2026-03-02`) and `v25.8.0` (`2025-08-01`) maintain an active semi-annual release cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `compose.yaml`, `worker.conf`, `Dockerfile`, `pyproject.toml`, `package.json`, and `redash/` environment settings.
* **Workspace files:** `biome.json`, `pnpm-workspace.yaml`, `uv.lock`, and `migrations/` manage runtime and schema upgrades.
* **Keybindings:** Browser SQL editor execution and autocomplete shortcuts inside `client/`.

---

## Developer Workflow Analysis

1. **Deploy stack:** Launch `redash`, PostgreSQL metadata DB, Redis, and workers via `compose.yaml`.
2. **Pin security baseline:** Upgrade strictly to `v26.9.0+` and disable custom JavaScript visualizations by default.
3. **Author parameterized queries:** Write SQL in `client/`, bind read-only database roles, and schedule refreshes.
4. **Consume from Sharbh:** Fetch approved query results via scoped API keys stored in `srx-vault` (`srx-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `28,932` stars, `4,658` forks, and `820` open issues on `getredash/redash` (`BSD-2-Clause`).
* **Query execution latency and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-vf3c-8663-w8pf` (High, `2026-09-24`, no CVE):** View-only users can execute arbitrary SQL through email addresses in query annotations.
* **`GHSA-gcw6-vrqh-rpfg` (High, `2026-09-24`, no CVE):** Query API keys can read unrelated queries through the dropdown endpoint.
* **`GHSA-g5q6-jghf-254r` (High, `2026-09-24`, no CVE):** Custom JavaScript visualizations are enabled by default and run with viewer privileges.
* **`GHSA-v5m6-3vvm-h6gc` (High, `2026-09-24`, no CVE):** View-only users can execute arbitrary SQL through text-pattern and undeclared query parameters.
* **`GHSA-rpvq-m6v3-4qx3` (Low, `2026-09-24`, no CVE):** Missing authorization on object ACL listing endpoint.
* **User pain points:** View-only privilege boundary bypasses, sparse enterprise RBAC compared to `Apache Superset`, and default-enabled custom JS execution inside dashboards.

---

## Architectural Trade-offs and Limitations

* **Simple SQL BI vs. weak multi-tenant isolation:** Lightweight `BSD-2-Clause` query sharing makes ad-hoc dashboards fast, yet `2026-09-24` advisories show fragile parameter and visualization trust boundaries.
* **No native MCP or local IDE loop:** Sharbh treats Redash strictly as an optional external BI `Interop` service.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `BSD-2-Clause` license (`28,932` stars, `v26.9.0`) with simple SQL-first UX. | Four high `2026-09-24` advisories break view-only and API-key isolation. |
| Modernized `uv.lock`, `pnpm`, and `biome.json` developer toolchain. | Weaker enterprise RBAC and governance than `Apache Superset`; zero built-in MCP. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `BSD-2-Clause` alternative for teams avoiding `AGPL-3.0` `Metabase`. | `Apache Superset` (`76,125` stars) captures larger enterprise BI teams. |
| Fullscreen share links serve lightweight engineering wallboards. | Custom JS visualization defaults invite stored-XSS incidents. |

* **Strategic takeaway:** Keep Redash as a pinned `v26.9.0+` `Interop` option with custom JS disabled and read-only DB credentials; prefer `Apache Superset` when teams need richer RBAC.

---

## Competitive Positioning and TCO

| Dimension | Redash (`v26.9.0`) | Apache Superset (`6.1.0`) | Metabase (`v0.66.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `BSD-2-Clause` | `Apache-2.0` | `AGPL-3.0` / Commercial | Clean-room `Apache-2.0` core |
| Primary focus | SQL query & dashboard BI | Enterprise BI & SQL Lab | Self-serve BI | Multi-surface Rust ADE |
| Custom JS default | Enabled (fixed/hardened `v26.9.0`) | Disabled / sandboxed | N/A | Zero untrusted JS |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS / paid tiers | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams operate web, worker, Redis, and PostgreSQL containers plus security patching.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data analyst:** Wants fast SQL editing, simple charts, and shareable dashboard links.
* **Platform engineer:** Wants permissive `BSD-2-Clause` BI without `AGPL-3.0` compliance drag.
* **Security operator:** Wants strict read-only query isolation, safe API keys, and disabled custom JS code.
* **Switching costs and lock-in:** Low for underlying SQL, moderate for saved dashboards, schedules, and alert hooks; `2026-09-24` advisories push security-sensitive orgs to upgrade or move to `Superset`.

---

## STRIDE Threat Model

| Category | Risk in Redash (`v26.9.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Query API keys access unrelated dropdowns (`GHSA-gcw6-vrqh-rpfg`) | Pin `v26.9.0+`; proxy API keys via `srx-vault` |
| **Tampering** | View-only SQL injection via parameters (`GHSA-v5m6-3vvm-h6gc`) | Bind read-only DB roles; validate parameter schemas |
| **Repudiation** | Shared API key query runs lack attribution | Record calls inside `srx-telemetry` |
| **Information Disclosure** | Missing ACL listing auth (`GHSA-rpvq-m6v3-4qx3`) | Isolate BI instances behind private network policy |
| **Denial of Service** | Unbounded scheduled SQL refreshes | Enforce DB statement timeouts and worker caps |
| **Elevation of Privilege** | Custom JS visualizations run as viewer (`GHSA-g5q6-jghf-254r`) | Disable custom JS visualizations globally |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| View-only SQL execution (`GHSA-vf3c-8663-w8pf`, `GHSA-v5m6-3vvm-h6gc`) | High | Medium | Arbitrary SQL on connected DBs | Version pin & DB role audit | Upgrade to `v26.9.0+`; enforce read-only DB users |
| Custom JS XSS (`GHSA-g5q6-jghf-254r`) | High | Medium | Viewer session compromise | Config flag audit | Disable custom JS visualizations |
| Cross-query API key leak (`GHSA-gcw6-vrqh-rpfg`) | High | Low | Unauthorized data reads | API scope test | Upgrade to `v26.9.0+`; rotate query API keys |
| Unbounded worker queue backlog | Medium | Medium | Stale dashboards and alerts | Worker queue telemetry | Cap query timeouts and scale workers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Small-to-mid engineering and analytics teams wanting simple self-hosted SQL dashboards. |
| **Positioning & Messaging** | Markets "connect to any data source, visualize, dashboard, and share your data" (`redash.io`). |
| **Distribution & Acquisition Channels** | Distributed via `getredash/redash` (`28,932` stars), Docker Compose, and community images. |
| **Pricing, Packaging & Monetization** | Free `BSD-2-Clause` OSS (`$0`); no active first-party hosted pricing listed on repo (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Low-friction SQL-to-chart workflow drives organic team sharing and internal adoption. |
| **Ecosystem, Partnerships & Moats** | Large legacy star base (`28,932`) and permissive `BSD-2-Clause` licensing. |
| **Retention, Expansion & Risks** | Saved dashboards retain users; slow major cadence and `2026-09-24` advisories risk churn to `Superset`. |

### Sharbh Counter-GTM Playbook

* **No custom JS execution:** Sharbh renders structured read-only data views without executing untrusted dashboard JavaScript (`GHSA-g5q6-jghf-254r`).
* **Least-privilege DB roles:** Pair `srx-vault` with strictly read-only credentials so parameter bugs cannot mutate data (`GHSA-v5m6-3vvm-h6gc`).
* **Modern Rust boundary:** Keep BI servers external (`Interop`) instead of bundling Flask/Celery stacks into `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Redash Effective Today

* Offers a simple, permissive `BSD-2-Clause` SQL dashboard layer (`28,932` stars, `v26.9.0`) with clean Docker Compose packaging and modernized `uv`/`pnpm` tooling.

### 2. How Sharbh Outperforms or Uses It

* **Hardened external BI:** Invokes `v26.9.0+` Redash instances via read-only API calls gated by `srx-policy` and `srx-vault` (`ADR-0008`).
* **Zero untrusted viewer scripts:** Disables custom JavaScript visualizations and audits version floors inside `srx-verify`.
* **Enterprise escape hatch:** Recommends `Apache Superset` when teams require richer RBAC, SSO, and SQL Lab isolation.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Enabling arbitrary client-side JavaScript visualizations by default (`GHSA-g5q6-jghf-254r`).
* Letting view-only annotation or parameter paths execute arbitrary SQL (`GHSA-vf3c-8663-w8pf`, `GHSA-v5m6-3vvm-h6gc`).
* Overbroad query API keys reading unrelated endpoints (`GHSA-gcw6-vrqh-rpfg`).

---

## Primary Sources

* [getredash/redash Repository (BSD-2-Clause)](https://github.com/getredash/redash)
* [Redash Official Site](http://redash.io/)
* [Redash `v26.9.0` Release Notes](https://github.com/getredash/redash/releases/tag/v26.9.0)
* [GHSA-vf3c-8663-w8pf (View-Only SQL via Query Annotations)](https://github.com/getredash/redash/security/advisories/GHSA-vf3c-8663-w8pf)
* [GHSA-gcw6-vrqh-rpfg (Query API Key Dropdown Leak)](https://github.com/getredash/redash/security/advisories/GHSA-gcw6-vrqh-rpfg)
* [GHSA-g5q6-jghf-254r (Custom JS Visualizations Enabled by Default)](https://github.com/getredash/redash/security/advisories/GHSA-g5q6-jghf-254r)
* [GHSA-v5m6-3vvm-h6gc (View-Only SQL via Undeclared Parameters)](https://github.com/getredash/redash/security/advisories/GHSA-v5m6-3vvm-h6gc)
* [GHSA-rpvq-m6v3-4qx3 (Missing ACL Listing Authorization)](https://github.com/getredash/redash/security/advisories/GHSA-rpvq-m6v3-4qx3)

---

## Cross-References

* [Apache Superset Dossier](../superset/README.md)
* [Metabase Dossier](../metabase/README.md)
* [Celery Dossier](../celery/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
