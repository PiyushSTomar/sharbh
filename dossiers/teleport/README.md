# Teleport

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [gravitational/teleport](https://github.com/gravitational/teleport) *(`goteleport.com`)*
* **Access & License:** Copyleft + CLA + proprietary enterprise dir, **`AGPL-3.0`** (`LICENSE`, `CLA.md`, `e/`)
* **Language / Stack:** **Go** + **Rust** + **TypeScript** infrastructure access platform (`lib/`, `api/`, `tool/`, `proto/`, `gen/`, `bpf/`, `session/`, `web/`, `mobile/`, `e/`, `rfd/`, `integrations/`, `integration/`, `e2e/`, `fuzz/`, `Cargo.toml`, `Cargo.lock`, `LICENSE`, `CLA.md`, `SECURITY.md`, `CHANGELOG.md`, `AGENTS.md`, `.agents/`, `.claude/`, `skills/`, `.trivyignore`, `buf-connect-go.gen.yaml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Teleport** (`gravitational/teleport`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gravitational/teleport` | SPDX `AGPL-3.0` | release `v18.11.10` | stars `21,225` | pushed `2026-12-11` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `teleport`, `tsh`, and `tctl` Go binaries built from `tool/` and `lib/`. |
| **TUI** | Partial | Interactive CLI/SSH session flows and terminal recording replay inside `tool/` and `session/`. |
| **Desktop GUI** | Partial | Desktop client components live alongside `web/` and `api/` in the monorepo ecosystem. |
| **IDE** | Partial | Ships `AGENTS.md`, `.agents/`, `.claude/`, `skills/`, and `proto/` contracts. |
| **Web** | Full | TypeScript web UI (`web/`) for infrastructure access, sessions, and audits. |
| **Mobile** | Partial | Contains `mobile/` directory inside the repository tree. |
| **Tablet** | None | No dedicated tablet layout documented in root metadata. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `21,225` stars, `2,216` forks, and `2,770` open issues on `gravitational/teleport` (`master` branch).
* **Copyleft + CLA + Enterprise block:** Root enforces **`AGPL-3.0`** (`LICENSE`), `CLA.md`, and enterprise import hooks (`e/`, `e_imports.go`, `webassets_embed_ent.go`) — strictly **`Disqualified`** under `AGENTS.md` Section 1.
* **Release cadence:** Latest published release `v18.11.10` (`2026-11-16`; newer git tags `v19.0.2`, `v19.0.1`, `v19.0.0`), preceded by `v18.10.0` (`2026-07-09`) and `v18.10.0-rc.2` (`2026-07-07`).
* **Platform signing files:** Root includes `darwin-signing.mk` and `entitlements/` for macOS packaging.

---

## Core Concepts and Technical Mechanisms

* **Copyleft and CLA gate (`LICENSE`, `CLA.md`, `e/`, `e_imports.go`):** **`AGPL-3.0`**, contributor CLA, and proprietary enterprise hooks bar code, template, proto, and schema reuse inside Sharbh.
* **Core libraries and API (`lib/`, `api/`, `proto/`, `gen/`):** Implements infrastructure access logic, gRPC/Connect APIs (`buf-connect-go.gen.yaml`), and generated stubs.
* **CLI and daemon binaries (`tool/`):** Builds core access server and client command-line tools.
* **Enhanced eBPF auditing (`bpf/`, `session/`):** Captures low-level session activity and audit playback streams on Linux hosts.
* **Web and mobile surfaces (`web/`, `mobile/`, `webassets_embed.go`, `webassets_embed_ent.go`):** Embeds TypeScript web assets into Go binaries with enterprise split tags.
* **Rust workspace components (`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`):** Incorporates Rust tooling directly inside the polyglot monorepo.
* **Architecture design records (`rfd/`):** Tracks public Requests for Discussion (study concepts only; never copy verbatim text).
* **Integrations ecosystem (`integrations/`, `integration/`):** Hosts external system connectors and integration test suites.
* **Verification and fuzzing (`e2e/`, `fuzz/`, `.trivyignore`):** Tests end-to-end access paths, parser fuzzing, and container scan exceptions.
* **Agent config metadata (`AGENTS.md`, `.agents/`, `.claude/`, `skills/`):** Configures AI-assisted development inside the repository.
* **Why Sharbh marks it Disqualified:** **`AGPL-3.0`** + `CLA.md` + enterprise `e/` boundary strictly violate `AGENTS.md` Section 1; Sharbh builds clean-room **`Apache-2.0`** identity, session auditing, and local policy inside `srx-policy` (`cedar-policy`), `srx-vault`, and `srx-telemetry` (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Teleport v18.11.10 (AGPL-3.0 + CLA + e/)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (AGPL-3.0 / CLA Excluded)"]
    Sharbh["Sharbh / srx-policy (Cedar Local)"] --> Vault["srx-vault (Short-Lived Creds)"]
    Sharbh --> Audit["srx-telemetry (Session Audit)"]
    Sharbh --> Mesh["srx-mesh (iroh Native Rust)"]
```

---

## Release Notes and Feature Evolution

* **`v18.11.10` (`2026-11-16`, pushed `2026-12-11`, `21,225` stars, `AGPL-3.0`):** Latest published release in the `v18.x` series.
* **Newer git tags (`v19.0.2`, `v19.0.1`, `v19.0.0`):** Major-version `v19` tags exist in git without a matching latest GitHub release entry at snapshot time.
* **Preceding releases:** `v18.10.0` (`2026-07-09`) and `v18.10.0-rc.2` (`2026-07-07`) reflect mature enterprise major-release cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `Makefile`, `version.mk`, `darwin-signing.mk`, `entitlements/`, `tsconfig.json`, `pnpm-workspace.yaml`, `Cargo.toml`, and `buf-go.gen.yaml`.
* **Sharbh integration rule:** Zero installation, proto copying, RFD copying, or runtime linkage inside Sharbh's `Apache-2.0` workspace.
* **Keybindings:** None in Sharbh; upstream CLI and web console manage their own interactions.

---

## Developer Workflow Analysis

1. **Block `AGPL-3.0` artifacts:** Reject `gravitational/teleport` dependencies, Go/Rust crates, protos, and schemas inside `srx-verify`.
2. **Study public UX concepts only:** Observe certificate-based access and session audit concepts without copying `rfd/`, code, or templates.
3. **Keep creds ephemeral in Sharbh:** Manage scoped secrets and tokens inside `srx-vault` with short TTLs.
4. **Enforce local policy in Rust:** Author agent and workspace capability rules using `cedar-policy` inside `srx-policy` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `21,225` stars, `2,216` forks, and `2,770` open issues on `gravitational/teleport` (`AGPL-3.0`).
* **Proxy latency, eBPF overhead, and cluster RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Major-upgrade downtime:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, `.trivyignore`, and NVD for current CVEs (no CVEs invented).
* **License & CLA exposure:** **`AGPL-3.0`**, `CLA.md`, and enterprise `e/` splits trigger strict disqualification for `Apache-2.0` products.
* **Huge attack & issue surface:** `2,770` open issues across Go, Rust, TypeScript, eBPF (`bpf/`), macOS signing, and mobile (`mobile/`) reflect very large complexity.
* **User pain points:** Heavy polyglot monorepo upgrades (`v18 -> v19`), enterprise feature gating behind `e/`, and strict AGPL copyleft licensing.

---

## Architectural Trade-offs and Limitations

* **Unified identity-access suite vs. polyglot complexity:** Bundling SSH, web, mobile, eBPF auditing, and enterprise hooks delivers broad enterprise coverage, yet drives large operational and licensing overhead.
* **Clean-room separation:** Sharbh maintains zero code, proto, RFD, or Rust-crate lineage from `gravitational/teleport`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `21,225`-star platform with `bpf/` auditing, `fuzz/`, and `rfd/` docs. | **`AGPL-3.0`** + `CLA.md` + proprietary enterprise `e/` hooks block reuse. |
| Broad multi-surface footprint (`tool/`, `web/`, `mobile/`, `integrations/`). | Heavy `2,770` open issues and Go + Rust + TS monorepo build complexity. |

| Opportunities | Threats |
| :--- | :--- |
| Public concepts validate demand for audited, short-lived infra access. | Permissive stacks (`Tailscale` client, `OpenBao`, `iroh`) reduce lock-in. |
| Strong enterprise awareness for certificate-based zero-trust workflows. | **`AGPL-3.0`** and enterprise paywalls push OSS teams to permissive alternatives. |

* **Strategic takeaway:** Keep `Teleport` strictly **`Disqualified`**, and build audited, short-lived credential workflows cleanly inside `Apache-2.0` `srx-vault`, `srx-policy`, and `srx-telemetry`.

---

## Competitive Positioning and TCO

| Dimension | Teleport (`v18.11.10`) | Tailscale (`v1.106.7`) | NetBird (`v0.86.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`AGPL-3.0`** + `CLA.md` | `BSD-3-Clause` client (SaaS control) | Split `BSD-3-Clause` / **`AGPL-3.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | `Interop` | **`Disqualified`** | Core platform |
| Runtime | Go + Rust + TS + eBPF | Go + WireGuard | Go + WireGuard | Pure Rust (`cedar-policy` + `iroh`) |
| Pricing / cost | `$0` AGPL / paid enterprise | Free tier / paid SaaS | `$0` AGPL self-host / SaaS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` AGPL community license; enterprise pricing and SLA terms are `Undisclosed` from the repo alone.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants short-lived certificate access and unified session recording (`bpf/`, `session/`) across servers and clusters.
* **Platform developer:** Wants standardized CLI and web access without managing static SSH keys.
* **Compliance operator:** Wants strict license isolation — **`AGPL-3.0`**, `CLA.md`, and `e/` enterprise splits trigger immediate disqualification.
* **Switching costs and lock-in:** High due to deep cluster enrollment, identity connectors, and enterprise-gated features (`e/`).

---

## STRIDE Threat Model

| Category | Risk in Teleport (`v18.11.10`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged certs if CA keys leak | Isolate ephemeral signing secrets in `srx-vault` |
| **Tampering** | **`AGPL-3.0`** code or `rfd/` text copied into Sharbh | Enforce clean-room gate in `srx-verify` |
| **Repudiation** | Missing audit history on agent/operator sessions | Record signed session events in `srx-telemetry` |
| **Information Disclosure** | Recorded sessions expose terminal secrets | Redact secrets and restrict access via `srx-policy` |
| **Denial of Service** | Polyglot monorepo churn (`v18 -> v19`) risks outages | Keep Sharbh core modular and pure Rust |
| **Elevation of Privilege** | Overbroad enterprise role mappings (`e/`) | Enforce fail-closed `cedar-policy` defaults |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AGPL-3.0` or `e/` artifact enters Sharbh | Critical | Low | License breach / enterprise block | `srx-verify` license audit | Revert commit and implement clean-room |
| Major `v18 -> v19` tag divergence | Medium | Medium | Deployment version confusion | Release tracker check | Verify release notes before upgrading |
| Session recording leaks secret | High | Medium | Credential exposure in audit logs | Secret redaction scanner | Rotate credential in `srx-vault` |
| eBPF collector compatibility break | Medium | Medium | Missing Linux host audit events | Kernel probe health check | Fall back to structured app-level audit |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-mature enterprises needing unified, audited infrastructure access for engineers and automated workloads. |
| **Positioning & Messaging** | Markets "The easiest, and most secure way to access and protect all of your infrastructure." |
| **Distribution & Acquisition Channels** | Distributed via `gravitational/teleport` (`21,225` stars), `goteleport.com`, packages, and Helm charts. |
| **Pricing, Packaging & Monetization** | **`AGPL-3.0`** community edition plus proprietary `e/` enterprise editions (`Undisclosed` exact pricing in repo). |
| **Sales Motion & Adoption Loop** | Community adoption drives compliance-driven enterprises toward paid `e/` features and hosted cloud. |
| **Ecosystem, Partnerships & Moats** | Deep `bpf/` session auditing, broad `integrations/`, and mature `21,225`-star enterprise credibility. |
| **Retention, Expansion & Risks** | Fleet-wide enrollment retains buyers; **`AGPL-3.0`** + `CLA.md` + `e/` gating alienate strict OSS stacks. |

### Sharbh Counter-GTM Playbook

* **Open `Apache-2.0` security core:** Keep DCO-only governance with zero **`AGPL-3.0`**, zero CLA, and zero `e/` paywall inside `srx` (`ADR-0008`).
* **Built-in pure-Rust controls:** Combine `srx-policy` (`cedar-policy`), `srx-vault`, and `srx-telemetry` without deploying a separate Go/TS/eBPF suite.
* **Lightweight agent mesh:** Pair local short-lived auth with `iroh` (`srx-mesh`) instead of heavy centralized access proxies.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Teleport Effective Today

* Offers a mature `21,225`-star identity-access platform (`v18.11.10`) with `bpf/` session auditing, `fuzz/` testing, `proto/` APIs, and `rfd/` design transparency.

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero code, crate, proto, `rfd/`, template, or runtime linkage enters Sharbh due to **`AGPL-3.0`**, `CLA.md`, and enterprise `e/` splits.
* **Clean-room pure Rust:** Implements fail-closed access policy (`cedar-policy`), vaulted secrets (`srx-vault`), and structured session telemetry (`srx-telemetry`) under **`Apache-2.0`** (`ADR-0008`).
* **No open-core gate:** Ships core security and auditing primitives directly in the open repository without proprietary `e/` imports.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* **`AGPL-3.0`** + `CLA.md` + proprietary enterprise `e/` split inside one repository.
* Massive polyglot monorepo (`Go` + `Rust` + `TypeScript` + `eBPF` + `mobile/`) inflating upgrade and maintenance cost.
* High `2,770` open-issue backlog driven by sprawling monolithic scope.

---

## Primary Sources

* [gravitational/teleport Repository (AGPL-3.0)](https://github.com/gravitational/teleport)
* [Teleport Official Site](https://goteleport.com)
* [Teleport `v18.11.10` Release Notes](https://github.com/gravitational/teleport/releases/tag/v18.11.10)
* [Teleport `SECURITY.md`](https://github.com/gravitational/teleport/blob/master/SECURITY.md)
* [Teleport `CLA.md`](https://github.com/gravitational/teleport/blob/master/CLA.md)

---

## Cross-References

* [Tailscale Dossier](../tailscale/README.md)
* [NetBird Dossier](../netbird/README.md)
* [ZITADEL Dossier](../zitadel/README.md)
* [Kanidm Dossier](../kanidm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
