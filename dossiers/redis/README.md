# Redis

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [redis/redis](https://github.com/redis/redis) *(`redis.io`)*
* **Access & License:** **Tri-licensed source-available / copyleft**, **`RSALv2`** / **`SSPL-1.0`** / **`AGPL-3.0`** (`LICENSE.txt`, Redis `8.0+`, plus CLA)
* **Language / Stack:** **C** in-memory data-structure store, cache, streams, and Vector Sets (`.config/`, `.github/`, `deps/`, `docker/`, `modules/`, `scripts/`, `src/`, `tests/`, `tools/`, `utils/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Redis** (`redis/redis`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `redis/redis` | SPDX `NOASSERTION` | release `8.12.2` | stars `78,055` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `redis-server`, `redis-cli`, `redis-sentinel`, and benchmark tools (`src/`, `utils/`). |
| **TUI** | None | Interactive line-oriented `redis-cli` only. |
| **Desktop GUI** | None | Headless C data-structure server. |
| **IDE** | None | No official IDE extension in this repo. |
| **Web** | None | Binary RESP wire protocol only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Tri-license change (`LICENSE.txt`, Redis `8.0+`):** Redis `8.0+` adopts `RSALv2` / `SSPL-1.0` / `AGPL-3.0` under an updated Redis CLA (`7.2` and older stayed `BSD-3-Clause`).
* **Default branch `unstable`:** Repository defaults to `unstable` rather than `main`.
* **`8.12.2` security urgency (`2026-12-08`):** Ships alongside `8.10.5` and `8.8.6` fixing Lua `SCRIPT DEBUG` cross-ACL UAF, Sentinel config injection RCE, revoked-user `MULTI`/`EXEC` execution as `default`, and Vector Sets nested JSON crash.
* **No `antirez/redis` redirect:** `antirez/redis` remains a separate repository and is not a GitHub redirect alias.

---

## Core Concepts and Technical Mechanisms

* **Single-threaded C event loop (`src/`):** Executes strings, hashes, lists, sets, sorted sets, streams, and Vector Sets in memory with AOF/RDB persistence.
* **Excluded tri-license (`LICENSE.txt`):** Grants Redis `8.0+` solely under `RSALv2`, `SSPL-1.0`, or `AGPL-3.0` — all three excluded by Sharbh (`AGENTS.md`).
* **Contributor CLA requirement:** Requires signing the updated Redis Software Grant and CLA (incompatible with Sharbh's DCO-only posture).
* **`SCRIPT DEBUG` cross-ACL UAF (`8.12.2`):** Fixes global I/O binding across ACL users leading to use-after-free.
* **Sentinel config injection RCE (`8.12.2`):** Quotes run IDs and addresses received in hello messages before writing `sentinel.conf`.
* **Revoked-user `MULTI`/`EXEC` escalation (`8.12.2`):** Stops queued/blocked commands from deleted or revoked ACL users executing as `default`.
* **Vector Sets JSON crash (`8.12.2`):** Fixes deeply nested JSON inputs crashing the server in Vector Set queries.
* **Lua UAF RCE (`CVE-2025-49844`, `GHSA-4789-qfc9-5f9q`):** Critical `2025-10-03` advisory covering Lua use-after-free leading to RCE.
* **`RESTORE` and unblock UAF RCE (`CVE-2026-25243`, `CVE-2026-23479`):** High-severity `2026-05-05` advisories covering invalid memory access in `RESTORE` and unblock-client UAF.
* **`XACKDEL` & Lua overflow RCEs (`CVE-2025-62507`, `CVE-2025-46817`, `CVE-2026-23631`):** High/Medium advisories covering stack overflow, integer overflow, and Lua UAF.
* **Why Sharbh disqualifies it:** Sharbh excludes Redis `8.0+` due to its **`RSALv2` / `SSPL-1.0` / `AGPL-3.0`** tri-license and CLA (`ADR-0008`), routing permissive KV `Interop` to `BSD-3-Clause` [Valkey](../valkey/README.md).

```mermaid
flowchart LR
    Red["Redis 8.12.2 (RSALv2 / SSPL-1.0 / AGPL-3.0)"] --> CLA["Non-OSI Tri-License + CLA"]
    CLA --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-policy (Apache-2.0 Boundary)"] --> Valkey["Valkey (BSD-3-Clause)"]
```

---

## Release Notes and Feature Evolution

* **`8.12.2` (`2026-12-08`, pushed `2026-12-25`, `78,054` stars, `RSALv2`/`SSPL-1.0`/`AGPL-3.0`):** Marked `SECURITY`; fixed `SCRIPT DEBUG` cross-ACL UAF, Sentinel `sentinel.conf` injection RCE, revoked-user `MULTI`/`EXEC` running as `default`, and Vector Sets nested JSON crash.
* **Coordinated security lines (`2026-12-08`):** `8.10.5` and `8.8.6` shipped simultaneously.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifest (`LICENSE.txt`):** Tri-license (`RSALv2` / `SSPL-1.0` / `AGPL-3.0`) for `8.0+`; historical `7.2` remained `BSD-3-Clause`.
* **Repository layout:** `.config/`, `deps/`, `docker/`, `modules/`, `scripts/`, `src/`, `tests/`, `tools/`, `utils/`.
* **Keybindings:** None (documented for exclusion review only).

---

## Developer Workflow Analysis

1. **Enforce strict license exclusion:** Do not copy Redis `8.0+` code, Lua bindings, or modules into Sharbh (`ADR-0008`).
2. **Route permissive KV `Interop` to [Valkey](../valkey/README.md):** Stay inside `BSD-3-Clause` with RESP compatibility.
3. **Never fall back to `default` on revoked auth:** Learn from `8.12.2` — reject queued commands strictly when a caller's auth is revoked.
4. **Eliminate C UAF/overflow classes with Rust:** Mirror lessons from `CVE-2025-49844` and `CVE-2026-25243` by using safe Rust parsers.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `78,054` stars on `redis/redis` (`RSALv2`/`SSPL-1.0`/`AGPL-3.0`), release `8.12.2`.
* **Ops/sec and memory overhead:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2025-49844` / `GHSA-4789-qfc9-5f9q` (Critical, `2025-10-03`):** Lua use-after-free leading to RCE.
* **`CVE-2026-25243` / `GHSA-c8h9-259x-jff4` (High, `2026-05-05`):** Invalid memory access in `RESTORE` command leading to RCE.
* **`CVE-2026-23479` / `GHSA-93m2-935m-8rj3` (High, `2026-05-05`):** Use-after-free in unblock client flow leading to RCE.
* **`CVE-2025-62507` / `GHSA-jhjx-x4cf-4vm8` (High, `2025-11-02`):** `XACKDEL` stack overflow and potential RCE.
* **`CVE-2025-46817` / `GHSA-m8fj-85cg-7vhp` (High, `2025-10-03`):** Lua library integer overflow and potential RCE.
* **`CVE-2026-23631` / `GHSA-8ghh-qpmp-7826` (Medium, `2026-05-05`):** Lua use-after-free leading to RCE.
* **User pain points:** Severe licensing whiplash (`BSD-3-Clause` -> `RSALv2`/`SSPL-1.0` -> tri-license with `AGPL-3.0`), CLA requirement, and steady stream of C/Lua RCE advisories.

---

## Architectural Trade-offs and Limitations

* **Iconic in-memory speed vs. toxic license and C memory risks:** Unmatched historical mindshare (`78,054` stars), yet tri-licenses `8.0+` under three Sharbh-excluded licenses while suffering repeated C/Lua memory-corruption RCEs.
* **Clean permissive successor:** [Valkey](../valkey/README.md) keeps the Linux Foundation ecosystem under `BSD-3-Clause`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dominant in-memory KV ecosystem (`78,054` stars, `8.12.2`) with Vector Sets and rich data types. | **Tri-license `RSALv2`/`SSPL-1.0`/`AGPL-3.0` + CLA** disqualifies Redis `8.0+` from Sharbh. |
| Fast security patch cadence (`8.12.2`, `8.10.5`, `8.8.6` on `2026-12-08`). | Recurring Critical/High C & Lua UAF/overflow RCEs (`CVE-2025-49844`, `CVE-2026-25243`). |

| Opportunities | Threats |
| :--- | :--- |
| Public RESP protocol concepts inform clean-room caching tests. | `BSD-3-Clause` [Valkey](../valkey/README.md) rapidly replaces Redis across distros and clouds. |
| Enterprise Redis Cloud keeps large installed base. | Licensing churn and Lua/C RCE volume accelerate migrations off Redis `8.x`. |

* **Strategic takeaway:** Keep Redis `8.0+` strictly `Disqualified` under `RSALv2`/`SSPL-1.0`/`AGPL-3.0`, routing permissive KV `Interop` to `BSD-3-Clause` [Valkey](../valkey/README.md).

---

## Competitive Positioning and TCO

| Dimension | Redis (`8.12.2`) | Valkey (`Interop`) | Dragonfly (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `RSALv2`/`SSPL`/`AGPL` (`Disqualified`) | `BSD-3-Clause` | `BSL-1.1` (check tier) | Clean-room `Apache-2.0` core |
| Contributor policy | CLA required | DCO | CLA / check | DCO only |
| Runtime | C + embedded Lua | C | C++ | Pure Rust |
| Pricing / cost | Commercial / restricted | `$0` OSS | `$0` self-host tier | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Legal compliance costs, commercial Redis licensing, and urgent Lua/C RCE patching exceed `BSD-3-Clause` [Valkey](../valkey/README.md).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend engineer:** Wants sub-millisecond in-memory caching, streams, and pub/sub over RESP.
* **Security operator:** Wants zero Lua UAF RCEs (`CVE-2025-49844`) and strict revoked-user ACL teardown (`8.12.2`).
* **Legal and distro team:** Rejects `RSALv2`/`SSPL-1.0`/`AGPL-3.0` tri-licensing and CLA lock-in.
* **Switching costs and lock-in:** Low when swapping to wire-compatible [Valkey](../valkey/README.md); higher for Redis-exclusive modules/Vector Sets. License churn drives rapid migration to [Valkey](../valkey/README.md).

---

## STRIDE Threat Model

| Category | Risk in Redis (`8.12.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Revoked user runs as `default` (`< 8.12.2`) | Ban Redis `8.0+`; fail closed on revocation |
| **Tampering** | Sentinel config injection (`< 8.12.2`) | Never serialize untrusted input into configs |
| **Repudiation** | Unaudited ACL/module changes | Track config changes via Git PRs |
| **Information Disclosure** | `SCRIPT DEBUG` cross-ACL leak | Isolate per-client I/O strictly |
| **Denial of Service** | Nested JSON Vector Sets crash (`< 8.12.2`) | Cap parser recursion depth everywhere |
| **Elevation of Privilege** | Lua/RESTORE/unblock UAF RCEs | Pure-Rust memory safety across `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Lua/RESTORE UAF RCE (`CVE-2025-49844`) | Critical | Medium | Host compromise | Version + CVE scan | Migrate to [Valkey](../valkey/README.md) or patch `8.12.2+` |
| Revoked-user `MULTI`/`EXEC` escalation | High | Low | Privilege escalation | ACL audit | Patch past `2026-12-08` |
| `sentinel.conf` line injection RCE | Critical | Low | Sentinel host takeover | Config integrity check | Quote all serialized fields; patch |
| Tri-license contamination | High | Low | Core license violation | `cargo xtask` check | Remove copied code immediately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Developers and enterprises running real-time caches, session stores, queues, and vector search. |
| **Positioning & Messaging** | Markets "preferred, fastest, and most feature-rich cache, data structure server" (`redis.io`, `8.12.2`). |
| **Distribution & Acquisition Channels** | Distributed via `redis/redis` (`78,054` stars), Redis Cloud, and Redis Software. |
| **Pricing, Packaging & Monetization** | Tri-licensed `8.0+` + paid Redis Cloud/Enterprise (`Undisclosed` exact ARR). |
| **Sales Motion & Adoption Loop** | Historic OSS inertia converting into managed Redis Cloud and enterprise modules. |
| **Ecosystem, Partnerships & Moats** | Massive client-library coverage and RESP protocol ubiquity. |
| **Retention, Expansion & Risks** | Operational familiarity retains some teams; [Valkey](../valkey/README.md) (`BSD-3-Clause`) wins Linux distros and clouds. |

### Sharbh Counter-GTM Playbook

* **Zero CLA, zero tri-license:** Sharbh stays DCO-only under pure `Apache-2.0` (`ADR-0008`).
* **Permissive KV routing:** Direct RESP cache `Interop` strictly to `BSD-3-Clause` [Valkey](../valkey/README.md).
* **Memory-safe Rust posture:** Eliminate C/Lua UAF and Sentinel config-injection bug classes natively.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Redis Effective Today

* Defined the in-memory RESP data-structure ecosystem (`78,054` stars, `8.12.2`) with rich types and Vector Sets.

### 2. How Sharbh Outperforms or Uses It

* **Permissive licensing:** Rejects `RSALv2`, `SSPL-1.0`, `AGPL-3.0`, and Redis's CLA (`srx-policy`, `srxd`, `ADR-0008`).
* **Safe auth revocation:** Never downgrades revoked callers to a `default` identity (`8.12.2`).
* **Clean RESP successor:** Routes optional external caching to `BSD-3-Clause` [Valkey](../valkey/README.md).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Falling back to a `default` user when queued commands run after credential revocation (`8.12.2`).
* Writing unquoted network strings directly into server config files (`sentinel.conf` RCE).
* Embedding unsafe C/Lua scripting runtimes prone to UAF/overflow RCEs (`CVE-2025-49844`, `CVE-2026-25243`).

---

## Primary Sources

* [redis/redis Repository (RSALv2 / SSPL-1.0 / AGPL-3.0)](https://github.com/redis/redis)
* [Redis Official Website](http://redis.io)
* [Redis `8.12.2` Security Release Notes](https://github.com/redis/redis/releases/tag/8.12.2)
* [Redis `LICENSE.txt`](https://github.com/redis/redis/blob/unstable/LICENSE.txt)
* [GHSA-4789-qfc9-5f9q (`CVE-2025-49844`)](https://github.com/redis/redis/security/advisories/GHSA-4789-qfc9-5f9q)
* [GHSA-c8h9-259x-jff4 (`CVE-2026-25243`)](https://github.com/redis/redis/security/advisories/GHSA-c8h9-259x-jff4)
* [GHSA-93m2-935m-8rj3 (`CVE-2026-23479`)](https://github.com/redis/redis/security/advisories/GHSA-93m2-935m-8rj3)
* [GHSA-8ghh-qpmp-7826 (`CVE-2026-23631`)](https://github.com/redis/redis/security/advisories/GHSA-8ghh-qpmp-7826)
* [GHSA-jhjx-x4cf-4vm8 (`CVE-2025-62507`)](https://github.com/redis/redis/security/advisories/GHSA-jhjx-x4cf-4vm8)
* [GHSA-m8fj-85cg-7vhp (`CVE-2025-46817`)](https://github.com/redis/redis/security/advisories/GHSA-m8fj-85cg-7vhp)

---

## Cross-References

* [Valkey Dossier](../valkey/README.md)
* [Dragonfly Dossier](../dragonfly/README.md)
* [TiDB Dossier](../tidb/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [Elasticsearch Dossier](../elasticsearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
