# Grafana Pyroscope

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [grafana/pyroscope](https://github.com/grafana/pyroscope) *(`grafana.com/oss/pyroscope`)*
* **Access & License:** Strong network copyleft, **`AGPL-3.0`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.10`, `toolchain go1.27.5`) + TypeScript `ui/` continuous profiling platform (`.agents/`, `.claude/`, `.cursor/`, `.devcontainer/`, `.github/`, `.idea/`, `.vscode/`, `api/`, `cmd/`, `docs/`, `examples/`, `images/`, `lidia/`, `og/`, `operations/`, `pkg/`, `tools/`, `ui/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Grafana Pyroscope** (`grafana/pyroscope`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `grafana/pyroscope` | SPDX `AGPL-3.0` | release `v2.5.1` | stars `11,773` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `pyroscope` Go binary (`cmd/`) plus profiling push/query APIs (`api/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Browser-based flamegraph exploration only. |
| **IDE** | Partial | Repository includes `.agents/`, `.claude/`, `.cursor/`, `.idea/`, and `.vscode/` metadata; no official IDE extension. |
| **Web** | Full | TypeScript `ui/` flamegraph explorer and Grafana plugin integration. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive browser flamegraphs; desktop-oriented UX. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `pyroscope-io/pyroscope` redirects to `grafana/pyroscope` on GitHub.
* **Maintenance branch:** Upstream ships `v2.4.5` (`2026-12-03`) alongside `v2.5.1` (`2026-12-03`).
* **UI-only `v2.5.1` security update:** Release notes state updated npm packages (`tar`, `cross-spawn`, `zod`, `minimatch`) apply to UI build/lint tooling only and are not included in the binary or container image.
* **Connect-RPC API stack (`go.mod`):** Uses `connectrpc.com/connect` (`v1.19.2`), `connectrpc.com/grpchealth` (`v1.4.0`), `dolthub/swiss` (`v0.2.1`), and `colega/zeropool`.

---

## Core Concepts and Technical Mechanisms

* **Continuous profiling engine (`pkg/`, `cmd/`):** Collects CPU, heap, goroutine, and mutex profiles to locate line-level hot paths.
* **Connect-RPC ingestion/query API (`api/`, `go.mod`):** Exposes typed RPC contracts built over `connectrpc.com/connect` (`v1.19.2`).
* **High-speed Go maps and pools (`go.mod`):** Uses `dolthub/swiss` (`v0.2.1`) and `colega/zeropool` to lower allocation pressure during flamegraph merges.
* **Flamegraph web UI (`ui/`):** Renders differential and single-shot flamegraphs in TypeScript.
* **UI `tar` v8.0.2 security update (`v2.5.1`, `#6173`):** Fixes symlink containment bypasses, PAX extended header injection, and archive memory exhaustion in UI build deps.
* **UI `cross-spawn` fix (`v2.5.1`, `#6180`):** Bumps `cross-spawn` to `v7.1.2` for `CVE-2026-137199` (Windows batch-file command injection).
* **UI `zod` fix (`v2.5.1`, `#6180`):** Bumps `zod` to `v4.6.7` for `CVE-2023-54404` (memory exhaustion on oversized constrained collections).
* **UI `minimatch` fix (`v2.5.1`, `#6180`):** Bumps `minimatch` to `v11.0.10` for `CVE-2026-118764` (ReDoS/DoS) and `CVE-2026-140006` (`minimatch.escape()` mismatch).
* **`AGPL-3.0` strong network copyleft:** Blocks code, UI, schema, or runtime linkage inside Sharbh's `Apache-2.0` core.
* **Open profiling standards alternative:** Export standard `pprof` or OpenTelemetry Profiles (`OTLP`) externally via [OpenTelemetry Collector](../otel-collector/README.md) (`Apache-2.0`).
* **Why Sharbh disqualifies it:** Sharbh excludes Pyroscope strictly due to `AGPL-3.0` strong network copyleft (`ADR-0008`), keeping local profiling pure Rust with zero JS/UI toolchain or copyleft dependency.

```mermaid
flowchart LR
    App["App / Runtime Profiles"] --> Pyr["Grafana Pyroscope v2.5.1 (AGPL-3.0 Disqualified)"]
    Srx["Sharbh Local Profiler / pprof / OTLP"] --> OTel["OpenTelemetry Collector (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v2.5.1` (`2026-12-03`, pushed `2026-12-24`, `11,773` stars, `853` forks, `AGPL-3.0`):** Updated UI build/lint dependencies: `tar v8.0.2` (`#6173`), `cross-spawn v7.1.2` (`CVE-2026-137199`), `zod v4.6.7` (`CVE-2023-54404`), and `minimatch v11.0.10` (`CVE-2026-118764`, `CVE-2026-140006`, `#6180`).
* **Maintenance branch:** `v2.4.5` (`2026-12-03`) tracks the previous minor release.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/grafana/pyroscope/v2`, `go 1.26.10` (`toolchain go1.27.5`), `connect v1.19.2`, `dolthub/swiss v0.2.1`, `LICENSE` (`AGPL-3.0`).
* **Repository layout:** `.agents/`, `.claude/`, `.cursor/`, `.devcontainer/`, `.github/`, `.idea/`, `.vscode/`, `api/`, `cmd/`, `docs/`, `examples/`, `images/`, `lidia/`, `og/`, `operations/`, `pkg/`, `tools/`, `ui/`.
* **Configuration surface:** YAML config and flags for object storage, retention, and Connect-RPC endpoints (documented for architectural study only).
* **Keybindings:** Browser flamegraph zoom/search shortcuts inside `ui/`.

---

## Developer Workflow Analysis

1. **Enforce clean-room exclusion:** Do not copy Pyroscope Go code, `ui/` TypeScript, `lidia/` internals, or API schemas into Sharbh.
2. **Use open wire formats:** Emit standard `pprof` or `OTLP` profiles via `srx-telemetry` and [OpenTelemetry Collector](../otel-collector/README.md) (`ADR-0008`).
3. **Avoid heavy JS dev toolchains:** Note how `v2.5.1` needed four npm CVE bumps just for UI build/lint packages.
4. **Study differential flamegraph UX:** Build clean-room native Rust profiling views when needed without `AGPL-3.0` exposure.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,773` stars and `853` forks on `grafana/pyroscope` (`AGPL-3.0`), release `v2.5.1`.
* **Agent CPU overhead and storage compression:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `grafana/pyroscope` as of `2026-12-24`.
* **UI build-dep CVEs fixed in `v2.5.1`:** `tar v8.0.2` (symlink/PAX/DoS), `CVE-2026-137199` (`cross-spawn`), `CVE-2023-54404` (`zod`), `CVE-2026-118764` and `CVE-2026-140006` (`minimatch`).
* **Copyleft legal risk:** `AGPL-3.0` triggers source-disclosure obligations for modified network services.
* **User pain points:** Node/npm CVE churn inside `ui/`, `AGPL-3.0` licensing constraints, and multi-tenant LGTM deployment weight.

---

## Architectural Trade-offs and Limitations

* **Integrated flamegraph platform vs. `AGPL-3.0` and npm burden:** Pyroscope delivers strong continuous profiling UX, yet couples Go services with a TypeScript UI toolchain under `AGPL-3.0` copyleft.
* **Clean-room pure-Rust posture:** Sharbh avoids both `AGPL-3.0` obligations and npm build dependencies.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Popular continuous profiling platform (`11,773` stars, `853` forks) with clean Connect-RPC APIs and Grafana LGTM integration. | **`AGPL-3.0` strong network copyleft** disqualifies Sharbh code, UI, schema, or runtime linkage. |
| Active `v2.5.1` security hygiene covering UI dev/build dependency CVEs. | JavaScript/TypeScript `ui/` toolchain attracts frequent npm CVE churn (`tar`, `zod`, `minimatch`, `cross-spawn`). |

| Opportunities | Threats |
| :--- | :--- |
| Observable differential flamegraph UX inspires future clean-room Rust views. | `AGPL-3.0` pushes permissive-first platforms toward pure OpenTelemetry Profiles and `Apache-2.0` stacks. |
| `OTLP` profiling convergence decouples agents from proprietary backends. | Cloud APM vendors bundle zero-ops continuous profiling directly. |

* **Strategic takeaway:** Keep Pyroscope strictly `Disqualified` under `AGPL-3.0` and export open `pprof`/`OTLP` profiles instead.

---

## Competitive Positioning and TCO

| Dimension | Grafana Pyroscope (`v2.5.1`) | OpenTelemetry Collector (`v0.167.0`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- |
| Primary license | `AGPL-3.0` (`Disqualified`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Continuous profiling + UI | Vendor-neutral `OTLP` pipeline | Local bounded `/metrics` + OTLP |
| Pricing / cost | `$0` OSS (copyleft cost) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Extensibility | Connect-RPC + Grafana UI | OTel receivers/exporters | Rust traits + `OTLP` |

* **Operational TCO:** `AGPL-3.0` compliance review and storage/UI maintenance add cost over pure `OTLP`/`pprof` tooling.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Performance engineer:** Wants always-on flamegraphs pinpointing CPU and heap regressions per line.
* **SRE operator:** Wants continuous profiling correlated with traces and metrics inside Grafana.
* **Security / legal team:** Screens out `AGPL-3.0` copyleft and npm build-chain CVEs.
* **Switching costs and lock-in:** Moderate; historical flamegraph stores bind to Pyroscope's storage layout, while `OTLP`/`pprof` emission reduces agent lock-in during migration or churn away from `AGPL-3.0`.

---

## STRIDE Threat Model

| Category | Risk in Grafana Pyroscope (`v2.5.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated profile ingestion | Zero Pyroscope linkage inside Sharbh |
| **Tampering** | npm build-dep attacks (`tar`, `cross-spawn`) | Zero Node/npm deps in Sharbh runtime |
| **Repudiation** | Copyleft attribution disputes | Ban Pyroscope code/schemas in Sharbh |
| **Information Disclosure** | Symbol/stack names leak internal paths | Scrub paths on any external telemetry export |
| **Denial of Service** | `zod`/`minimatch` exhaustion bugs | Avoid JS parsers; enforce bounded Rust limits |
| **Elevation of Privilege** | Privileged eBPF profilers on dev hosts | Keep privileged profilers outside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AGPL-3.0` license contamination | High | Low | Legal/relicense exposure | `cargo xtask` check | Remove any copied artifact immediately |
| UI `tar` symlink escape (`< v2.5.1`) | High | Low | Build-host file overwrite | Dep scanner | Upgrade build deps / avoid npm |
| `minimatch` ReDoS (`CVE-2026-118764`) | Medium | Low | Lint/build hang | Dep scanner | Bump to `v11.0.10+` |
| Profile storage growth | Medium | High | High object-store bill | Retention metrics | Tune sampling and TTL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering orgs using Grafana LGTM who want continuous profiling linked to traces and logs. |
| **Positioning & Messaging** | Markets "Continuous Profiling Platform. Debug performance issues down to a single line of code" (`grafana.com/oss/pyroscope/`). |
| **Distribution & Acquisition Channels** | Distributed via `grafana/pyroscope` (`11,773` stars), Docker Hub, Helm charts, and Grafana Cloud. |
| **Pricing, Packaging & Monetization** | Free `AGPL-3.0` OSS (`$0`); commercial Grafana Cloud Profiles revenue reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-core SaaS pull: developers try self-hosted Pyroscope, then adopt managed Grafana Cloud Profiles. |
| **Ecosystem, Partnerships & Moats** | Strong `11,773`-star brand, former standalone Pyroscope community, and Grafana Cloud integration. |
| **Retention, Expansion & Risks** | Correlated Grafana UX retains users; `AGPL-3.0` deters permissive-first platform builders. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust, zero-npm positioning:** Avoid JS UI build-chain CVE churn and `AGPL-3.0` constraints entirely.
* **Open-format profiling:** Emit standard `pprof`/`OTLP` through [OpenTelemetry Collector](../otel-collector/README.md) (`Apache-2.0`).
* **Clean-room boundary:** Zero Pyroscope code, UI, or schema copying inside Sharbh (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Grafana Pyroscope Effective Today

* Popularizes continuous flamegraph profiling (`11,773` stars, `v2.5.1`) with Connect-RPC APIs and tight Grafana integration.

### 2. How Sharbh Outperforms or Uses It

* **Zero copyleft exposure:** Rejects `AGPL-3.0` code, UI, and runtime coupling (`srx-telemetry`, `srx-policy`, `ADR-0008`).
* **Pure-Rust toolchain:** Avoids npm CVE churn (`tar`, `cross-spawn`, `zod`, `minimatch`) completely.
* **Open profiling standards:** Targets `pprof`/`OTLP` rather than vendor-specific backends.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* `AGPL-3.0` strong network copyleft blocking permissive reuse.
* Heavy JavaScript build-dependency trees requiring recurring security rollups (`v2.5.1`).
* Requiring a multi-service cloud stack to inspect local performance bottlenecks.

---

## Primary Sources

* [grafana/pyroscope Repository (AGPL-3.0)](https://github.com/grafana/pyroscope)
* [Grafana Pyroscope Official Page](https://grafana.com/oss/pyroscope/)
* [Grafana Pyroscope `v2.5.1` Release Notes](https://github.com/grafana/pyroscope/releases/tag/v2.5.1)

---

## Cross-References

* [Grafana Dossier](../grafana/README.md)
* [Grafana Tempo Dossier](../tempo/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
