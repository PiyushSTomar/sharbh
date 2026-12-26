# HashiCorp Boundary

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [hashicorp/boundary](https://github.com/hashicorp/boundary) *(`boundaryproject.io`)*
* **Access & License:** Source-available, **`BSL-1.1`** (`LICENSE`, `NOASSERTION` — Business Source License, Licensor: IBM)
* **Language / Stack:** **Go** identity-based infrastructure access manager (`cmd/`, `internal/`, `api/`, `sdk/`, `plugins/`, `globals/`, `version/`, `enos/`, `testing/`, `tools/`, `scripts/`, `ci/`, `META.d/`, `buf.work.yaml`, `buf.gen.yaml`, `buf.openapiv2.gen.yaml`, `buf.testing.gen.yaml`, `scan.hcl`, `.semgrep/`, `.copywrite.hcl`, `sql-style-guide.md`, `depowners.md`, `LICENSE`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **HashiCorp Boundary** (`hashicorp/boundary`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hashicorp/boundary` | SPDX `BSL-1.1` (`NOASSERTION`) | release `v0.21.3` | stars `4,059` | pushed `2026-11-16` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `boundary` Go CLI, controller, and worker binaries built inside `cmd/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | Partial | Root references desktop usage (`boundary_desktop_example.gif`); separate desktop client sits outside core repo. |
| **IDE** | Partial | Ships `api/`, `sdk/`, `buf.openapiv2.gen.yaml`, and `plugins/`. |
| **Web** | Partial | Controller APIs serve separate admin UI components; core repo is API/CLI focused. |
| **Mobile** | None | No mobile app inside the repository. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,059` stars, `331` forks, and `111` open issues on `hashicorp/boundary` (`main` branch).
* **Source-available license block:** Root `LICENSE` enforces **`BSL-1.1`** (Business Source License, Licensor: International Business Machines Corporation) — strictly **`Disqualified`** under `AGENTS.md` Section 1.
* **Release cadence:** Latest `v0.21.3` (`2026-04-30`), released alongside `v0.20.3` and `v0.19.5` (`2026-04-30`); newer submodule tags `api/v0.0.62` and `sdk/v0.0.60`.
* **License/scan tooling:** Root includes `.copywrite.hcl`, `.semgrep/`, `scan.hcl`, and `depowners.md`.

---

## Core Concepts and Technical Mechanisms

* **Source-available license gate (`LICENSE`):** **`BSL-1.1`** bars code, proto, plugin, and schema reuse inside Sharbh's **`Apache-2.0`** workspace.
* **Controller and worker CLI (`cmd/`):** Hosts `boundary` server, worker proxy, and client command-line entrypoints.
* **Core internal domain (`internal/`):** Implements identity-based session brokering, auth flows, and persistent state logic.
* **API and SDK modules (`api/`, `sdk/`):** Publishes Go API and SDK modules with independent tag prefixes (`api/v0.0.62`, `sdk/v0.0.60`).
* **Buf and OpenAPI v2 generation (`buf.work.yaml`, `buf.gen.yaml`, `buf.openapiv2.gen.yaml`, `buf.testing.gen.yaml`):** Generates gRPC and REST API specs cleanly.
* **Plugin architecture (`plugins/`):** Extends host discovery and external service integration points.
* **Global constants and versioning (`globals/`, `version/`):** Centralizes shared identifiers, bounds, and release metadata.
* **Enos integration harness (`enos/`, `testing/`):** Orchestrates distributed controller/worker end-to-end tests.
* **Repository governance (`depowners.md`, `sql-style-guide.md`, `.copywrite.hcl`, `META.d/`):** Enforces dependency ownership, SQL conventions, and copyright headers.
* **Security scanning (`scan.hcl`, `.semgrep/`, `ci/`):** Automates static security checks inside CI pipelines.
* **Why Sharbh marks it Disqualified:** **`BSL-1.1`** is strictly excluded by `AGENTS.md` Section 1 from code, prompt, template, schema, and primary runtime linkage; Sharbh builds clean-room **`Apache-2.0`** access control with `cedar-policy` (`srx-policy`), `srx-vault`, and `iroh` (`srx-mesh`) (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Boundary v0.21.3 (BSL-1.1)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (BSL-1.1 Excluded)"]
    Sharbh["Sharbh / srx-policy (Cedar Local)"] --> Vault["srx-vault (Scoped Creds)"]
    Sharbh --> Mesh["srx-mesh (iroh Native Rust)"]
    Sharbh --> Alt["Nebula (MIT) / Tailscale (Interop)"]
```

---

## Release Notes and Feature Evolution

* **`v0.21.3` (`2026-04-30`, pushed `2026-11-16`, `4,059` stars, `BSL-1.1`):** Latest published release alongside backports `v0.20.3` and `v0.19.5` (same date).
* **Submodule tags:** Newer `api/v0.0.62` and `sdk/v0.0.60` tags show continued module maintenance after the April 2026 core release.
* **Corporate licensor update:** Root `LICENSE` lists Licensor as **International Business Machines Corporation (IBM)**.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `buf.work.yaml`, `scan.hcl`, `.golangci.yml`, `.copywrite.hcl`, `Makefile`, `Dockerfile`, and `go.mod`.
* **Sharbh integration rule:** Zero installation, code copying, proto borrowing, or runtime linkage inside Sharbh's **`Apache-2.0`** workspace.
* **Keybindings:** None in Sharbh; upstream CLI and desktop tools govern their own interactions.

---

## Developer Workflow Analysis

1. **Enforce `BSL-1.1` block:** Reject `hashicorp/boundary` Go modules, protos, and schemas inside `srx-verify`.
2. **Keep local policy pure Rust:** Enforce workspace and agent access rules natively in `cedar-policy` (`srx-policy`, `ADR-0008`).
3. **Keep transport permissive:** Use pure-Rust **`iroh`** (`srx-mesh`) or optional **`MIT`** `Nebula` / `Tailscale` overlays for remote devboxes.
4. **Manage ephemeral secrets locally:** Store scoped credentials inside `srx-vault` instead of deploying controller/worker brokers.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,059` stars, `331` forks, and `111` open issues on `hashicorp/boundary` (`BSL-1.1`).
* **Session broker latency and worker RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Database overhead:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Source-available compliance trap:** `NOASSERTION` SPDX metadata obscures **`BSL-1.1`** restrictions until the root `LICENSE` text is verified directly.
* **Slower core release cadence:** Latest core release (`v0.21.3`) dates to `2026-04-30` (nearly 8 months before snapshot date).
* **User pain points:** **`BSL-1.1`** relicensing concerns, controller/worker + SQL DB operational weight, and tight HashiCorp/IBM ecosystem coupling.

---

## Architectural Trade-offs and Limitations

* **Controller/worker broker model vs. `BSL-1.1` & ops footprint:** Centralizing access policies eases enterprise audits, yet demands dedicated Go brokers, SQL storage, and **`BSL-1.1`** compliance review.
* **Clean-room separation:** Sharbh maintains zero code, proto, or schema lineage from `hashicorp/boundary`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `buf.work.yaml`, `api/`, `sdk/`, `plugins/`, and `enos/` engineering. | **`BSL-1.1`** source-available license bars reuse inside `Apache-2.0` Sharbh. |
| Good `depowners.md`, `.semgrep/`, and `scan.hcl` hygiene (`111` open issues). | Slower core release cadence (`v0.21.3`, `2026-04-30`) and broker ops weight. |

| Opportunities | Threats |
| :--- | :--- |
| Validates demand for identity-based session brokering without static SSH keys. | Permissive overlays (`Nebula` `MIT`, `iroh`) and `Tailscale` compete strongly. |
| IBM backing sustains enterprise Vault/Boundary integration buyers. | **`BSL-1.1`** drives OSS forks and permissive ADE exclusions. |

* **Strategic takeaway:** Keep `HashiCorp Boundary` **`Disqualified`** under **`BSL-1.1`**; deliver lightweight identity-scoped access inside pure-Rust `srx-policy`, `srx-vault`, and `srx-mesh`.

---

## Competitive Positioning and TCO

| Dimension | Boundary (`v0.21.3`) | Nebula (`v1.12.0`) | Tailscale (`v1.106.7`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`BSL-1.1`** (`NOASSERTION`) | **`MIT`** | `BSD-3-Clause` client (SaaS control) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Interop`** | Core platform |
| Runtime | Go controller/worker | Go Noise overlay | Go WireGuard | Pure Rust (`iroh` + `cedar-policy`) |
| Pricing / cost | `$0` BSL / paid enterprise | `$0` MIT OSS | Free tier / paid SaaS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` BSL restricted use; commercial enterprise pricing under IBM/HashiCorp is `Undisclosed` from the repo alone.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants identity-based access brokers for dynamic cloud hosts without distributing static SSH keys.
* **Platform developer:** Wants typed OpenAPI/gRPC clients (`api/`, `sdk/`) for automating session setup.
* **Compliance operator:** Wants clean permissive licensing — **`BSL-1.1`** triggers immediate disqualification inside `Apache-2.0` builds.
* **Switching costs and lock-in:** High when tied deeply to Vault/Boundary credential brokering and enterprise plugins.

---

## STRIDE Threat Model

| Category | Risk in Boundary (`v0.21.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged session tokens reach dynamic workers | Store ephemeral creds strictly inside `srx-vault` |
| **Tampering** | **`BSL-1.1`** code or proto enters Sharbh | Enforce clean-room gate in `srx-verify` |
| **Repudiation** | `NOASSERTION` masks `BSL-1.1` license terms | Verify root `LICENSE` headers explicitly |
| **Information Disclosure** | Broker logs leak target credentials | Redact secrets and scope logs in `srx-telemetry` |
| **Denial of Service** | Controller/worker outage blocks host access | Use P2P `iroh` (`srx-mesh`) locally without brokers |
| **Elevation of Privilege** | Overbroad target grant exposes prod hosts | Enforce fail-closed `cedar-policy` per capability |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `BSL-1.1` artifact enters Sharbh | Critical | Low | Workspace license violation | Root `LICENSE` audit | Revert commit and keep clean-room |
| Controller DB outage | High | Low | All brokered sessions halt | Controller health alert | Fail over DB or route via direct P2P |
| Slow upstream security backport | Medium | Medium | Prolonged exposure on older branch | Release cadence check | Prefer actively patched permissive stacks |
| Plugin compatibility drift | Medium | Low | Dynamic host discovery breaks | `enos/` test gate | Pin plugin and SDK versions strictly |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises already standardized on HashiCorp/IBM Vault and Terraform seeking identity-based infrastructure access. |
| **Positioning & Messaging** | Markets "Boundary enables identity-based access management for dynamic infrastructure." |
| **Distribution & Acquisition Channels** | Distributed via `hashicorp/boundary` (`4,059` stars), `boundaryproject.io`, and HashiCorp/IBM packaging. |
| **Pricing, Packaging & Monetization** | **`BSL-1.1`** source-available plus enterprise/HCP tiers (`Undisclosed` exact pricing in repo). |
| **Sales Motion & Adoption Loop** | Cross-sell from existing Vault/Terraform enterprises into identity-based access workflows. |
| **Ecosystem, Partnerships & Moats** | Deep HashiCorp/IBM suite integration, `plugins/`, and `buf.openapiv2.gen.yaml` API maturity. |
| **Retention, Expansion & Risks** | Suite integration retains accounts; **`BSL-1.1`** and slower releases push OSS teams to `Nebula` or `Tailscale`. |

### Sharbh Counter-GTM Playbook

* **True `Apache-2.0` core:** Zero **`BSL-1.1`** restrictions anywhere in `srx` (`ADR-0008`).
* **Broker-free P2P transport:** Connect devboxes directly with pure-Rust **`iroh`** (`srx-mesh`) instead of Go controller/worker clusters.
* **Built-in policy + vault:** Pair `srx-policy` (`cedar-policy`) and `srx-vault` natively inside the workspace daemon.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes HashiCorp Boundary Effective Today

* Provides disciplined Go engineering (`4,059` stars, `v0.21.3`) with `api/`, `sdk/`, `plugins/`, `buf.openapiv2.gen.yaml`, and `enos/` testing.

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero code, Go module, proto, plugin, or runtime linkage enters Sharbh due to **`BSL-1.1`**.
* **Permissive native stack:** Implements identity-scoped access cleanly under **`Apache-2.0`** via `srx-policy` (`cedar-policy`), `srx-vault`, and `srx-mesh` (`iroh`) (`ADR-0008`).
* **Permissive overlay interop:** Supports **`MIT`** `slackhq/nebula` and `Tailscale` (`BSD-3-Clause` client) optionally.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* **`BSL-1.1`** source-available licensing hidden behind `NOASSERTION`.
* Dedicated Go controller, worker, and SQL database required for host access.
* Tight vendor-suite lock-in for credential brokering workflows.

---

## Primary Sources

* [hashicorp/boundary Repository (BSL-1.1)](https://github.com/hashicorp/boundary)
* [Boundary Official Site](https://boundaryproject.io)
* [Boundary `v0.21.3` Release Notes](https://github.com/hashicorp/boundary/releases/tag/v0.21.3)
* [Boundary `LICENSE` (BSL-1.1)](https://github.com/hashicorp/boundary/blob/main/LICENSE)

---

## Cross-References

* [Nebula Dossier](../nebula/README.md)
* [Tailscale Dossier](../tailscale/README.md)
* [Teleport Dossier](../teleport/README.md)
* [Ory Oathkeeper Dossier](../oathkeeper/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
