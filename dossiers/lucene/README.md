# Apache Lucene

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/lucene](https://github.com/apache/lucene) *(`lucene.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Java** high-performance search library (`lucene/`, `build-tools/`, `dev-tools/`, `dev-docs/`, `gradle/`, `help/`, `build.gradle`, `settings.gradle`, `versions.lock`, `build-options.properties`, `AI_POLICY.md`, `SECURITY.md`, `NOTICE.txt`, `.oss-scanner/`, `.lift.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Lucene** (`apache/lucene`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/lucene` | SPDX `Apache-2.0` | release `releases/lucene/10.6.1` | stars `3,639` | pushed `2026-12-23` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Gradle developer tooling (`gradlew`) and benchmark/index utilities inside `lucene/`. |
| **TUI** | None | Core embedded Java search library, not a standalone app. |
| **Desktop GUI** | None | Ships optional developer inspection tooling (Luke) inside `lucene/`, not a user app. |
| **IDE** | Partial | Ships `.devcontainer/`, `.vscode/`, `.idea/`, `AI_POLICY.md`, and `.editorconfig`. |
| **Web** | None | Library embedded by servers such as `Apache Solr` and `OpenSearch`. |
| **Mobile** | None | JVM server/library footprint only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,639` stars, `1,488` forks, and `2,747` open issues on `apache/lucene` (post-split from `apache/lucene-solr`).
* **Deterministic lockfile:** Uses `versions.lock` and `build-options.properties` for reproducible Gradle dependency builds.
* **Security & quality tooling:** Root ships `.oss-scanner/`, `.lift.toml`, `SECURITY.md`, and `AI_POLICY.md`.
* **No silent alias with `apache/lucene-solr`:** That repository remains a separate historical archive and does not redirect here.

---

## Core Concepts and Technical Mechanisms

* **Inverted & HNSW vector engine (`lucene/`):** Implements immutable segment storage, BM25 full-text scoring, faceting, doc values, and HNSW nearest-neighbor vector search.
* **Memory-mapped IO & off-heap risk:** Relies heavily on `MMapDirectory` and JVM memory tuning for predictable read latency across large indexes.
* **Query-parser DoS exposure:** Unbounded `RegExp`, wildcard, or fuzzy queries can exhaust CPU and memory inside host search services.
* **Deterministic build lock (`versions.lock`, `build.gradle`, `settings.gradle`):** Pins JVM build and test dependencies explicitly.
* **Build & developer tooling (`build-tools/`, `dev-tools/`, `dev-docs/`, `build-options.properties`):** Coordinates release checks, forbidden-API rules, and nightly benchmarks.
* **Security & static scanning (`.oss-scanner/`, `.lift.toml`, `SECURITY.md`):** Integrates automated static checks alongside ASF vulnerability triage.
* **AI contribution policy (`AI_POLICY.md`):** Documents expectations for AI-assisted patches submitted to the ASF repository.
* **Attribution & licensing (`LICENSE.txt`, `NOTICE.txt`, `CONTRIBUTING.md`):** Maintains strict `Apache-2.0` clean-IP provenance across modules.
* **Editor & dev containers (`.devcontainer/`, `.vscode/`, `.idea/`, `.dir-locals.el`):** Supports consistent JVM development environments.
* **Lint configs (`.ruff.toml`, `.rumdl.toml`, `.groovyfmt.toml`, `.typos.toml`):** Enforces style rules across Python/Markdown/Groovy helper scripts.
* **Why Sharbh uses it as Interop:** Sharbh never embeds JVM Lucene inside `srxd` (local search runs pure-Rust `srx-index`); it treats Lucene strictly as an external `Interop` library ecosystem powering `Apache Solr` and `OpenSearch` (`srx-policy`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    Local["Sharbh Local: srx-index (Rust)"] --> Fast["Zero-JVM Mmap Index"]
    Ext["External: Solr / OpenSearch"] --> Lucene["lucene/ Core (Java 10.6.1)"]
    Lucene --> Seg["Segments (BM25 + HNSW Vectors)"]
    Guard["Query Timeout / Complexity Cap"] --> Ext
```

---

## Release Notes and Feature Evolution

* **`releases/lucene/10.6.1` (`2026-12-08`, pushed `2026-12-23`, `3,639` stars, `Apache-2.0`):** Latest patch release in the Lucene `10.x` line.
* **Preceding tags:** `releases/lucene/10.6.0` (`2026-10-30`) and `releases/lucene/10.5.2` (`2026-10-04`) confirm a brisk monthly release rhythm.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build config:** `build.gradle`, `settings.gradle`, `versions.lock`, `build-options.properties`, and `.pre-commit-config.yml`.
* **Runtime guardrails:** Downstream servers must bound query complexity (`RegExp`/wildcard/fuzzy) and cap `MMapDirectory` and JVM heap allocations.
* **Keybindings:** None; embedded JVM search library.

---

## Developer Workflow Analysis

1. **Keep local ADE pure Rust:** Run `srx-index` for local code, symbol, and doc search without installing a JVM.
2. **Track downstream pins:** Verify `Solr` (`10.1.0`) and `OpenSearch` bundle patched `Lucene 10.6.1+` releases (`srx-verify`).
3. **Cap query complexity:** Enforce timeouts and wildcard limits on external Lucene-backed query endpoints (`srx-policy`).
4. **Audit license notices:** Preserve `Apache-2.0` `NOTICE.txt` attribution when referencing upstream specifications (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,639` stars, `1,488` forks, and `2,747` open issues on `apache/lucene` (`Apache-2.0`).
* **Indexing throughput, BM25/HNSW latency, and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `apache/lucene` GitHub repository endpoint as of `2026-12-26`; ASF tracks CVEs through `security@apache.org` and NVD.
* **Query-parser DoS risk:** Unbounded regex, fuzzy, or leading-wildcard queries trigger catastrophic CPU/memory spikes inside embedding servers.
* **User pain points:** Large `2,747` open-issue backlog, JVM garbage-collection and off-heap memory tuning, and major-version index-format upgrade constraints (`9.x -> 10.x`).

---

## Architectural Trade-offs and Limitations

* **Gold-standard BM25 + HNSW search library vs. JVM footprint:** Lucene powers the largest search engines on earth under `Apache-2.0`, yet requires a JVM runtime that exceeds Sharbh's lightweight pure-Rust ADE budget.
* **External ecosystem dependency:** Sharbh keeps Lucene strictly as an `Interop` foundation behind external search servers.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Foundational ASF `Apache-2.0` search engine (`releases/lucene/10.6.1`) backing `Solr` and `OpenSearch`. | Heavy JVM dependency unsuitable for direct embedding in `srxd`. |
| Mature BM25, HNSW vector search, `versions.lock`, and `.oss-scanner/` hygiene. | Large `2,747` open-issue backlog and query-complexity DoS exposure. |

| Opportunities | Threats |
| :--- | :--- |
| Study public BM25/HNSW algorithms cleanly while building pure-Rust `srx-index`. | Native Rust/C++ search engines (`tantivy`, `Vespa`, `Meilisearch`) serve embedded apps leaner. |
| Active `10.x` series accelerates vector and SIMD search on modern CPUs. | Unbounded query parsers expose downstream services to CPU exhaustion. |

* **Strategic takeaway:** Keep Apache Lucene as an external `Apache-2.0` `Interop` library ecosystem behind `Solr`/`OpenSearch`, while running lean pure-Rust `srx-index` locally inside Sharbh.

---

## Competitive Positioning and TCO

| Dimension | Apache Lucene (`10.6.1`) | Apache Solr (`10.1.0`) | Typesense (`v30.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `GPL-3.0` (`Disqualified`) | Clean-room `Apache-2.0` core |
| Primary focus | Embedded Java search library | Distributed search server | In-memory fuzzy search | Multi-surface Rust ADE |
| Runtime | Java (JVM) | Java (JVM) + ZK | C++ | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS (`GPL-3.0`) | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; real cost lives in JVM hosting, `MMapDirectory` SSD storage, and index-format upgrades inside downstream platforms (`Solr`/`OpenSearch`).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Search engine engineer:** Wants battle-tested BM25, faceting, and HNSW vector segments under `Apache-2.0`.
* **Platform developer:** Wants predictable index durability and fast vector recall inside `Solr` or `OpenSearch`.
* **Security operator:** Wants bounded query parsers, timely `10.x` patch adoption, and zero DoS regex traps.
* **Switching costs and lock-in:** High for custom Lucene analyzers, codecs, and on-disk segment formats; standard query abstractions reduce app-layer lock-in.

---

## STRIDE Threat Model

| Category | Risk in Apache Lucene (`10.6.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | N/A (library; delegated to host server) | Enforce TLS/auth on `Solr`/`OpenSearch` |
| **Tampering** | Maliciously crafted segment files on disk | Verify index source trust; isolate writable paths |
| **Repudiation** | N/A (host server handles audit) | Log external search calls in `srx-telemetry` |
| **Information Disclosure** | Host server exposes unredacted docs | Apply collection RBAC via `srx-policy` |
| **Denial of Service** | `RegExp`/wildcard/fuzzy query explosion | Cap query complexity and timeouts |
| **Elevation of Privilege** | Unsafe analyzer/script plugins in host server | Block untrusted dynamic plugins |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unbounded regex/wildcard query DoS | High | Medium | Search cluster CPU outage | Query latency/CPU alert | Disable expensive clauses; enforce timeout |
| `MMapDirectory` / off-heap exhaustion | Medium | Medium | Node OOM kill or thrash | Host RAM/page-fault metrics | Size page cache headroom properly |
| Index format incompatibility (`9.x -> 10.x`) | Medium | Medium | Failed startup on upgrade | Staging index open test | Re-index or keep compatibility codec |
| Outdated bundled JAR in downstream app | Medium | High | Unpatched library bugs | Dependency lock audit | Pin downstream server to `Lucene 10.6.1+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Search-server builders (`Solr`, `OpenSearch`, `Elasticsearch`) and embedded JVM platform teams. |
| **Positioning & Messaging** | Markets "Apache Lucene open-source search software" (`lucene.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via Maven Central, ASF mirrors, and `apache/lucene` (`3,639` stars). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); monetized indirectly by downstream search vendors. |
| **Sales Motion & Adoption Loop** | Library ubiquity embeds Lucene inside enterprise search products worldwide. |
| **Ecosystem, Partnerships & Moats** | Two decades of IR engineering, SIMD/vector speed, and clean `Apache-2.0` governance. |
| **Retention, Expansion & Risks** | Deep ecosystem lock-in retains JVM users; pure-Rust search libraries win lightweight local tools. |

### Sharbh Counter-GTM Playbook

* **Zero-JVM local search:** Deliver sub-second local indexing inside `srx-index` in pure Rust (`ADR-0008`).
* **Bounded external queries:** Apply timeouts and clause limits before sending agent searches to Lucene-backed servers (`srx-policy`).
* **Clean `Apache-2.0` provenance:** Keep Sharbh aligned with permissive search specs without copying GPL alternatives.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Lucene Effective Today

* Sets the `Apache-2.0` industry benchmark for BM25 inverted indexes, faceting, and HNSW vector search (`releases/lucene/10.6.1`, `3,639` stars).

### 2. How Sharbh Outperforms or Uses It

* **External search foundation:** Interfaces strictly through downstream `Apache-2.0` servers (`Apache Solr`, `OpenSearch`) while auditing pinned Lucene versions in `srx-verify` (`ADR-0008`).
* **Pure-Rust local alternative:** Uses lean native `srx-index` inside `srxd` with zero JVM startup cost.
* **Query safety caps:** Bounds wildcard/regex complexity and timeouts via `srx-policy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a heavy JVM runtime and GC tuning for local developer code search.
* Allowing unbounded regex, fuzzy, or wildcard queries to stall shared search workers.
* Coupling local workspaces to fragile multi-version on-disk segment formats.

---

## Primary Sources

* [apache/lucene Repository (Apache-2.0)](https://github.com/apache/lucene)
* [Apache Lucene Official Site](https://lucene.apache.org/)
* [Apache Lucene `releases/lucene/10.6.1` Release Notes](https://github.com/apache/lucene/releases/tag/releases/lucene/10.6.1)
* [Apache Lucene Security Policy](https://github.com/apache/lucene/blob/main/SECURITY.md)
* [Apache Lucene AI Policy](https://github.com/apache/lucene/blob/main/AI_POLICY.md)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [Apache Solr Dossier](../solr/README.md)
* [OpenSearch Dossier](../opensearch/README.md)
* [Typesense Dossier](../typesense/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
