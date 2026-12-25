# Apache CouchDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/couchdb](https://github.com/apache/couchdb) *(`couchdb.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Erlang** + **Elixir** multi-primary document database (`src/`, `rel/`, `bin/`, `dev/`, `config/`, `share/`, `extra/`, `test/`, `support/`, `rebar.config.script`, `mix.exs`, `version.mk`, `NOTICE`, `BUGS.md`, `INSTALL.Unix.md`, `INSTALL.Windows.md`, `mise.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache CouchDB** (`apache/couchdb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/couchdb` | SPDX `Apache-2.0` | tag `3.5.4` | stars `7,033` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Admin launchers, build scripts, and `remsh` tooling inside `bin/`, `dev/`, and `rel/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless Erlang server with browser admin UI. |
| **IDE** | Partial | Ships `.devcontainer/`, `erlang_ls.config`, `.elp.toml`, `.credo.exs`, and `.formatter.exs`. |
| **Web** | Full | Ships HTTP/JSON REST API and Fauxton web administration console. |
| **Mobile** | Partial | Offline-first replication protocol pairs with browser/mobile sync clients externally. |
| **Tablet** | Partial | Web console renders in tablet browsers. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,033` stars, `1,101` forks, and `308` open issues on `apache/couchdb`.
* **No GitHub Release objects:** Upstream publishes Git tags (`3.5.4`, `3.5.3.post1`, `3.5.3`, `3.5.2.post2`) and ASF source archives.
* **Erlang distribution cookie & `epmd`:** Cluster node ports and Erlang cookies must stay isolated on private networks.
* **JavaScript view server:** Restrict untrusted design-document JavaScript views and keep admin party disabled.

---

## Core Concepts and Technical Mechanisms

* **HTTP/JSON document store (`src/`):** Stores schema-free JSON documents with MVCC revision trees and native REST endpoints.
* **Multi-primary replication protocol:** Synchronizes changes reliably between disconnected nodes and edge devices without central locks.
* **Erlang release packaging (`rel/`, `version.mk`, `rebar.config.script`):** Assembles OTP releases, configs, and version tags (`3.5.4`).
* **Elixir test & tooling harness (`mix.exs`, `test/`, `.credo.exs`, `.formatter.exs`):** Drives integration, replication, and style checks.
* **Runtime config (`config/`, `dev/`, `bin/`):** Controls HTTP bind addresses, auth handlers, CORS, and Erlang cluster ports.
* **Shared assets & extra modules (`share/`, `extra/`, `support/`):** Bundles static console files, helper scripts, and build tooling.
* **Admin-party & auth hardening:** Modern `3.x` releases force admin account creation before startup; verify no anonymous admin paths exist.
* **Erlang `epmd` & cookie isolation:** Exposed distribution ports combined with weak cookies yield immediate remote BEAM execution.
* **JavaScript query server:** Evaluates MapReduce design documents via external JS engines; untrusted design docs expand attack surface.
* **License & install guides (`LICENSE`, `NOTICE`, `INSTALL.Unix.md`, `INSTALL.Windows.md`, `BUGS.md`):** Documents `Apache-2.0` attribution and platform build prerequisites.
* **Why Sharbh uses it as Interop:** Sharbh never embeds an Erlang/OTP server inside `srxd` (local offline sync uses pure-Rust CRDTs); it queries external CouchDB HTTP/JSON APIs read-only via `srx-policy` with `epmd`/cookie ports isolated, admin party disabled, and JS views restricted (`srx-verify`, `srx-vault`, `ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / srx-policy HTTP"] --> API["CouchDB HTTP / JSON API (TLS)"]
    API --> OTP["src/ Erlang OTP Core (MVCC)"]
    OTP --> Repl["Multi-Primary Replication"]
    OTP --> JS["JS View Server (Restricted)"]
    Priv["epmd + Cookie (Private Only)"] --> OTP
