# Fluentd

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [fluent/fluentd](https://github.com/fluent/fluentd) *(`fluentd.org`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Ruby** unified CNCF logging collector and router (`.github/`, `bin/`, `docs/`, `example/`, `lib/`, `tasks/`, `templates/`, `test/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fluentd** (`fluent/fluentd`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fluent/fluentd` | SPDX `Apache-2.0` | release `v1.20.1` | stars `13,652` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `fluentd`, `fluent-cat`, and `fluent-ctl` Ruby CLI tools (`bin/`, `lib/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless log collection and routing daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | Exposes JSON Monitor Agent API only; no built-in dashboard UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Ruby `4.1` breaking change (`v1.20.1`, `#5574`):** Drops `yajl-ruby` runtime dependency because it fails to build on Ruby `4.1`; plugins calling `require 'yajl'` must migrate to the `json` gem or declare `yajl-ruby` on Ruby `<= 4.0`.
* **Monitor Agent API exposure (`CVE-2026-44025`):** High-severity advisory flags sensitive info disclosure through the Monitor Agent API if left exposed.
* **Incomplete `${tag}` fix history:** `GHSA-5hq3-r276-rfr5` (`2026-09-29`) documented a bare `..` traversal bypass after `CVE-2026-44024` (`2026-06-26`).
* **Sibling C agent:** [Fluent Bit](../fluent-bit/README.md) provides a lighter C alternative for edge nodes.

---

## Core Concepts and Technical Mechanisms

* **Unified JSON logging layer (`lib/`):** Normalizes inputs, filters, buffers, and outputs as structured event streams.
* **Plugin ecosystem:** Supports hundreds of Ruby gem plugins for input, parser, filter, buffer, formatter, and output stages.
* **`yajl-ruby` removal (`v1.20.1`, `#5574`):** Removes `yajl-ruby` for Ruby `4.1` compatibility; breaks plugins expecting implicit `yajl`.
* **Critical `${tag}` RCE (`CVE-2026-44024`, `GHSA-44hj-4m45-frj3`):** Critical `2026-06-26` flaw allowed remote code execution via arbitrary file write using `${tag}` placeholders.
* **Bare `..` tag traversal (`GHSA-5hq3-r276-rfr5`, `2026-09-29`):** High-severity incomplete fix for `CVE-2026-44024` via bare `..` tag path traversal in output plugins.
* **`in_http` ndjson OOM (`GHSA-g69w-f42r-xp35`, `2026-09-29`):** High-severity advisory covers OOM DoS via object allocation amplification in `in_http` ndjson parsing.
* **`in_syslog` unbounded buffer (`GHSA-h3xv-5jpx-r4j2`, `2026-09-29`):** High-severity advisory covers OOM DoS via unbounded TCP/TLS connection buffer in `in_syslog`.
* **Monitor Agent info leak (`CVE-2026-44025`, `GHSA-pr7j-96cj-549h`):** High-severity `2026-06-26` advisory documents sensitive info exposure through Monitor Agent API.
* **Chunk decompression DoS (`GHSA-x455-r5cg-h9p9`, `2026-09-29`):** Low-severity incomplete fix for `CVE-2026-44160` unbounded decompression in buffer chunk streaming.
* **Active patch cadence:** `v1.20.1` (`2026-10-26`) follows `v1.20.0` (`2026-10-26`) and `v1.19.4` (`2026-09-28`).
* **Why Sharbh uses it as Interop:** Sharbh keeps Ruby log routers strictly outside `srxd`, emitting structured `OTLP`/JSON logs while auditing `${tag}` placeholders and Monitor Agent API bindings inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Logs["App / Syslog / HTTP Logs"] --> FD["Fluentd v1.20.1 (Ruby, Apache-2.0)"]
    FD --> Out["OpenSearch / S3 / OTLP"]
    FD --> Srx["Sharbh srx-verify Config and Tag Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.20.1` (`2026-10-26`, pushed `2026-12-25`, `13,652` stars, `Apache-2.0`):** Removed `yajl-ruby` runtime dependency (`#5574`) for Ruby `4.1` builds.
* **Earlier releases:** `v1.20.0` (`2026-10-26`) and `v1.19.4` (`2026-09-28`, aligned with `2026-09-29` advisories).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `.github/`, `bin/`, `docs/`, `example/`, `lib/`, `tasks/`, `templates/`, `test/`, `LICENSE` (`Apache-2.0`).
* **Configuration surface:** `fluent.conf` (`<source>`, `<filter>`, `<match>`, `<buffer>`, `${tag}` placeholders, `in_http`, `in_syslog`, `monitor_agent`).
* **Runtime caveat:** Ruby `4.1` plugins referencing `yajl` need explicit `json` gem migration (`#5574`).
* **Keybindings:** None (headless Ruby daemon).

---

## Developer Workflow Analysis

1. **Upgrade past `v1.19.4` to `v1.20.1+`:** Patch `2026-06` and `2026-09` RCE, traversal, and OOM DoS advisories.
2. **Audit `${tag}` placeholders in outputs:** Never let untrusted event tags determine filesystem output paths (`CVE-2026-44024`, `GHSA-5hq3-r276-rfr5`).
3. **Restrict Monitor Agent API to loopback:** Mitigate `CVE-2026-44025` info leaks.
4. **Prefer [Vector](../vector/README.md) or [Fluent Bit](../fluent-bit/README.md) for leaner edges:** Keep Ruby log daemons out of local Sharbh hosts (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `13,652` stars on `fluent/fluentd` (`Apache-2.0`), release `v1.20.1`.
* **Events/sec throughput and Ruby GC RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-44024` / `GHSA-44hj-4m45-frj3` (Critical, `2026-06-26`):** RCE via arbitrary file write in `${tag}` placeholder.
* **`GHSA-5hq3-r276-rfr5` (High, `2026-09-29`):** Incomplete fix for `CVE-2026-44024` via bare `..` tag path traversal.
* **`GHSA-g69w-f42r-xp35` (High, `2026-09-29`):** OOM DoS via object allocation amplification in `in_http` ndjson parsing.
* **`GHSA-h3xv-5jpx-r4j2` (High, `2026-09-29`):** OOM DoS via unbounded TCP/TLS connection buffer in `in_syslog`.
* **`CVE-2026-44025` / `GHSA-pr7j-96cj-549h` (High, `2026-06-26`):** Sensitive info exposure via Monitor Agent API.
* **`GHSA-x455-r5cg-h9p9` (Low, `2026-09-29`):** Incomplete fix for `CVE-2026-44160` unbounded decompression in buffer chunks.
* **User pain points:** Ruby runtime memory overhead, `yajl-ruby` plugin breakage on Ruby `4.1` (`#5574`), and repeated `2026` parser/traversal CVEs.

---

## Architectural Trade-offs and Limitations

* **Massive Ruby plugin breadth vs. Ruby memory and parser safety:** Rich legacy connector support under `Apache-2.0`, yet carries Ruby GC overhead and suffered Critical/High `2026` traversal and OOM flaws.
* **External target only:** Sharbh avoids Ruby runtimes completely inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Graduated CNCF `Apache-2.0` log router (`13,652` stars, `v1.20.1`) with vast plugin catalog. | Six `2026` advisories (Critical `${tag}` RCE, bare `..` bypass, `in_http`/`in_syslog` OOM, Monitor leak). |
| Well-known `fluent.conf` model paired tightly with [Fluent Bit](../fluent-bit/README.md). | Ruby runtime footprint and `yajl-ruby` breakage (`#5574`) increase upgrade friction. |

| Opportunities | Threats |
| :--- | :--- |
| Legacy enterprises migrate gradually from Fluentd to [Vector](../vector/README.md) or [Grafana Alloy](../alloy/README.md). | [OTel Collector](../otel-collector/README.md), [Vector](../vector/README.md), and [Fluent Bit](../fluent-bit/README.md) win greenfield fleets. |
| Structured JSON routing pairs cleanly with `Apache-2.0` [OpenSearch](../opensearch/README.md). | Repeated incomplete-fix advisories undermine confidence in Ruby parsers. |

* **Strategic takeaway:** Keep Fluentd strictly as external `Apache-2.0` `Interop`, auditing `${tag}` safety and advising [Vector](../vector/README.md) / `OTLP` for new Sharbh pipelines.

---

## Competitive Positioning and TCO

| Dimension | Fluentd (`v1.20.1`) | Fluent Bit (`Interop`) | Vector (`Interop`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MPL-2.0` (external) | Clean-room `Apache-2.0` core |
| Runtime | Ruby | C | Rust | Pure Rust |
| Focus | Heavy log aggregation | Edge log forwarding | Logs + metrics router | Local bounded `/metrics` + OTLP |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; Ruby gem upgrades (`#5574`), parser hardening, and RAM sizing push TCO above leaner Rust/C routers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Operations engineer:** Wants existing Ruby plugins connecting legacy sources to [OpenSearch](../opensearch/README.md).
* **Security team:** Wants patched `v1.20.1+` builds eliminating `${tag}` RCE (`CVE-2026-44024`) and Monitor API leaks (`CVE-2026-44025`).
* **Platform team:** Wants low-effort migration from Ruby `yajl` plugins toward `OTLP` collectors.
* **Switching costs and lock-in:** Moderate due to custom Ruby plugins and `fluent.conf` routing; `2026` CVEs and Ruby `4.1` churn drive migration toward [Fluent Bit](../fluent-bit/README.md) or [Vector](../vector/README.md).

---

## STRIDE Threat Model

| Category | Risk in Fluentd (`v1.20.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged `${tag}` event fields | Never map untrusted fields to file paths |
| **Tampering** | Bare `..` path traversal (`GHSA-5hq3-r276-rfr5`) | Canonicalize and reject `..` segments |
| **Repudiation** | Dropped events during OOM restart | Bound buffers + monitor drop counters |
| **Information Disclosure** | Monitor Agent API leak (`CVE-2026-44025`) | Bind diagnostic APIs strictly to loopback |
| **Denial of Service** | `in_http`/`in_syslog`/zlib OOMs (`2026-09-29`) | Bound JSON depth, socket buffers, and decompression |
| **Elevation of Privilege** | Arbitrary file write RCE (`CVE-2026-44024`) | Upgrade to `v1.20.1+`; sandbox file outputs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `${tag}` file-write RCE (`CVE-2026-44024`) | Critical | Medium | Host compromise | Config + version audit | Upgrade to `v1.20.1+`; remove dynamic tags |
| `in_http`/`in_syslog` OOM | High | Medium | Log pipeline outage | Memory/OOM alerts | Upgrade + enforce ingress rate limits |
| Missing `yajl-ruby` on Ruby `4.1` | Medium | Medium | Plugin crash on start | `LoadError` logs | Migrate plugin to stdlib `json` gem |
| Monitor Agent API exposure | High | Low | Secret/config leak | Port scan | Bind loopback or disable plugin |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises with existing Kubernetes or VM log pipelines built on CNCF Fluentd plugins. |
| **Positioning & Messaging** | Markets "Unified Logging Layer (project under CNCF)" (`fluentd.org`, `v1.20.1`). |
| **Distribution & Acquisition Channels** | Distributed via `fluent/fluentd` (`13,652` stars), RubyGems, td-agent/Fluent Package, and CNCF. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial support ARR undisclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Installed-base continuity: paired behind [Fluent Bit](../fluent-bit/README.md) edge forwarders. |
| **Ecosystem, Partnerships & Moats** | Deep CNCF legacy and hundreds of niche Ruby plugins. |
| **Retention, Expansion & Risks** | Plugin inertia retains legacy clusters; [Vector](../vector/README.md) and [Alloy](../alloy/README.md) erode greenfield share. |

### Sharbh Counter-GTM Playbook

* **Zero Ruby dependency:** Emit structured pure-Rust `OTLP`/JSON without bundling Fluentd (`srxd`, `ADR-0008`).
* **Path-safe interpolation rule:** Never allow untrusted placeholders inside filesystem paths (`CVE-2026-44024`).
* **Bounded parsing defaults:** Cap socket buffers, JSON allocations, and chunk decompression everywhere (`srx-verify`, `srx-policy`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Fluentd Effective Today

* Offers a mature, graduated CNCF `Apache-2.0` log router (`13,652` stars, `v1.20.1`) with extensive legacy plugin coverage.

### 2. How Sharbh Outperforms or Uses It

* **Zero traversal/RCE class:** Pure-Rust canonical path guards prevent `${tag}` and bare `..` arbitrary writes (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).
* **Bounded ingress memory:** Caps TCP/TLS buffers, ndjson allocations, and decompression streams strictly.
* **No Ruby runtime tax:** Connects optionally as an external target while running pure Rust locally.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Interpolating untrusted event tags directly into output filesystem paths (`CVE-2026-44024`, `GHSA-5hq3-r276-rfr5`).
* Allowing unbounded `in_http` ndjson allocations or `in_syslog` connection buffers (`GHSA-g69w-f42r-xp35`, `GHSA-h3xv-5jpx-r4j2`).
* Exposing internal diagnostic APIs unauthenticated (`CVE-2026-44025`).

---

## Primary Sources

* [fluent/fluentd Repository (Apache-2.0)](https://github.com/fluent/fluentd)
* [Fluentd Official Website](https://www.fluentd.org)
* [Fluentd `v1.20.1` Release Notes](https://github.com/fluent/fluentd/releases/tag/v1.20.1)
* [GHSA-44hj-4m45-frj3 (`CVE-2026-44024`)](https://github.com/fluent/fluentd/security/advisories/GHSA-44hj-4m45-frj3)
* [GHSA-5hq3-r276-rfr5 (Bare `..` Traversal Bypass)](https://github.com/fluent/fluentd/security/advisories/GHSA-5hq3-r276-rfr5)
* [GHSA-g69w-f42r-xp35 (`in_http` ndjson OOM)](https://github.com/fluent/fluentd/security/advisories/GHSA-g69w-f42r-xp35)
* [GHSA-h3xv-5jpx-r4j2 (`in_syslog` Buffer OOM)](https://github.com/fluent/fluentd/security/advisories/GHSA-h3xv-5jpx-r4j2)
* [GHSA-pr7j-96cj-549h (`CVE-2026-44025`)](https://github.com/fluent/fluentd/security/advisories/GHSA-pr7j-96cj-549h)
* [GHSA-x455-r5cg-h9p9 (Unbounded Decompression)](https://github.com/fluent/fluentd/security/advisories/GHSA-x455-r5cg-h9p9)

---

## Cross-References

* [Fluent Bit Dossier](../fluent-bit/README.md)
* [Vector Dossier](../vector/README.md)
* [Grafana Alloy Dossier](../alloy/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [OpenSearch Dossier](../opensearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
