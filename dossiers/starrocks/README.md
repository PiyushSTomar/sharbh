# StarRocks

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [StarRocks/starrocks](https://github.com/StarRocks/starrocks) *(`starrocks.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** FE + **C++** BE MPP analytical database (`.claude/`, `.github/`, `be/`, `bin/`, `build-support/`, `community/`, `conf/`, `contrib/`, `docker/`, `docs/`, `extra/`, `fe/`, `format-sdk/`, `fs_brokers/`, `gensrc/`, `handbook/`, `images/`, `java-extensions/`, `licenses-binary/`, `licenses/`, `nix/`, `packaging/`, `test/`, `thirdparty/`, `tools/`, `webroot/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **StarRocks** (`StarRocks/starrocks`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `StarRocks/starrocks` | SPDX `Apache-2.0` | release `4.2.1` | stars `12,377` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | FE/BE server launchers, admin scripts, and MySQL-protocol client compatibility (`bin/`, `tools/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless MPP analytical database cluster. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Built-in FE HTTP monitoring/status web interface (`webroot/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **`remote_io_scheduler_enable` default flip (`4.2.1`, `#85927`):** Defaults to `true` (previously `false`) on shared-data BE nodes using Data Cache and StarCache; set `false` at startup to opt out.
* **Geospatial polygon overlay guards (`4.2.1`):** Adds per-function coordinate, estimated-work, and output limits on `ST_Union`, `ST_Difference`, `ST_SymDifference`, and `ST_Intersection`.
* **Agent config directory:** Repo root includes `.claude/` alongside `format-sdk/`, `fs_brokers/`, `java-extensions/`, and `nix/`.
* **GitHub Advisories API:** Returns `[]` on `StarRocks/starrocks`.

---

## Core Concepts and Technical Mechanisms

* **FE / BE MPP architecture (`fe/`, `be/`):** Separates Java Frontend (`fe/`) SQL planning and metadata coordination from C++ Backend (`be/`) vectorized execution and columnar storage.
* **Shared-data caching (`4.2.1`, `#85927`):** Activates `remote_io_scheduler_enable=true` by default when Data Cache and StarCache run on shared-data nodes.
* **Polygon overlay bounds (`4.2.1`):** Caps input coordinates, estimated work, and output sizes for `ST_Union`, `ST_Difference`, `ST_SymDifference`, and `ST_Intersection`.
* **Format SDK & Java extensions (`format-sdk/`, `java-extensions/`):** Exposes open table-format readers and JVM extension hooks outside the C++ engine.
* **Filesystem brokers (`fs_brokers/`):** Bridges legacy storage endpoints alongside direct object-store access.
* **Thrift/Protobuf code generation (`gensrc/`):** Generates cross-language RPC bindings connecting Java FE and C++ BE nodes.
* **Reproducible build & Nix packaging (`build-support/`, `nix/`, `packaging/`):** Ships Linux/container packaging plus Nix build definitions.
* **MySQL wire compatibility:** Serves BI tools and SQL clients directly over standard MySQL-compatible listeners without custom drivers.
* **Active patch cadence (`2026-11` to `2026-12`):** Published `4.1.8` (`2026-11-24`), `4.2.0` (`2026-12-11`), and `4.2.1` (`2026-12-22`).
* **C++ BE cluster vs. local DuckDB:** Excels at concurrent multi-user OLAP serving, while Sharbh runs zero-daemon workstation analytics in embedded `MIT` [DuckDB](../duckdb/README.md).
* **Why Sharbh uses it as Interop:** Sharbh queries external StarRocks clusters over read-only SQL/MySQL endpoints and audits `4.2.1+` config defaults and TLS posture inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    BI["BI / SQL / Agent Client"] --> FE["StarRocks 4.2.1 FE (Java)"]
    FE --> BE["StarRocks BE (C++ Vectorized)"]
    BE --> Cache["Data Cache + StarCache Scheduler"]
    BE --> Lake["Object Store / Iceberg / Hive"]
    FE --> Srx["Sharbh srx-verify Read-Only Audit"]
```

---

## Release Notes and Feature Evolution

* **`4.2.1` (`2026-12-22`, pushed `2026-12-25`, `12,377` stars, `Apache-2.0`):** Flips `remote_io_scheduler_enable` BE default to `true` (`#85927`) for shared-data nodes with Data Cache and StarCache; adds coordinate/work/output caps on `ST_Union`, `ST_Difference`, `ST_SymDifference`, and `ST_Intersection`.
* **Preceding releases:** `4.2.0` (`2026-12-11`) and `4.1.8` (`2026-11-24`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `be/`, `bin/`, `build-support/`, `conf/`, `contrib/`, `docker/`, `fe/`, `format-sdk/`, `fs_brokers/`, `gensrc/`, `java-extensions/`, `nix/`, `packaging/`, `tools/`, `webroot/`.
* **Configuration surface:** `fe.conf` and `be.conf` properties (including `remote_io_scheduler_enable`), object-store cache limits, MySQL listener TLS, and RBAC SQL grants.
* **Keybindings:** Headless cluster and web status console only.

---

## Developer Workflow Analysis

1. **Test `4.2.1` `remote_io_scheduler_enable` default in staging:** Verify latency and cache behavior before rollout; set `false` to opt out if needed.
2. **Audit geospatial query caps:** Confirm polygon overlay queries stay within `4.2.1` coordinate and work bounds.
3. **Isolate FE/BE internal RPC ports:** Require TLS/auth on MySQL client ports and restrict `webroot/` status endpoints.
4. **Keep local OLAP inside DuckDB:** Connect to StarRocks strictly as an external `Interop` target (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,377` stars on `StarRocks/starrocks` (`Apache-2.0`), latest release `4.2.1`.
* **OLAP query latency and BE RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `StarRocks/starrocks` (audit release notes and upstream security bulletins directly).
* **C++ BE attack surface:** Vectorized native execution and third-party native libraries (`thirdparty/`) require strict network isolation and timely patching.
* **User pain points:** Dual Java/C++ operations complexity, behavior changes like `remote_io_scheduler_enable` flipping defaults in a `.1` patch (`4.2.1`), and overlapping feature parity debates against [Apache Doris](../doris/README.md).

---

## Architectural Trade-offs and Limitations

* **Vectorized C++ OLAP speed vs. operational complexity:** Splitting Java FE planning from C++ BE execution delivers sub-second concurrent analytical queries over lakes and local storage, yet adds dual-runtime tuning, `thirdparty/` builds, and FE/BE upgrade choreography.
* **External DB boundary:** Sharbh never embeds StarRocks; it connects strictly over external read-only SQL traits.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` MPP database (`12,377` stars, `4.2.1`) with vectorized C++ BE and MySQL wire compat. | Dual Java FE + C++ BE operational complexity and large `thirdparty/` native surface. |
| Active shared-data caching (`#85927`), `format-sdk/`, and geospatial DoS guards (`4.2.1`). | Empty GitHub GHSA feed; default behavior flips inside patch release `4.2.1`. |

| Opportunities | Threats |
| :--- | :--- |
| Strong `Apache-2.0` lakehouse analytics engine complementing [Trino](../trino/README.md) and [Apache Doris](../doris/README.md). | [Apache Doris](../doris/README.md) (`16,355` stars) and ClickHouse compete aggressively on mindshare. |
| MySQL-wire clients let external tools connect without bespoke drivers. | Serverless cloud warehouses lower operational barriers for mid-size teams. |

* **Strategic takeaway:** Keep StarRocks as an external `Apache-2.0` `Interop` MPP analytics target, verifying `4.2.1+` scheduler defaults and read-only SQL grants inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | StarRocks (`4.2.1`) | Apache Doris (`4.2.0`) | Trino (`484`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Java FE + C++ BE | Java FE + C++ BE | Java JVM | Pure Rust |
| Wire protocol | MySQL-compatible | MySQL-compatible | Trino HTTP/SQL | Local DuckDB/SQLite |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for high-memory C++ BE nodes, object-store caching SSDs, and FE/BE cluster SRE ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data platform engineer:** Wants sub-second, concurrent customer-facing OLAP over both local tables and Iceberg/Hive lakes.
* **Analytics team:** Wants MySQL-compatible BI dashboards backed by shared-data caching (`StarCache`).
* **Security engineer:** Wants bounded SQL/geospatial execution (`4.2.1` polygon caps) and isolated FE/BE internal ports.
* **Switching costs and lock-in:** Low for standard MySQL-dialect reads and open Iceberg tables, moderate for proprietary materialized views and `be.conf` tuning; operational overhead triggers churn toward managed warehouses or [Apache Doris](../doris/README.md).

---

## STRIDE Threat Model

| Category | Risk in StarRocks (`4.2.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Weak MySQL listener auth | Require TLS and strong credentials externally |
| **Tampering** | Unauthorized DDL / lake writes | Bind agents to read-only SQL roles |
| **Repudiation** | Unlogged BI/agent queries | Route audit logs to external SIEM |
| **Information Disclosure** | Exposed `webroot/` status UI | Restrict FE HTTP admin ports privately |
| **Denial of Service** | Unbounded polygon overlay work | Upgrade to `4.2.1+` overlay caps |
| **Elevation of Privilege** | Unsafe UDF / `java-extensions/` | Disable untrusted custom extensions |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `4.2.1` scheduler default shift | Medium | Medium | Cache latency/I/O drift | p99 query alert | Set `remote_io_scheduler_enable=false` |
| Runaway geospatial overlay query | Medium | Low | BE CPU/memory spike | Query CPU alert | Upgrade to `4.2.1+` limit enforcement |
| Exposed FE/BE internal RPC port | High | Low | Cluster control breach | Network policy audit | Isolate internal Thrift/HTTP listeners |
| Missed native C++ CVE (empty GHSA) | High | Medium | Unpatched BE node | Release notes watch | Track upstream releases proactively |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Real-time analytics teams, SaaS customer-facing BI builders, and lakehouse operators. |
| **Positioning & Messaging** | Markets "a next-gen, high-performance analytical data warehouse" (`starrocks.io`, `4.2.1`). |
| **Distribution & Acquisition Channels** | Distributed via `StarRocks/starrocks` (`12,377` stars), Linux Foundation hosting, Docker, and CelerData. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); CelerData sells commercial cloud/enterprise tiers (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Sub-second lakehouse benchmarks convert self-hosted POCs into managed CelerData clusters. |
| **Ecosystem, Partnerships & Moats** | Linux Foundation governance, MySQL-wire ergonomics, StarCache shared-data model, and Iceberg speed. |
| **Retention, Expansion & Risks** | Materialized views and BI latency SLAs retain users; [Apache Doris](../doris/README.md) competes directly. |

### Sharbh Counter-GTM Playbook

* **Cap expensive SQL functions:** Mirror `4.2.1`'s geospatial limits by enforcing explicit work/row bounds on every Sharbh agent query (`srx-policy`, `ADR-0008`).
* **Avoid surprise patch defaults:** Keep config defaults stable across minor patch versions inside Sharbh.
* **Local DuckDB first:** Use embedded `MIT` [DuckDB](../duckdb/README.md) for zero-daemon workstation queries.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes StarRocks Effective Today

* Delivers a fast `Apache-2.0` FE/BE MPP analytical warehouse (`12,377` stars, `4.2.1`) with StarCache shared-data caching and MySQL wire compatibility.

### 2. How Sharbh Outperforms or Uses It

* **External OLAP interop:** Connects strictly via read-only MySQL-wire clients and audits `4.2.1+` config defaults and internal ports inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-cluster local analytics:** Runs local traces and Parquet SQL inside `MIT` [DuckDB](../duckdb/README.md).
* **Fail-closed resource caps:** Bounds query memory and runtime before agent dispatch.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Flipping scheduler defaults silently inside `.1` patch releases (`4.2.1`, `#85927`).
* Requiring dual Java/C++ server clusters and custom `thirdparty/` builds for basic analytics.
* Publishing empty GitHub Advisories feeds without automated vulnerability metadata.

---

## Primary Sources

* [StarRocks/starrocks Repository (Apache-2.0)](https://github.com/StarRocks/starrocks)
* [StarRocks Official Site](https://starrocks.io)
* [StarRocks `4.2.1` Release Notes](https://github.com/StarRocks/starrocks/releases/tag/4.2.1)

---

## Cross-References

* [Apache Doris Dossier](../doris/README.md)
* [Trino Dossier](../trino/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
