# Portainer

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [portainer/portainer](https://github.com/portainer/portainer) *(`www.portainer.io`)*
* **Access & License:** Open-source permissive CE, **`Zlib`** (`LICENSE` verified verbatim, Copyright 2018 Portainer.io); commercial Business Edition sold separately
* **Language / Stack:** **TypeScript + Go** container & Kubernetes management UI (`api/`, `app/`, `pkg/`, `build/`, `dev/`, `distribution/`, `analysis/`, `mustache-templates/`, `translations/`, `webpack/`, `openapi-ts.config.ts`, `package.json`, `pnpm-lock.yaml`, `go.mod`, `go.sum`, `vitest.config.mts`, `CLAUDE.md`, `SECURITY.md`, `ATTRIBUTIONS.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop** *(out-of-process external container/K8s GUI only; zero Cargo linkage — Sharbh Cargo allowlist restricts `Zlib` strictly to `zlib-rs`, `foldhash`, and `slotmap`)*
* **Source Entry:** **Portainer** (`portainer/portainer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `portainer/portainer` | SPDX `Zlib` (CE) | release `2.45.6` (`Release 2.45.6 LTS`) | stars `39,069` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Server flags and headless API (`api/`) support automation; primary UX is web-based. |
| **TUI** | None | No native terminal UI inside the repository. |
| **Desktop GUI** | None | Delivered as a container/browser console rather than a native desktop binary. |
| **IDE** | Partial | Ships `CLAUDE.md`, `.storybook/`, and ESLint/Prettier developer configs. |
| **Web** | Full | Rich TypeScript/React web UI (`app/`) built with `webpack/` and `pnpm-lock.yaml`. |
| **Mobile** | Partial | Responsive browser layout only; no native mobile client. |
| **Tablet** | Partial | Responsive web dashboard. |
| **TV** | None | No dedicated wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `39,069` stars, `2,986` forks, and `727` open issues on `portainer/portainer` (`release/2.45` branch).
* **Verified LTS cadence:** `2.45.6` (`2026-12-17`), `2.45.5` (`2026-12-09`), and `2.45.4` (`2026-11-18`), alongside `2.39.9`.
* **License distinction:** Community Edition (`portainer/portainer`) ships under **`Zlib`** (`LICENSE`), while commercial Business Edition features remain proprietary.
* **OpenAPI codegen:** Root configures `openapi-ts.config.ts` to keep TypeScript frontend clients aligned with the Go `api/` backend.

---

## Core Concepts and Technical Mechanisms

* **Go API & control backend (`api/`, `pkg/`, `go.mod`, `go.sum`):** Manages Docker, Docker Swarm, Kubernetes, and Edge environments through a unified REST API.
* **TypeScript web console (`app/`, `webpack/`, `package.json`, `pnpm-lock.yaml`):** Delivers guided stack deployment, logs, exec terminals, and RBAC administration.
* **Typed OpenAPI bridge (`openapi-ts.config.ts`):** Generates TypeScript API bindings directly from backend specifications to reduce schema drift.
* **Packaging & distribution (`build/`, `distribution/`, `dev/`):** Automates container builds, local development stacks, and multi-arch releases.
* **Template engine (`mustache-templates/`, `translations/`):** Renders reusable app templates and localized UI strings.
* **Static analysis & test suite (`analysis/`, `vitest.config.mts`, `.golangci.yaml`):** Runs frontend Vitest checks and backend Go lint gates continuously.
* **Component previewing (`.storybook/`):** Isolates reusable UI components outside full backend stacks.
* **Attribution hygiene (`ATTRIBUTIONS.md`, `LICENSE`):** Tracks third-party license notices cleanly alongside **`Zlib`** CE terms.
* **Security disclosure (`SECURITY.md`):** Documents vulnerability reporting procedures for a widely deployed admin UI (`39,069` stars).
* **Zero Cargo linkage boundary:** Sharbh treats Portainer strictly as an external out-of-process **`Interop`** console and never links `Zlib` web/Go artifacts into Cargo crates (`ADR-0008`).

```mermaid
flowchart LR
    Op["Operator / Developer"] --> Web["Portainer Web UI (app/, 2.45.6 LTS, Zlib CE)"]
    Web --> API["Go Backend API (api/ + pkg/)"]
    API --> Docker["Docker / Swarm Socket"]
    API --> K8s["Kubernetes API"]
    Sharbh["Sharbh / srx-policy (Read-Only Interop)"] --> API
```

---

## Release Notes and Feature Evolution

* **`2.45.6` LTS (`2026-12-17`, pushed `2026-12-23`, `39,069` stars, `Zlib`):** Rapid LTS security and bug-fix cadence (`2.45.6`, `2.45.5`, `2.45.4` inside one month).
* **Prior LTS support (`2.39.9`):** Maintains parallel long-term branch patches for production Docker and Kubernetes fleets.
* **Modernized frontend toolchain:** Migrated to `pnpm-lock.yaml`, `vitest.config.mts`, `eslint.config.mjs`, and `openapi-ts.config.ts`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `package.json`, `pnpm-lock.yaml`, `openapi-ts.config.ts`, `go.mod`, `go.sum`, `tailwind.config.js`, and `.env.defaults`.
* **Security scope:** Never expose Portainer's admin port or Docker socket (`/var/run/docker.sock`) to untrusted networks or autonomous agents; store admin tokens strictly inside `srx-vault`.
* **Keybindings:** Browser navigation shortcuts only; no programmable CLI keymap.

---

## Developer Workflow Analysis

1. **Audit external stacks read-only:** Inspect running Docker/K8s topologies through scoped Portainer tokens held in `srx-vault`.
2. **Keep ADE agent sockets clean:** Never mount `/var/run/docker.sock` inside Sharbh coding workers (`srx-sandbox`).
3. **Track LTS patches:** Verify running instances sit on `2.45.6` LTS or newer before executing deployments.
4. **Log administrative changes:** Mirror stack updates back into Git and record receipts in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `39,069` stars, `2,986` forks, and `727` open issues on `portainer/portainer` (`Zlib` CE).
* **Web UI idle RSS and API latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Multi-cluster sync throughput:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **High-value admin target:** Mounting `/var/run/docker.sock` inside Portainer means any compromised admin token yields full host root execution.
* **CE vs. BE feature split:** Advanced RBAC, GitOps enterprise controls, and audit capabilities live in commercial Business Edition outside the **`Zlib`** CE repo.
* **Substantial open backlog:** `727` open issues reflect broad multi-orchestrator UI surface across Docker, Swarm, and Kubernetes.

---

## Architectural Trade-offs and Limitations

* **All-in-one GUI convenience vs. blast radius:** Makes container administration accessible fast, yet centralizes root-equivalent credentials in one browser-facing service.
* **TypeScript + Go monolith vs. native Rust:** Delivers rich browser ergonomics while consuming heavier runtime complexity than a minimal CLI or `srxd` panel.
* **Open-core CE (`Zlib`) vs. full Apache-2.0:** Permissive CE works cleanly for external ops, though enterprise governance features require commercial BE licensing.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive adoption (`39,069` stars, `2.45.6` LTS, **`Zlib`** CE). | High-value Docker-socket attack surface if exposed publicly. |
| Unified Docker, Swarm, and Kubernetes UI + `openapi-ts.config.ts`. | `727` open issues; advanced RBAC gated behind commercial BE. |

| Opportunities | Threats |
| :--- | :--- |
| Rapid LTS security patching strengthens ops trust. | GitOps-native CLIs and `Backstage` displace click-ops GUIs. |
| Clean OpenAPI backend aids read-only agent auditing. | Browser-based container admin UIs attract credential phishing. |

* **Strategic takeaway:** Respect Portainer's huge **`Zlib`** CE popularity as an optional external **`Interop`** UI for operators while keeping Sharbh agents strictly isolated from Docker sockets and click-ops admin tokens.

---

## Competitive Positioning and TCO

| Dimension | Portainer CE (`2.45.6` LTS) | Rancher (`v2.16.0`) | Backstage (`v1.58.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Zlib`** (CE; BE commercial) | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** (external only) | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | TypeScript + Go | Go | TypeScript | Pure Rust (`srx-ui`) |
| Target scope | Docker + Swarm + K8s UI | Multi-cluster K8s | Software catalog IDP | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` for CE (`Zlib`); commercial Business Edition pricing is `Undisclosed` in repo metadata and scales by node count.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform operator:** Wants a fast browser UI to inspect Docker containers, logs, stacks, and Kubernetes namespaces.
* **Developer:** Wants simple compose stack previews without memorizing long Docker CLI flags.
* **Security engineer:** Needs strict network isolation around Portainer admin endpoints and zero Docker-socket leakage to agents.
* **Switching costs and lock-in:** Low for standard Compose/K8s manifests; medium for teams relying on BE-only RBAC and click-ops stacks.

---

## STRIDE Threat Model

| Category | Risk in Portainer (`2.45.6` LTS) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen browser admin JWT | Store scoped API tokens exclusively inside `srx-vault` |
| **Tampering** | Click-ops mutation diverges from Git | Require Git-committed manifests verified by `srx-verify` |
| **Repudiation** | CE lacks enterprise audit export | Record external API calls inside `srx-verify` |
| **Information Disclosure** | Exposed dashboard leaks container env vars | Block secret reads via `srx-policy` and network ACLs |
| **Denial of Service** | Unbounded log tailing stalls browser/API | Rate-limit queries and run read-only where possible |
| **Elevation of Privilege** | Compromised Portainer reaches Docker socket | Never mount Docker socket inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Admin UI exposed to public internet | Critical | Medium | Full host root takeover | External port scan | Bind localhost/VPN and rotate creds in `srx-vault` |
| Click-ops drift breaks GitOps deploy | Medium | High | Outage or config mismatch | Git diff check | Restore declarative manifest from Git |
| Unpatched LTS lags security fix | High | Low | Remote exploit risk | Release monitor | Upgrade immediately to latest `2.45.x` LTS |
| Stale `api/` token blocks agent query | Low | Medium | Read-only check fails | HTTP 401 notice | Refresh scoped token inside `srx-vault` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Homelab users, SMB DevOps teams, and enterprises managing mixed Docker/Kubernetes fleets. |
| **Positioning & Messaging** | Markets "Making Docker and Kubernetes management easy" (`www.portainer.io`). |
| **Distribution & Acquisition Channels** | Massive GitHub reach (`39,069` stars), single-container installs, and Helm charts. |
| **Pricing, Packaging & Monetization** | Open-core: free **`Zlib`** CE (`$0`) plus paid commercial Business Edition (`Undisclosed` exact tier matrix). |
| **Sales Motion & Adoption Loop** | Zero-friction Docker deploy lands CE quickly; RBAC and enterprise SSO drive BE upgrades. |
| **Ecosystem, Partnerships & Moats** | Huge installed base (`39,069` stars, `2,986` forks) and Docker + K8s simplicity. |
| **Retention, Expansion & Risks** | Familiar UI retains ops teams; GitOps and zero-trust shifts erode raw Docker-socket admin panels. |

### Sharbh Counter-GTM Playbook

* **Zero click-ops drift:** Drive repeatable container/K8s operations from declarative Git manifests checked by `srx-verify`.
* **Zero Cargo `Zlib` leakage:** Keep Sharbh strictly **`Apache-2.0`** pure Rust with Portainer treated solely as an external **`Interop`** web console.
* **Socket-free agent safety:** Store read-only tokens inside `srx-vault` and forbid mounting Docker sockets into `srx-sandbox`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Portainer Effective Today

* Offers the most widely adopted open-source Docker and Kubernetes web console (`39,069` stars, `2.45.6` LTS, **`Zlib`** CE) with a typed `openapi-ts.config.ts` frontend.

### 2. How Sharbh Outperforms or Uses It

* **Read-only external `Interop`:** Interacts strictly out-of-process with zero Cargo linkage (`ADR-0008`), honoring Sharbh's `Zlib` crate restriction (`zlib-rs`, `foldhash`, `slotmap` only).
* **Vaulted scoped tokens:** Keeps API tokens inside `srx-vault` rather than browser storage or shell env files.
* **No Docker socket in agents:** Protects hosts from privilege escalation via fail-closed `srx-sandbox` and `srx-policy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Centralizing root-equivalent Docker sockets behind a browser-facing admin console.
* Open-core feature gating that splits basic RBAC and auditing into proprietary BE builds.
* Click-ops workflow drift disconnected from signed Git commits.

---

## Primary Sources

* [portainer/portainer Repository (Zlib CE)](https://github.com/portainer/portainer)
* [Portainer Official Site](https://www.portainer.io)
* [Portainer `2.45.6` LTS Release Notes](https://github.com/portainer/portainer/releases/tag/2.45.6)
* [Portainer `LICENSE` (Zlib)](https://github.com/portainer/portainer/blob/release/2.45/LICENSE)

---

## Cross-References

* [Incus Dossier](../incus/README.md)
* [Rancher Dossier](../rancher/README.md)
* [Backstage Dossier](../backstage/README.md)
* [k3d Dossier](../k3d/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
