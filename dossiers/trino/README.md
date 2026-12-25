# Trino

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [trinodb/trino](https://github.com/trinodb/trino) *(`trino.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** distributed SQL query engine for data lakehouses and federation (`.claude/`, `.github/`, `.idea/`, `.mvn/`, `client/`, `core/`, `docs/`, `lib/`, `plugin/`, `service/`, `testing/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Trino** (`trinodb/trino`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trinodb/trino` | SPDX `Apache-2.0` | release `484` | stars `13,628` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Interactive `trino` SQL CLI (`client/`) and server launcher (`service/`). |
| **TUI** | None | No built-in terminal UI beyond SQL CLI REPL. |
| **Desktop GUI** | None | Headless distributed JVM query engine. |
| **IDE** | None | No official IDE extension (`.idea/` holds repo dev settings only). |
| **Web** | Full | Built-in coordinator Web UI displaying running queries, cluster health, and query JSON. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive read-only Web UI. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `prestosql/presto` redirects on GitHub to `trinodb/trino`.
* **Iceberg credential leak (`CVE-2026-34214`, `2026-03-27`):** High advisory (`GHSA-x27p-5f68-m644`) exposes Iceberg REST catalog static and vended credentials inside query JSON diagnostics.
* **Historical tags lineage:** Git tags preserve `trino-first`, `prestosql-last`, `prestosql-first`, and `facebook-last` markers ahead of sequential numeric releases (`484`, `483`, `482`).
* **Agent config directory:** Repo root includes `.claude/` alongside `.mvn/`, `core/`, `plugin/`, and `testing/`.

---

## Core Concepts and Technical Mechanisms

* **Coordinator + Worker MPP engine (`core/`, `service/`):** Parses ANSI SQL queries, builds distributed execution plans, and streams stages in memory across JVM worker nodes without moving data into proprietary storage.
* **Pluggable connector framework (`plugin/`):** Federates queries over Iceberg, Delta Lake, Hive, PostgreSQL, Kafka, and S3 object stores behind uniform SPI plugins.
* **Client SDK & CLI (`client/`):** Provides Java HTTP client libraries and the interactive `trino` CLI over Trino's REST query protocol.
* **Core libraries & testing (`lib/`, `testing/`):** Separates shared runtime helpers, connector test harnesses, and benchmark fixtures outside `core/`.
* **Numeric release cadence (`484`, `483`, `482`):** Ships frequent releases (`484` on `2026-10-16`, `483` on `2026-07-18`, `482` on `2026-06-25`) tracked on `trino.io`.
* **Iceberg REST credential leak (`CVE-2026-34214` / `GHSA-x27p-5f68-m644`):** High advisory (`2026-03-27`) exposes static and vended Iceberg REST catalog credentials inside query JSON outputs.
* **Internal API privilege escalation (`CVE-2020-15087` / `GHSA-f6pc-crhh-cp96`):** Historical High advisory (`2020-06-29`) covering privilege escalation across internal coordinator/worker APIs.
* **Query JSON scrubbing lesson:** Diagnostic JSON snapshots must never serialize connector secrets or vended cloud tokens returned during query planning.
* **Distributed JVM footprint vs. DuckDB:** Trino excels at multi-terabyte federated clusters, while Sharbh runs zero-daemon local OLAP queries through embedded `MIT` [DuckDB](../duckdb/README.md).
* **Permissive `Apache-2.0` licensing:** Keeps lakehouse SQL federation compliant with Sharbh's permissive ecosystem guidelines.
* **Why Sharbh uses it as Interop:** Sharbh queries external Trino coordinators strictly over HTTPS/REST and audits `484+` patches, internal API auth, and query JSON redaction inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    SQL["BI / Agent SQL Client"] --> Coord["Trino 484 Coordinator (Apache-2.0)"]
    Coord --> Workers["Distributed MPP JVM Workers"]
    Workers --> Conn["plugin Connectors (Iceberg / S3 / PG)"]
    Coord --> UI["Web UI and Query JSON"]
    Coord --> Srx["Sharbh srx-verify Read-Only Client"]
```

---

## Release Notes and Feature Evolution

* **`484` (`2026-10-16`, pushed `2026-12-25`, `13,628` stars, `Apache-2.0`):** Latest stable release on GitHub; full changelog hosted at `trino.io/docs/current/release/release-484.html`.
* **Preceding releases:** `483` (`2026-07-18`) and `482` (`2026-06-25`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `client/`, `core/`, `docs/`, `lib/`, `plugin/`, `service/`, `testing/`.
* **Configuration surface:** Java `.properties` files (`config.properties`, `node.properties`, `jvm.config`), per-connector `catalog/*.properties`, internal shared-secret TLS configs, and RBAC access-control rules.
* **Keybindings:** `trino` CLI readline shortcuts and browser UI links.

---

## Developer Workflow Analysis

1. **Pin `484+` and lock down query JSON access:** Remediate `CVE-2026-34214` and restrict who can inspect raw query plans/JSON on the coordinator UI.
2. **Enable internal communication secrets and TLS:** Prevent lateral worker/API privilege escalation (`CVE-2020-15087`).
3. **Scope connector credentials read-only:** Limit catalog service accounts before connecting AI SQL agents.
4. **Use DuckDB locally, Trino externally:** Keep JVM MPP clusters outside Sharbh's local `srxd` process (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `13,628` stars on `trinodb/trino` (`Apache-2.0`), latest release `484`.
* **Federated query latency and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-34214` / `GHSA-x27p-5f68-m644` (High, `2026-03-27`):** Iceberg REST catalog static and vended credentials accessible via query JSON.
* **`CVE-2020-15087` / `GHSA-f6pc-crhh-cp96` (High, `2020-06-29`):** Privilege escalation on internal APIs.
* **User pain points:** Complex JVM memory/spill tuning, high coordinator/worker cluster costs compared with embedded engines, and connector credential leakage risks in diagnostic views.

---

## Architectural Trade-offs and Limitations

* **Zero-copy federation vs. JVM operational weight:** Querying Iceberg, S3, Postgres, and Kafka in place avoids ETL duplication, yet requires large JVM worker fleets, careful spill tuning, and strict redaction of connector secrets from planning diagnostics.
* **External query engine boundary:** Sharbh never embeds Trino; it invokes external coordinators strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `Apache-2.0` federated SQL engine (`13,628` stars, `484`) with broad `plugin/` connectors. | Heavy JVM cluster footprint and diagnostic secret-leak risk (`CVE-2026-34214`). |
| Built-in Web UI, clean ANSI SQL support, and strong Iceberg/lakehouse ecosystem. | Requires separate storage/catalog systems; sparse inline GitHub release notes. |

| Opportunities | Threats |
| :--- | :--- |
| Ideal external lakehouse peer complementing local `MIT` [DuckDB](../duckdb/README.md) in `srx-index`. | [StarRocks](../starrocks/README.md) and [Apache Doris](../doris/README.md) compete strongly on sub-second OLAP speed. |
| Standard HTTP/SQL interface lets pure-Rust clients query Trino with zero JVM linkage. | Cloud-native serverless SQL warehouses reduce self-hosted coordinator demand. |

* **Strategic takeaway:** Keep Trino as an external `Apache-2.0` `Interop` federated SQL engine, pairing it with embedded [DuckDB](../duckdb/README.md) locally and auditing query JSON redaction inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Trino (`484`) | StarRocks (`4.2.1`) | Apache Doris (`4.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Storage model | Stateless federated | FE/BE MPP + lakehouse | FE/BE MPP + lakehouse | Embedded DuckDB/SQLite |
| Runtime | Java JVM | Java FE + C++ BE | Java FE + C++ BE | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay heavily for JVM worker compute, cloud object-store reads, and catalog operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data platform engineer:** Wants one ANSI SQL layer federating Iceberg, S3, Kafka, and PostgreSQL without data copying.
* **Analytics engineer:** Wants predictable connector performance and coordinator query visibility (`Web UI`).
* **Security engineer:** Wants redacted query JSON (`CVE-2026-34214`) and authenticated internal cluster RPCs.
* **Switching costs and lock-in:** Low for ANSI SQL queries and open Iceberg tables, moderate for custom `plugin/` configs and Trino-specific UDFs; JVM tuning overhead can push small workloads toward [DuckDB](../duckdb/README.md) or [StarRocks](../starrocks/README.md).

---

## STRIDE Threat Model

| Category | Risk in Trino (`484`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | --- |
| **Spoofing** | Missing internal shared secret | Require TLS + shared secret between nodes |
| **Tampering** | Overbroad write connector creds | Connect agents via read-only catalogs |
| **Repudiation** | Unlogged federated SQL queries | Capture external query audit events |
| **Information Disclosure** | Iceberg creds leaked in query JSON | Pin `484+`; restrict query JSON UI access |
| **Denial of Service** | Runaway cross-source joins | Enforce query memory and runtime caps |
| **Elevation of Privilege** | Internal API escalation (`CVE-2020-15087`) | Lock internal ports and enforce RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Iceberg cred leak (`CVE-2026-34214`) | High | Medium | Lakehouse storage access | Query JSON / version audit | Upgrade past vuln line; rotate vended creds |
| Internal API escalation | High | Low | Coordinator takeover | TLS/auth config check | Enforce `http-server.authentication` + secret |
| Unbounded join OOM crash | Medium | Medium | Worker restart / failed BI | Query queue alert | Set per-query memory caps and spill limits |
| Slow external catalog metadata | Low | Medium | High query planning time | Planning latency alert | Tune Iceberg/Hive metadata caches |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data-engineering teams, lakehouse architects, and enterprises querying petabyte federated stores. |
| **Positioning & Messaging** | Markets "fast distributed SQL query engine for big data analytics" (`trino.io`, `484`). |
| **Distribution & Acquisition Channels** | Distributed via `trinodb/trino` (`13,628` stars), Docker, Helm, and commercial SaaS (Starburst). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Starburst and cloud vendors monetize enterprise tiers (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Open-source lakehouse adoption feeds enterprise governance/SLA upgrades. |
| **Ecosystem, Partnerships & Moats** | Deep Presto lineage, `plugin/` connector breadth, and strong Iceberg community alignment. |
| **Retention, Expansion & Risks** | Multi-source SQL workflows anchor teams; MPP engines like StarRocks/Doris compete on raw speed. |

### Sharbh Counter-GTM Playbook

* **Never serialize secrets in plan JSON:** Apply `CVE-2026-34214` directly — redact connector credentials out of every Sharbh trace, error, and diagnostic payload (`srx-telemetry`, `ADR-0008`).
* **Local DuckDB first:** Resolve workstation Parquet/CSV/JSONL queries in process with zero JVM coordinator overhead.
* **Read-only agent SQL gates:** Restrict AI SQL tools to read-only Trino catalogs and bounded row counts (`srx-policy`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Trino Effective Today

* Provides an `Apache-2.0` distributed ANSI SQL query engine (`13,628` stars, `484`) federating Iceberg, S3, Kafka, and relational sources without ETL duplication.

### 2. How Sharbh Outperforms or Uses It

* **External federated SQL target:** Audits `484+` patch status, TLS internal auth, and query JSON redaction inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-daemon local OLAP:** Keeps local developer analytical queries inside embedded `MIT` [DuckDB](../duckdb/README.md).
* **Strict diagnostic redaction:** Strips vended cloud credentials from every trace and query snapshot.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Serializing static or vended catalog credentials inside diagnostic query JSON (`CVE-2026-34214`).
* Requiring multi-node JVM coordinator fleets for workstation-scale analytical queries.
* Exposing internal worker/coordinator APIs without mandatory authentication (`CVE-2020-15087`).

---

## Primary Sources

* [trinodb/trino Repository (Apache-2.0)](https://github.com/trinodb/trino)
* [Trino Official Site](https://trino.io)
* [Trino `484` Release Notes](https://trino.io/docs/current/release/release-484.html)
* [GHSA-x27p-5f68-m644 (`CVE-2026-34214` Iceberg Cred Leak)](https://github.com/trinodb/trino/security/advisories/GHSA-x27p-5f68-m644)
* [GHSA-f6pc-crhh-cp96 (`CVE-2020-15087` Internal API Escalation)](https://github.com/trinodb/trino/security/advisories/GHSA-f6pc-crhh-cp96)

---

## Cross-References

* [StarRocks Dossier](../starrocks/README.md)
* [Apache Doris Dossier](../doris/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [Apache Spark Dossier](../spark/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
