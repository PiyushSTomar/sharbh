# Woodpecker CI

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [woodpecker-ci/woodpecker](https://github.com/woodpecker-ci/woodpecker) *(`woodpecker-ci.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`, module `go.woodpecker-ci.org/woodpecker/v3` in `go.mod`) container-native CI/CD engine (`.github/`, `.vscode/`, `.woodpecker/`, `agent/`, `cli/`, `cmd/`, `contrib/`, `docker/`, `docs/`, `e2e/`, `nfpm/`, `pipeline/`, `rpc/`, `server/`, `shared/`, `tools/`, `version/`, `web/`, `woodpecker-go/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Woodpecker CI** (`woodpecker-ci/woodpecker`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `woodpecker-ci/woodpecker` | SPDX `Apache-2.0` | release `v3.21.0` | stars `8,457` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `woodpecker-cli` for local lint, exec, secret, and repo management (`cli/`). |
| **TUI** | Partial | Uses `charm.land/huh/v2` and `charm.land/lipgloss/v2` for interactive terminal prompts (`go.mod`). |
| **Desktop GUI** | None | Self-hosted server and agent binaries. |
| **IDE** | None | No official IDE extension in core repo (`.vscode/` holds repo dev settings only). |
| **Web** | Full | Built-in web UI (`web/`) for pipelines, logs, secrets, and forge auth. |
| **Mobile** | None | No official mobile app. |
| **Tablet** | Partial | Responsive web interface. |
| **TV** | None | No built-in wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Constant-time token fix (`v3.21.0`, `#7638`):** Replaces non-constant-time agent token comparison flagged by Critical `GHSA-5wxh-57rp-c5r6` (`2026-11-30`).
* **November `2026` advisory cluster:** Six advisories published `2026-11-08` through `2026-11-30` spanning agent tokens, clone-step credentials, anonymous event streams, deployment bypass, XSS, and gRPC panic.
* **Lightweight Go SDK (`woodpecker-go/`):** Exposes typed API clients alongside OpenAPI specs (`getkin/kin-openapi v0.154.0`).
* **Multi-forge native support (`go.mod`):** Integrates `gitea.dev/sdk v1.6.0`, `forgejo-sdk/forgejo/v4`, and container runners (`docker/cli v29.10.2+incompatible`).

---

## Core Concepts and Technical Mechanisms

* **Server + gRPC Agent split (`server/`, `agent/`, `rpc/`):** Separates forge webhooks, scheduling, and UI (`server/`) from stateless container pipeline executors (`agent/`) over gRPC (`rpc/`).
* **Go module stack (`go.mod`):** Targets `go 1.27.0` with `expr-lang/expr v1.18.2`, `getkin/kin-openapi v0.154.0`, `bmatcuk/doublestar/v4 v4.10.7`, and `charm.land/huh/v2 v2.0.3`.
* **Forge integrations (`go.mod`):** Pulls `codeberg.org/mvdkleijn/forgejo-sdk/forgejo/v4` and `gitea.dev/sdk v1.6.0`, pairing cleanly with self-hosted [Gitea](../gitea/README.md).
* **Container execution engine (`pipeline/`, `docker/`):** Runs each YAML workflow step in an isolated container using `docker/cli v29.10.2+incompatible` or alternative backends.
* **Non-constant-time agent token bug (`GHSA-5wxh-57rp-c5r6`, `2026-11-30`):** Critical advisory resolved in `v3.21.0` (`#7638`) where agent tokens were compared non-constant-time.
* **Clone-step credential exposure (`GHSA-6frq-4g8m-8xw9`, `2026-11-09`):** High advisory notes the default clone step was not treated as a plugin, letting pipeline configs reach owner forge credentials.
* **Private event stream leak (`GHSA-2v4j-v468-3c3v`, `2026-11-30`):** Medium advisory sends pipeline events from private and internal projects to anonymous stream clients.
* **Deployment gate bypass (`GHSA-3vqp-vpc5-9846`, `2026-11-30`):** Medium advisory reports restarting a deployment pipeline ignores `Allow deployments`.
* **Login `error_uri` XSS (`GHSA-7852-27mj-v5c9`, `2026-11-08`):** Medium advisory renders `error_uri` on the login page without URL scheme validation.
* **gRPC `Next` panic (`GHSA-fhhx-3cvv-6473`, `2026-11-08`):** Medium advisory crashes the server on an agent gRPC `Next` request missing a label filter.
* **Why Sharbh uses it as Interop:** Sharbh runs local verification directly inside pure-Rust worktrees and triggers external Woodpecker CI servers over API/webhooks while auditing `v3.21.0+` security fixes inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Forge["Gitea / Forgejo / GitHub"] --> Srv["Woodpecker v3.21.0 Server (Apache-2.0)"]
    Srv --> GRPC["rpc gRPC (Constant-Time Token)"]
    GRPC --> Agent["Stateless Pipeline Agent"]
    Agent --> Steps["Isolated Container Steps"]
    Srv --> Srx["Sharbh srx-verify CI Audit"]
```

---

## Release Notes and Feature Evolution

* **`v3.21.0` (`2026-11-25`, pushed `2026-12-25`, `8,457` stars, `Apache-2.0`):** Switches agent token verification to constant-time comparison (`#7638`) alongside security and forge-integration updates.
* **Preceding releases:** `v3.20.1` (`2026-10-29`) and `v3.20.0` (`2026-10-28`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `go.woodpecker-ci.org/woodpecker/v3`, `go 1.27.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `agent/`, `cli/`, `cmd/`, `contrib/`, `docker/`, `e2e/`, `nfpm/`, `pipeline/`, `rpc/`, `server/`, `shared/`, `tools/`, `web/`, `woodpecker-go/`.
* **Configuration surface:** Environment variables (`WOODPECKER_*`), `.woodpecker.yml` / `.woodpecker/*.yml` pipeline definitions, agent label filters, forge OAuth settings, and plugin allowlists.
* **Keybindings:** Browser UI navigation and `huh/v2` CLI prompts.

---

## Developer Workflow Analysis

1. **Pin `v3.21.0+` immediately:** Obtain constant-time agent token comparison (`#7638`, `GHSA-5wxh-57rp-c5r6`) and November `2026` fixes.
2. **Isolate default clone step privileges:** Treat clone steps as restricted plugins to guard forge credentials (`GHSA-6frq-4g8m-8xw9`).
3. **Authenticate event streams and lock `Allow deployments`:** Block anonymous access to private pipeline metadata (`GHSA-2v4j-v468-3c3v`).
4. **Integrate externally from Sharbh:** Keep CI server daemons outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,457` stars on `woodpecker-ci/woodpecker` (`Apache-2.0`), latest release `v3.21.0`.
* **Step scheduling latency and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-5wxh-57rp-c5r6` (Critical, `2026-11-30`):** Agent tokens compared in non-constant time (fixed in `v3.21.0`, `#7638`).
* **`GHSA-6frq-4g8m-8xw9` (High, `2026-11-09`):** Default clone step not treated as plugin, exposing repo owner's forge credentials to pipeline config.
* **`GHSA-2v4j-v468-3c3v` (Medium, `2026-11-30`):** Event stream sends private and internal pipeline events to anonymous clients.
* **`GHSA-3vqp-vpc5-9846` (Medium, `2026-11-30`):** Restarting a deployment pipeline ignores `Allow deployments`.
* **`GHSA-7852-27mj-v5c9` (Medium, `2026-11-08`):** Reflected XSS on login page via unchecked `error_uri` scheme.
* **`GHSA-fhhx-3cvv-6473` (Medium, `2026-11-08`):** Agent gRPC `Next` request without label filter crashes server.
* **User pain points:** Six `2026-11` advisories spanning auth, event leaks, and clone-step trust; smaller plugin ecosystem than [Jenkins](../jenkins/README.md).

---

## Architectural Trade-offs and Limitations

* **Simple container-native CI vs. hardening maturity:** Keeping server and agents minimal makes self-hosting vastly simpler than [Jenkins](../jenkins/README.md), yet `2026-11` bugs in token timing, anonymous event streams, and default clone privileges show active security hardening is still catching up.
* **External CI boundary:** Sharbh consumes Woodpecker strictly as an external `Interop` target over API/webhooks.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` container-native CI (`8,457` stars, `v3.21.0`) with simple server/agent split and `Gitea`/Forgejo SDKs. | Six `2026-11` advisories including Critical token timing, High clone-step cred exposure, and event-stream leaks. |
| Interactive `huh/v2` CLI, OpenAPI specs (`kin-openapi`), and low ops complexity vs. JVM CI. | Smaller enterprise footprint and plugin catalog than [Jenkins](../jenkins/README.md). |

| Opportunities | Threats |
| :--- | :--- |
| Natural `Apache-2.0` CI companion for self-hosted [Gitea](../gitea/README.md) teams. | Built-in forge CI (GitHub Actions, Gitea Actions) reduces standalone CI demand. |
| Fast `v3.21.0` security cadence matches modern DevSecOps upgrade practices. | Repeated event-stream and clone-step flaws raise multi-tenant risk. |

* **Strategic takeaway:** Model Woodpecker CI as a lightweight `Apache-2.0` `Interop` CI engine, enforcing `v3.21.0+`, constant-time auth, and clone-step credential isolation in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Woodpecker CI (`v3.21.0`) | Jenkins (`jenkins-2.596`) | Gitea (`v28.5.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `MIT` (core) | `MIT` | Clean-room `Apache-2.0` core |
| Runtime | Go (`go 1.27.0`) | Java JVM monolith | Go single binary | Pure Rust |
| Step model | Container-per-step | In-process plugins + agents | Actions runner | Sandboxed local/refinery |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; low maintenance spend on one Go server plus stateless agent containers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Self-hosted platform engineer:** Wants an `Apache-2.0`, YAML-first CI engine pairing cleanly with [Gitea](../gitea/README.md) or Forgejo.
* **Security engineer:** Wants constant-time agent token auth (`#7638`), private event streams, and strict clone-step isolation.
* **Small dev team:** Wants low-ops container pipelines without running a [Jenkins](../jenkins/README.md) JVM estate.
* **Switching costs and lock-in:** Low for container-step YAML pipelines, moderate for custom Woodpecker plugins and secret mappings; `2026-11` advisories create pressure to stay on latest `v3.21+` or move to native forge Actions.

---

## STRIDE Threat Model

| Category | Risk in Woodpecker CI (`v3.21.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Non-constant-time agent tokens | Enforce `v3.21.0+` (`#7638`) and mTLS |
| **Tampering** | Restart bypasses `Allow deployments` | Audit deployment gates explicitly |
| **Repudiation** | Unaudited pipeline triggers | Record signed trigger metadata externally |
| **Information Disclosure** | Anonymous stream / clone-step cred leak | Require auth on streams; isolate clone creds |
| **Denial of Service** | gRPC `Next` missing label crash | Validate RPC inputs; pin `v3.21.0+` |
| **Elevation of Privilege** | Login `error_uri` reflected XSS | Strict URL scheme allowlist (`https://`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Agent token timing attack (`GHSA-5wxh-57rp-c5r6`) | Critical | Low | Fake agent joins CI server | Version scan | Upgrade to `v3.21.0+`; rotate agent tokens |
| Clone-step cred leak (`GHSA-6frq-4g8m-8xw9`) | High | Medium | Owner forge token exposure | Pipeline config audit | Treat clone step as restricted plugin; patch |
| Anonymous private event leak | Medium | Medium | Private repo metadata leak | Unauth stream probe | Require auth on event streams; patch |
| gRPC `Next` nil/missing-label panic | Medium | Low | Server outage for all agents | Restart telemetry | Patch past `2026-11-08`; validate RPCs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Self-hosted Git teams, homelabbers, and SMB engineering groups avoiding Jenkins complexity. |
| **Positioning & Messaging** | Markets "a simple CI engine with great extensibility" (`woodpecker-ci.org`, `v3.21.0`). |
| **Distribution & Acquisition Channels** | Distributed via `woodpecker-ci/woodpecker` (`8,457` stars), Docker, Helm, and Linux `nfpm/` packages. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` community OSS (`$0`); no heavy enterprise lock-in. |
| **Sales Motion & Adoption Loop** | Lightweight Docker Compose setup and Gitea/Forgejo pairing drive organic adoption. |
| **Ecosystem, Partnerships & Moats** | Drone heritage, clean `Apache-2.0` license, `forgejo`/`gitea` SDK depth, and low resource footprint. |
| **Retention, Expansion & Risks** | Clean YAML DX retains teams; built-in forge Actions compete directly for new projects. |

### Sharbh Counter-GTM Playbook

* **Constant-time secret checks everywhere:** Mirror `#7638` across all Sharbh token, HMAC, and pairing verifiers (`srx-policy`, `ADR-0008`).
* **Isolate privileged bootstrap steps:** Never expose owner forge credentials to untrusted repo-defined configs (`GHSA-6frq-4g8m-8xw9`).
* **Authenticate every stream:** Close anonymous subscriptions to internal event streams by default (`GHSA-2v4j-v468-3c3v`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Woodpecker CI Effective Today

* Delivers a clean `Apache-2.0` container-native CI engine (`8,457` stars, `v3.21.0`) with simple server/agent gRPC architecture and native Gitea/Forgejo SDK support.

### 2. How Sharbh Outperforms or Uses It

* **External CI integration:** Audits `v3.21.0+` patch posture, event-stream auth, and clone-step isolation inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Pure-Rust cryptographic hygiene:** Applies constant-time comparisons and strict URL scheme checks across every local endpoint.
* **No embedded CI daemon:** Keeps server/agent orchestration strictly external to `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Comparing shared bearer/agent tokens with non-constant-time equality (`GHSA-5wxh-57rp-c5r6`).
* Broadcasting private project events to unauthenticated SSE/stream clients (`GHSA-2v4j-v468-3c3v`).
* Giving repo-configurable steps access to privileged clone credentials (`GHSA-6frq-4g8m-8xw9`).

---

## Primary Sources

* [woodpecker-ci/woodpecker Repository (Apache-2.0)](https://github.com/woodpecker-ci/woodpecker)
* [Woodpecker CI Official Site](https://woodpecker-ci.org)
* [Woodpecker CI `v3.21.0` Release Notes](https://github.com/woodpecker-ci/woodpecker/releases/tag/v3.21.0)
* [GHSA-5wxh-57rp-c5r6 (Non-Constant-Time Agent Token)](https://github.com/woodpecker-ci/woodpecker/security/advisories/GHSA-5wxh-57rp-c5r6)
* [GHSA-6frq-4g8m-8xw9 (Clone-Step Forge Credentials)](https://github.com/woodpecker-ci/woodpecker/security/advisories/GHSA-6frq-4g8m-8xw9)
* [GHSA-2v4j-v468-3c3v (Anonymous Event Stream Leak)](https://github.com/woodpecker-ci/woodpecker/security/advisories/GHSA-2v4j-v468-3c3v)
* [GHSA-3vqp-vpc5-9846 (`Allow deployments` Bypass)](https://github.com/woodpecker-ci/woodpecker/security/advisories/GHSA-3vqp-vpc5-9846)
* [GHSA-7852-27mj-v5c9 (`error_uri` Reflected XSS)](https://github.com/woodpecker-ci/woodpecker/security/advisories/GHSA-7852-27mj-v5c9)
* [GHSA-fhhx-3cvv-6473 (gRPC `Next` Crash)](https://github.com/woodpecker-ci/woodpecker/security/advisories/GHSA-fhhx-3cvv-6473)

---

## Cross-References

* [Gitea Dossier](../gitea/README.md)
* [Jenkins Dossier](../jenkins/README.md)
* [Tekton Dossier](../tekton/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
