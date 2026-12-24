# CockroachDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [cockroachdb/cockroach](https://github.com/cockroachdb/cockroach) *(`cockroachlabs.com`)*
* **Access & License:** **Source-available proprietary**, **`CockroachDB Software License`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.2`) + **C/C++** (`c-deps/`) distributed PostgreSQL-compatible SQL database (`.claude/`, `.cursor/`, `.github/`, `.roachdev/`, `.trunk/`, `build/`, `c-deps/`, `cloud/`, `docs/`, `githooks/`, `licenses/`, `monitoring/`, `pkg/`, `scripts/`, `tools/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CockroachDB** (`cockroachdb/cockroach`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cockroachdb/cockroach` | SPDX `NOASSERTION` | release `v26.2.15` | stars `32,745` | pushed `2026-12-17` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cockroach` server and SQL shell binaries (`pkg/`, `build/`). |
| **TUI** | None | Interactive SQL shell only; no full-screen TUI. |
| **Desktop GUI** | None | Headless distributed database server with browser DB Console. |
| **IDE** | Partial | Repository includes `.claude/` and `.cursor/` agent directories; no official IDE extension. |
| **Web** | Full | Built-in DB Console (`monitoring/`, `pkg/`) for cluster health, SQL plans, and storage metrics. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Browser-based DB Console; desktop-oriented UX. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **License-key mandate (`LICENSE`):** `CockroachDB Software License` bars operation outside `Limited Non-Production Use` without a confidential License Key.
* **Mandatory telemetry clause (`LICENSE`):** Requires sending telemetry to Cockroach Labs unless a paid License Key allows disabling it.
* **Technical countermeasures (`LICENSE`):** License explicitly states binaries contain technical countermeasures enforcing key and telemetry compliance.
* **Tag-only GitHub distribution:** GitHub Releases API returns `[]`; upstream publishes git tags (`v26.2.15`) without GitHub Release objects.

---

## Core Concepts and Technical Mechanisms

* **Distributed SQL engine (`pkg/sql/`, `pkg/kv/`):** Implements PostgreSQL wire compatibility over Raft-replicated, serializable MVCC key-value ranges.
* **Pebble storage engine (`c-deps/`):** Uses an LSM-tree storage stack alongside C/C++ build dependencies.
* **Proprietary `CockroachDB Software License` (`LICENSE`):** Restricts derivative works, forbids non-sandbox production use without a confidential License Key, and grants no OSI open-source freedoms.
* **Mandatory telemetry obligation (`LICENSE`):** Prohibits running software without transmitting telemetry unless authorized by a paid License Key.
* **Anti-circumvention countermeasures (`LICENSE`):** Embeds enforcement mechanisms blocking unauthorized operation or telemetry suppression.
* **No GitHub Release metadata:** Releases API returns `[]`; latest visible tag is `v26.2.15` (following `v26.2.14` through `v26.2.8`).
* **Go `1.26.2` dependency baseline (`go.mod`):** Pins `golang.org/x/crypto` `v0.50.0`, `golang.org/x/net` `v0.53.0`, and `golang.org/x/sync` `v0.20.0`.
* **Agentic contributor dirs:** Repository contains `.claude/`, `.cursor/`, `.roachdev/`, and `.trunk/` directories.
* **External security advisory feed:** GitHub Security Advisories returns `[]`; Cockroach Labs tracks security notices externally.
* **Why Sharbh disqualifies it:** Sharbh excludes CockroachDB strictly under the **`CockroachDB Software License`** — confidential keys, mandatory telemetry, and technical countermeasures violate Sharbh's `Apache-2.0` clean-room and offline fail-closed principles (`ADR-0008`).

```mermaid
flowchart LR
    CRDB["CockroachDB v26.2.15 (Proprietary Software License)"] --> Gate["License Key + Telemetry Countermeasures"]
    Gate --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-policy (Offline Fail-Closed)"] --> Alt["TiDB / Vitess / ClickHouse (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v26.2.15` (latest git tag, pushed `2026-12-17`, `32,745` stars, `CockroachDB Software License`):** GitHub Releases API returns `[]`; upstream publishes tags directly (`v26.2.15`, `v26.2.14`, `v26.2.13`, `v26.2.12`, `v26.2.11`, `v26.2.10`, `v26.2.9`, `v26.2.8`) with external changelog docs.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifest (`LICENSE`):** `CockroachDB Software License` (non-OSI, confidential License Key + mandatory telemetry + technical countermeasures).
* **Repository layout:** `.claude/`, `.cursor/`, `.roachdev/`, `.trunk/`, `build/`, `c-deps/`, `cloud/`, `docs/`, `githooks/`, `licenses/`, `monitoring/`, `pkg/`, `scripts/`, `tools/`.
* **Module manifest (`go.mod`):** `github.com/cockroachdb/cockroach`, `go 1.26.2`.
* **Keybindings:** None (documented for exclusion review only).

---

## Developer Workflow Analysis

1. **Enforce strict license block:** Do not copy CockroachDB code, prompts, schemas, or binaries into Sharbh (`ADR-0008`).
2. **Preserve air-gap invariants:** Never ship software that mandates outbound vendor telemetry to operate.
3. **Route distributed SQL `Interop` to `Apache-2.0` peers:** Evaluate [TiDB](../tidb/README.md) or [Vitess](../vitess/README.md) for permissive distributed SQL.
4. **Track PostgreSQL wire concepts clean-room:** Only study public wire specs, never proprietary CockroachDB code.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `32,745` stars on `cockroachdb/cockroach` (`CockroachDB Software License`), latest tag `v26.2.15`.
* **Cluster TPS, latency, and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs; advisories live outside GitHub).
* **Forced telemetry privacy risk (`LICENSE`):** Terms permit collecting and disclosing personal info under Cockroach Labs' Privacy Policy unless a paid key disables telemetry.
* **User pain points:** Non-OSI license re-licensing, mandatory production License Keys, telemetry enforcement, and license-key expiry risks in air-gapped networks.

