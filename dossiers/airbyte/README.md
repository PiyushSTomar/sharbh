# Airbyte

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [airbytehq/airbyte](https://github.com/airbytehq/airbyte) *(`airbyte.com`)*
* **Access & License:** Source-available, **`Elastic License 2.0 (ELv2)`** (`LICENSE` — forbids hosted or managed services and disabling license-key checks; GitHub API reports `NOASSERTION`)
* **Language / Stack:** **Python** / **Gradle** ELT data-integration platform (`.claude/`, `.dependabot/`, `.devcontainer/`, `.devin/`, `.github/`, `airbyte-cdk/`, `airbyte-ci/`, `airbyte-integrations/`, `buildSrc/`, `docker-images/`, `docs/`, `docusaurus/`, `gradle/`, `poe-tasks/`, `tools/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Airbyte** (`airbytehq/airbyte`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `airbytehq/airbyte` | SPDX `NOASSERTION` | release `v2.0.0` | stars `22,566` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Connector CI and developer tooling (`airbyte-ci/`, `poe-tasks/`, `tools/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Self-hosted server and container platform. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Browser UI for connectors, sync schedules, and Connector Builder (low-code custom components). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive management UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Source-available `ELv2` exclusion (`LICENSE`):** Prohibits offering Airbyte as a hosted or managed service and bars altering or circumventing license-key functionality.
* **Stale GitHub release cadence:** Latest GitHub release is `v2.0.0` (`2025-10-15`, after `v1.8.0` and `v1.7.0`), while repository commits continue (`pushed 2026-12-24`).
* **Agent config directories:** Repo root ships `.claude/` and `.devin/` alongside `.devcontainer/` and `airbyte-cdk/`.
* **Critical `2026-10-17` RCE advisory (`GHSA-g35w-6r6v-h4r7`):** Enables RCE via Connector Builder custom components even when unsafe code execution is disabled.

---

## Core Concepts and Technical Mechanisms

* **Connector Development Kit (`airbyte-cdk/`, `airbyte-integrations/`):** Standardizes hundreds of source/destination ELT connectors emitting JSON record streams inside isolated container images.
* **Source-available `ELv2` license (`LICENSE`):** Restricts commercial hosted/managed offerings and protects license-key gates, failing Sharbh's permissive allowlist (`AGENTS.md` Section 1).
* **`v2.0.0` faster sync speed (`2025-10-15`):** Promotes GA sync-engine overhaul (upstream claims `4-6x` faster average syncs; `Unmeasured` inside Sharbh harness).
* **Gradle & Python build (`buildSrc/`, `gradle/`, `poe-tasks/`, `airbyte-ci/`):** Orchestrates mixed Java/Python connector builds, Docker image publishing (`docker-images/`), and CI checks.
* **Connector Builder RCE (`GHSA-g35w-6r6v-h4r7`, `2026-10-17`):** Critical advisory enables remote code execution through custom components even with unsafe code disabled.
* **Historical SSTI RCE (`CVE-2024-38363` / `GHSA-4j3c-fgvx-xgqq`, `2024-07-08`):** High advisory covering Server-Side Template Injection remote code execution.
* **Container-per-connector footprint:** Spawns dedicated Docker/Kubernetes worker pods for each sync, creating heavy runtime overhead compared with lightweight local pipelines.
* **Documentation stack (`docs/`, `docusaurus/`):** Maintains Docusaurus documentation directly inside the main monorepo.
* **GitHub SPDX `NOASSERTION` caveat:** Automated scanners must read `LICENSE` directly to catch **`ELv2`**.
* **Permissive ELT/CDC peers:** Teams seeking permissive pipelines route to `Apache-2.0` [Debezium](../debezium/README.md), [Apache Kafka](../kafka/README.md), [Apache Airflow](../airflow/README.md), or [Kestra](../kestra/README.md).
* **Why Sharbh disqualifies it:** **`ELv2`** source-available restrictions violate Sharbh's license allowlist (`AGENTS.md` Section 1); Sharbh excludes all Airbyte code, CDKs, connectors, and schemas (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Src["SaaS / DB Sources"] --> AB["Airbyte v2.0.0 (ELv2)"]
    AB --> Builder["Connector Builder (GHSA-g35w-6r6v-h4r7)"]
    AB --> Pods["airbyte-integrations Connector Pods"]
    AB --> Gate["Sharbh License Gate (Disqualified)"]
    Perm["Debezium / Airflow / Kestra (Apache-2.0)"] --> Srx["Sharbh srx-policy Approved Peers"]
```

---

## Release Notes and Feature Evolution

* **`v2.0.0` (`2025-10-15`, pushed `2026-12-24`, `22,566` stars, `NOASSERTION` / **`ELv2`**):** Announces faster sync speed GA (upstream claims `4-6x` average speedup; `Unmeasured` inside Sharbh harness).
* **Preceding releases:** `v1.8.0` (`2025-08-14`) and `v1.7.0` (`2025-06-17`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `airbyte-cdk/`, `airbyte-ci/`, `airbyte-integrations/`, `buildSrc/`, `docker-images/`, `docs/`, `docusaurus/`, `gradle/`, `poe-tasks/`, `tools/`.
* **Configuration surface:** Kubernetes Helm/deployment configs, YAML low-code connector manifests, Connector Builder unsafe-code toggles, and external secret stores.
* **Keybindings:** Browser UI navigation only.

---

## Developer Workflow Analysis

1. **Block `airbytehq/airbyte` in Sharbh:** Exclude all **`ELv2`** code, connector schemas, and CDK packages strictly at the license gate.
2. **Route ELT/CDC to `Apache-2.0` peers:** Use [Debezium](../debezium/README.md), [Apache Airflow](../airflow/README.md), or [Kestra](../kestra/README.md) externally.
3. **Never trust "unsafe disabled" toggles alone:** Mirror `GHSA-g35w-6r6v-h4r7` by sandboxing untrusted custom code at the OS/WASI boundary.
4. **Read `LICENSE` files directly:** Catch `ELv2` whenever GitHub API returns `NOASSERTION` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `22,566` stars on `airbytehq/airbyte` (`NOASSERTION` / **`ELv2`**), latest GitHub release `v2.0.0`.
* **Upstream claim (`v2.0.0` release notes):** Average sync speed `4-6x` faster.
* **Independent Sharbh harness benchmark:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-g35w-6r6v-h4r7` (Critical, `2026-10-17`):** Remote code execution via Connector Builder custom components when unsafe code is disabled.
* **`CVE-2024-38363` / `GHSA-4j3c-fgvx-xgqq` (High, `2024-07-08`):** Remote code execution via Server-Side Template Injection (`SSTI`).
* **User pain points:** **`ELv2`** license restrictions, heavy Kubernetes/Docker pod overhead, long gap since `v2.0.0` (`2025-10-15`) on GitHub Releases, and Critical Connector Builder RCE.

---

## Architectural Trade-offs and Limitations

* **Broad connector catalog vs. `ELv2` lock-in and RCE risk:** Standardizing hundreds of connectors inside Docker containers drove `22,566` stars, yet **`ELv2`** forbids commercial hosted reuse and custom-component sandbox escapes turned low-code UI features into Critical RCE (`GHSA-g35w-6r6v-h4r7`).
* **Strict disqualification:** Sharbh copies zero source, connector manifests, CDK code, or templates from `airbytehq/airbyte`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Extensive ELT connector ecosystem (`22,566` stars, `v2.0.0`) with `airbyte-cdk/` and Connector Builder UX. | **`ELv2`** source-available license excludes reuse inside `Apache-2.0` Sharbh (`Disqualified`). |
| Containerized isolation model and active repository commit cadence. | Critical `GHSA-g35w-6r6v-h4r7` RCE even with unsafe mode disabled; heavy container footprint. |

| Opportunities | Threats |
| :--- | :--- |
| Sharbh guides data pipelines to permissive `Apache-2.0` [Debezium](../debezium/README.md) or [Kestra](../kestra/README.md). | Managed SaaS ELT rivals and `Apache-2.0` frameworks win compliance-strict orgs. |
| Sandbox bypass lesson sharpens Sharbh's fail-closed WASI extension design. | `ELv2` restrictions deter downstream OSS embedding and cloud redistribution. |

* **Strategic takeaway:** Keep Airbyte `Disqualified` under **`ELv2`**; steer external ELT/CDC pipelines to `Apache-2.0` [Debezium](../debezium/README.md), [Apache Airflow](../airflow/README.md), or [Kestra](../kestra/README.md).

---

## Competitive Positioning and TCO

| Dimension | Airbyte (`v2.0.0`) | Debezium (`v3.8.0.Final`) | Apache Airflow (`3.4.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`ELv2`** (`Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Role | Containerized ELT + UI | Log-based CDC connectors | Batch DAG orchestrator | Multi-surface Rust ADE |
| Runtime | Python / Java / Docker pods | Java (Connect / Quarkus) | Python + Go/Java/TS SDKs | Pure Rust |
| Pricing / cost | Restricted `ELv2` / Cloud | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Hosted/managed redistribution requires commercial Airbyte agreements (`Undisclosed`); self-hosting incurs heavy Kubernetes worker pod costs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants turnkey SaaS-to-warehouse syncs without hand-maintaining bespoke API scripts.
* **Compliance/legal team:** Wants zero **`ELv2`** source-available restrictions inside commercial platforms (`Disqualified`).
* **Security engineer:** Wants hard sandbox boundaries that hold even when users upload custom connector logic (`GHSA-g35w-6r6v-h4r7`).
* **Switching costs and lock-in:** Low for destination Parquet/SQL tables, moderate-to-high for dozens of custom Connector Builder YAML specs; **`ELv2`** and RCE risk trigger churn toward `Apache-2.0` [Debezium](../debezium/README.md) or [Kestra](../kestra/README.md).

---

## STRIDE Threat Model

| Category | Risk in Airbyte (`v2.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen connector source credentials | Disqualified; keep creds vault-isolated |
| **Tampering** | Connector Builder RCE bypass | Never trust in-app "unsafe off" toggles |
| **Repudiation** | Unaudited sync schema edits | Track pipeline changes in signed Git |
| **Information Disclosure** | Secret leaks via compromised worker | Exclude `ELv2` connectors from Sharbh |
| **Denial of Service** | Heavy container-per-sync pod churn | Keep ELT jobs outside `srxd` |
| **Elevation of Privilege** | SSTI (`CVE-2024-38363`) / custom RCE | Block `airbytehq/airbyte` at license gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Connector Builder RCE (`GHSA-g35w-6r6v-h4r7`) | Critical | Low | Sync worker host takeover | Version/config audit | Disable Connector Builder; upgrade; rotate keys |
| `ELv2` license compliance breach | High | Medium | Legal release blocker | `cargo xtask` license check | Remove Airbyte; route to Debezium/Kestra |
| Template injection (`CVE-2024-38363`) | High | Low | Server code execution | Security scanner | Upgrade past `2024-07-08` fix |
| Pod resource starvation on burst | Medium | Medium | Delayed warehouse loads | K8s CPU/RAM alert | Cap concurrent sync replicas |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Analytics teams, startups, and enterprises consolidating SaaS/DB ingestion into cloud warehouses. |
| **Positioning & Messaging** | Markets "open data movement platform" (`airbyte.com`, `v2.0.0`). |
| **Distribution & Acquisition Channels** | Distributed via `airbytehq/airbyte` (`22,566` stars), Docker, Helm, and Airbyte Cloud. |
| **Pricing, Packaging & Monetization** | **`ELv2`** self-hosted; Airbyte Cloud and Enterprise monetize managed syncs (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Connector catalog breadth converts self-hosted POCs into volume-priced Airbyte Cloud. |
| **Ecosystem, Partnerships & Moats** | Hundreds of community connectors and low-code Connector Builder UI. |
| **Retention, Expansion & Risks** | Active sync pipelines retain teams; **`ELv2`** licensing and `GHSA-g35w-6r6v-h4r7` strain OSS trust. |

### Sharbh Counter-GTM Playbook

* **Exclude `ELv2` strictly:** Keep `airbytehq/airbyte` `Disqualified` across all crates, docs, and templates (`srx-policy`, `ADR-0008`).
* **Real sandboxing, not config flags:** Enforce OS/WASI isolation instead of fragile in-language "unsafe disabled" booleans (`GHSA-g35w-6r6v-h4r7`).
* **Permissive data-movement peers:** Recommend `Apache-2.0` [Debezium](../debezium/README.md), [Apache Airflow](../airflow/README.md), or [Kestra](../kestra/README.md).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Airbyte Effective Today

* Offers a broad containerized ELT catalog (`22,566` stars, `v2.0.0`) with faster sync architecture and low-code Connector Builder workflows.

### 2. How Sharbh Outperforms or Uses It

* **License-clean `Apache-2.0` posture:** Excludes all **`ELv2`** code, CDKs, and connectors, routing external ELT/CDC to `Apache-2.0` peers (`srx-policy`, `srxd`, `ADR-0008`).
* **Fail-closed sandbox design:** Never assumes a boolean flag stops RCE inside dynamic template or plugin interpreters.
* **Accurate `LICENSE` inspection:** Catches **`ELv2`** despite GitHub SPDX `NOASSERTION`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Gating source code behind source-available **`ELv2`** restrictions (`LICENSE`).
* Relying on fragile in-app "unsafe disabled" toggles to contain custom code (`GHSA-g35w-6r6v-h4r7`).
* Allowing template rendering engines to escalate to RCE (`CVE-2024-38363`).

---

## Primary Sources

* [airbytehq/airbyte Repository (`ELv2`)](https://github.com/airbytehq/airbyte)
* [Airbyte Official Site](https://airbyte.com)
* [Airbyte `LICENSE` File (`ELv2`)](https://github.com/airbytehq/airbyte/blob/master/LICENSE)
* [Airbyte `v2.0.0` Release Notes](https://github.com/airbytehq/airbyte/releases/tag/v2.0.0)
* [GHSA-g35w-6r6v-h4r7 (Connector Builder RCE)](https://github.com/airbytehq/airbyte/security/advisories/GHSA-g35w-6r6v-h4r7)
* [GHSA-4j3c-fgvx-xgqq (`CVE-2024-38363` SSTI RCE)](https://github.com/airbytehq/airbyte/security/advisories/GHSA-4j3c-fgvx-xgqq)

---

## Cross-References

* [Debezium Dossier](../debezium/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [Apache Airflow Dossier](../airflow/README.md)
* [Kestra Dossier](../kestra/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
