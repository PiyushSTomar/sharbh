# MongoDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [mongodb/mongo](https://github.com/mongodb/mongo) *(`mongodb.com`)*
* **Access & License:** **Source-available**, **`SSPL-1.0`** (`LICENSE-Community.txt`)
* **Language / Stack:** **C++** distributed BSON document database (`.devcontainer/`, `.github/`, `.tmp/`, `.vscode_defaults/`, `bazel/`, `buildscripts/`, `debian/`, `distsrc/`, `docs/`, `etc/`, `evergreen/`, `jstests/`, `modules_poc/`, `rpm/`, `src/`, `tools/`, `x509/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MongoDB** (`mongodb/mongo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mongodb/mongo` | SPDX `NOASSERTION` | release `show` | stars `28,848` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mongod` and `mongos` C++ server binaries (`src/`, `buildscripts/`, `bazel/`). |
| **TUI** | None | Separate shell clients only; no built-in TUI. |
| **Desktop GUI** | None | Headless document database server. |
| **IDE** | Partial | Repository includes `.devcontainer/` and `.vscode_defaults/` contributor configs. |
| **Web** | None | Wire protocol only; Atlas/Ops Manager UIs live externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Non-OSI `SSPL-1.0` (`LICENSE-Community.txt`):** Explicitly excluded by Sharbh's license allowlist (`AGENTS.md`); requires open-sourcing entire hosting/management service stacks for SaaS delivery.
* **Tag-only GitHub releases:** GitHub Releases API returns `[]`; latest stable git tag is `r9.0.9` alongside `r9.1.0-alpha0`.
* **Bazel migration tree (`bazel/`):** Ships Bazel build definitions alongside Evergreen CI (`evergreen/`) and JS integration tests (`jstests/`).
* **External advisory feed:** GitHub Security Advisories returns `[]`; MongoDB publishes CVEs externally via Jira/security bulletins.

---

## Core Concepts and Technical Mechanisms

* **Document storage engine (`src/`):** Stores BSON documents with WiredTiger transactions, replica sets, sharding (`mongos`), and aggregation pipelines.
* **Excluded `SSPL-1.0` license (`LICENSE-Community.txt`):** Server Side Public License v1 imposes service-source-code copyleft rejected by OSI and Sharbh (`AGENTS.md`).
* **Tag-only release distribution:** Latest visible stable tag is `r9.0.9` (following `r9.0.8`, `r9.0.7`, `r9.0.4`, `r9.0.2`), plus `r9.1.0-alpha0`.
* **Bazel build system (`bazel/`, `buildscripts/`):** Compiles large C++ server binaries alongside `debian/` and `rpm/` packaging trees.
* **Evergreen CI harness (`evergreen/`, `jstests/`):** Drives distributed cluster correctness and regression testing.
* **X.509 test PKI (`x509/`):** Holds certificate fixtures for internal TLS auth testing.
* **Modules proof-of-concept dir (`modules_poc/`):** Separates enterprise/module integration experiments.
* **No GitHub Release notes or GHSAs:** Both Releases and Advisories APIs return `[]`, requiring external MongoDB documentation lookups.
* **Devcontainer contributor setup:** Tracks `.devcontainer/` and `.vscode_defaults/`.
* **Permissive database peers:** Route permissive SQL/analytics `Interop` to `Apache-2.0` [TiDB](../tidb/README.md), [Vitess](../vitess/README.md), or [ClickHouse](../clickhouse/README.md).
* **Why Sharbh disqualifies it:** Sharbh excludes MongoDB strictly under **`SSPL-1.0`** (`LICENSE-Community.txt`, `ADR-0008`), prohibiting any code copy, schema reuse, or bundled linkage.

```mermaid
flowchart LR
    MG["MongoDB r9.0.9 (SSPL-1.0)"] --> Copyleft["Non-OSI Service-Stack Copyleft"]
    Copyleft --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-policy (Apache-2.0 Boundary)"] --> Alt["TiDB / Vitess / ClickHouse (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`r9.0.9` (latest stable git tag, pushed `2026-12-24`, `28,845` stars, `SSPL-1.0`):** GitHub Releases API returns `[]`; upstream publishes tags (`r9.0.9`, `r9.0.8`, `r9.0.7`, `r9.0.4`, `r9.0.2`, plus `r9.1.0-alpha0`) and external release notes.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifest (`LICENSE-Community.txt`):** `Server Side Public License v1` (`SSPL-1.0`, October 16, 2018).
* **Repository layout:** `.devcontainer/`, `.vscode_defaults/`, `bazel/`, `buildscripts/`, `debian/`, `distsrc/`, `docs/`, `etc/`, `evergreen/`, `jstests/`, `modules_poc/`, `rpm/`, `src/`, `tools/`, `x509/`.
* **Keybindings:** None (documented for exclusion review only).

---

## Developer Workflow Analysis

1. **Enforce strict `SSPL-1.0` exclusion:** Do not copy MongoDB code, BSON drivers, or schemas into Sharbh (`ADR-0008`).
2. **Choose permissive data stores:** Target `Apache-2.0` [TiDB](../tidb/README.md), [Vitess](../vitess/README.md), [ClickHouse](../clickhouse/README.md), or [OpenSearch](../opensearch/README.md).
3. **Avoid non-OSI hosted-service traps:** Never bundle `SSPL-1.0` servers into open platforms.
4. **Track external CVEs if run downstream:** GitHub GHSAs return `[]`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `28,845` stars on `mongodb/mongo` (`SSPL-1.0`), latest stable tag `r9.0.9`.
* **Write throughput and WiredTiger RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs; MongoDB tracks advisories externally).
* **User pain points:** Non-OSI `SSPL-1.0` licensing restrictions, massive C++ build times, sparse GitHub release/advisory feeds, and Atlas cloud lock-in pressures.

---

## Architectural Trade-offs and Limitations

* **Mature document model vs. `SSPL-1.0` lock-in:** Offers battle-tested sharding, replica sets, and aggregation pipelines, yet bars open redistribution/hosting under `SSPL-1.0` — disqualifying it from Sharbh.
* **No clean-room reuse:** Sharbh keeps zero dependency or linkage with MongoDB code.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature distributed document database (`28,845` stars, tag `r9.0.9`) with replica sets and sharding. | **`SSPL-1.0`** non-OSI source-available license disqualifies Sharbh reuse and bundling. |
| Large developer ecosystem and Atlas managed-cloud maturity. | Empty GitHub Releases/GHSA feeds force external vendor tracking. |

| Opportunities | Threats |
| :--- | :--- |
| External JSON/document ergonomics stay studyable as black-box API patterns. | `SSPL-1.0` pushes Linux distros and OSS platforms away from MongoDB. |
| Enterprise Atlas revenue funds sustained C++ storage engineering. | `Apache-2.0` [TiDB](../tidb/README.md), [ClickHouse](../clickhouse/README.md), and [OpenSearch](../opensearch/README.md) avoid `SSPL-1.0`. |

* **Strategic takeaway:** Keep MongoDB strictly `Disqualified` under `SSPL-1.0` and target `Apache-2.0` database peers instead.

---

## Competitive Positioning and TCO

| Dimension | MongoDB (`r9.0.9`) | TiDB (`v8.5.8`) | OpenSearch (`2.19.9`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `SSPL-1.0` (`Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Data model | BSON documents | Distributed SQL | JSON docs + search | Local append-only store |
| Pricing / cost | `$0` SSPL / Atlas paid | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** Commercial licensing/Atlas costs and `SSPL-1.0` legal review raise TCO over pure `Apache-2.0` databases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Application engineer:** Wants flexible JSON/BSON documents, sharding, and replica-set failover.
* **Enterprise buyer:** Wants managed Atlas operations and commercial support SLAs.
* **Legal and OSS platform team:** Rejects `SSPL-1.0` service-stack copyleft outright.
* **Switching costs and lock-in:** High once BSON schemas, aggregation pipelines, and Atlas triggers ship; `SSPL-1.0` limits push open-source teams toward `Apache-2.0` stores.

---

## STRIDE Threat Model

| Category | Risk in MongoDB (`r9.0.9`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Weak auth if default bind exposed | Ban MongoDB bundling in Sharbh |
| **Tampering** | `SSPL-1.0` license contamination | Enforce `cargo xtask` allowlist checks |
| **Repudiation** | Sparse GitHub Release/GHSA history | Prefer transparent OSS repositories |
| **Information Disclosure** | External-only CVE tracking lag | Route `Interop` to `Apache-2.0` peers |
| **Denial of Service** | Unbounded aggregation memory use | Bound local query budgets strictly |
| **Elevation of Privilege** | Over-broad DB admin roles | Never embed `mongod`/`mongos` in `srx` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `SSPL-1.0` license violation | Critical | Low | Core license breach | `cargo xtask` audit | Remove copied code immediately |
| Missed external CVE bulletin | High | Low | Unpatched DB flaw | External vendor watch | Upgrade `r9.0.x` promptly |
| Atlas/hosted service lock-in | Medium | Medium | High egress/migration cost | TCO review | Migrate to `Apache-2.0` store |
| Unbounded aggregation OOM | Medium | Medium | Node restart | Memory alert | Cap pipeline stages/indexes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Application teams and enterprises adopting document stores and managed Atlas clusters. |
| **Positioning & Messaging** | Markets "The MongoDB Database" (`mongodb.com`, `r9.0.9`) with developer-friendly document APIs. |
| **Distribution & Acquisition Channels** | Distributed via `mongodb/mongo` (`28,845` stars), MongoDB Atlas, and enterprise licensing. |
| **Pricing, Packaging & Monetization** | `SSPL-1.0` Community + commercial Enterprise/Atlas (`Undisclosed` standalone server ARR). |
| **Sales Motion & Adoption Loop** | Developer mindshare funnels into MongoDB Atlas multi-cloud consumption. |
| **Ecosystem, Partnerships & Moats** | Deep BSON/driver ecosystem and Atlas operational convenience. |
| **Retention, Expansion & Risks** | Schema/pipeline gravity retains accounts; `SSPL-1.0` forfeits OSI/distro goodwill. |

### Sharbh Counter-GTM Playbook

* **True `Apache-2.0` openness:** Never impose `SSPL-1.0` service-stack copyleft (`ADR-0008`).
* **Permissive data-store routing:** Point `Interop` to [TiDB](../tidb/README.md), [Vitess](../vitess/README.md), [ClickHouse](../clickhouse/README.md), and [OpenSearch](../opensearch/README.md).
* **Zero bundling:** Keep zero MongoDB source, tools, or schemas inside Sharbh.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes MongoDB Effective Today

* Offers a mature distributed BSON document database with sharding and replica sets (`28,845` stars, tag `r9.0.9`).

### 2. How Sharbh Outperforms or Uses It

* **Pure `Apache-2.0` boundary:** Rejects `SSPL-1.0` (`LICENSE-Community.txt`) completely (`srx-policy`, `srxd`, `ADR-0008`).
* **Transparent OSS hygiene:** Relies on repositories with structured GitHub Releases and advisories.
* **Permissive peer selection:** Routes database `Interop` strictly to `Apache-2.0` [TiDB](../tidb/README.md), [Vitess](../vitess/README.md), and [ClickHouse](../clickhouse/README.md).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring users to open-source entire hosting stacks under `SSPL-1.0` (`LICENSE-Community.txt`).
* Publishing releases purely as bare git tags without GitHub Release notes or GHSAs.
* Heavy C++ build toolchains coupled to proprietary commercial modules.

---

## Primary Sources

* [mongodb/mongo Repository (SSPL-1.0)](https://github.com/mongodb/mongo)
* [MongoDB Official Website](https://www.mongodb.com/)
* [MongoDB `LICENSE-Community.txt` (`SSPL-1.0`)](https://github.com/mongodb/mongo/blob/master/LICENSE-Community.txt)

---

## Cross-References

* [TiDB Dossier](../tidb/README.md)
* [Vitess Dossier](../vitess/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [OpenSearch Dossier](../opensearch/README.md)
* [Elasticsearch Dossier](../elasticsearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
