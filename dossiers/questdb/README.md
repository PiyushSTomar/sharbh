# QuestDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [questdb/questdb](https://github.com/questdb/questdb) *(`questdb.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Java** (+ native C++/Rust components) high-speed time-series database (`.claude/`, `.codex/`, `.github/`, `.idea/`, `.pi/`, `artifacts/`, `benchmarks/`, `ci/`, `compat/`, `core/`, `docs/`, `i18n/`, `pkg/`, `tools/`, `utils/`, `win64svc/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **QuestDB** (`questdb/questdb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `questdb/questdb` | SPDX `Apache-2.0` | release `10.4.0` | stars `17,618` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `questdb` server binary, Windows service (`win64svc/`), and admin/benchmark tools (`tools/`, `benchmarks/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless time-series database server. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Built-in browser SQL console and ingestion status UI inside core server. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive web SQL console. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Enterprise tags alongside OSS releases:** GitHub tags mix OSS releases (`10.4.0`, `10.3.0`, `10.2.0`) with enterprise tags (`e-3.0.3`, `e-3.0.2`).
* **`10.4.0` materialized view breaking changes (`2026-12-18`):** Changes how materialized views are created and refreshed; review upgrade notes before migrating.
* **Agent config directories:** Repo root ships `.claude/`, `.codex/`, and `.pi/` alongside `.idea/` and `compat/`.
* **GitHub Advisories API:** Returns `[]` on `questdb/questdb`.

---

## Core Concepts and Technical Mechanisms

* **Columnar time-series engine (`core/`, `pkg/`):** Stores time-partitioned columns on disk with zero-GC hot paths tuned for high-volume append ingestion and fast SQL scans.
* **In-place materialized views (`10.4.0`):** Supports modifying materialized views in place while keeping them valid across base-table changes and recovering invalid views without full rebuilds.
* **QWP & ILP ingestion acceleration (`10.4.0`):** Delivers up to `76%` faster QWP ingestion (upstream release note) on servers concurrently receiving InfluxDB Line Protocol (`ILP`) traffic.
* **Join query speedups (`10.4.0`):** Accelerates multi-table and time-series join execution across partitioned storage.
* **Compatibility test suite (`compat/`):** Verifies wire-protocol compatibility across SQL, PostgreSQL wire, and client ingestion formats.
* **Benchmarking harness (`benchmarks/`):** Tracks ingestion throughput and query latency regressions across releases.
* **Windows service wrapper (`win64svc/`):** Ships first-party Windows service integration alongside Linux/macOS packaging.
* **Internationalization & tooling (`i18n/`, `tools/`, `utils/`):** Separates console localization, recovery utilities, and operational helpers outside `core/`.
* **Permissive `Apache-2.0` advantage:** Avoids `TSL` restrictions found in [TimescaleDB](../timescaledb/README.md) while staying competitive for high-rate financial and telemetry ingestion.
* **Server JVM footprint vs. Rust ADE:** Runs as an external dedicated database server, outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh connects strictly over external SQL/PGWire/ILP endpoints and audits `10.4.0+` breaking view migrations and TLS/auth settings inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Ingest["ILP / QWP / PGWire Writers"] --> QDB["QuestDB 10.4.0 (Apache-2.0)"]
    QDB --> Engine["core Columnar Partition Store"]
    QDB --> MV["In-Place Materialized Views"]
    QDB --> Console["Web SQL Console"]
    QDB --> Srx["Sharbh srx-verify External Client"]
