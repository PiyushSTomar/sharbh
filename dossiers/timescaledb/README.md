# TimescaleDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [timescale/timescaledb](https://github.com/timescale/timescaledb) *(`tigerdata.com`)*
* **Access & License:** Split: **`Apache-2.0`** (outside `tsl/`) / source-available **`Timescale License (TSL)`** (`tsl/LICENSE-TIMESCALE`, `*-tsl` shared objects)
* **Language / Stack:** **C** PostgreSQL extension + **SQL** for time-series hypertables and columnar analytics (`.github/`, `.unreleased/`, `cmake/`, `coccinelle/`, `coverage/`, `docs/`, `scripts/`, `sql/`, `src/`, `test/`, `tsl/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **TimescaleDB** (`timescale/timescaledb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `timescale/timescaledb` | SPDX `NOASSERTION` | release `2.32.3` | stars `24,006` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | PostgreSQL extension loaded via `psql`; upstream warns to upgrade with `psql -X`. |
| **TUI** | None | Accessed through SQL clients only. |
| **Desktop GUI** | None | Headless database extension. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No bundled OSS admin UI in this repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Upgrade flag warning (`2.32.3`):** Upstream instructs operators to connect with `psql -X` during updates so `.psqlrc` commands never accidentally load an older TimescaleDB library.
* **Split binary artifact (`LICENSE`):** Builds produce separate shared objects; any library containing `-tsl` in its name carries the source-available `Timescale License`.
* **Corporate rebrand link:** GitHub homepage points to `https://www.tigerdata.com/`.
* **Coccinelle static checks (`coccinelle/`):** Tree includes Coccinelle semantic patches for C extension audits.

---

## Core Concepts and Technical Mechanisms

* **PostgreSQL hypertable engine (`src/`, `sql/`):** Partitions time-series tables automatically into time-bounded chunks behind standard SQL.
* **Columnar and compression layer (`tsl/`):** Implements advanced compression, continuous aggregates, and enterprise features inside `tsl/` under the `Timescale License`.
* **Split license map (`LICENSE`):** Code outside `tsl/` uses `Apache-2.0`; code inside `tsl/` (`*-tsl` shared objects) uses source-available `Timescale License`.
* **Nested subquery fix (`2.32.3`, `#10909`):** Fixes `"extParam set of initplan is empty"` errors for nested uncorrelated subqueries over hypertables.
* **Vectorized filter fix (`2.32.3`, `#10944`):** Fixes `"failed to evaluate runtime constant in vectorized filter"` inside columnar execution pipelines.
* **Lock-before-authz fixes (`2.32.3`, `#11222`):** Checks ownership/privileges before locking tables or chunks in `DROP TABLE`, `attach_chunk`, `detach_chunk`, `merge_chunks`, and `TRUNCATE`.
* **Chunk permission bypass (`GHSA-hcfx-29v5-2rcw`, `2026-08-06`):** High-severity advisory covers missing permission checks inside chunk management functions (`2.7.0` through `2.29.0`).
* **Upgrade search-path flaw (`CVE-2026-29089`, `GHSA-vgp2-jj5c-828m`):** High-severity `2026-03-03` advisory covers untrusted `search_path` during extension upgrades (`2.23.0` through `2.25.1`).
* **Historic access-control flaws (`CVE-2023-25149`, `CVE-2022-24128`):** Two High-severity advisories document incorrect access control in older `1.x`/`2.x` releases.
* **Safe upgrade hygiene (`2.32.3`):** Recommends `psql -X` to isolate upgrade sessions from `.psqlrc` side effects.
* **Why Sharbh disqualifies it:** Sharbh excludes TimescaleDB because its default `tsl/` tree (`*-tsl` binaries) ships under the source-available **`Timescale License`**, violating Sharbh's `Apache-2.0` allowlist (`ADR-0008`).

```mermaid
flowchart LR
    TS["TimescaleDB 2.32.3 (Apache-2.0 + TSL)"] --> TSL["tsl/ (-tsl binaries, Source-Available)"]
    TSL --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-policy (Apache-2.0 Boundary)"] --> Alt["ClickHouse / Prometheus (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`2.32.3` (`2026-12-10`, pushed `2026-12-23`, `24,005` stars, split `Apache-2.0` / `TSL`):** Fixed nested uncorrelated subquery `extParam` errors (`#10909`), vectorized columnar filter runtime-constant errors (`#10944`), and pre-lock ownership/privilege checks in `DROP TABLE`, `attach_chunk`, `detach_chunk`, `merge_chunks`, and `TRUNCATE` (`#11222`). Added `psql -X` upgrade warning.
* **Earlier patch releases:** `2.32.2` (`2026-12-01`) and `2.32.1` (`2026-11-19`).

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifests:** `LICENSE` (split map), `tsl/LICENSE-TIMESCALE` (`Timescale License`).
* **Repository layout:** `.github/`, `.unreleased/`, `cmake/`, `coccinelle/`, `coverage/`, `docs/`, `scripts/`, `sql/`, `src/`, `test/`, `tsl/`.
* **Configuration surface:** PostgreSQL extension GUCs, `psql -X` upgrade workflow, and `-tsl` vs. Apache-only build flags (documented for exclusion review only).
* **Keybindings:** None (C extension inside PostgreSQL).

---

## Developer Workflow Analysis

1. **Enforce split-license exclusion:** Do not bundle `tsl/` code, `-tsl` binaries, or source-available schemas in Sharbh (`ADR-0008`).
2. **Audit pre-lock authorization patterns:** Learn from `#11222` — check ownership/privileges before acquiring locks on shared resources.
3. **Isolate upgrade shells from user RC files:** Mirror the `psql -X` rule when invoking external upgrade CLIs.
4. **Route time-series `Interop` to `Apache-2.0` peers:** Target [ClickHouse](../clickhouse/README.md) or [Prometheus](../prometheus/README.md).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `24,005` stars on `timescale/timescaledb` (split `Apache-2.0` / `TSL`), release `2.32.3`.
* **Ingest rate and compression ratio:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-hcfx-29v5-2rcw` (High, `2026-08-06`):** Missing permission checks in chunk management functions (`2.7.0` through `2.29.0`).
* **`CVE-2026-29089` / `GHSA-vgp2-jj5c-828m` (High, `2026-03-03`):** Untrusted `search_path` during extension upgrade (`2.23.0` through `2.25.1`).
* **`CVE-2023-25149` / `GHSA-44jh-j22r-33wq` (High, `2023-02-14`):** Incorrect access control (`2.8.0` through `2.9.2`).
* **`CVE-2022-24128` / `GHSA-fh8v-663w-79w9` (High, `2022-03-15`):** Incorrect access control (`1.x` and `2.x` through `2.5.1`).
* **User pain points:** Split `Apache-2.0` vs. `TSL` feature gating, repeated High chunk/access-control advisories, and `.psqlrc` upgrade hazards.

---

## Architectural Trade-offs and Limitations

* **Familiar SQL extension UX vs. `TSL` split license:** Extending PostgreSQL simplifies adoption, yet core compression and continuous-aggregate features sit inside `tsl/` under the source-available `Timescale License` — disqualifying it from Sharbh.
* **Pure `Apache-2.0` alternatives:** [ClickHouse](../clickhouse/README.md) and [Prometheus](../prometheus/README.md) ship analytics and metrics under unencumbered `Apache-2.0`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature PostgreSQL time-series extension (`24,005` stars, `2.32.3`) with C columnar pipeline and SQL ergonomics. | **Split source-available `Timescale License`** (`tsl/LICENSE-TIMESCALE`) disqualifies default `-tsl` builds from Sharbh. |
| Fast patch cadence (`2.32.1` to `2.32.3` in 21 days) and Coccinelle static analysis. | Four High advisories (`2022`–`2026`) covering chunk permissions, `search_path`, and access control. |

| Opportunities | Threats |
| :--- | :--- |
| Pre-lock privilege checks (`#11222`) and `psql -X` hygiene inform Sharbh security audits. | Pure `Apache-2.0` [ClickHouse](../clickhouse/README.md) wins large-scale analytical time-series workloads. |
| Apache-only subset builds exist outside `tsl/` for external PostgreSQL users. | DBaaS restrictions in `TSL` discourage redistribution inside open platforms. |

* **Strategic takeaway:** Keep TimescaleDB strictly `Disqualified` due to its split `TSL` tree (`tsl/`) and route time-series `Interop` to `Apache-2.0` [ClickHouse](../clickhouse/README.md) or [Prometheus](../prometheus/README.md).

---

## Competitive Positioning and TCO

| Dimension | TimescaleDB (`2.32.3`) | ClickHouse (`Interop`) | Prometheus (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Split `Apache-2.0` / `TSL` (`Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | PG time-series extension | Columnar real-time OLAP | Metrics scraping + TSDB | Local-first ADE telemetry |
| Pricing / cost | `$0` OSS/TSL (cloud paid) | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** Legal reviews of `-tsl` vs. Apache-only builds and PostgreSQL upgrade tuning add overhead beyond pure `Apache-2.0` [ClickHouse](../clickhouse/README.md).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SQL application engineer:** Wants time-series partitioning and columnar compression inside existing PostgreSQL tooling.
* **Security operator:** Wants strict chunk privilege checks (`#11222`, `GHSA-hcfx-29v5-2rcw`) and trusted upgrade `search_path` (`CVE-2026-29089`).
* **Legal and platform team:** Rejects source-available `TSL` restrictions inside default `-tsl` builds.
* **Switching costs and lock-in:** High once hypertables, continuous aggregates, and TSL compression policies ship; `TSL` limits and recurring High access-control CVEs trigger churn toward `Apache-2.0` [ClickHouse](../clickhouse/README.md).

---

## STRIDE Threat Model

| Category | Risk in TimescaleDB (`2.32.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Untrusted `search_path` hijack (`CVE-2026-29089`) | Pin clean paths; never rely on user `.psqlrc` |
| **Tampering** | Pre-lock unauthorized `DROP`/`TRUNCATE` (`#11222`) | Verify permissions strictly before locking |
| **Repudiation** | Silent `.psqlrc` loading during upgrades | Run tools with isolated config flags (`-X`) |
| **Information Disclosure** | Unauthorized chunk metadata read (`GHSA-hcfx-29v5-2rcw`) | Keep TimescaleDB outside Sharbh core |
| **Denial of Service** | Lock DoS before ownership check (`#11222`) | Check authz before acquiring locks |
| **Elevation of Privilege** | Access-control bypass (`CVE-2023-25149`, `2022-24128`) | Enforce `Apache-2.0` allowlist; ban TSL |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing chunk authz (`GHSA-hcfx-29v5-2rcw`) | High | Medium | Cross-tenant chunk mutation | Version + advisory check | Upgrade past `2.29.0` to `2.32.3+` |
| Upgrade `search_path` hijack (`CVE-2026-29089`) | High | Low | Privilege escalation on upgrade | Extension upgrade audit | Upgrade past `2.25.1` using `psql -X` |
| Pre-lock `TRUNCATE`/`DROP` race (`#11222`) | Medium | Low | Lock contention / DoS | Query lock alerts | Upgrade to `2.32.3+` |
| `TSL` license breach in bundling | High | Low | Commercial/legal violation | `cargo xtask` check | Remove `-tsl` artifacts immediately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | PostgreSQL-first engineering teams needing real-time time-series analytics without new query engines. |
| **Positioning & Messaging** | Markets "time-series database for high-performance real-time analytics" (`tigerdata.com`, `2.32.3`). |
| **Distribution & Acquisition Channels** | Distributed via `timescale/timescaledb` (`24,005` stars), PGXN/packages, and Tiger Data / Timescale Cloud. |
| **Pricing, Packaging & Monetization** | Split `Apache-2.0` + `TSL` source-available + paid managed cloud (`Undisclosed` ARR). |
| **Sales Motion & Adoption Loop** | Bottom-up PostgreSQL extension adoption converting to managed cloud for HA and scale. |
| **Ecosystem, Partnerships & Moats** | PostgreSQL ecosystem inertia and SQL familiarity (`24,005` stars). |
| **Retention, Expansion & Risks** | Deep SQL/extension coupling retains teams; `TSL` limits and [ClickHouse](../clickhouse/README.md) competition threaten share. |

### Sharbh Counter-GTM Playbook

* **Unencumbered `Apache-2.0` analytics:** Route time-series and metrics `Interop` strictly to [ClickHouse](../clickhouse/README.md) and [Prometheus](../prometheus/README.md).
* **Authorization-before-lock rule:** Mirror `#11222` across every mutable Sharbh store and RPC handler (`srx-policy`, `srxd`, `ADR-0008`).
* **Clean-room boundary:** Reject `tsl/` source-available code and `-tsl` shared objects everywhere.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes TimescaleDB Effective Today

* Adds hypertables, chunking, and columnar execution natively inside PostgreSQL (`24,005` stars, `2.32.3`).

### 2. How Sharbh Outperforms or Uses It

* **Pure `Apache-2.0` boundary:** Excludes split `TSL` code (`tsl/LICENSE-TIMESCALE`) and `-tsl` binaries (`srx-policy`, `srxd`, `ADR-0008`).
* **Safe execution ordering:** Checks ownership and permissions before acquiring locks (`#11222`) and ignores ambient user RC files (`psql -X`).
* **Permissive peer selection:** Pairs analytics and metrics `Interop` with `Apache-2.0` [ClickHouse](../clickhouse/README.md) and [Prometheus](../prometheus/README.md).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing `Apache-2.0` and source-available `TSL` code inside one default extension build.
* Acquiring table/chunk locks before verifying caller ownership (`#11222`).
* Trusting ambient `search_path` or `.psqlrc` state during privileged schema upgrades (`CVE-2026-29089`).

---

## Primary Sources

* [timescale/timescaledb Repository (Split Apache-2.0 / TSL)](https://github.com/timescale/timescaledb)
* [Tiger Data / Timescale Official Website](https://www.tigerdata.com/)
* [TimescaleDB `2.32.3` Release Notes](https://github.com/timescale/timescaledb/releases/tag/2.32.3)
* [TimescaleDB `LICENSE` Split Map](https://github.com/timescale/timescaledb/blob/main/LICENSE)
* [GHSA-hcfx-29v5-2rcw (Chunk Permission Checks)](https://github.com/timescale/timescaledb/security/advisories/GHSA-hcfx-29v5-2rcw)
* [GHSA-vgp2-jj5c-828m (`CVE-2026-29089`)](https://github.com/timescale/timescaledb/security/advisories/GHSA-vgp2-jj5c-828m)
* [GHSA-44jh-j22r-33wq (`CVE-2023-25149`)](https://github.com/timescale/timescaledb/security/advisories/GHSA-44jh-j22r-33wq)
* [GHSA-fh8v-663w-79w9 (`CVE-2022-24128`)](https://github.com/timescale/timescaledb/security/advisories/GHSA-fh8v-663w-79w9)

---

## Cross-References

* [ClickHouse Dossier](../clickhouse/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [TiDB Dossier](../tidb/README.md)
* [Vitess Dossier](../vitess/README.md)
* [SigNoz Dossier](../signoz/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
