# Apache Superset

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/superset](https://github.com/apache/superset) *(`superset.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Python** + **TypeScript** business intelligence and data visualization web application (`.claude/`, `.cursor/`, `.devcontainer/`, `.github/`, `ASF/`, `CHANGELOG/`, `RELEASING/`, `RESOURCES/`, `docker/`, `docs/`, `examples/`, `helm/`, `requirements/`, `scripts/`, `superset-core/`, `superset-embedded-sdk/`, `superset-extensions-cli/`, `superset-frontend/`, `superset-websocket/`, `superset/`, `tests/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Superset** (`apache/superset`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/superset` | SPDX `Apache-2.0` | release `6.1.0` | stars `76,125` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `superset` Flask/Click CLI and `superset-extensions-cli/` authoring tool. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Web-hosted BI platform. |
| **IDE** | None | No official IDE extension (`.cursor/` and `.claude/` hold repo agent config only). |
| **Web** | Full | Primary React/TypeScript SQL Lab, chart builder, and dashboard portal (`superset-frontend/`). |
| **Mobile** | None | No official mobile app. |
| **Tablet** | Partial | Responsive dashboard rendering. |
| **TV** | None | No dedicated TV app. |

### Hidden Flags, Environment Variables, and Wrappers

* **Disambiguation:** Apache Superset (`apache/superset`, BI web app) is completely distinct from [Superset / Paradev](../superset-paradev/README.md) (`ParadevAI/Paradev`, parallel agent worktree manager).
* **Verified redirect aliases (3):** `apache/incubator-superset`, `airbnb/superset`, and `airbnb/caravel` all redirect on GitHub to `apache/superset`.
* **Mixed app + Helm release feed:** Latest stable app release is `6.1.0` (`2026-05-13`) with `7.0.0rc3` (`2026-11-19`), `7.0.0rc2`, `7.0.0rc1`, while recent GitHub releases include `superset-helm-chart-0.23.2` (`2026-12-20`).
* **GitHub Advisories API:** Returns `[]` on `apache/superset` (ASF publishes CVEs through ASF security channels).

---

## Core Concepts and Technical Mechanisms

* **Python backend & SQL Lab (`superset/`, `superset-core/`):** Runs Flask/SQLAlchemy query execution, semantic datasets, caching, and role-based access control across dozens of SQL dialects.
* **TypeScript frontend (`superset-frontend/`):** Implements interactive chart exploration, dashboard layouts, CSS/theme controls, and SQL Lab editing.
* **Embedded SDK (`superset-embedded-sdk/`):** Supports embedding guest-token-scoped dashboards inside external web applications.
* **Extensions CLI (`superset-extensions-cli/`):** Packages custom visualization and platform extensions cleanly outside core `superset/`.
* **WebSocket async server (`superset-websocket/`):** Streams async SQL query results and state updates separately from synchronous HTTP workers.
* **Kubernetes Helm chart (`helm/`):** Ships first-party Helm packaging (`superset-helm-chart-0.23.2` on `2026-12-20`) inside the monorepo.
* **Dependency requirements (`requirements/`):** Manages pinned Python dependency sets for reproducible builds and security patching.
* **Release tracks (`6.1.0`, `7.0.0rc3`):** Maintains stable `6.1.0` (`2026-05-13`) while testing `7.0.0rc1`–`rc3` (`2026-10` to `2026-11`).
* **Permissive peer to Metabase:** Carries vendor-neutral `Apache-2.0` licensing, avoiding the **`AGPL-3.0`** + proprietary commercial split of [Metabase](../metabase/README.md).
* **Python/Node web app vs. Rust ADE:** Targets enterprise BI teams rather than lightweight local multi-surface Rust workspaces.
* **Why Sharbh uses it as Interop:** Sharbh keeps BI web servers strictly external, linking read-only SQL/dashboard views and tracking ASF CVEs plus guest-token scopes inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    User["Analyst Browser"] --> UI["superset-frontend (TS / React)"]
    UI --> API["superset 6.1.0 Backend (Apache-2.0 Python)"]
    API --> WS["superset-websocket Async Events"]
    API --> DBs["Trino / StarRocks / Doris / DuckDB"]
    API --> Srx["Sharbh srx-verify RBAC and CVE Audit"]
```

---

## Release Notes and Feature Evolution

* **`6.1.0` (`2026-05-13`, pushed `2026-12-25`, `76,125` stars, `Apache-2.0`):** Latest stable app release (`CHANGELOG/6.1.0.md`, PyPI `apache_superset/6.1.0`, ASF source download on `downloads.apache.org/superset/6.1.0`).
* **Prereleases & Helm chart:** `7.0.0rc3` (`2026-11-19`) and `superset-helm-chart-0.23.2` (`2026-12-20`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `ASF/`, `CHANGELOG/`, `RELEASING/`, `RESOURCES/`, `docker/`, `docs/`, `examples/`, `helm/`, `requirements/`, `scripts/`, `superset/`, `superset-core/`, `superset-embedded-sdk/`, `superset-extensions-cli/`, `superset-frontend/`, `superset-websocket/`, `tests/`.
* **Configuration surface:** Python `superset_config.py`, `SECRET_KEY`, database metadata URI, Redis/Celery async workers, `helm/` `values.yaml`, and RBAC/guest-token policies.
* **Keybindings:** SQL Lab editor and browser dashboard shortcuts inside `superset-frontend/`.

---

## Developer Workflow Analysis

1. **Pin stable app `6.1.0+` (avoid `rc*` in prod):** Separate `superset-helm-chart-*` versions from core app release tags.
2. **Track ASF security advisories directly:** Empty GitHub Advisories API does not replace ASF mailing list checks.
3. **Set strong `SECRET_KEY` and read-only DB roles:** Never leave sample secrets or admin write creds configured on SQL Lab connections.
4. **Integrate externally from Sharbh:** Keep Python/Node BI servers outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `76,125` stars on `apache/superset` (`Apache-2.0`), latest stable app release `6.1.0`.
* **Dashboard render latency and Python/Node RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/superset` (ASF publishes Superset CVEs through Apache security channels).
* **SQL Lab & embedded secret risks:** Overbroad SQLAlchemy connection grants, weak `SECRET_KEY` configs, or loose guest tokens expose underlying warehouses.
* **User pain points:** Heavy Python + Node + Redis + Celery deployment stack, slow upgrades across major versions (`6.x` to `7.x`), and Helm chart tags interleaving with app releases.

---

## Architectural Trade-offs and Limitations

* **Permissive BI breadth vs. deployment weight:** Supporting SQL Lab, dozens of visualization plugins, RBAC, and embedding under `Apache-2.0` gives enterprises a strong [Metabase](../metabase/README.md) peer, yet requires managing Python, React, Redis, Celery, and WebSocket services together.
* **External BI boundary:** Sharbh never embeds Superset; it routes BI requirements strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massively popular ASF `Apache-2.0` BI platform (`76,125` stars, `6.1.0`) with SQL Lab and embedded SDK. | Heavy Python/React/Redis/Celery stack; empty GitHub GHSA feed; Helm tags clutter releases. |
| Vendor-neutral peer avoiding [Metabase](../metabase/README.md)'s **`AGPL-3.0`** / commercial split. | Complex major-version upgrades (`6.1.0` to `7.0.0rc3`) and SQLAlchemy tuning friction. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` visualization tier over [Trino](../trino/README.md), [StarRocks](../starrocks/README.md), and [Apache Doris](../doris/README.md). | Modern turnkey BI SaaS and simpler self-hosted tools compete on faster setup. |
| `superset-extensions-cli/` expands custom visualization adoption safely. | Name collision with [Superset / Paradev](../superset-paradev/README.md) requires careful documentation. |

* **Strategic takeaway:** Keep Apache Superset as the `Apache-2.0` `Interop` BI choice over `Disqualified` [Metabase](../metabase/README.md), tracking ASF advisories and keeping `SECRET_KEY`/DB roles locked down.

---

## Competitive Positioning and TCO

| Dimension | Apache Superset (`6.1.0`) | Metabase (`v0.66.3`) | Grafana (`Disqualified`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `AGPL-3.0` / Commercial (`Disqualified`) | `AGPL-3.0` | Clean-room `Apache-2.0` core |
| Runtime | Python + TypeScript | Clojure + frontend | Go + TypeScript | Pure Rust |
| Primary focus | SQL Lab + BI dashboards | Self-serve BI + Q&A | Observability dashboards | Multi-surface Rust ADE |
| Pricing / cost | `$0` OSS | Restricted `AGPL-3.0` / paid EE | Copyleft / SaaS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for multi-container hosting (web, worker, beat, Redis, websocket, DB) and upgrade engineering.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **BI/data analyst:** Wants rich SQL Lab exploration and interactive dashboards over [Trino](../trino/README.md), [StarRocks](../starrocks/README.md), or Postgres.
* **Compliance/platform engineer:** Wants an `Apache-2.0` BI platform free of **`AGPL-3.0`** copyleft or commercial embedding gates.
* **Product team:** Wants guest-token embedded analytics (`superset-embedded-sdk/`) inside customer apps.
* **Switching costs and lock-in:** Low for raw SQL queries, high for large dashboard/chart JSON estates and custom React viz plugins; upgrade weight pushes small teams toward simpler BI options.

---

## STRIDE Threat Model

| Category | Risk in Apache Superset (`6.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Weak/default `SECRET_KEY` session forgery | Enforce strong rotated secrets externally |
| **Tampering** | Unauthorized dataset/SQL mutations | Use read-only warehouse service accounts |
| **Repudiation** | Unlogged dashboard/SQL exports | Capture external query & access logs |
| **Information Disclosure** | Overbroad guest tokens or SQL Lab creds | Scope embedded tokens tightly per tenant |
| **Denial of Service** | Slow uncached SQL Lab scans | Cap row limits, timeouts, and Celery workers |
| **Elevation of Privilege** | Unsafe custom `superset_config.py` / plugins | Audit config & extension provenance |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Weak `SECRET_KEY` session forge | Critical | Low | Full BI admin takeover | Config policy scan | Rotate `SECRET_KEY`; invalidate sessions |
| Missed ASF CVE (empty GHSA API) | High | Medium | Unpatched web/SQL flaw | ASF bulletin watch | Patch to latest `6.1.x` / `7.x` release |
| Overbroad SQL Lab DB connection | High | Medium | Sensitive table exposure | DB grant audit | Switch connectors to read-only roles |
| Confusing Helm vs app tag pin | Low | Medium | Unexpected upgrade jump | Release pin check | Pin app image and Helm chart separately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data teams, SaaS product builders (embedded BI), and enterprises replacing legacy proprietary BI. |
| **Positioning & Messaging** | Markets "a modern, enterprise-ready business intelligence web application" (`superset.apache.org`, `6.1.0`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, ASF mirrors, `apache/superset` (`76,125` stars), Helm `helm/`, and Preset cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Preset sells managed Superset SaaS (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Massive `76,125`-star adoption feeds managed Preset and enterprise embedded-BI deals. |
| **Ecosystem, Partnerships & Moats** | Vendor-neutral ASF governance, SQLAlchemy dialect breadth, SQL Lab UX, and embedded SDK. |
| **Retention, Expansion & Risks** | Dashboards and datasets retain orgs; heavy multi-service ops push SMBs to managed tiers. |

### Sharbh Counter-GTM Playbook

* **Route BI cleanly under `Apache-2.0`:** Recommend Apache Superset over `Disqualified` **`AGPL-3.0`** [Metabase](../metabase/README.md) (`srx-policy`, `ADR-0008`).
* **Keep BI out of `srxd`:** Never embed Python/Node web BI stacks inside local Rust tooling.
* **Clear disambiguation:** Keep `superset` (Apache BI) strictly separated from `superset-paradev` (worktree orchestrator) across all catalogs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Superset Effective Today

* Leads `Apache-2.0` open-source BI (`76,125` stars, `6.1.0`) with SQL Lab, React dashboards, `superset-embedded-sdk/`, `superset-websocket/`, and ASF neutrality.

### 2. How Sharbh Outperforms or Uses It

* **External BI target:** Links read-only analytical stacks and audits `SECRET_KEY`, read-only DB roles, and ASF advisories inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-Python/Node core:** Keeps Sharbh interactive analytics lightweight inside pure-Rust crates.
* **Explicit disambiguation:** Separates Apache Superset from [Superset / Paradev](../superset-paradev/README.md) clearly.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring Python, Node, Redis, Celery, and WebSocket sidecars just to render dashboards.
* Interleaving Helm chart releases and RC tags into the same primary release stream.
* Relying on empty GitHub Advisories APIs without machine-readable CVE feeds.

---

## Primary Sources

* [apache/superset Repository (Apache-2.0)](https://github.com/apache/superset)
* [Apache Superset Official Site](https://superset.apache.org/)
* [Apache Superset `6.1.0` Release Notes](https://github.com/apache/superset/releases/tag/6.1.0)
* [Superset / Paradev Dossier (Disambiguation)](../superset-paradev/README.md)

---

## Cross-References

* [Metabase Dossier](../metabase/README.md)
* [Trino Dossier](../trino/README.md)
* [StarRocks Dossier](../starrocks/README.md)
* [Apache Doris Dossier](../doris/README.md)
* [Superset / Paradev Dossier](../superset-paradev/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