```

---

## Release Notes and Feature Evolution

* **`3.5.4` (pushed `2026-12-25`, `7,033` stars, `Apache-2.0`):** Latest tagged patch release in the `3.5.x` line.
* **Preceding tags:** `3.5.3.post1`, `3.5.3`, and `3.5.2.post2` confirm steady maintenance under ASF governance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config files:** `config/`, `rel/`, `rebar.config.script`, `mix.exs`, `mise.toml`, and `local.ini` runtime overrides.
* **Security controls:** Disable anonymous access, isolate `epmd` / Erlang distribution ports, enforce strong random cookies, and lock down design-doc JS view permissions.
* **Keybindings:** Browser navigation inside the Fauxton console only.

---

## Developer Workflow Analysis

1. **Provision securely:** Deploy `3.5.4` with strong admin password hashes, TLS proxy, and private-only Erlang distribution ports.
2. **Audit JS views:** Restrict design-document uploads to reviewed repos so untrusted JavaScript cannot run inside view servers.
3. **Store tokens safely:** Keep CouchDB auth credentials inside `srx-vault` instead of URL-embedded basic auth.
4. **Consume read-only from Sharbh:** Invoke approved JSON/REST endpoints via `srx-policy` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,033` stars, `1,101` forks, and `308` open issues on `apache/couchdb` (`Apache-2.0`).
* **Replication throughput, view indexing speed, and BEAM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect ASF security bulletins (`security@apache.org`) and NVD for current CVEs (no CVEs invented).
* **Erlang cookie & `epmd` exposure:** Weak cookies or public distribution ports allow remote code execution inside the Erlang VM.
* **Untrusted JS design docs:** MapReduce JavaScript views expand CPU-DoS and sandbox-escape risks when exposed to untrusted users.
* **User pain points:** MVCC conflict resolution complexity during heavy multi-primary writes, disk compaction overhead, and Erlang/OTP ops learning curve.

---

## Architectural Trade-offs and Limitations

* **Simple HTTP/JSON multi-primary sync vs. Erlang/JS view ops:** Offline-first replication is uniquely ergonomic under `Apache-2.0`, yet requires careful `epmd`/cookie isolation, compaction management, and JS view limits.
* **External document database:** Sharbh keeps CouchDB strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature ASF `Apache-2.0` multi-primary DB (`7,033` stars, `3.5.4`) with REST/JSON API. | Erlang/OTP operations, MVCC conflicts, and disk compaction overhead. |
| Resilient offline-first replication protocol for edge-to-cloud sync. | Exposed `epmd`/cookie or JS view servers create severe RCE/DoS risk. |

| Opportunities | Threats |
| :--- | :--- |
| Proven replication model informs local-first sync tests cleanly. | Pure-Rust CRDTs (`loro`) and modern edge DBs supersede heavy BEAM servers locally. |
| Clean `Apache-2.0` license appeals to teams avoiding `SSPL` `MongoDB`. | Weak admin/cookie hygiene invites rapid cluster compromise. |

* **Strategic takeaway:** Query Apache CouchDB strictly as an external `Apache-2.0` `Interop` REST store via `srx-policy`, isolating `epmd`/cookies privately and restricting JS views.

---

## Competitive Positioning and TCO

