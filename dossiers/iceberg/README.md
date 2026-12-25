# Apache Iceberg

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/iceberg](https://github.com/apache/iceberg) *(`iceberg.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** open table format reference implementation and engine integrations (`.agents/`, `.baseline/`, `.claude/`, `.github/`, `.palantir/`, `aliyun/`, `api/`, `arrow/`, `aws-bundle/`, `aws/`, `azure-bundle/`, `azure/`, `bigquery/`, `bundled-guava/`, `common/`, `core/`, `data/`, `dell/`, `delta-lake/`, `dev/`, `docker/`, `docs/`, `flink/`, `format/`, `gcp-bundle/`, `gcp/`, `gradle/`, `hive-metastore/`, `kafka-connect/`, `mr/`, `nessie/`, `open-api/`, `orc/`, `parquet/`, `project/`, `site/`, `snowflake/`, `spark/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Iceberg** (`apache/iceberg`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/iceberg` | SPDX `Apache-2.0` | release `apache-iceberg-1.12.0` | stars `9,522` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Table-format specification and Java library modules; operated via engines (`spark/`, `flink/`, `trino`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Open table format and JVM integration library. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web server (documentation lives in `site/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `apache/incubator-iceberg` redirects on GitHub to `apache/iceberg`.
* **Multi-language tags mix:** Git tags list legacy `pyiceberg-0.5.0` entries alongside main Java releases (`apache-iceberg-1.12.0`, `1.11.0`, `1.10.2`).
* **Agent config directories:** Repo root ships `.agents/` and `.claude/` alongside `.baseline/` and `.palantir/`.
* **GitHub Advisories API:** Returns `[]` on `apache/iceberg` (ASF tracks CVEs externally via ASF security channels).

---

## Core Concepts and Technical Mechanisms

* **Open table specification (`format/`, `open-api/`):** Defines versioned snapshot metadata, schema evolution, hidden partitioning, and REST catalog OpenAPI contracts.
* **Core JVM libraries (`api/`, `common/`, `core/`, `data/`):** Implements atomic metadata commits, manifest lists, and snapshot isolation across object stores.
* **Columnar file format adapters (`parquet/`, `orc/`, `arrow/`):** Abstracts reading/writing across Parquet, ORC, and Apache Arrow vector batches.
* **Compute engine integrations (`spark/`, `flink/`, `mr/`, `hive-metastore/`, `kafka-connect/`):** Plugs directly into [Apache Spark](../spark/README.md), [Apache Flink](../flink/README.md), and streaming ingestion pipelines.
* **Multi-cloud bundles (`aws/`, `aws-bundle/`, `azure/`, `azure-bundle/`, `gcp/`, `gcp-bundle/`, `aliyun/`, `dell/`):** Packages object-store and IAM adapters for major clouds.
* **Cross-catalog bridges (`nessie/`, `bigquery/`, `snowflake/`, `delta-lake/`):** Supports Nessie versioned catalogs, warehouse interop, and Delta metadata bridges.
* **`apache-iceberg-1.12.0` fixes (`2026-09-30`):** Fixes `ByteBufferInputStream.read()` to return `-1` at EOF (`#16167`), designates one Gradle cache writer across CI (`#16356`), and deduplicates search entries (`#16368`).
* **REST catalog credential boundary:** External engines like [Trino](../trino/README.md) (`CVE-2026-34214`) must redact vended REST catalog credentials out of query diagnostics.
* **Permissive ASF standard:** Carries `Apache-2.0` licensing under vendor-neutral Apache Software Foundation governance.
* **Java library vs. Rust ADE:** Sharbh consumes Iceberg tables indirectly through external engines (`Trino`, `Spark`, `DuckDB`, `Polars`) rather than linking JVM jars.
* **Why Sharbh uses it as Interop:** Sharbh treats Iceberg as an open `Apache-2.0` lakehouse format `Interop` target, checking REST catalog auth and credential redaction inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Engines["Spark / Flink / Trino / Polars"] --> Spec["Iceberg 1.12.0 format and open-api"]
    Spec --> Core["api / core / Manifest Snapshots"]
    Core --> Files["parquet / orc / arrow Data Files"]
    Core --> Cloud["aws / azure / gcp / nessie Catalogs"]
    Spec --> Srx["Sharbh srx-verify Catalog Audit"]
```

---

## Release Notes and Feature Evolution

* **`apache-iceberg-1.12.0` (`2026-09-30`, pushed `2026-12-24`, `9,522` stars, `Apache-2.0`):** Fixes `ByteBufferInputStream.read()` EOF `-1` return (`#16167`), uses a single Gradle cache writer across CI (`#16356`), and deduplicates website search entries (`#16368`).
* **Preceding releases:** `apache-iceberg-1.11.0` (`2026-05-20`) and `apache-iceberg-1.10.2` (`2026-05-18`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `api/`, `arrow/`, `aws/`, `azure/`, `bigquery/`, `common/`, `core/`, `data/`, `delta-lake/`, `flink/`, `format/`, `gcp/`, `hive-metastore/`, `kafka-connect/`, `nessie/`, `open-api/`, `orc/`, `parquet/`, `snowflake/`, `spark/`.
* **Configuration surface:** REST catalog OpenAPI settings, table properties (`format-version`, snapshot retention, write properties), and cloud IAM/vended-credential rules.
* **Keybindings:** Library and specification only; no interactive UI keybindings.

---

## Developer Workflow Analysis

1. **Pin `apache-iceberg-1.12.0+` in JVM engines:** Pick up the `ByteBufferInputStream.read()` EOF fix (`#16167`).
2. **Scope REST catalog vended credentials tightly:** Rotate short-lived tokens and keep them redacted from engine query JSON (`CVE-2026-34214`).
3. **Track ASF advisories directly:** Empty GitHub Advisories API does not replace ASF security bulletin monitoring.
4. **Consume via open formats from Sharbh:** Keep Java jars outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,522` stars on `apache/iceberg` (`Apache-2.0`), latest release `apache-iceberg-1.12.0`.
* **Catalog commit latency and scan speed:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/iceberg` (ASF tracks CVEs externally).
* **Vended-credential leakage downstream:** REST catalog token vending shifts credential-handling safety onto every consuming engine (see [Trino](../trino/README.md) `CVE-2026-34214`).
* **User pain points:** Complex multi-engine version compatibility matrices (`spark/`, `flink/`, `nessie/`), compaction/snapshot maintenance jobs, and Gradle dependency bloat (`bundled-guava/`).

---

## Architectural Trade-offs and Limitations

* **Engine-agnostic open format vs. operational catalog sprawl:** Decoupling table metadata (`format/`, `open-api/`) from compute avoids vendor lock-in across [Spark](../spark/README.md), [Flink](../flink/README.md), [Trino](../trino/README.md), and [Polars](../polars/README.md), yet forces teams to manage separate catalogs, compaction, and credential vending.
* **External format boundary:** Sharbh never embeds Java Iceberg jars inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Industry-standard `Apache-2.0` open table format (`9,522` stars, `1.12.0`) under ASF governance. | Complex engine/catalog version matrix and separate compaction maintenance burden. |
| Broad integrations (`spark/`, `flink/`, `arrow/`, `parquet/`, `nessie/`, `snowflake/`, `open-api/`). | Empty GitHub GHSA feed; downstream vended-cred leaks remain a recurring risk. |

| Opportunities | Threats |
| :--- | :--- |
| Lets Rust engines (`Polars`, `DataFusion`, `DuckDB`) share one lakehouse format with JVM fleets. | Competing table formats (`Delta Lake`, `Hudi`) split enterprise ecosystem mindshare. |
| OpenAPI REST catalog contract aligns smoothly with external `srx-verify` audits. | Fragmented vendor REST catalog extensions risk subtle lock-in. |

* **Strategic takeaway:** Model Apache Iceberg as an open `Apache-2.0` `Interop` format target, enforcing short-lived vended credentials and diagnostic redaction across consuming engines.

---

## Competitive Positioning and TCO

| Dimension | Apache Iceberg (`1.12.0`) | Delta Lake (`Interop`) | Apache Spark (`v4.3.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Role | Open table format + spec | Open table format | Compute engine | Multi-surface Rust ADE |
| Runtime | Spec + Java (Rust/Py peers) | Scala / Java / Rust | Scala / Java / Python | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for object storage, catalog hosting, metadata compaction, and multi-engine version upkeep.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Lakehouse architect:** Wants one vendor-neutral `Apache-2.0` table format shared across [Spark](../spark/README.md), [Flink](../flink/README.md), [Trino](../trino/README.md), and [Polars](../polars/README.md).
* **Data engineer:** Wants ACID snapshots, time travel, and hidden partitioning without rewriting Parquet pipelines.
* **Security engineer:** Wants short-lived REST catalog vended credentials and strict redaction in engine logs.
* **Switching costs and lock-in:** Low for underlying Parquet/Arrow files, moderate for catalog metadata pipelines and custom REST auth; engine compatibility friction can cause churn.

---

## STRIDE Threat Model

| Category | Risk in Apache Iceberg (`1.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen REST catalog tokens | Use short-lived scoped vended creds |
| **Tampering** | Unauthorized snapshot commits | Enforce catalog-level write RBAC |
| **Repudiation** | Missing audit log for DDL/commits | Enable REST catalog commit audit logs |
| **Information Disclosure** | Vended creds leaked in query JSON | Redact tokens in engine traces/errors |
| **Denial of Service** | Uncompacted tiny manifests / files | Schedule compaction & orphan cleanup |
| **Elevation of Privilege** | Overbroad bucket IAM prefix grants | Scope vended IAM policies per table |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Vended cred leak in consumer engine | High | Medium | Cross-table object-store access | Consumer CVE/log scan | Rotate creds; patch consumer (`Trino` `484+`) |
| Small-file manifest bloat | Medium | High | Slow planning across all engines | Manifest count alert | Run table compaction and expire snapshots |
| Engine/catalog version mismatch | Medium | High | Failed reads/writes | Compatibility matrix CI | Pin matching `1.12.x` integrations |
| Missed ASF CVE (empty GHSA API) | Low | Low | Unpatched Java reader bug | ASF bulletin watch | Track `iceberg.apache.org` security |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises, cloud data platforms, and lakehouse teams unifying multi-engine analytics over S3/GCS/Azure. |
| **Positioning & Messaging** | Markets "the open table format for analytic datasets" (`iceberg.apache.org`, `1.12.0`). |
| **Distribution & Acquisition Channels** | Distributed via ASF mirrors, `apache/iceberg` (`9,522` stars), Maven Central, and cloud warehouse adoption. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); cloud vendors monetize managed catalogs and compute (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Multi-vendor adoption (Snowflake, BigQuery, Spark, Trino) turns format neutrality into a moat. |
| **Ecosystem, Partnerships & Moats** | Unmatched cross-engine backing, OpenAPI REST catalog spec, and ASF neutrality. |
| **Retention, Expansion & Risks** | Petabyte table estates anchor teams; vendor catalog extensions risk fragmentation. |

### Sharbh Counter-GTM Playbook

* **Zero lock-in open formats:** Embrace Iceberg/Parquet/Arrow as external data exchange targets without linking Java jars (`ADR-0008`).
* **Short-lived credential discipline:** Never log or serialize vended REST catalog tokens (`srx-telemetry`, `srx-policy`).
* **External format checks:** Verify consumer engine patch floors inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Iceberg Effective Today

* Sets the vendor-neutral `Apache-2.0` lakehouse table standard (`9,522` stars, `1.12.0`) integrating `spark/`, `flink/`, `trino`, `polars`, `arrow/`, `parquet/`, and `open-api/`.

### 2. How Sharbh Outperforms or Uses It

* **External format interop:** Audits REST catalog credential hygiene and engine patch pins inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-JVM ADE core:** Keeps Sharbh free of Java runtime and `bundled-guava/` bloat.
* **Strict token redaction:** Prevents vended cloud tokens from leaking into trace logs or UI snapshots.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring multi-engine JVM compatibility matrices and `bundled-guava/` shading workarounds.
* Allowing vended cloud credentials to flow unredacted into downstream query diagnostics.
* Leaving GitHub tag feeds mixed across legacy `pyiceberg-*` and Java releases.

---

## Primary Sources

* [apache/iceberg Repository (Apache-2.0)](https://github.com/apache/iceberg)
* [Apache Iceberg Official Site](https://iceberg.apache.org/)
* [Apache Iceberg `apache-iceberg-1.12.0` Release](https://github.com/apache/iceberg/releases/tag/apache-iceberg-1.12.0)

---

## Cross-References

* [Trino Dossier](../trino/README.md)
* [Apache Spark Dossier](../spark/README.md)
* [Apache Flink Dossier](../flink/README.md)
* [Polars Dossier](../polars/README.md)
* [Apache DataFusion Dossier](../datafusion/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