---

## Architectural Trade-offs and Limitations

* **Resilient geo-distributed SQL vs. restrictive license and telemetry lock-in:** Offers strong Raft/MVCC SQL semantics, yet binds production use to confidential keys, mandatory outbound telemetry, and proprietary license restrictions incompatible with Sharbh.
* **Permissive `Apache-2.0` peers:** [TiDB](../tidb/README.md) and [Vitess](../vitess/README.md) ship permissive distributed SQL without mandatory telemetry keys.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature distributed Raft/MVCC SQL engine (`32,745` stars, `v26.2.15`) with PostgreSQL wire compatibility. | **Source-available proprietary `LICENSE`** disqualifies Sharbh reuse, bundling, and redistribution. |
| Strong survivability semantics and integrated DB Console (`monitoring/`). | Mandates confidential License Keys, outbound telemetry, and embedded anti-circumvention checks. |

| Opportunities | Threats |
| :--- | :--- |
| Study public distributed-SQL wire concepts independently for clean-room design. | License-key and telemetry rules alienate air-gapped, OSS, and sovereign-cloud teams. |
| Teams running CockroachDB externally keep Postgres-wire client portability. | `Apache-2.0` [TiDB](../tidb/README.md), [Vitess](../vitess/README.md), and [ClickHouse](../clickhouse/README.md) avoid license-key friction. |

* **Strategic takeaway:** Keep CockroachDB strictly `Disqualified` due to its proprietary License Key, mandatory telemetry, and anti-circumvention terms.

---

## Competitive Positioning and TCO

