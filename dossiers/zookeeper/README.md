# Apache ZooKeeper

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/zookeeper](https://github.com/apache/zookeeper) *(`zookeeper.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Java** distributed coordination service (`zookeeper-server/`, `zookeeper-client/`, `zookeeper-jute/`, `zookeeper-recipes/`, `zookeeper-metrics-providers/`, `zookeeper-compatibility-tests/`, `zookeeper-specifications/`, `zookeeper-contrib/`, `zookeeper-assembly/`, `zookeeper-it/`, `bin/`, `conf/`, `tools/`, `pom.xml`, `owaspSuppressions.xml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache ZooKeeper** (`apache/zookeeper`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/zookeeper` | SPDX `Apache-2.0` | release `zookeeper-` | stars `12,856` | pushed `2026-12-21` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `zkServer.sh`, `zkCli.sh`, and maintenance scripts inside `bin/` and `tools/`. |
| **TUI** | None | Line-oriented interactive CLI only (`zkCli.sh`). |
| **Desktop GUI** | None | Headless coordination ensemble. |
| **IDE** | None | No native IDE integration. |
| **Web** | Partial | Built-in HTTP AdminServer (`8080`) serves JSON status commands unless disabled or restricted. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `12,856` stars, `7,331` forks, and `282` open issues on `apache/zookeeper`.
* **Four-letter word guard:** Restrict `4lw.commands.whitelist` so diagnostic TCP commands cannot leak configuration or trigger resets.
* **AdminServer default:** Lock down or disable the Jetty HTTP AdminServer (`8080`) on exposed networks.
* **No GitHub Release objects:** Upstream publishes Git tags (`release-3.10.0`, `release-3.9.7`) and ASF tarballs.

---

## Core Concepts and Technical Mechanisms

* **Quorum & Zab server (`zookeeper-server/`):** Coordinates leader election, atomic broadcast, snapshotting, and transaction logs across odd-sized ensembles.
* **Client libraries (`zookeeper-client/`):** Ships Java and C client bindings with session watches and ephemeral znodes.
* **Jute serialization (`zookeeper-jute/`):** Defines wire protocol record schemas compiled across server and client implementations.
* **Coordination recipes (`zookeeper-recipes/`):** Documents reference locks, queues, and leader-election patterns over znode primitives.
* **Formal specifications (`zookeeper-specifications/`):** Captures protocol models and TLA+/design artifacts supporting correctness checks.
* **Metrics providers (`zookeeper-metrics-providers/`):** Exports Prometheus and ensemble telemetry metrics.
* **Compatibility & IT suites (`zookeeper-compatibility-tests/`, `zookeeper-it/`):** Verifies rolling upgrade safety and distributed failure recovery.
* **Contributed utilities (`zookeeper-contrib/`, `zookeeper-assembly/`):** Packages optional adapters and binary distribution tarballs.
* **Static analysis & CVE checks (`owaspSuppressions.xml`, `checkstyle-strict.xml`, `excludeFindBugsFilter.xml`):** Tracks Maven dependency suppressions and code rules.
* **Packaging config (`bin/`, `conf/`, `pom.xml`, `Jenkinsfile-owasp`):** Provides launcher scripts, `zoo.cfg` defaults, and CI security jobs.
* **Why Sharbh uses it as Interop:** Sharbh never embeds a JVM ZooKeeper ensemble in `srxd`; it audits external ensembles referenced by `Pinot`, `Solr`, or legacy `Kafka` for quorum mTLS, SASL auth, strict znode ACLs, and restricted 4-letter commands (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Target["Pinot / Solr / Legacy Kafka"] --> ZK["ZooKeeper Ensemble (zookeeper-server)"]
    ZK --> Jute["zookeeper-jute Wire Protocol"]
    ZK --> Admin["AdminServer 8080 / 4lw (Locked)"]
    Verify["Sharbh / srx-verify"] --> Admin
    Auth["mTLS + SASL + Znode ACLs"] --> ZK
```

---

## Release Notes and Feature Evolution

* **`release-3.10.0` (pushed `2026-12-21`, `12,856` stars, `Apache-2.0`):** Latest tagged minor line of the distributed coordination ensemble.
* **Preceding tag:** `release-3.9.7` maintains the parallel `3.9.x` maintenance branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config directory:** `conf/` (`zoo_sample.cfg`, logging config) plus JVM environment flags.
* **Security settings:** Enable quorum mTLS, SASL authentication, strict znode ACLs, and minimal `4lw.commands.whitelist`; disable or bind AdminServer to loopback.
* **Build configs:** `pom.xml`, `owaspSuppressions.xml`, `checkstyle-strict.xml`, and `README_packaging.md`.
* **Keybindings:** None; headless CLI and server ensemble.

---

## Developer Workflow Analysis

1. **Provision ensemble:** Deploy 3 or 5 nodes from `zookeeper-assembly/` with separated disk paths for `dataLogDir` and `dataDir`.
2. **Enforce auth:** Turn on mTLS quorum auth, SASL client auth, and non-world-readable znode ACLs.
3. **Restrict diagnostics:** Limit `4lw.commands.whitelist` and bind AdminServer (`8080`) privately.
4. **Audit from Sharbh:** Verify configuration hygiene externally in `srx-verify` without embedding JVM daemons (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,856` stars, `7,331` forks, and `282` open issues on `apache/zookeeper` (`Apache-2.0`).
* **Watch throughput, leader-election latency, and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `apache/zookeeper` GitHub repository endpoint as of `2026-12-26`; ASF tracks CVEs through `security@apache.org` and NVD.
* **Open 4-letter word & AdminServer risk:** Default or overly broad `4lw.commands.whitelist` and public port `8080` leak cluster state or accept administrative commands.
* **Unauthenticated znode risk:** World-readable/writable znodes allow downstream `Pinot`/`Solr` configuration hijacking.
* **User pain points:** Heavy JVM heap/GC sensitivity during leader elections, operational migration away from ZooKeeper in modern systems (e.g., Kafka KRaft), and complex SASL/mTLS configuration.

---

## Architectural Trade-offs and Limitations

* **Battle-tested Zab consensus vs. legacy JVM ops weight:** Decades of production stability power `Solr` and `Pinot`, yet modern systems increasingly replace ZooKeeper with Raft-based embedded quorums.
* **External dependency only:** Sharbh treats ZooKeeper strictly as an external `Interop` coordination service.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature ASF `Apache-2.0` consensus core (`12,856` stars, `release-3.10.0`). | Heavy JVM ops and fragile GC tuning during network partitions. |
| Formal `zookeeper-specifications/` and wide compatibility test suites. | Unauth starter defaults require explicit SASL/mTLS/ACL hardening. |

| Opportunities | Threats |
| :--- | :--- |
| Remains required by many existing `Pinot`, `Solr`, and `HBase` estates. | Kafka KRaft and Raft-based stores (`etcd`, `openraft`) replace greenfield use. |
| Strong ASF governance avoids source-available licensing drift. | Exposed AdminServer (`8080`) or world ACLs create severe takeover risks. |

* **Strategic takeaway:** Keep Apache ZooKeeper strictly as a legacy/external `Interop` coordination target audited for mTLS, SASL, ACLs, and restricted 4-letter commands inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Apache ZooKeeper (`3.10.0`) | Apache Pinot (`1.6.1`) | Apache Solr (`10.1.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Distributed coordination | Real-time OLAP & vector | Enterprise search platform | Multi-surface Rust ADE |
| Runtime | Java (JVM) | Java (JVM) | Java (JVM) | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund dedicated 3-5 node JVM ensembles, fast SSD transaction disks, and SASL/mTLS certificate rotation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants deterministic quorum state and leader election for `Pinot`, `Solr`, or legacy `Kafka`.
* **Platform developer:** Wants ephemeral locks and watches via `zookeeper-client/` and `zookeeper-recipes/`.
* **Security operator:** Wants locked AdminServer (`8080`), minimal 4-letter commands, and strict znode ACLs.
* **Switching costs and lock-in:** High when upstream systems hard-depend on ZooKeeper znode layouts; migrations require upstream KRaft/Raft adoption.

---

## STRIDE Threat Model

| Category | Risk in Apache ZooKeeper (`3.10.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated client or quorum connections | Enforce mTLS + SASL authentication |
| **Tampering** | World-writable znodes modify `Solr`/`Pinot` config | Apply strict per-service znode ACLs |
| **Repudiation** | Unattributed manual `zkCli.sh` edits | Audit admin actions in `srx-telemetry` |
| **Information Disclosure** | Exposed 4-letter words or AdminServer `8080` | Restrict `4lw.commands.whitelist`; bind privately |
| **Denial of Service** | Massive znode watchers or GC pauses drop quorum | Separate `dataLogDir` SSDs; cap watch counts |
| **Elevation of Privilege** | Anonymous digest/super credentials left active | Rotate/disable super digests; use `srx-vault` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Open AdminServer/4lw exposure | High | Medium | Cluster state leak or DoS | Port/config audit | Disable or restrict to loopback |
| World-writable znode ACLs | Critical | Medium | Dependent cluster takeover | ACL compliance scan | Apply SASL/mTLS + lock ACLs |
| Transaction log fsync stall | High | Medium | Quorum loss & leader flap | Disk latency alert | Isolate `dataLogDir` on dedicated SSD |
| Snapshot/GC pause cascade | Medium | Medium | Session expirations | JVM GC metrics | Tune heap and tick timeouts |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises operating legacy distributed JVM stacks (`SolrCloud`, `Pinot`, `HBase`, `Kafka`). |
| **Positioning & Messaging** | Markets foundational reliable distributed coordination (`zookeeper.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via ASF mirrors, `apache/zookeeper` (`12,856` stars), Maven, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial support sold via third-party vendors (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Installed automatically as a dependency of major ASF data platforms. |
| **Ecosystem, Partnerships & Moats** | Deep ASF provenance, `zookeeper-specifications/`, and large legacy install base. |
| **Retention, Expansion & Risks** | Embedded dependencies retain estates; Raft-based replacements erode greenfield adoption. |

### Sharbh Counter-GTM Playbook

* **Zero external JVM coordinator:** Sharbh uses local state and pure-Rust consensus/CRDT layers (`srxd`, `ADR-0008`).
* **Hardening baseline checks:** `srx-verify` checks dependent `ZooKeeper` ensembles for mTLS, SASL, and restricted 4lw exposure.
* **Least-privilege secrets:** Store digest/SASL credentials inside `srx-vault` instead of plain config files.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache ZooKeeper Effective Today

* Supplies mature, `Apache-2.0` Zab distributed coordination (`12,856` stars, `release-3.10.0`) backing critical ASF estates.

### 2. How Sharbh Outperforms or Uses It

* **External audit target:** Verifies mTLS, SASL, znode ACLs, and restricted `4lw.commands.whitelist` / AdminServer configs inside `srx-verify` (`srx-policy`, `ADR-0008`).
* **No embedded JVM ensemble:** Keeps Sharbh's local footprint small and pure Rust.
* **Vaulted admin auth:** Stores operator SASL credentials strictly in `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated HTTP AdminServer (`8080`) or permissive 4-letter diagnostic commands.
* Shipping JVM quorum coordination inside local developer tooling.
* World-accessible configuration znodes without fail-closed ACLs.

---

## Primary Sources

* [apache/zookeeper Repository (Apache-2.0)](https://github.com/apache/zookeeper)
* [Apache ZooKeeper Official Site](https://zookeeper.apache.org)
* [Apache ZooKeeper `release-3.10.0` Tag](https://github.com/apache/zookeeper/releases/tag/release-3.10.0)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [Apache Pinot Dossier](../pinot/README.md)
* [Apache Solr Dossier](../solr/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