| Dimension | Apache CouchDB (`3.5.4`) | FoundationDB (`7.4.11`) | TiKV (`v8.5.8`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Multi-primary HTTP/JSON DB | Strict-serializable KV | Multi-Raft Rust KV | Multi-surface Rust ADE |
| Runtime | Erlang / OTP + JS views | C++ / Flow | Rust + RocksDB | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund clustered Erlang nodes, compaction IOPS/disk headroom, TLS reverse proxies, and admin/cookie rotation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend developer:** Wants straightforward HTTP/JSON document storage without `SSPL` licensing limits.
* **Offline-first engineer:** Wants reliable multi-primary replication between edge nodes and central clouds.
* **Security operator:** Wants disabled admin party, private `epmd`/cookie ports, and restricted JS design docs.
* **Switching costs and lock-in:** Low for plain JSON documents; moderate for custom MapReduce JS views and replication conflict resolvers.

---

## STRIDE Threat Model

| Category | Risk in Apache CouchDB (`3.5.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | URL-embedded basic auth or weak cookies | Use `srx-vault` + strong random Erlang cookies |
| **Tampering** | Untrusted design-document uploads | Restrict design-doc writes to reviewed admins |
| **Repudiation** | Shared admin creds across REST clients | Attribute calls inside `srx-telemetry` |
| **Information Disclosure** | Permissive `_all_docs` or `_users` reads | Enforce per-DB auth and read-only roles |
| **Denial of Service** | Unbounded JS view builds or compaction storms | Bound JS timeouts and schedule compaction |
| **Elevation of Privilege** | Exposed `epmd`/distribution port RCE | Firewall Erlang cluster ports to private subnet |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed Erlang `epmd`/cookie RCE | Critical | Low | Full node OS takeover | Port/firewall scan | Restrict distribution ports + rotate cookie |
| Untrusted JS design-doc DoS/abuse | High | Medium | View server hang or leak | Auth/role audit | Disable public design-doc writes |
| Heavy MVCC conflict accumulation | Medium | High | Stale/divergent docs | Conflict count metrics | Add deterministic conflict resolution |
| Uncompacted disk exhaustion | Medium | Medium | Write failures | Disk usage alert | Run scheduled compaction and expand volume |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Offline-first SaaS, edge-sync, and `Apache-2.0` document-store engineering teams. |
| **Positioning & Messaging** | Markets "multi-primary syncing database with an intuitive HTTP/JSON API" (`couchdb.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via ASF releases, `apache/couchdb` (`7,033` stars), Docker, and IBM Cloudant heritage. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); third-party managed hosting pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-driver HTTP/JSON API and PouchDB sync drive organic web/offline adoption. |
| **Ecosystem, Partnerships & Moats** | ASF governance, mature replication protocol, and clean `Apache-2.0` license. |
| **Retention, Expansion & Risks** | Replication topologies retain orgs; modern CRDTs and `Postgres JSONB` compete for new builds. |

### Sharbh Counter-GTM Playbook

* **Zero-BEAM local sync:** Deliver offline-first state synchronization natively in pure Rust using `loro` CRDTs (`ADR-0008`).
* **No ambient JS view engine:** Avoid embedding JavaScript interpreters for query evaluation inside `srxd`.
* **Private cluster boundaries:** Audit `epmd`/cookie exposure and disable anonymous access inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache CouchDB Effective Today

* Offers a dependable `Apache-2.0` HTTP/JSON multi-primary document database (`7,033` stars, `3.5.4`) built for offline-first replication.

### 2. How Sharbh Outperforms or Uses It

* **External REST interop:** Queries CouchDB read-only via `srx-policy` with credentials managed inside `srx-vault` (`ADR-0008`).
* **Security baseline checks:** Audits private `epmd`/cookie isolation, disabled admin party, and JS view restrictions in `srx-verify`.
* **Pure-Rust CRDT local sync:** Keeps Sharbh lightweight using native CRDT foundations instead of Erlang/OTP.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing Erlang distribution ports or weak cookies on shared networks.
* Evaluating untrusted JavaScript design documents inside database query servers.
* Requiring an Erlang/OTP runtime and disk compaction ops for local workspace sync.

---

## Primary Sources

* [apache/couchdb Repository (Apache-2.0)](https://github.com/apache/couchdb)
* [Apache CouchDB Official Site](https://couchdb.apache.org/)
* [Apache CouchDB `3.5.4` Tag](https://github.com/apache/couchdb/releases/tag/3.5.4)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [FoundationDB Dossier](../foundationdb/README.md)
* [TiKV Dossier](../tikv/README.md)
* [MongoDB Dossier](../mongodb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
