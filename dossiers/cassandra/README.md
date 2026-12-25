# Apache Cassandra

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/cassandra](https://github.com/apache/cassandra) *(`cassandra.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** wide-column distributed NoSQL database (default branch `trunk`; `.build/`, `.circleci/`, `.claude/`, `.github/`, `.idea/`, `.jenkins/`, `bin/`, `ci/`, `conf/`, `debian/`, `doc/`, `examples/`, `formalise/`, `ide/`, `lib/`, `modules/`, `pylib/`, `redhat/`, `src/`, `test/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Cassandra** (`apache/cassandra`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/cassandra` | SPDX `Apache-2.0` | release `cassandra-6.0-alpha2` | stars `10,202` | pushed `2026-12-22` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cassandra`, `nodetool`, `cqlsh` (`pylib/`), and SSTable tools (`bin/`, `tools/`). |
| **TUI** | None | No built-in terminal UI beyond `cqlsh` REPL. |
| **Desktop GUI** | None | Headless distributed database daemon. |
| **IDE** | None | No official IDE extension (repo includes `ide/` build helpers only). |
| **Web** | None | No built-in web admin UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Tag-only GitHub releases:** `apache/cassandra` GitHub Releases API returns `[]`; releases use Git tags (`cassandra-5.0.9` latest stable tag, `cassandra-6.0-alpha2` prerelease).
* **GitHub Advisories API:** Returns `[]` on `apache/cassandra`; ASF tracks CVEs outside GitHub GHSAs.
* **Formal verification directory (`formalise/`):** Houses formal modeling artifacts alongside multi-CI configs (`.circleci/`, `.jenkins/`, `.github/`).
* **Agent config directories:** Repo root includes `.claude/` alongside `.idea/` and packaging specs (`debian/`, `redhat/`).

---

## Core Concepts and Technical Mechanisms

* **Masterless ring architecture (`src/`, `conf/`):** Distributes partitions across peer nodes using consistent hashing, tunable replication factors, and quorum reads/writes with no single leader.
* **CQL query interface & shell (`pylib/`, `bin/`):** Exposes SQL-like Cassandra Query Language (`cqlsh`) backed by Python helpers alongside Java server binaries.
* **Node operations CLI (`bin/`, `tools/`):** Provides `nodetool` for compaction, repair, snapshot, ring inspection, and SSTable recovery tasks.
* **Active version lines (`trunk`, `cassandra-5.0.9`, `cassandra-6.0-alpha2`):** Maintains the `5.0.x` stable series (`cassandra-5.0.9`) while advancing `6.0-alpha2` on `trunk`.
* **Storage & SSTable tooling (`tools/`, `modules/`):** Manages immutable LSM-tree SSTables, commit logs, and modular extension packages.
* **Formal specification artifacts (`formalise/`):** Commits formal models for verifying distributed protocol invariants inside the main repo.
* **Multi-system CI matrix (`.build/`, `.circleci/`, `.jenkins/`, `.github/`):** Runs distributed tests across Ant/Gradle builds, Jenkins, and CircleCI pipelines.
* **OS packaging definitions (`debian/`, `redhat/`):** Ships official `.deb` and `.rpm` packaging manifests inside the source tree.
* **License advantage over ScyllaDB:** Preserves permissive `Apache-2.0` licensing, avoiding the source-available `ScyllaDB SLA v1.1` Never-Customer and IP-assignment restrictions.
* **JVM ops weight vs. Rust ADE:** Demands JVM heap tuning, repair schedules, and multi-node topology planning outside Sharbh's lightweight local daemon.
* **Why Sharbh uses it as Interop:** Sharbh targets external Cassandra clusters strictly via CQL/driver boundaries and audits TLS/auth config plus ASF CVE status inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Client["External CQL Client / Driver"] --> Ring["Cassandra 5.0.9 Ring (Apache-2.0)"]
    Ring --> NodeA["Peer Node A (SSTables / Commit Log)"]
    Ring --> NodeB["Peer Node B (Quorum Replica)"]
    Ring --> Ops["nodetool and cqlsh"]
    Ring --> Srx["Sharbh srx-verify Config Audit"]
```

---

## Release Notes and Feature Evolution

* **`cassandra-5.0.9` (latest stable Git tag, pushed `2026-12-22`, `10,202` stars, `Apache-2.0`):** Java distributed database on the `5.0.x` stable branch; GitHub Releases API returns `[]`.
* **Prerelease line:** `cassandra-6.0-alpha2` tag active alongside `trunk`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `.build/`, `bin/`, `ci/`, `conf/`, `debian/`, `doc/`, `examples/`, `formalise/`, `lib/`, `modules/`, `pylib/`, `redhat/`, `src/`, `test/`, `tools/`.
* **Configuration surface:** YAML node configs (`conf/cassandra.yaml`), JVM flags (`jvm*.options`), TLS/internode encryption, RBAC roles, and rack/datacenter snitches.
* **Keybindings:** `cqlsh` readline shell shortcuts only.

---

## Developer Workflow Analysis

1. **Pin stable tags (`cassandra-5.0.9+`):** Track ASF security bulletins directly because GitHub Releases and Advisories APIs return `[]`.
2. **Enable internode and client TLS:** Protect replication traffic and CQL queries with strict RBAC roles.
3. **Automate repair and compaction alerts:** Prevent zombie deletes and tombstones from degrading read latency.
4. **Integrate externally from Sharbh:** Keep JVM database nodes out of `srxd` and connect via CQL boundaries only (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,202` stars on `apache/cassandra` (`Apache-2.0`), stable Git tag `cassandra-5.0.9`.
* **Read/write latency, compaction overhead, and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/cassandra` (ASF tracks CVEs externally via project mailing lists and site docs).
* **Python helper surface (`pylib/`):** `cqlsh` adds a local Python dependency separate from the core Java server.
* **User pain points:** Complex data modeling (partition keys, tombstones), JVM GC tuning, repair orchestration, and slower C++ competitor comparisons against `ScyllaDB`.

---

## Architectural Trade-offs and Limitations

* **Masterless write availability vs. data-modeling rigor:** Eliminating single-leader bottlenecks maximizes multi-region uptime, yet forbids arbitrary joins and requires strict partition-key design upfront.
* **External DB boundary:** Sharbh never embeds Cassandra; it models it as a permissive `Apache-2.0` `Interop` alternative to `Disqualified` `ScyllaDB`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `Apache-2.0` masterless DB (`10,202` stars, tag `cassandra-5.0.9`) with no CLA/SLA traps. | Heavy JVM ops, repair/tombstone maintenance, and empty GitHub GHSA/Releases feeds. |
| Formal modeling (`formalise/`), strong multi-region durability, and active `6.0-alpha2` track. | Strict CQL modeling limits ad-hoc queries; `cqlsh` requires Python (`pylib/`). |

| Opportunities | Threats |
| :--- | :--- |
| Safe permissive replacement when teams reject `ScyllaDB SLA v1.1` source-available terms. | C++/Rust databases and managed wide-column services cut node count and JVM tuning cost. |
| Multi-region CQL apps pair cleanly with external Sharbh schema audits. | High learning curve pushes small teams toward PostgreSQL or managed NoSQL. |

* **Strategic takeaway:** Keep Apache Cassandra as the `Apache-2.0` `Interop` wide-column option over `Disqualified` [ScyllaDB](../scylladb/README.md), tracking ASF advisories directly.

---

## Competitive Positioning and TCO

| Dimension | Apache Cassandra (`5.0.9`) | ScyllaDB (`2026.4.2`) | CockroachDB (`v26.2.15`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `ScyllaDB SLA v1.1` (`Disqualified`) | `CockroachDB License` (`Disqualified`) | Clean-room `Apache-2.0` core |
| Runtime | Java (JVM) | C++ (Seastar) + Rust | Go + C/C++ | Pure Rust |
| Consistency model | Tunable quorum | Tunable quorum | Serializable SQL | Local transactional store |
| Pricing / cost | `$0` OSS | Restricted SLA | Key + telemetry | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` license cost; teams pay in JVM RAM/CPU capacity, disk amplification during compaction, and SRE repair workflows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants an `Apache-2.0` multi-region wide-column store with zero single points of failure.
* **Compliance/legal lead:** Wants to avoid source-available traps found in [ScyllaDB](../scylladb/README.md) or [CockroachDB](../cockroachdb/README.md).
* **Database operator:** Wants predictable `nodetool` workflows and SSTable durability across data centers.
* **Switching costs and lock-in:** Low license lock-in, high data-modeling lock-in (denormalized CQL tables and partition keys); JVM tuning friction drives churn toward managed Cassandra or C++ forks.

---

## STRIDE Threat Model

| Category | Risk in Apache Cassandra (`5.0.9`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated CQL or internode peers | Require client/internode TLS in audits |
| **Tampering** | Permissive write roles or snapshot drift | Enforce granular CQL RBAC and checksums |
| **Repudiation** | Disabled CQL audit logging | Require external audit log sinks |
| **Information Disclosure** | Plaintext commit logs / gossip traffic | Enable encryption and private networks |
| **Denial of Service** | Unbounded partition reads / tombstones | Audit query caps and compaction lag |
| **Elevation of Privilege** | Exposed JMX/`nodetool` port | Restrict JMX strictly to loopback/mTLS |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Tombstone accumulation timeout | High | Medium | Read timeouts across cluster | Tombstone metric alert | Tune TTLs, run compaction, fix schema |
| Missed ASF CVE (empty GHSA API) | High | Medium | Unpatched node exposure | ASF bulletin feed | Upgrade to latest `5.0.x` tag |
| Exposed JMX control port | Critical | Low | Remote cluster control | Port/config scan | Bind JMX to localhost + auth |
| Unrepaired node data resurrection | Medium | Low | Stale deleted rows reappear | Repair age alert | Run scheduled `nodetool repair` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Large-scale web, telemetry, IoT, and multi-region enterprises needing always-on writes. |
| **Positioning & Messaging** | Markets "high availability and scalability without compromising performance" (`cassandra.apache.org`, `cassandra-5.0.9`). |
| **Distribution & Acquisition Channels** | Distributed via ASF mirrors, `apache/cassandra` (`10,202` stars), `.deb`/`.rpm`, and cloud DBaaS offerings. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); ecosystem vendors monetize managed services and support (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Proven internet-scale heritage drives enterprise evaluation and ASF community contribution. |
| **Ecosystem, Partnerships & Moats** | Vendor-neutral ASF governance, `formalise/` verification, wide-column ecosystem, and CQL standard. |
| **Retention, Expansion & Risks** | Denormalized schemas create high retention; JVM ops overhead pressures migration to managed tiers. |

### Sharbh Counter-GTM Playbook

* **Permissive routing choice:** Offer Cassandra (`Apache-2.0`) as a compliant external target whenever teams exit [ScyllaDB](../scylladb/README.md) (`srx-policy`, `ADR-0008`).
* **Advisory hygiene check:** Explicitly check ASF feeds alongside GitHub Advisories inside `srx-verify`.
* **Local SQLite/DuckDB default:** Keep developer local storage lightweight and pure Rust/MIT, never requiring JVM rings.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Cassandra Effective Today

* Delivers a battle-tested, masterless `Apache-2.0` wide-column database (`10,202` stars, tag `cassandra-5.0.9`) with formal modeling (`formalise/`) and zero source-available restrictions.

### 2. How Sharbh Outperforms or Uses It

* **External CQL target:** Connects strictly out of process and audits `cassandra.yaml` TLS, RBAC, and JMX exposure inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-JVM core:** Keeps Sharbh local indexing and storage inside fast, low-RSS `Apache-2.0` Rust crates.
* **No license traps:** Provides a clean permissive peer when `ScyllaDB SLA v1.1` is blocked.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring multi-gigabyte JVM heaps and complex repair ops for routine durability.
* Leaving JMX/admin ports separate from default encrypted control channels.
* Shipping empty GitHub Releases and Advisories feeds that break automated scanners.

---

## Primary Sources

* [apache/cassandra Repository (Apache-2.0)](https://github.com/apache/cassandra)
* [Apache Cassandra Official Site](https://cassandra.apache.org/)
* [Apache Cassandra `cassandra-5.0.9` Git Tag](https://github.com/apache/cassandra/releases/tag/cassandra-5.0.9)

---

## Cross-References

* [ScyllaDB Dossier](../scylladb/README.md)
* [CockroachDB Dossier](../cockroachdb/README.md)
* [MongoDB Dossier](../mongodb/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
