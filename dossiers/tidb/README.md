# TiDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [pingcap/tidb](https://github.com/pingcap/tidb) *(`www.tidb.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.3`) MySQL-compatible distributed HTAP and vector SQL database (`.agents/`, `.claude/`, `.github/`, `LICENSES/`, `br/`, `build/`, `cmd/`, `docs/`, `dumpling/`, `hooks/`, `lightning/`, `pkg/`, `tests/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **TiDB** (`pingcap/tidb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pingcap/tidb` | SPDX `Apache-2.0` | release `v7.5.8` | stars `40,887` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `tidb-server`, `br` (backup/restore), `dumpling` (export), and `tidb-lightning` (bulk import) Go binaries. |
| **TUI** | None | Accessed via standard MySQL clients or SQL CLIs. |
| **Desktop GUI** | None | Headless distributed database cluster. |
| **IDE** | Partial | Repository tracks `.agents/` and `.claude/` contributor metadata; MySQL-wire clients connect externally. |
| **Web** | Partial | Companion TiDB Dashboard runs separately inside cluster deployments. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Maintenance branch:** Upstream maintains `v7.5.8` (`2026-09-17`) alongside `v8.5.8` (`2026-08-27`).
* **Agent positioning:** Upstream describes TiDB as "built for agentic workloads that grow unpredictably" with ACID, HTAP, and vector search.
* **Integrated data-ops tools:** Source tree bundles backup/restore (`br/`), logical export (`dumpling/`), and bulk import (`lightning/`).
* **Contributor agent dirs:** Repository includes `.agents/` and `.claude/` directories alongside Go packages.

---

## Core Concepts and Technical Mechanisms

* **Stateless MySQL-compatible SQL layer (`pkg/`, `cmd/`):** Parses and executes MySQL-wire SQL over distributed TiKV/TiFlash storage engines.
* **HTAP plus vector search:** Combines OLTP transactions, columnar analytics, and native vector search without separate ETL silos.
* **Apache Arrow support (`go.mod`):** Pulls `apache/arrow-go/v18` (`v18.6.1`) on `go 1.27.3` for columnar exchange.
* **Distributed backup and restore (`br/`):** Performs snapshot and log-backup operations straight onto S3, GCS, Azure Blob, or Alibaba OSS.
* **Logical dump and bulk load (`dumpling/`, `lightning/`):** Exports SQL/CSV datasets (`dumpling/`) and ingests terabyte payloads (`lightning/`).
* **Multi-cloud KMS and storage SDKs (`go.mod`):** Bundles GCP KMS/Storage, Azure Identity/Blob, and Alibaba Cloud SDKs.
* **MySQL protocol driver (`go.mod`):** Ships `YangKeao/go-mysql-driver` alongside internal SQL execution packages.
* **Agentic-workload positioning:** Markets elastic horizontal scaling and isolation against noisy neighbors for unpredictable agent writes.
* **Historical auth advisory (`GHSA-4whx-7p29-mq22` / `CVE-2022-31011`):** High-severity `2022` authentication bypass fixed upstream.
* **External release-note docs:** GitHub `v8.5.8` links full change notes externally at `docs.pingcap.com/tidb/stable/release-8.5.8`.
* **Why Sharbh uses it as Interop:** Sharbh connects read-only diagnostics to external TiDB endpoints over MySQL wire (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), keeping distributed Go/Rust database clusters strictly outside the ADE.

```mermaid
flowchart LR
    App["App or Sharbh SQL Client"] --> TiDB["TiDB v8.5.8 SQL Layer (Apache-2.0)"]
    TiDB --> Store["TiKV / TiFlash (HTAP + Vector)"]
    TiDB --> Ops["br / dumpling / lightning"]
```

---

## Release Notes and Feature Evolution

