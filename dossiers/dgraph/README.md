# Dgraph

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dgraph-io/dgraph](https://github.com/dgraph-io/dgraph) *(`dgraph.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Go** (`go 1.27.4`, module `github.com/dgraph-io/dgraph/v25` in `go.mod`) distributed GraphQL and DQL graph database (`.github/`, `.trunk/`, `.vscode/`, `acl/`, `algo/`, `audit/`, `backup/`, `buildvars/`, `check_upgrade/`, `chunker/`, `codec/`, `compose/`, `conn/`, `contrib/`, `dgraph/`, `dgraphapi/`, `dgraphtest/`, `dql/`, `edgraph/`, `enc/`, `filestore/`, `graphql/`, `hooks/`, `lex/`, `ocagent/`, `paper/`, `posting/`, `protos/`, `query/`, `raftwal/`, `schema/`, `systest/`, `t/`, `task/`, `testutil/`, `tlstest/`, `tok/`, `types/`, `upgrade/`, `worker/`, `x/`, `xidmap/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dgraph** (`dgraph-io/dgraph`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dgraph-io/dgraph` | SPDX `Apache-2.0` | release `v25.5.2` | stars `21,870` | pushed `2026-12-19` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dgraph` unified binary (`alpha`, `zero`, `live`, `bulk`, `debuginfo`, `acl`, `restore`) inside `dgraph/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless distributed graph database server. |
| **IDE** | None | No official IDE extension (`.vscode/` holds repo dev settings only). |
| **Web** | None | No built-in web UI bundled inside core server repo (Ratel ships separately). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `hypermodeinc/dgraph` redirects on GitHub to `dgraph-io/dgraph`.
* **`v25.5.2` security release (`2026-12-19`):** Contains three security fixes only, including `CVE-2026-142181` (`GHSA-m7xp-v95r-w286`, High): Zero's `/debug/pprof/cmdline` now returns `404` and `/debug/vars` drops the process command line to stop leaking `--security` tokens.
* **Heavy `2026` Critical/High advisory history:** Four Critical and two High advisories published `2026-04` through `2026-08` targeting debug token leaks, unauth admin `removeNode`, unauth snapshot import, and DQL injection.
* **Permissive peer to Neo4j:** Runs under `Apache-2.0`, avoiding the **`GPL-3.0`** copyleft exclusion of [Neo4j](../neo4j/README.md).

---

## Core Concepts and Technical Mechanisms

* **Zero + Alpha Raft architecture (`dgraph/`, `raftwal/`, `worker/`):** Separates cluster coordination (`Zero`) from sharded graph storage and query execution (`Alpha`) backed by `raftwal/`.
* **Badger & Ristretto storage stack (`go.mod`):** Pins `dgraph-io/badger/v4 v4.9.6`, `dgraph-io/ristretto/v2 v2.4.2`, `dgraph-io/dgo/v250 v250.0.0`, and `dgraph-io/gqlgen v1.0.0`.
* **Supporting Go dependencies (`go.mod`):** Imports `blevesearch/bleve/v2 v2.6.4`, `IBM/sarama v1.62.0`, and `go-jose/go-jose/v4 v4.1.9` on `go 1.27.4`.
* **GraphQL & DQL engines (`graphql/`, `dql/`, `query/`, `schema/`):** Rewrites GraphQL schemas and queries into native DQL graph traversals over posting lists (`posting/`).
* **Debug token leak fix (`CVE-2026-142181` / `GHSA-m7xp-v95r-w286`):** High fix in `v25.5.2` removes cmdline `--security` token leaks from Zero `/debug/pprof/cmdline` (`404`) and `/debug/vars`.
* **Zero unauth `removeNode` DoS (`CVE-2026-102748`):** Critical advisory (`GHSA-qj98-gp63-54xj`, `2026-08-02`) enables unauthenticated cluster node removal via HTTP admin API.
* **Unauth snapshot import (`CVE-2026-54061`):** Critical advisory (`GHSA-rrwh-6jrq-wp5v`, `2026-06-13`) lets unauthenticated callers replace Alpha group stores via external snapshot import.
* **Earlier Alpha debug token leaks (`CVE-2026-41492`, `CVE-2026-40173`):** Critical `2026-04` advisories exposed admin tokens via unauthenticated `/debug/vars` and `/debug/pprof/cmdline`.
* **DQL injection via GraphQL (`CVE-2026-63637`, `CVE-2026-44840`):** High `2026-06` and `2026-07` advisories allow DQL injection through unvalidated `regexp` filters and `checkUserPassword`.
* **External graph DB vs. `srx-index`:** Sharbh keeps local code/knowledge graphs pure Rust inside `srx-index`; Dgraph runs only as an optional external `Apache-2.0` graph server.
* **Why Sharbh uses it as Interop:** Sharbh targets external Dgraph clusters strictly over gRPC/HTTP when teams need a permissive graph DB instead of `GPL-3.0` [Neo4j](../neo4j/README.md), auditing `v25.5.2+` patches and closed debug/admin ports in `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Client["GraphQL / DQL / gRPC Client"] --> Alpha["Dgraph Alpha v25.5.2 (Apache-2.0)"]
    Alpha --> Zero["Dgraph Zero Raft Coordinator"]
    Alpha --> Store["badger v4 + ristretto v2 + posting"]
    Alpha --> Debug["Closed /debug/pprof/cmdline (404)"]
    Alpha --> Srx["Sharbh srx-verify Graph Audit"]
```

---

## Release Notes and Feature Evolution

* **`v25.5.2` (`2026-12-19`, pushed `2026-12-19`, `21,870` stars, `Apache-2.0`):** Security-only release with three fixes, including `CVE-2026-142181` / `GHSA-m7xp-v95r-w286` (High: Zero `/debug/pprof/cmdline` returns `404`, `/debug/vars` drops cmdline so `--security` tokens no longer leak).
* **Preceding releases:** `v25.5.1` (`2026-10-22`) and `v25.5.0` (`2026-10-13`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/dgraph-io/dgraph/v25`, `go 1.27.4`, `LICENSE.txt` (`Apache-2.0`).
* **Repository layout:** `acl/`, `algo/`, `audit/`, `backup/`, `dgraph/`, `dql/`, `enc/`, `graphql/`, `posting/`, `protos/`, `query/`, `raftwal/`, `schema/`, `tlstest/`, `worker/`, `xidmap/`.
* **Configuration surface:** CLI flags and YAML configs for `dgraph zero` and `dgraph alpha` (`--security`, `--whitelist`, TLS certs, ACL keys, encryption at rest via `enc/`).
* **Keybindings:** Headless daemon; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Pin `v25.5.2+` immediately:** Remediate `CVE-2026-142181` and all prior `2026-04` to `2026-08` Critical/High advisories.
2. **Never pass secrets in CLI flags:** Avoid exposing `--security` tokens in process command lines or support bundles (`dgraph debuginfo`).
3. **Firewall Zero/Alpha admin and debug endpoints:** Block unauthenticated access to `/admin`, `/debug/vars`, and snapshot import routes.
4. **Keep local graphs inside `srx-index`:** Use Dgraph only for external multi-node `Apache-2.0` graph workloads (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `21,870` stars on `dgraph-io/dgraph` (`Apache-2.0`), latest release `v25.5.2`.
* **Traversal latency, bulk load speed, and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-142181` / `GHSA-m7xp-v95r-w286` (High, `v25.5.2` fix):** Zero `/debug/pprof/cmdline` and `/debug/vars` leaked `--security` admin token in `v25.4.0`–`v25.5.1`.
* **`CVE-2026-102748` / `GHSA-qj98-gp63-54xj` (Critical, `2026-08-02`):** Zero unauthenticated HTTP admin `removeNode` DoS.
* **`CVE-2026-54061` / `GHSA-rrwh-6jrq-wp5v` (Critical, `2026-06-13`):** Unauthenticated external snapshot import replaces Alpha group stores.
* **`CVE-2026-41492` / `GHSA-vvf7-6rmr-m29q` (Critical, `2026-04-22`):** Unauthenticated admin token disclosure via `/debug/vars`.
* **`CVE-2026-40173` / `GHSA-95mq-xwj4-r47p` (Critical, `2026-04-15`):** Unauthenticated `/debug/pprof/cmdline` admin token disclosure.
* **`CVE-2026-63637` / `GHSA-33p8-wc97-5qcj` (High, `2026-07-17`):** DQL injection via unvalidated `regexp` filter in GraphQL rewriter.
* **`CVE-2026-44840` / `GHSA-q2m9-6jp9-c6mc` (High, `2026-06-29`):** DQL injection via `checkUserPassword` GraphQL query.
* **User pain points:** Severe `2026` cluster of unauthenticated debug/admin exposures, historical org transitions (`hypermodeinc/dgraph`), and query-rewriter injection bugs.

---

## Architectural Trade-offs and Limitations

* **Distributed `Apache-2.0` GraphQL/DQL engine vs. admin/debug surface:** Delivering native GraphQL, Raft sharding, ACLs, and Badger storage in Go (`v25.5.2`) gives permissive teams a strong [Neo4j](../neo4j/README.md) peer, yet repeated unauthenticated admin and `/debug/*` flaws required multiple emergency releases in `2026`.
* **External DB boundary:** Sharbh never embeds Dgraph inside `srxd`; local graphs remain inside pure-Rust `srx-index`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` distributed graph DB (`21,870` stars, `v25.5.2`) with native GraphQL and DQL. | Four Critical and three High `2026` advisories (debug token leaks, unauth `removeNode`, snapshot overwrite, DQL injection). |
| Solid Go storage stack (`badger/v4`, `ristretto/v2`, `raftwal/`) and active security patching. | Repeated `/debug/*` secret leaks show weak fail-closed defaults; org transfer churn (`hypermodeinc/dgraph`). |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` migration target for teams exiting **`GPL-3.0`** [Neo4j](../neo4j/README.md). | Embedded graph engines and Postgres graph extensions compete on lower operational complexity. |
| Sharbh can keep local graphs fast inside `srx-index` and call Dgraph only for shared clusters. | Heavy `2026` Critical CVE stream strains enterprise security approval. |

* **Strategic takeaway:** Keep Dgraph as the `Apache-2.0` `Interop` external graph database over `Disqualified` [Neo4j](../neo4j/README.md), enforcing `v25.5.2+` and strict `/debug`/`/admin` isolation inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Dgraph (`v25.5.2`) | Neo4j (`2026.11.0`) | SurrealDB (`Interop`) | Sharbh Core (`srx-index`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `GPL-3.0` (`Disqualified`) | Verify upstream tier | Clean-room `Apache-2.0` core |
| Query model | GraphQL + DQL | Cypher (Bolt) | SurrealQL | Typed Rust graph API |
| Runtime | Go (`go 1.27.4`) | Java JVM | Rust | Pure Rust |
| Pricing / cost | `$0` OSS | Copyleft / paid EE | OSS + cloud | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for Raft cluster ops, Badger/NVMe storage, TLS/ACL hardening, and fast security patching.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend engineer:** Wants a permissive `Apache-2.0` distributed GraphQL/DQL graph store with built-in sharding.
* **Security engineer:** Wants remediation for `/debug/pprof/cmdline` leaks (`CVE-2026-142181`), unauth admin routes, and DQL injection.
* **Compliance team:** Wants a graph DB free of **`GPL-3.0`** obligations tied to [Neo4j](../neo4j/README.md).
* **Switching costs and lock-in:** Low license lock-in, high query/schema lock-in around DQL and GraphQL rewriter semantics; recurring `2026` Critical advisories create churn pressure toward managed or relational-graph alternatives.

---

## STRIDE Threat Model

| Category | Risk in Dgraph (`v25.5.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen admin token via `/debug/*` | Pin `v25.5.2+`; pass secrets outside argv |
| **Tampering** | Unauth snapshot import / DQL injection | Restrict admin routes; parameterize queries |
| **Repudiation** | Missing audit trail for admin ops | Enable external audit logs (`audit/`) |
| **Information Disclosure** | `/debug/vars` & `debuginfo` leaks | Block `/debug/*` on all non-loopback binds |
| **Denial of Service** | Unauth Zero `removeNode` (`CVE-2026-102748`) | Firewall Zero HTTP admin port completely |
| **Elevation of Privilege** | Auth bypass via `checkUserPassword` DQLi | Upgrade to `v25.5.2+`; enforce least-priv ACL |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Admin token leak via `/debug/*` | Critical | Medium | Full cluster takeover | Endpoint/version scan | Upgrade to `v25.5.2+`; rotate `--security` token |
| Unauth snapshot replace (`CVE-2026-54061`) | Critical | Low | Total graph data loss/swap | Admin route audit | Patch and restrict Alpha admin ports |
| Zero `removeNode` DoS (`CVE-2026-102748`) | Critical | Low | Cluster node eviction | Zero admin ACL check | Patch and firewall Zero HTTP port |
| DQL injection (`CVE-2026-63637`) | High | Low | Unauthorized graph reads | Input validation tests | Upgrade past `2026-07-17`; escape filters |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | App developers, knowledge-graph teams, and enterprises seeking an `Apache-2.0` distributed GraphQL DB. |
| **Positioning & Messaging** | Markets "the native GraphQL database with a graph backend" (`dgraph.io`, `v25.5.2`). |
| **Distribution & Acquisition Channels** | Distributed via `dgraph-io/dgraph` (`21,870` stars), Docker (`dgraph/dgraph`), and Go client `dgo`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial cloud/enterprise tiers offered separately (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developer GraphQL ergonomics and `Apache-2.0` licensing drive adoption vs. `GPL-3.0` Neo4j. |
| **Ecosystem, Partnerships & Moats** | Popular standalone libraries (`badger/v4`, `ristretto/v2`) reinforce brand trust in Go. |
| **Retention, Expansion & Risks** | DQL/schema investment retains users; `2026` Critical advisory volume raises enterprise trust risk. |

### Sharbh Counter-GTM Playbook

* **Never expose `/debug/*` or argv secrets:** Apply `CVE-2026-142181` directly to Sharbh — disable pprof/cmdline routes by default and keep tokens out of CLI flags (`srx-policy`, `ADR-0008`).
* **Local graph in Rust:** Store code and dependency graphs locally in `srx-index`, avoiding external cluster ops.
* **Parameterize every query:** Block string-interpolated query rewriters across all Sharbh storage traits (`CVE-2026-63637`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Dgraph Effective Today

* Provides a permissive `Apache-2.0` distributed GraphQL/DQL graph database (`21,870` stars, `v25.5.2`) built on `badger/v4` and `ristretto/v2`.

### 2. How Sharbh Outperforms or Uses It

* **External graph interop:** Offers a clean `Apache-2.0` peer to `GPL-3.0` [Neo4j](../neo4j/README.md) while auditing `v25.5.2+` and closed `/debug`/`/admin` endpoints inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Safe local graph engine:** Runs local IDE/agent graph indexing natively in Rust inside `srx-index`.
* **Fail-closed defaults:** Never exposes admin mutations or process command lines over unauthenticated HTTP.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing `/debug/pprof/cmdline` or `/debug/vars` endpoints containing secret flags (`CVE-2026-142181`, `CVE-2026-41492`).
* Leaving cluster admin actions (`removeNode`, snapshot import) reachable without authentication (`CVE-2026-102748`, `CVE-2026-54061`).
* Building GraphQL-to-DQL query rewriters without parameterized escaping (`CVE-2026-63637`, `CVE-2026-44840`).

---

## Primary Sources

* [dgraph-io/dgraph Repository (Apache-2.0)](https://github.com/dgraph-io/dgraph)
* [Dgraph Official Site](https://dgraph.io)
* [Dgraph `v25.5.2` Security Release Notes](https://github.com/dgraph-io/dgraph/releases/tag/v25.5.2)
* [GHSA-m7xp-v95r-w286 (`CVE-2026-142181` Zero Debug Token Leak)](https://github.com/dgraph-io/dgraph/security/advisories/GHSA-m7xp-v95r-w286)
* [GHSA-qj98-gp63-54xj (`CVE-2026-102748` Unauth `removeNode`)](https://github.com/dgraph-io/dgraph/security/advisories/GHSA-qj98-gp63-54xj)
* [GHSA-rrwh-6jrq-wp5v (`CVE-2026-54061` Unauth Snapshot Import)](https://github.com/dgraph-io/dgraph/security/advisories/GHSA-rrwh-6jrq-wp5v)
* [GHSA-33p8-wc97-5qcj (`CVE-2026-63637` DQLi Regexp)](https://github.com/dgraph-io/dgraph/security/advisories/GHSA-33p8-wc97-5qcj)
* [GHSA-q2m9-6jp9-c6mc (`CVE-2026-44840` DQLi `checkUserPassword`)](https://github.com/dgraph-io/dgraph/security/advisories/GHSA-q2m9-6jp9-c6mc)
* [GHSA-vvf7-6rmr-m29q (`CVE-2026-41492` `/debug/vars` Leak)](https://github.com/dgraph-io/dgraph/security/advisories/GHSA-vvf7-6rmr-m29q)
* [GHSA-95mq-xwj4-r47p (`CVE-2026-40173` `/debug/pprof/cmdline` Leak)](https://github.com/dgraph-io/dgraph/security/advisories/GHSA-95mq-xwj4-r47p)

---

## Cross-References

* [Neo4j Dossier](../neo4j/README.md)
* [SurrealDB Dossier](../surrealdb/README.md)
* [MongoDB Dossier](../mongodb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
