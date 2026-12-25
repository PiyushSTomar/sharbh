# Apache Hudi

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/hudi](https://github.com/apache/hudi) *(`hudi.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** incremental lakehouse table format and platform (`.github/`, `.idea/`, `.mvn/`, `conf/`, `dependencies/`, `docker/`, `hudi-agent-gateway/`, `hudi-ai-operator/`, `hudi-aws/`, `hudi-azure/`, `hudi-cli/`, `hudi-client/`, `hudi-common/`, `hudi-examples/`, `hudi-flink-datasource/`, `hudi-gcp/`, `hudi-hadoop-common/`, `hudi-hadoop-mr/`, `hudi-integ-test/`, `hudi-io/`, `hudi-kafka-connect/`, `hudi-lakehouse/`, `hudi-notebooks/`, `hudi-platform-service/`, `hudi-spark-datasource/`, `hudi-sync/`, `hudi-tests-common/`, `hudi-timeline-service/`, `hudi-trino/`, `hudi-utilities/`, `packaging/`, `release/`, `rfc/`, `scripts/`, `style/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Hudi** (`apache/hudi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/hudi` | SPDX `Apache-2.0` | release `release-1.2.1` | stars `6,419` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `hudi-cli/` interactive shell for table inspection, compaction, and rollback operations. |
| **TUI** | Partial | Interactive Spring Shell CLI REPL (`hudi-cli/`). |
| **Desktop GUI** | None | Headless JVM lakehouse table format and service suite. |
| **IDE** | None | No official IDE extension (`.idea/` holds repo dev settings only). |
| **Web** | None | No built-in admin web console (notebooks live in `hudi-notebooks/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect aliases (2):** `uber/hudi` and `apache/incubator-hudi` both redirect on GitHub to `apache/hudi`.
* **Three parallel maintenance lines (`2026-06` to `2026-10`):** Major `release-1.2.1` (`2026-09-24`), maintenance `release-1.1.2` (`2026-10-17`), and legacy `release-0.14.2` (`2026-06-08`).
* **Trino connector move (`RFC-105`, `#18837`):** `release-1.2.1` moves the Trino-Hudi connector into `hudi-trino/`, retiring `hudi-trino-bundle` after `1.2.0` in favor of non-shaded `org.apache.hudi:hudi-trino` built against Trino `483` and JDK `25`.
* **AI/agent directories:** Repo root includes `hudi-agent-gateway/` and `hudi-ai-operator/` alongside `rfc/`.

---

## Core Concepts and Technical Mechanisms

* **Transactional lakehouse engine (`hudi-common/`, `hudi-client/`, `hudi-timeline-service/`):** Manages copy-on-write and merge-on-read tables with incremental upserts, record indexing, and timeline metadata over cloud object stores.
* **Trino connector consolidation (`hudi-trino/`, `RFC-105`, `#18837`):** Publishes unshaded `org.apache.hudi:hudi-trino` against Trino `483` and JDK `25`, dropping `hudi-trino-bundle` after `1.2.0`.
* **Agent & AI modules (`hudi-agent-gateway/`, `hudi-ai-operator/`):** Adds agent gateway and operator modules directly inside the lakehouse monorepo.
* **Spark & Flink datasources (`hudi-spark-datasource/`, `hudi-flink-datasource/`):** Integrates incremental writes and streaming reads with [Apache Spark](../spark/README.md) and [Apache Flink](../flink/README.md).
* **Multi-cloud adapters (`hudi-aws/`, `hudi-azure/`, `hudi-gcp/`, `hudi-io/`):** Abstracts S3, ADLS, GCS, and low-level I/O routines cleanly.
* **Ingestion utilities (`hudi-utilities/`, `hudi-kafka-connect/`):** Runs continuous Streamer/DeltaStreamer ingestion directly from [Apache Kafka](../kafka/README.md) and object stores.
* **Catalog sync & platform (`hudi-sync/`, `hudi-platform-service/`, `hudi-lakehouse/`):** Synchronizes table metadata into Hive Metastore, Glue, and external catalogs.
* **Hadoop legacy bridges (`hudi-hadoop-common/`, `hudi-hadoop-mr/`):** Preserves compatibility with legacy MapReduce/Hive ecosystems.
* **Interactive admin shell (`hudi-cli/`):** Inspects commits, cleans orphaned files, and runs table compaction jobs manually.
* **JVM lakehouse footprint vs. Rust ADE:** Targets multi-node cloud data lakes, far outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh queries Hudi tables strictly through external engines (`Trino`, `Spark`, `Flink`) and tracks `RFC-105` artifact changes plus ASF advisories inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Ingest["Spark / Flink / Kafka Connect"] --> Hudi["Hudi 1.2.1 Core (Apache-2.0)"]
    Hudi --> Store["aws / azure / gcp Object Store"]
    Hudi --> Trino["hudi-trino (RFC-105 / JDK 25)"]
    Hudi --> AI["hudi-agent-gateway and ai-operator"]
    Hudi --> Srx["Sharbh srx-verify Format Audit"]
```

---

## Release Notes and Feature Evolution

* **`release-1.2.1` (`2026-09-24`, pushed `2026-12-25`, `6,419` stars, `Apache-2.0`):** Consolidates the Trino-Hudi connector into `hudi-trino/` (`RFC-105`, `#18837`), retiring `org.apache.hudi:hudi-trino-bundle` after `1.2.0` in favor of regular non-shaded `org.apache.hudi:hudi-trino` built against Trino `483` and JDK `25`.
* **Maintenance releases:** `release-1.1.2` (`2026-10-17`) and `release-0.14.2` (`2026-06-08`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `conf/`, `dependencies/`, `docker/`, `hudi-agent-gateway/`, `hudi-ai-operator/`, `hudi-aws/`, `hudi-azure/`, `hudi-cli/`, `hudi-client/`, `hudi-common/`, `hudi-flink-datasource/`, `hudi-gcp/`, `hudi-io/`, `hudi-kafka-connect/`, `hudi-platform-service/`, `hudi-spark-datasource/`, `hudi-sync/`, `hudi-timeline-service/`, `hudi-trino/`, `hudi-utilities/`, `rfc/`.
* **Configuration surface:** `hoodie.*` properties controlling copy-on-write vs. merge-on-read, timeline service, compaction schedules, cleaner retention, and catalog sync targets.
* **Keybindings:** `hudi-cli` interactive shell shortcuts only.

---

## Developer Workflow Analysis

1. **Migrate off `hudi-trino-bundle` (`RFC-105`):** Switch to unshaded `org.apache.hudi:hudi-trino` on Trino `483` / JDK `25`.
2. **Track ASF security bulletins directly:** Empty GitHub Advisories API does not replace ASF mailing list checks.
3. **Separate `1.2.x` from `1.1.x` / `0.14.x` pins:** GitHub Releases lists `release-1.1.2` newer by publish date than `release-1.2.1`.
4. **Consume externally from Sharbh:** Keep JVM lakehouse jars outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,419` stars on `apache/hudi` (`Apache-2.0`), latest major release `release-1.2.1`.
* **Upsert throughput and compaction RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/hudi` (ASF publishes CVEs externally).
* **Multi-branch release date ordering:** `release-1.1.2` (`2026-10-17`) published after `release-1.2.1` (`2026-09-24`), risking naive automated downgrade pins.
* **User pain points:** Steep `hoodie.*` configuration tuning, heavy Maven/shaded-bundle dependency trees, and intense table-format rivalry against [Apache Iceberg](../iceberg/README.md).

---

## Architectural Trade-offs and Limitations

* **Incremental upsert lakehouse vs. configuration complexity:** Native record indexing and streaming upserts shine on CDC-heavy lakes, yet expose hundreds of `hoodie.*` knobs and lag [Apache Iceberg](../iceberg/README.md) in multi-vendor catalog breadth.
* **External format boundary:** Sharbh never embeds Java Hudi jars; it models it strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive ASF `Apache-2.0` lakehouse (`6,419` stars, `1.2.1`) strong at incremental CDC upserts. | Steep `hoodie.*` tuning surface and empty GitHub GHSA feed. |
| Active `hudi-trino/` (`RFC-105`), `hudi-agent-gateway/`, and `hudi-ai-operator/` expansion. | Smaller star/mindshare base than [Apache Iceberg](../iceberg/README.md) (`9,522` stars). |

| Opportunities | Threats |
| :--- | :--- |
| Pairs naturally with [Debezium](../debezium/README.md) and [Apache Kafka](../kafka/README.md) CDC lakes. | [Apache Iceberg](../iceberg/README.md) dominates cross-vendor REST catalog standardization. |
| Unshaded `hudi-trino` jar cuts dependency conflicts on Trino `483+` / JDK `25`. | Overlapping `1.1.2` / `1.2.1` release dates confuse automated upgrade bots. |

* **Strategic takeaway:** Keep Apache Hudi as an external `Apache-2.0` `Interop` lakehouse option for CDC-heavy datasets while favoring open [Apache Iceberg](../iceberg/README.md) interoperability across newer engines.

---

## Competitive Positioning and TCO

| Dimension | Apache Hudi (`1.2.1`) | Apache Iceberg (`1.12.0`) | Delta Lake (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Core strength | Incremental CDC upserts | Multi-vendor open catalog | Spark/Databricks ecosystem | Multi-surface Rust ADE |
| Runtime | Java (Spark/Flink/Trino) | Spec + Java (Py/Rust peers) | Scala / Java / Rust | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for Spark/Flink compaction compute, timeline service memory, and object storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Streaming data engineer:** Wants fast CDC upserts and deletes landing from [Debezium](../debezium/README.md) / [Apache Kafka](../kafka/README.md) into object stores.
* **Trino platform team:** Wants clean unshaded `org.apache.hudi:hudi-trino` integration (`RFC-105`) without shaded jar conflicts.
* **Lakehouse operator:** Wants built-in `hudi-cli/` inspection and cleaning utilities across cloud buckets.
* **Switching costs and lock-in:** Low for underlying Parquet files, high for `hoodie.*` ingestion configs, timeline metadata, and compaction jobs; ecosystem gravity toward [Apache Iceberg](../iceberg/README.md) drives migration evaluation.

---

## STRIDE Threat Model

| Category | Risk in Apache Hudi (`1.2.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Exposed timeline service HTTP port | Bind internal services to private cluster nets |
| **Tampering** | Unauthenticated `hudi-utilities` writes | Enforce strict bucket IAM write scopes |
| **Repudiation** | Missing audit log for rollbacks | Record timeline/DDL audits externally |
| **Information Disclosure** | Overbroad bucket read IAM | Scope read-only roles per table prefix |
| **Denial of Service** | Uncompacted merge-on-read log bloat | Monitor compaction lag and file counts |
| **Elevation of Privilege** | Exposed `hudi-agent-gateway/` endpoints | Require auth/TLS before AI gateway routes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `hudi-trino-bundle` upgrade break | Medium | High | Broken Trino Hudi queries | Dependency scan | Migrate to unshaded `hudi-trino` (`RFC-105`) |
| Naive bot pins `1.1.2` over `1.2.1` | Low | Medium | Unintended minor downgrade | SemVer pin check | Compare numeric SemVer, not publish date |
| Merge-on-read compaction stall | High | Medium | Slow reader queries / OOM | Log-file count alert | Scale compaction jobs and tune cleaner |
| Missed ASF CVE (empty GHSA API) | Medium | Medium | Unpatched JVM connector | ASF bulletin watch | Track `hudi.apache.org` security updates |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises and streaming data teams running high-update CDC data lakes on S3/ADLS/GCS. |
| **Positioning & Messaging** | Markets "upserts, deletes and incremental processing on big data" (`hudi.apache.org`, `1.2.1`). |
| **Distribution & Acquisition Channels** | Distributed via ASF mirrors, `apache/hudi` (`6,419` stars), Maven Central, and Onehouse cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Onehouse and cloud vendors monetize managed Hudi (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | CDC upsert benchmarks convert Spark/Kafka teams into managed lakehouse services. |
| **Ecosystem, Partnerships & Moats** | Deep Uber heritage, ASF neutrality, `hudi-trino/`, and emerging `hudi-ai-operator/`. |
| **Retention, Expansion & Risks** | Streaming ingestion pipelines anchor teams; [Apache Iceberg](../iceberg/README.md) dominates mindshare. |

### Sharbh Counter-GTM Playbook

* **Unshaded artifact discipline:** Mirror `RFC-105` — avoid fragile shaded mega-bundles in external JVM audits (`srx-verify`, `ADR-0008`).
* **Compare SemVer, not publish date:** Guard automated dependency bots against picking `1.1.2` over `1.2.1`.
* **Keep local storage light:** Use embedded `MIT` [DuckDB](../duckdb/README.md) locally, touching Hudi only externally.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Hudi Effective Today

* Delivers an `Apache-2.0` incremental CDC lakehouse (`6,419` stars, `1.2.1`) with native Spark/Flink/Trino (`RFC-105`) support and new `hudi-agent-gateway/` modules.

### 2. How Sharbh Outperforms or Uses It

* **External lakehouse interop:** Reads Hudi tables strictly through external engines while auditing `RFC-105` artifact pins and ASF advisories in `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-JVM ADE core:** Keeps Sharbh free of Hadoop, Maven, and Spark runtime weight.
* **SemVer-strict audits:** Distinguishes `1.2.1` major releases from later-dated `1.1.2` backports.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing sprawling `hoodie.*` configuration matrices that hide performance footguns.
* Publishing patch backports chronologically ahead of newer major branches without clear stream metadata.
* Relying on empty GitHub Advisories feeds without automated vulnerability metadata.

---

## Primary Sources

* [apache/hudi Repository (Apache-2.0)](https://github.com/apache/hudi)
* [Apache Hudi Official Site](https://hudi.apache.org/)
* [Apache Hudi `release-1.2.1` Notes](https://github.com/apache/hudi/releases/tag/release-1.2.1)

---

## Cross-References

* [Apache Iceberg Dossier](../iceberg/README.md)
* [Trino Dossier](../trino/README.md)
* [Debezium Dossier](../debezium/README.md)
* [Apache Spark Dossier](../spark/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
