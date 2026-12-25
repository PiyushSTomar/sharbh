# Kibana

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [elastic/kibana](https://github.com/elastic/kibana) *(`elastic.co/products/kibana`)*
* **Access & License:** **Triple-licensed copyleft / source-available**, **`AGPL-3.0-only`** / **`SSPL-1.0`** / **`ELv2`** (`LICENSE.txt`; `x-pack/` solely **`ELv2`**)
* **Language / Stack:** **TypeScript** browser visualization, SIEM, APM, and dashboard platform (`.agents/`, `.buildkite/`, `.claude/`, `.codex/`, `.cursor/`, `.devcontainer/`, `.github/`, `.libra/`, `.moon/`, `.oxlint/`, `.river/`, `config/`, `dev_docs/`, `docs-dev/`, `docs/`, `examples/`, `legacy_rfcs/`, `licenses/`, `oas_docs/`, `packages/`, `plugins/`, `scripts/`, `src/`, `typings/`, `x-pack/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kibana** (`elastic/kibana`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `elastic/kibana` | SPDX `NOASSERTION` | release `v9.6.0` | stars `21,484` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Node.js server binary and `scripts/` build/plugin tooling; browser is primary UI. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Browser-based web application only. |
| **IDE** | Partial | Repository includes `.agents/`, `.claude/`, `.codex/`, and `.cursor/` agentic contributor metadata. |
| **Web** | Full | Full browser dashboard, Discover, Lens, SIEM, and APM platform (`src/`, `packages/`, `x-pack/`). |
| **Mobile** | Partial | Responsive browser views; desktop-first UX. |
| **Tablet** | Partial | Responsive web dashboard views. |
| **TV** | Partial | Full-screen kiosk dashboard display mode for NOC wallboards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Triple-license default (`LICENSE.txt`):** Repository defaults to `AGPL-3.0-only` / `SSPL-1.0` / `ELv2` — all three excluded by Sharbh's license policy.
* **`x-pack/` strictly `ELv2` (`LICENSE.txt`):** Enterprise alerting, SIEM, and APM plugins inside `x-pack/` ship strictly under `Elastic License 2.0`.
* **Verified redirect alias:** `elasticsearch/kibana` redirects on GitHub to `elastic/kibana`.
* **Heavy agentic repo tooling:** Root tree includes `.agents/`, `.claude/`, `.codex/`, `.cursor/`, `.moon/`, and `.oxlint/`.

---

## Core Concepts and Technical Mechanisms

* **Browser analytics platform (`src/`, `packages/`, `plugins/`):** Renders interactive charts, Discover log exploration, and dashboards tightly coupled to [Elasticsearch](../elasticsearch/README.md).
* **OpenAPI specs (`oas_docs/`):** Documents REST APIs exposed by Kibana server plugins.
* **Commercial `x-pack/` suite (`x-pack/`):** Bundles security SIEM, observability APM, and reporting exclusively under `ELv2`.
* **Triple excluded license (`LICENSE.txt`):** Mirrors Elasticsearch's `AGPL-3.0-only` / `SSPL-1.0` / `ELv2` triple license (`AGENTS.md`).
* **Synchronized release cadence (`2026-12`):** Latest release `v9.6.0` (`2026-12-07`) runs beside `v9.5.9` and `v8.19.27` (`2026-12-22`), matching Elasticsearch versions exactly.
* **Multi-agent dev metadata:** Contains `.agents/`, `.claude/`, `.codex/`, and `.cursor/` contributor directories.
* **Modern JS/TS toolchain (`.moon/`, `.oxlint/`):** Uses Moonrepo and Oxlint alongside `.buildkite/` CI pipelines.
* **External security advisory channel:** GitHub Security Advisories returns `[]`; Elastic tracks CVEs via external ESA notices.
* **Verified repo rename:** `elasticsearch/kibana` redirects permanently to `elastic/kibana`.
* **Permissive observability alternatives:** Pair `Apache-2.0` [OpenSearch](../opensearch/README.md) or [Prometheus](../prometheus/README.md) instead of Kibana.
* **Why Sharbh disqualifies it:** Sharbh excludes Kibana strictly under its **`AGPL-3.0-only` / `SSPL-1.0` / `ELv2`** triple license and `x-pack/` `ELv2` lock (`ADR-0008`), keeping zero TypeScript/Node web stacks inside Sharbh core.

```mermaid
flowchart LR
    KB["Kibana v9.6.0 (AGPL-3.0 / SSPL-1.0 / ELv2)"] --> XP["x-pack/ (Solely ELv2)"]
    XP --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-telemetry (Apache-2.0)"] --> Alt["OpenSearch / Prometheus (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v9.6.0` (`2026-12-07`, pushed `2026-12-25`, `21,484` stars, `AGPL-3.0-only`/`SSPL-1.0`/`ELv2`):** Latest GitHub release redirecting notes externally to Elastic docs.
* **Maintenance releases (`2026-12-22`):** `v9.5.9` and `v8.19.27` shipped alongside matching Elasticsearch releases.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifest (`LICENSE.txt`):** Triple license (`AGPL-3.0-only` / `SSPL-1.0` / `ELv2`); `x-pack/` solely `ELv2`.
* **Repository layout:** `.agents/`, `.claude/`, `.codex/`, `.cursor/`, `.moon/`, `.oxlint/`, `config/`, `oas_docs/`, `packages/`, `plugins/`, `scripts/`, `src/`, `typings/`, `x-pack/`.
* **Keybindings:** Browser UI shortcuts only (documented for exclusion review).

---

## Developer Workflow Analysis

1. **Enforce strict license exclusion:** Do not copy Kibana code, UI components, `.oxlint`/`.moon` configs, or `x-pack/` assets into Sharbh (`ADR-0008`).
2. **Route permissive observability to `Apache-2.0` backends:** Emit `OTLP` compatible with [OpenSearch](../opensearch/README.md) and [Prometheus](../prometheus/README.md).
3. **Avoid Node/TypeScript runtime bloat:** Keep Sharbh UI pure Rust with zero Electron or Node servers.
4. **Track external ESA advisories if used downstream:** GitHub GHSAs return `[]`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `21,484` stars on `elastic/kibana` (triple `AGPL-3.0-only`/`SSPL-1.0`/`ELv2`), release `v9.6.0`.
* **Browser load time and Node server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs; Elastic publishes ESA advisories externally).
* **User pain points:** Strict version lockstep with [Elasticsearch](../elasticsearch/README.md), heavy TypeScript/Node memory footprint, excluded triple license (`x-pack/` solely `ELv2`), and complex plugin compatibility across `8.x`/`9.x`.

---

## Architectural Trade-offs and Limitations

* **Rich visual exploration/SIEM UI vs. license and backend lock-in:** Offers mature Discover/Lens/SIEM workflows, yet couples exclusively to Elasticsearch under excluded `AGPL-3.0-only`/`SSPL-1.0`/`ELv2` licensing.
* **No clean-room reuse:** Sharbh keeps zero Kibana linkage or copied UI code.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature web analytics, SIEM, and APM UI (`21,484` stars, `v9.6.0`) tightly integrated with Elasticsearch. | **Excluded triple license** (`AGPL-3.0-only` / `SSPL-1.0` / `ELv2`; `x-pack/` solely `ELv2`) disqualifies Sharbh reuse. |
| Modernized dev tooling (`.moon/`, `.oxlint/`, OpenAPI `oas_docs/`) and active `8.x`/`9.x` lines. | Heavy Node.js/TypeScript runtime footprint and rigid backend version lockstep. |

| Opportunities | Threats |
| :--- | :--- |
| Black-box log-explorer UX lessons inform local-first Rust trace views clean-room. | [Grafana](../grafana/README.md) (`AGPL-3.0` external) and [OpenSearch](../opensearch/README.md) Dashboards split visualization mindshare. |
| Enterprise Elastic Cloud accounts maintain strong dashboard inertia. | Single-vendor coupling prevents querying [Loki](../loki/README.md) or [Prometheus](../prometheus/README.md) natively. |

* **Strategic takeaway:** Keep Kibana strictly `Disqualified` under `AGPL-3.0-only` / `SSPL-1.0` / `ELv2`, emitting standard `OTLP` for permissive backends instead.

---

## Competitive Positioning and TCO

| Dimension | Kibana (`v9.6.0`) | Grafana (`AGPL-3.0`) | SigNoz (`v0.157.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `AGPL-3.0`/`SSPL-1.0`/`ELv2` (`Disqualified`) | `AGPL-3.0` (`Disqualified`) | Split `MIT`/EE (`Disqualified`) | Clean-room `Apache-2.0` core |
| Backend coupling | Elasticsearch only | Multi-datasource | ClickHouse | Backend-agnostic `OTLP` |
| Runtime stack | TypeScript / Node.js | Go / TypeScript | Go / TS / ClickHouse | Pure Rust |
| Pricing / cost | Tiered commercial (`Undisclosed`) | `$0` OSS / Cloud paid | `$0` OSS / EE paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Commercial `x-pack/` tiers, Node server sizing, and lockstep Elastic upgrades push TCO higher than lean `OTLP` pipelines.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security analyst / SOC team:** Wants unified SIEM, alerting, and Discover log search over Elastic data.
* **Observability engineer:** Wants quick visual dashboards and APM traces paired directly with Elasticsearch.
* **Legal and compliance team:** Rejects `AGPL-3.0-only`, `SSPL-1.0`, and `ELv2` trees inside permissive products.
* **Switching costs and lock-in:** High due to saved Lens visualizations, alerting rules, and `x-pack/` SIEM workflows; license churn motivates migration to [OpenSearch](../opensearch/README.md) Dashboards.

---

## STRIDE Threat Model

| Category | Risk in Kibana (`v9.6.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Browser session hijack if unhardened | Ban Kibana linkage inside Sharbh |
| **Tampering** | Triple-license / `ELv2` contamination | Enforce `cargo xtask` allowlist checks |
| **Repudiation** | External-only release/ESA audit trail | Rely on transparent OSS feeds |
| **Information Disclosure** | Saved-object/dashboard data exposure | Keep telemetry local-first by default |
| **Denial of Service** | Heavy Node/browser query stalls | Use native Rust bounded UI rendering |
| **Elevation of Privilege** | Over-broad `x-pack/` RBAC spaces | Never embed Kibana or Node servers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AGPL`/`SSPL`/`ELv2` contamination | Critical | Low | Core license violation | `cargo xtask` audit | Remove copied code immediately |
| Elasticsearch version mismatch | High | Medium | Startup failure on upgrade | Upgrade check | Pin identical `v9.6.0` / `v8.19.27` tags |
| Missed external ESA advisory | High | Low | Browser/Node CVE exposure | External ESA feed | Patch Elastic Stack promptly |
| High Node server memory usage | Medium | Medium | Dashboard crash/OOM | Host RAM alert | Scale pod or move to lighter UI |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises running Elastic Stack for observability, log analytics, and security SIEM. |
| **Positioning & Messaging** | Markets "Your window into all of your data" (`elastic.co/products/kibana`, `v9.6.0`). |
| **Distribution & Acquisition Channels** | Distributed via `elastic/kibana` (`21,484` stars), Elastic Cloud, and enterprise bundles. |
| **Pricing, Packaging & Monetization** | Triple `AGPL`/`SSPL`/`ELv2` + paid `x-pack/` subscriptions (`Undisclosed` standalone ARR). |
| **Sales Motion & Adoption Loop** | Bundled attach: nearly every Elasticsearch deployment pairs directly with Kibana. |
| **Ecosystem, Partnerships & Moats** | Deep Discover/Lens UX inertia and tight Elastic Stack integration. |
| **Retention, Expansion & Risks** | Saved dashboards/SIEM rules retain accounts; vendor lock-in and excluded license restrict OSS reuse. |

### Sharbh Counter-GTM Playbook

* **Backend-agnostic `OTLP`:** Never lock users into a single proprietary visualization server (`ADR-0008`).
* **Pure-Rust native UI:** Avoid Node.js/TypeScript server overhead for local trace and log inspection (`srxd`).
* **Strict clean-room wall:** Keep zero Kibana code, templates, or `x-pack/` assets inside Sharbh.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kibana Effective Today

* Provides polished log exploration, Lens charts, and SIEM dashboards atop Elasticsearch (`21,484` stars, `v9.6.0`).

### 2. How Sharbh Outperforms or Uses It

* **Permissive `Apache-2.0` freedom:** Rejects triple `AGPL-3.0-only` / `SSPL-1.0` / `ELv2` licensing (`srx-policy`, `srxd`, `ADR-0008`).
* **Native Rust memory budget:** Renders local trace/log inspection inside pure Rust without Node.js servers.
* **Open `OTLP` compatibility:** Lets external teams pair Sharbh telemetry with permissive `Apache-2.0` [OpenSearch](../opensearch/README.md) or [Prometheus](../prometheus/README.md).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Coupling a visualization UI strictly to one vendor's triple-licensed backend (`LICENSE.txt`).
* Shipping enterprise SIEM/alerting capabilities exclusively under source-available `ELv2` (`x-pack/`).
* Heavy Node.js/TypeScript server runtime requirements for basic log viewing.

---

## Primary Sources

* [elastic/kibana Repository (AGPL-3.0 / SSPL-1.0 / ELv2)](https://github.com/elastic/kibana)
* [Kibana Official Product Page](https://www.elastic.co/products/kibana)
* [Kibana `LICENSE.txt`](https://github.com/elastic/kibana/blob/main/LICENSE.txt)
* [Kibana `v9.6.0` Release](https://github.com/elastic/kibana/releases/tag/v9.6.0)

---

## Cross-References

* [Elasticsearch Dossier](../elasticsearch/README.md)
* [OpenSearch Dossier](../opensearch/README.md)
* [Grafana Dossier](../grafana/README.md)
* [SigNoz Dossier](../signoz/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Loki Dossier](../loki/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