```

---

## Release Notes and Feature Evolution

* **`10.4.0` (`2026-12-18`, pushed `2026-12-25`, `17,618` stars, `Apache-2.0`):** Enables in-place materialized view edits, keeps views valid across base-table changes, recovers invalid views without rebuild, speeds up join queries, and accelerates QWP ingestion up to `76%` during concurrent ILP loads (breaking changes in materialized view creation/refresh).
* **Preceding releases:** `10.3.0` (`2026-12-11`) and `10.2.0` (`2026-11-10`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `artifacts/`, `benchmarks/`, `ci/`, `compat/`, `core/`, `docs/`, `i18n/`, `pkg/`, `tools/`, `utils/`, `win64svc/`.
* **Configuration surface:** `server.conf` properties governing HTTP/Web console, PGWire, ILP/QWP listeners, memory/worker pools, and materialized view refresh settings.
* **Keybindings:** Browser SQL editor shortcuts inside the built-in web console.

---

## Developer Workflow Analysis

1. **Test `10.4.0` materialized view migrations in staging:** Review breaking view creation and refresh semantics before upgrading production nodes.
2. **Isolate ingestion ports behind auth/TLS:** Restrict ILP, QWP, PGWire, and web console listeners to private networks.
3. **Keep OSS `10.x` distinct from `e-3.x` enterprise tags:** Pin explicit OSS `10.4.0+` release tags for `Apache-2.0` compliance.
4. **Query externally from Sharbh:** Keep JVM database servers outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,618` stars on `questdb/questdb` (`Apache-2.0`), latest OSS release `10.4.0`.
* **Upstream claim (`10.4.0` release notes):** QWP ingestion up to `76%` faster during concurrent ILP ingestion.
* **Independent Sharbh harness benchmark:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `questdb/questdb` (do not assume zero CVEs without checking release notes and upstream security docs).
* **Enterprise vs. OSS tag mixing:** `e-3.0.3` and `e-3.0.2` tags sit in the same GitHub tag list as OSS `10.x`, risking version/license confusion.
* **User pain points:** Breaking materialized view changes in `10.4.0`, specialized SQL extensions (`SAMPLE BY`, `LATEST ON`), and separate enterprise feature gating for HA/RBAC in commercial tiers.

---

## Architectural Trade-offs and Limitations

* **Specialized time-series speed vs. general relational SQL:** Columnar append-optimized partitions and zero-GC paths excel at sensor/market ticks, yet trade away arbitrary relational workloads and carry custom SQL dialect idioms.
* **External DB boundary:** Sharbh never embeds QuestDB; it routes time-series queries externally as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` engine (`17,618` stars, `10.4.0`) with fast ILP/QWP ingestion and built-in web console. | Breaking materialized view changes in `10.4.0`; enterprise tags (`e-3.0.x`) share the repo tag list. |
| In-place materialized views, `compat/` suite, and Windows service support (`win64svc/`). | Empty GitHub GHSA feed; advanced enterprise replication/RBAC lives outside OSS core. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` alternative to `Disqualified` `TSL` [TimescaleDB](../timescaledb/README.md). | [InfluxDB](../influxdb/README.md) (`3.x` Rust/Parquet) and ClickHouse compete aggressively on analytics. |
| PGWire compatibility lets standard Rust SQL clients talk externally with zero custom drivers. | Single-node OSS defaults push large clusters toward paid enterprise licenses. |

* **Strategic takeaway:** Keep QuestDB as a permissive `Apache-2.0` `Interop` time-series option alongside [InfluxDB](../influxdb/README.md), pinning OSS `10.4.0+` tags explicitly.

---

## Competitive Positioning and TCO

