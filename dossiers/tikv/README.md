# TiKV

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [tikv/tikv](https://github.com/tikv/tikv) *(`tikv.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Rust** distributed transactional key-value database (`src/`, `components/`, `cmd/`, `fuzz/`, `metrics/`, `security/`, `etc/`, `doc/`, `tests/`, `scripts/`, `patches/`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `clippy.toml`, `rust-toolchain.toml`, `Dockerfile.FIPS`, `AGENTS.md`, `CLAUDE.md`, `SECURITY.md`, `PERFORMANCE_CRITICAL_PATH.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **TiKV** (`tikv/tikv`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tikv/tikv` | SPDX `Apache-2.0` | release `v8.5.8` | stars `17,009` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `tikv-server`, `tikv-ctl`, and admin tools built from `cmd/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless distributed KV storage cluster. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `clippy.toml`, and `rust-toolchain.toml`. |
| **Web** | None | Exposes gRPC/KV APIs and Prometheus metrics (`metrics/`); dashboards run externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `pingcap/tikv` redirects on GitHub to `tikv/tikv`.
* **Verified repository scale:** `17,009` stars, `2,391` forks, and `1,554` open issues on `tikv/tikv`.
* **FIPS packaging:** Root ships `Dockerfile.FIPS` alongside standard `Dockerfile` and `Dockerfile.test`.
* **Maintenance branches:** Ships `v8.5.8` (`2026-08-27`) and LTS `v7.5.8` (`2026-09-17`).

---

## Core Concepts and Technical Mechanisms

* **Core Raft/RocksDB server (`src/`, `cmd/`):** Implements strongly consistent distributed transactional KV storage using Multi-Raft groups and RocksDB engines.
* **Modular Rust crates (`components/`):** Decomposes coprocessor, RaftStore, encryption, backup, CDC, and resource control into focused workspace crates.
* **Security & FIPS support (`security/`, `Dockerfile.FIPS`, `SECURITY.md`):** Adds mTLS, role checks, and encryption-at-rest primitives for regulated clusters.
* **Fuzzing harness (`fuzz/`):** Continuously tests parsers, coprocessor expressions, and serialization boundaries for memory/panic safety.
* **Telemetry & observability (`metrics/`):** Exports Prometheus counters and latency histograms across Raft and storage threads.
* **Dependency & license policy (`deny.toml`, `Cargo.toml`, `Cargo.lock`, `patches/`):** Mirrors Sharbh's own Rust dependency governance discipline.
* **Performance guide (`PERFORMANCE_CRITICAL_PATH.md`):** Documents hot-path locking, scheduling, and IO considerations for contributors.
* **Config templates (`etc/`, `docker-compose.yml`, `docker-compose.README.md`):** Supplies reference single-host and multi-node topologies.
* **Integration & unit tests (`tests/`, `scripts/`, `ci-build/`):** Drives failover, split-brain, and snapshot-recovery verification.
* **Agent instructions (`AGENTS.md`, `CLAUDE.md`, `CODE_COMMENT_STYLE.md`, `OWNERS`):** Guides automated and human Rust contributions.
* **Why Sharbh uses it as Interop:** Sharbh never embeds distributed Multi-Raft cluster storage inside `srxd`; it connects externally via `srx-policy`-gated gRPC clients with mTLS/FIPS cert rotation in `srx-vault` and encryption-at-rest checks inside `srx-verify` (`ADR-0008`).

```mermaid
flowchart LR
    Client["Sharbh / srx-policy gRPC"] --> TiKV["tikv-server (Multi-Raft)"]
    PD["Placement Driver (PD)"] --> TiKV
    TiKV --> Comp["components/ (RocksDB / Coproc / CDC)"]
    Vault["srx-vault mTLS Certs"] --> TiKV
    Verify["srx-verify Encryption Audit"] --> TiKV
```

---

## Release Notes and Feature Evolution

* **`v8.5.8` (`2026-08-27`, pushed `2026-12-25`, `17,009` stars, `Apache-2.0`):** Latest patch release in the `8.5.x` line for distributed transactional KV storage.
* **`v7.5.8` (`2026-09-17`):** Parallel LTS maintenance release supporting long-lived clusters.
* **`v8.5.7` (`2026-07-09`):** Preceding patch release in the `8.5.x` series.

---

## Application Settings, Keybindings, and Configuration Schema

* **Cargo & lint config:** `Cargo.toml`, `Cargo.lock`, `deny.toml`, `clippy.toml`, `rustfmt.toml`, and `rust-toolchain.toml`.
* **Server configuration:** TOML templates inside `etc/` controlling RaftStore threads, RocksDB compaction, encryption-at-rest, and mTLS certs.
* **Trust scope:** Require mTLS between clients, TiKV, and Placement Driver (PD); rotate keys via `srx-vault`.
* **Keybindings:** None; headless gRPC storage engine.

---

## Developer Workflow Analysis

1. **Deploy cluster externally:** Launch PD and TiKV nodes with `etc/` configs, mTLS, and encryption-at-rest enabled.
2. **Audit supply chain:** Check `deny.toml` and `Dockerfile.FIPS` baseline when targeting regulated environments.
3. **Rotate certs & keys:** Manage PD/TiKV TLS certificates and master encryption keys via `srx-vault`.
4. **Access read-only from Sharbh:** Call external KV/coprocessor gRPC endpoints through `srx-policy` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,009` stars, `2,391` forks, and `1,554` open issues on `tikv/tikv` (`Apache-2.0`).
* **P99 Raft write latency and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md`, CNCF security announcements, and NVD for current CVEs (no CVEs invented).
* **Cluster auth & encryption:** Unencrypted Raft traffic or missing PD/TiKV mTLS exposes all stored tenant keys across private networks.
* **User pain points:** Heavy operational footprint (requires PD + RocksDB tuning), `1,554` open issues, and dual `v7.5.x`/`v8.5.x` upgrade planning.

---

## Architectural Trade-offs and Limitations

* **Battle-tested Rust Multi-Raft KV vs. cluster ops weight:** Pure-Rust `Apache-2.0` transactional KV scales massively with `TiDB`, yet requires external PD coordination and careful RocksDB compaction tuning.
* **External storage target:** Sharbh keeps TiKV strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated `Apache-2.0` Rust KV store (`17,009` stars, `v8.5.8`). | Requires Placement Driver (PD) and multi-node RocksDB operations. |
| Ships `Dockerfile.FIPS`, `fuzz/`, `deny.toml`, and strong `components/` modularity. | Large `1,554` open-issue backlog and steep compaction/latency tuning curve. |

| Opportunities | Threats |
| :--- | :--- |
| Pure `Apache-2.0` Rust alternative to split-license `YugabyteDB`. | `FoundationDB` (`16,978` stars) competes for transactional KV workloads. |
| Aligns cleanly with Sharbh's Rust tooling and `deny.toml` culture. | Misconfigured mTLS or key rotation weakens distributed data protection. |

* **Strategic takeaway:** Prefer TiKV (`Apache-2.0` Rust) over `Disqualified` `YugabyteDB` for external distributed KV storage, enforcing mTLS, encryption-at-rest, and `srx-vault` cert rotation.

---

## Competitive Positioning and TCO

| Dimension | TiKV (`v8.5.8`) | FoundationDB (`7.4.11`) | YugabyteDB (`v2024.2.12.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Split `Apache-2.0` / `Polyform` | Clean-room `Apache-2.0` core |
| Primary focus | Multi-Raft Rust KV | Deterministic C++ KV | Distributed SQL + YBA | Multi-surface Rust ADE |
| Runtime | Rust + RocksDB | C++ / Flow | C++ / PG / Java / Scala | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | Core `$0` / YBA paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund dedicated PD/TiKV NVMe clusters, backup storage, and ongoing `v7.5`/`v8.5` upgrade engineering.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Storage systems engineer:** Wants strongly consistent horizontal KV storage written in Rust under `Apache-2.0`.
* **Backend developer:** Wants ACID distributed transactions backing `TiDB` or raw gRPC KV services.
* **Security operator:** Wants FIPS-ready containers (`Dockerfile.FIPS`), mTLS, and verified encryption-at-rest.
* **Switching costs and lock-in:** Low for standard KV semantics; moderate to high for custom coprocessor logic, CDC sinks, and `TiDB` operational runbooks.

---

## STRIDE Threat Model

| Category | Risk in TiKV (`v8.5.8`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Missing mTLS between client, PD, and TiKV | Require mutual TLS; rotate certs via `srx-vault` |
| **Tampering** | Compromised backup or unencrypted SST files | Enable encryption-at-rest and verify checksums |
| **Repudiation** | Unaudited `tikv-ctl` admin mutations | Record admin operations in `srx-telemetry` |
| **Information Disclosure** | Exposed Prometheus/status ports or raw keys | Isolate metrics ports; encrypt stored volumes |
| **Denial of Service** | Hot-region Raft leader overload or compaction stall | Rate-limit client calls via `srx-policy` |
| **Elevation of Privilege** | Overbroad PD/gRPC admin credentials | Separate read-only KV and admin certs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing mTLS exposes KV cluster | Critical | Medium | Full database read/write leak | TLS config audit | Enforce mTLS + rotate certs in `srx-vault` |
| Encryption master-key loss | Critical | Low | Permanent unreadable SST data | Key backup check | Restore KMS/vault key escrow |
| Hot-region write amplification | Medium | High | Elevated P99 latency | `metrics/` region heat | Split hot regions / tune flow control |
| Upgrade mismatch (`v7.5` vs. `v8.5`) | Medium | Medium | Rolling upgrade stall | Staging compatibility test | Follow upstream upgrade matrix |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Infrastructure teams building distributed SQL (`TiDB`), metadata stores, or cloud-native KV backends. |
| **Positioning & Messaging** | Markets "Distributed transactional key-value database" under CNCF (`tikv.org`). |
| **Distribution & Acquisition Channels** | Distributed via CNCF, `tikv/tikv` (`17,009` stars), Docker/FIPS images, and PingCAP. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); PingCAP managed cloud pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Powers `TiDB` open-source adoption while CNCF credibility wins standalone KV buyers. |
| **Ecosystem, Partnerships & Moats** | CNCF graduation, pure-Rust safety, and `Dockerfile.FIPS` enterprise readiness. |
| **Retention, Expansion & Risks** | Stateful PB-scale clusters retain orgs; `FoundationDB` and managed KV compete on simplicity. |

### Sharbh Counter-GTM Playbook

* **Zero embedded cluster daemon:** Keep `srxd` pure Rust and lightweight while calling TiKV strictly externally (`ADR-0008`).
* **Shared Rust discipline:** Mirror TiKV's `deny.toml`, `fuzz/`, and `Apache-2.0` rigor inside Sharbh crates.
* **Vaulted mTLS defaults:** Broker PD/TiKV TLS identities through `srx-vault`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes TiKV Effective Today

* Delivers CNCF-graduated `Apache-2.0` Multi-Raft transactional KV storage in Rust (`17,009` stars, `v8.5.8`) with `Dockerfile.FIPS` and `fuzz/`.

### 2. How Sharbh Outperforms or Uses It

* **External KV interop:** Connects via `srx-policy`-gated gRPC clients with mTLS and cert rotation from `srx-vault` (`ADR-0008`).
* **Security baseline audit:** Verifies encryption-at-rest and private status/PD ports inside `srx-verify`.
* **Light local state:** Avoids bundling PD/RocksDB distributed clusters inside local ADE binaries.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring multi-node PD and RocksDB cluster administration for local developer state.
* Leaving internal KV, Raft, or metrics ports accessible without strict mTLS.
* Long-lived static disk-encryption master keys outside a managed vault.

---

## Primary Sources

* [tikv/tikv Repository (Apache-2.0)](https://github.com/tikv/tikv)
* [TiKV Official Site](https://tikv.org)
* [TiKV `v8.5.8` Release Notes](https://github.com/tikv/tikv/releases/tag/v8.5.8)
* [TiKV `SECURITY.md`](https://github.com/tikv/tikv/blob/master/SECURITY.md)
* [TiKV `deny.toml`](https://github.com/tikv/tikv/blob/master/deny.toml)

---

## Cross-References

* [TiDB Dossier](../tidb/README.md)
* [FoundationDB Dossier](../foundationdb/README.md)
* [YugabyteDB Dossier](../yugabytedb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
