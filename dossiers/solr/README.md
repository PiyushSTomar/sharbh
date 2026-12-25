# Apache Solr

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/solr](https://github.com/apache/solr) *(`solr.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Java** enterprise search platform (`solr/`, `ui/`, `platform/`, `build-tools/`, `dev-docs/`, `dev-tools/`, `changelog/`, `gradle/`, `build.gradle`, `settings.gradle`, `gradle.lockfile`, `settings-gradle.lockfile`, `AGENTS.md`, `SECURITY.md`, `THREAT_MODEL.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Solr** (`apache/solr`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/solr` | SPDX `Apache-2.0` | release `releases/solr/10.1.0` | stars `1,719` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `bin/solr` CLI inside `solr/` plus Gradle tasks (`gradlew`) for builds and tests. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Distributed search server cluster with web UI. |
| **IDE** | Partial | Ships `AGENTS.md`, `.editorconfig`, and Gradle lockfiles for JVM development. |
| **Web** | Full | Admin and query dashboard UI lives inside `ui/` and `solr/` (with `kotlin-js-store/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | Admin UI targets desktop browsers. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,719` stars, `882` forks, and `293` open issues on `apache/solr` (post-split from `apache/lucene-solr`).
* **Explicit threat model:** Root ships `THREAT_MODEL.md` documenting trust assumptions — untrusted users must never reach Admin or ConfigSet APIs.
* **Lockfiles & tooling:** Ships `gradle.lockfile`, `settings-gradle.lockfile`, `.apache-magpie.lock`, and `.apache-magpie-overrides`.
* **No GitHub Release objects:** Upstream publishes Git tags (`releases/solr/10.1.0`, `releases/solr/10.0.0`, `releases/solr/9.11.0`) and ASF archives.

---

## Core Concepts and Technical Mechanisms

* **Core search & SolrCloud engine (`solr/`):** Builds on Apache Lucene to deliver sharded full-text, faceted, spatial, and vector search.
* **Modern admin UI (`ui/`, `kotlin-js-store/`):** Provides browser-based core inspection, query debugging, and cluster topology views.
* **Dependency platform (`platform/`, `gradle.lockfile`, `settings-gradle.lockfile`):** Pins JVM runtime dependencies deterministically across modules.
* **Security & threat model (`THREAT_MODEL.md`, `SECURITY.md`):** Clearly separates trusted admin operators from untrusted query clients.
* **ConfigSet & Admin API risk:** Untrusted access to ConfigSet upload or Admin APIs allows arbitrary schema/plugin loading and cluster compromise.
* **ZooKeeper coordination:** SolrCloud stores cluster state and configs inside Apache ZooKeeper, requiring strict znode ACLs.
* **Build & developer docs (`build-tools/`, `dev-tools/`, `dev-docs/`):** Automates release verification, linting, and contributor guidance (`CONTRIBUTING.md`).
* **Changelog records (`changelog/`, `CHANGELOG.md`):** Tracks breaking `9.x -> 10.x` API shifts and bug fixes per release tag.
* **Agent guidance (`AGENTS.md`, `.asf.yaml`, `.editorconfig`):** Defines repository conventions for automated and human contributors.
* **Gradle wrapper (`build.gradle`, `settings.gradle`, `gradle/`):** Builds server tarballs, modules, and client artifacts reproducibly.
* **Why Sharbh uses it as Interop:** Sharbh keeps local code search pure Rust (`srx-index`); it queries external Solr clusters read-only via `srx-mcp` or `srx-exec` while isolating Admin/ConfigSet APIs from agent tokens and verifying ZooKeeper ACL hygiene (`srx-policy`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / srx-mcp"] --> Query["Solr Query API (Read-Only)"]
    Query --> Core["solr/ Shards (Lucene)"]
    Admin["Admin / ConfigSet API (Blocked)"] -.-> Core
    UI["ui/ Admin Console"] --> Admin
    ZK["ZooKeeper Ensemble (ACLs)"] --> Core
```

---

## Release Notes and Feature Evolution

* **`releases/solr/10.1.0` (pushed `2026-12-24`, `1,719` stars, `Apache-2.0`):** Latest tagged release in the new Solr `10.x` major series.
* **Preceding tags:** `releases/solr/10.0.0` and `releases/solr/9.11.0` track both the `10.x` transition and `9.x` maintenance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build & lock config:** `build.gradle`, `settings.gradle`, `gradle.lockfile`, and `settings-gradle.lockfile`.
* **Trust scope:** Per `THREAT_MODEL.md`, restrict Admin, ConfigSet, and ZooKeeper endpoints exclusively to trusted operators.
* **Hardening flags:** Disable untrusted ConfigSet uploads, enforce Basic/JWT/mTLS authentication, and lock ZooKeeper ACLs.
* **Keybindings:** Browser navigation shortcuts inside `ui/` only.

---

## Developer Workflow Analysis

1. **Provision cluster:** Deploy `releases/solr/10.1.0` with locked ZooKeeper ACLs and TLS enabled.
2. **Isolate admin APIs:** Separate read-only query proxies from Admin and ConfigSet endpoints per `THREAT_MODEL.md`.
3. **Audit locks & versions:** Verify `gradle.lockfile` pins and `10.x` compatibility during upgrades.
4. **Query from Sharbh:** Invoke read-only search handlers via `srx-mcp` / `srx-exec` with credentials stored in `srx-vault` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,719` stars, `882` forks, and `293` open issues on `apache/solr` (`Apache-2.0`).
* **Query latency, indexing throughput, and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `apache/solr` GitHub repository endpoint as of `2026-12-26`; ASF tracks CVEs through `security@apache.org` and NVD.
* **ConfigSet & Admin API blast radius:** Per `THREAT_MODEL.md`, giving untrusted users Admin or ConfigSet access permits code execution and cluster takeover.
* **ZooKeeper ACL exposure:** Unauthenticated SolrCloud ZooKeeper nodes let attackers alter cluster configs directly.
* **User pain points:** Separate ZooKeeper dependency for SolrCloud, JVM heap tuning for large indexes, and lower GitHub star velocity vs. `OpenSearch` and `Elasticsearch`.

---

## Architectural Trade-offs and Limitations

* **Battle-tested Lucene `Apache-2.0` search vs. ops weight:** Deep enterprise faceting and `THREAT_MODEL.md` clarity coexist with JVM + ZooKeeper operational overhead.
* **External search backend:** Sharbh keeps Solr strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive ASF `Apache-2.0` search engine (`releases/solr/10.1.0`) with explicit `THREAT_MODEL.md`. | Heavy JVM + ZooKeeper ops footprint for SolrCloud deployments. |
| Deterministic `gradle.lockfile` builds and decades of Lucene search maturity. | Smaller GitHub momentum (`1,719` stars) vs. `OpenSearch` / `Elasticsearch`. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` alternative to `GPL-3.0` `Typesense` and `AGPL`/`SSPL` search tools. | `OpenSearch`, `Vespa`, and `Meilisearch` win many greenfield AI search stacks. |
| Active `10.x` major line modernizes UI (`ui/`) and platform dependencies. | Misconfigured ConfigSet or Admin APIs trigger severe security incidents. |

* **Strategic takeaway:** Keep Apache Solr as an `Apache-2.0` `Interop` enterprise search target queried read-only via `srx-mcp`, enforcing `THREAT_MODEL.md` admin isolation and ZooKeeper ACLs.

---

## Competitive Positioning and TCO

| Dimension | Apache Solr (`10.1.0`) | Typesense (`v30.2`) | Vespa (`v8.804.15`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `GPL-3.0` (`Disqualified`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Enterprise Lucene search | Typo-tolerant in-memory search | Hybrid vector + ranking | Multi-surface Rust ADE |
| Runtime | Java (JVM) + ZK | C++ | C++ + Java | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund JVM search nodes, ZooKeeper ensembles, SSD index storage, and `9.x -> 10.x` upgrade engineering.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Search engineer:** Wants mature Lucene faceting, highlighting, and sharded indexing under `Apache-2.0`.
* **Backend developer:** Wants reliable HTTP query endpoints without `GPL-3.0` or source-available license friction.
* **Security operator:** Wants strict Admin/ConfigSet isolation per `THREAT_MODEL.md` and locked ZooKeeper ACLs.
* **Switching costs and lock-in:** Moderate to high for tuned `schema.xml`, custom Lucene analyzers, and ConfigSets; standard JSON/HTTP queries ease migration.

---

## STRIDE Threat Model

| Category | Risk in Apache Solr (`10.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated HTTP query or admin endpoints | Enforce auth + TLS; broker creds in `srx-vault` |
| **Tampering** | Untrusted ConfigSet upload modifies plugins | Block ConfigSet/Admin APIs from agent tokens |
| **Repudiation** | Unlogged admin or schema mutations | Audit operator actions in `srx-telemetry` |
| **Information Disclosure** | Overbroad collection reads or exposed ZK | Apply collection RBAC and ZooKeeper ACLs |
| **Denial of Service** | Expensive wildcards/facets exhaust JVM heap | Enforce query timeouts and row limits in `srx-policy` |
| **Elevation of Privilege** | Untrusted access to Admin API (`THREAT_MODEL.md`) | Enforce strict proxy separation for read-only calls |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed Admin/ConfigSet API | Critical | Medium | Arbitrary plugin RCE / cluster wipe | Proxy & auth audit | Block admin endpoints; rotate creds |
| Open ZooKeeper ACLs | High | Medium | Config tampering across shards | ZK ACL scan | Lock ZooKeeper ACLs + enable SASL/mTLS |
| Expensive query OOM spike | Medium | Medium | Node GC stall or crash | Query latency/heap alerts | Apply query timeouts and circuit breakers |
| `9.x -> 10.x` breaking analyzer change | Medium | Medium | Degraded search relevance | Staging regression suite | Pin versions and re-index before cutover |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises running legacy e-commerce, document, and intranet Lucene search clusters. |
| **Positioning & Messaging** | Markets reliable, scalable, fault-tolerant `Apache-2.0` enterprise search (`solr.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via ASF releases, `apache/solr` (`1,719` stars), Docker images, and Kubernetes operator. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); third-party managed support pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Decades of Lucene adoption drive long-lived enterprise estates and upgrades to `10.x`. |
| **Ecosystem, Partnerships & Moats** | Apache Lucene synergy, `Apache-2.0` trust, and deep faceting/enterprise feature set. |
| **Retention, Expansion & Risks** | Tuned schemas retain orgs; `OpenSearch` and `Vespa` win most net-new deployments. |

### Sharbh Counter-GTM Playbook

* **Read-only search separation:** Enforce `THREAT_MODEL.md` boundaries automatically in `srx-policy` so agents never hold Admin/ConfigSet access (`ADR-0008`).
* **Pure-Rust local index:** Keep `srx-index` fast and zero-JVM for local developer code search.
* **Vaulted credentials:** Broker search tokens via `srx-vault` rather than embedding URLs with basic auth.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Solr Effective Today

* Provides mature `Apache-2.0` enterprise Lucene search (`releases/solr/10.1.0`, `1,719` stars) with explicit `THREAT_MODEL.md` trust assumptions and deterministic Gradle lockfiles.

### 2. How Sharbh Outperforms or Uses It

* **Gated search interop:** Invokes read-only Solr query APIs via `srx-mcp` / `srx-exec` while blocking Admin and ConfigSet endpoints (`srx-policy`, `ADR-0008`).
* **Hardening verification:** Audits ZooKeeper ACLs and auth settings inside `srx-verify`.
* **Light local search:** Runs `srx-index` locally in pure Rust without JVM or ZooKeeper overhead.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring external JVM search clusters and ZooKeeper ensembles for local indexing.
* Letting ConfigSet uploads or Admin APIs share credentials with read-only query clients.
* Relying on operator manual discipline alone to enforce `THREAT_MODEL.md` boundaries.

---

## Primary Sources

* [apache/solr Repository (Apache-2.0)](https://github.com/apache/solr)
* [Apache Solr Official Site](https://solr.apache.org/)
* [Apache Solr `THREAT_MODEL.md`](https://github.com/apache/solr/blob/main/THREAT_MODEL.md)
* [Apache Solr `releases/solr/10.1.0` Tag](https://github.com/apache/solr/releases/tag/releases/solr/10.1.0)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [Apache ZooKeeper Dossier](../zookeeper/README.md)
* [Vespa Dossier](../vespa/README.md)
* [Typesense Dossier](../typesense/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
