# Logstash

* **Category:** Section 9. Telemetry, Logging & Observability Backends
* **Source / Distribution:** [elastic/logstash](https://github.com/elastic/logstash) *(`www.elastic.co/products/logstash`)*
* **Access & License:** Split-licensed (**`Apache-2.0`** outside `x-pack/` and `-oss` artifacts / source-available **`Elastic License 2.0 (ELv2)`** in `x-pack/` and default binaries per `LICENSE.txt`)
* **Language / Stack:** **Java** / **JRuby** server-side data-processing pipeline (`.buildkite/`, `.ci/`, `.github/`, `bin/`, `buildSrc/`, `ci/`, `config/`, `data/`, `devtools/`, `docker/`, `docs/`, `gradle/`, `lib/`, `licenses/`, `logstash-core-plugin-api/`, `logstash-core/`, `pkg/`, `qa/`, `rakelib/`, `spec/`, `tools/`, `x-pack/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Logstash** (`elastic/logstash`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `elastic/logstash` | SPDX `NOASSERTION` | release `v9.6.0` | stars `14,993` | pushed `2026-12-22` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `logstash`, `logstash-plugin`, and keystore CLIs (`bin/`, `tools/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless JVM/JRuby ingestion pipeline. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No standalone web UI (monitoring routes into [Kibana](../kibana/README.md)). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `elasticsearch/logstash` redirects on GitHub to `elastic/logstash`.
* **Split license exclusion (`LICENSE.txt`):** Default binaries and `x-pack/` carry source-available **`Elastic License 2.0 (ELv2)`**, which Sharbh's license allowlist excludes.
* **Three maintained branches (`2026-12`):** Upstream ships `v9.6.0` (`2026-12-07`) alongside maintenance builds `v9.5.9` and `v8.19.27` (`2026-12-22`).
* **GitHub Advisories API:** Returns `[]` on `elastic/logstash`; Elastic tracks CVEs via Elastic Security Announcements instead of GitHub GHSAs.

---

## Core Concepts and Technical Mechanisms

* **JVM + JRuby pipeline engine (`logstash-core/`):** Runs input, filter, and output stages inside a JVM embedding JRuby for dynamic plugin execution.
* **Plugin API boundary (`logstash-core-plugin-api/`):** Decouples community Ruby/Java plugins from core execution queues, codecs, and event schemas.
* **Proprietary `x-pack/` overlay (`x-pack/`):** Bundles default-enabled monitoring, security, and Elastic integration modules under source-available **`ELv2`**.
* **Multi-branch release cadence (`v9.6.0`, `v9.5.9`, `v8.19.27`):** Ships major `9.x` releases alongside `8.19.x` long-term maintenance updates (`2026-12-22`).
* **Gradle build and packaging (`buildSrc/`, `gradle/`, `pkg/`, `docker/`):** Compiles Java core, JRuby runtime, and OS packages across Linux/container targets.
* **Ruby testing and rake automation (`rakelib/`, `spec/`, `qa/`):** Relies on RSpec and Rake alongside Buildkite CI (`.buildkite/`) for end-to-end pipeline validation.
* **Data and config layout (`config/`, `data/`, `tools/`):** Reads pipeline DSL configs, keystore secrets, and YAML daemon settings (`logstash.yml`).
* **Tight Elastic ecosystem gravity:** Pairs closely with [Elasticsearch](../elasticsearch/README.md) and [Kibana](../kibana/README.md), both `Disqualified` under triple/source-available licensing.
* **SPDX `NOASSERTION` signal:** GitHub reports `NOASSERTION` because `LICENSE.txt` splits `Apache-2.0` (`-oss`) and **`ELv2`** (`x-pack/` and default binaries).
* **JVM + JRuby overhead vs. Rust collectors:** Heavy JVM + Ruby startup and RSS overhead contrast sharply with permissive Rust/Go telemetry collectors.
* **Why Sharbh disqualifies it:** Sharbh excludes `elastic/logstash` due to `ELv2` inside `x-pack/` and default binaries, plus heavy JVM/JRuby runtime coupling; emit open OTLP into `Apache-2.0` / `MIT` collectors instead (`srx-telemetry`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    In["Logs and Events"] --> LS["Logstash v9.6.0 (ELv2 Default)"]
    LS --> Core["logstash-core (JVM + JRuby)"]
    LS --> XPack["x-pack (ELv2 Only)"]
    XPack --> ES["Elasticsearch / Kibana (Disqualified)"]
    OTLP["Open OTLP / Vector / Alloy"] --> Srx["Sharbh srx-telemetry (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v9.6.0` (`2026-12-07`, pushed `2026-12-22`, `14,993` stars, `NOASSERTION` / split `Apache-2.0` + `ELv2`):** Latest major line release.
* **Maintenance releases (`2026-12-22`):** `v9.5.9` and `v8.19.27`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `bin/`, `buildSrc/`, `config/`, `data/`, `docker/`, `gradle/`, `lib/`, `licenses/`, `logstash-core/`, `logstash-core-plugin-api/`, `pkg/`, `qa/`, `rakelib/`, `spec/`, `tools/`, `x-pack/`.
* **Configuration surface:** `logstash.yml`, `pipelines.yml`, custom Logstash DSL pipeline files, JVM options, and encrypted keystore entries.
* **Keybindings:** Headless daemon; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Block default `ELv2` binaries in Sharbh:** Enforce Sharbh's license allowlist by excluding `elastic/logstash` (`x-pack/` and default builds).
2. **Route log pipelines to permissive peers:** Use `Apache-2.0` [Grafana Alloy](../alloy/README.md), [Fluentd](../fluentd/README.md), or permissive Rust/OTLP collectors instead.
3. **Emit neutral OTLP telemetry:** Keep `srx-telemetry` vendor-neutral so downstream operators pick compliant sinks externally.
4. **Track Elastic advisories if interoperating externally:** GitHub Advisories API returns `[]`; check Elastic Security Announcements outside Sharbh.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,993` stars on `elastic/logstash` (`NOASSERTION` / split `Apache-2.0` + `ELv2`), release `v9.6.0`.
* **Events-per-second throughput and JVM/JRuby RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **License contamination risk:** Default binaries and `x-pack/` bundle **`ELv2`** source-available code, risking unintended license noncompliance if copied or embedded.
* **GitHub Advisories API:** Returns `[]` on `elastic/logstash` (CVEs published via Elastic channels, not GitHub GHSAs).
* **User pain points:** High JVM + JRuby memory footprint, slow cold starts, proprietary `x-pack/` split, and brittle Ruby plugin upgrades across major versions (`8.x` to `9.x`).

---

## Architectural Trade-offs and Limitations

* **Expressive Ruby plugin DSL vs. license and footprint cost:** Embedding JRuby inside a JVM simplifies writing text-munging plugins, yet introduces steep RSS/CPU overhead and traps teams inside an `ELv2` default distribution aligned to `Disqualified` Elastic backends.
* **Strict disqualification:** Sharbh imports zero code, prompts, plugins, or DSL schemas from `elastic/logstash`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature log-processing ecosystem (`14,993` stars, `v9.6.0`) with three active branches (`v9.6.0`, `v9.5.9`, `v8.19.27`). | Default binaries and `x-pack/` ship under **`ELv2`** (excluded from Sharbh allowlist). |
| Broad plugin API (`logstash-core-plugin-api/`) and deep Elastic stack integration. | Heavy JVM + JRuby footprint, slow startup, and empty GitHub GHSA feed. |

| Opportunities | Threats |
| :--- | :--- |
| Cleanly replaceable by open OTLP pipelines using [Grafana Alloy](../alloy/README.md) or permissive collectors. | Modern Rust/Go log routers consume far less memory and CPU per event. |
| Sharbh avoids `ELv2` coupling by emitting standard OTLP from `srx-telemetry`. | Ongoing Elastic license friction steers OSS projects toward [OpenSearch](../opensearch/README.md) and CNCF tools. |

* **Strategic takeaway:** Keep Logstash `Disqualified` due to `ELv2` `x-pack/`/default binaries; emit vendor-neutral OTLP to permissive collectors such as [Grafana Alloy](../alloy/README.md).

---

## Competitive Positioning and TCO

| Dimension | Logstash (`v9.6.0`) | Grafana Alloy (`v1.23.0`) | Fluentd (`v1.20.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Split `Apache-2.0` / **`ELv2`** (`Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Java (JVM) + JRuby | Go (`go 1.27.5`) | Ruby | Pure Rust |
| OpenTelemetry focus | Plugin / Elastic centric | Native OTel Collector | Plugin-based | Native OTLP emission |
| Pricing / cost | Restricted default `ELv2` | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Default `ELv2` carries commercial restrictions; high JVM + JRuby RAM costs inflate fleet compute spend compared with Go/Rust OTel collectors.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legacy ELK operator:** Wants drop-in grok/mutate filters feeding [Elasticsearch](../elasticsearch/README.md) clusters.
* **Compliance/legal engineer:** Wants to purge `ELv2` artifacts from commercial product distributions (`Disqualified`).
* **Observability architect:** Wants low-RSS, CNCF-aligned OTLP routing without JRuby plugin drag.
* **Switching costs and lock-in:** Moderate to high for large libraries of custom Logstash DSL filters and Ruby plugins; `ELv2` restrictions and JVM cost trigger migration toward [Grafana Alloy](../alloy/README.md) or [Fluentd](../fluentd/README.md).

---

## STRIDE Threat Model

| Category | Risk in Logstash (`v9.6.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated input listeners | Disqualified; require mTLS on OTLP sinks |
| **Tampering** | Malicious community Ruby plugins | Exclude JRuby plugins from Sharbh |
| **Repudiation** | Dropped events in fragile queues | Use durable OTLP backpressure in `srx-telemetry` |
| **Information Disclosure** | Unredacted secrets in grok logs | Redact tokens before telemetry export |
| **Denial of Service** | Regex backtracking / JVM OOM | Bound parsers and avoid JRuby inside core |
| **Elevation of Privilege** | Unsafe plugin exec / `ELv2` drift | Block `elastic/logstash` in policy gates |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Accidental `ELv2` binary bundling | High | Medium | License compliance violation | `cargo xtask` license audit | Remove dependency; route to OTLP/Alloy |
| JVM/JRuby memory exhaustion | High | Medium | Dropped log pipeline events | RSS / heap alert | Migrate pipelines to low-RSS Go/Rust collector |
| Regex/grok CPU spike | Medium | Medium | Pipeline backpressure stall | Latency alert | Replace grok with structured JSON/OTLP |
| Missed Elastic CVE (empty GHSA API) | Medium | Medium | Unpatched ingestion host | Elastic advisory feed | Monitor Elastic announcements externally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Legacy ELK stack operators ingesting unstructured logs into Elasticsearch. |
| **Positioning & Messaging** | Markets "a server-side data processing pipeline that ingests data from a multitude of sources" (`www.elastic.co/products/logstash`, `v9.6.0`). |
| **Distribution & Acquisition Channels** | Distributed via Elastic downloads, Docker, and `elastic/logstash` (`14,993` stars). |
| **Pricing, Packaging & Monetization** | Default binaries under `ELv2` (`$0` self-hosted with SaaS restrictions); monetized via Elastic Cloud and Enterprise (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Bundled funnel feeding teams into commercial Elasticsearch/Kibana deployments. |
| **Ecosystem, Partnerships & Moats** | Deep Elastic stack coupling, mature filter DSL, and years of community grok patterns. |
| **Retention, Expansion & Risks** | DSL/plugin switching costs retain ELK users; `ELv2` and JVM RSS drive migration to OTel collectors. |

### Sharbh Counter-GTM Playbook

* **Exclude `ELv2` cleanly:** Keep `elastic/logstash` strictly `Disqualified` across code, plugins, DSL templates, and default docs (`srx-policy`, `ADR-0008`).
* **Emit structured OTLP natively:** Replace fragile regex/grok munging with typed structured telemetry from `srx-telemetry`.
* **Route to permissive collectors:** Direct operators to `Apache-2.0` [Grafana Alloy](../alloy/README.md) or [Fluentd](../fluentd/README.md) for external log shipping.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Logstash Effective Today

* Offers a mature, plugin-rich ETL DSL (`14,993` stars, `v9.6.0`) deeply integrated with Elasticsearch across three active release lines (`v9.6.0`, `v9.5.9`, `v8.19.27`).

### 2. How Sharbh Outperforms or Uses It

* **Clean-room `Apache-2.0` posture:** Excludes all `ELv2` `x-pack/` and default binary code, emitting neutral OTLP from `srx-telemetry` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero JVM/JRuby overhead:** Avoids heavyweight Ruby-in-JVM ingestion engines inside developer machines.
* **Structured events over grok:** Produces typed telemetry records directly, removing downstream regex parsing debt.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Splitting core and default binary distributions across `Apache-2.0` and source-available `ELv2` (`LICENSE.txt`).
* Embedding JRuby inside a JVM for high-volume log parsing.
* Coupling telemetry ingestion pipelines to proprietary visualization stacks ([Kibana](../kibana/README.md)).

---

## Primary Sources

* [elastic/logstash Repository (`LICENSE.txt` Split `Apache-2.0` / `ELv2`)](https://github.com/elastic/logstash)
* [Elastic Logstash Official Page](https://www.elastic.co/products/logstash)
* [Logstash `v9.6.0` Release Notes](https://github.com/elastic/logstash/releases/tag/v9.6.0)
* [Logstash `v9.5.9` Maintenance Release](https://github.com/elastic/logstash/releases/tag/v9.5.9)
* [Logstash `v8.19.27` Maintenance Release](https://github.com/elastic/logstash/releases/tag/v8.19.27)

---

## Cross-References

* [Elasticsearch Dossier](../elasticsearch/README.md)
* [Kibana Dossier](../kibana/README.md)
* [Grafana Alloy Dossier](../alloy/README.md)
* [Fluentd Dossier](../fluentd/README.md)
* [OpenSearch Dossier](../opensearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
