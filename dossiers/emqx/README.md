# EMQX

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [emqx/emqx](https://github.com/emqx/emqx) *(`www.emqx.com`)*
* **Access & License:** Source-available, **`Business Source License 1.1 (BSL-1.1)`** for EMQX `5.9.0+` (`LICENSE`: single-node production use only, no hosted or embedded basis; GitHub API reports `NOASSERTION`)
* **Language / Stack:** **Erlang** distributed MQTT messaging broker (`.ci/`, `.github/`, `apps/`, `bin/`, `changes/`, `deploy/`, `plugins/`, `rel/`, `scripts/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **EMQX** (`emqx/emqx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `emqx/emqx` | SPDX `NOASSERTION` | release `6.3.3` | stars `17,032` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `emqx` and `emqx_ctl` Erlang node control CLIs (`bin/`, `rel/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless Erlang MQTT broker. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Built-in management dashboard served over HTTP inside `apps/`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive management dashboard. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect aliases:** `emqtt/emqttd` and `emqx/emqttd` both redirect on GitHub to `emqx/emqx`.
* **`BSL-1.1` license shift (`5.9.0+`):** `LICENSE` restricts EMQX `5.9.0` and later to single-node production use only and prohibits offering it on a hosted or embedded basis.
* **Enterprise-labeled GitHub releases (`2026-12`):** Latest GitHub release is `6.3.3` (`EMQX Enterprise (LTS) 6.3.3`), alongside `6.2.4` and `6.1.6` (`2026-12-14`), `e5.10.6` (`2026-12-08`), and legacy `v5.8.9` tags.
* **Compromised root cert advisory (`GHSA-qxwr-jcff-c3wm`, `2026-10-23`):** Guides operators to remove compromised eMudhra root certificates without upgrading.

---

## Core Concepts and Technical Mechanisms

* **Erlang/OTP MQTT broker (`apps/`, `rel/`):** Runs millions of lightweight Erlang actor processes handling MQTT pub-sub, routing tables, rule engines, and clustering.
* **Source-available `BSL-1.1` restriction (`LICENSE`):** Covers EMQX `5.9.0+` with single-node production grants only, barring multi-node free use, hosted SaaS, or embedded product bundling.
* **Plugin architecture (`plugins/`):** Extends authentication, bridges, and protocol hooks inside the broker VM, controlled via allow-grant policies.
* **Deployment & release assets (`deploy/`, `bin/`, `scripts/`, `changes/`):** Packages `.deb`/`.tar.gz` binaries with SHA-256 checksums across Ubuntu/Debian/container targets.
* **Stale plugin allow-grant RCE (`CVE-2026-44725` / `GHSA-cp9x-5qwc-fj6r`, `2026-06-10`):** Medium advisory warns stale plugin allow grants amplify a compromised admin or API key into remote code execution.
* **eMudhra root cert removal (`GHSA-qxwr-jcff-c3wm`, `2026-10-23`):** Medium advisory documents removing compromised eMudhra root certificates without upgrading the broker binary.
* **Release track complexity:** Mixes `6.3.3` Enterprise LTS, `6.2.4`, `6.1.6`, `e5.10.6`, and pre-BSL `v5.8.9` tags inside one repository.
* **Erlang/OTP runtime vs. Rust ADE:** Heavy distributed actor broker aimed at IoT fleets, outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Explicit allowlist exclusion (`AGENTS.md` Section 1):** **`BSL-1.1`** source-available licenses are explicitly barred from Sharbh code, templates, and runtime linkage.
* **Permissive messaging peers:** Route messaging workloads to `Apache-2.0` [Apache Kafka](../kafka/README.md) or [Apache Pulsar](../pulsar/README.md) instead of `BSL-1.1` EMQX.
* **Why Sharbh disqualifies it:** EMQX `5.9.0+` carries **`BSL-1.1`** restrictions forbidding hosted or embedded use; Sharbh excludes all EMQX code, plugins, configs, and linkage (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    IoT["MQTT / IoT Clients"] --> Broker["EMQX 6.3.3 (BSL-1.1)"]
    Broker --> Plugins["plugins (Allow-Grant Risk)"]
    Broker --> Dash["Web Management Dashboard"]
    Broker --> Gate["Sharbh License Gate (Disqualified)"]
    Perm["Apache Kafka / Pulsar (Apache-2.0)"] --> Srx["Sharbh srx-policy Approved Targets"]
```

---

## Release Notes and Feature Evolution

* **`6.3.3` (`EMQX Enterprise (LTS) 6.3.3`, pushed `2026-12-25`, `17,032` stars, `NOASSERTION` / **`BSL-1.1`**):** Distributes `.deb` and `.tar.gz` packages with SHA-256 digests (`ubuntu24.04` `amd64`/`arm64`).
* **Other active releases:** `6.2.4` and `6.1.6` (`2026-12-14`), `e5.10.6` (`2026-12-08`), and legacy `v5.8.9` tags.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `.ci/`, `.github/`, `apps/`, `bin/`, `changes/`, `deploy/`, `plugins/`, `rel/`, `scripts/`.
* **Configuration surface:** HOCON-style `emqx.conf`, plugin allow-grant lists, TLS CA trust bundles, API keys, and MQTT listener settings.
* **Keybindings:** Browser management dashboard shortcuts only.

---

## Developer Workflow Analysis

1. **Block `emqx/emqx` (`5.9.0+`) in Sharbh:** Enforce Sharbh's allowlist by disqualifying **`BSL-1.1`** code and embedded binaries.
2. **Choose permissive messaging brokers:** Use `Apache-2.0` [Apache Kafka](../kafka/README.md) or [Apache Pulsar](../pulsar/README.md) for external broker pipelines.
3. **Never ship stale plugin grants externally:** If operating EMQX outside Sharbh, audit plugin allow lists (`CVE-2026-44725`) and CA root bundles (`GHSA-qxwr-jcff-c3wm`).
4. **Keep TLS roots up to date:** Remove compromised root CAs cleanly across all external brokers (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,032` stars on `emqx/emqx` (`NOASSERTION` / **`BSL-1.1`** for `5.9.0+`), latest release `6.3.3`.
* **MQTT connection scale and Erlang RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-qxwr-jcff-c3wm` (Medium, `2026-10-23`):** Advises removing compromised eMudhra root certificates without upgrading.
* **`CVE-2026-44725` / `GHSA-cp9x-5qwc-fj6r` (Medium, `2026-06-10`):** Stale plugin allow grants amplify a compromised admin/API key to remote code execution.
* **License trap risk:** Developers remembering pre-`5.9.0` `Apache-2.0` EMQX risk accidental **`BSL-1.1`** noncompliance on `5.9.0+` / `6.x`.
* **User pain points:** Relicense backlash from `Apache-2.0` to **`BSL-1.1`**, single-node production caps, and Enterprise-branded release clutter (`6.3.3`, `e5.10.6`).

---

## Architectural Trade-offs and Limitations

* **Massive Erlang MQTT concurrency vs. `BSL-1.1` lock-in:** Erlang actors excel at high-fanout IoT connections, yet **`BSL-1.1`** forbids embedded or hosted multi-tenant product use without commercial licensing from EMQ Technologies.
* **Strict disqualification:** Sharbh copies zero source, plugins, configs, or templates from `emqx/emqx`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature Erlang MQTT broker (`17,032` stars, `6.3.3`) with high-fanout IoT reputation and web dashboard. | **`BSL-1.1`** (`5.9.0+`) bars hosted, embedded, and multi-node free use (`Disqualified`). |
| Clean SHA-256 package distribution across `amd64`/`arm64` Linux targets. | Stale plugin allow-grant RCE (`CVE-2026-44725`) and confusing `6.x`/`e5.x`/`v5.8.9` tag lines. |

| Opportunities | Threats |
| :--- | :--- |
| Sharbh guides teams cleanly to permissive [Apache Kafka](../kafka/README.md) or [Apache Pulsar](../pulsar/README.md). | Open-source forks and `Apache-2.0` brokers win compliance-strict IoT stacks. |
| Plugin-grant hygiene lessons inform Sharbh's fail-closed `srx-policy` capability model. | Relicense backlash pushes community contributors away from `BSL-1.1` repos. |

* **Strategic takeaway:** Keep EMQX `Disqualified` under **`BSL-1.1`** (`5.9.0+`); steer external messaging to `Apache-2.0` [Apache Kafka](../kafka/README.md) or [Apache Pulsar](../pulsar/README.md).

---

## Competitive Positioning and TCO

| Dimension | EMQX (`6.3.3`) | Apache Pulsar (`v5.0.2`) | Apache Kafka (`4.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`BSL-1.1`** (`5.9.0+`, `Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Erlang/OTP | Java + BookKeeper | Java / Scala `2.13.18` | Pure Rust |
| Free production scope | Single-node only | Unlimited | Unlimited | `$0` core |
| Pricing / cost | Restricted `BSL-1.1` / paid Enterprise | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Multi-node, hosted, or embedded use triggers commercial licensing negotiations with EMQ Technologies (`Undisclosed`).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **IoT fleet engineer:** Wants a scalable Erlang MQTT broker with a built-in management UI and rule engine.
* **Compliance/legal engineer:** Wants to purge **`BSL-1.1`** single-node/non-embedded restrictions before product release (`Disqualified`).
* **Platform team:** Wants permissive `Apache-2.0` event brokers free of relicensing traps.
* **Switching costs and lock-in:** Low for standard MQTT client pub-sub, high for dashboard rule engines and Erlang plugin hooks; **`BSL-1.1`** relicensing drives migration friction and churn toward permissive brokers.

---

## STRIDE Threat Model

| Category | Risk in EMQX (`6.3.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Compromised eMudhra root CA trust | Remove compromised roots (`GHSA-qxwr-jcff-c3wm`) |
| **Tampering** | Plugin allow-grant abuse (`CVE-2026-44725`) | Deny stale plugin grants; fail closed |
| **Repudiation** | Unaudited API key plugin actions | Log capability grants in `srx-telemetry` |
| **Information Disclosure** | Relicensed code embedded unintentionally | Block `BSL-1.1` at license gate |
| **Denial of Service** | Unbounded IoT fanout / rule storms | Keep brokers external to `srxd` |
| **Elevation of Privilege** | Admin key + stale grant RCE | Revoke unused plugin allow grants immediately |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `BSL-1.1` embedded license breach | High | Medium | Legal distribution blocker | `cargo xtask` license check | Remove EMQX; route to Kafka/Pulsar |
| Stale plugin grant RCE (`CVE-2026-44725`) | Medium | Low | Broker host compromise | Plugin grant audit | Purge unused grants; rotate API keys |
| Compromised eMudhra root cert | Medium | Low | TLS MITM trust breach | CA bundle scan | Apply `GHSA-qxwr-jcff-c3wm` removal |
| Unintended `6.x` vs `v5.8.9` pin | Medium | Medium | License policy drift | Tag verification | Block `5.9.0+` in automated policy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | IoT platforms, connected-vehicle fleets, and enterprises scaling MQTT messaging. |
| **Positioning & Messaging** | Markets "the most scalable open-source MQTT broker for IoT" (`www.emqx.com`, `6.3.3`). |
| **Distribution & Acquisition Channels** | Distributed via `emqx/emqx` (`17,032` stars), `.deb`/`.tar.gz` downloads, and EMQX Cloud. |
| **Pricing, Packaging & Monetization** | **`BSL-1.1`** single-node free grant; EMQ sells multi-node Enterprise and Cloud (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Single-node IoT prototyping converts clusters and SaaS buyers into paid commercial licenses. |
| **Ecosystem, Partnerships & Moats** | Large IoT MQTT mindshare, Erlang actor scale, and legacy `emqttd` brand lineage. |
| **Retention, Expansion & Risks** | Rule-engine configs retain users; `5.9.0+` **`BSL-1.1`** switch sparked community churn risk. |

### Sharbh Counter-GTM Playbook

* **Block `BSL-1.1` cleanly:** Keep `emqx/emqx` (`5.9.0+`) strictly `Disqualified` across all Sharbh dependencies and docs (`srx-policy`, `ADR-0008`).
* **Zero stale capability grants:** Apply `CVE-2026-44725` directly — expire unused plugin/tool allow grants automatically inside `srx-policy`.
* **Fresh trust bundles:** Pin and rotate TLS root bundles automatically via `webpki-roots` inside Rust crates.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes EMQX Effective Today

* Offers a high-fanout Erlang MQTT broker (`17,032` stars, `6.3.3`) with mature IoT rule-engine tooling and Linux packaging.

### 2. How Sharbh Outperforms or Uses It

* **License-clean messaging:** Excludes **`BSL-1.1`** (`5.9.0+`) entirely, routing external pub-sub to `Apache-2.0` [Apache Kafka](../kafka/README.md) or [Apache Pulsar](../pulsar/README.md) (`srx-policy`, `srxd`, `ADR-0008`).
* **Fail-closed capability leases:** Prevents stale plugin allow grants from persisting (`CVE-2026-44725`).
* **Pure-Rust TLS hygiene:** Manages root CA updates through audited Rust trust stores.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Switching licensing mid-history from `Apache-2.0` to source-available **`BSL-1.1`** (`5.9.0+`, `LICENSE`).
* Retaining stale plugin allow grants that amplify leaked API keys into RCE (`CVE-2026-44725`).
* Mixing Enterprise LTS, `e5.x`, and legacy OSS tags inside one repository release feed.

---

## Primary Sources

* [emqx/emqx Repository (`BSL-1.1` for `5.9.0+`)](https://github.com/emqx/emqx)
* [EMQX Official Site](https://www.emqx.com)
* [EMQX `LICENSE` File (`BSL-1.1`)](https://github.com/emqx/emqx/blob/master/LICENSE)
* [EMQX `6.3.3` Release Notes](https://github.com/emqx/emqx/releases/tag/6.3.3)
* [GHSA-qxwr-jcff-c3wm (eMudhra Root Certificate Removal)](https://github.com/emqx/emqx/security/advisories/GHSA-qxwr-jcff-c3wm)
* [GHSA-cp9x-5qwc-fj6r (`CVE-2026-44725` Stale Plugin Allow Grants)](https://github.com/emqx/emqx/security/advisories/GHSA-cp9x-5qwc-fj6r)

---

## Cross-References

* [Apache Kafka Dossier](../kafka/README.md)
* [Apache Pulsar Dossier](../pulsar/README.md)
* [RabbitMQ Dossier](../rabbitmq/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
