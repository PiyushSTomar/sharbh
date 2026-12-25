# Apache Druid

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/druid](https://github.com/apache/druid) *(`druid.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** real-time analytics database (`server/`, `processing/`, `indexing-service/`, `sql/`, `multi-stage-query/`, `web-console/`, `extensions-core/`, `extensions-contrib/`, `jdbc-driver/`, `services/`, `cloud/`, `hooks/`, `benchmarks/`, `embedded-tests/`, `quidem-ut/`, `distribution/`, `dev/`, `docs/`, `pom.xml`, `licenses.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Druid** (`apache/druid`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/druid` | SPDX `Apache-2.0` | release `druid-39.0.0` | stars `14,108` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launcher scripts and Maven tooling in `distribution/`, `dev/`, `services/`, and `mvnw`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Distributed server cluster with browser console. |
| **IDE** | Partial | Ships `AGENTS.md`, `jdbc-driver/`, and SQL query interfaces for external clients. |
| **Web** | Full | Ships `web-console/` for cluster health, ingestion supervisors, SQL, and MSQ jobs. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet-specific interface. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect aliases:** `druid-io/druid` and `apache/incubator-druid` both redirect on GitHub to `apache/druid`.
* **Verified repository scale:** `14,108` stars, `3,855` forks, and `719` open issues on `apache/druid`.
* **Dependency & license governance:** Ships `licenses.yaml`, `licenses/`, `owasp-dependency-check-suppressions.xml`, and `rewrite.yml` at repository root.
* **JavaScript execution guard:** Upstream disables `druid.javascript.enabled` by default so untrusted JS filters cannot run without explicit opt-in.

---

## Core Concepts and Technical Mechanisms

* **Core cluster processes (`server/`, `services/`):** Separates Coordinator, Overlord, Broker, Historical, MiddleManager/Indexer, and Router roles for fault isolation.
* **Columnar execution engine (`processing/`):** Stores immutable time-partitioned segments with dictionary encoding, bitmap indexes, and vectorized scans.
* **Streaming & batch ingestion (`indexing-service/`):** Manages real-time supervisors, compaction tasks, and parallel batch loaders.
* **SQL layer (`sql/`):** Compiles Apache Calcite SQL queries down to native Druid query plans with schema metadata.
* **Multi-Stage Query engine (`multi-stage-query/`):** Runs large SQL-based batch ingestion, joins, and exports across cluster tasks.
* **Web console (`web-console/`):** Provides browser-based SQL workbench, supervisor debugging, and segment timeline views.
* **Core & community extensions (`extensions-core/`, `extensions-contrib/`):** Plugs in Kafka, S3, GCS, Azure, Parquet, Iceberg, and auth modules cleanly.
* **JDBC driver (`jdbc-driver/`):** Exposes standard relational connectivity for BI tools and external SQL clients.
* **Cloud & distribution packaging (`cloud/`, `distribution/`, `examples/`):** Bundles configs, quickstart profiles, and example ingestion specs.
* **Quality & benchmark suites (`benchmarks/`, `embedded-tests/`, `quidem-ut/`):** Tracks query throughput, regression cases, and SQL plan correctness.
* **Dependency verification (`owasp-dependency-check-suppressions.xml`, `licenses.yaml`, `pom.xml`):** Documents CVE suppressions and license checks across JVM dependencies.
* **Why Sharbh uses it as Interop:** Sharbh keeps JVM OLAP clusters outside `srxd`; it queries Druid Router/SQL/MSQ endpoints read-only via `srx-policy`-gated connectors with `druid.javascript.enabled` kept off (`srx-vault`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    Client["Sharbh / BI SQL Client"] --> Router["Druid Router + Web Console"]
    Router --> Broker["Broker (sql + processing)"]
    Broker --> Hist["Historical Nodes (Segments)"]
    Ingest["indexing-service / MSQ"] --> Deep["Deep Storage (S3 / HDFS)"]
    Hist --> Deep
    Ext["extensions-core / contrib"] --> Ingest
```

---

## Release Notes and Feature Evolution

* **`druid-39.0.0` (`2026-12-02`, pushed `2026-12-25`, `14,108` stars, `Apache-2.0`):** Latest major release of the real-time analytics database.
* **Preceding tags:** `druid-38.0.0` (`2026-10-01`) and `druid-37.0.0` (`2026-05-08`) maintain a steady quarterly major release cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration surface:** Per-role JVM and `runtime.properties` files under `distribution/`, `examples/`, and `cloud/`.
* **Build & rules:** `pom.xml`, `codestyle/`, `rewrite.yml`, `licenses.yaml`, and `owasp-dependency-check-suppressions.xml`.
* **Security settings:** Keep `druid.javascript.enabled` set to `false` (default), enforce TLS on Router/Broker/Coordinator, and enable extension-backed RBAC.
* **Keybindings:** Browser SQL editor shortcuts inside `web-console/`.

---

## Developer Workflow Analysis

1. **Deploy cluster:** Launch Router, Broker, Coordinator, Overlord, Historical, and Indexer roles using `distribution/` or `cloud/` configs.
2. **Enable auth and TLS:** Lock Coordinator/Overlord endpoints and keep `druid.javascript.enabled` disabled.
3. **Configure ingestion:** Submit Kafka supervisor or `multi-stage-query/` SQL ingest specs via `web-console/`.
4. **Query from Sharbh:** Call Druid SQL read-only via `srx-mcp` / `srx-exec` with credentials brokered by `srx-vault` (`srx-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,108` stars, `3,855` forks, and `719` open issues on `apache/druid` (`Apache-2.0`).
* **Query latency, MSQ throughput, and cluster RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `apache/druid` GitHub repository endpoint as of `2026-12-26`; ASF tracks CVEs through `security@apache.org` and NVD.
* **JavaScript filter risk:** Enabling `druid.javascript.enabled` permits arbitrary JavaScript execution inside query and ingestion pipelines; keep it disabled.
* **Connector & control-plane exposure:** Unauthenticated Coordinator, Overlord, or Router ports expose ingestion specs and cluster deletion APIs.
* **User pain points:** High operational complexity across six+ JVM process types, memory tuning for Historical/Broker caches, and quarterly major upgrade verification (`37.0 -> 38.0 -> 39.0`).

---

## Architectural Trade-offs and Limitations

* **Elastic real-time OLAP + MSQ vs. heavy cluster ops:** Deep-storage decoupling and `multi-stage-query/` scale well for petabyte event analytics, yet demand substantial JVM memory and distributed coordination.
* **External OLAP boundary:** Sharbh treats Druid strictly as an external `Interop` analytics target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature ASF `Apache-2.0` real-time OLAP database (`14,108` stars, `druid-39.0.0`). | Six+ JVM service roles create heavy ops and memory-tuning overhead. |
| Strong `multi-stage-query/`, `web-console/`, and `extensions-core/` ecosystem. | Quarterly major releases require careful extension and cluster upgrade testing. |

| Opportunities | Threats |
| :--- | :--- |
| Deep-storage architecture fits lakehouse-backed observability and BI analytics. | `Apache Pinot` (`release-1.6.1`), `StarRocks`, `Doris`, and `ClickHouse` compete aggressively. |
| Default-off `druid.javascript.enabled` supports secure enterprise deployments. | Misconfigured ingestion connectors or unauth Routers invite serious breaches. |

* **Strategic takeaway:** Query Apache Druid strictly as a read-only `Interop` SQL/MSQ backend gated by `srx-policy`, keeping JavaScript filters disabled and TLS + RBAC enforced.

---

## Competitive Positioning and TCO

| Dimension | Apache Druid (`druid-39.0.0`) | Apache Pinot (`release-1.6.1`) | Apache Iceberg (`1.12.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Real-time OLAP & MSQ | User/agent OLAP & vector | Open table format | Multi-surface Rust ADE |
| Runtime | Java (JVM) | Java (JVM) | Spec + JVM/Rust libs | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for multi-node JVM clusters, deep object storage, metadata DBs, and quarterly upgrade operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data platform engineer:** Wants sub-second aggregations over streaming events with deep-storage retention.
* **Analytics developer:** Wants standard SQL and `multi-stage-query/` ingestion through `web-console/` and `jdbc-driver/`.
* **Security operator:** Wants TLS/RBAC across Router and Coordinator plus `druid.javascript.enabled=false`.
* **Switching costs and lock-in:** High for custom `extensions-contrib/` plugins, segment rollup schemas, and operational runbooks; SQL compatibility eases basic query transitions.

---

## STRIDE Threat Model

| Category | Risk in Apache Druid (`druid-39.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated Router or Coordinator access | Require TLS + RBAC; store creds in `srx-vault` |
| **Tampering** | Unauthorized ingestion spec or supervisor edits | Isolate Overlord/Coordinator APIs from agent roles |
| **Repudiation** | Unlogged SQL or MSQ queries from agents | Record queries inside `srx-telemetry` |
| **Information Disclosure** | Overbroad extension or datasource read scope | Enforce read-only SQL roles via `srx-policy` |
| **Denial of Service** | Unbounded MSQ or scan queries exhaust Historicals | Set query timeouts, lanes, and memory limits |
| **Elevation of Privilege** | Enabling `druid.javascript.enabled` on untrusted input | Keep JavaScript disabled by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `druid.javascript.enabled=true` RCE | Critical | Low | Cluster node compromise | Runtime config audit | Force `false`; rotate cluster credentials |
| Unauth Overlord/Coordinator exposure | High | Medium | Data wipe or malicious ingest | Network auth scan | Enable RBAC + TLS; restrict subnets |
| Broker/Historical OOM on heavy SQL | Medium | Medium | Query outage or restarts | JVM/query metrics | Tune query lanes and timeouts |
| Extension incompatibility on major bump | Medium | Medium | Failed startup on `39.0.0` | Staging smoke test | Align `extensions-contrib/` versions |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises running high-concurrency event analytics, clickstreams, and observability metrics. |
| **Positioning & Messaging** | Markets "a high performance real-time analytics database" (`druid.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via ASF releases, `apache/druid` (`14,108` stars), Docker, and Imply cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Imply commercial tier pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-hosted streaming quickstarts pull ops-heavy deployments toward managed Imply offerings. |
| **Ecosystem, Partnerships & Moats** | Deep ASF contributor community, `multi-stage-query/`, and broad `extensions-core/` library. |
| **Retention, Expansion & Risks** | Deep-storage segment archives retain orgs; `ClickHouse`, `StarRocks`, and `Pinot` challenge net-new wins. |

### Sharbh Counter-GTM Playbook

* **Fail-closed defaults:** Match Druid's default-off JS policy across all Sharbh connectors (`srx-policy`, `ADR-0008`).
* **Zero JVM overhead locally:** Use `srx-index` for local workspace search and call Druid strictly for remote analytics.
* **Vault-backed SQL auth:** Keep JDBC and HTTP tokens inside `srx-vault` rather than plain scripts.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Druid Effective Today

* Delivers mature `Apache-2.0` real-time analytics (`14,108` stars, `druid-39.0.0`) with deep storage, `multi-stage-query/`, `web-console/`, and rich extension points.

### 2. How Sharbh Outperforms or Uses It

* **Policy-gated SQL interop:** Queries Druid Router/SQL/MSQ endpoints read-only via `srx-mcp` / `srx-exec` with `srx-vault` token brokering (`ADR-0008`).
* **Security baseline verification:** Audits `druid.javascript.enabled=false`, TLS, and RBAC inside `srx-verify`.
* **Light local daemon:** Leaves multi-process JVM OLAP clusters outside `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Optional JavaScript execution hooks inside query or ingestion paths.
* Multi-role JVM deployment complexity for developer-side analytics.
* Broadly reachable Coordinator/Overlord control planes without fail-closed auth.

---

## Primary Sources

* [apache/druid Repository (Apache-2.0)](https://github.com/apache/druid)
* [Apache Druid Official Site](https://druid.apache.org/)
* [Apache Druid `druid-39.0.0` Release Notes](https://github.com/apache/druid/releases/tag/druid-39.0.0)
* [Apache Druid License Inventory](https://github.com/apache/druid/blob/master/licenses.yaml)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [Apache Pinot Dossier](../pinot/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
