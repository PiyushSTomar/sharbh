# OpenFeature flagd

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [open-feature/flagd](https://github.com/open-feature/flagd) *(`flagd.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** feature flag evaluation daemon (`core/`, `flagd/`, `flagd-proxy/`, `config/`, `schemas/`, `spec/`, `samples/`, `playground-app/`, `systemd/`, `test/`, `test-harness/`, `docs/`, `benchmark.txt`, `.golangci.yml`, `.pre-commit-config.yaml`, `.release-please-manifest.json`, `.sonarcloud.properties`, `Dockerfile`, `Makefile`, `CHANGELOG.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenFeature flagd** (`open-feature/flagd`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-feature/flagd` | SPDX `Apache-2.0` | release `core/v0.20.0` | stars `1,042` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `flagd` and `flagd-proxy` Go daemons built inside `flagd/` and `flagd-proxy/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless daemon managed via CLI, containers, or `systemd/`. |
| **IDE** | Partial | Ships JSON `schemas/`, `spec/`, `samples/`, and `.devcontainer/`. |
| **Web** | Partial | Includes `playground-app/` for testing flag evaluation rules interactively. |
| **Mobile** | None | Server-side daemon only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,042` stars, `158` forks, and `120` open issues on `open-feature/flagd` (`main` branch).
* **Multi-module releases:** Publishes coordinated component tags (`core/v0.20.0`, `flagd/v0.20.0`, and `flagd-proxy/v0.9.15` all on `2026-12-24`).
* **Deployment & schema assets:** Root ships `systemd/`, `Dockerfile`, `config/`, `schemas/`, `spec/`, and `benchmark.txt`.
* **Unverified CLI flags:** Specific undocumented flags or env vars are `Undisclosed` without inspecting the pinned `flagd/v0.20.0` binary `--help` output.

---

## Core Concepts and Technical Mechanisms

* **Core evaluation engine (`core/`):** Evaluates OpenFeature flag definitions, targeting rules, and variants cleanly inside a standalone Go module.
* **Flag daemon entrypoint (`flagd/`):** Serves evaluation requests and manages configuration sync loops as a Unix-style daemon.
* **Sync proxy (`flagd-proxy/`):** Multiplexes remote flag sync streams to reduce upstream polling fan-out across fleets.
* **Configuration layer (`config/`):** Holds server and provider configuration definitions and defaults.
* **Schema contracts (`schemas/`, `spec/`):** Publishes machine-readable JSON schemas and specifications for flag files and evaluation payloads.
* **Sample flag sets (`samples/`):** Provides ready-to-run JSON flag examples for local smoke testing.
* **Interactive playground (`playground-app/`):** Lets developers experiment with targeting rules and flag schemas in isolation.
* **Systemd integration (`systemd/`):** Supplies service unit files for bare-metal and VM Linux deployments.
* **Verification harnesses (`test/`, `test-harness/`):** Runs conformance and integration checks against flag evaluation behavior.
* **Release and lint tooling (`.release-please-manifest.json`, `release-please-config.json`, `.golangci.yml`, `.sonarcloud.properties`, `renovate.json`):** Automates multi-module versioning and static checks.
* **Why Sharbh uses it as Interop:** Sharbh keeps local feature gates static and pure Rust via `srx-core` and **`cedar-policy`** (`srx-policy`). It interops optionally with external `flagd` daemons when user applications rely on OpenFeature runtime flags (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-policy (Cedar Local)"] --> Client["Optional OpenFeature Client"]
    Client --> Daemon["flagd/ Daemon"]
    Daemon --> Core["core/ Evaluation Engine"]
    Proxy["flagd-proxy/ Sync Multiplexer"] --> Daemon
    Schemas["schemas/ + spec/"] --> Core
    Sample["config/ + samples/"] --> Daemon
```

---

## Release Notes and Feature Evolution

* **`core/v0.20.0`, `flagd/v0.20.0`, `flagd-proxy/v0.9.15` (`2026-12-24`, pushed `2026-12-25`, `1,042` stars, `Apache-2.0`):** Latest coordinated multi-module release wave.
* **Preceding tags:** `flagd-proxy/v0.9.14` and `flagd/v0.19.0` show steady minor-version evolution.
* **Independent versioning:** `core/`, `flagd/`, and `flagd-proxy/` release under separate tag prefixes via `release-please-config.json`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `config/`, `schemas/`, `spec/`, `systemd/`, `Dockerfile`, `Makefile`, `mkdocs.yml`, and `netlify.toml`.
* **Security controls:** Validate flag definition files against `schemas/`, keep sync sources read-only and authenticated, and store remote credentials inside `srx-vault`.
* **Keybindings:** None; headless daemon and optional `playground-app/`.

---

## Developer Workflow Analysis

1. **Keep Sharbh gates local:** Manage internal ADE flags with deterministic config and `cedar-policy` inside `srx-policy` (`ADR-0008`).
2. **Validate user flag schemas:** Check JSON flag configs in user repos against `schemas/` before starting local tests.
3. **Run `flagd` only when needed:** Connect user apps to external `flagd/` or `flagd-proxy/` daemons over OpenFeature endpoints.
4. **Track multi-module pins:** Pin `core/`, `flagd/`, and `flagd-proxy/` versions independently inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,042` stars, `158` forks, and `120` open issues on `open-feature/flagd` (`Apache-2.0`).
* **Evaluation P99 latency and daemon RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Upstream `benchmark.txt` results:** `Unmeasured` by Sharbh; see upstream repo directly.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Untrusted flag-sync source:** Pulling mutable remote flag files without integrity checks can flip application behavior unexpectedly.
* **Multi-module tag drift:** Separate `core/`, `flagd/`, and `flagd-proxy/` tags require careful version matching.
* **User pain points:** Separate Go daemon deployment for teams wanting embedded-only libraries, and no full enterprise management UI inside the repo.

---

## Architectural Trade-offs and Limitations

* **Lightweight Unix daemon vs. full SaaS UI:** Staying focused on `core/`, `flagd/`, and `flagd-proxy/` keeps runtime scope minimal, yet omits enterprise audit dashboards.
* **External Go daemon vs. pure-Rust config:** Sharbh keeps local feature gates zero-daemon in Rust and treats `flagd` strictly as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`Apache-2.0`** OpenFeature daemon (`1,042` stars, `flagd/v0.20.0`). | No built-in enterprise admin console or RBAC UI. |
| Clean `core/`, `flagd-proxy/`, `schemas/`, `spec/`, and `systemd/` layout. | Multi-module tag prefixes add minor upgrade bookkeeping. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` alternative to `FCL-1.0-MIT` (`Flipt`) and `AGPL-3.0` (`Unleash`). | Hosted SaaS vendors compete on analytics and experiment UIs. |
| OpenFeature standardization simplifies switching across providers. | Unauthenticated sync streams risk unintended flag tampering. |

* **Strategic takeaway:** Standardize optional runtime feature-flag interop on **`Apache-2.0`** `open-feature/flagd`, avoiding copyleft and source-available flag servers.

---

## Competitive Positioning and TCO

| Dimension | OpenFeature flagd (`v0.20.0`) | Flipt (`v2.14.3`) | Unleash (`v8.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`FCL-1.0-MIT`** | **`AGPL-3.0`** + `CLA.md` | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Disqualified`** | **`Disqualified`** | Core platform |
| Runtime | Go daemon + proxy | Go + UI | TypeScript + Postgres | Pure Rust (`srx-policy`) |
| Pricing / cost | `$0` OSS | `$0` FCL / paid | `$0` AGPL / paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund lightweight Go daemon hosting and optional `flagd-proxy/` infrastructure.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants a simple, permissive OpenFeature daemon with `flagd-proxy/` sync multiplexing and `systemd/` units.
* **Application developer:** Wants schema-validated local flag files (`samples/`, `schemas/`) and OpenFeature compatibility.
* **Operations operator:** Wants predictable Unix-style daemon deployment with zero database requirement for file-backed flags.
* **Switching costs and lock-in:** Low — OpenFeature interfaces and JSON `schemas/` keep migration friction minimal.

---

## STRIDE Threat Model

| Category | Risk in flagd (`v0.20.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Rogue sync source serves forged flags | Authenticate sync endpoints; creds in `srx-vault` |
| **Tampering** | Mutated flag JSON flips production toggles | Pin signed configs and validate with `schemas/` |
| **Repudiation** | Missing audit history for flag flips | Store flag configs in Git with signed commits |
| **Information Disclosure** | Targeting rules expose tenant IDs | Keep sensitive context local and scoped |
| **Denial of Service** | Unbounded polling floods upstream source | Deploy `flagd-proxy/` and enforce client timeouts |
| **Elevation of Privilege** | Feature flag bypasses security policy | Never replace `srx-policy` with runtime flags |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Malformed flag JSON file | Medium | Medium | Evaluation falls back to defaults | `schemas/` CI check | Revert flag commit and reload daemon |
| Sync proxy outage | High | Low | Stale flags served across fleet | `flagd-proxy/` health alert | Fall back to cached snapshot and restore proxy |
| Flag/policy boundary confusion | Critical | Low | Security gate weakened by toggle | `srx-verify` policy audit | Move security checks strictly into `cedar-policy` |
| Component version mismatch | Low | Medium | Subtle sync protocol mismatch | Release manifest check | Align `core/`, `flagd/`, and `flagd-proxy/` tags |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native teams adopting OpenFeature who prefer minimal Unix-style daemons over heavy platforms. |
| **Positioning & Messaging** | Markets "A feature flag daemon with a Unix philosophy." |
| **Distribution & Acquisition Channels** | Distributed via `open-feature/flagd` (`1,042` stars), `flagd.dev`, Docker, and `systemd/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | OpenFeature SDK ecosystem drives drop-in adoption as a local dev and sidecar daemon. |
| **Ecosystem, Partnerships & Moats** | Vendor-neutral OpenFeature alignment, `Apache-2.0` licensing, and clean `schemas/` specs. |
| **Retention, Expansion & Risks** | Low lock-in aids trust; commercial analytics platforms compete for full-suite buyers. |

### Sharbh Counter-GTM Playbook

* **Zero-daemon local gates:** Keep Sharbh internal gating static and pure Rust inside `srx-core` and `srx-policy` (`ADR-0008`).
* **Preferred OpenFeature interop:** Recommend **`Apache-2.0`** `flagd` over **`FCL-1.0-MIT`** (`Flipt`) and **`AGPL-3.0`** (`Unleash`) when user apps need dynamic flags.
* **Vaulted sync hygiene:** Protect external flag sync credentials inside `srx-vault` and verify schemas via `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenFeature flagd Effective Today

* Provides a lean **`Apache-2.0`** OpenFeature evaluation daemon (`1,042` stars, `core/v0.20.0`) with `flagd-proxy/`, `schemas/`, `spec/`, and `systemd/`.

### 2. How Sharbh Outperforms or Uses It

* **Optional OpenFeature interop:** Connects user apps to external `flagd` daemons strictly as an `Interop` target (`ADR-0008`).
* **Pure-Rust security boundary:** Keeps all capability and sandbox rules inside `cedar-policy` (`srx-policy`), never delegated to feature flags.
* **Schema & cred hygiene:** Validates flag files against `schemas/` and stores sync credentials in `srx-vault` (`srx-verify`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a separate Go daemon for local workspace feature toggles.
* Conflating runtime experimentation toggles with fail-closed security policy.
* Relying on unauthenticated remote sync sources without integrity checks.

---

## Primary Sources

* [open-feature/flagd Repository (Apache-2.0)](https://github.com/open-feature/flagd)
* [flagd Official Site](https://flagd.dev)
* [flagd `core/v0.20.0` Release Notes](https://github.com/open-feature/flagd/releases/tag/core%2Fv0.20.0)
* [flagd `flagd/v0.20.0` Release Notes](https://github.com/open-feature/flagd/releases/tag/flagd%2Fv0.20.0)

---

## Cross-References

* [Flipt Dossier](../flipt/README.md)
* [Unleash Dossier](../unleash/README.md)
* [GrowthBook Dossier](../growthbook/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
