# ScyllaDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [scylladb/scylladb](https://github.com/scylladb/scylladb) *(`scylladb.com`)*
* **Access & License:** **Source-available proprietary**, **`ScyllaDB Software License Agreement v1.1`** (`LICENSE-ScyllaDB-Source-Available.md`, updated `2026-04-12`)
* **Language / Stack:** **C++** (Seastar thread-per-core) + **Rust** (`rust/`) NoSQL store compatible with Cassandra and DynamoDB (`.claude/`, `.github/`, `alternator/`, `api/`, `audit/`, `auth/`, `cdc/`, `compaction/`, `cql3/`, `db/`, `dht/`, `ent/`, `gms/`, `index/`, `lang/`, `licenses/`, `locator/`, `mutation/`, `node_ops/`, `pgo/`, `query/`, `raft/`, `repair/`, `replica/`, `rust/`, `schema/`, `service/`, `sstables/`, `streaming/`, `tasks/`, `tracing/`, `transport/`, `vector_search/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **ScyllaDB** (`scylladb/scylladb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `scylladb/scylladb` | SPDX `NOASSERTION` | release `scylla-2026.4.2` | stars `15,930` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `scylla` database binary, nodetool, CQL/Alternator endpoints, and `tools/` utilities. |
| **TUI** | None | CLI tools and logs only; no full-screen TUI. |
| **Desktop GUI** | None | Headless C++/Seastar database server. |
| **IDE** | Partial | Repository includes `.claude/` contributor metadata; no official IDE plugin. |
| **Web** | None | REST management API (`api/`); monitoring dashboards run externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Never-Customer restriction (`v1.1`, `2026-04-12`):** `LICENSE-ScyllaDB-Source-Available.md` grants rights strictly to entities with zero commercial relationship with ScyllaDB in the past `12` months.
* **Revocable IP assignment clause (`v1.1`):** License is revocable and irrevocably assigns all modified works ("Licensed Work") back to ScyllaDB Ltd.
* **Total ban for existing customers:** Existing Commercial Customers cannot download or deploy the source-available build even for new workloads.
* **Tag-only GitHub distribution:** GitHub Releases API returns `[]`; latest visible tag is `scylla-2026.4.2`.

---

## Core Concepts and Technical Mechanisms

* **Thread-per-core Seastar engine (`replica/`, `service/`, `tasks/`):** Runs shared-nothing async C++ shards pinned to CPU cores for predictable tail latency.
* **Cassandra CQL compatibility (`cql3/`, `sstables/`, `dht/`):** Supports CQL3 queries, SSTable compaction (`compaction/`), streaming, and repair (`repair/`).
* **DynamoDB-compatible API (`alternator/`):** Exposes DynamoDB wire endpoints directly atop the same shard-per-core engine.
* **Raft metadata and CDC (`raft/`, `cdc/`):** Tracks schema/topology changes with Raft and emits Change Data Capture streams.
* **Vector search and Rust helpers (`vector_search/`, `rust/`):** Adds vector search modules alongside Rust helper crates inside the C++ tree.
* **Proprietary `v1.1` Never-Customer wall (`LICENSE-ScyllaDB-Source-Available.md`):** Updated `2026-04-12`; bars any customer from the past `12` months from using source-available builds.
* **Irrevocable modification assignment (`v1.1`):** Transfers full ownership of any modified "Licensed Work" to ScyllaDB Ltd.
* **Enterprise folder co-located (`ent/`):** Mixes enterprise-oriented components inside the main repository tree.
* **Keyspace privilege escalation (`CVE-2023-33972`, `GHSA-ww5v-p45p-3vhq`):** High-severity `2023-09-27` advisory escalated `CREATE` on a keyspace to full table permissions.
* **LZ4 auth bypass (`CVE-2022-29240`, `GHSA-25pq-rrqm-6fmr`):** High-severity `2022-09-15` advisory documented uninitialized memory read in LZ4 decompression causing authentication bypass.
* **Why Sharbh disqualifies it:** Sharbh excludes ScyllaDB due to its revocable **Never-Customer** license (`LICENSE-ScyllaDB-Source-Available.md`) and mandatory IP assignment of modifications (`ADR-0008`).

```mermaid
flowchart LR
    Scylla["ScyllaDB scylla-2026.4.2 (Proprietary v1.1)"] --> Never["Never-Customer + Revocable + IP Assign"]
    Never --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-policy (Apache-2.0 Boundary)"] --> Alt["TiDB / Vitess / ClickHouse / Dragonfly"]
```

---

## Release Notes and Feature Evolution

* **`scylla-2026.4.2` (latest git tag, pushed `2026-12-23`, `15,930` stars, `ScyllaDB Software License Agreement v1.1`):** GitHub Releases API returns `[]`; upstream tags releases directly (`scylla-2026.4.2`, `scylla-2026.4.1`, `scylla-2026.4.0`) with external release notes.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifest:** `LICENSE-ScyllaDB-Source-Available.md` (`Version 1.1`, updated `2026-04-12`).
* **Repository layout:** `.claude/`, `alternator/`, `api/`, `audit/`, `auth/`, `cdc/`, `compaction/`, `cql3/`, `db/`, `dht/`, `ent/`, `gms/`, `index/`, `lang/`, `licenses/`, `locator/`, `mutation/`, `node_ops/`, `pgo/`, `query/`, `raft/`, `repair/`, `replica/`, `rust/`, `schema/`, `service/`, `sstables/`, `streaming/`, `tasks/`, `tracing/`, `transport/`, `vector_search/`.
* **Keybindings:** None (documented for exclusion review only).

---

## Developer Workflow Analysis

1. **Enforce strict license exclusion:** Do not copy ScyllaDB code, schemas, patches, or Seastar patterns into Sharbh (`ADR-0008`).
2. **Prevent IP assignment traps:** Never submit or fork under agreements that revoke rights and assign modifications to a vendor.
3. **Choose permissive data-store peers:** Target `Apache-2.0` [TiDB](../tidb/README.md), [Vitess](../vitess/README.md), or [ClickHouse](../clickhouse/README.md).
4. **Harden decompression boundaries:** Learn from `CVE-2022-29240` by initializing buffers strictly and fuzzing every decoder.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `15,930` stars on `scylladb/scylladb` (`ScyllaDB Software License Agreement v1.1`), latest tag `scylla-2026.4.2`.
* **Throughput and P99 latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2023-33972` / `GHSA-ww5v-p45p-3vhq` (High, `2023-09-27`):** Privilege escalation from `CREATE` on keyspace to full permissions on a table in that keyspace.
* **`CVE-2022-29240` / `GHSA-25pq-rrqm-6fmr` (High, `2022-09-15`):** Uninitialized memory read in LZ4 decompression leads to authentication bypass.
* **User pain points:** Severe `v1.1` Never-Customer prohibition, revocable grant, forced IP assignment, and loss of OSI open-source freedoms.

---

## Architectural Trade-offs and Limitations

* **High-throughput C++/Seastar engine vs. toxic license terms:** Shard-per-core execution delivers strong hardware efficiency, yet `v1.1` (`2026-04-12`) strips commercial eligibility from past customers and revokes independent modification rights.
* **No clean-room reuse:** Sharbh keeps zero dependency or linkage with ScyllaDB code.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast C++/Seastar thread-per-core engine (`15,930` stars, `scylla-2026.4.2`) supporting CQL and DynamoDB APIs. | **Revocable Never-Customer license (`v1.1`)** bars past/existing commercial customers completely. |
| Adds Raft metadata (`raft/`), CDC (`cdc/`), and `vector_search/` beside Rust helpers. | Irrevocably assigns all modified works ("Licensed Work") back to ScyllaDB Ltd. |

| Opportunities | Threats |
| :--- | :--- |
| Public Seastar architecture concepts inform lock-free scheduling research cleanly. | Legal teams ban Never-Customer source-available licenses from corporate portfolios. |
| External teams keep CQL/DynamoDB wire portability across alternate engines. | Permissive `Apache-2.0` stores ([ClickHouse](../clickhouse/README.md), [TiDB](../tidb/README.md)) and [Redpanda](../redpanda/README.md) peer trends show license churn. |

* **Strategic takeaway:** Keep ScyllaDB strictly `Disqualified` due to its revocable Never-Customer and forced IP-assignment terms (`v1.1`, `2026-04-12`).

---

## Competitive Positioning and TCO

| Dimension | ScyllaDB (`2026.4.2`) | TiDB (`v8.5.8`) | Dragonfly (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Never-Customer Proprietary (`Disqualified`) | `Apache-2.0` | `BSL-1.1` (check tier) | Clean-room `Apache-2.0` core |
| Revocable grant | Yes | No | No | No |
| Modification IP assign | Yes (to ScyllaDB Ltd.) | No (DCO) | No | No (DCO only) |
| Pricing / cost | Commercial (`Undisclosed`) | `$0` OSS | `$0` self-host tier | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Commercial subscription lock-in and Never-Customer legal review raise TCO over pure `Apache-2.0` databases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **High-scale backend engineer:** Wants predictable P99 latency across CQL or DynamoDB-compatible workloads.
* **Security team:** Watches for LZ4 uninitialized reads (`CVE-2022-29240`) and keyspace privilege flaws (`CVE-2023-33972`).
* **Legal and procurement team:** Rejects `v1.1` Never-Customer and irrevocable modification assignment clauses outright.
* **Switching costs and lock-in:** High once large SSTable clusters and `alternator/` workloads grow; legal churn from `v1.1` drives evaluation of `Apache-2.0` alternatives.

---

## STRIDE Threat Model

| Category | Risk in ScyllaDB (`scylla-2026.4.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | LZ4 auth bypass (`CVE-2022-29240`) | Ban ScyllaDB linkage; use safe Rust decoders |
| **Tampering** | Unauthorized table edits (`CVE-2023-33972`) | Enforce strict scoped RBAC in `srx-policy` |
| **Repudiation** | Missing public GitHub Release notes | Rely on verifiable OSS releases only |
| **Information Disclosure** | Uninitialized memory leak (`CVE-2022-29240`) | Pure-Rust memory safety across `srxd` |
| **Denial of Service** | License revocation halts legal use | Enforce `Apache-2.0` allowlist via `cargo xtask` |
| **Elevation of Privilege** | `CREATE` keyspace escalation (`CVE-2023-33972`) | Test least-privilege inheritance strictly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Never-Customer license violation | Critical | Medium | Unauthorized download/use | Legal/procurement check | Stop use; move to `Apache-2.0` store |
| Forced IP assignment on fork | High | Low | Loss of custom patch IP | License audit | Never fork under `v1.1` |
| LZ4 auth bypass (`CVE-2022-29240`) | High | Low | Cluster auth compromise | Version + CVE check | Upgrade past `2022-09-15` fix |
| Keyspace privilege escalation | High | Low | Full table compromise | Authz audit | Upgrade past `2023-09-27` fix |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | High-throughput enterprises migrating off Cassandra or DynamoDB for lower hardware cost. |
| **Positioning & Messaging** | Markets "NoSQL data store using the Seastar framework" (`scylladb.com`, `scylla-2026.4.2`). |
| **Distribution & Acquisition Channels** | Distributed via `scylladb/scylladb` (`15,930` stars) for Never Customers and commercial DBaaS/Enterprise sales. |
| **Pricing, Packaging & Monetization** | Paid commercial subscriptions and DBaaS (`Undisclosed` ARR); source-available free tier limited to Never Customers. |
| **Sales Motion & Adoption Loop** | Strict commercial funnel barring existing customers from source-available self-hosting. |
| **Ecosystem, Partnerships & Moats** | CQL/DynamoDB drop-in compatibility and shard-per-core performance reputation. |
| **Retention, Expansion & Risks** | Data gravity locks in customers; `v1.1` terms sharply reduce goodwill among OSS evaluators. |

### Sharbh Counter-GTM Playbook

* **DCO-only, irrevocable `Apache-2.0`:** Sharbh never demands IP assignment or revocable Never-Customer rules (`ADR-0008`).
* **Memory-safe Rust alternative:** Avoid C++ uninitialized-read classes (`CVE-2022-29240`) natively.
* **Clean exclusion:** Keep zero ScyllaDB code, templates, or runtime links in Sharbh.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes ScyllaDB Effective Today

* Delivers shard-per-core C++/Seastar efficiency across CQL3 and DynamoDB-compatible APIs (`15,930` stars, tag `scylla-2026.4.2`).

### 2. How Sharbh Outperforms or Uses It

* **Unencumbered `Apache-2.0` governance:** Zero revocable grants, zero Never-Customer clauses, and zero forced IP assignment (`srx-policy`, `srxd`, `ADR-0008`).
* **Memory-safe decompression:** Pure Rust eliminates uninitialized-read bugs like `CVE-2022-29240` by default.
* **Clean permissive routing:** Points database `Interop` toward `Apache-2.0` [TiDB](../tidb/README.md), [Vitess](../vitess/README.md), and [ClickHouse](../clickhouse/README.md).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Restricting software access to "Never Customers" under a revocable agreement (`v1.1`, `2026-04-12`).
* Irrevocably assigning user modifications back to the vendor.
* C++ uninitialized memory reads inside protocol decompression paths (`CVE-2022-29240`).

---

## Primary Sources

* [scylladb/scylladb Repository (ScyllaDB Software License v1.1)](https://github.com/scylladb/scylladb)
* [ScyllaDB Official Website](http://scylladb.com)
* [ScyllaDB Software License Agreement `v1.1`](https://github.com/scylladb/scylladb/blob/master/LICENSE-ScyllaDB-Source-Available.md)
* [GHSA-ww5v-p45p-3vhq (`CVE-2023-33972`)](https://github.com/scylladb/scylladb/security/advisories/GHSA-ww5v-p45p-3vhq)
* [GHSA-25pq-rrqm-6fmr (`CVE-2022-29240`)](https://github.com/scylladb/scylladb/security/advisories/GHSA-25pq-rrqm-6fmr)

---

## Cross-References

* [Redpanda Dossier](../redpanda/README.md)
* [TiDB Dossier](../tidb/README.md)
* [Vitess Dossier](../vitess/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [Dragonfly Dossier](../dragonfly/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