* **`v8.5.8` (`2026-08-27`, pushed `2026-12-24`, `40,887` stars, `6,370` forks, `Apache-2.0`):** Patch release referencing `32` upstream issues; full release notes published at `docs.pingcap.com/tidb/stable/release-8.5.8`.
* **Maintenance track:** `v7.5.8` (`2026-09-17`) continues servicing `v7.5` LTS clusters.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/pingcap/tidb`, `go 1.27.3`, `arrow-go/v18`, `BurntSushi/toml v1.6.0`, cloud storage/KMS SDKs, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.agents/`, `.claude/`, `.github/`, `LICENSES/`, `br/`, `build/`, `cmd/`, `docs/`, `dumpling/`, `hooks/`, `lightning/`, `pkg/`, `tests/`, `tools/`.
* **Configuration surface:** TOML server config, SQL system variables, TLS/mTLS listener options, and `br`/`dumpling`/`lightning` CLI flags.
* **Keybindings:** None (SQL server and CLI tools).

---

## Developer Workflow Analysis

1. **Pin `v8.5.8+` (or `v7.5.8+` LTS):** Avoid legacy versions including `CVE-2022-31011`.
2. **Require TLS and scoped SQL grants:** Isolate external `br`/`dumpling` backups using scoped S3/GCS/Azure/OSS IAM.
3. **Validate schema migrations in PRs:** Review DDL changes via `srx-verify` before running against shared clusters (`ADR-0008`).
4. **Use embedded local DB for dev:** Keep solo Sharbh workflows on lightweight SQLite/`duckdb` rather than spinning up TiDB locally.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `40,887` stars and `6,370` forks on `pingcap/tidb` (`Apache-2.0`), release `v8.5.8`.
* **QPS, HTAP latency, and cluster RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-4whx-7p29-mq22` / `CVE-2022-31011` (High, `2022-05-26`):** Historical TiDB authentication bypass vulnerability; fixed upstream.
* **Heavy cloud SDK footprint:** Bundles GCP, Azure, and Alibaba Cloud SDKs inside the Go binary, widening transitive CVE maintenance.
* **User pain points:** Operating PD + TiKV + TiDB + optional TiFlash takes substantial SRE effort; GitHub release bodies omit inline changelog summaries.

---

## Architectural Trade-offs and Limitations

* **Distributed HTAP + vector SQL vs. multi-tier ops weight:** TiDB scales MySQL horizontally with analytics and vectors in one platform, yet requires coordinating multiple distributed services unsuitable for local ADE state.
* **External database target:** Sharbh never embeds TiDB inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive `Apache-2.0` distributed SQL community (`40,887` stars, `6,370` forks) combining MySQL, HTAP, ACID, and vector search. | Complex multi-component architecture (`PD`, `TiKV`, `TiDB`, `TiFlash`) and large cloud SDK graph. |
| Bundles `br/`, `dumpling/`, `lightning/`, and Arrow support (`arrow-go/v18`) with zero `BSL-1.1` lock-in. | External-only patch release notes (`docs.pingcap.com`) reduce quick GitHub auditability. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` scale-out SQL + vector target for enterprise agent backends. | [Vitess](../vitess/README.md) (`Apache-2.0`) and [CloudNativePG](../cloudnative-pg/README.md) (`Apache-2.0`) compete across MySQL/Postgres estates. |
| Native vector + HTAP reduces separate vector DB sprawl for compatible apps. | Serverless cloud databases absorb scaling operations for smaller teams. |

* **Strategic takeaway:** Treat TiDB strictly as external `Apache-2.0` `Interop` SQL infrastructure while keeping Sharbh local storage embedded and light.

---

## Competitive Positioning and TCO