| Dimension | QuestDB (`10.4.0`) | InfluxDB (`v3.12.4`) | TimescaleDB (`2.32.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` (OSS core) | Dual `MIT` / `Apache-2.0` | Split `Apache-2.0` / `TSL` (`Disqualified`) | Clean-room `Apache-2.0` core |
| Runtime | Java (+ native) | Rust + Parquet | C PostgreSQL ext | Pure Rust |
| Protocols | SQL, PGWire, ILP, QWP | HTTP/SQL, Flight | PostgreSQL SQL | Local DuckDB/SQLite |
| Pricing / cost | `$0` OSS / paid Enterprise | `$0` Core / paid Enterprise | Restricted `TSL` | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams budget for fast NVMe storage, RAM sizing, and commercial Enterprise upgrades if HA/RBAC clustering is needed.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Quant/telemetry engineer:** Wants ultra-fast ILP/QWP ingestion with SQL `SAMPLE BY` and in-place materialized views (`10.4.0`).
* **Platform operator:** Wants a permissive `Apache-2.0` time-series engine with a built-in browser SQL console and PGWire support.
* **Data team:** Wants an alternative to `TSL`-restricted [TimescaleDB](../timescaledb/README.md) without losing SQL familiarity.
* **Switching costs and lock-in:** Low for standard PGWire exports, moderate for custom time-series SQL clauses and materialized view pipelines; `10.4.0` breaking view changes create upgrade friction.

---

## STRIDE Threat Model

| Category | Risk in QuestDB (`10.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated ILP/QWP writers | Restrict ingestion ports to private TLS nets |
| **Tampering** | Unauthorized DDL or view drops | Enforce read-only roles on analytical clients |
| **Repudiation** | Unlogged ad-hoc console SQL | Capture external audit logs at proxy layer |
| **Information Disclosure** | Exposed web console / PGWire | Keep endpoints off public interfaces |
| **Denial of Service** | Unbounded ad-hoc joins or high-rate ILP | Cap query memory, timeouts, and ingress rates |
| **Elevation of Privilege** | Mixing OSS and `e-3.x` enterprise tags | Pin explicit OSS `10.4.0+` artifacts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `10.4.0` view migration break | Medium | Medium | Broken dashboard/rollup views | Staging upgrade test | Rewrite view DDL per `10.4.0` notes |
| Unauth ingestion port exposure | High | Low | Corrupted time-series metrics | Network ACL audit | Move ILP/QWP behind private VPC + auth |
| Disk exhaustion on unpartitioned bursts | High | Medium | Write stalls | Partition disk alert | Apply retention drops and cold tiering |
| Accidental `e-3.x` tag deployment | Medium | Low | Unlicensed binary usage | Tag/artifact check | Pin OSS `10.x` tags in release gates |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Financial trading desks, IoT/telemetry engineers, and real-time analytics teams. |
| **Positioning & Messaging** | Markets a "fast open-source time-series database for analytics" (`questdb.com`, `10.4.0`). |
| **Distribution & Acquisition Channels** | Distributed via `questdb/questdb` (`17,618` stars), Docker, Homebrew, and Windows packages (`win64svc/`). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); QuestDB Cloud and Enterprise (`e-3.x`) monetize HA/RBAC (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Ingestion benchmarks and fast local SQL console drive conversion to QuestDB Cloud/Enterprise. |
| **Ecosystem, Partnerships & Moats** | PGWire/ILP compatibility, zero-GC hot path engineering, and active OSS release cadence. |
| **Retention, Expansion & Risks** | Partitioned historical data retains teams; clustering/RBAC gaps push large fleets to paid tiers or rivals. |

### Sharbh Counter-GTM Playbook

* **Separate OSS and Enterprise tags:** Verify license tags explicitly in `srx-verify` so `e-3.x` artifacts never slip into `Apache-2.0` pipelines (`srx-policy`, `ADR-0008`).
* **Local analytical core:** Use embedded `MIT` `DuckDB` inside `srx-index` for zero-daemon local analytics, invoking QuestDB only externally.
* **Read-only query defaults:** Enforce AST-level read-only guards when connecting agents to external SQL endpoints.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes QuestDB Effective Today

* Combines `Apache-2.0` licensing, fast ILP/QWP ingestion, in-place materialized views (`10.4.0`), PGWire SQL, and a built-in web console (`17,618` stars).

### 2. How Sharbh Outperforms or Uses It

* **External time-series target:** Connects out of process over PGWire/HTTP and audits OSS tag pins and auth boundaries inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-server local analytics:** Keeps local Sharbh analytics inside embedded `MIT` `DuckDB` rather than running a JVM database.
* **Clean permissive alternative:** Offers a compliant option when `TSL`-licensed [TimescaleDB](../timescaledb/README.md) is blocked.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing commercial enterprise tags (`e-3.x`) into the same public repository tag stream as OSS releases.
* Breaking materialized view definitions across minor feature releases without transparent automatic migration.
* Relying on empty GitHub Advisories APIs with no machine-readable security feed.

---

## Primary Sources

* [questdb/questdb Repository (Apache-2.0)](https://github.com/questdb/questdb)
* [QuestDB Official Site](https://questdb.com)
* [QuestDB `10.4.0` Release Notes](https://github.com/questdb/questdb/releases/tag/10.4.0)

---

## Cross-References

* [InfluxDB Dossier](../influxdb/README.md)
* [TimescaleDB Dossier](../timescaledb/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
