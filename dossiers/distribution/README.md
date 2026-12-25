# Distribution

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [distribution/distribution](https://github.com/distribution/distribution) *(`distribution.github.io/distribution`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`, module `github.com/distribution/distribution/v3` in `go.mod`) CNCF OCI registry implementation (`.github/`, `cmd/`, `configuration/`, `digestset/`, `dockerfiles/`, `docs/`, `health/`, `internal/`, `manifest/`, `metrics/`, `notifications/`, `project/`, `registry/`, `releases/`, `tests/`, `testutil/`, `tracing/`, `vendor/`, `version/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Distribution** (`distribution/distribution`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `distribution/distribution` | SPDX `Apache-2.0` | release `v3.1.5` | stars `10,748` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `registry` server binary and garbage-collection subcommands (`cmd/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless container distribution daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web admin UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `docker/distribution` redirects on GitHub to `distribution/distribution`.
* **`v3.1.5` ten-advisory patch release (`2026-12-21`):** Addresses ten security advisories, fixes a GC bug that could delete blobs still in use, and adds trace context to webhook notifications.
* **Redis descriptor cache upgrade note (`v3.1.5`):** Operators running GC with Redis descriptor caches must follow upstream migration steps carefully.
* **Rapid December `2026` cadence:** Shipped `v3.1.3` (`2026-12-03`), `v3.1.4` (`2026-12-08`), and `v3.1.5` (`2026-12-21`).

---

## Core Concepts and Technical Mechanisms

* **Reference OCI registry (`registry/`, `manifest/`, `digestset/`):** Implements the canonical storage, manifest verification, and content-addressable blob transfer engine backing container registries worldwide.
* **Core Go dependencies (`go.mod`):** Pins `distribution/reference v0.6.0`, `docker/docker-credential-helpers v0.9.5`, `go-jose/go-jose/v4 v4.1.9`, `gorilla/mux v1.8.1`, `hashicorp/golang-lru/arc/v2 v2.0.5`, `klauspost/compress v1.20.5`, and `coreos/go-systemd/v22 v22.5.0`.
* **Webhook notifications (`notifications/`):** Emits structured repository event hooks with trace context added in `v3.1.5`.
* **Observability & health (`metrics/`, `tracing/`, `health/`):** Exports Prometheus-style metrics, OpenTelemetry tracing hooks, and configurable health checks.
* **Unauthenticated debug config dump (`GHSA-9c5r-qj4c-4q98`, `2026-12-17`):** High advisory reports debug endpoint exposes full config plus storage credentials, enabling content substitution under the original digest.
* **Quadratic header parser DoS (`GHSA-xg3h-gv6q-4qgx`, `2026-12-21`):** High advisory triggers quadratic CPU and allocation in `parseForwardedHeader` via backslash-escaped quoted values.
* **Multipart temp-file spill (`GHSA-wmr7-6h5v-294g`, `2026-12-21`):** Medium advisory notes blob upload handlers parse multipart bodies via `FormValue` for `_state` and `digest`, an incomplete fix of `GHSA-4w35-5628-h8rf`.
* **Access-log injection (`GHSA-w93h-r2pv-959p`, `2026-12-18`):** Medium advisory reports unescaped request-URI userinfo injection inside `registry/accesslog.go`.
* **Redirect secret leaks (`GHSA-6cx5-23wg-g9j9`, `GHSA-jrf7-4m2j-9v7v`):** Medium/Low advisories leak `Authorization` and webhook secret headers on cross-origin `3xx` redirects.
* **Go registry daemon vs. Rust ADE:** Serves heavy container blobs and cloud storage caches externally, outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh consumes external registries over standard OCI HTTP APIs and audits `v3.1.5+` patches, debug endpoints, and redirect policies inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Client["Docker / OCI Client"] --> Reg["Distribution v3.1.5 (Apache-2.0)"]
    Reg --> Store["Storage Drivers + ARC LRU Cache"]
    Reg --> Hooks["notifications Webhook Sink"]
    Reg --> Obs["metrics / tracing / health"]
    Reg --> Srx["Sharbh srx-verify Registry Audit"]
```

---

## Release Notes and Feature Evolution

* **`v3.1.5` (`2026-12-21`, pushed `2026-12-25`, `10,748` stars, `Apache-2.0`):** Addresses ten security advisories, fixes a garbage collection bug deleting blobs still in use (with Redis descriptor cache upgrade note), and adds trace context to webhook notifications.
* **Preceding releases:** `v3.1.4` (`2026-12-08`) and `v3.1.3` (`2026-12-03`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/distribution/distribution/v3`, `go 1.26.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `cmd/`, `configuration/`, `digestset/`, `health/`, `internal/`, `manifest/`, `metrics/`, `notifications/`, `registry/`, `tracing/`.
* **Configuration surface:** YAML config (`config.yml`), storage drivers (filesystem/S3/GCS/Azure), Redis cache settings, `http.debug.addr`, auth token handlers, and webhook sinks.
* **Keybindings:** Headless daemon; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Pin `v3.1.5+` immediately:** Remediate the ten-advisory December `2026` wave including `GHSA-9c5r-qj4c-4q98` and `GHSA-xg3h-gv6q-4qgx`.
2. **Disable or isolate `http.debug.addr`:** Keep debug config/pprof listeners off public networks.
3. **Disable cross-origin redirect auth forwarding:** Mitigate notification webhook secret leaks (`GHSA-6cx5-23wg-g9j9`, `GHSA-jrf7-4m2j-9v7v`).
4. **Consume OCI APIs externally from Sharbh:** Keep registry servers outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,748` stars on `distribution/distribution` (`Apache-2.0`), latest release `v3.1.5`.
* **Blob transfer throughput and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-9c5r-qj4c-4q98` (High, `2026-12-17`):** Unauthenticated debug endpoint dumps full configuration including storage credentials, enabling content substitution under original digest.
* **`GHSA-xg3h-gv6q-4qgx` (High, `2026-12-21`):** Quadratic CPU and allocation in `parseForwardedHeader` via backslash-escaped quoted values.
* **`GHSA-wmr7-6h5v-294g` (Medium, `2026-12-21`):** Blob upload handlers parse multipart via `FormValue`, causing unbounded temp-file spill (incomplete fix of `GHSA-4w35-5628-h8rf`).
* **`GHSA-w93h-r2pv-959p` (Medium, `2026-12-18`):** Access-log injection via unescaped request-URI userinfo in `registry/accesslog.go`.
* **`GHSA-6cx5-23wg-g9j9` (Medium, `2026-12-17`):** HTTP notification sink re-injects `Authorization`/secret headers on cross-origin `3xx` redirects.
* **`GHSA-jrf7-4m2j-9v7v` (Low, `2026-12-18`):** Notification webhook secret headers leak across cross-host redirects.
* **User pain points:** No built-in UI or vulnerability scanner, Redis GC cache footguns, and a heavy burst of December `2026` advisories (`10` fixed in `v3.1.5`).

---

## Architectural Trade-offs and Limitations

* **Minimal reference library vs. hardening debt:** Keeping `distribution` small and UI-free makes it easy to embed across registry vendors, yet legacy Go HTTP handlers (`FormValue`, `parseForwardedHeader`, redirect headers, debug dump) accumulated subtle security flaws.
* **External registry boundary:** Sharbh never embeds `distribution/v3`; it interoperates strictly as an external `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Canonical CNCF `Apache-2.0` OCI registry (`10,748` stars, `v3.1.5`) powering broad downstream ecosystems. | Ten-advisory wave in `2026-12` (debug credential dump, quadratic parser, redirect leaks, `FormValue` spill). |
| Clean modular Go packages (`manifest/`, `digestset/`, `notifications/`, `tracing/`). | No built-in UI, RBAC suite, or Trivy scanner; GC Redis cache upgrade caveats. |

| Opportunities | Threats |
| :--- | :--- |
| Trusted low-level OCI backend paired with external [containerd](../containerd/README.md) and [CRI-O](../cri-o/README.md) fleets. | [zot](../zot/README.md) adds built-in Trivy scanning and GraphQL in one binary. |
| Trace-context webhook events (`v3.1.5`) integrate smoothly with OTLP observability stacks. | Incomplete fixes (`GHSA-4w35-5628-h8rf` to `GHSA-wmr7-6h5v-294g`) strain operator patching fatigue. |

* **Strategic takeaway:** Treat `Distribution` as an external `Apache-2.0` `Interop` target, enforcing `v3.1.5+`, private debug endpoints, and strict redirect hygiene in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Distribution (`v3.1.5`) | zot (`v2.1.24`) | Harbor (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Built-in UI / scanner | None | Optional UI + Trivy | Full UI + Trivy | Multi-surface ADE |
| Toolchain | Go (`go 1.26.0`) | Go (`go 1.27.0`) | Go + multi-service | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams add separate auth, UI, and scanning components around it.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants a minimal, battle-tested `Apache-2.0` OCI registry for CI mirrors and pull-through caches.
* **Platform builder:** Wants reusable Go `manifest/` and `digestset/` packages beneath custom container platforms.
* **Security engineer:** Wants fast patch rollout (`v3.1.5+`) closing debug credential leaks and webhook redirect SSRF.
* **Switching costs and lock-in:** Low for standard OCI image pulls, moderate for custom `config.yml` storage layouts and Redis GC caches; repeated December `2026` advisories push security-sensitive teams toward [zot](../zot/README.md) or managed registries.

---

## STRIDE Threat Model

| Category | Risk in Distribution (`v3.1.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Content substitution after cred dump | Isolate debug ports; verify image signatures |
| **Tampering** | GC deleting live blobs / digest swap | Pin `v3.1.5+`; check Redis cache upgrade note |
| **Repudiation** | Log injection (`registry/accesslog.go`) | Escape URIs and export structured OTLP logs |
| **Information Disclosure** | Debug config dump / `3xx` secret leak | Disable debug listener; strip headers on `3xx` |
| **Denial of Service** | `parseForwardedHeader` / `FormValue` spill | Cap request sizes; patch past `v3.1.4` |
| **Elevation of Privilege** | Storage credential exposure | Rotate keys if pre-`v3.1.5` debug was exposed |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Debug endpoint dumps config creds | High | Low | Registry takeover and digest swap | Port/config scan | Disable debug listener; rotate creds; `v3.1.5+` |
| GC deletes live blobs | High | Low | Broken image pulls across cluster | Pull `404` spike | Upgrade to `v3.1.5+`; rebuild Redis cache |
| `parseForwardedHeader` CPU DoS | High | Low | Registry unavailability | CPU/latency alert | Patch to `v3.1.5+`; sanitize at ingress |
| Webhook `3xx` secret header leak | Medium | Medium | Credential leak to foreign origin | Egress allowlist | Upgrade to `v3.1.5+`; pin webhook hosts |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CI operators, cloud vendors, and developers needing a minimal CNCF reference OCI registry. |
| **Positioning & Messaging** | Markets "the toolkit to pack, ship, store, and deliver container content" (`distribution.github.io/distribution`, `v3.1.5`). |
| **Distribution & Acquisition Channels** | Distributed via `distribution/distribution` (`10,748` stars), Docker Hub `registry`, and CNCF ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream cloud registries monetize managed hosting (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Decades-long Docker/OCI default familiarity drives ubiquitous CI mirror deployments. |
| **Ecosystem, Partnerships & Moats** | Reference OCI implementation status, CNCF backing, and foundational Go libraries (`distribution/reference`). |
| **Retention, Expansion & Risks** | Simplicity and library reuse retain builders; missing UI/scanner and `2026-12` bugs prompt migrations. |

### Sharbh Counter-GTM Playbook

* **Never leak secrets on `3xx`:** Strip `Authorization` and secret headers automatically on cross-origin HTTP redirects (`GHSA-6cx5-23wg-g9j9`, `srx-policy`, `ADR-0008`).
* **Never expose config dumps on debug routes:** Redact credentials unconditionally in every diagnostic endpoint (`GHSA-9c5r-qj4c-4q98`).
* **Structured logging by default:** Escape or structure URI fields so access logs cannot be forged (`GHSA-w93h-r2pv-959p`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Distribution Effective Today

* Provides the foundational `Apache-2.0` OCI registry engine (`10,748` stars, `v3.1.5`) with lightweight storage drivers and webhook trace context.

### 2. How Sharbh Outperforms or Uses It

* **External OCI audits:** Verifies `v3.1.5+` patches, closed debug endpoints, and Redis GC hygiene inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Safe outbound HTTP clients:** Never re-injects secret headers across cross-origin redirects or logs raw URI userinfo.
* **Memory-safe core:** Keeps Sharbh free of legacy Go multipart `FormValue` temp-file spill vectors.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated debug endpoints that serialize storage credentials (`GHSA-9c5r-qj4c-4q98`).
* Forwarding auth headers to unconfigured origins during `3xx` redirects (`GHSA-6cx5-23wg-g9j9`, `GHSA-jrf7-4m2j-9v7v`).
* Relying on unbounded multipart parsing for small control parameters (`GHSA-wmr7-6h5v-294g`).

---

## Primary Sources

* [distribution/distribution Repository (Apache-2.0)](https://github.com/distribution/distribution)
* [Distribution Official Documentation](https://distribution.github.io/distribution)
* [Distribution `v3.1.5` Release Notes](https://github.com/distribution/distribution/releases/tag/v3.1.5)
* [GHSA-9c5r-qj4c-4q98 (Debug Config Dump)](https://github.com/distribution/distribution/security/advisories/GHSA-9c5r-qj4c-4q98)
* [GHSA-xg3h-gv6q-4qgx (`parseForwardedHeader` Quadratic DoS)](https://github.com/distribution/distribution/security/advisories/GHSA-xg3h-gv6q-4qgx)
* [GHSA-wmr7-6h5v-294g (Multipart `FormValue` Spill)](https://github.com/distribution/distribution/security/advisories/GHSA-wmr7-6h5v-294g)
* [GHSA-w93h-r2pv-959p (Access-Log Injection)](https://github.com/distribution/distribution/security/advisories/GHSA-w93h-r2pv-959p)
* [GHSA-6cx5-23wg-g9j9 (`3xx` Auth Header Leak)](https://github.com/distribution/distribution/security/advisories/GHSA-6cx5-23wg-g9j9)
* [GHSA-jrf7-4m2j-9v7v (Webhook Redirect Secret Leak)](https://github.com/distribution/distribution/security/advisories/GHSA-jrf7-4m2j-9v7v)

---

## Cross-References

* [zot Dossier](../zot/README.md)
* [containerd Dossier](../containerd/README.md)
* [CRI-O Dossier](../cri-o/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
