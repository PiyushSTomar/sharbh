# Grafana Mimir

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [grafana/mimir](https://github.com/grafana/mimir) *(`grafana.com/oss/mimir`)*
* **Access & License:** Strong network copyleft, **`AGPL-3.0`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.3`) horizontally scalable, multi-tenant Prometheus TSDB (`.claude/`, `.config/`, `.cursor/`, `.github/`, `cmd/`, `development/`, `docs/`, `images/`, `integration/`, `mimir-build-image/`, `operations/`, `packaging/`, `pkg/`, `tools/`, `vendor/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Grafana Mimir** (`grafana/mimir`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `grafana/mimir` | SPDX `AGPL-3.0` | release `mimir-3.2.7` | stars `5,320` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mimir` Go binary (`cmd/`) running monolithic or distributed microservices targets. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless multi-tenant metrics storage backend. |
| **IDE** | Partial | Repository includes `.claude/` and `.cursor/` contributor metadata; no official IDE plugin. |
| **Web** | Partial | Embedded ring/status endpoints; full dashboards live in separate `AGPL-3.0` Grafana UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | Dashboards are served externally. |

### Hidden Flags, Environment Variables, and Wrappers

* **Stable vs. prerelease tag:** Latest stable release is `mimir-3.2.7` (`2026-11-30`), alongside prerelease `mimir-3.3.0-rc.0` (`2026-12-08`).
* **Alertmanager fallback flag:** `-alertmanager.configs.fallback` validation behavior changed in `#17320` and was fixed in `#17435` (`mimir-3.2.7`).
* **Ingester CPU regression (`3.1.0` -> `3.2.7`):** PR `#17555` stopped per-tenant TSDBs from reloading blocks and m-mapping head chunks every second instead of every minute.
* **Agent config metadata:** Source tree ships `.claude/` and `.cursor/` directories.

---

## Core Concepts and Technical Mechanisms

* **Multi-tenant Prometheus TSDB (`pkg/`, `cmd/`):** Forked from Cortex to provide horizontally scalable, object-store-backed metric ingestion and PromQL querying.
* **Cloud object-store SDKs (`go.mod`):** Pulls `aws-sdk-go-v2/service/s3` (`v1.104.0`), `cloud.google.com/go/storage` (`v1.62.3`), and `azure-sdk-for-go/sdk/storage/azblob` (`v1.8.4`).
* **Simulation and property testing (`go.mod`):** Includes `antithesis-sdk-go` and `cortexproject/promqlsmith` for reliability and PromQL query tests.
* **Alertmanager fallback validation fix (`mimir-3.2.7`, `#17435`):** Fixes tenants without config receiving no Alertmanager when `-alertmanager.configs.fallback` fails `#17320` load-time validation.
* **TSDB reload CPU fix (`mimir-3.2.7`, `#17555`):** Restores per-minute reload intervals instead of every-second block reloads and head-chunk m-mapping introduced in `3.1.0`.
* **Microservices and monolithic modes:** Supports single-binary testing or split `distributor`, `ingester`, `querier`, `store-gateway`, and `compactor` pools.
* **Operations and packaging (`operations/`, `packaging/`):** Ships Jsonnet mixins and Kubernetes deployment templates for Grafana Cloud-aligned topologies.
* **`AGPL-3.0` strong network copyleft:** Requires disclosing corresponding source code for modified network services, blocking clean inclusion in Sharbh's `Apache-2.0` ecosystem.
* **Cortex divergence:** Competes directly with CNCF `Apache-2.0` [Cortex](../cortex/README.md) (`5,887` stars) and [Thanos](../thanos/README.md) (`14,317` stars).
* **Clean-room boundary:** Zero source code, schemas, templates, or runtime linkage enter Sharbh.
* **Why Sharbh disqualifies it:** Sharbh excludes Mimir strictly due to `AGPL-3.0` strong network copyleft (`ADR-0008`), routing Prometheus long-term `Interop` to `Apache-2.0` [Cortex](../cortex/README.md), [Thanos](../thanos/README.md), or [VictoriaMetrics](../victoriametrics/README.md) via `srx-telemetry`.

```mermaid
flowchart LR
    Prom["Prometheus Remote Write"] --> Mimir["Grafana Mimir mimir-3.2.7 (AGPL-3.0 Disqualified)"]
    Srx["Sharbh srx-telemetry (Apache-2.0 Core)"] --> Alt["Cortex / Thanos / VictoriaMetrics (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`mimir-3.2.7` (`2026-11-30`, pushed `2026-12-24`, `5,320` stars, `905` forks, `AGPL-3.0`):** Fixed Alertmanager fallback validation (`#17435`, `#17320`) and ingester/block-builder every-second TSDB reload CPU regression from `3.1.0` (`#17555`).
* **Upcoming line:** `mimir-3.3.0-rc.0` (`2026-12-08`) previews the next minor release.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/grafana/mimir`, `go 1.27.3`, S3/GCS/Azure Blob SDKs, `promqlsmith`, `LICENSE` (`AGPL-3.0`).
* **Repository layout:** `.claude/`, `.config/`, `.cursor/`, `.github/`, `cmd/`, `development/`, `docs/`, `images/`, `integration/`, `mimir-build-image/`, `operations/`, `packaging/`, `pkg/`, `tools/`, `vendor/`.
* **Configuration surface:** YAML configuration and flags such as `-alertmanager.configs.fallback`, tenant limits, and object-store bucket configs (documented for architectural study only).
* **Keybindings:** None (headless cluster daemon).

---

## Developer Workflow Analysis

1. **Block `AGPL-3.0` linkage:** Do not embed, vendor, or copy Mimir code, schemas, or Helm/Jsonnet templates inside Sharbh.
2. **Route permissive `Interop` elsewhere:** Recommend `Apache-2.0` [Cortex](../cortex/README.md), [Thanos](../thanos/README.md), or [VictoriaMetrics](../victoriametrics/README.md) for long-term Prometheus storage.
3. **Keep Sharbh telemetry neutral:** Emit standard bounded `/metrics` and `OTLP` formats from `srx-telemetry` (`ADR-0008`).
4. **Track CPU regressions in public designs:** Learn from `#17555` by testing reload cadences explicitly in Sharbh background loops.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,320` stars and `905` forks on `grafana/mimir` (`AGPL-3.0`), release `mimir-3.2.7`.
* **Query latency, ingestion rate, and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `grafana/mimir` as of `2026-12-24`.
* **Copyleft legal risk:** `AGPL-3.0` triggers source-disclosure obligations for modified network-facing services.
* **Operational bug impact:** `#17555` caused heavy CPU spikes across `3.1.0`–`3.2.6` via every-second head-chunk m-mapping; `#17435` broke fallback Alertmanager tenants.
* **User pain points:** `AGPL-3.0` compliance reviews, complex Grafana LGTM stack operations, and multi-service upgrades.

---

## Architectural Trade-offs and Limitations

* **High-scale multi-tenant TSDB vs. `AGPL-3.0` copyleft:** Mimir delivers mature Prometheus scale, yet its `AGPL-3.0` license disqualifies it from Sharbh code, template, or runtime coupling.
* **Permissive parity exists:** `Apache-2.0` [Cortex](../cortex/README.md) and [Thanos](../thanos/README.md) satisfy identical use cases without copyleft friction.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Tightly aligned with the Grafana LGTM stack (`5,320` stars, `905` forks) and active `mimir-3.2.7` engineering. | **`AGPL-3.0` strong network copyleft** disqualifies Sharbh code, template, or runtime linkage. |
| Broad S3/GCS/Azure object storage support and simulation testing (`antithesis-sdk-go`). | Every-second TSDB reload CPU regression (`#17555`) affected `3.1.0`–`3.2.6`. |

| Opportunities | Threats |
| :--- | :--- |
| Public architecture lessons (tenant isolation, fallback validation) inform clean-room telemetry hygiene. | Permissive `Apache-2.0` [Cortex](../cortex/README.md) and [Thanos](../thanos/README.md) avoid `AGPL-3.0` legal review. |
| Standard Prometheus remote-write wire format keeps external teams interoperable. | Legal-sensitive enterprises standardize away from `AGPL-3.0` observability servers. |

* **Strategic takeaway:** Keep Mimir strictly `Disqualified` under `AGPL-3.0` and point Sharbh users to `Apache-2.0` [Cortex](../cortex/README.md), [Thanos](../thanos/README.md), or [VictoriaMetrics](../victoriametrics/README.md).

---

## Competitive Positioning and TCO

| Dimension | Grafana Mimir (`mimir-3.2.7`) | Cortex (`v1.22.0`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- |
| Primary license | `AGPL-3.0` (`Disqualified`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Multi-tenant Prometheus TSDB | Multi-tenant Prometheus + Parquet | Local bounded `/metrics` + OTLP |
| Pricing / cost | `$0` OSS (copyleft cost) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Extensibility | Tenant limits + Jsonnet | Tenant limits + Parquet | Rust traits + `OTLP` |

* **Operational TCO:** `AGPL-3.0` legal review and commercial dual-licensing raise TCO relative to `Apache-2.0` Cortex or Thanos.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Observability engineer:** Wants multi-tenant Prometheus retention paired with Grafana dashboards.
* **SRE operator:** Wants predictable CPU usage and safe Alertmanager fallback configs (`#17435`, `#17555`).
* **Legal / compliance team:** Screens out `AGPL-3.0` network copyleft before approving platform standards.
* **Switching costs and lock-in:** Moderate to high once multi-year TSDB blocks and Jsonnet mixins anchor Grafana Cloud or self-hosted stacks; migration to `Apache-2.0` Cortex requires config parity checks, while churn triggers include `AGPL-3.0` policy bans.

---

## STRIDE Threat Model

| Category | Risk in Grafana Mimir (`mimir-3.2.7`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged tenant headers on remote write | Zero Mimir runtime linkage inside Sharbh |
| **Tampering** | Copyleft contamination via copied configs | Strictly ban Mimir code/templates in repo |
| **Repudiation** | Missing tenant attribution on reloads | Audit Sharbh exporter config in Git |
| **Information Disclosure** | Cross-tenant query/label leaks | Emit fixed-enum non-PII labels only |
| **Denial of Service** | Every-second TSDB reload CPU burn (`#17555`) | Enforce reload-interval invariants in `srx` |
| **Elevation of Privilege** | Broad object-store IAM keys | Scope external buckets externally |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AGPL-3.0` license contamination | High | Low | Legal/relicense exposure | `cargo xtask` license check | Reject/remove copied code immediately |
| Every-second TSDB reload (`#17555`) | Medium | Medium | High ingester CPU burn | CPU/reload metrics | Upgrade externally to `mimir-3.2.7+` |
| Fallback Alertmanager drop (`#17435`) | Medium | Low | Silent missing alerts | Load-validation alert | Upgrade to `mimir-3.2.7+` |
| Cross-tenant cardinality spike | Medium | High | Cluster OOM | Active-series caps | Use bounded labels in `srx-telemetry` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises standardized on the Grafana LGTM stack needing petabyte-scale Prometheus storage. |
| **Positioning & Messaging** | Markets "horizontally scalable, highly available, multi-tenant, long-term storage for Prometheus" (`grafana.com/oss/mimir/`). |
| **Distribution & Acquisition Channels** | Distributed via `grafana/mimir` (`5,320` stars), Grafana Cloud, Helm charts, and Jsonnet mixins. |
| **Pricing, Packaging & Monetization** | Free `AGPL-3.0` OSS (`$0`); commercial Grafana Cloud Metrics revenue reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-core SaaS funnel: users trial `AGPL-3.0` Mimir locally, then offload complex cluster operations onto Grafana Cloud. |
| **Ecosystem, Partnerships & Moats** | Integrated Grafana LGTM ecosystem, `antithesis-sdk-go` testing, and Grafana brand reach. |
| **Retention, Expansion & Risks** | Multi-year metric retention anchors accounts; `AGPL-3.0` pushes permissive-first buyers to Cortex or Thanos. |

### Sharbh Counter-GTM Playbook

* **Zero-copyleft alternative positioning:** Direct Sharbh users to `Apache-2.0` [Cortex](../cortex/README.md), [Thanos](../thanos/README.md), or [VictoriaMetrics](../victoriametrics/README.md).
* **Open-protocol interoperability:** Keep `srx-telemetry` on standard Prometheus `/metrics` and `OTLP` so external teams retain choice without Sharbh linking `AGPL-3.0`.
* **Clean-room boundary:** Forbid copying Mimir source, schemas, or Jsonnet templates (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Grafana Mimir Effective Today

* Scales Prometheus multi-tenancy efficiently across S3/GCS/Azure with active engineering (`mimir-3.2.7`, `5,320` stars).

### 2. How Sharbh Outperforms or Uses It

* **Strict `Apache-2.0` purity:** Rejects `AGPL-3.0` code and runtime coupling completely (`srx-telemetry`, `srx-policy`, `ADR-0008`).
* **Permissive ecosystem routing:** Recommends `Apache-2.0` [Cortex](../cortex/README.md) and [Thanos](../thanos/README.md) for long-term metrics `Interop`.
* **Bounded local telemetry:** Keeps developer machines free of distributed TSDB clusters.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* `AGPL-3.0` strong network copyleft restricting permissive `Apache-2.0` reuse.
* Reload-loop regressions spinning TSDB block maps every second (`#17555`).
* Funneling local observability complexity into cloud-managed multi-service stacks.

---

## Primary Sources

* [grafana/mimir Repository (AGPL-3.0)](https://github.com/grafana/mimir)
* [Grafana Mimir Official Page](https://grafana.com/oss/mimir/)
* [Grafana Mimir `mimir-3.2.7` Release Notes](https://github.com/grafana/mimir/releases/tag/mimir-3.2.7)

---

## Cross-References

* [Cortex Dossier](../cortex/README.md)
* [Thanos Dossier](../thanos/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Grafana Dossier](../grafana/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
