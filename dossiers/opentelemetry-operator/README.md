# OpenTelemetry Operator

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [open-telemetry/opentelemetry-operator](https://github.com/open-telemetry/opentelemetry-operator) *(`github.com/open-telemetry/opentelemetry-operator`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.3`) Kubernetes operator managing OpenTelemetry Collector and auto-instrumentation (`.agents/`, `.chloggen/`, `.ci/`, `.claude/`, `.github/`, `apis/`, `autoinstrumentation/`, `bundle/`, `cmd/`, `config/`, `docs/`, `hack/`, `internal/`, `pkg/`, `scripts/`, `tests/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenTelemetry Operator** (`open-telemetry/opentelemetry-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-telemetry/opentelemetry-operator` | SPDX `Apache-2.0` | release `v0.165.0` | stars `1,800` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Operator binary (`cmd/`) driven by Kubernetes CRDs, webhooks, and Helm/bundle manifests (`bundle/`, `config/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes operator. |
| **IDE** | Partial | Repository includes `.agents/` and `.claude/` contributor metadata; no official IDE plugin. |
| **Web** | None | No built-in admin web UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Retracted release (`go.mod`):** Module explicitly marks `retract v1.51.0`.
* **Agent metadata dirs:** Repository tracks `.agents/` and `.claude/` alongside `.chloggen/`.
* **TargetAllocator filter flag (`v0.165.0`):** Applies `--annotations-filter` to generated TargetAllocators (`#5996`) and adds a default `PodDisruptionBudget` (`#5974`).
* **CRD conversion webhook hazard (`GHSA-m2j3-hx6v-pcqh`):** Medium-severity `2026-11-30` advisory warns the webhook silently drops `DenyFSAccessThroughSMs`, disabling the `CVE-2026-47701` defense.

---

## Core Concepts and Technical Mechanisms

* **Collector lifecycle CRDs (`apis/`, `internal/`, `pkg/`):** Manages `OpenTelemetryCollector`, `Instrumentation`, and `OpAMPBridge` deployments across Kubernetes clusters.
* **Auto-instrumentation injection (`autoinstrumentation/`):** Injects language agents for Java (`v2.34.0`), .NET (`v1.20.0`), Node.js (`v0.83.1`), Python (`v0.66b3`), Ruby (`v0.1.0`), Go (`v0.24.0`), PHP (`1.5.0`), Apache Httpd, and Nginx.
* **OpAMP Bridge TLS fix (`v0.165.0`, `#6006`):** Preserves TLS settings for connections made by the standalone OpAMP Bridge.
* **Collector port-name race fix (`v0.165.0`, `#5989`, `#5808`):** Eliminates concurrent mutation of shared receiver port defaults and emits safe `port-<number>` names for invalid Kubernetes component names.
* **Mount-preservation fix (`v0.165.0`, `#2846`):** Leaves non-config mounts whose path merely contains Nginx/Httpd config directories as substrings on the application container.
* **TargetAllocator hardening (`v0.165.0`):** Applies `--annotations-filter` (`#5996`) and adds a default `PodDisruptionBudget` for per-node allocation (`#5974`).
* **Dependency graph (`go.mod`):** Pulls `cert-manager` (`v1.21.3`), `gin` (`v1.12.0`), and `buraksezer/consistent` (`v1.1.0`) on `go 1.26.3`.
* **Local file-read advisory (`GHSA-cxh2-4639-vmc5` / `CVE-2026-47701`):** High-severity `2026-06-10` flaw lets TargetAllocator `ServiceMonitor` `bearerTokenFile` read arbitrary local files.
* **ClusterRole escalation (`GHSA-p4gc-7pgp-f452`, `2026-10-12`):** High-severity flaw lets `k8s_cluster` receiver auto-generated `ClusterRole` escalate a namespace user to cluster-wide read.
* **Webhook defense bypass (`GHSA-m2j3-hx6v-pcqh`, `2026-11-30`):** Medium-severity flaw drops `DenyFSAccessThroughSMs` during CRD conversion, re-enabling `CVE-2026-47701`.
* **Why Sharbh uses it as Interop:** Sharbh checks `OpenTelemetryCollector` CRDs, `DenyFSAccessThroughSMs`, and auto-generated RBAC read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping Go operators outside the pure-Rust ADE.

```mermaid
flowchart LR
    CRD["OpenTelemetryCollector / Instrumentation CRDs"] --> Op["OTel Operator v0.165.0 (Apache-2.0)"]
    Op --> Col["OTel Collector v0.165.0 + TargetAllocator"]
    CRD --> Srx["Sharbh srx-verify RBAC and Webhook Audit"]
```

---

## Release Notes and Feature Evolution

* **`v0.165.0` (`2026-12-03`, pushed `2026-12-24`, `1,800` stars, `723` forks, `Apache-2.0`):** Fixed concurrent port-name race (`#5989`), `port-<number>` naming (`#5808`), OpAMP Bridge TLS preservation (`#6006`), substring mount handling (`#2846`), TargetAllocator `--annotations-filter` (`#5996`), and per-node PDB (`#5974`). Bundles Collector and Contrib `v0.165.0`.
* **Earlier release:** `v0.164.0` (`2026-11-25`) preceded `v0.165.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/open-telemetry/opentelemetry-operator`, `go 1.26.3`, `retract v1.51.0`, `cert-manager v1.21.3`, `gin v1.12.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.agents/`, `.claude/`, `apis/`, `autoinstrumentation/`, `bundle/`, `cmd/`, `config/`, `docs/`, `hack/`, `internal/`, `pkg/`, `scripts/`, `tests/`.
* **Configuration surface:** Kubernetes CRDs (`OpenTelemetryCollector`, `Instrumentation`, `OpAMPBridge`), `DenyFSAccessThroughSMs`, `--annotations-filter`, and `cert-manager` webhook TLS.
* **Keybindings:** None (operator and CRD workflow).

---

## Developer Workflow Analysis

1. **Pin `v0.165.0+` and verify `DenyFSAccessThroughSMs`:** Confirm CRD conversion webhooks do not drop `CVE-2026-47701` protections (`GHSA-m2j3-hx6v-pcqh`).
2. **Disable auto-generated `ClusterRole` escalation:** Restrict `k8s_cluster` receiver RBAC strictly in multi-tenant clusters (`GHSA-p4gc-7pgp-f452`).
3. **Audit `ServiceMonitor` `bearerTokenFile` paths:** Block arbitrary local file reads inside TargetAllocator configs (`CVE-2026-47701`).
4. **Emit standard `OTLP` from Sharbh:** Keep `srx-telemetry` independent of Kubernetes auto-instrumentation webhooks (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,800` stars and `723` forks on `open-telemetry/opentelemetry-operator` (`Apache-2.0`), release `v0.165.0`.
* **Reconciliation latency and operator RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-cxh2-4639-vmc5` / `CVE-2026-47701` (High, `2026-06-10`):** TargetAllocator `ServiceMonitor` `bearerTokenFile` reads arbitrary local files.
* **`GHSA-p4gc-7pgp-f452` (High, `2026-10-12`):** `k8s_cluster` receiver auto-generated `ClusterRole` escalates namespace user to cluster-wide read.
* **`GHSA-m2j3-hx6v-pcqh` (Medium, `2026-11-30`):** CRD conversion webhook silently drops `DenyFSAccessThroughSMs`, disabling `CVE-2026-47701` defense.
* **User pain points:** Multi-tenant RBAC escalation traps, conversion-webhook version skew, and managing nine distinct language auto-instrumentation images.

---

## Architectural Trade-offs and Limitations

* **Zero-touch Kubernetes observability vs. webhook/RBAC blast radius:** Auto-instrumentation and auto-generated RBAC save developer boilerplate, yet created three `2026` escalation/file-read advisories.
* **External cluster operator:** Sharbh emits `OTLP` natively and never embeds Go operators inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official CNCF/OpenTelemetry `Apache-2.0` Kubernetes operator (`1,800` stars, `723` forks) spanning `9` auto-instrumentation runtimes. | Three `2026` security flaws: arbitrary file read (`CVE-2026-47701`), `ClusterRole` escalation (`GHSA-p4gc-7pgp-f452`), and dropped defense field (`GHSA-m2j3-hx6v-pcqh`). |
| Tight `v0.165.0` sync with Collector/Contrib `v0.165.0` and OpAMP Bridge TLS fixes (`#6006`). | Smaller star base and heavy CRD conversion/webhook maintenance complexity. |

| Opportunities | Threats |
| :--- | :--- |
| Standard Kubernetes control plane managing [OpenTelemetry Collector](../otel-collector/README.md) fleets fed by Sharbh `OTLP`. | Direct Helm/manifest Collector deploys avoid webhook and auto-RBAC complexity. |
| `--annotations-filter` and PDB defaults tighten production TargetAllocator ops. | Multi-tenant teams ban auto-generated `ClusterRole` controllers. |

* **Strategic takeaway:** Model OpenTelemetry Operator strictly as external `Apache-2.0` `Interop`, auditing `DenyFSAccessThroughSMs` and auto-RBAC inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | OTel Operator (`v0.165.0`) | OTel Collector (`v0.167.0`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | K8s Collector + injection op | Standalone `OTLP` pipeline | Local bounded `/metrics` + OTLP |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Mirror 9+ agent images | Supported | Fail-closed local-first default |
| Extensibility | CRDs + OpAMP + webhooks | Receivers/exporters | Rust traits + `OTLP` |

* **Operational TCO:** `$0` OSS license cost; webhook TLS, `cert-manager`, and `9`-runtime agent updates drive ops effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative Kubernetes Collector deployments and zero-code tracing injection across polyglot teams.
* **Observability SRE:** Wants TargetAllocator scraping with PDBs and safe OpAMP Bridge TLS (`#6006`).
* **Security engineer:** Wants `DenyFSAccessThroughSMs` preserved across CRD upgrades (`GHSA-m2j3-hx6v-pcqh`).
* **Switching costs and lock-in:** Low for standard `OTLP` app code, moderate for `OpenTelemetryCollector` CRDs and auto-instrumentation annotations; RBAC/webhook churn can push teams toward static Collector Helm charts.

---

## STRIDE Threat Model

| Category | Risk in OTel Operator (`v0.165.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | OpAMP TLS settings dropped (`< v0.165.0`) | Require `v0.165.0+` (`#6006`) |
| **Tampering** | Webhook drops `DenyFSAccessThroughSMs` | Audit converted CRD YAML in `srx-verify` |
| **Repudiation** | Unlogged auto-RBAC generation | Review generated RBAC in Git PRs |
| **Information Disclosure** | `bearerTokenFile` local file read (`CVE-2026-47701`) | Enforce `DenyFSAccessThroughSMs` + patched builds |
| **Denial of Service** | Concurrent port-name race breaks Services | Pin `v0.165.0+` (`#5989`, `#5808`) |
| **Elevation of Privilege** | `k8s_cluster` `ClusterRole` escalation | Disable auto-RBAC in multi-tenant namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `bearerTokenFile` arbitrary read (`CVE-2026-47701`) | High | Medium | Host/pod secret read | Webhook + CRD audit | Enable `DenyFSAccessThroughSMs`; patch |
| Dropped defense field (`GHSA-m2j3-hx6v-pcqh`) | High | Medium | Silent regression on upgrade | Post-upgrade CRD diff | Pin patched webhook; verify spec |
| `k8s_cluster` `ClusterRole` escalation | High | Medium | Cluster-wide read exposure | RBAC audit | Use explicit least-privilege roles |
| Substring mount hijack (`< v0.165.0`, `#2846`) | Medium | Low | Broken app container mount | Pod startup check | Upgrade to `v0.165.0+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform and observability teams standardizing polyglot OpenTelemetry collection. |
| **Positioning & Messaging** | Markets "Kubernetes Operator for OpenTelemetry Collector" (`v0.165.0`) under CNCF `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `open-telemetry/opentelemetry-operator` (`1,800` stars), OperatorHub, Helm, and CNCF. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Ecosystem pull: teams adopting OTel Collector on Kubernetes add the operator for auto-instrumentation. |
| **Ecosystem, Partnerships & Moats** | Official OpenTelemetry governance and `9`-language injection catalog. |
| **Retention, Expansion & Risks** | Annotation simplicity retains teams; `2026` RBAC/webhook advisories drive careful review. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Audit Collector CRDs and security fields read-only inside `srx-verify`.
* **Zero-lock-in land-and-expand path:** Emit pure-Rust `OTLP` natively from `srx-telemetry` without requiring operator webhooks.
* **Boundary messaging:** Enforce `DenyFSAccessThroughSMs`, audit auto-generated `ClusterRole` bindings, and keep Go operators outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenTelemetry Operator Effective Today

* Automates `OpenTelemetryCollector` fleets and `9`-language auto-instrumentation under `Apache-2.0` (`v0.165.0`, `1,800` stars).

### 2. How Sharbh Outperforms or Uses It

* **CRD security auditing:** `srx-verify` flags missing `DenyFSAccessThroughSMs` and auto-generated `ClusterRole` escalations (`srx-policy`, `srxd`, `ADR-0008`).
* **Native `OTLP` emission:** Eliminates mutating webhooks and JS/JVM/Python injection agents on developer hosts.
* **Silent-drop defense:** Never drops security-critical fields during config conversion or migration.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Silently dropping a CVE-mitigation flag during schema/CRD conversion (`GHSA-m2j3-hx6v-pcqh`).
* Auto-generating cluster-wide read `ClusterRole` bindings for namespace-scoped users (`GHSA-p4gc-7pgp-f452`).
* Allowing untrusted config fields (`bearerTokenFile`) to read arbitrary local files (`CVE-2026-47701`).

---

## Primary Sources

* [open-telemetry/opentelemetry-operator Repository (Apache-2.0)](https://github.com/open-telemetry/opentelemetry-operator)
* [OpenTelemetry Operator `v0.165.0` Release Notes](https://github.com/open-telemetry/opentelemetry-operator/releases/tag/v0.165.0)
* [GHSA-m2j3-hx6v-pcqh (Dropped `DenyFSAccessThroughSMs`)](https://github.com/open-telemetry/opentelemetry-operator/security/advisories/GHSA-m2j3-hx6v-pcqh)
* [GHSA-p4gc-7pgp-f452 (`k8s_cluster` `ClusterRole` Escalation)](https://github.com/open-telemetry/opentelemetry-operator/security/advisories/GHSA-p4gc-7pgp-f452)
* [GHSA-cxh2-4639-vmc5 (`CVE-2026-47701`)](https://github.com/open-telemetry/opentelemetry-operator/security/advisories/GHSA-cxh2-4639-vmc5)

---

## Cross-References

* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [Jaeger Dossier](../jaeger/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
