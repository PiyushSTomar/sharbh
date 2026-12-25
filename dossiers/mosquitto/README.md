# Eclipse Mosquitto

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [eclipse-mosquitto/mosquitto](https://github.com/eclipse-mosquitto/mosquitto) *(`mosquitto.org`)*
* **Access & License:** Dual-licensed **`EPL-2.0 OR BSD-3-Clause`** (`EDL-1.0`, `LICENSE.txt`; Sharbh elects permissive **`BSD-3-Clause`** terms; GitHub API returns `NOASSERTION`)
* **Language / Stack:** **C** lightweight MQTT broker (`src/`, `lib/`, `libcommon/`, `client/`, `apps/`, `plugins/`, `dashboard/`, `fuzzing/`, `security/`, `docker/`, `installer/`, `mosquitto.conf`, `aclfile.example`, `pwfile.example`, `pskfile.example`, `CMakeLists.txt`, `epl-v20`, `edl-v10`, `SECURITY.md`, `NOTICE.md`, `vcpkg.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Eclipse Mosquitto** (`eclipse-mosquitto/mosquitto`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eclipse-mosquitto/mosquitto` | SPDX `BSD-3-Clause (or EPL-2.0)` | tag `v2.1.4` | stars `11,600` | pushed `2026-12-10` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mosquitto`, `mosquitto_pub`, `mosquitto_sub`, and `mosquitto_passwd` (`src/`, `client/`, `apps/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Lightweight headless MQTT broker daemon. |
| **IDE** | Partial | Ships `CMakeLists.txt`, `vcpkg.json`, and C/C++ client libraries (`lib/`). |
| **Web** | Partial | Supports MQTT over WebSockets and companion `dashboard/` tooling. |
| **Mobile** | None | Broker runs on servers/edge devices; mobile apps connect externally as MQTT clients. |
| **Tablet** | None | No tablet operator UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `eclipse/mosquitto` redirects on GitHub to `eclipse-mosquitto/mosquitto`.
* **Verified repository scale:** `11,600` stars, `2,697` forks, and `803` open issues on `eclipse-mosquitto/mosquitto`.
* **Dual license selection:** `LICENSE.txt` specifies `SPDX-License-Identifier: EPL-2.0 OR BSD-3-Clause` (`epl-v20` / `edl-v10`); Sharbh strictly elects permissive **`BSD-3-Clause`** terms.
* **No GitHub Release objects:** Upstream publishes Git tags (`v2.1.4`, `v2.1.3`, `v2.0.23`, `v2.1.2`, `v2.1.1`).

---

## Core Concepts and Technical Mechanisms

* **Core C MQTT broker (`src/`):** Implements MQTT 3.1/3.1.1/5.0 pub-sub messaging with tiny memory footprint suitable for IoT and edge gateways.
* **Client & shared libraries (`lib/`, `libcommon/`, `client/`):** Ships `libmosquitto` C/C++ libraries and `mosquitto_pub`/`mosquitto_sub` CLI tools.
* **Auth & ACL surface (`aclfile.example`, `pwfile.example`, `pskfile.example`, `plugins/`):** Supports password files, topic ACLs, PSK, TLS, and dynamic-security plugins.
* **Fuzzing & security suites (`fuzzing/`, `security/`):** Continuously exercises MQTT packet parsing in memory-unsafe C code.
* **Companion apps & dashboard (`apps/`, `dashboard/`):** Bundles password/config utilities and monitoring assets.
* **Configuration template (`mosquitto.conf`):** Controls listeners, `allow_anonymous` (`false` by default in `2.x`), TLS certs, and bridge links.
* **Dual-license texts (`LICENSE.txt`, `epl-v20`, `edl-v10`, `NOTICE.md`):** Clearly grants selectable **`BSD-3-Clause`** (`EDL-1.0`) terms alongside `EPL-2.0`.
* **Cross-platform builds (`CMakeLists.txt`, `Makefile`, `config.mk`, `vcpkg.json`, `snap/`, `installer/`):** Packages Linux, Windows, macOS, and container builds (`docker/`).
* **Test harness (`test/`, `retest.sh`, `run_tests.py`, `codecov.yml`):** Verifies MQTT protocol compliance, bridging, and TLS handling.
* **Let's Encrypt & docs (`README-letsencrypt.md`, `README-compiling.md`, `doc/`, `man/`):** Documents certificate automation and listener hardening.
* **Why Sharbh uses it as Interop:** Sharbh elects permissive **`BSD-3-Clause`** terms strictly, keeps the C broker outside `srxd`, enforces `allow_anonymous false` with `pwfile`/`aclfile`/mTLS, and isolates MQTT credentials inside `srx-vault` (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Device["Edge / IoT Client"] --> TLS["TLS + allow_anonymous=false"]
    Sharbh["Sharbh / srx-policy"] --> TLS
    TLS --> Broker["mosquitto v2.1.4 (C / BSD-3-Clause)"]
    Broker --> ACL["pwfile / aclfile / plugins/"]
    Vault["srx-vault MQTT Creds"] --> TLS
```

---

## Release Notes and Feature Evolution

* **`v2.1.4` (pushed `2026-12-10`, `11,600` stars, `BSD-3-Clause` selectable):** Latest tag in the `2.1.x` MQTT broker series.
* **Preceding tags:** `v2.1.3`, `v2.0.23`, `v2.1.2`, and `v2.1.1` confirm parallel `2.0.x` and `2.1.x` maintenance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config files:** `mosquitto.conf`, `aclfile.example`, `pwfile.example`, `pskfile.example`, `CMakeLists.txt`, and `vcpkg.json`.
* **Security controls:** Keep `allow_anonymous false`, configure per-topic `aclfile` rules, enable TLS/mTLS listeners, and store credentials in `srx-vault`.
* **Keybindings:** None; headless broker and CLI tools.

---

## Developer Workflow Analysis

1. **Select permissive license:** Record `BSD-3-Clause` (`EDL-1.0`) election explicitly in any external compliance inventory.
2. **Harden `mosquitto.conf`:** Confirm `allow_anonymous false`, bind TLS certificates, and configure fine-grained topic ACLs.
3. **Broker secrets safely:** Store MQTT passwords and client certs inside `srx-vault` instead of plain shell scripts.
4. **Interact externally:** Keep the C broker out-of-process from pure-Rust `srxd` (`srx-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,600` stars, `2,697` forks, and `803` open issues on `eclipse-mosquitto/mosquitto`.
* **MQTT message rate and broker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md`, Eclipse Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Memory-safety C surface:** Parser bugs in C daemons carry crash/memory-corruption risk; upstream maintains `fuzzing/` to mitigate.
* **Open MQTT misconfigurations:** Legacy guides disabling auth (`allow_anonymous true`) or omitting topic ACLs expose IoT/agent topics widely.
* **User pain points:** Single-threaded scalability ceiling vs. clustered brokers like `EMQX`, `803` open issues, and manual TLS/ACL file management.

---

## Architectural Trade-offs and Limitations

* **Tiny C footprint vs. single-node scaling & C safety:** Ideal for edge/IoT MQTT, yet lacks built-in HA clustering and carries C parser memory-safety risk.
* **External MQTT broker:** Sharbh keeps Mosquitto strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Ultra-lightweight MQTT broker (`11,600` stars, `v2.1.4`) selectable under **`BSD-3-Clause`**. | Memory-unsafe C codebase and single-node throughput ceiling. |
| Active `fuzzing/` suite and secure `allow_anonymous false` default in `2.x`. | Manual `pwfile`/`aclfile` ops and `803` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Interop` bridge for IoT/embedded developer workflows in Sharbh. | Clustered brokers (`EMQX`, `RabbitMQ`) handle large-scale HA better. |
| `EDL-1.0` (`BSD-3-Clause`) keeps compliance simple when elected explicitly. | Misconfigured dual-license tracking may misflag repo as `EPL-2.0`. |

* **Strategic takeaway:** Keep Eclipse Mosquitto as an external `Interop` MQTT broker electing **`BSD-3-Clause`**, requiring `allow_anonymous false`, topic ACLs, TLS, and `srx-vault` secrets.

---

## Competitive Positioning and TCO

| Dimension | Mosquitto (`v2.1.4`) | Apache ActiveMQ (`6.4.1`) | Kuma (`v3.0.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `EPL-2.0 OR BSD-3-Clause` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Lightweight MQTT broker | Multi-protocol JMS broker | Envoy service mesh | Multi-surface Rust ADE |
| Runtime | C | Java (JVM) | Go + Envoy | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; tiny compute footprint suits edge hosts, with operational cost centered on TLS cert rotation and ACL management.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Embedded engineer:** Wants a minimal MQTT 5.0 broker that runs on constrained Linux/edge hardware.
* **IoT developer:** Wants fast local `mosquitto_pub`/`mosquitto_sub` debugging tools.
* **Security operator:** Wants `allow_anonymous false`, topic ACLs, mTLS, and clear `BSD-3-Clause` license records.
* **Switching costs and lock-in:** Very low; standard MQTT 3.1.1/5.0 wire protocol moves cleanly to any broker.

---

## STRIDE Threat Model

| Category | Risk in Mosquitto (`v2.1.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Re-enabling `allow_anonymous true` | Verify `allow_anonymous false` + mTLS/auth |
| **Tampering** | Missing topic ACLs allow cross-publish | Require strict `aclfile` topic rules |
| **Repudiation** | Shared static MQTT passwords | Issue per-client creds via `srx-vault` |
| **Information Disclosure** | Plaintext port `1883` sniffing | Enforce TLS (`8883`) + cert validation |
| **Denial of Service** | C parser or connection-flood crash | Rate-limit listeners; keep `v2.1.4+` patched |
| **Elevation of Privilege** | Wildcard `#` ACL grants admin topics | Scope least-privilege publish/subscribe ACLs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `allow_anonymous true` left enabled | High | Medium | Unauth pub/sub takeover | `mosquitto.conf` audit | Force `false` + enforce auth/ACLs |
| C packet-parser memory vulnerability | High | Low | Broker crash or RCE | Release tag & fuzz tracking | Patch to `v2.1.4+`; isolate container |
| Plaintext MQTT credentials in scripts | Medium | High | Topic interception | Pre-commit secret scan | Move creds to `srx-vault` |
| Single-node broker crash | Medium | Medium | Temporary IoT disconnect | Process monitor | Restart with persistence + watchdog |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Embedded, IoT, home-automation, and edge teams needing minimal MQTT brokering. |
| **Positioning & Messaging** | Markets "An open source MQTT broker" under Eclipse Foundation (`mosquitto.org`). |
| **Distribution & Acquisition Channels** | Distributed via OS packages, Docker, Snap, `eclipse-mosquitto/mosquitto` (`11,600` stars), and Cedalo. |
| **Pricing, Packaging & Monetization** | Free `BSD-3-Clause` / `EPL-2.0` OSS (`$0`); Cedalo commercial Pro pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Ubiquitous Linux package installs drive organic edge use and commercial clustering upgrades. |
| **Ecosystem, Partnerships & Moats** | Decades of MQTT leadership, Eclipse stewardship, and minimal footprint. |
| **Retention, Expansion & Risks** | Embedded scripts retain deployments; scale-out needs push teams to `EMQX`. |

### Sharbh Counter-GTM Playbook

* **Memory-safe Rust core:** Keep Sharbh daemons pure Rust while isolating external C brokers out-of-process (`ADR-0008`).
* **Explicit license election:** Track `BSD-3-Clause` selection explicitly so `EPL-2.0` never triggers false compliance blocks.
* **Zero anonymous defaults:** Enforce `srx-policy` and `srx-vault` auth on every broker integration.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Eclipse Mosquitto Effective Today

* Provides the industry-standard lightweight MQTT 5.0 broker (`11,600` stars, `v2.1.4`) selectable under permissive **`BSD-3-Clause`**.

### 2. How Sharbh Outperforms or Uses It

* **Hardened external interop:** Connects externally under `BSD-3-Clause`, enforcing `allow_anonymous false`, topic ACLs, TLS, and `srx-vault` credentials (`ADR-0008`).
* **Config hygiene checks:** Audits `mosquitto.conf` defaults inside `srx-verify`.
* **Memory-safe local ADE:** Keeps C broker binaries strictly outside `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Memory-unsafe C packet parsing inside core ADE processes.
* Dual-license confusion when `EPL-2.0` is not separated from selectable `BSD-3-Clause`.
* Anonymous plaintext MQTT defaults copied from outdated tutorials.

---

## Primary Sources

* [eclipse-mosquitto/mosquitto Repository (EPL-2.0 OR BSD-3-Clause)](https://github.com/eclipse-mosquitto/mosquitto)
* [Eclipse Mosquitto Official Site](https://mosquitto.org)
* [Mosquitto `v2.1.4` Tag](https://github.com/eclipse-mosquitto/mosquitto/releases/tag/v2.1.4)
* [Mosquitto Root `LICENSE.txt`](https://github.com/eclipse-mosquitto/mosquitto/blob/master/LICENSE.txt)
* [Mosquitto `SECURITY.md`](https://github.com/eclipse-mosquitto/mosquitto/blob/master/SECURITY.md)

---

## Cross-References

* [Apache ActiveMQ Dossier](../activemq/README.md)
* [EMQX Dossier](../emqx/README.md)
* [RabbitMQ Dossier](../rabbitmq/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
