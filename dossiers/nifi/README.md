# Apache NiFi

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/nifi](https://github.com/apache/nifi) *(`nifi.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** flow-based data routing and integration platform (`nifi-framework-bundle/`, `nifi-extension-bundles/`, `nifi-connectors/`, `nifi-frontend/`, `nifi-registry/`, `nifi-stateless/`, `nifi-toolkit/`, `nifi-docker/`, `minifi/`, `c2/`, `nifi-bootstrap/`, `nifi-commons/`, `nifi-framework-api/`, `nifi-server-api/`, `nifi-system-tests/`, `.grype.yaml`, `AGENTS.md`, `SECURITY.md`, `pom.xml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache NiFi** (`apache/nifi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/nifi` | SPDX `Apache-2.0` | release `rel/nifi-2.13.0` | stars `6,381` | pushed `2026-12-23` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `nifi-toolkit/` CLI utilities plus `mvnw` and bootstrap scripts (`nifi-bootstrap/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Distributed server cluster with browser canvas. |
| **IDE** | Partial | Ships `AGENTS.md`, `.cursor/`, and Maven processor extension archetypes (`nifi-maven-archetypes/`). |
| **Web** | Full | Visual flow-programming canvas and monitoring UI inside `nifi-frontend/`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | Canvas UI targets desktop browsers. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `apache/incubator-nifi` redirects on GitHub to `apache/nifi`.
* **Verified repository scale:** `6,381` stars, `3,029` forks, and `29` open issues on `apache/nifi` (ASF tracks primary backlog in Jira).
* **Supply-chain scanning:** Repository root ships `.grype.yaml`, `SECURITY.md`, `KEYS`, `checkstyle-suppressions.xml`, and `pmd-ruleset.xml`.
* **Edge companion:** Includes `minifi/` (lightweight edge agent) and `c2/` (command-and-control protocol) modules.

---

## Core Concepts and Technical Mechanisms

* **Flow engine (`nifi-framework-bundle/`, `nifi-framework-api/`):** Routes FlowFiles with full provenance tracking, backpressure, and queue persistence.
* **Processor ecosystem (`nifi-extension-bundles/`, `nifi-connectors/`):** Provides hundreds of connectors for databases, queues, HTTP, cloud storage, and transforms.
* **Script & shell processors:** `ExecuteStreamCommand` and `ExecuteScript` grant arbitrary host code execution when enabled for untrusted flow authors.
* **Visual web canvas (`nifi-frontend/`):** Lets operators drag, wire, inspect, and hot-edit live dataflow topologies.
* **Versioned flow registry (`nifi-registry/`):** Tracks Git-like versions of exported flow definitions across dev/staging/prod clusters.
* **Stateless runtime (`nifi-stateless/`):** Executes self-contained NiFi flows without persistent repositories for CI or serverless triggers.
* **Edge & C2 protocol (`minifi/`, `c2/`):** Extends collection pipelines to constrained edge hosts under centralized control.
* **Toolkit & Docker (`nifi-toolkit/`, `nifi-docker/`):** Automates TLS setup, CLI flow deployment, and container packaging.
* **Mock & system tests (`nifi-mock/`, `nifi-connector-mock-bundle/`, `nifi-system-tests/`):** Tests processor contracts and cluster HA paths.
* **Bootstrap & commons (`nifi-bootstrap/`, `nifi-commons/`, `nifi-server-api/`):** Handles JVM supervision, shared codecs, and extension SPIs.
* **Why Sharbh uses it as Interop:** Sharbh never embeds a JVM flow canvas inside `srxd`; it inspects or triggers approved NiFi flows read-only via `srx-policy`, blocks unrestricted script/shell processors in `srx-verify`, and keeps sensitive controller-service secrets out of exported flow JSONs (`srx-vault`, `ADR-0008`).

```mermaid
flowchart LR
    Operator["Sharbh / srx-policy"] --> UI["nifi-frontend + REST API"]
    UI --> Core["nifi-framework-bundle (FlowFiles)"]
    Core --> Ext["nifi-extension-bundles / connectors"]
    Core --> Reg["nifi-registry (Versioned Flows)"]
    Minifi["minifi + c2 Edge Agents"] --> Core
    Core --> Guard["Block ExecuteScript / Shell"]
```

---

## Release Notes and Feature Evolution

* **`rel/nifi-2.13.0` (`2026-11-26`, pushed `2026-12-23`, `6,381` stars, `Apache-2.0`):** Latest NiFi `2.x` release with active security and connector maintenance.
* **Preceding tags:** `rel/nifi-2.12.0` (`2026-09-13`) and `rel/nifi-2.11.0` (`2026-08-03`) confirm a steady bi-monthly release train.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config & security:** `nifi.properties`, sensitive property encryption keys, OIDC/SAML/mTLS auth, and `.grype.yaml` scan rules.
* **Flow packaging:** `nifi-registry/` versioned flow JSON exports (strip sensitive controller-service secrets before committing).
* **Build manifests:** `pom.xml`, `nifi-bom/`, `nifi-extension-bom/`, and `pmd-ruleset.xml`.
* **Keybindings:** Visual canvas pan, zoom, and processor shortcuts inside `nifi-frontend/`.

---

## Developer Workflow Analysis

1. **Author flow:** Build pipelines visually inside `nifi-frontend/` with least-privilege processors and strict sensitive-property handling.
2. **Audit dangerous processors:** Disallow unapproved `ExecuteStreamCommand` or `ExecuteScript` nodes inside `srx-verify`.
3. **Promote via registry:** Commit secret-free flow versions through `nifi-registry/` and `nifi-toolkit/`.
4. **Trigger from Sharbh:** Invoke read-only monitoring or approved flow triggers via `srx-policy` and `srx-vault` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,381` stars, `3,029` forks, and `29` open GitHub issues on `apache/nifi` (`Apache-2.0`).
* **FlowFile throughput, provenance disk load, and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `apache/nifi` GitHub repository endpoint as of `2026-12-26`; ASF tracks CVEs through `security@apache.org` and NVD.
* **Script & shell processor RCE:** Any user allowed to configure `ExecuteStreamCommand` or `ExecuteScript` gains arbitrary OS command execution on NiFi nodes.
* **Flow tampering & secret exposure:** Compromised `nifi-registry/` entries or poor sensitive-property key rotation expose credentials across environments.
* **User pain points:** Heavy JVM/disk provenance repository requirements, visual flow JSON merge conflicts, and major `1.x -> 2.x` migration friction.

---

## Architectural Trade-offs and Limitations

* **Turnkey visual data routing + provenance vs. JVM & RCE blast radius:** Drag-and-drop routing and built-in lineage excel for enterprise integration teams, yet script processors and heavy JVM clusters widen operational and security risk.
* **External integration engine:** Sharbh keeps NiFi strictly outside `srxd` as an `Interop` service.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature ASF `Apache-2.0` platform (`6,381` stars, `rel/nifi-2.13.0`) with rich provenance and connectors. | Heavy JVM runtime, disk repositories, and noisy visual flow diffs. |
| Includes `minifi/`, `c2/`, `nifi-registry/`, and `nifi-stateless/` companions. | Script/shell processors carry direct OS command-execution blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| `nifi-stateless/` enables ephemeral pipeline checks alongside `srx-verify`. | `Kestra`, `Airflow`, and cloud-native connectors erode visual canvas share. |
| Strong ASF governance and `.grype.yaml` scanning aid regulated buyers. | Unscoped canvas RBAC enables rapid lateral movement via shell processors. |

* **Strategic takeaway:** Keep Apache NiFi as an external `Interop` routing service gated by `srx-policy`, prohibiting unapproved script/shell processors and enforcing secret-free `nifi-registry/` exports.

---

## Competitive Positioning and TCO

| Dimension | Apache NiFi (`2.13.0`) | Kestra (`v2.1.2`) | Apache Beam (`v2.79.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Visual FlowFile routing | YAML event-driven flows | Unified batch/stream SDK | Multi-surface Rust ADE |
| Runtime | Java (JVM) | Java | Java / Py / Go / TS | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund clustered JVM nodes, fast disks for FlowFile/content/provenance repos, and certificate/key rotation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data integration engineer:** Wants visual routing, retries, backpressure, and end-to-end provenance across heterogeneous systems.
* **Edge developer:** Wants `minifi/` collection agents managed through `c2/` protocols.
* **Security operator:** Wants strict RBAC blocking `ExecuteStreamCommand`/`ExecuteScript` and protected sensitive-property keys.
* **Switching costs and lock-in:** High for hundreds of wired visual processor graphs, custom NAR extensions, and `nifi-registry/` history.

---

## STRIDE Threat Model

| Category | Risk in Apache NiFi (`2.13.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Misconfigured mTLS/OIDC cluster auth | Enforce TLS + OIDC; store creds in `srx-vault` |
| **Tampering** | Unauthorized edits in `nifi-registry/` flows | Require signed PR review before flow promotion |
| **Repudiation** | Live canvas edits bypass audit logs | Monitor flow versions and audit in `srx-telemetry` |
| **Information Disclosure** | Sensitive controller secrets exported in flow JSON | Block raw secret exports; inject via vault |
| **Denial of Service** | Unbounded FlowFile queues fill node disks | Configure strict backpressure and retention caps |
| **Elevation of Privilege** | `ExecuteScript` / `ExecuteStreamCommand` abuse | Disable/RBAC-restrict script and shell processors |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Arbitrary RCE via `ExecuteScript`/`ExecuteStreamCommand` | Critical | Medium | Host OS compromise | Canvas RBAC & policy scan | Remove/restrict script processors; rotate creds |
| Sensitive property key leak or loss | High | Low | Secret compromise or unreadable flows | Key-management audit | Rotate keys; back up offline in vault |
| Provenance/content disk exhaustion | High | Medium | Cluster stall / data drop | Disk usage alert | Tune archive TTLs and queue backpressure |
| `nifi-registry/` drift vs. live canvas | Medium | High | Unreproducible prod flow | Version-state check | Re-sync or roll back via `nifi-toolkit/` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Regulated enterprises, telcos, and government teams routing high-volume operational data streams. |
| **Positioning & Messaging** | Markets automated, traceable, visual dataflow routing with edge `minifi/` support (`nifi.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via ASF releases, `apache/nifi` (`6,381` stars), Docker, and Cloudera/Datavolo distributions. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise vendor distributions price separately (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Zero-code visual canvas pulls ops teams in before expanding to clustered HA and edge `minifi/`. |
| **Ecosystem, Partnerships & Moats** | Deep provenance model, `nifi-extension-bundles/` breadth, and strong government/enterprise footprint. |
| **Retention, Expansion & Risks** | Complex visual flow estates retain orgs; code-first orchestrators (`Kestra`, `Airflow`) win greenfield devs. |

### Sharbh Counter-GTM Playbook

* **Code-first typed flows:** Keep Sharbh workflows Git-reviewable and typed inside `srx-flow` rather than opaque visual JSON graphs.
* **No ambient script-node RCE:** Require explicit `srx-sandbox` approval for any shell/script action (`ADR-0008`).
* **Zero secrets in flow exports:** Enforce `srx-vault` references instead of embedded sensitive-property strings.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache NiFi Effective Today

* Offers a battle-tested `Apache-2.0` visual routing engine (`6,381` stars, `rel/nifi-2.13.0`) with full provenance, `nifi-registry/`, `nifi-stateless/`, and `minifi/`.

### 2. How Sharbh Outperforms or Uses It

* **Policy-gated interop:** Queries/triggers approved NiFi endpoints via `srx-policy` and `srx-vault` while keeping JVM stacks outside `srxd` (`ADR-0008`).
* **Security baseline audit:** Flags unapproved `ExecuteScript`/`ExecuteStreamCommand` processors and leaked secrets in `srx-verify`.
* **Git-native orchestration:** Uses clean-room Rust `srx-flow` for developer-side agent pipelines.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting arbitrary OS execution through configurable script/shell processors on shared canvases.
* Heavy JVM disk-backed provenance repositories inside local ADE tooling.
* Live mutable visual graphs that drift away from Git-reviewed definitions.

---

## Primary Sources

* [apache/nifi Repository (Apache-2.0)](https://github.com/apache/nifi)
* [Apache NiFi Official Site](https://nifi.apache.org/)
* [Apache NiFi `rel/nifi-2.13.0` Release Notes](https://github.com/apache/nifi/releases/tag/rel/nifi-2.13.0)
* [Apache NiFi Security Policy](https://github.com/apache/nifi/blob/main/SECURITY.md)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [Kestra Dossier](../kestra/README.md)
* [Apache Beam Dossier](../beam/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
