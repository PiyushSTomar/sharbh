# ZITADEL

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [zitadel/zitadel](https://github.com/zitadel/zitadel) *(`zitadel.com`)*
* **Access & License:** Copyleft, **`AGPL-3.0`** (`LICENSE`, `LICENSING.md`)
* **Language / Stack:** **Go** + **TypeScript** identity infrastructure (`cmd/`, `internal/`, `pkg/`, `proto/`, `openapi/`, `backend/`, `console/`, `apps/`, `packages/`, `deploy/`, `benchmark/`, `statik/`, `tests/`, `buf.gen.yaml`, `buf.work.yaml`, `nx.json`, `pnpm-workspace.yaml`, `LICENSING.md`, `API_DESIGN.md`, `TERMINOLOGY.md`, `SECURITY.md`, `AGENTS.md`, `.claude/`, `.cursorrules`, `skills/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **ZITADEL** (`zitadel/zitadel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zitadel/zitadel` | SPDX `AGPL-3.0` | release `v4.23.2` | stars `15,914` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `zitadel` Go server binary inside `cmd/` and `main.go` for setup, start, and operations. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Browser-delivered identity console. |
| **IDE** | Partial | Ships `proto/`, `openapi/`, `AGENTS.md`, `.claude/`, `.cursorrules`, and `skills/`. |
| **Web** | Full | TypeScript `console/` and `apps/` web interfaces managed with `pnpm` and `nx`. |
| **Mobile** | None | No native mobile operator app in the repository. |
| **Tablet** | Partial | Responsive browser access to the web console. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `caos/zitadel` redirects on GitHub to `zitadel/zitadel`.
* **Verified repository scale:** `15,914` stars, `1,519` forks, and `724` open issues on `zitadel/zitadel` (`main` branch).
* **Copyleft license block:** Root `LICENSE` enforces **`AGPL-3.0`** (with `LICENSING.md`), disqualifying code, prompt, template, schema, and primary runtime linkage inside Sharbh's **`Apache-2.0`** core.
* **Release cadence:** Latest `v4.23.2` (`2026-12-22`), with `v4.23.1` and `v4.23.0` also published on `2026-12-22`.

---

## Core Concepts and Technical Mechanisms

* **Copyleft license gate (`LICENSE`, `LICENSING.md`):** **`AGPL-3.0`** network-copyleft terms bar linkage, copying, or schema borrowing inside Sharbh's `Apache-2.0` workspace.
* **Go backend entrypoint (`main.go`, `cmd/`, `backend/`):** Compiles and runs the identity server runtime and CLI subcommands.
* **Core internal services (`internal/`, `pkg/`):** Implements identity domain logic, protocol handling, and reusable Go packages.
* **Protobuf and OpenAPI contracts (`proto/`, `openapi/`, `buf.gen.yaml`, `buf.work.yaml`):** Publishes API specifications (do not copy into Sharbh; clean-room only).
* **Web console and monorepo (`console/`, `apps/`, `packages/`, `nx.json`, `pnpm-workspace.yaml`, `package.json`):** Builds TypeScript administration and login interfaces.
* **Deployment artifacts (`deploy/`, `statik/`):** Packages static assets and deployment manifests for self-hosted operation.
* **Performance harness (`benchmark/`):** Tracks identity benchmark workloads inside the repository.
* **Testing suite (`tests/`):** Verifies API flows and multi-component integration behavior.
* **Architecture docs (`API_DESIGN.md`, `TERMINOLOGY.md`, `ADOPTERS.md`):** Documents public API terminology and design principles.
* **Agent configuration (`AGENTS.md`, `.claude/`, `.cursorrules`, `skills/`):** Guides AI-assisted repository workflows.
* **Why Sharbh marks it Disqualified:** **`AGPL-3.0`** is strictly excluded by `AGENTS.md` Section 1 from code, prompt, template, schema, and primary runtime linkage; Sharbh uses permissive `Apache-2.0` IAM alternatives such as `Ory Hydra`, `Ory Kratos`, or `Keycloak` as `Interop`, and keeps local policy in pure-Rust `cedar-policy` (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Repo["ZITADEL v4.23.2 (AGPL-3.0)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (AGPL-3.0 Excluded)"]
    Sharbh["Sharbh / srx-policy (Cedar Local)"] --> OIDC["Open OIDC / OAuth 2.1 Boundary"]
    OIDC --> Alt["Ory Hydra / Kratos / Keycloak (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v4.23.2` (`2026-12-22`, pushed `2026-12-23`, `15,914` stars, `AGPL-3.0`):** Latest patch release on the `v4.23.x` series.
* **`v4.23.1` (`2026-12-22`) and `v4.23.0` (`2026-12-22`):** Same-day minor and patch releases showing rapid shipping cadence.
* **Legacy repo alias:** Historical `caos/zitadel` URLs redirect on GitHub to `zitadel/zitadel`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `deploy/`, `nx.json`, `pnpm-workspace.yaml`, `buf.work.yaml`, `LICENSING.md`, and `.golangci.yaml`.
* **Sharbh integration rule:** Zero installation, config bundling, or runtime linking inside Sharbh's `Apache-2.0` workspace.
* **Keybindings:** None; browser console and headless Go server.

---

## Developer Workflow Analysis

1. **Enforce clean-room gate:** Reject `zitadel/zitadel` dependencies, protos, templates, and schemas during `srx-verify` license scans.
2. **Study public IAM concepts only:** Read public API docs (`API_DESIGN.md`) for observable multi-tenant identity UX without copying artifacts.
3. **Select permissive IAM:** Configure external `Ory Hydra`, `Ory Kratos`, or `Keycloak` (`Apache-2.0`) over standard OIDC/OAuth 2.1 for enterprise auth.
4. **Keep local policy pure Rust:** Enforce workspace and agent capabilities inside `srx-policy` (`cedar-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `15,914` stars, `1,519` forks, and `724` open issues on `zitadel/zitadel` (`AGPL-3.0`).
* **Token issuance latency and server RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Benchmark directory results (`benchmark/`):** `Unmeasured` by Sharbh; see upstream docs independently.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **License compliance risk:** **`AGPL-3.0`** network-copyleft triggers source-disclosure obligations for modified or linked network services (`LICENSING.md`).
* **Open issue load:** `724` open issues reflect broad multi-surface IAM scope across Go backend (`backend/`) and TypeScript apps (`console/`, `apps/`).
* **User pain points:** Monorepo complexity (`Go` + `pnpm`/`nx` + `buf`), copyleft licensing barriers for commercial embedders, and frequent patch churn (`v4.23.0` -> `v4.23.2` on one day).

---

## Architectural Trade-offs and Limitations

* **All-in-one IAM ergonomics vs. copyleft lock-in:** Combining Go backend, web console, and API specs inside one repo simplifies standalone hosting, yet **`AGPL-3.0`** bars reuse in permissive ADEs.
* **Clean-room separation:** Sharbh learns from public IAM UX concepts while keeping zero code, proto, or schema lineage from `zitadel/zitadel`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Popular `15,914`-star IAM platform with active `v4.23.2` releases. | **`AGPL-3.0`** bars code, proto, schema, and primary runtime linkage. |
| Unified `proto/`, `openapi/`, `console/`, and `deploy/` monorepo. | Large `724` open issue count and heavy Go + Node/pnpm build chain. |

| Opportunities | Threats |
| :--- | :--- |
| Public `TERMINOLOGY.md` and `API_DESIGN.md` clarify IAM UX patterns. | **`Apache-2.0`** rivals (`Ory Hydra`/`Kratos`, `Keycloak`) fit permissive stacks. |
| Strong multi-tenant self-hosted adoption validates demand for simple IAM. | Copyleft compliance reviews block enterprise embedding. |

* **Strategic takeaway:** Keep `ZITADEL` strictly **`Disqualified`**, and connect Sharbh only to open OIDC providers or permissive `Apache-2.0` IAM systems (`Ory`, `Keycloak`).

---

## Competitive Positioning and TCO

| Dimension | ZITADEL (`v4.23.2`) | Ory Kratos (`v26.2.0`) | Ory Hydra (`v26.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`AGPL-3.0`** | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | `Interop` | `Interop` | Core platform |
| Runtime | Go + TS console | Go + SQL DB | Go + SQL DB | Pure Rust (`cedar-policy`) |
| Pricing / cost | `$0` AGPL self-host | `$0` OSS | `$0` OSS | `$0` core |
| Offline / air-gap | Self-hosted | Self-hosted | Self-hosted | Full local-first |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` AGPL self-host license, but commercial embedding requires legal clearance or separate commercial terms (`Undisclosed` from the repo alone).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Identity engineer:** Wants an all-in-one self-hosted identity server with bundled console and typed API specs.
* **Application developer:** Wants standard OIDC/OAuth integration without building login UIs from scratch.
* **Compliance operator:** Wants strict license isolation — **`AGPL-3.0`** triggers immediate disqualification inside `Apache-2.0` products.
* **Switching costs and lock-in:** High for organizations adopting ZITADEL-specific APIs and console workflows; standard OIDC mitigates client migration cost.

---

## STRIDE Threat Model

| Category | Risk in ZITADEL (`v4.23.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Supply-chain or redirect confusion (`caos/zitadel`) | Track canonical `zitadel/zitadel` alias only |
| **Tampering** | Copyleft code or proto copied into Sharbh | Block via `srx-verify` license and clean-room gates |
| **Repudiation** | Unaudited auth config or license waivers | Require signed commits and `ADR` provenance |
| **Information Disclosure** | Exposed login/admin console or token leaks | Store any external OIDC creds inside `srx-vault` |
| **Denial of Service** | Same-day rapid patches imply ops churn | Keep IAM decoupled behind standard OIDC |
| **Elevation of Privilege** | License contamination or misconfigured tenant roles | Keep local agent policy inside `cedar-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AGPL-3.0` code/proto enters Sharbh | Critical | Low | Workspace license violation | `srx-verify` license check | Revert commit and clean-room rewrite |
| Legacy `caos/zitadel` reference missed | Low | Low | Stale dossier metadata | Alias map in `dossiers/sources.md` | Normalize to `zitadel/zitadel` |
| Rapid patch churn breaks self-host | Medium | Medium | Temporary IAM outage | Upstream release notes monitor | Pin tested version or stay on `Interop` IAM |
| Commercial license ambiguity | High | Medium | Delayed enterprise release | Legal review gate | Use `Apache-2.0` alternatives (`Ory`, `Keycloak`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Teams seeking self-hosted multi-tenant identity infrastructure with a bundled web console. |
| **Positioning & Messaging** | Markets "ZITADEL - Identity infrastructure, simplified for you." |
| **Distribution & Acquisition Channels** | Distributed via `zitadel/zitadel` (`15,914` stars), `zitadel.com`, and container images. |
| **Pricing, Packaging & Monetization** | **`AGPL-3.0`** OSS (`$0`); commercial cloud and enterprise pricing is `Undisclosed` from the repo alone. |
| **Sales Motion & Adoption Loop** | Self-hosted AGPL adoption drives teams needing SLA hosting or commercial relief toward paid tiers. |
| **Ecosystem, Partnerships & Moats** | Integrated Go + console UX, Protobuf/OpenAPI specs, and strong `15,914`-star visibility. |
| **Retention, Expansion & Risks** | Deep identity state retains users; **`AGPL-3.0`** pushes permissive buyers to `Ory` or `Keycloak`. |

### Sharbh Counter-GTM Playbook

* **Pure `Apache-2.0` core:** Keep Sharbh free of **`AGPL-3.0`** network-copyleft exposure inside `srx` (`ADR-0008`).
* **Standard OIDC boundary:** Interop exclusively with permissive `Apache-2.0` IAM providers (`Ory Hydra`, `Ory Kratos`, `Keycloak`) or user-supplied OIDC issuers.
* **Clean-room local AuthZ:** Run fast local agent capability policy in pure Rust (`cedar-policy` inside `srx-policy`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes ZITADEL Effective Today

* Combines a popular `15,914`-star Go identity platform (`v4.23.2`), bundled TypeScript console, `proto/` + `openapi/` specs, and active releases.

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero code, proto, prompt, template, schema, or runtime linkage enters Sharbh due to **`AGPL-3.0`**.
* **Permissive IAM path:** Routes enterprise auth over standard OIDC to `Apache-2.0` `Interop` systems (`Ory Hydra`, `Ory Kratos`, `Keycloak`).
* **Pure-Rust local policy:** Evaluates agent and workspace permissions locally via `cedar-policy` (`srx-policy`, `ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* **`AGPL-3.0`** network-copyleft restrictions that block permissive ADE adoption.
* Heavy dual-runtime Go + `pnpm`/`nx` monorepo footprint for identity operations.
* Same-day multi-release churn (`v4.23.0` through `v4.23.2`) creating upgrade fatigue.

---

## Primary Sources

* [zitadel/zitadel Repository (AGPL-3.0)](https://github.com/zitadel/zitadel)
* [ZITADEL Official Site](https://zitadel.com)
* [ZITADEL `v4.23.2` Release Notes](https://github.com/zitadel/zitadel/releases/tag/v4.23.2)
* [ZITADEL `LICENSING.md`](https://github.com/zitadel/zitadel/blob/main/LICENSING.md)
* [ZITADEL `SECURITY.md`](https://github.com/zitadel/zitadel/blob/main/SECURITY.md)

---

## Cross-References

* [Ory Hydra Dossier](../hydra/README.md)
* [Ory Kratos Dossier](../kratos/README.md)
* [Keycloak Dossier](../keycloak/README.md)
* [Kanidm Dossier](../kanidm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
