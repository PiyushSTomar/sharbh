# OpenObserve

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [openobserve/openobserve](https://github.com/openobserve/openobserve) *(`openobserve.ai`)*
* **Access & License:** Copyleft, **`AGPL-3.0`** (`LICENSE`)
* **Language / Stack:** **Rust** + **TypeScript** observability platform (`src/`, `web/`, `config/`, `deploy/`, `scripts/`, `tests/`, `qa-reports/`, `cross/`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `Cross.oss.toml`, `Cross.ent.toml`, `openobserve.cdx.xml`, `.gitleaks.toml`, `AGENTS.md`, `CONTEXT.md`, `SECURITY.md`, `opencode.jsonc`, `download.sh`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **OpenObserve** (`openobserve/openobserve`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openobserve/openobserve` | SPDX `AGPL-3.0` | release `v1.3.0` | stars `23,512` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Single-binary `openobserve` server launched with env vars and `config/` settings. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Browser-delivered web dashboard bundled inside the binary. |
| **IDE** | Partial | Ships `AGENTS.md`, `CONTEXT.md`, `.agents/`, `.claude/`, and `opencode.jsonc`. |
| **Web** | Full | TypeScript/Vue web console (`web/`) for logs, metrics, traces, RUM, replays, and LLM traces. |
| **Mobile** | Partial | Collects Android/iOS RUM telemetry; no mobile operator app. |
| **Tablet** | Partial | Responsive browser console viewing. |
| **TV** | Partial | Browser dashboard views suit monitoring displays. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `zinclabs/openobserve` redirects on GitHub to `openobserve/openobserve`.
* **Verified repository scale:** `23,512` stars, `1,246` forks, and `207` open issues on `openobserve/openobserve`.
* **Copyleft license block:** Root `LICENSE` enforces **`AGPL-3.0`**, disqualifying code, prompt, template, schema, and primary runtime linkage inside Sharbh's **`Apache-2.0`** core.
* **OSS vs. Enterprise cross builds:** Ships `Cross.oss.toml`, `Cross.ent.toml`, and CycloneDX SBOM `openobserve.cdx.xml`.

---

## Core Concepts and Technical Mechanisms

* **Single-binary Rust engine (`src/`):** Stores logs, metrics, traces, RUM, session replays, SLOs, and LLM observability on object storage.
* **Copyleft license gate (`LICENSE`):** **`AGPL-3.0`** network-copyleft terms bar linkage inside Sharbh's `Apache-2.0` workspace.
* **Bundled web UI (`web/`):** Serves TypeScript dashboards, SQL/VRL search, alert rules, and pipeline editors directly from the server.
* **Dependency & secret hygiene (`deny.toml`, `.gitleaks.toml`, `openobserve.cdx.xml`):** Tracks Rust crate audits, secret scanning, and SBOM inventory.
* **Deployment manifests (`deploy/`, `config/`, `.env.example`):** Configures single-node and clustered Kubernetes/object-storage deployments.
* **Cross-compilation targets (`cross/`, `Cross.oss.toml`, `Cross.ent.toml`):** Separates OSS and enterprise release build matrices.
* **QA & test harnesses (`tests/`, `qa-reports/`, `coverage.sh`):** Publishes automated verification and release quality reports.
* **Scripts & installers (`scripts/`, `download.sh`, `downloadO2.sh`):** Provides shell download helpers (verify signatures; avoid blind curl-pipe execution).
* **Agent config files (`AGENTS.md`, `CONTEXT.md`, `.agents/`, `.claude/`, `opencode.jsonc`, `opencode.ci.jsonc`):** Guides AI coding workflows inside the repository.
* **Rust toolchain pins (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rustfmt.toml`, `rust-toolchain.toml`, `build.rs`):** Manages workspace builds and lints.
* **Why Sharbh marks it Disqualified:** **`AGPL-3.0`** is strictly excluded by `AGENTS.md` Section 1 from code, prompt, template, schema, and primary runtime linkage; Sharbh emits telemetry over open **`OTLP`** (`srx-telemetry`) into permissive backends such as **`ClickStack`/`HyperDX`** (`MIT`), `Prometheus`, or `OpenSearch` (`Apache-2.0`) (`ADR-0008`).

```mermaid
flowchart LR
    Repo["OpenObserve v1.3.0 (AGPL-3.0)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (AGPL-3.0 Excluded)"]
    Sharbh["Sharbh / srx-telemetry"] --> OTLP["Open OTLP Exporter"]
    OTLP --> Alt["HyperDX / ClickStack (MIT) / OpenSearch"]
```

---

## Release Notes and Feature Evolution

* **`v1.3.0` (`2026-12-23`, pushed `2026-12-25`, `23,512` stars, `AGPL-3.0`):** Latest minor release of the single-binary observability platform.
* **Preceding tags:** `v1.3.0-rc3` (`2026-12-21`), `v1.3.0-rc2` (`2026-12-15`), and `v1.2.0` show rapid shipping cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace files:** `Cargo.toml`, `Cargo.lock`, `deny.toml`, `Cross.oss.toml`, `Cross.ent.toml`, `.gitleaks.toml`, and `config/`.
* **Trust scope:** Exclude `OpenObserve` source code, schemas, prompts, and binaries strictly from Sharbh distributions.
* **Keybindings:** Browser log/trace explorer shortcuts inside `web/`.

---

## Developer Workflow Analysis

1. **Enforce `AGPL-3.0` gate:** Block `openobserve/openobserve` from workspace dependencies and runtime linkage (`Disqualified`).
2. **Emit open `OTLP`:** Export Sharbh logs, metrics, and traces strictly through `srx-telemetry` using `OTLP` (`ADR-0008`).
3. **Select permissive backend:** Route self-hosted telemetry to **`ClickStack`/`HyperDX`** (`MIT`), `Prometheus`, or `OpenSearch` (`Apache-2.0`).
4. **Scrub local secrets:** Strip tokens and private paths locally before any `OTLP` export leaves the workstation.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `23,512` stars, `1,246` forks, and `207` open issues on `openobserve/openobserve` (`AGPL-3.0`).
* **Storage compression claims & ingestion RSS:** `Unmeasured` inside the Sharbh harness (do not cite unverified marketing multipliers).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md` and NVD for current CVEs (no CVEs invented).
* **Network-copyleft compliance risk:** **`AGPL-3.0`** triggers strict source-disclosure obligations across networked services and modifications.
* **VRL/pipeline & RUM privacy risk:** Ingesting unredacted RUM session replays or LLM prompts risks storing sensitive tokens or PII in object storage.
* **User pain points:** **`AGPL-3.0`** commercial licensing friction, `Cross.ent.toml` enterprise split, and rapid RC churn.

---

## Architectural Trade-offs and Limitations

* **Single-binary Rust observability UX vs. `AGPL-3.0` copyleft:** Low-ops object-storage deployment is attractive, yet **`AGPL-3.0`** and enterprise feature gating exclude clean permissive integration.
* **Hard disqualification:** Sharbh excludes OpenObserve strictly under `AGENTS.md` Section 1.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast single-binary Rust observability stack (`23,512` stars, `v1.3.0`). | **`AGPL-3.0`** copyleft bars linkage inside `Apache-2.0` platforms. |
| Covers logs, metrics, traces, RUM, replays, SLOs, and LLM observability. | Split OSS/enterprise build tracks (`Cross.oss.toml` vs. `Cross.ent.toml`). |

| Opportunities | Threats |
| :--- | :--- |
| Validates strong demand for low-cost object-storage `OTLP` platforms. | Permissive **`ClickStack`/`HyperDX`** (`MIT`) and `OpenSearch` (`Apache-2.0`) remove copyleft risk. |
| Enterprise cloud captures orgs willing to pay commercial waivers. | Unscrubbed LLM/RUM ingestion raises privacy and breach liability. |

* **Strategic takeaway:** Keep OpenObserve strictly **`Disqualified`** (`AGPL-3.0`), routing Sharbh `OTLP` telemetry to permissive **`ClickStack`/`HyperDX`** (`MIT`), `Prometheus`, or `OpenSearch` (`Apache-2.0`).

---

## Competitive Positioning and TCO

| Dimension | OpenObserve (`v1.3.0`) | HyperDX / ClickStack (`2.49.0`) | Sentry (`api@4.14.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `AGPL-3.0` (`Disqualified`) | `MIT` | `FSL-1.1-Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Single-binary observability | OTel + ClickHouse stack | Error tracking & APM | Multi-surface Rust ADE |
| Runtime | Rust + TypeScript | TS + ClickHouse + OTel | Python + TS + Kafka/CH | Pure Rust |
| Pricing / cost | `$0` AGPL / paid EE | `$0` OSS (`MIT`) | `FSL` / paid SaaS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** AGPL deployments incur legal review or commercial waiver costs plus object storage and compute; permissive `MIT`/`Apache-2.0` alternatives avoid copyleft waivers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE engineer:** Wants unified logs, metrics, and traces on object storage with minimal cluster ops.
* **AI platform developer:** Wants LLM observability correlated with request traces and SLO alerts.
* **Security operator:** Wants unambiguous `Apache-2.0`/`MIT` licensing and scrubbed `OTLP` exports.
* **Switching costs and lock-in:** Low for standard `OTLP` exporters; moderate for custom VRL pipelines, dashboards, and stored Parquet partitions.

---

## STRIDE Threat Model

| Category | Risk in OpenObserve (`v1.3.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Weak ingestion tokens across RUM/OTLP | Use open `OTLP` with TLS + `srx-vault` tokens |
| **Tampering** | `AGPL-3.0` code enters `Apache-2.0` repo | Enforce `Disqualified` license gate |
| **Repudiation** | Unaudited pipeline or alert edits | Audit telemetry config changes in `srx-telemetry` |
| **Information Disclosure** | Unscrubbed LLM prompts or RUM replays | Scrub secrets/PII locally before export |
| **Denial of Service** | High-volume log floods fill object storage | Rate-limit exporter batches in `srx-telemetry` |
| **Elevation of Privilege** | `AGPL-3.0` copyleft compliance breach | Route strictly to permissive `MIT`/`Apache-2.0` peers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AGPL-3.0` contamination in repo | High | Low | Legal/license violation | Cargo license audit | Remove dep; route to `ClickStack`/`OpenSearch` |
| Sensitive RUM/LLM prompt leakage | Critical | Medium | Customer/secret exposure | Export scrubber check | Rotate keys; disable raw payload capture |
| Unbounded object-storage bill spike | Medium | Medium | Budget overrun | Ingestion quota alert | Apply retention and sampling caps |
| Shell installer (`download.sh`) hijack | High | Low | Host compromise | Install policy check | Avoid curl-pipe installs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering and SRE teams cutting Datadog/Splunk spend via object-storage observability. |
| **Positioning & Messaging** | Markets single-binary observability for logs, metrics, traces, RUM, and LLM telemetry (`openobserve.ai`). |
| **Distribution & Acquisition Channels** | Distributed via `openobserve/openobserve` (`23,512` stars), Docker, Helm, and OpenObserve Cloud. |
| **Pricing, Packaging & Monetization** | **`AGPL-3.0`** OSS (`$0`); enterprise waiver and Cloud pricing are `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Low-friction single-binary trial pulls teams into enterprise RBAC/support waivers. |
| **Ecosystem, Partnerships & Moats** | Large star base (`23,512`), Rust binary speed, and broad telemetry surface. |
| **Retention, Expansion & Risks** | Stored dashboards and alerts retain users; `AGPL-3.0` pushes permissive buyers to **`ClickStack`/`HyperDX`**. |

### Sharbh Counter-GTM Playbook

* **Zero `AGPL-3.0` waivers:** Keep Sharbh permanently `Apache-2.0` and pair `srx-telemetry` with permissive `OTLP` peers (`ADR-0008`).
* **Local-first privacy:** Scrub secrets and LLM prompts before telemetry leaves the workstation.
* **Open protocol portability:** Standardize exclusively on **`OTLP`** so operators avoid single-vendor lock-in.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenObserve Effective Today

* Demonstrates strong demand for lightweight single-binary Rust observability unifying logs, metrics, traces, and LLM telemetry (`23,512` stars, `v1.3.0`).

### 2. How Sharbh Outperforms or Uses It

* **Hard license exclusion:** Marks OpenObserve **`Disqualified`** under `AGENTS.md` Section 1 due to **`AGPL-3.0`** (`ADR-0008`).
* **Permissive `OTLP` routing:** Exports scrubbed Sharbh telemetry over open **`OTLP`** (`srx-telemetry`) into **`ClickStack`/`HyperDX`** (`MIT`), `Prometheus`, or `OpenSearch` (`Apache-2.0`).
* **Clean-room policy:** Zero code, prompt, template, or schema copying from `AGPL-3.0` repos.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Network-copyleft **`AGPL-3.0`** licensing inside developer observability stacks.
* Splitting OSS and enterprise builds via separate `Cross.oss.toml`/`Cross.ent.toml` matrices.
* Ingesting unredacted LLM prompts or RUM session replays without client-side scrubbing.

---

## Primary Sources

* [openobserve/openobserve Repository (AGPL-3.0)](https://github.com/openobserve/openobserve)
* [OpenObserve Official Site](https://openobserve.ai)
* [OpenObserve `v1.3.0` Release Notes](https://github.com/openobserve/openobserve/releases/tag/v1.3.0)
* [OpenObserve Root `LICENSE` (`AGPL-3.0`)](https://github.com/openobserve/openobserve/blob/main/LICENSE)
* [OpenObserve `SECURITY.md`](https://github.com/openobserve/openobserve/blob/main/SECURITY.md)

---

## Cross-References

* [HyperDX / ClickStack Dossier](../hyperdx/README.md)
* [Sentry Dossier](../sentry/README.md)
* [OpenSearch Dossier](../opensearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
