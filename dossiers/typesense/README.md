# Typesense

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [typesense/typesense](https://github.com/typesense/typesense) *(`typesense.org`)*
* **Access & License:** Copyleft, **`GPL-3.0`** (`LICENSE.txt`)
* **Language / Stack:** **C++** typo-tolerant in-memory search engine (`src/`, `include/`, `bazel/`, `cmake/`, `docker/`, `benchmark/`, `api_tests/`, `test/`, `tests/`, `DESIGN.md`, `LICENSE.txt`, `SECURITY.md`, `BUILD`, `CMakeLists.txt`, `WORKSPACE`, `.bazelrc`, `tsan.supp`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Typesense** (`typesense/typesense`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `typesense/typesense` | SPDX `GPL-3.0` | release `v30.2` | stars `27,294` | pushed `2026-12-14` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `typesense-server` C++ daemon plus Bazel/CMake build and packaging scripts (`build.sh`, `debian-pkg/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless HTTP search server. |
| **IDE** | None | No native IDE extension or built-in MCP server. |
| **Web** | Partial | Exposes REST/JSON search APIs; official web console lives in separate cloud/community tooling. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `27,294` stars, `1,062` forks, and `945` open issues on `typesense/typesense`.
* **Default branch shift:** Upstream default branch targets `v31` ahead of the latest tagged release (`v30.2`).
* **Copyleft license block:** Root `LICENSE.txt` carries **`GPL-3.0`**, disqualifying code, schema, prompt, and primary runtime linkage inside Sharbh's **`Apache-2.0`** core.
* **Two verified `2026-05-18` advisories:** Disclosed improper cache isolation (`CVE-2026-47225`) and unauthenticated `/multi_search` DoS (`CVE-2026-47216`).

---

## Core Concepts and Technical Mechanisms

* **In-memory search engine (`src/`, `include/`):** Builds typo-tolerant fuzzy and semantic vector indexes directly inside RAM for low-latency serving.
* **Scoped API keys & cache isolation bug (`CVE-2026-47225`, `2026-05-18`):** Improper cache key scoping leaked cached search results across scoped API keys.
* **`/multi_search` DoS (`CVE-2026-47216`, `2026-05-18`):** Unauthenticated `/multi_search` endpoint vulnerability allowed remote denial-of-service crashes or exhaustion.
* **Design notes (`DESIGN.md`, `SHOWCASE.md`, `TODO.md`):** Documents internal indexing layout, use cases, and roadmap ideas (do not copy code under `GPL-3.0`).
* **Bazel & CMake build (`BUILD`, `WORKSPACE`, `CMakeLists.txt`, `bazel/`, `cmake/`):** Builds native C++ binaries and Linux packages (`debian-pkg/`, `docker/`).
* **Concurrency sanitizer config (`tsan.supp`):** Tracks thread-sanitizer suppressions across high-concurrency search workers.
* **Verification suites (`api_tests/`, `test/`, `tests/`, `benchmark/`):** Tests REST contracts, fuzzy ranking accuracy, and search throughput.
* **Dataset fixtures (`recipes.jsonl`, `assets/`):** Bundles sample search corpora for quickstart demos.
* **Release automation (`publish_release.sh`, `ci_build.sh`, `ci_build_v2.sh`, `docker-build.sh`):** Coordinates binary and container publishing.
* **Security & license boundary (`SECURITY.md`, `LICENSE.txt`):** `GPL-3.0` copyleft blocks linkage inside Sharbh's `Apache-2.0` workspace.
* **Why Sharbh marks it Disqualified:** Sharbh refuses copyleft `GPL-3.0` code, prompt, template, or primary runtime linkage; local search uses clean-room pure-Rust `srx-index`, and external search routes to `Apache-2.0` `OpenSearch`, `Apache Solr`, or `Vespa` (`ADR-0008`).

```mermaid
flowchart LR
    Tool["Typesense v30.2 (GPL-3.0)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (No Code / Runtime Link)"]
    Gate --> Local["Local: srx-index (Apache-2.0 Rust)"]
    Gate --> Ext["External: OpenSearch / Solr / Vespa"]
```

---

## Release Notes and Feature Evolution

* **`v30.2` (`2026-04-19`, pushed `2026-12-14`, `27,294` stars, `GPL-3.0`):** Latest stable release while development continues on branch `v31`.
* **Preceding tags:** `v29.1` (`2026-04-19`) and `v30.1` (`2026-01-29`) show parallel branch maintenance.
* **May 2026 advisories:** `CVE-2026-47216` (High) and `CVE-2026-47225` (Medium) published `2026-05-18` after `v30.2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build & packaging:** `BUILD`, `WORKSPACE`, `.bazelrc`, `.bazelversion`, `CMakeLists.txt`, `debian-pkg/`, and `docker/`.
* **Trust scope:** Never embed `typesense` binaries, source code, or `GPL-3.0`-derived headers inside Sharbh distributions.
* **Keybindings:** None; headless REST search server.

---

## Developer Workflow Analysis

1. **Check license gate:** Confirm `LICENSE.txt` is `GPL-3.0` and keep Sharbh clean-room compliant (`Disqualified`).
2. **Route local search:** Use pure-Rust `srx-index` for typo-tolerant workspace and symbol lookup inside Sharbh.
3. **Route external search:** Deploy `Apache-2.0` `OpenSearch`, `Apache Solr`, or `Vespa` when teams require distributed external search (`ADR-0008`).
4. **Audit existing user deployments:** Flag `CVE-2026-47216` and `CVE-2026-47225` if external teams operate legacy Typesense nodes.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `27,294` stars, `1,062` forks, and `945` open issues on `typesense/typesense` (`GPL-3.0`).
* **Query latency, RAM consumption, and indexing speed:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-fpx5-8c99-247j` / `CVE-2026-47216` (High, `2026-05-18`):** Unauthenticated denial of service in the `/multi_search` endpoint.
* **`GHSA-97x4-gm45-jpcw` / `CVE-2026-47225` (Medium, `2026-05-18`):** Improper search cache isolation for scoped search API keys.
* **Copyleft legal risk:** `GPL-3.0` prevents embedding or distributing linked components inside permissive `Apache-2.0` products.
* **User pain points:** High RAM cost from in-memory index design, `945` open issues, and `2026-05-18` advisories published after the latest tagged release (`v30.2`).

---

## Architectural Trade-offs and Limitations

* **Simple fast C++ fuzzy search vs. RAM cost & `GPL-3.0`:** In-memory indexing gives simple operational UX, yet inflates memory footprint on large corpora and carries copyleft `GPL-3.0` restrictions.
* **Hard disqualification:** Sharbh excludes Typesense strictly under its clean-room `Apache-2.0` license policy.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast C++ typo-tolerant search with strong community (`27,294` stars, `v30.2`). | `GPL-3.0` copyleft disqualifies linkage in `Apache-2.0` core software. |
| Simple single-binary UX without JVM or ZooKeeper setup. | In-memory RAM scaling cost, `945` open issues, and two `2026-05-18` advisories. |

| Opportunities | Threats |
| :--- | :--- |
| Validates developer demand for zero-JVM typo-tolerant search. | Permissive `OpenSearch`, `Apache Solr`, `Vespa`, and `Meilisearch` win compliance-sensitive buyers. |
| Cloud hosting captures non-copyleft SaaS buyers. | Unauthenticated `/multi_search` DoS (`CVE-2026-47216`) weakens public-endpoint posture. |

* **Strategic takeaway:** Keep Typesense strictly **`Disqualified`** (`GPL-3.0`), routing local search to `srx-index` and permissive external search to `OpenSearch`, `Apache Solr`, or `Vespa`.

---

## Competitive Positioning and TCO

| Dimension | Typesense (`v30.2`) | Apache Solr (`10.1.0`) | Vespa (`v8.804.15`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `GPL-3.0` (`Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | In-memory fuzzy search | Enterprise Lucene search | Hybrid vector + ranking | Multi-surface Rust ADE |
| Runtime | C++ (RAM-bound) | Java (JVM) + ZK | C++ + Java | Pure Rust |
| Pricing / cost | `$0` OSS (`GPL-3.0`) | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license fee, but large RAM-backed hosts, `GPL-3.0` legal review costs, and Typesense Cloud fees add significant overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend developer:** Wants instant typo-tolerant search-as-you-type APIs with minimal configuration.
* **Product engineer:** Wants combined fuzzy keyword and vector search without tuning Lucene XML.
* **Security operator:** Wants strict scoped-API-key isolation (`CVE-2026-47225`), DoS protection (`CVE-2026-47216`), and permissive licensing.
* **Switching costs and lock-in:** Low for source documents; moderate for custom synonym sets, scoped API keys, and frontend search SDK integrations.

---

## STRIDE Threat Model

| Category | Risk in Typesense (`v30.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Scoped API key confusion | Disqualified; use `srx-policy` + `srx-vault` |
| **Tampering** | Copyleft contamination if copied | Block `GPL-3.0` code/deps in `cargo xtask` checks |
| **Repudiation** | Unaudited `/multi_search` requests | Audit external queries in `srx-telemetry` |
| **Information Disclosure** | Cache leak across scoped keys (`CVE-2026-47225`) | Route to `srx-index` or patched `Apache-2.0` search |
| **Denial of Service** | Unauth `/multi_search` DoS (`CVE-2026-47216`) | Reject unauthenticated search endpoints |
| **Elevation of Privilege** | Cross-tenant cached result exposure | Isolate tenant search contexts strictly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `GPL-3.0` linkage enters `Apache-2.0` repo | High | Low | License compliance breach | Cargo license audit | Remove dependency; use `srx-index` / `Solr` |
| `/multi_search` unauth DoS (`CVE-2026-47216`) | High | Medium | Search outage | Advisory version check | Firewall endpoint or migrate to `OpenSearch` |
| Scoped API key cache leak (`CVE-2026-47225`) | Medium | Medium | Cross-tenant data leak | Cache/key scope test | Disable shared caching or rotate keys |
| In-memory RAM exhaustion on corpus growth | Medium | High | Process OOM crash | Host RAM monitoring | Switch to disk-backed `Apache-2.0` engine |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Web/SaaS developers replacing Algolia or heavy Elasticsearch clusters for site/product search. |
| **Positioning & Messaging** | Markets "Open Source alternative to Algolia + Pinecone" (`typesense.org`). |
| **Distribution & Acquisition Channels** | Distributed via `typesense/typesense` (`27,294` stars), Docker, Linux packages, and Typesense Cloud. |
| **Pricing, Packaging & Monetization** | Free `GPL-3.0` OSS (`$0`); Typesense Cloud commercial pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Instant typo-tolerant developer DX drives fast self-hosted trials and cloud upgrades. |
| **Ecosystem, Partnerships & Moats** | Huge star base (`27,294`), clean REST API, and turnkey search-as-you-type ergonomics. |
| **Retention, Expansion & Risks** | Frontend client bindings retain apps; `GPL-3.0` copyleft and RAM costs limit enterprise embedding. |

### Sharbh Counter-GTM Playbook

* **Permissive `Apache-2.0` default:** Deliver local typo-tolerant code/doc search inside `srx-index` with zero `GPL-3.0` copyleft burden (`ADR-0008`).
* **Tenant-isolated caching:** Never share cache keys across differently scoped tokens (`CVE-2026-47225`).
* **Clean external routing:** Point distributed search workloads strictly to `Apache-2.0` engines (`OpenSearch`, `Apache Solr`, `Vespa`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Typesense Effective Today

* Demonstrates strong developer demand for fast, zero-JVM, typo-tolerant hybrid search (`27,294` stars, `v30.2`).

### 2. How Sharbh Outperforms or Uses It

* **Hard license exclusion:** Marks Typesense **`Disqualified`** under Sharbh's `Apache-2.0` clean-room policy with zero code, prompt, or runtime linkage (`ADR-0008`).
* **Pure-Rust local alternative:** Ships `srx-index` for fast, low-memory local search without `GPL-3.0` obligations.
* **Permissive external targets:** Routes distributed search to `Apache-2.0` `OpenSearch`, `Apache Solr`, or `Vespa`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Copyleft **`GPL-3.0`** licensing inside core developer infrastructure.
* Shared search cache entries failing to isolate scoped API keys (`CVE-2026-47225`).
* Unauthenticated `/multi_search` denial-of-service exposure (`CVE-2026-47216`).

---

## Primary Sources

* [typesense/typesense Repository (GPL-3.0)](https://github.com/typesense/typesense)
* [Typesense Official Site](https://typesense.org)
* [Typesense `v30.2` Release Notes](https://github.com/typesense/typesense/releases/tag/v30.2)
* [Typesense Root `LICENSE.txt` (`GPL-3.0`)](https://github.com/typesense/typesense/blob/v31/LICENSE.txt)
* [GHSA-fpx5-8c99-247j (`CVE-2026-47216` `/multi_search` DoS)](https://github.com/typesense/typesense/security/advisories/GHSA-fpx5-8c99-247j)
* [GHSA-97x4-gm45-jpcw (`CVE-2026-47225` Scoped API Key Cache Leak)](https://github.com/typesense/typesense/security/advisories/GHSA-97x4-gm45-jpcw)

---

## Cross-References

* [Apache Solr Dossier](../solr/README.md)
* [Vespa Dossier](../vespa/README.md)
* [OpenSearch Dossier](../opensearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
