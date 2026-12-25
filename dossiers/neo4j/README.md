# Neo4j

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [neo4j/neo4j](https://github.com/neo4j/neo4j) *(`neo4j.com`)*
* **Access & License:** **Strong copyleft**, **`GPL-3.0`** (`LICENSE.txt`, Community Edition; proprietary Enterprise license)
* **Language / Stack:** **Java** native property-graph database implementing Cypher and Bolt (`.github/`, `.mvn/`, `annotations/`, `community/`, `packaging/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Neo4j** (`neo4j/neo4j`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `neo4j/neo4j` | SPDX `GPL-3.0` | release `3.2.0-alpha08` | stars `17,622` | pushed `2026-12-10` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `neo4j`, `neo4j-admin`, and Cypher shell binaries (`community/`, `packaging/`). |
| **TUI** | None | Line-oriented Cypher shell only. |
| **Desktop GUI** | None | Separate proprietary Neo4j Desktop app lives outside this repo. |
| **IDE** | None | No official IDE extension in this repo. |
| **Web** | Partial | Embedded Neo4j Browser web query UI (separate tag `browser-0.1.24`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive Neo4j Browser views only. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strong copyleft `GPL-3.0` (`LICENSE.txt`):** Community Edition is licensed under `GPL-3.0` — excluded by Sharbh's license policy (`AGENTS.md`).
* **Stale GitHub Releases tab:** GitHub Releases API still stops at `2017` `3.3.0-beta01`, while active git tags use CalVer (`2026.11.0`, `2026.10.2`, `2026.09.0`).
* **Default branch quirk:** Repository defaults to a release branch (`release/2026.11`) rather than `main`.
* **External security notices:** GitHub Security Advisories returns `[]`; Neo4j publishes advisories externally.

---

## Core Concepts and Technical Mechanisms

* **Native property-graph engine (`community/`):** Stores nodes, relationships, labels, and properties natively with index-free adjacency and ACID transactions.
* **Cypher query language:** Expresses declarative pattern-matching graph traversals over Bolt binary transport.
* **Excluded `GPL-3.0` license (`LICENSE.txt`):** Community Edition uses strong copyleft `GPL-3.0`; Enterprise Edition requires a commercial contract.
* **Maven build tree (`.mvn/`, `annotations/`):** Organizes Java/JVM graph kernel modules and packaging scripts (`packaging/`).
* **CalVer release branch model:** Default branch tracks `release/2026.11` with tags `2026.11.0`, `2026.10.2`, `2026.10.1`, `2026.10.0`, `2026.09.0`.
* **Stale GitHub Releases metadata:** Automated release tools reading `/releases/latest` see `2017` tags instead of `2026.11.0`.
* **Separate browser tag:** Repo includes `browser-0.1.24` tag for embedded Neo4j Browser assets.
* **Clustering/RBAC Enterprise split:** Multi-cluster HA and granular security live behind paid Enterprise licenses.
* **Empty GHSA feed:** GitHub Advisories returns `[]`, requiring external bulletin checks.
* **Pure-Rust graph discipline:** Sharbh keeps local code/symbol graphs inside pure-Rust `Apache-2.0` indexes (`srx-index`), avoiding JVM graph databases.
* **Why Sharbh disqualifies it:** Sharbh excludes Neo4j strictly under **`GPL-3.0`** (`LICENSE.txt`, `ADR-0008`), blocking code reuse, driver bundling, and JVM runtime linkage.

```mermaid
flowchart LR
    N4J["Neo4j 2026.11.0 (GPL-3.0 Community / Commercial EE)"] --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-index (Pure Rust, Apache-2.0)"] --> Alt["Local Symbol Graph + SCIP"]
```

---

## Release Notes and Feature Evolution

* **`2026.11.0` (latest CalVer git tag, default branch `release/2026.11`, pushed `2026-12-10`, `17,622` stars, `GPL-3.0`):** Note GitHub Releases API stops at `2017` `3.3.0-beta01`; active tags track `2026.11.0`, `2026.10.2`, `2026.10.1`, `2026.09.0`, `2026.08.1`, `2026.08.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifest (`LICENSE.txt`):** `GNU GENERAL PUBLIC LICENSE Version 3` (`GPL-3.0`).
* **Repository layout:** `.github/`, `.mvn/`, `annotations/`, `community/`, `packaging/`.
* **Keybindings:** None (documented for exclusion review only).

---

## Developer Workflow Analysis

1. **Enforce strict `GPL-3.0` exclusion:** Do not copy Neo4j code, Cypher grammar tables, or `community/` modules into Sharbh (`ADR-0008`).
2. **Use `srx-index` for local code graphs:** Pure-Rust symbol/reference graphs fit inside Sharbh's `Apache-2.0` memory budget.
3. **Never rely on GitHub `/releases/latest` for Neo4j:** Active releases ship only as CalVer git tags (`2026.11.0`).
4. **Track permissive databases for external analytics:** Use `Apache-2.0` [TiDB](../tidb/README.md), [ClickHouse](../clickhouse/README.md), or [OpenSearch](../opensearch/README.md).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,622` stars on `neo4j/neo4j` (`GPL-3.0`), latest CalVer tag `2026.11.0`.
* **Traversal latency and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs; Neo4j publishes bulletins externally).
* **User pain points:** Strong copyleft `GPL-3.0` restrictions, commercial Enterprise gating for HA/RBAC, heavy JVM heap footprint, and stale `2017` GitHub Releases page.

---

## Architectural Trade-offs and Limitations

* **Expressive Cypher property-graph engine vs. `GPL-3.0` and JVM weight:** Pioneered native graph databases (`17,622` stars), yet locks Community Edition under `GPL-3.0` and gates clustering/RBAC behind paid Enterprise licenses.
* **Pure-Rust local code graph:** Sharbh builds symbol and dependency graphs natively inside `srx-index` without JVM graph servers.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Pioneer native property-graph database (`17,622` stars, tag `2026.11.0`) with Cypher/Bolt standards. | **`GPL-3.0` strong copyleft** (`LICENSE.txt`) disqualifies Sharbh reuse and bundling. |
| Active CalVer release cadence (`release/2026.11`) and polished Neo4j Browser UX. | Stale `2017` GitHub Releases page, empty GHSA feed, and heavy JVM footprint. |

| Opportunities | Threats |
| :--- | :--- |
| Public Cypher/Bolt concepts inspire graph-query ergonomics clean-room. | Embedded pure-Rust and SQL/graph extensions cut standalone JVM DB demand. |
| AuraDB cloud serves enterprise graph workloads. | `GPL-3.0` + Enterprise HA gating limits adoption inside permissive OSS platforms. |

* **Strategic takeaway:** Keep Neo4j strictly `Disqualified` under `GPL-3.0`, serving code/symbol graphs locally via pure-Rust `Apache-2.0` `srx-index`.

---

## Competitive Positioning and TCO

| Dimension | Neo4j (`2026.11.0`) | TiDB (`v8.5.8`) | ClickHouse (`Interop`) | Sharbh Index (`srx-index`) |
| --- | --- | --- | --- | --- |
| Primary license | `GPL-3.0` / Commercial (`Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Data model | Property graph (Cypher) | Distributed SQL | Columnar OLAP | Local code/symbol graph |
| Runtime | Java (JVM) | Go + Rust (TiKV) | C++ | Pure Rust |
| Pricing / cost | `$0` GPL / EE paid | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Paid Enterprise HA/RBAC licenses, JVM heap sizing, and `GPL-3.0` legal review raise TCO sharply above embedded pure-Rust indexes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Graph application engineer:** Wants declarative Cypher pattern traversals over richly connected entities.
* **Enterprise architect:** Wants clustered ACID graph storage with RBAC and managed AuraDB hosting.
* **Legal and OSS platform team:** Rejects `GPL-3.0` copyleft code and commercial HA gates inside permissive stacks.
* **Switching costs and lock-in:** High due to Cypher queries, Bolt drivers, and graph schemas; licensing friction motivates lighter pure-Rust or SQL-based graph layers.

---

## STRIDE Threat Model

| Category | Risk in Neo4j (`2026.11.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Missing fine-grained RBAC in Community | Ban Neo4j linkage inside Sharbh |
| **Tampering** | `GPL-3.0` copyleft contamination | Enforce `cargo xtask` allowlist checks |
| **Repudiation** | Stale `2017` GitHub Release metadata | Track only maintained OSS feeds |
| **Information Disclosure** | External-only security bulletin lag | Keep code graphs local inside `srx-index` |
| **Denial of Service** | Unbounded Cypher traversal JVM OOM | Bound local graph walk depths strictly |
| **Elevation of Privilege** | Commercial gating of security features | Never gate core RBAC behind paid tiers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `GPL-3.0` license contamination | Critical | Low | Core license breach | `cargo xtask` audit | Remove copied code immediately |
| Automated tool reads stale `2017` tag | Medium | High | False version tracking | Tag vs. release check | Track CalVer tags directly (`2026.11.0`) |
| Missing external CVE bulletin | High | Low | Unpatched graph DB flaw | Vendor bulletin watch | Upgrade `2026.x` CalVer release |
| Unbounded graph traversal OOM | Medium | Medium | JVM heap crash | Heap/query alerts | Enforce query timeouts/depth caps |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises solving fraud, identity, knowledge-graph, and lineage problems. |
| **Positioning & Messaging** | Markets "Graphs for Everyone" (`neo4j.com`, tag `2026.11.0`). |
| **Distribution & Acquisition Channels** | Distributed via `neo4j/neo4j` (`17,622` stars), Neo4j Desktop, and AuraDB Cloud. |
| **Pricing, Packaging & Monetization** | `GPL-3.0` Community + paid Enterprise/AuraDB (`Undisclosed` exact ARR). |
| **Sales Motion & Adoption Loop** | Cypher developer adoption converting to paid Enterprise HA/RBAC and AuraDB. |
| **Ecosystem, Partnerships & Moats** | Cypher language mindshare and knowledge-graph/GraphRAG branding. |
| **Retention, Expansion & Risks** | Cypher/Bolt lock-in retains teams; `GPL-3.0` blocks embedding in permissive tools. |

### Sharbh Counter-GTM Playbook

* **Zero copyleft, zero paid security gates:** Keep Sharbh core pure `Apache-2.0` (`ADR-0008`).
* **Local pure-Rust code graph:** Build call/dependency graphs inside `srx-index` (`<= 180 MiB` budget).
* **No JVM server tax:** Avoid shipping Java graph databases for developer-workstation indexing.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Neo4j Effective Today

* Pioneered native property-graph storage and Cypher queries (`17,622` stars, tag `2026.11.0`).

### 2. How Sharbh Outperforms or Uses It

* **Permissive `Apache-2.0` core:** Excludes `GPL-3.0` (`LICENSE.txt`) and commercial HA/RBAC gates (`srx-policy`, `srxd`, `ADR-0008`).
* **Sub-second local Rust graphs:** `srx-index` indexes symbol/dependency edges natively with bounded memory.
* **Accurate release metadata:** Avoids stale release feeds by pinning verified primary tags directly.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Licensing core Community code under strong copyleft `GPL-3.0` (`LICENSE.txt`).
* Gating granular RBAC and HA clustering behind proprietary Enterprise tiers.
* Leaving GitHub Releases frozen at `2017` while pushing active tags on CalVer branches.

---

## Primary Sources

* [neo4j/neo4j Repository (GPL-3.0)](https://github.com/neo4j/neo4j)
* [Neo4j Official Website](http://neo4j.com)
* [Neo4j `LICENSE.txt` (`GPL-3.0`)](https://github.com/neo4j/neo4j/blob/release/2026.11/LICENSE.txt)

---

## Cross-References

* [TiDB Dossier](../tidb/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [OpenSearch Dossier](../opensearch/README.md)
* [Elasticsearch Dossier](../elasticsearch/README.md)
* [MongoDB Dossier](../mongodb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