| Dimension | TiDB (`v8.5.8`) | Vitess (`v24.0.6`) | Sharbh Local DB (`duckdb` / `sqlx`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MIT` / `Apache-2.0` |
| Focus | Distributed HTAP + vector SQL | Sharded MySQL cluster | Local embedded state/OLAP |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Extensibility | MySQL wire + Arrow + `br` | VSchema + gRPC | Rust traits + `WASI` |

* **Operational TCO:** `$0` OSS license cost; multi-tier cluster compute, NVMe storage, and SRE operations dominate cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data/AI engineer:** Wants one MySQL-compatible ACID database handling OLTP, analytics, and vector search for agentic apps.
* **DBA / SRE operator:** Wants integrated `br`, `dumpling`, and `lightning` workflows under `Apache-2.0`.
* **Application engineering team:** Wants elastic scale without manual sharding logic.
* **Switching costs and lock-in:** Very high once terabytes of HTAP and vector data live inside TiKV/TiFlash; migration friction includes schema changes and bulk export downtime, while churn triggers include SRE cluster overhead or serverless cloud savings.

---

## STRIDE Threat Model

| Category | Risk in TiDB (`v8.5.8`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Historical auth bypass (`CVE-2022-31011`) | Pin `v8.5.8+` / `v7.5.8+` with mTLS |
| **Tampering** | Unreviewed schema/DDL changes | Gate DDL migrations via `srx-verify` |
| **Repudiation** | Unlogged privileged SQL queries | Enable SQL audit logging externally |
| **Information Disclosure** | Broad `br`/`dumpling` bucket access | Scope backup IAM keys strictly |
| **Denial of Service** | Unbounded analytical queries starve OLTP | Isolate TiFlash and enforce query timeouts |
| **Elevation of Privilege** | Over-privileged app SQL accounts | Use read-only creds inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched auth bypass (legacy) | High | Low | Unauthorized DB access | Version audit | Upgrade to `v8.5.8+` or `v7.5.8+` |
| Backup IAM over-exposure (`br/`) | High | Medium | Snapshot exfiltration | IAM audit | Restrict bucket prefix policies |
| Heavy HTAP scan degrades OLTP | Medium | Medium | Tail-latency spike | Query latency metrics | Route analytics to TiFlash |
| Bulk `lightning` import overload | Medium | Low | Write stall | Ingestion monitor | Throttle import concurrency |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises, fintechs, and AI builders outgrowing single-node MySQL and wanting unified HTAP + vector SQL. |
| **Positioning & Messaging** | Markets TiDB as "built for agentic workloads that grow unpredictably" (`www.tidb.io`, `v8.5.8`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `pingcap/tidb` (`40,887` stars), GitHub releases, Kubernetes operator, and TiDB Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial TiDB Cloud revenue reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led cloud and self-hosted pull: teams start MySQL-compatible and expand into HTAP/vector scale. |
| **Ecosystem, Partnerships & Moats** | Huge `40,887`-star community, `6,370` forks, `Apache-2.0` freedom, and native HTAP architecture. |
| **Retention, Expansion & Risks** | Data gravity retains fleets; competes with Vitess, CloudNativePG, and hyperscale managed databases. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat TiDB as external `Apache-2.0` `Interop` SQL target queried via read-only sandboxed clients.
* **Zero-lock-in land-and-expand path:** Keep Sharbh fast and self-contained on embedded SQLite/`duckdb` locally.
* **Boundary messaging:** Require `v8.5.8+` / `v7.5.8+`, scope backup IAM, and keep distributed DB daemons outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes TiDB Effective Today

* Leads `Apache-2.0` distributed MySQL-compatible HTAP and vector SQL (`40,887` stars, `v8.5.8`) with integrated `br/`, `dumpling/`, and `lightning/` tooling.

### 2. How Sharbh Outperforms or Uses It

* **Zero-daemon local workflow:** Sharbh uses embedded SQLite and [DuckDB](../duckdb/README.md) locally (`srx-verify`, `srxd`, `ADR-0008`) instead of distributed clusters.
* **Least-privilege SQL `Interop`:** Connects to external TiDB endpoints inside `srx-sandbox` with read-only credentials and query timeouts.
* **Inline PR auditing:** Validates migrations and TLS posture before execution.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring multi-tier distributed clusters to store local developer state.
* Bundling three cloud-vendor storage/KMS SDK trees inside a single runtime binary.
* Publishing patch tags without inline release-note summaries on GitHub.

---

## Primary Sources

* [pingcap/tidb Repository (Apache-2.0)](https://github.com/pingcap/tidb)
* [TiDB Official Website](https://www.tidb.io/)
* [TiDB `v8.5.8` Release](https://github.com/pingcap/tidb/releases/tag/v8.5.8)
* [TiDB `v8.5.8` Release Notes Docs](https://docs.pingcap.com/tidb/stable/release-8.5.8)
* [GHSA-4whx-7p29-mq22 (`CVE-2022-31011`)](https://github.com/pingcap/tidb/security/advisories/GHSA-4whx-7p29-mq22)

---

## Cross-References

* [Vitess Dossier](../vitess/README.md)
* [CloudNativePG Dossier](../cloudnative-pg/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
