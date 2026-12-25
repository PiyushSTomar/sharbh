# YugabyteDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [yugabyte/yugabyte-db](https://github.com/yugabyte/yugabyte-db) *(`yugabyte.com`)*
* **Access & License:** Split monorepo: core DB **`Apache-2.0`**; `managed/` and `troubleshoot/` **`Polyform Free Trial License 1.0.0`** (`LICENSE.md`; GitHub API returns `NOASSERTION`)
* **Language / Stack:** **C / C++** + **Java** + **Scala** + **Python** + **React** distributed SQL database (`src/`, `managed/`, `troubleshoot/`, `architecture/`, `yugabyted-ui/`, `java/`, `python/`, `docker/`, `cloud/`, `pg15_tests/`, `bin/`, `buf.yaml`, `buf.lock`, `CMakeLists.txt`, `LICENSE.md`, `NOTICE.txt`, `AGENTS.md`, `.agents/`, `.claude/`, `.cursor/`, `.fossa-local.yml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **YugabyteDB** (`yugabyte/yugabyte-db`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `yugabyte/yugabyte-db` | SPDX `Apache-2.0 / Polyform-Free-Trial-1.0.0` | release `v2024.2.12.0` | stars `10,710` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `yugabyted`, `ysqlsh`, `ycqlsh`, and build scripts inside `bin/` and `yb_build.sh`. |
| **TUI** | Partial | Interactive SQL/CQL shells (`ysqlsh`, `ycqlsh`) without a full-screen TUI. |
| **Desktop GUI** | None | Distributed cluster daemon with web administration UIs. |
| **IDE** | Partial | Ships `AGENTS.md`, `REVIEW.md`, `.agents/`, `.claude/`, and `.cursor/`. |
| **Web** | Full | Ships `yugabyted-ui/` plus commercial YugabyteDB Anywhere UI under `managed/`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Web consoles render inside tablet browsers. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `10,710` stars, `1,424` forks, and `9,577` open issues on `yugabyte/yugabyte-db`.
* **Split-license trap (`LICENSE.md`):** Core database (`src/yb/`, `src/postgres/`, `bin/`, `java/`, `python/`) ships under `Apache-2.0`, while `managed/` (YugabyteDB Anywhere) and `troubleshoot/` enforce **`Polyform Free Trial License 1.0.0`** (32-day evaluation limit).
* **Multi-branch releases:** Maintains both `v2024.2.12.0` (`2026-12-22`) and `v2026.1.3.3` (`2026-12-16`) concurrently.
* **License audit config:** Root includes `.fossa-local.yml`, `.fossa-platform.yml`, and `licenses/`.

---

## Core Concepts and Technical Mechanisms

* **Core DocDB & consensus (`src/yb/`):** Implements Raft-replicated tablet storage, distributed transactions, and master/tserver processes under `Apache-2.0`.
* **PostgreSQL compatibility layer (`src/postgres/`, `pg15_tests/`):** Adapts PostgreSQL query execution for YSQL distributed SQL compatibility.
* **Connection pooling (`src/odyssey/`):** Bundles a BSD-style connection pooler noted explicitly inside `LICENSE.md`.
* **Commercial control plane (`managed/`, `troubleshoot/`):** Ships YugabyteDB Anywhere (Scala/Java backend, React UI, installers) under `Polyform Free Trial License 1.0.0`, disqualifying monorepo linkage.
* **Cluster UI (`yugabyted-ui/`):** Provides local single-node and multi-node topology status in browsers.
* **Architecture docs (`architecture/`):** Documents replication, sharding, and transaction protocol internals.
* **Protobuf & build manifests (`buf.yaml`, `buf.lock`, `CMakeLists.txt`, `yb_build.sh`):** Coordinates multi-language C++/Java/Python builds (`java/`, `python/`, `cmake_modules/`).
* **Cloud & container assets (`cloud/`, `docker/`, `yb_release_manifest.json`):** Packages deployment images and release metadata.
* **Agent & review files (`AGENTS.md`, `REVIEW.md`, `.agents/`, `.claude/`, `.cursor/`):** Supplies repository workflow rules for AI coding assistants.
* **License compliance tooling (`.fossa-local.yml`, `.fossa-platform.yml`, `LICENSE.md`, `NOTICE.txt`):** Separates `Apache-2.0` core binaries from Polyform YBA artifacts.
* **Why Sharbh marks it Disqualified:** In-repo **`Polyform Free Trial License 1.0.0`** (`managed/`, `troubleshoot/`) bars clean monorepo code, schema, prompt, or runtime linkage under Sharbh's `Apache-2.0` boundary; Sharbh routes distributed SQL/KV workloads to pure `Apache-2.0` `TiKV`/`TiDB` or `PostgreSQL` (`ADR-0008`).

```mermaid
flowchart LR
    Repo["yugabyte-db (Split Monorepo)"] --> Gate["Sharbh License Boundary"]
    Gate --> Core["src/yb + src/postgres (Apache-2.0)"]
    Gate --> Trial["managed + troubleshoot (Polyform Trial)"]
    Trial --> Reject["Disqualified Monorepo Linkage"]
    Gate --> Alt["Alternative: TiKV / TiDB / PostgreSQL"]
```

---

## Release Notes and Feature Evolution

* **`v2024.2.12.0` (`2026-12-22`, pushed `2026-12-25`, `10,710` stars, `Apache-2.0 / Polyform-Free-Trial-1.0.0`):** Latest LTS patch release in the `2024.2` branch.
* **`v2026.1.3.3` (`2026-12-16`) and `v2026.1.3.2` (`2026-12-01`):** Active current major release series.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build & tooling files:** `CMakeLists.txt`, `buf.yaml`, `buf.lock`, `yb.env`, `yb_release_manifest.json`, and `version.txt`.
* **License boundary files:** `LICENSE.md`, `NOTICE.txt`, `licenses/APACHE-LICENSE-2.0.txt`, and `licenses/POLYFORM-FREE-TRIAL-LICENSE-1.0.0.txt`.
* **Trust scope:** Exclude `managed/` and `troubleshoot/` completely from Sharbh repositories and builds.
* **Keybindings:** Standard `psql`-style editing inside `ysqlsh` only.

---

## Developer Workflow Analysis

1. **Enforce monorepo license gate:** Flag `managed/` and `troubleshoot/` (`Polyform Free Trial 1.0.0`) as `Disqualified` inside Sharbh compliance checks.
2. **Route pure-permissive SQL/KV:** Select pure `Apache-2.0` `TiKV`/`TiDB` or `PostgreSQL` for new distributed or relational projects.
3. **Separate standalone binaries:** If external teams still run YugabyteDB Core, verify downloads come solely from standalone `Apache-2.0` database artifacts without YBA.
4. **Protect credentials:** Keep database tokens inside `srx-vault` and restrict queries via `srx-policy` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,710` stars, `1,424` forks, and `9,577` open issues on `yugabyte/yugabyte-db`.
* **Distributed SQL throughput, failover latency, and RAM footprint:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect upstream `LICENSE.md`, vendor security bulletins, and NVD for current CVEs (no CVEs invented).
* **License-compliance risk:** Embedding `managed/` or `troubleshoot/` beyond the 32-day Polyform evaluation window breaches commercial terms.
* **User pain points:** Huge `9,577` open-issue backlog, heavy multi-language monorepo builds (`C++`/`Java`/`Scala`/`React`), and confusing split-license packaging inside one Git repo.

---

## Architectural Trade-offs and Limitations

* **PostgreSQL-compatible distributed SQL vs. monorepo license split:** Geo-distributed Raft storage with YSQL compatibility is strong, yet mixing `Apache-2.0` core and `Polyform Free Trial 1.0.0` management code creates high legal and build friction.
* **Hard disqualification:** Sharbh excludes the monorepo from code, prompt, schema, and primary runtime linkage.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| PostgreSQL-compatible distributed SQL (`10,710` stars, `v2024.2.12.0` / `v2026.1.3.3`). | In-repo `Polyform Free Trial 1.0.0` (`managed/`, `troubleshoot/`) splits licensing. |
| Standalone `Apache-2.0` core DB binaries plus `yugabyted-ui/`. | Massive `9,577` open-issue backlog and heavy multi-language monorepo build. |

| Opportunities | Threats |
| :--- | :--- |
| Validates enterprise demand for distributed PostgreSQL-wire databases. | Pure `Apache-2.0` `TiKV`/`TiDB` and `PostgreSQL` avoid mixed-license friction. |
| Active dual-branch LTS (`v2024.2.x`) and current (`v2026.1.x`) lines. | Developers inadvertently pulling `managed/` risk Polyform license violations. |

* **Strategic takeaway:** Keep `yugabyte/yugabyte-db` **`Disqualified`** at monorepo level due to `Polyform Free Trial 1.0.0`; route distributed SQL/KV work to pure `Apache-2.0` `TiKV`/`TiDB` or `PostgreSQL`.

---

## Competitive Positioning and TCO

| Dimension | YugabyteDB (`v2024.2.12.0`) | TiKV (`v8.5.8`) | FoundationDB (`7.4.11`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Split `Apache-2.0` / `Polyform` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Distributed SQL + YBA | Distributed Rust KV | Distributed C++ KV | Multi-surface Rust ADE |
| Runtime | C++ / PG / Java / Scala | Rust | C++ / Flow | Pure Rust |
| Pricing / cost | Core `$0` / YBA paid | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Core database binaries carry `$0` license fees; YugabyteDB Anywhere requires commercial subscriptions after 32 days plus multi-node cluster compute and ops staff.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Database engineer:** Wants PostgreSQL-compatible distributed SQL that survives node or region failures.
* **Backend developer:** Wants YSQL drivers matching standard Postgres ecosystems.
* **Security operator:** Wants clean license provenance, zero hidden trial code, and verified TLS/RBAC.
* **Switching costs and lock-in:** Low for standard SQL schemas; high for distributed tablet partitioning, geo-replication configs, and `managed/` YBA automation.

---

## STRIDE Threat Model

| Category | Risk in YugabyteDB (`v2024.2.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Exposed unauthenticated YSQL/YCQL or UI ports | Enforce TLS + auth; keep creds in `srx-vault` |
| **Tampering** | Polyform trial code enters `Apache-2.0` repo | Enforce `Disqualified` license gate |
| **Repudiation** | Unaudited cluster admin operations | Log external DB calls in `srx-telemetry` |
| **Information Disclosure** | Overbroad cross-tenant SQL roles | Apply read-only roles via `srx-policy` |
| **Denial of Service** | Distributed transaction contention stalls nodes | Cap query timeouts and pools |
| **Elevation of Privilege** | Commercial YBA control plane breach | Exclude `managed/` and isolate cluster admin |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `Polyform Free Trial 1.0.0` violation | High | Low | Legal/compliance breach | License audit gate | Remove `managed/`/`troubleshoot/`; use `TiKV`/`PG` |
| Split-brain / Raft quorum loss | High | Low | Write unavailability | Quorum telemetry | Restore healthy majority nodes |
| Heavy upgrade skew across dual lines | Medium | Medium | Broken YSQL compat | Version pin test | Align `2024.2` or `2026.1` line |
| Unbounded connection fan-out | Medium | Medium | Server memory pressure | Pool metrics | Cap connections and timeouts |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises migrating Oracle/PostgreSQL workloads to geo-distributed cloud-native SQL. |
| **Positioning & Messaging** | Markets "the cloud native distributed SQL database for mission-critical applications" (`yugabyte.com`). |
| **Distribution & Acquisition Channels** | Distributed via `yugabyte/yugabyte-db` (`10,710` stars), binaries, Docker, and YugabyteDB Aeon. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` core (`$0`); YBA (`Polyform Free Trial`) and Aeon pricing are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Core Postgres compatibility funnels enterprise operators into 32-day YBA trials and subscriptions. |
| **Ecosystem, Partnerships & Moats** | PostgreSQL fork compatibility and dual LTS/current release cadence. |
| **Retention, Expansion & Risks** | Mission-critical state retains orgs; mixed licensing and `9,577` issues create friction. |

### Sharbh Counter-GTM Playbook

* **Zero trial-ware in repo:** Keep Sharbh purely `Apache-2.0` end-to-end without 32-day Polyform management directories (`ADR-0008`).
* **Pure-permissive routing:** Guide distributed KV/SQL users toward pure `Apache-2.0` `TiKV`/`TiDB` or `PostgreSQL`.
* **Vaulted DB access:** Manage external credentials strictly inside `srx-vault`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes YugabyteDB Effective Today

* Offers distributed Raft-replicated PostgreSQL compatibility (`10,710` stars, `v2024.2.12.0` / `v2026.1.3.3`) with standalone `Apache-2.0` core binaries.

### 2. How Sharbh Outperforms or Uses It

* **Hard monorepo exclusion:** Marks `yugabyte/yugabyte-db` **`Disqualified`** due to in-repo `Polyform Free Trial License 1.0.0` (`managed/`, `troubleshoot/`, `ADR-0008`).
* **Permissive routing:** Points distributed KV/SQL workloads to pure `Apache-2.0` `TiKV`/`TiDB` or `PostgreSQL`.
* **Lean local core:** Never embeds JVM/C++ distributed databases inside `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Bundling 32-day `Polyform Free Trial License 1.0.0` management software inside an `Apache-2.0` database repository.
* Heavy multi-language monorepo build chains (`C++`, `Java`, `Scala`, `React`) for local tooling.
* Carrying a `9,577`-issue backlog across mixed open-source and commercial boundaries.

---

## Primary Sources

* [yugabyte/yugabyte-db Repository (Split License)](https://github.com/yugabyte/yugabyte-db)
* [YugabyteDB Official Site](https://www.yugabyte.com)
* [YugabyteDB `LICENSE.md`](https://github.com/yugabyte/yugabyte-db/blob/master/LICENSE.md)
* [YugabyteDB `v2024.2.12.0` Release Notes](https://github.com/yugabyte/yugabyte-db/releases/tag/v2024.2.12.0)

---

## Cross-References

* [TiKV Dossier](../tikv/README.md)
* [FoundationDB Dossier](../foundationdb/README.md)
* [TiDB Dossier](../tidb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
