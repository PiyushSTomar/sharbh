# Apache Spark

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/spark](https://github.com/apache/spark) *(`spark.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Scala** / **Java** / **Python** unified analytics engine (tag-only GitHub releases; `.agents/`, `.github/`, `.mvn/`, `assembly/`, `bin/`, `binder/`, `build/`, `common/`, `conf/`, `connector/`, `core/`, `data/`, `dev/`, `docs/`, `examples/`, `graph/`, `graphx/`, `hadoop-cloud/`, `launcher/`, `licenses-binary/`, `licenses/`, `mllib-local/`, `mllib/`, `project/`, `python/`, `repl/`, `resource-managers/`, `sbin/`, `sql/`, `streaming/`, `tools/`, `udf/`, `ui-test/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Spark** (`apache/spark`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/spark` | SPDX `Apache-2.0` | release `v4.3.0` | stars `44,850` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `spark-submit`, `spark-shell`, `spark-sql`, `pyspark`, and admin scripts (`bin/`, `sbin/`, `launcher/`). |
| **TUI** | Partial | Interactive `spark-shell`, `spark-sql`, and `pyspark` REPLs (`repl/`). |
| **Desktop GUI** | None | Headless distributed JVM/Python analytics engine. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Built-in Spark Web UI (jobs, stages, SQL plans, executors; tested in `ui-test/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Non-alias redirect warning:** `mesos/spark` does not redirect to `apache/spark` and `apache/incubator-spark` returns `404`; do not register either as an alias.
* **Tag-only GitHub releases:** GitHub Releases API returns `[]`; latest stable tag is `v4.3.0` alongside `v4.2.1` and `v4.3.0-rc*` tags.
* **GitHub Advisories API:** Returns `[]` on `apache/spark`; ASF tracks Spark CVEs outside GitHub GHSAs.
* **Agent config directory:** Repo root ships `.agents/` alongside `connector/`, `udf/`, `hadoop-cloud/`, and `ui-test/`.

---

## Core Concepts and Technical Mechanisms

* **Unified execution core (`core/`, `sql/`, `streaming/`):** Runs batch DataFrames, Catalyst SQL plans, and Structured Streaming micro-batches over one distributed engine.
* **Polyglot authoring (`python/`, `repl/`, `udf/`):** Supports Scala, Java, SQL, and PySpark APIs plus modular UDF execution paths (`udf/`).
* **Connectors & cloud integration (`connector/`, `hadoop-cloud/`):** Isolates streaming, Kafka, Avro, Protobuf, and cloud object-store connectors cleanly outside `core/`.
* **ML & Graph libraries (`mllib/`, `mllib-local/`, `graph/`, `graphx/`):** Bundles distributed machine-learning pipelines and graph computation modules.
* **Resource managers (`resource-managers/`, `launcher/`):** Schedules executor fleets over Kubernetes, YARN, Mesos-legacy, or standalone clusters.
* **Build & packaging (`assembly/`, `build/`, `project/`, `.mvn/`):** Produces unified JVM distributions alongside `licenses/` and `licenses-binary/` inventories.
* **Interactive REPLs & notebooks (`repl/`, `binder/`, `examples/`):** Ships runnable Scala/Python/SQL interactive shells and example datasets (`data/`).
* **UI verification (`ui-test/`):** Tests the Spark Web UI displaying stage DAGs, shuffle metrics, and SQL query plans.
* **Permissive ASF governance:** Carries `Apache-2.0` licensing under Apache Software Foundation oversight with massive `44,850`-star reach.
* **Cluster JVM footprint vs. local DuckDB:** Targets multi-node ETL and lakehouse jobs, whereas Sharbh runs local analytical SQL inside embedded `MIT` [DuckDB](../duckdb/README.md).
* **Why Sharbh uses it as Interop:** Sharbh triggers or audits external Spark jobs strictly over cluster/Spark Connect/CLI APIs while tracking ASF advisories and UI/RPC auth inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Job["PySpark / SQL / Scala Job"] --> Driver["Spark 4.3.0 Driver (Apache-2.0)"]
    Driver --> RM["resource-managers (K8s / YARN)"]
    RM --> Exec["Distributed Executors (sql / streaming / mllib)"]
    Exec --> Cloud["connector and hadoop-cloud Storage"]
    Driver --> Srx["Sharbh srx-verify Job Audit"]
```

---

## Release Notes and Feature Evolution

* **`v4.3.0` (latest stable Git tag, pushed `2026-12-25`, `44,850` stars, `Apache-2.0`):** GitHub Releases API returns `[]`; active `4.x` line includes `v4.3.0` (after `v4.3.0-rc1`–`rc3`) and `v4.2.1`.
* **Notable root dirs:** `.agents/`, `connector/`, `udf/`, `ui-test/`, `hadoop-cloud/`, `mllib/`, `graphx/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `assembly/`, `bin/`, `common/`, `conf/`, `connector/`, `core/`, `graph/`, `graphx/`, `hadoop-cloud/`, `launcher/`, `mllib/`, `python/`, `repl/`, `resource-managers/`, `sbin/`, `sql/`, `streaming/`, `tools/`, `udf/`, `ui-test/`.
* **Configuration surface:** `spark-defaults.conf`, `spark-env.sh`, `--conf` CLI flags, RPC auth (`spark.authenticate`), TLS configs, and executor sizing properties.
* **Keybindings:** `spark-shell` / `pyspark` / `spark-sql` REPL shortcuts only.

---

## Developer Workflow Analysis

1. **Pin stable tags (`v4.3.0` / `v4.2.1`):** Track ASF security bulletins directly because GitHub Releases and Advisories APIs return `[]`.
2. **Enable RPC authentication and ACLs:** Protect driver/executor channels and restrict Spark Web UI exposure.
3. **Prefer `DuckDB` for single-node ETL:** Run local Parquet/CSV workloads in process instead of launching JVM Spark sessions.
4. **Orchestrate externally from Sharbh:** Keep JVM/PySpark workers outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `44,850` stars on `apache/spark` (`Apache-2.0`), stable Git tag `v4.3.0`.
* **Shuffle throughput and executor RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/spark` (ASF publishes Spark CVEs on project security pages and mailing lists).
* **Python + JVM dual surface:** Combining `python/` UDFs, JVM deserialization, and Web UI endpoints requires careful network ACLs and `spark.authenticate`.
* **User pain points:** Steep driver/executor memory tuning, shuffle skew/OOM failures, slow JVM cold starts for small jobs, and empty GitHub Releases/Advisories APIs.

---

## Architectural Trade-offs and Limitations

* **Massive unified analytics scale vs. cold-start & tuning weight:** Combining SQL, streaming, ML, and graph APIs under one `Apache-2.0` engine enables enterprise lakehouses, yet brings heavy JVM overhead and complex memory tuning unsuited to small local tasks.
* **External compute boundary:** Sharbh never embeds Spark; it targets external Spark clusters strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Iconic `Apache-2.0` analytics engine (`44,850` stars, tag `v4.3.0`) spanning SQL, streaming, Python, ML, and graphs. | Heavy JVM cold starts, shuffle/OOM tuning, and empty GitHub Releases/Advisories APIs. |
| Broad `connector/`, `hadoop-cloud/`, and `resource-managers/` ecosystem under ASF governance. | Dual Python/JVM serialization overhead and Web UI/RPC security hardening burden. |

| Opportunities | Threats |
| :--- | :--- |
| Seamless external compute tier paired with local `MIT` [DuckDB](../duckdb/README.md) in `srx-index`. | Single-node engines (DuckDB, Polars) absorb workloads that used to require Spark clusters. |
| `.agents/` repo adoption reflects rising agentic data-engineering workflows. | Cloud warehouses and [Trino](../trino/README.md) compete on lower interactive SQL latency. |

* **Strategic takeaway:** Keep Apache Spark as an external `Apache-2.0` `Interop` batch/lakehouse engine, defaulting local workstation analytics to embedded `MIT` [DuckDB](../duckdb/README.md) and tracking ASF advisories in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Apache Spark (`v4.3.0`) | Apache Flink (`release-2.4.0`) | Trino (`484`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary strength | Unified batch/ETL/ML | Stateful event-time streaming | Federated interactive SQL | Multi-surface Rust ADE |
| Runtime | Scala / Java / Python | Java / Python | Java JVM | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; enterprise spend centers on cluster compute, shuffle storage, managed platforms, and Spark tuning expertise.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants scalable batch ETL, Delta/Iceberg writes, and PySpark notebooks under `Apache-2.0`.
* **ML platform team:** Wants distributed feature engineering (`mllib/`, `sql/`) running across Kubernetes (`resource-managers/`).
* **Security engineer:** Wants enforced `spark.authenticate`, locked Web UIs, and ASF CVE visibility.
* **Switching costs and lock-in:** Low for standard SQL and Parquet/Iceberg outputs, high for sprawling PySpark UDFs and legacy RDD jobs; cluster cost and cold starts push smaller jobs toward [DuckDB](../duckdb/README.md).

---

## STRIDE Threat Model

| Category | Risk in Apache Spark (`v4.3.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated RPC or UI callers | Enable `spark.authenticate` + TLS |
| **Tampering** | Unsafe deserialization / UDF injection | Pin signed artifacts; isolate executors |
| **Repudiation** | Unlogged batch submissions | Capture external job audit trails |
| **Information Disclosure** | Exposed Web UI env/config vars | Scrub secrets; restrict UI to private net |
| **Denial of Service** | Shuffle skew / driver OOM | Cap executor memory and job timeouts |
| **Elevation of Privilege** | Arbitrary PySpark worker execution | Sandbox Kubernetes executor pods |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauthenticated Spark RPC/UI | High | Low | Cluster takeover / secret leak | Config audit | Enable `spark.authenticate` + network ACL |
| Missed ASF CVE (empty GHSA API) | High | Medium | Unpatched driver/executor | ASF bulletin feed | Upgrade to latest `4.3.x` / `4.2.x` tag |
| Shuffle skew driver/executor OOM | Medium | High | Failed nightly ETL SLAs | Stage retry alert | Repartition keys; tune memory overhead |
| Python/JVM version skew | Medium | High | Runtime worker crash | Lockfile check | Pin matching PySpark & JDK images |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises, lakehouse teams, and data-science orgs running large-scale batch/ML pipelines. |
| **Positioning & Messaging** | Markets "a unified analytics engine for large-scale data processing" (`spark.apache.org`, `v4.3.0`). |
| **Distribution & Acquisition Channels** | Distributed via ASF mirrors, `apache/spark` (`44,850` stars), PyPI (`pyspark`), and cloud platforms. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Databricks and cloud vendors monetize managed Spark (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | PySpark ubiquity drives massive enterprise cloud-lakehouse consumption. |
| **Ecosystem, Partnerships & Moats** | Dominant PySpark API, ASF neutrality, `connector/` ecosystem, and lakehouse format gravity. |
| **Retention, Expansion & Risks** | Extensive ETL estates anchor users; DuckDB/Polars peel away single-node jobs. |

### Sharbh Counter-GTM Playbook

* **Single-node native default:** Use embedded `MIT` [DuckDB](../duckdb/README.md) in `srx-index` before ever recommending external JVM clusters.
* **Scrub UI/env secrets:** Mirror Spark Web UI hardening by redacting env vars and credentials in every Sharbh diagnostic view (`srx-telemetry`, `ADR-0008`).
* **External advisory hygiene:** Never equate an empty GitHub Advisories API with zero CVEs for ASF projects.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Spark Effective Today

* Leads `Apache-2.0` unified batch, SQL, streaming, and ML processing (`44,850` stars, tag `v4.3.0`) with massive PySpark and `connector/` reach.

### 2. How Sharbh Outperforms or Uses It

* **External batch/ETL target:** Audits `spark.authenticate`, Web UI exposure, and ASF CVE status inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-JVM local analytics:** Handles workstation SQL/Parquet workloads natively inside `MIT` [DuckDB](../duckdb/README.md).
* **No cluster startup drag:** Keeps Sharbh interactive tooling instant and low-RSS in pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring distributed JVM clusters and Python/JVM serialization for single-node datasets.
* Exposing environment variables or config secrets via unauthenticated web dashboards.
* Operating without machine-readable GitHub Releases or GHSA feeds.

---

## Primary Sources

* [apache/spark Repository (Apache-2.0)](https://github.com/apache/spark)
* [Apache Spark Official Site](https://spark.apache.org/)
* [Apache Spark `v4.3.0` Git Tag](https://github.com/apache/spark/releases/tag/v4.3.0)

---

## Cross-References

* [Apache Flink Dossier](../flink/README.md)
* [Trino Dossier](../trino/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [Apache Airflow Dossier](../airflow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
