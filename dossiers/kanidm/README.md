# Kanidm

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [kanidm/kanidm](https://github.com/kanidm/kanidm) *(`kanidm.com`)*
* **Access & License:** Copyleft, **`MPL-2.0`** (`LICENSE.md`)
* **Language / Stack:** **Rust** identity management platform (`server/`, `libs/`, `proto/`, `tools/`, `unix_integration/`, `platform/`, `pykanidm/`, `rlm_kanidm/`, `book/`, `examples/`, `scripts/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `.rustfmt.toml`, `deno.json`, `allowed_signers`, `LICENSE.md`, `RELEASE_NOTES.md`, `SECURITY.md`, `AGENTS.md`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kanidm** (`kanidm/kanidm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kanidm/kanidm` | SPDX `MPL-2.0` | release `v1.12.4` | stars `5,717` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust `kanidm` CLI and `kanidmd` server tools built inside `tools/` and `server/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Server and Unix integration daemons only. |
| **IDE** | Partial | Ships `book/`, `examples/`, `proto/`, and `AGENTS.md`. |
| **Web** | Partial | Bundled server web flows and admin docs; built via Rust workspace and `deno.json`. |
| **Mobile** | None | No native mobile app inside the repository. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,717` stars, `382` forks, and `278` open issues on `kanidm/kanidm` (`master` branch).
* **Weak-copyleft license block:** Root `LICENSE.md` enforces **`MPL-2.0`**, which `AGENTS.md` Section 1 excludes from Sharbh's **`Apache-2.0`** workspace despite being pure Rust.
* **Unix & RADIUS integrations:** Root ships `unix_integration/` (Unix integration), `rlm_kanidm/` (RADIUS), and `pykanidm/` (Python client).
* **Release cadence:** Latest `v1.12.4` (`2026-12-15`), preceded by `v1.12.3` (`2026-12-08`) and `v1.12.2` (`2026-11-26`).

---

## Core Concepts and Technical Mechanisms

* **Copyleft license gate (`LICENSE.md`):** **`MPL-2.0`** bars crate linkage, source copying, and schema borrowing inside Sharbh's `Apache-2.0` core.
* **Rust server workspace (`server/`, `libs/`, `Cargo.toml`, `Cargo.lock`):** Organizes the identity server and shared internal crates.
* **Pinned Rust toolchain (`rust-toolchain.toml`, `clippy.toml`, `.rustfmt.toml`, `.cargo/`):** Controls compiler version and lint discipline.
* **Protocol definitions (`proto/`):** Defines internal and external wire structures (do not copy into Sharbh).
* **CLI and operator tools (`tools/`):** Supplies administration and diagnostic command-line utilities.
* **Unix integration (`unix_integration/`, `platform/`):** Connects host OS authentication and identity resolution paths cleanly.
* **External language bindings (`pykanidm/`, `rlm_kanidm/`):** Extends integration to Python clients and RADIUS deployments.
* **Documentation book (`book/`, `examples/`, `RELEASE_NOTES.md`):** Documents operator guides, configuration examples, and upgrade notes.
* **Commit signing metadata (`allowed_signers`):** Tracks maintainer SSH signing keys directly inside the repository.
* **Web asset tooling (`deno.json`, `scripts/`):** Supports front-end asset checks and release scripts.
* **Why Sharbh marks it Disqualified:** Even though Kanidm is pure Rust, **`MPL-2.0`** is strictly excluded by `AGENTS.md` Section 1; Sharbh enforces zero crate linkage and builds clean-room **`Apache-2.0`** identity boundaries using `cedar-policy` (`srx-policy`) plus optional `Apache-2.0` OIDC `Interop` (`Ory Hydra`, `Ory Kratos`, `Keycloak`) (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Kanidm v1.12.4 (Rust, MPL-2.0)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (MPL-2.0 Excluded)"]
    Sharbh["Sharbh / srx-policy (Apache-2.0 Rust)"] --> OIDC["Open OIDC / Passkey Standards"]
    OIDC --> Alt["Ory Kratos / Hydra / Keycloak (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v1.12.4` (`2026-12-15`, pushed `2026-12-23`, `5,717` stars, `MPL-2.0`):** Latest patch release of the pure-Rust identity management platform.
* **`v1.12.3` (`2026-12-08`):** Prior weekly patch release on the `1.12.x` line.
* **`v1.12.2` (`2026-11-26`):** Preceding patch release demonstrating active maintenance and steady fixes.
* **Supply-chain note:** Repository includes `allowed_signers` for SSH commit verification.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `Cargo.toml`, `rust-toolchain.toml`, `clippy.toml`, `.rustfmt.toml`, `shell.nix`, `deno.json`, and `Makefile`.
* **Sharbh integration rule:** Zero crate dependency, config copying, or runtime linkage inside Sharbh's `Apache-2.0` workspace.
* **Keybindings:** None; CLI tools and headless identity server.

---

## Developer Workflow Analysis

1. **Block `MPL-2.0` crates:** Reject `kanidm` crates and transitive `MPL-2.0` dependencies during `srx-verify` / `cargo deny` audits.
2. **Study public Rust IAM UX only:** Review high-level public documentation (`book/`) for ergonomic passkey and host-auth patterns without copying code.
3. **Use permissive OIDC targets:** Connect enterprise logins to `Apache-2.0` `Interop` providers (`Ory Kratos`, `Ory Hydra`, `Keycloak`).
4. **Keep local policy pure Rust:** Enforce workspace and agent capabilities inside `srx-policy` (`cedar-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,717` stars, `382` forks, and `278` open issues on `kanidm/kanidm` (`MPL-2.0`).
* **Server RSS, login latency, and throughput:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Test suite timing:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **License contamination risk:** Because Kanidm is written in Rust, developers may accidentally add a `kanidm` crate; **`MPL-2.0`** triggers Sharbh's excluded-license block.
* **Multi-surface auth risk:** Directory, Unix, and RADIUS bridges widen the security boundary if misconfigured.
* **User pain points:** Smaller ecosystem than `Keycloak` or `Ory`, plus **`MPL-2.0`** restrictions for strict `Apache-2.0` Rust projects.

---

## Architectural Trade-offs and Limitations

* **Memory-safe Rust IAM vs. `MPL-2.0` restriction:** Kanidm achieves strong pure-Rust ergonomics, yet file-level copyleft (`MPL-2.0`) excludes direct reuse inside Sharbh.
* **Clean-room separation:** Sharbh keeps zero dependency or schema lineage from `kanidm/kanidm` while maintaining `Apache-2.0` purity.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Memory-safe pure-Rust IAM (`5,717` stars, `v1.12.4`, `allowed_signers`). | **`MPL-2.0`** bars crate linkage and copying inside `Apache-2.0` Sharbh. |
| Unified `server/`, `unix_integration/`, `rlm_kanidm/`, and `pykanidm/`. | Smaller enterprise plugin ecosystem than `Keycloak` or `Ory`. |

| Opportunities | Threats |
| :--- | :--- |
| Validates pure-Rust identity ergonomics and SSH-signed repos. | **`Apache-2.0`** alternatives (`Ory Kratos`, `Ory Hydra`, `Keycloak`) allow reuse. |
| Strong community interest in lightweight replacements for heavy Java IAM. | Accidental Cargo imports create license-gate CI failures. |

* **Strategic takeaway:** Respect **`MPL-2.0`** strictly — keep `Kanidm` **`Disqualified`** and build Sharbh identity integrations on open OIDC plus `Apache-2.0` crates.

---

## Competitive Positioning and TCO

| Dimension | Kanidm (`v1.12.4`) | Ory Kratos (`v26.2.0`) | ZITADEL (`v4.23.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MPL-2.0`** | `Apache-2.0` | **`AGPL-3.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | `Interop` | **`Disqualified`** | Core platform |
| Runtime | Pure Rust | Go + SQL DB | Go + TS console | Pure Rust (`cedar-policy`) |
| Pricing / cost | `$0` MPL OSS | `$0` OSS | `$0` AGPL self-host | `$0` core |
| Offline / air-gap | Self-hosted | Self-hosted | Self-hosted | Full local-first |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund self-hosted ops and compliance review for `MPL-2.0` modified files.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Systems engineer:** Wants a fast, memory-safe Rust identity directory with Unix and RADIUS integrations.
* **Rust developer:** Wants clean Cargo-built identity tooling without JVM or Go operations.
* **Compliance operator:** Wants strict license allowlist enforcement — **`MPL-2.0`** triggers disqualification under `AGENTS.md` Section 1.
* **Switching costs and lock-in:** Moderate for custom directory schemas and Unix integration deployments; open OIDC reduces app-level lock-in.

---

## STRIDE Threat Model

| Category | Risk in Kanidm (`v1.12.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Supply-chain mismatch on cloned forks | Verify upstream URLs and `allowed_signers` norms |
| **Tampering** | Accidental `MPL-2.0` crate added to `Cargo.toml` | Block via `srx-verify` and license allowlist gates |
| **Repudiation** | Missing record of license exclusion waivers | Zero waivers allowed without explicit ADR review |
| **Information Disclosure** | Host credential leakage across Unix/RADIUS bridges | Store any external auth tokens strictly in `srx-vault` |
| **Denial of Service** | External directory outage breaks logins | Keep local workspace access decoupled and fail-closed |
| **Elevation of Privilege** | Misconfigured Unix or directory group mapping | Enforce local capability isolation in `cedar-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `MPL-2.0` crate enters `Cargo.lock` | Critical | Medium | License allowlist CI failure | `srx-verify` / `cargo deny` | Remove crate and replace with `Apache-2.0` |
| Directory schema mismatch on upgrade | High | Low | Login or Unix auth outage | `RELEASE_NOTES.md` check | Restore backup and pin tested release |
| RADIUS/Unix bridge misconfig | High | Low | Host access regression | Auth integration tests | Isolate bridge and roll back config |
| External IAM unavailable | Medium | Medium | Remote auth fails closed | Health check alert | Use local workspace credentials safely |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux/Unix systems teams and self-hosters seeking a lightweight Rust identity platform. |
| **Positioning & Messaging** | Markets "Kanidm: A simple, secure, and fast identity management platform." |
| **Distribution & Acquisition Channels** | Distributed via `kanidm/kanidm` (`5,717` stars), `kanidm.com`, Cargo workspace, and OS packages. |
| **Pricing, Packaging & Monetization** | Free `MPL-2.0` OSS (`$0`); no hosted commercial pricing disclosed in the repo. |
| **Sales Motion & Adoption Loop** | Lightweight Rust footprint and Unix integration drive grassroots homelab and engineering adoption. |
| **Ecosystem, Partnerships & Moats** | Pure-Rust reliability, SSH-signed commits (`allowed_signers`), and opinionated security defaults. |
| **Retention, Expansion & Risks** | Deep Unix/directory integration retains teams; **`MPL-2.0`** limits permissive Rust embedding. |

### Sharbh Counter-GTM Playbook

* **Zero `MPL-2.0` exposure:** Keep every Sharbh crate strictly within the `AGENTS.md` permissive license allowlist (`Apache-2.0` core).
* **Open OIDC interop:** Support external `Apache-2.0` IAM providers (`Ory Kratos`, `Ory Hydra`, `Keycloak`) over standard protocols.
* **Native Rust policy:** Run fast, fail-closed workspace authorization with `cedar-policy` inside `srx-policy` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kanidm Effective Today

* Delivers a pure-Rust identity management platform (`5,717` stars, `v1.12.4`) with `unix_integration/`, `rlm_kanidm/`, `allowed_signers`, and disciplined toolchain pins.

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero crate linkage, source copying, or schema borrowing enters Sharbh due to **`MPL-2.0`**.
* **Permissive Rust core:** Keeps local authorization pure Rust and **`Apache-2.0`** via `cedar-policy` (`srx-policy`, `ADR-0008`).
* **Standard OIDC interop:** Connects enterprise identity flows only to permissive `Apache-2.0` `Interop` targets (`Ory`, `Keycloak`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* **`MPL-2.0`** file-level copyleft incompatible with Sharbh's strict permissive crate allowlist.
* Secondary `deno.json` and `pykanidm/` tooling outside a pure-Rust workspace.
* Heavy directory server coupling for local single-developer ADE authorization.

---

## Primary Sources

* [kanidm/kanidm Repository (MPL-2.0)](https://github.com/kanidm/kanidm)
* [Kanidm Official Site](https://kanidm.com)
* [Kanidm `v1.12.4` Release Notes](https://github.com/kanidm/kanidm/releases/tag/v1.12.4)
* [Kanidm `LICENSE.md`](https://github.com/kanidm/kanidm/blob/master/LICENSE.md)
* [Kanidm `SECURITY.md`](https://github.com/kanidm/kanidm/blob/master/SECURITY.md)

---

## Cross-References

* [ZITADEL Dossier](../zitadel/README.md)
* [Ory Kratos Dossier](../kratos/README.md)
* [Ory Hydra Dossier](../hydra/README.md)
* [Keycloak Dossier](../keycloak/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
