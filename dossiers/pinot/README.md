# Apache Pinot

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/pinot](https://github.com/apache/pinot) *(`pinot.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** real-time distributed OLAP and vector-search database (`pinot-controller/`, `pinot-broker/`, `pinot-server/`, `pinot-minion/`, `pinot-core/`, `pinot-segment-local/`, `pinot-segment-spi/`, `pinot-query-planner/`, `pinot-query-runtime/`, `pinot-query-planner-spi/`, `pinot-timeseries/`, `pinot-connectors/`, `pinot-clients/`, `pinot-plugins/`, `pinot-materialized-view/`, `pinot-sql-ddl/`, `pinot-tools/`, `helm/`, `docker/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Pinot** (`apache/pinot`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/pinot` | SPDX `Apache-2.0` | release `release-1.6.1` | stars `6,189` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Admin and launcher utilities inside `pinot-tools/`, `scripts/`, and `mvnw`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Server cluster with web console. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `.claude/`, and SQL/client libraries in `pinot-clients/`. |
| **Web** | Full | Controller web console serves table inspection, segment status, and SQL query testing. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet-specific UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `apache/incubator-pinot` redirects on GitHub to `apache/pinot`.
* **Verified repository scale:** `6,189` stars, `1,545` forks, and `1,224` open issues on `apache/pinot`.
* **Security & dependency hygiene:** Includes `.trivyignore`, `pinot-dependency-verifier/`, `pinot-dependency-patches/`, and `compatibility-verifier/`.
* **Time-series & vector support:** Ships `pinot-timeseries/` and vector-search capabilities noted in upstream description for user-facing and agent-facing apps.

---

## Core Concepts and Technical Mechanisms

* **Control plane (`pinot-controller/`):** Manages cluster state, table configs, schemas, and segment assignments with Apache Helix coordination.
* **Query routing (`pinot-broker/`, `pinot-query-planner/`, `pinot-query-runtime/`):** Parses SQL, executes multi-stage queries, and scatters/gathers results from servers.
* **Storage & indexing (`pinot-server/`, `pinot-segment-local/`, `pinot-segment-spi/`, `pinot-core/`):** Stores immutable and real-time columnar segments with inverted, star-tree, and vector indexes.
* **Background maintenance (`pinot-minion/`):** Runs offline compaction, rollup, merge, and purge tasks away from latency-sensitive queries.
* **Ingestion connectors (`pinot-plugins/`, `pinot-connectors/`):** Pulls streaming events from sources such as Kafka and batch files from object storage.
* **Time-series engine (`pinot-timeseries/`):** Adds specialized time-series execution alongside low-latency SQL.
* **Why Sharbh uses it as Interop:** Sharbh never embeds a JVM OLAP cluster in `srxd`; it queries external Pinot broker endpoints read-only via `srx-mcp` or `srx-exec` with RBAC enabled and Groovy script transforms disabled (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    App["Sharbh / App Query"] --> Broker["pinot-broker + query-runtime"]
    Ctrl["pinot-controller (Helix)"] --> Server["pinot-server (Segments)"]
    Stream["Streaming / Batch Sources"] --> Server
    Broker --> Server
    Minion["pinot-minion (Compaction)"] --> Server
```

---

## Release Notes and Feature Evolution

* **`release-1.6.1` (`2026-12-11`, pushed `2026-12-25`, `6,189` stars, `Apache-2.0`):** Latest patch release in the `1.6.x` line for low-latency SQL and vector search.
* **Preceding tags:** `release-1.6.0` (`2026-10-23`) and `release-1.5.1` (`2026-06-05`) maintain active ASF release cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Deployment layout:** `helm/`, `docker/`, `config/`, and `RELEASE_POLICY.md`.
* **Build & verification:** `pom.xml`, `pinot-bom/`, `pinot-compatibility-verifier/`, `pinot-java17-client-verifier/`, and `zensical.toml`.
* **Runtime roles:** Separate configurations for controller, broker, server, and minion processes plus table/schema JSON definitions.
* **Keybindings:** Browser navigation inside the controller console only.

---

## Developer Workflow Analysis

1. **Provision cluster:** Deploy controller, broker, server, minion, and ZooKeeper/Helix via `helm/` or `docker/`.
2. **Define schema & table:** Register typed column schemas, indexes, and ingestion plugins from `pinot-plugins/`.
3. **Verify compatibility:** Run `pinot-compatibility-verifier/` before rolling upgrades from `1.5.x` to `1.6.1`.
4. **Query from Sharbh:** Call broker SQL/vector endpoints read-only through `srx-mcp` with tokens brokered by `srx-vault` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,189` stars, `1,545` forks, and `1,224` open issues on `apache/pinot` (`Apache-2.0`).
* **P99 query latency and cluster RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `apache/pinot` GitHub repository endpoint as of `2026-12-26`; ASF tracks vulnerabilities through `security@apache.org` and NVD.
* **Groovy/script transform risk:** Dynamic script transform functions expand arbitrary code-execution exposure if left enabled on untrusted table configs.
* **Control-plane exposure:** Unauthenticated controller, broker, or ZooKeeper/Helix endpoints allow cluster tampering or unauthorized reads.
* **User pain points:** Multi-role JVM operational complexity, `1,224` open issues, and careful schema/segment tuning required for low-latency multi-stage queries.

---

## Architectural Trade-offs and Limitations

* **Ultra-low-latency user-facing OLAP vs. cluster ops weight:** Dedicated controller, broker, server, minion, and coordination processes deliver fast concurrent serving, yet require substantial cluster footprint and Java tuning.
* **External analytics target:** Sharbh keeps Pinot strictly as an external `Interop` database target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` ASF project (`6,189` stars, `release-1.6.1`) targeting low-latency SQL and vector search. | Heavy multi-role JVM cluster with ZooKeeper/Helix coordination overhead. |
| Dedicated `pinot-minion/` compaction and `pinot-timeseries/` extensions. | Large backlog (`1,224` open issues) and steep tuning curve for multi-stage queries. |

| Opportunities | Threats |
| :--- | :--- |
| Vector search and low-latency SQL fit agent-facing analytics workloads. | `Apache Druid` (`druid-39.0.0`, `14,108` stars) and `StarRocks`/`Doris` compete directly in real-time OLAP. |
| ASF governance avoids single-vendor source-available license drift. | Dynamic script transforms and unauthenticated control planes invite critical incidents. |

* **Strategic takeaway:** Consume Apache Pinot strictly as a read-only `Interop` SQL/vector backend via `srx-mcp` and `srx-policy`, disabling script transforms and requiring RBAC and TLS.

---

## Competitive Positioning and TCO

| Dimension | Apache Pinot (`release-1.6.1`) | Apache Druid (`druid-39.0.0`) | Apache Iceberg (`1.12.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | User/agent-facing OLAP & vector | Real-time OLAP & MSQ | Open table format | Multi-surface Rust ADE |
| Runtime | Java (JVM) | Java (JVM) | Spec + JVM/Rust libs | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund multi-node JVM clusters, ZooKeeper/Helix coordination, object storage, and on-call operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data platform engineer:** Wants predictable low-latency SQL over real-time streams for external users and agents.
* **Backend developer:** Wants SQL and vector-search endpoints with isolated compaction via `pinot-minion/`.
* **Security operator:** Wants TLS, RBAC, locked control planes, and disabled Groovy script transforms.
* **Switching costs and lock-in:** Moderate to high for custom star-tree indexes, segment pipelines, and multi-stage SQL tuning; standard SQL reduces basic query lock-in.

---

## STRIDE Threat Model

| Category | Risk in Apache Pinot (`release-1.6.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated broker or controller APIs | Require TLS + RBAC; store tokens in `srx-vault` |
| **Tampering** | Unauthorized table config or ZooKeeper edits | Restrict controller/ZK network planes |
| **Repudiation** | Unlogged broker queries from agents | Audit external queries inside `srx-telemetry` |
| **Information Disclosure** | Overbroad table reads across tenants | Enforce table-level RBAC and read-only scopes |
| **Denial of Service** | Heavy multi-stage SQL exhausts broker/server memory | Enforce query timeouts and row caps |
| **Elevation of Privilege** | Groovy/script transform execution in ingestion | Disable script transforms in table configs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Script transform RCE via untrusted table config | Critical | Low | Server JVM compromise | Config policy scan | Disable Groovy/script transforms; lock controller |
| Unauthenticated controller/broker exposure | High | Medium | Data leak or table drop | Network auth probe | Enable TLS + RBAC; isolate subnets |
| Multi-stage query OOM spike | Medium | Medium | Elevated P99 or broker restart | Broker memory metrics | Set query timeouts and concurrency caps |
| Incompatible rolling upgrade | Medium | Low | Segment read errors | `pinot-compatibility-verifier/` | Follow `RELEASE_POLICY.md` upgrade order |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | High-scale product teams serving user-facing and agent-facing real-time analytics. |
| **Positioning & Messaging** | Markets "a real-time analytics database for low-latency SQL and vector search" (`pinot.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via ASF releases, `apache/pinot` (`6,189` stars), Docker, Helm, and StarTree cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); StarTree managed cloud pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Real-time streaming POCs convert ops-constrained teams to managed StarTree offerings. |
| **Ecosystem, Partnerships & Moats** | ASF governance, LinkedIn/Uber lineage, and combined SQL + vector-search roadmap. |
| **Retention, Expansion & Risks** | Embedded user-facing dashboards retain teams; `Druid`, `StarRocks`, and `Doris` compete closely. |

### Sharbh Counter-GTM Playbook

* **Read-only agent queries:** Gate external OLAP queries with `srx-policy` so agents never mutate table configs or control planes (`ADR-0008`).
* **Zero dynamic script transforms:** Reject Groovy-style ingestion script evaluation in Sharbh verification baselines (`srx-verify`).
* **Pure-Rust local index:** Use `srx-index` for local developer search and reserve Pinot strictly for production analytics clusters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Pinot Effective Today

* Delivers low-latency `Apache-2.0` SQL and vector search over streaming and batch data (`6,189` stars, `release-1.6.1`) with dedicated `pinot-minion/` maintenance and `pinot-timeseries/`.

### 2. How Sharbh Outperforms or Uses It

* **External SQL/vector interop:** Queries Pinot brokers read-only via `srx-mcp` / `srx-exec` while brokering tokens in `srx-vault` (`ADR-0008`).
* **Policy-enforced hygiene:** Audits RBAC, TLS, and disabled script transforms inside `srx-verify` and `srx-policy`.
* **Zero JVM runtime in `srxd`:** Keeps Sharbh's local footprint light by delegating production OLAP externally.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Dynamic script transform execution paths inside ingestion pipelines.
* Heavy multi-role JVM and ZooKeeper/Helix operational dependency inside developer tooling.
* Permissive unauthenticated control-plane defaults in starter deployments.

---

## Primary Sources

* [apache/pinot Repository (Apache-2.0)](https://github.com/apache/pinot)
* [Apache Pinot Official Site](https://pinot.apache.org/)
* [Apache Pinot `release-1.6.1` Notes](https://github.com/apache/pinot/releases/tag/release-1.6.1)
* [Apache Pinot Release Policy](https://github.com/apache/pinot/blob/master/RELEASE_POLICY.md)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [Apache Druid Dossier](../druid/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