| Dimension | CockroachDB (`v26.2.15`) | TiDB (`v8.5.8`) | Vitess (`v24.0.6`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Proprietary Software License (`Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| License key required | Yes (production) | No | No | No |
| Mandatory telemetry | Yes (unless paid key) | No | No | No (offline default) |
| Pricing / cost | Commercial key (`Undisclosed`) | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Paid License Keys, legal license review, and telemetry compliance overhead exceed `Apache-2.0` [TiDB](../tidb/README.md) or [Vitess](../vitess/README.md).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise database architect:** Wants multi-region survivable SQL with familiar Postgres-wire clients.
* **Air-gapped security operator:** Rejects software requiring confidential keys or outbound telemetry countermeasures.
* **Legal and compliance team:** Flags non-OSI `CockroachDB Software License` terms as incompatible with permissive OSS stacks.
* **Switching costs and lock-in:** High once cluster topology, License Keys, and Cockroach-specific SQL extensions deploy; telemetry/key mandates trigger churn toward `Apache-2.0` [TiDB](../tidb/README.md) or [Vitess](../vitess/README.md).

---

## STRIDE Threat Model

| Category | Risk in CockroachDB (`v26.2.15`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged or leaked confidential License Keys | Ban CockroachDB linkage inside Sharbh |
| **Tampering** | Countermeasure triggers on local builds | Zero binary/code bundling in `srx` |
| **Repudiation** | Missing public GitHub release/GHSA audit trail | Track verified OSS sources only |
| **Information Disclosure** | Mandatory vendor telemetry disclosure | Enforce zero-telemetry offline default |
| **Denial of Service** | Key-expiry or telemetry-block outage | Never tie core uptime to remote keys |
| **Elevation of Privilege** | Non-OSI license breach in downstream builds | Enforce `cargo xtask` allowlist checks |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Expired/missing License Key | Critical | Medium | Production DB halted | Key expiry check | Renew commercial key or migrate |
| Air-gap telemetry block | High | High | License breach or countermeasure | Network egress audit | Migrate to `TiDB` / `Vitess` (`Apache-2.0`) |
| Proprietary license contamination | High | Low | Legal exposure | `cargo xtask` audit | Remove any copied code immediately |
| Unnoticed external security patch | Medium | Medium | Unpatched DB vulnerability | External vendor feed | Monitor Cockroach Labs advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises needing multi-region transactional SQL with commercial support and SLAs. |
| **Positioning & Messaging** | Markets "cloud native, distributed SQL database" (`cockroachlabs.com`, `v26.2.15`). |
| **Distribution & Acquisition Channels** | Distributed via `cockroachdb/cockroach` (`32,745` stars), CockroachDB Cloud, and gated enterprise licenses. |
| **Pricing, Packaging & Monetization** | Proprietary commercial License Keys and managed cloud (`Undisclosed` exact ARR). |
| **Sales Motion & Adoption Loop** | Top-down enterprise + non-production sandbox funnel converting to paid production keys. |
| **Ecosystem, Partnerships & Moats** | Postgres-wire ecosystem, survival benchmarks, and cloud integrations. |
| **Retention, Expansion & Risks** | Data gravity locks accounts; mandatory telemetry/keys push OSS-first buyers to `Apache-2.0` peers. |

### Sharbh Counter-GTM Playbook

* **Zero-key, zero-telemetry pledge:** Sharbh stays pure `Apache-2.0` with no remote license keys or forced telemetry (`ADR-0008`).
* **Permissive SQL routing:** Point distributed SQL `Interop` to [TiDB](../tidb/README.md) or [Vitess](../vitess/README.md).
* **Strict clean-room wall:** Reject CockroachDB code, schemas, and binary linkage across every Sharbh crate.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CockroachDB Effective Today

* Offers mature Raft/MVCC distributed SQL with PostgreSQL wire compatibility (`32,745` stars, tag `v26.2.15`).

### 2. How Sharbh Outperforms or Uses It

* **True `Apache-2.0` freedom:** Sharbh refuses proprietary License Keys, forced telemetry, and anti-circumvention checks (`srx-policy`, `srxd`, `ADR-0008`).
* **Offline-first reliability:** Core workflows run indefinitely air-gapped without vendor check-ins.
* **Permissive peer selection:** Routes distributed SQL `Interop` strictly to `Apache-2.0` [TiDB](../tidb/README.md) and [Vitess](../vitess/README.md).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring confidential License Keys to run production binaries (`LICENSE`).
* Mandating outbound vendor telemetry under anti-circumvention technical countermeasures.
* Publishing tags without structured GitHub Releases or public GHSA feeds.

---

## Primary Sources

* [cockroachdb/cockroach Repository (CockroachDB Software License)](https://github.com/cockroachdb/cockroach)
* [Cockroach Labs Official Website](https://www.cockroachlabs.com)
* [CockroachDB `LICENSE` File](https://github.com/cockroachdb/cockroach/blob/master/LICENSE)
* [CockroachDB `go.mod`](https://github.com/cockroachdb/cockroach/blob/master/go.mod)

---

## Cross-References

* [TiDB Dossier](../tidb/README.md)
* [Vitess Dossier](../vitess/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [Valkey Dossier](../valkey/README.md)
* [Redpanda Dossier](../redpanda/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
