# Metabase

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [metabase/metabase](https://github.com/metabase/metabase) *(`metabase.com`)*
* **Access & License:** Split-licensed — strong network copyleft **`AGPL-3.0`** outside `enterprise/` / proprietary **`Metabase Commercial License`** inside `enterprise/` and enterprise binaries (`LICENSE.txt`; GitHub API reports `NOASSERTION`)
* **Language / Stack:** **Clojure** + frontend business intelligence and analytics platform (`.babel_cache/`, `.claude/`, `.clj-kondo/`, `.devcontainer/`, `.github/`, `.husky/`, `.loki/`, `.lsp/`, `.lychee/`, `.storybook/`, `.typedoc/`, `.vscode/`, `bin/`, `contracts/`, `cross-version/`, `dev/`, `docs/`, `e2e/`, `enterprise/`, `frontend/`, `hooks/`, `locales/`, `mage/`, `metaplow/`, `modules/`, `patches/`, `release/`, `resources/`, `snowplow/`, `src/`, `test/`, `test_config/`, `test_modules/`, `test_resources/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Metabase** (`metabase/metabase`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `metabase/metabase` | SPDX `NOASSERTION` | release `v0.66.3` | stars `51,121` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Jar/Docker runner and migration commands (`bin/`, `release/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Self-hosted JVM/Clojure BI web application. |
| **IDE** | None | No official IDE extension (`.vscode/` and `.lsp/` hold repo dev configs only). |
| **Web** | Full | Primary self-serve browser BI, query builder, and dashboard interface (`frontend/`, `src/`). |
| **Mobile** | None | No official mobile app inside core repo. |
| **Tablet** | Partial | Responsive browser interface. |
| **TV** | None | No dedicated TV app. |

### Hidden Flags, Environment Variables, and Wrappers

* **Split license exclusion (`LICENSE.txt`):** Code outside `enterprise/` is **`AGPL-3.0`**, while `enterprise/` and `metabase-enterprise` binaries use the proprietary **`Metabase Commercial License`**.
* **Three parallel patch tracks (`2026-12-22`):** Simultaneously shipped `v0.66.3`, `v0.65.12`, and `v0.64.14`.
* **Agent config directory:** Repo root includes `.claude/` alongside `.clj-kondo/`, `.storybook/`, `.typedoc/`, and `enterprise/`.
* **Severe `2026` Critical/High advisory wave:** Four Critical, one High, and one Medium advisory published `2026-08` through `2026-11`, including two SQLi-to-admin CVEs and `Java4Shell` mitigation.

---

## Core Concepts and Technical Mechanisms

* **Clojure JVM backend (`src/`, `modules/`):** Hosts query compilation, driver plugins, permissions, and REST APIs inside a Clojure/JVM server.
* **Frontend web UI (`frontend/`, `.storybook/`):** Delivers approachable self-serve visual querying and dashboards without forcing SQL fluency.
* **Proprietary `enterprise/` overlay (`enterprise/`):** Isolates SSO, audit, sandboxing, and commercial governance features under **`Metabase Commercial License`**.
* **Copyleft OSS core (`LICENSE.txt`):** Ships `metabase/metabase` Docker images and non-enterprise code under strong network copyleft **`AGPL-3.0`**.
* **Java4Shell mitigation (`CVE-2026-114938` / `GHSA-69v7-pwxv-xxr3`, `2026-11-19`):** High advisory covering JVM-level `Java4Shell` mitigation.
* **Metabase 64 security update (`GHSA-v44v-x8x4-mvcw`, `2026-10-28`):** Critical consolidated security advisory targeting `64.x`.
* **Query/permission multi-vuln bundle (`GHSA-r495-55cx-fjh7`, `2026-08-11`):** Critical advisory spanning query validation, permissions, and network exposure.
* **Public-dashboard SQLi to admin (`CVE-2026-72899` / `GHSA-r8h2-qpfx-mx59`, `2026-08-06`):** Critical SQL injection via a publicly shared dashboard leading to admin access.
* **Unauth endpoint SQLi to admin (`CVE-2026-72898` / `GHSA-vwf4-m7j8-wcjf`, `2026-08-06`):** Critical SQL injection via an unauthenticated endpoint leading to admin access.
* **App DB sensitive leak (`CVE-2026-72900` / `GHSA-8hmm-hrhg-ppqp`, `2026-08-06`):** Medium advisory leaking sensitive application-database data to low-privilege users.
* **Why Sharbh disqualifies it:** **`AGPL-3.0`** network copyleft and proprietary **`Metabase Commercial License`** (`enterprise/`) are excluded from Sharbh's license allowlist; route BI needs to `Apache-2.0` [Apache Superset](../superset/README.md) (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    User["BI User / Public Link"] --> MB["Metabase v0.66.3 (AGPL-3.0)"]
    MB --> Ent["enterprise (Commercial License)"]
    MB --> Vuln["2026 Critical SQLi / Auth Wave"]
    MB --> Gate["Sharbh License Gate (Disqualified)"]
    Sup["Apache Superset (Apache-2.0)"] --> Srx["Sharbh srx-policy Approved Peer"]
```

---

## Release Notes and Feature Evolution

* **`v0.66.3` (`2026-12-22`, pushed `2026-12-25`, `51,121` stars, `NOASSERTION` / split **`AGPL-3.0`** + Commercial):** Released simultaneously alongside maintenance builds `v0.65.12` and `v0.64.14`.
* **Upgrading note:** Release notes warn operators to back up the Metabase application database before upgrading.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `bin/`, `contracts/`, `cross-version/`, `dev/`, `e2e/`, `enterprise/`, `frontend/`, `locales/`, `mage/`, `metaplow/`, `modules/`, `patches/`, `release/`, `resources/`, `snowplow/`, `src/`, `test/`.
* **Configuration surface:** `MB_*` environment variables, application database URI (Postgres/MySQL/H2), public-sharing toggles, embedding keys, and SMTP/SSO config.
* **Keybindings:** Browser BI UI shortcuts inside `frontend/`.

---

## Developer Workflow Analysis

1. **Block `metabase/metabase` in Sharbh builds:** Exclude **`AGPL-3.0`** core and proprietary `enterprise/` assets strictly at the license gate.
2. **Route BI needs to `Apache-2.0` peers:** Deploy [Apache Superset](../superset/README.md) externally instead of Metabase.
3. **Audit public-sharing exposure externally:** If operating Metabase independently, upgrade past `v0.64`/`v0.65`/`v0.66` patches (`CVE-2026-72898`, `CVE-2026-72899`, `CVE-2026-114938`).
4. **Never embed H2 app DBs in prod:** Use isolated backed-up relational stores externally (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `51,121` stars on `metabase/metabase` (`NOASSERTION` / **`AGPL-3.0`** + Commercial), latest release `v0.66.3`.
* **Query latency and Clojure/JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-72899` / `GHSA-r8h2-qpfx-mx59` (Critical, `2026-08-06`):** SQL injection via publicly shared dashboard leading to admin access.
* **`CVE-2026-72898` / `GHSA-vwf4-m7j8-wcjf` (Critical, `2026-08-06`):** SQL injection via unauthenticated endpoint leading to admin access.
* **`GHSA-r495-55cx-fjh7` (Critical, `2026-08-11`):** Multiple vulnerabilities across query validation, permissions, and network exposure.
* **`GHSA-v44v-x8x4-mvcw` (Critical, `2026-10-28`):** Metabase 64 security update.
* **`CVE-2026-114938` / `GHSA-69v7-pwxv-xxr3` (High, `2026-11-19`):** `Java4Shell` mitigation.
* **`CVE-2026-72900` / `GHSA-8hmm-hrhg-ppqp` (Medium, `2026-08-06`):** Application DB sensitive data leaked to low-privilege users.
* **User pain points:** Four Critical advisories in under three months (`2026-08` to `2026-10`), **`AGPL-3.0`** network copyleft restrictions, and commercial gating of SSO/permissions inside `enterprise/`.

---

## Architectural Trade-offs and Limitations

* **Effortless self-serve BI vs. copyleft and Critical SQLi blast radius:** Approachable Clojure/React dashboards won `51,121` stars, yet **`AGPL-3.0`** + `enterprise/` commercial licensing excludes Sharbh reuse and public-sharing/unauth SQLi bugs repeatedly led straight to admin compromise in `2026`.
* **Strict disqualification:** Sharbh copies zero source, schemas, frontend components, or drivers from `metabase/metabase`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Beloved self-serve BI UX (`51,121` stars, `v0.66.3`) with three parallel patch branches (`0.64`/`0.65`/`0.66`). | **`AGPL-3.0`** + proprietary **`Metabase Commercial License`** (`Disqualified`). |
| Easy single-JAR/Docker onboarding compared with multi-service BI stacks. | Four Critical `2026` advisories (unauth SQLi to admin, public dashboard SQLi, query validation). |

| Opportunities | Threats |
| :--- | :--- |
| Sharbh cleanly steers BI workloads to `Apache-2.0` [Apache Superset](../superset/README.md). | Public-link SQLi headlines push security teams toward stricter permissive alternatives. |
| SQL-parameterization lessons reinforce `srx-policy` AST read-only guards. | `AGPL-3.0` network copyleft blocks embedded SaaS product adoption. |

* **Strategic takeaway:** Keep Metabase `Disqualified` under **`AGPL-3.0`** / commercial split; route BI workflows to `Apache-2.0` [Apache Superset](../superset/README.md).

---

## Competitive Positioning and TCO

| Dimension | Metabase (`v0.66.3`) | Apache Superset (`6.1.0`) | Grafana (`Disqualified`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `AGPL-3.0` / Commercial (`Disqualified`) | `Apache-2.0` | `AGPL-3.0` | Clean-room `Apache-2.0` core |
| Runtime | Clojure / JVM | Python + TypeScript | Go + TypeScript | Pure Rust |
| SSO / granular RBAC | Commercial `enterprise/` | Built into OSS | Partial / EE | Local/iroh policy |
| Pricing / cost | Restricted `AGPL-3.0` / paid EE | `$0` OSS | Copyleft / SaaS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Commercial licensing is required for embedded SaaS, SSO, and non-AGPL deployments (`Undisclosed` pricing); teams also pay heavily for JVM patching and security review.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Non-technical business user:** Wants point-and-click dashboards and quick answers without writing raw SQL.
* **Compliance/legal engineer:** Wants zero **`AGPL-3.0`** network copyleft or proprietary `enterprise/` exposure (`Disqualified`).
* **Security engineer:** Wants protection against unauthenticated SQLi-to-admin bugs (`CVE-2026-72898`, `CVE-2026-72899`).
* **Switching costs and lock-in:** Moderate to high for saved questions, collections, and public-share embeds; **`AGPL-3.0`** restrictions and `2026` Critical SQLi churn drive migration toward `Apache-2.0` [Apache Superset](../superset/README.md).

---

## STRIDE Threat Model

| Category | Risk in Metabase (`v0.66.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Public/unauth endpoints reach admin | Disqualified; require auth on all endpoints |
| **Tampering** | SQLi via dashboard/unauth routes | Parameterize SQL and enforce read-only AST |
| **Repudiation** | Missing audit log outside `enterprise/` | Log queries natively in `srx-telemetry` |
| **Information Disclosure** | App DB leak (`CVE-2026-72900`) | Isolate app state from user queries |
| **Denial of Service** | Unbounded ad-hoc BI scans | Cap external DB roles and timeouts |
| **Elevation of Privilege** | SQLi leads directly to admin takeover | Block `metabase/metabase` at license gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauth/dashboard SQLi to admin | Critical | Medium | Full BI & warehouse compromise | Version + public-link scan | Patch to `v0.66.3+`; disable public links |
| `AGPL-3.0` / commercial breach | High | Medium | Legal distribution blocker | `cargo xtask` license audit | Remove dependency; use `Apache Superset` |
| `Java4Shell` JVM exposure (`CVE-2026-114938`) | High | Low | Host/JVM compromise | SBOM / JVM check | Upgrade past `2026-11-19` patch |
| App DB data leak (`CVE-2026-72900`) | Medium | Low | Internal creds/metadata leak | RBAC audit | Patch; rotate app DB secrets |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Startups, SMBs, and product teams wanting fast self-serve BI without a dedicated data-eng team. |
| **Positioning & Messaging** | Markets "the easy, open source way for everyone to ask questions and learn from data" (`metabase.com`, `v0.66.3`). |
| **Distribution & Acquisition Channels** | Distributed via `metabase/metabase` (`51,121` stars), Docker Hub, single JAR, and Metabase Cloud. |
| **Pricing, Packaging & Monetization** | **`AGPL-3.0`** OSS; commercial Pro/Enterprise/Cloud monetize SSO, audit, and embedding (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Low-friction startup OSS adoption converts into commercial Pro/Enterprise as compliance needs grow. |
| **Ecosystem, Partnerships & Moats** | Best-in-class non-technical BI UX, `51,121`-star footprint, and effortless Docker onboarding. |
| **Retention, Expansion & Risks** | Saved collections anchor teams; `2026` Critical SQLi wave and `AGPL-3.0` push enterprise buyers to rivals. |

### Sharbh Counter-GTM Playbook

* **Exclude `AGPL-3.0` cleanly:** Keep `metabase/metabase` strictly `Disqualified` across crates, docs, and bundles (`srx-policy`, `ADR-0008`).
* **Parameterize and isolate state:** Never expose query endpoints that share credentials or execution context with internal app metadata (`CVE-2026-72900`).
* **Permissive BI peer:** Direct external BI workflows to `Apache-2.0` [Apache Superset](../superset/README.md).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Metabase Effective Today

* Offers widely loved self-serve BI UX (`51,121` stars, `v0.66.3`) backed by active multi-branch patching (`v0.64.14`, `v0.65.12`, `v0.66.3`).

### 2. How Sharbh Outperforms or Uses It

* **License-clean `Apache-2.0` posture:** Excludes all **`AGPL-3.0`** and `enterprise/` proprietary code, routing external BI to [Apache Superset](../superset/README.md) (`srx-policy`, `srxd`, `ADR-0008`).
* **Safe parameterized SQL:** Rejects raw string interpolation and keeps app state segregated from user queries.
* **No public-link SQLi risk:** Keeps local analytical endpoints authenticated and loopback-bound.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Splitting OSS and commercial governance features across **`AGPL-3.0`** and proprietary licenses (`LICENSE.txt`).
* Exposing unauthenticated or public-share SQLi paths capable of escalating to admin takeover (`CVE-2026-72898`, `CVE-2026-72899`).
* Allowing low-privilege users to read sensitive internal app-database metadata (`CVE-2026-72900`).

---

## Primary Sources

* [metabase/metabase Repository (`AGPL-3.0` / Commercial)](https://github.com/metabase/metabase)
* [Metabase Official Site](https://metabase.com)
* [Metabase `LICENSE.txt`](https://github.com/metabase/metabase/blob/master/LICENSE.txt)
* [Metabase `v0.66.3` Release Notes](https://github.com/metabase/metabase/releases/tag/v0.66.3)
* [GHSA-69v7-pwxv-xxr3 (`CVE-2026-114938` Java4Shell Mitigation)](https://github.com/metabase/metabase/security/advisories/GHSA-69v7-pwxv-xxr3)
* [GHSA-v44v-x8x4-mvcw (Metabase 64 Security Update)](https://github.com/metabase/metabase/security/advisories/GHSA-v44v-x8x4-mvcw)
* [GHSA-r495-55cx-fjh7 (Query Validation / Permissions)](https://github.com/metabase/metabase/security/advisories/GHSA-r495-55cx-fjh7)
* [GHSA-r8h2-qpfx-mx59 (`CVE-2026-72899` Public Dashboard SQLi)](https://github.com/metabase/metabase/security/advisories/GHSA-r8h2-qpfx-mx59)
* [GHSA-vwf4-m7j8-wcjf (`CVE-2026-72898` Unauth Endpoint SQLi)](https://github.com/metabase/metabase/security/advisories/GHSA-vwf4-m7j8-wcjf)
* [GHSA-8hmm-hrhg-ppqp (`CVE-2026-72900` App DB Leak)](https://github.com/metabase/metabase/security/advisories/GHSA-8hmm-hrhg-ppqp)

---

## Cross-References

* [Apache Superset Dossier](../superset/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [Trino Dossier](../trino/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
