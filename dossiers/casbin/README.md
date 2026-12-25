# Apache Casbin

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/casbin](https://github.com/apache/casbin) *(`casbin.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (ASF Incubating; `LICENSE`, `NOTICE`, `DISCLAIMER`, `.asf.yaml`)
* **Language / Stack:** **Go** authorization library (`model/`, `persist/`, `rbac/`, `effector/`, `config/`, `conformance/`, `constant/`, `detector/`, `errors/`, `examples/`, `log/`, `util/`, `enforcer.go`, `enforcer_cached.go`, `enforcer_synced.go`, `enforcer_distributed.go`, `enforcer_transactional.go`, `enforcer_pool.go`, `matcher_index.go`, `policy_index.go`, `transaction.go`, `evidence.go`, `diff.go`, `ai_api.go`, `store_version.go`, `go.mod`, `go.sum`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Casbin** (`apache/casbin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/casbin` | SPDX `Apache-2.0` | release `v3.12.0` | stars `20,568` | pushed `2026-12-15` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Embedded Go library rather than a standalone server binary. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Library embedded directly inside host applications. |
| **IDE** | Partial | Ships `examples/`, `conformance/`, and `CITATION.cff` for developer integration. |
| **Web** | None | No bundled web console inside the Go library repository. |
| **Mobile** | None | Go library package only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `casbin/casbin` redirects on GitHub to `apache/casbin`.
* **Verified repository scale:** `20,568` stars, `1,777` forks, and `33` open issues on `apache/casbin` (`master` branch).
* **ASF Incubating governance:** Root includes `.asf.yaml`, `.rat-excludes`, `DISCLAIMER`, `NOTICE`, `RELEASING.md`, and `SECURITY.md`.
* **Release cadence:** Latest `v3.12.0` (`Apache Casbin for Go 3.12.0 (Incubating)`, `2026-12-13`), preceded by `v3.11.0` (`2026-08-20`) and `v3.11.0-snapshot.7` (`2026-06-23`).

---

## Core Concepts and Technical Mechanisms

* **Core enforcer family (`enforcer.go`, `enforcer_context.go`, `enforcer_interface.go`):** Evaluates access requests against loaded policy models and rules.
* **Cached and concurrent enforcers (`enforcer_cached.go`, `enforcer_synced.go`, `enforcer_cached_synced.go`, `enforcer_pool.go`):** Adds decision caching, mutex synchronization, and enforcer pooling.
* **Distributed and transactional enforcers (`enforcer_distributed.go`, `enforcer_transactional.go`):** Coordinates policy updates across replicas and transactional buffers.
* **Transaction subsystem (`transaction.go`, `transaction_buffer.go`, `transaction_commit.go`, `transaction_conflict.go`):** Buffers rule mutations with commit and conflict handling.
* **Model and metamodel layer (`model/`, `config/`, `constant/`, `typed_name.go`):** Loads ACL, RBAC, ABAC, BLP, Biba, LBAC, OrBAC, and PBAC configurations (`abac_test.go`, `blp_test.go`, `biba_test.go`, `lbac_test.go`, `orbac_test.go`, `pbac_test.go`).
* **Effector and RBAC packages (`effector/`, `rbac/`, `rbac_api.go`, `rbac_api_with_domains.go`):** Combines match results and resolves role inheritance with domains.
* **Persistence and versioning (`persist/`, `store_version.go`):** Defines storage adapter interfaces and policy store version tracking.
* **Indexing layers (`matcher_index.go`, `policy_index.go`):** Accelerates matcher and policy lookup over large rule sets.
* **Audit, diff, and detection helpers (`evidence.go`, `diff.go`, `detector/`, `errors/`, `log/`):** Generates policy diffs, decision evidence, and conflict detection.
* **Conformance and AI API (`conformance/`, `ai_api.go`, `examples/`):** Tests model conformance and exposes `ai_api.go` helpers inside the Go module.
* **Why Sharbh uses it as Interop:** Sharbh evaluates native local policy in pure Rust with **`cedar-policy`** (`srx-policy`). It interops with existing `Apache Casbin` models and policy files inside user repositories without embedding a Go runtime (`ADR-0008`).

```mermaid
flowchart LR
    Repo["User Repo (Casbin Models / Policies)"] --> Adapter["Sharbh Interop Parser / External Service"]
    App["Sharbh / srx-policy (Cedar Local)"] --> Core["enforcer.go (ACL / RBAC / ABAC)"]
    Adapter --> Core
    Core --> Model["model/ + matcher_index.go + policy_index.go"]
    Core --> Effect["effector/ + rbac/"]
    Core --> Persist["persist/ + transaction.go"]
    Core --> Ev["evidence.go + diff.go"]
```

---

## Release Notes and Feature Evolution

* **`v3.12.0` (`2026-12-13`, pushed `2026-12-15`, `20,568` stars, `Apache-2.0`):** `Apache Casbin for Go 3.12.0 (Incubating)` latest stable release.
* **`v3.11.0` (`2026-08-20`):** Prior stable incubating release on the `3.x` branch.
* **`v3.11.0-snapshot.7` (`2026-06-23`):** Snapshot build preceding `v3.11.0`.
* **ASF migration signal:** Repository moved from `casbin/casbin` to `apache/casbin` under ASF Incubator governance (`DISCLAIMER`, `.asf.yaml`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `config/`, `model/`, `examples/`, `.asf.yaml`, `.rat-excludes`, `.golangci.yml`, `Makefile`, and `go.mod`.
* **Security controls:** Validate custom matcher expressions strictly before loading untrusted models, verify `store_version.go` updates, and keep Sharbh local defaults fail-closed via `cedar-policy`.
* **Keybindings:** None; embedded Go authorization library.

---

## Developer Workflow Analysis

1. **Keep local AuthZ in Rust:** Author native Sharbh agent rules with `cedar-policy` inside `srx-policy` (`ADR-0008`).
2. **Audit existing Casbin repos:** Inspect `model/`, `persist/`, and `policy_index.go` usage in Go user repositories before refactoring policies.
3. **Validate policy diffs:** Use `diff.go`, `evidence.go`, and `detector/` outputs when reviewing external Casbin policy changes.
4. **Track ASF Incubating pins:** Verify `apache/casbin` (`v3.12.0+`) coordinates and update old `casbin/casbin` references inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `20,568` stars, `1,777` forks, and `33` open issues on `apache/casbin` (`Apache-2.0`).
* **Enforcer check latency and memory footprint:** `Unmeasured` inside the Sharbh benchmark harness.
* **Index speedup (`matcher_index.go`, `policy_index.go`):** `Unmeasured` in Sharbh tests.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, ASF security announcements, and NVD for current CVEs (no CVEs invented).
* **Expression-eval surface:** Overly permissive or untrusted model matchers can cause unexpected allow outcomes or high evaluation cost.
* **Distributed sync drift:** Multi-node deployments using `enforcer_distributed.go` risk stale policies if watcher updates lag or drop.
* **User pain points:** Dynamic string matchers lack the static schema typing of Cedar, and ASF incubating migration changed repository paths (`casbin/casbin` -> `apache/casbin`).

---

## Architectural Trade-offs and Limitations

* **Broad metamodel flexibility vs. static analyzability:** Supporting ACL, RBAC, ABAC, BLP, Biba, LBAC, OrBAC, and PBAC in one library trades away strict typed formal analysis.
* **Go library vs. pure-Rust policy engine:** Sharbh cannot link Go directly into `srxd`; it keeps `cedar-policy` native and treats Apache Casbin as an `Interop` ecosystem target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` ASF Incubating project (`20,568` stars, `33` issues). | Dynamic string matchers reduce compile-time type safety. |
| Rich enforcer variants (cached, synced, distributed, transactional) and `evidence.go`. | Embedded Go library; not directly linkable inside pure-Rust `srxd`. |

| Opportunities | Threats |
| :--- | :--- |
| High install base creates clear interop value for repo audits and migrations. | Typed policy engines (`Cedar`) and Zanzibar systems (`OpenFGA`, `SpiceDB`) compete. |
| Built-in `diff.go` and `detector/` align with automated policy review. | Untrusted repo models risk permissive matchers or sync drift. |

* **Strategic takeaway:** Keep local Sharbh policy inside pure-Rust `cedar-policy` (`srx-policy`), and interop with `apache/casbin` models found in external Go repositories.

---

## Competitive Positioning and TCO

| Dimension | Apache Casbin (`v3.12.0`) | OpenFGA (`v1.23.1`) | SpiceDB (`v1.58.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` (ASF) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Embedded PERM AuthZ lib | Zanzibar ReBAC engine | Zanzibar ReBAC database | Multi-surface Rust ADE |
| Runtime | Go library (in-process) | Go + external DB | Go + external DB | Pure Rust (`cedar-policy`) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Offline / air-gap | Yes (library) | Self-hosted | Self-hosted | Full local-first |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams embed it directly inside Go binaries and fund optional external policy store adapters.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Go backend developer:** Wants an in-process authorization library covering ACL, RBAC, and ABAC without operating a separate server.
* **Platform engineer:** Wants transactional policy updates (`transaction.go`), caching (`enforcer_cached.go`), and conflict checks (`detector/`).
* **Security operator:** Wants policy diffs (`diff.go`), decision evidence (`evidence.go`), and ASF license hygiene (`.rat-excludes`, `NOTICE`).
* **Switching costs and lock-in:** Moderate for apps with large custom matcher configs and persistence adapters; migrating to `cedar-policy` requires translating untyped matchers into typed schemas.

---

## STRIDE Threat Model

| Category | Risk in Apache Casbin (`v3.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Caller attributes trusted without verification | Verify identity before calling `srx-policy` |
| **Tampering** | Untrusted repository modifies policy model files | Never let untrusted repo configs weaken Sharbh security |
| **Repudiation** | Policy edits lack signed change history | Record policy changes inside `srx-telemetry` |
| **Information Disclosure** | Error messages or diffs leak sensitive rules | Redact secrets and restrict diff visibility |
| **Denial of Service** | Unindexed or expensive matcher evaluation | Apply bounds and fail-closed timeouts |
| **Elevation of Privilege** | Permissive wildcard or faulty RBAC domain rule | Keep agent capability policy inside typed `cedar-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Overbroad matcher rule | Critical | Medium | Unintended allow decisions across routes | `detector/` and `conformance/` tests | Revert policy diff via `store_version.go` |
| Stale distributed cache | High | Medium | Revoked access remains allowed briefly | Watcher lag and version mismatch alerts | Invalidate cache and resync adapter |
| Transaction conflict on write | Medium | Low | Partial or rejected policy update | `transaction_conflict.go` error | Retry mutation cleanly against latest version |
| Old module path confusion | Low | Medium | Missed security updates on `casbin/casbin` | `srx-verify` dependency check | Update remote references to `apache/casbin` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Go and polyglot application teams needing embedded ACL, RBAC, or ABAC without running a server. |
| **Positioning & Messaging** | Markets "Apache Casbin: an authorization library that supports access control models like ACL, RBAC, ABAC." |
| **Distribution & Acquisition Channels** | Distributed via `apache/casbin` (`20,568` stars), `casbin.apache.org`, and Go modules. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` ASF Incubating OSS (`$0`); no proprietary paywall inside the Go library repo. |
| **Sales Motion & Adoption Loop** | Low-friction library import and wide model examples drive broad grassroots adoption. |
| **Ecosystem, Partnerships & Moats** | Large star base (`20,568`), ASF Incubator governance, and broad model coverage (`conformance/`). |
| **Retention, Expansion & Risks** | Policy files retain teams; typed engines (`Cedar`) and ReBAC servers (`OpenFGA`, `SpiceDB`) compete. |

### Sharbh Counter-GTM Playbook

* **Typed Rust policy:** Run `cedar-policy` natively in `srx-policy` (`ADR-0008`) for static analysis and fail-closed defaults.
* **Zero Go runtime coupling:** Interop with Casbin configs found in user repositories without embedding a Go daemon in `srxd`.
* **ASF redirect hygiene:** Flag legacy `casbin/casbin` references inside `srx-verify` and point teams to `apache/casbin`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Casbin Effective Today

* Offers a mature `Apache-2.0` ASF Incubating Go library (`20,568` stars, `v3.12.0`) covering ACL/RBAC/ABAC/PBAC with caching, transactions, diffs, and evidence helpers.

### 2. How Sharbh Outperforms or Uses It

* **Optional ecosystem interop:** Analyzes or calls external `apache/casbin` setups when user repositories rely on them (`ADR-0008`).
* **Strongly typed local AuthZ:** Runs `cedar-policy` inside pure-Rust `srx-policy` with zero Go runtime overhead.
* **Fail-closed repo boundary:** Never lets untrusted repository policy files weaken Sharbh's own sandbox rules (`srx-verify`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Untyped dynamic string matchers that hide privilege bugs until runtime.
* Cache staleness windows across distributed enforcers without strict fail-closed bounds.
* Mixing policy model logic with untrusted repository configuration files.

---

## Primary Sources

* [apache/casbin Repository (Apache-2.0)](https://github.com/apache/casbin)
* [Apache Casbin Official Site](https://casbin.apache.org/)
* [Apache Casbin `v3.12.0` Release Notes](https://github.com/apache/casbin/releases/tag/v3.12.0)
* [Apache Casbin `SECURITY.md`](https://github.com/apache/casbin/blob/master/SECURITY.md)
* [Apache Casbin `DISCLAIMER`](https://github.com/apache/casbin/blob/master/DISCLAIMER)

---

## Cross-References

* [OpenFGA Dossier](../openfga/README.md)
* [SpiceDB Dossier](../spicedb/README.md)
* [Ory Keto Dossier](../keto/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
