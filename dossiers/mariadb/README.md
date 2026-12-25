# MariaDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [MariaDB/server](https://github.com/MariaDB/server) *(`mariadb.org`)*
* **Access & License:** Strong copyleft, **`GPL-2.0`** (`COPYING`)
* **Language / Stack:** **C++** relational SQL database server (`.github/`, `BUILD/`, `Docs/`, `bugfix-swarm/`, `client/`, `cmake/`, `dbug/`, `debian/`, `extra/`, `include/`, `libmysqld/`, `libservices/`, `man/`, `mysql-test/`, `mysys/`, `mysys_ssl/`, `plugin/`, `randgen/`, `scripts/`, `sql-bench/`, `sql-common/`, `sql/`, `storage/`, `strings/`, `support-files/`, `tests/`, `tpool/`, `unittest/`, `vio/`, `win/`, `zlib/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MariaDB** (`MariaDB/server`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `MariaDB/server` | SPDX `GPL-2.0` | release `mariadb-13.1.2` | stars `8,856` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mariadbd`, `mariadb` client, dump/admin utilities (`client/`, `scripts/`). |
| **TUI** | None | No built-in terminal UI beyond SQL CLI REPL. |
| **Desktop GUI** | None | Headless C++ relational SQL server. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web admin UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Multiple maintained series (`2026-11`):** Releases `mariadb-13.1.2` (`2026-11-21`), prerelease `mariadb-13.2.1` (`2026-11-21`), and LTS `mariadb-12.3.4` (`2026-11-16`).
* **Historical tags note:** GitHub tags list displays legacy `tokumx-1.4.0+hotfix.0` entries ahead of normal ordering.
* **December `2026-12-16` memory-safety wave:** Six simultaneous GHSAs hit C++ SQL functions, range optimizer, histogram decoding, JSON plugin, and `CONNECT` REST tables.
* **Strong `GPL-2.0` boundary (`COPYING`):** Sharbh excludes `MariaDB/server` code, embedded `libmysqld/`, and headers completely.

---

## Core Concepts and Technical Mechanisms

* **C++ SQL server & pluggable storage (`sql/`, `storage/`, `plugin/`):** Implements MySQL-compatible relational parsing, query optimization, and pluggable engines inside a large C++ codebase.
* **Embedded server library (`libmysqld/`, `libservices/`):** Packages embeddable database libraries under **`GPL-2.0`**, incompatible with Sharbh's `Apache-2.0` distribution.
* **Critical `RPAD()` OOB write (`GHSA-5f8v-c933-4pq5`, `2026-12-16`):** Critical advisory reports out-of-bounds buffer write via `RPAD()` with a character-set-changing user variable.
* **Range optimizer stack overflow (`GHSA-p559-x336-88c3`, `2026-12-16`):** Medium advisory triggers stack buffer overflow inside the range optimizer with a 32-part index.
* **Histogram stack leak (`GHSA-fjrw-ffhw-j2cm`, `2026-12-16`):** Medium advisory discloses stack memory via `DECODE_HISTOGRAM()`.
* **`CONNECT` REST `FILE` bypass (`GHSA-qwph-78vx-v7fc`, `2026-12-16`):** Medium advisory allows `CONNECT` REST tables to bypass `FILE` privilege via non-HTTP URLs.
* **`mysql_json` OOB reads (`GHSA-9rr2-vrg5-h27x`, `2026-12-16`):** Medium advisory triggers out-of-bounds reads via crafted JSON array or object headers.
* **`PERIOD` name stack overflow (`GHSA-x932-x34j-9v94`, `2026-12-16`):** Medium advisory causes stack buffer overflow via long multi-byte `PERIOD` names.
* **Legacy C++ test & support surface (`mysql-test/`, `randgen/`, `sql-bench/`, `tpool/`):** Maintains decades-old MySQL-fork internals alongside bundled `zlib/` and `mysys_ssl/`.
* **Permissive alternatives available:** Teams needing relational SQL can target permissive `PostgreSQL`, `TiDB`, `Vitess`, or [Dolt / DoltgreSQL](../dolt-doltgresql/README.md) externally and [DuckDB](../duckdb/README.md) / SQLite locally.
* **Why Sharbh disqualifies it:** **`GPL-2.0`** copyleft (`COPYING`) violates Sharbh's license allowlist (`AGENTS.md` Section 1); Sharbh includes zero MariaDB code, plugins, or embedded libraries (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    SQL["SQL Client"] --> MDB["MariaDB 13.1.2 (GPL-2.0)"]
    MDB --> Core["sql / storage / plugin (C++)"]
    MDB --> Bug["2026-12-16 Memory-Safety Wave"]
    MDB --> Gate["Sharbh License Gate (Disqualified)"]
    Perm["DuckDB / SQLite / Dolt / Postgres"] --> Srx["Sharbh srx-policy Approved Targets"]
```

---

## Release Notes and Feature Evolution

* **`mariadb-13.1.2` (`2026-11-21`, pushed `2026-12-25`, `8,856` stars, `GPL-2.0`):** Latest stable `13.1.x` release alongside prerelease `mariadb-13.2.1` (`2026-11-21`).
* **LTS series:** `mariadb-12.3.4` (`2026-11-16`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `client/`, `cmake/`, `dbug/`, `debian/`, `extra/`, `include/`, `libmysqld/`, `mysys/`, `mysys_ssl/`, `plugin/`, `scripts/`, `sql/`, `storage/`, `tpool/`, `vio/`, `win/`.
* **Configuration surface:** INI `my.cnf` / `mariadb.cnf` options, storage engine settings, plugin loaders (`mysql_json`, `CONNECT`), and TLS variables.
* **Keybindings:** `mariadb` SQL CLI readline shortcuts only.

---

## Developer Workflow Analysis

1. **Block `MariaDB/server` in Sharbh builds:** Exclude all **`GPL-2.0`** source, `libmysqld/`, and headers under the `Apache-2.0` policy.
2. **Select permissive SQL targets:** Route local analytics to `MIT` [DuckDB](../duckdb/README.md) and external relational needs to permissive SQL databases.
3. **Avoid `CONNECT` and untrusted SQL externally:** If operating MariaDB independently, track `2026-12-16` patches for `RPAD()`, `DECODE_HISTOGRAM()`, and `mysql_json`.
4. **Keep drivers clean:** Never statically link `GPL-2.0` client libraries into Sharbh Rust binaries (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,856` stars on `MariaDB/server` (`GPL-2.0`), latest stable release `mariadb-13.1.2`.
* **Query latency, TPS, and C++ RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-5f8v-c933-4pq5` (Critical, `2026-12-16`):** Out-of-bounds buffer write via `RPAD()` with character-set-changing user variable.
* **`GHSA-p559-x336-88c3` (Medium, `2026-12-16`):** Stack buffer overflow in range optimizer with a 32-part index.
* **`GHSA-fjrw-ffhw-j2cm` (Medium, `2026-12-16`):** Stack memory disclosure via `DECODE_HISTOGRAM()`.
* **`GHSA-qwph-78vx-v7fc` (Medium, `2026-12-16`):** `CONNECT` REST tables bypass `FILE` privilege via non-HTTP URLs.
* **`GHSA-9rr2-vrg5-h27x` (Medium, `2026-12-16`):** `mysql_json` plugin OOB reads via crafted array/object header.
* **`GHSA-x932-x34j-9v94` (Medium, `2026-12-16`):** Stack buffer overflow via long multi-byte `PERIOD` name.
* **User pain points:** Recurring C++ memory-safety bugs in SQL built-ins, **`GPL-2.0`** embedding restrictions, and diverging MySQL `8+` compatibility.

---

## Architectural Trade-offs and Limitations

* **Classic C++ MySQL-fork ecosystem vs. memory-safety and copyleft cost:** Drop-in MySQL heritage lowers migration friction for legacy LAMP workloads, yet `GPL-2.0` prevents permissive embedding and the `2026-12-16` advisory wave highlights persistent C++ buffer-overflow risk.
* **Strict disqualification:** Sharbh imports zero code, plugins, headers, or SQL fixtures from `MariaDB/server`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature MySQL-compatible server (`8,856` stars, `mariadb-13.1.2`) with LTS `mariadb-12.3.4`. | **`GPL-2.0`** copyleft excludes code/library reuse inside `Apache-2.0` Sharbh (`Disqualified`). |
| Pluggable storage engines, strong Linux distro availability, and active release cadence. | Six `2026-12-16` C++ memory-safety advisories including Critical `RPAD()` OOB write. |

| Opportunities | Threats |
| :--- | :--- |
| Sharbh keeps SQL clean by pairing `MIT` [DuckDB](../duckdb/README.md) with permissive external SQL targets. | PostgreSQL and cloud-native `Apache-2.0` SQL databases absorb greenfield relational workloads. |
| Memory-safe Rust query engines eliminate `RPAD()`/`PERIOD` stack overflow classes. | Diverging MySQL compatibility complicates drop-in replacement narratives. |

* **Strategic takeaway:** Keep MariaDB `Disqualified` under **`GPL-2.0`**; use permissive [DuckDB](../duckdb/README.md) locally and permissive SQL engines externally.

---

## Competitive Positioning and TCO

| Dimension | MariaDB (`13.1.2`) | Dolt / DoltgreSQL (`Interop`) | DuckDB (`Foundation`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `GPL-2.0` (`Disqualified`) | `Apache-2.0` | `MIT` | Clean-room `Apache-2.0` core |
| Runtime | C++ server (`libmysqld`) | Go server | C++ in-process (`duckdb`) | Pure Rust |
| Memory-safety posture | C++ (`6` `2026-12-16` GHSAs) | GC Go | Sandboxed read-only OLAP | Pure Rust core |
| Pricing / cost | Copyleft OSS / Enterprise | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** OSS requires copyleft legal review if bundled; teams pay for C++ patching, replication ops, and storage management.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legacy LAMP operator:** Wants a drop-in MySQL-compatible server with LTS packaging (`mariadb-12.3.4`).
* **Compliance/legal engineer:** Wants zero **`GPL-2.0`** code or `libmysqld/` linkage in `Apache-2.0` products.
* **Database security team:** Wants protection against C++ memory-safety flaws in built-in SQL functions (`RPAD()`, `DECODE_HISTOGRAM()`).
* **Switching costs and lock-in:** Low for standard ANSI SQL schemas, moderate for MariaDB-specific plugins and storage engines; copyleft and C++ CVE churn drive migration toward PostgreSQL or permissive [Dolt / DoltgreSQL](../dolt-doltgresql/README.md).

---

## STRIDE Threat Model

| Category | Risk in MariaDB (`13.1.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Weak legacy auth plugins | Disqualified; enforce strict external auth |
| **Tampering** | OOB write via `RPAD()` (`GHSA-5f8v-c933-4pq5`) | Never link C++ `GPL-2.0` SQL servers |
| **Repudiation** | Unstructured slow/audit logs | Keep immutable logs in `srx-telemetry` |
| **Information Disclosure** | `DECODE_HISTOGRAM()` stack leak | Isolate untrusted SQL; use safe engines |
| **Denial of Service** | `PERIOD` / optimizer stack overflow | Bound query complexity outside `srxd` |
| **Elevation of Privilege** | `CONNECT` REST `FILE` bypass | Block non-HTTP URLs; audit privileges |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `RPAD()` OOB write (`GHSA-5f8v-c933-4pq5`) | Critical | Low | Server crash or RCE | Version/patch scan | Patch past `2026-12-16`; restrict SQL callers |
| `GPL-2.0` embedding violation | High | Low | License compliance breach | `cargo xtask` license audit | Remove dependency; use `DuckDB`/`SQLx` |
| `CONNECT` `FILE` privilege bypass | Medium | Low | Local file read via SQL | Plugin allowlist audit | Disable `CONNECT` plugin externally |
| `mysql_json` OOB read crash | Medium | Medium | Instance crash on bad JSON | JSON crash telemetry | Apply `2026-12-16` fix; validate JSON |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux distro users, web hosts, and enterprises running MySQL-compatible relational estates. |
| **Positioning & Messaging** | Markets "the open source relational database" forked from MySQL (`mariadb.org`, `13.1.2`). |
| **Distribution & Acquisition Channels** | Distributed via Linux distros, `MariaDB/server` (`8,856` stars), Docker, and MariaDB downloads. |
| **Pricing, Packaging & Monetization** | Copyleft `GPL-2.0` OSS (`$0`); MariaDB plc monetizes Enterprise Server and SkySQL (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Distro defaults replace MySQL cleanly, converting enterprises into paid HA/support contracts. |
| **Ecosystem, Partnerships & Moats** | Deep MySQL heritage, Linux distro defaults, and broad legacy PHP/CMS compatibility. |
| **Retention, Expansion & Risks** | Schema/app compatibility retains fleets; PostgreSQL momentum and `GPL-2.0` friction slow greenfield growth. |

### Sharbh Counter-GTM Playbook

* **Zero `GPL-2.0` linkage:** Block `MariaDB/server` and `libmysqld/` strictly at Sharbh's license gate (`srx-policy`, `ADR-0008`).
* **Permissive local SQL:** Use `MIT` [DuckDB](../duckdb/README.md) and pure-Rust `SQLx` crates for embedded storage.
* **No raw URL fetch inside SQL engines:** Mirror `GHSA-qwph-78vx-v7fc` by prohibiting arbitrary file/URL loads inside analytical query paths.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes MariaDB Effective Today

* Maintains a mature MySQL-compatible `GPL-2.0` relational server (`8,856` stars, `mariadb-13.1.2`, LTS `mariadb-12.3.4`) with broad distro packaging.

### 2. How Sharbh Outperforms or Uses It

* **Permissive SQL stack:** Excludes **`GPL-2.0`** code completely, pairing `MIT` [DuckDB](../duckdb/README.md) locally with permissive external targets like [Dolt / DoltgreSQL](../dolt-doltgresql/README.md) (`srx-policy`, `srxd`, `ADR-0008`).
* **Memory-safe core:** Avoids C++ `RPAD()`, `PERIOD`, and `mysql_json` buffer-safety hazards inside Sharbh processes.
* **Strict privilege isolation:** Never lets query plugins fetch local files via non-HTTP URL schemes.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on **`GPL-2.0`** copyleft across core server and embeddable client libraries (`COPYING`).
* Exposing C++ stack-overflow and OOB-write surfaces across built-in string/JSON/histogram SQL functions (`2026-12-16` wave).
* Allowing table plugins to bypass `FILE` privileges via URL scheme smuggling (`GHSA-qwph-78vx-v7fc`).

---

## Primary Sources

* [MariaDB/server Repository (`GPL-2.0`)](https://github.com/MariaDB/server)
* [MariaDB Official Site](https://mariadb.org)
* [MariaDB `mariadb-13.1.2` Release](https://github.com/MariaDB/server/releases/tag/mariadb-13.1.2)
* [GHSA-5f8v-c933-4pq5 (`RPAD()` OOB Write)](https://github.com/MariaDB/server/security/advisories/GHSA-5f8v-c933-4pq5)
* [GHSA-p559-x336-88c3 (Range Optimizer Stack Overflow)](https://github.com/MariaDB/server/security/advisories/GHSA-p559-x336-88c3)
* [GHSA-fjrw-ffhw-j2cm (`DECODE_HISTOGRAM()` Stack Leak)](https://github.com/MariaDB/server/security/advisories/GHSA-fjrw-ffhw-j2cm)
* [GHSA-qwph-78vx-v7fc (`CONNECT` `FILE` Bypass)](https://github.com/MariaDB/server/security/advisories/GHSA-qwph-78vx-v7fc)
* [GHSA-9rr2-vrg5-h27x (`mysql_json` OOB Read)](https://github.com/MariaDB/server/security/advisories/GHSA-9rr2-vrg5-h27x)
* [GHSA-x932-x34j-9v94 (`PERIOD` Stack Overflow)](https://github.com/MariaDB/server/security/advisories/GHSA-x932-x34j-9v94)

---

## Cross-References

* [DuckDB Dossier](../duckdb/README.md)
* [Dolt / DoltgreSQL Dossier](../dolt-doltgresql/README.md)
* [SQLx Dossier](../sqlx/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
