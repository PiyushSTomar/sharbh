# Apache Kafka

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/kafka](https://github.com/apache/kafka) *(`kafka.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** / **Scala `2.13.18`** distributed event-streaming platform (default branch `trunk` at `4.5.0-SNAPSHOT`; `.github/`, `api-checker/`, `bin/`, `checkstyle/`, `clients/`, `committer-tools/`, `config/`, `connect/`, `coordinator-common/`, `core/`, `docker/`, `docs/`, `examples/`, `generator/`, `gradle/`, `group-coordinator/`, `jmh-benchmarks/`, `licenses/`, `metadata/`, `mirror-coordinator/`, `raft/`, `release/`, `server-common/`, `server/`, `share-coordinator/`, `shell/`, `storage/`, `streams/`, `test-common/`, `tests/`, `tools/`, `transaction-coordinator/`, `trogdor/`, `vagrant/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Kafka** (`apache/kafka`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/kafka` | SPDX `Apache-2.0` | release `show` | stars `34,538` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Admin, console producer/consumer, storage, metadata shell, and Trogdor fault-injection CLIs (`bin/`, `tools/`, `shell/`, `trogdor/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless distributed event-streaming broker and runtime. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web admin UI in upstream core repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Tag-only GitHub releases:** `apache/kafka` GitHub Releases API returns `[]`; release versions track Git tags (`4.4.0` latest stable tag, `4.4.1-rc1` candidate, `trunk` on `4.5.0-SNAPSHOT`).
* **GitHub Advisories API:** Returns `[]` on `apache/kafka`; Apache distributes security advisories via ASF mailing lists and project docs instead of GitHub GHSAs.
* **Scala `2.13.18` build line:** `trunk` targets Scala `2.13.18` with dedicated `api-checker/`, `checkstyle/`, and `jmh-benchmarks/` modules.
* **New coordinator split:** Separates `coordinator-common/`, `group-coordinator/`, `mirror-coordinator/`, `share-coordinator/`, and `transaction-coordinator/` out of monolithic `core/`.

---

## Core Concepts and Technical Mechanisms

* **KRaft consensus engine (`raft/`, `metadata/`):** Replaces external ZooKeeper ensembles with an embedded Raft quorum storing cluster metadata directly in Kafka topics.
* **Modular broker & coordinator layout (`server/`, `server-common/`, `group-coordinator/`, `share-coordinator/`, `transaction-coordinator/`):** Isolates share groups, transaction state, and consumer-group coordination outside legacy Scala `core/`.
* **Cross-cluster replication (`mirror-coordinator/`):** Coordinates MirrorMaker replication offsets and failover policy across remote clusters.
* **Stream processing & connectors (`streams/`, `connect/`):** Embeds stateful exactly-once stream topologies and source/sink connector frameworks inside JVM workers.
* **Tiered & local log storage (`storage/`):** Abstracts append-only segmented commit logs and remote object-store tiering behind broker storage interfaces.
* **Interactive metadata shell (`shell/`):** Inspects KRaft quorum metadata snapshots offline and live without mutating broker logs.
* **Fault-injection harness (`trogdor/`):** Executes reproducible distributed fault, degradation, and latency tests across cluster nodes.
* **Protocol & API governance (`api-checker/`, `generator/`):** Generates wire protocol codecs and checks cross-version client/server compatibility automatically.
* **Performance suite (`jmh-benchmarks/`):** Tracks microbenchmark regressions across serialization, batching, and coordinator hot paths.
* **JVM footprint vs. Rust ADE boundary:** Kafka brokers require tuned JVM heaps, GC pauses, and durable disk arrays, far outside Sharbh's lightweight `Apache-2.0` local daemon.
* **Why Sharbh uses it as Interop:** Sharbh connects only as an external Kafka protocol client or read-only audit target via `srx-verify`, keeping JVM brokers outside `srxd` (`srx-policy`, `srx-telemetry`, `ADR-0008`).

```mermaid
flowchart LR
    Prod["Producers / OTel / Agents"] --> Broker["Kafka 4.4.0 Broker (Apache-2.0)"]
    Broker --> KRaft["raft and metadata Quorum"]
    Broker --> Coord["group / share / transaction Coordinators"]
    Broker --> Store["storage Log Segments"]
    Broker --> Srx["Sharbh srx-verify External Client"]
```

---

## Release Notes and Feature Evolution

* **`4.4.0` (latest stable Git tag; `trunk` at `4.5.0-SNAPSHOT`, pushed `2026-12-25`, `34,538` stars, `Apache-2.0`):** Java / Scala `2.13.18` codebase with separated `share-coordinator/`, `mirror-coordinator/`, `group-coordinator/`, and `transaction-coordinator/` modules.
* **Release candidate:** `4.4.1-rc1` tag present; GitHub Releases API returns `[]`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `clients/`, `config/`, `connect/`, `coordinator-common/`, `core/`, `docker/`, `gradle/`, `group-coordinator/`, `metadata/`, `mirror-coordinator/`, `raft/`, `server/`, `share-coordinator/`, `shell/`, `storage/`, `streams/`, `tools/`, `transaction-coordinator/`, `trogdor/`.
* **Configuration surface:** Java `.properties` files (`config/server.properties`, `config/kraft/`), TLS/mTLS listener configs, SASL auth, ACL authorizers, and topic retention settings.
* **Keybindings:** Headless CLI/broker; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Pin stable release tags (`4.4.0` / `4.4.1+`):** Track ASF security bulletins directly because GitHub Releases and Advisories APIs return `[]`.
2. **Enforce TLS and SASL ACLs on listeners:** Never expose plaintext broker ports to untrusted networks or developer laptops.
3. **Separate KRaft controller and broker roles:** Isolate quorum metadata health from high-throughput client I/O.
4. **Consume externally from Sharbh:** Emit neutral events over external broker endpoints without embedding JVM runtimes (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `34,538` stars on `apache/kafka` (`Apache-2.0`), stable Git tag `4.4.0`.
* **Throughput, p99 produce latency, and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/kafka` (ASF publishes Kafka CVEs on `kafka.apache.org/cve-list`, not GitHub GHSAs).
* **Audit gap risk:** Automated tools checking only GitHub Advisories miss ASF-tracked Kafka CVEs unless wired to ASF feeds.
* **User pain points:** JVM GC and memory tuning complexity, protocol/ACL misconfiguration pitfalls, and external web-UI fragmentation (requiring separate consoles).

---

## Architectural Trade-offs and Limitations

* **Modular JVM throughput engine vs. operational weight:** Separating `raft/`, `storage/`, and coordinator crates delivers massive horizontal durability, yet demands heavy JVM heap sizing, disk planning, and dedicated cluster operations.
* **External broker boundary:** Sharbh never embeds Kafka brokers inside local workspaces; it interoperates strictly as an external `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dominant `Apache-2.0` streaming standard (`34,538` stars, tag `4.4.0`) with KRaft replacing ZooKeeper. | Heavy JVM memory/ops footprint; no built-in web admin UI or GitHub GHSA feed. |
| Rich ecosystem (`connect/`, `streams/`, `share-coordinator/`, `trogdor/`) and strict `api-checker/`. | Complex multi-coordinator tuning and ASF-only advisory discovery overhead. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` event backbone alongside [Apache Pulsar](../pulsar/README.md) and [RabbitMQ](../rabbitmq/README.md). | Lighter native/C++ or single-binary brokers compete on lower ops TCO. |
| Standard wire protocol lets pure-Rust clients interoperate with zero JVM linkage. | Multi-tenant SaaS streaming services erode self-hosted broker demand. |

* **Strategic takeaway:** Keep Kafka strictly as an external `Apache-2.0` `Interop` event broker, tracking ASF CVE lists alongside Git tags instead of relying on empty GitHub API endpoints.

---

## Competitive Positioning and TCO

| Dimension | Apache Kafka (`4.4.0`) | Apache Pulsar (`v5.0.2`) | RabbitMQ (`v4.4.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MPL-2.0` (external) | Clean-room `Apache-2.0` core |
| Runtime | Java / Scala `2.13.18` | Java + BookKeeper | Erlang/OTP `27.0+` | Pure Rust |
| Consensus / state | KRaft (`raft/`) | BookKeeper + ZK/meta | Raft quorum queues | Local event log / SQLite |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` license cost; teams pay heavily for JVM compute, persistent storage, cross-AZ replication egress, and SRE operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data platform engineer:** Wants a durable, replayable `Apache-2.0` commit log feeding analytics and microservices.
* **Distributed systems operator:** Wants ZooKeeper-free KRaft quorum operations (`raft/`, `shell/`) and `trogdor/` fault testing.
* **Security engineer:** Wants SASL/mTLS listener enforcement and timely ASF CVE tracking outside GitHub Advisories.
* **Switching costs and lock-in:** Low for basic pub-sub via standard clients, high for `streams/` topologies, `connect/` pipelines, and compacted topic schemas; operational TCO causes some teams to consider [Apache Pulsar](../pulsar/README.md) or managed streaming.

---

## STRIDE Threat Model

| Category | Risk in Apache Kafka (`4.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Plaintext or unauth client connections | Require mTLS/SASL in external audits |
| **Tampering** | Unauthorized topic writes or ACL drift | Enforce least-privilege topic ACLs |
| **Repudiation** | Missing audit trail for admin RPCs | Record broker audit events externally |
| **Information Disclosure** | Overbroad consumer group read ACLs | Restrict `group-coordinator` read scopes |
| **Denial of Service** | Unbounded partition/batch floods | Cap quotas and producer payload sizes |
| **Elevation of Privilege** | Unsafe Connect plugin / JMX exposure | Keep brokers and Connect workers isolated |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missed ASF CVE (empty GHSA API) | High | Medium | Unpatched broker exposure | ASF CVE feed check | Subscribe to ASF list and pin `4.4.x` |
| KRaft quorum loss | Critical | Low | Cluster metadata freeze | Quorum leader alert | Restore controller quorum from healthy peers |
| Unbounded topic retention disk fill | High | Medium | Broker stall across topics | Disk usage alert | Enforce retention bytes/time and tiering |
| Connect plugin supply-chain risk | High | Low | Worker compromise | Plugin checksum audit | Isolate workers; pin signed jars |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises, fintechs, and data platforms needing high-throughput durable event streaming. |
| **Positioning & Messaging** | Markets an "open-source distributed event streaming platform" (`kafka.apache.org`, tag `4.4.0`). |
| **Distribution & Acquisition Channels** | Distributed via ASF mirrors, `apache/kafka` (`34,538` stars), Docker images, and cloud managed tiers. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); ecosystem vendors monetize SaaS and enterprise support (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Ubiquitous developer adoption drives cloud-hosted Kafka spending and ecosystem lock-in. |
| **Ecosystem, Partnerships & Moats** | Massive client library reach, `connect/` ecosystem, `streams/` API, and vendor neutrality via ASF. |
| **Retention, Expansion & Risks** | Replayable logs and stream topologies create high stickiness; ops cost drives managed-service churn. |

### Sharbh Counter-GTM Playbook

* **Zero embedded JVM broker:** Never ship JVM streaming servers inside `srxd`; target external Kafka clusters strictly through `Interop` traits (`srx-policy`, `ADR-0008`).
* **Advisory feed completeness:** Remind `srx-verify` checks to inspect ASF CVE pages whenever GitHub Advisories API returns `[]`.
* **Local-first event bus:** Keep Sharbh internal messaging pure Rust with sub-millisecond local IPC.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Kafka Effective Today

* Sets the `Apache-2.0` event-streaming benchmark (`34,538` stars, tag `4.4.0`) with KRaft quorum consensus, modular coordinators, `streams/`, and `connect/`.

### 2. How Sharbh Outperforms or Uses It

* **External protocol interop:** Connects to external Kafka brokers only when pipelines require it, auditing TLS/ACL hygiene in `srx-verify` (`srx-policy`, `srx-telemetry`, `ADR-0008`).
* **Zero-JVM ADE core:** Runs Sharbh local event routing inside memory-safe `Apache-2.0` Rust crates without GC tuning.
* **Accurate advisory tracking:** Documents the empty GitHub GHSA API explicitly so security checks query ASF sources directly.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring heavy JVM heap management and external tooling for basic observability.
* Relying exclusively on off-GitHub advisory lists without machine-readable release attestations.
* Exposing sprawling multi-coordinator config surfaces that fail open on plaintext defaults.

---

## Primary Sources

* [apache/kafka Repository (Apache-2.0)](https://github.com/apache/kafka)
* [Apache Kafka Official Site](https://kafka.apache.org/)
* [Apache Kafka Security / CVE List](https://kafka.apache.org/cve-list)
* [Apache Kafka `4.4.0` Git Tag](https://github.com/apache/kafka/releases/tag/4.4.0)

---

## Cross-References

* [Apache Pulsar Dossier](../pulsar/README.md)
* [RabbitMQ Dossier](../rabbitmq/README.md)
* [Redpanda Dossier](../redpanda/README.md)
* [Apache Airflow Dossier](../airflow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
