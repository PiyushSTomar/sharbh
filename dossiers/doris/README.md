# Apache Doris

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/doris](https://github.com/apache/doris) *(`doris.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Java** FE + **C++** BE MPP analytical database (`.claude/`, `.github/`, `.idea/`, `be/`, `bin/`, `build-support/`, `cloud/`, `common/`, `conf/`, `contrib/`, `dist/`, `docker/`, `docs/`, `extension/`, `fe/`, `fe_plugins/`, `fs_brokers/`, `gensrc/`, `hooks/`, `pytest/`, `regression-test/`, `samples/`, `task_executor_simulator/`, `thirdparty/`, `tools/`, `ui/`, `webroot/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Doris** (`apache/doris`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/doris` | SPDX `Apache-2.0` | release `4.2.0` | stars `16,355` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | FE/BE launchers, admin scripts, and MySQL-protocol client compatibility (`bin/`, `tools/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless MPP analytical database cluster. |
| **IDE** | None | No official IDE extension (`.idea/` holds repo dev settings only). |
| **Web** | Full | Built-in FE web interface (`ui/`, `webroot/`) for cluster inspection and queries. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `apache/incubator-doris` redirects on GitHub to `apache/doris`.
* **Two active release lines (`2026-12`):** Major release `4.2.0` (`2026-12-14`, changelog `#71737`) alongside maintenance `4.1.6-release` (`2026-12-21`) and `4.1.5-release` (`2026-10-15`).
* **Agent config directory:** Repo root includes `.claude/` alongside `cloud/`, `fe_plugins/`, `task_executor_simulator/`, and `ui/`.
* **GitHub Advisories API:** Returns `[]` on `apache/doris` (ASF publishes advisories via ASF security channels).

---

## Core Concepts and Technical Mechanisms

* **FE / BE MPP architecture (`fe/`, `be/`, `common/`):** Pairs Java Frontend SQL planning and metadata management with C++ Backend vectorized execution engines.
* **Cloud-native compute/storage split (`cloud/`):** Houses disaggregated cloud metadata and object-storage coordination modules directly inside the monorepo.
* **Built-in web UI (`ui/`, `webroot/`):** Ships browser administration and query inspection assets alongside core server binaries.
* **Plugins & extensions (`fe_plugins/`, `extension/`, `fs_brokers/`):** Extends authentication, catalog connectors, and external storage access cleanly outside core `fe/`.
* **Thrift/Protobuf generation (`gensrc/`):** Generates wire contracts connecting Java FE, C++ BE, and cloud metadata services.
* **Simulation & testing (`task_executor_simulator/`, `regression-test/`, `pytest/`):** Tests scheduling behavior and SQL regressions across multi-node topologies.
* **Signed ASF release artifacts (`4.2.0`):** Distributes source and `x64` binary tarballs with `.asc` PGP signatures and `.sha512` checksums on `dist.apache.org`.
* **MySQL wire compatibility:** Serves standard BI, SQL, and driver stacks directly with zero custom client SDK required.
* **Permissive ASF governance:** Carries `Apache-2.0` licensing under Apache Software Foundation oversight, free of single-vendor relicensing risk.
* **Cluster footprint vs. local DuckDB:** Requires FE/BE cluster ops and tuning, whereas Sharbh runs local OLAP queries inside embedded `MIT` [DuckDB](../duckdb/README.md).
* **Why Sharbh uses it as Interop:** Sharbh connects externally over read-only MySQL-wire SQL and checks PGP/SHA-512 pins plus ASF advisories inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    BI["BI / SQL / Agent Client"] --> FE["Doris 4.2.0 FE (Java + UI)"]
    FE --> BE["Doris BE (C++ Vectorized)"]
    BE --> Cloud["cloud Disaggregated Meta + S3"]
    FE --> Dist["dist.apache.org (.asc + .sha512)"]
    FE --> Srx["Sharbh srx-verify Read-Only Audit"]
```

---

## Release Notes and Feature Evolution

* **`4.2.0` (`2026-12-14`, pushed `2026-12-25`, `16,355` stars, `Apache-2.0`):** Latest major release (changelog tracked in `#71737`), shipping signed `.asc` and `.sha512` artifacts on `dist.apache.org`.
* **Maintenance line:** `4.1.6-release` (`2026-12-21`) and `4.1.5-release` (`2026-10-15`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `be/`, `bin/`, `build-support/`, `cloud/`, `common/`, `conf/`, `dist/`, `docker/`, `extension/`, `fe/`, `fe_plugins/`, `fs_brokers/`, `gensrc/`, `regression-test/`, `thirdparty/`, `tools/`, `ui/`, `webroot/`.
* **Configuration surface:** `fe.conf`, `be.conf`, `cloud/` meta-service config, MySQL TLS listener settings, and RBAC SQL grants.
* **Keybindings:** Browser UI shortcuts inside `ui/`.

---

## Developer Workflow Analysis

1. **Verify `.asc` and `.sha512` release artifacts:** Validate `dist.apache.org` downloads before staging `4.2.0` or `4.1.6-release`.
2. **Track ASF security bulletins directly:** Empty GitHub Advisories API does not replace ASF mailing list checks.
3. **Lock down FE `ui/` and internal RPC ports:** Require authentication and private networking for cluster administration.
4. **Query externally from Sharbh:** Keep dual Java/C++ MPP clusters outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,355` stars on `apache/doris` (`Apache-2.0`), latest major release `4.2.0`.
* **Query latency and BE RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/doris` (ASF publishes CVEs through Apache security channels).
* **Native C++ surface (`be/`, `thirdparty/`):** Requires active binary patching and strict network isolation around internal ports.
* **User pain points:** Large monorepo complexity across FE, BE, `cloud/`, and `ui/`, plus overlapping positioning with sibling fork [StarRocks](../starrocks/README.md).

---

## Architectural Trade-offs and Limitations

* **Integrated ASF MPP warehouse vs. cluster ops weight:** Bundling FE, BE, `cloud/`, and `ui/` delivers turnkey real-time analytics under vendor-neutral ASF governance, yet requires significant CPU, RAM, and SRE discipline for production fleets.
* **External DB boundary:** Sharbh never embeds Apache Doris; it connects strictly as an external `Interop` SQL target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Vendor-neutral ASF `Apache-2.0` warehouse (`16,355` stars, `4.2.0`) with signed `.asc`/`.sha512` releases. | Heavy Java FE + C++ BE + `cloud/` operational footprint; empty GitHub GHSA feed. |
| Built-in `ui/`, MySQL wire compatibility, and active `4.1.x`/`4.2.x` maintenance cadence. | Sparse inline GitHub release notes (`#71737` link); large `thirdparty/` native build tree. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` analytics engine complementing [Trino](../trino/README.md) and [StarRocks](../starrocks/README.md). | [StarRocks](../starrocks/README.md) and ClickHouse compete fiercely on overlapping OLAP buyers. |
| PGP/SHA-512 ASF artifacts align smoothly with `srx-verify` supply-chain checks. | Managed serverless SQL platforms cut cluster ops burden for smaller orgs. |

* **Strategic takeaway:** Keep Apache Doris as an external ASF `Apache-2.0` `Interop` analytics target, verifying `.asc`/`.sha512` artifacts and ASF CVE notices inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Apache Doris (`4.2.0`) | StarRocks (`4.2.1`) | Trino (`484`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Governance | Apache Software Foundation | Linux Foundation | Trino Foundation | Apache-2.0 DCO |
| Runtime | Java FE + C++ BE | Java FE + C++ BE | Java JVM | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for FE/BE compute, SSD cache/storage, and ongoing dual-runtime SRE maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants a real-time, MySQL-compatible `Apache-2.0` warehouse supporting both local tables and cloud object stores (`cloud/`).
* **Platform operator:** Wants vendor-neutral ASF governance with signed `.asc`/`.sha512` downloads and a built-in web UI (`ui/`).
* **Security engineer:** Wants clear provenance verification and ASF advisory tracking outside empty GitHub GHSAs.
* **Switching costs and lock-in:** Low for ANSI/MySQL SQL reads, moderate for `fe_plugins/` and storage schemas; operational complexity pushes smaller teams toward [DuckDB](../duckdb/README.md) or SaaS warehouses.

---

## STRIDE Threat Model

| Category | Risk in Apache Doris (`4.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Weak MySQL or `ui/` credentials | Require TLS and strong RBAC externally |
| **Tampering** | Unverified tarball downloads | Check `.asc` PGP + `.sha512` checksums |
| **Repudiation** | Unlogged web/SQL mutations | Export query audit logs externally |
| **Information Disclosure** | Exposed FE `ui/` or `webroot/` | Bind admin interfaces to private networks |
| **Denial of Service** | Unbounded analytical queries | Enforce read-only role quotas & timeouts |
| **Elevation of Privilege** | Unsafe `fe_plugins/` extensions | Restrict custom plugin installation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missed ASF CVE (empty GHSA API) | High | Medium | Unpatched FE/BE exposure | ASF bulletin monitor | Patch `4.2.x` / `4.1.6+` promptly |
| Exposed internal FE/BE RPC port | High | Low | Cluster takeover risk | Network ACL scan | Firewall internal Thrift/HTTP ports |
| Unbounded BE memory query spike | Medium | Medium | Node restart / failed dashboards | Memory alert | Set per-user query memory limits |
| Cloud meta-service outage | High | Low | Stalled DDL and writes | Meta health check | Restore HA `cloud/` quorum nodes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Real-time analytics teams, log/event warehouse operators, and enterprises replacing legacy Hadoop/OLAP stacks. |
| **Positioning & Messaging** | Markets "an easy-to-use, high-performance and unified analytical database" (`doris.apache.org`, `4.2.0`). |
| **Distribution & Acquisition Channels** | Distributed via `dist.apache.org`, `apache/doris` (`16,355` stars), Docker, and VeloDB commercial cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); VeloDB and cloud providers monetize managed Doris (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Strong APAC/enterprise adoption converts self-hosted clusters into managed cloud tiers. |
| **Ecosystem, Partnerships & Moats** | ASF governance, built-in `ui/`, MySQL wire compatibility, and active `4.1.x`/`4.2.x` releases. |
| **Retention, Expansion & Risks** | Production data pipelines retain teams; direct feature overlap with [StarRocks](../starrocks/README.md) splits mindshare. |

### Sharbh Counter-GTM Playbook

* **Verify signed release hashes:** Reuse ASF's `.asc` + `.sha512` discipline inside Sharbh external tool audits (`srx-verify`, `ADR-0008`).
* **Local DuckDB first:** Avoid spinning up FE/BE clusters for workstation-scale SQL queries.
* **Read-only agent access:** Enforce strict read-only accounts and row limits whenever AI agents query external warehouses.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Doris Effective Today

* Combines ASF `Apache-2.0` neutrality, signed `.asc`/`.sha512` releases (`4.2.0`, `16,355` stars), built-in `ui/`, disaggregated `cloud/`, and MySQL wire compatibility.

### 2. How Sharbh Outperforms or Uses It

* **External warehouse interop:** Connects out of process over read-only MySQL-wire SQL while auditing artifact signatures and ASF advisories in `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-cluster local analytics:** Runs local traces and Parquet SQL inside embedded `MIT` [DuckDB](../duckdb/README.md).
* **Pure-Rust ADE core:** Avoids dual Java/C++ server overhead on developer workstations.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring multi-process Java FE + C++ BE + cloud meta clusters for routine local analytics.
* Pointing GitHub releases to issue-thread changelogs instead of self-contained signed notes.
* Shipping empty GitHub Advisories feeds without automated CVE discovery hooks.

---

## Primary Sources

* [apache/doris Repository (Apache-2.0)](https://github.com/apache/doris)
* [Apache Doris Official Site](https://doris.apache.org)
* [Apache Doris `4.2.0` Release](https://github.com/apache/doris/releases/tag/4.2.0)
* [Apache Doris `4.2.0` Changelog Issue `#71737`](https://github.com/apache/doris/issues/71737)

---

## Cross-References

* [StarRocks Dossier](../starrocks/README.md)
* [Trino Dossier](../trino/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
