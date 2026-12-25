# NetBird

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [netbirdio/netbird](https://github.com/netbirdio/netbird) *(`netbird.io`)*
* **Access & License:** Mixed / split copyleft, **`BSD-3-Clause` with `AGPL-3.0` control plane** (`LICENSE`, `LICENSES`, `CONTRIBUTOR_LICENSE_AGREEMENT.md`)
* **Language / Stack:** **Go** identity-based WireGuard Zero Trust overlay (`client/`, `management/`, `signal/`, `relay/`, `combined/`, `agent-network/`, `dns/`, `encryption/`, `flow/`, `idp/`, `proxy/`, `route/`, `stun/`, `trustedproxy/`, `upload-server/`, `shared/`, `sharedsock/`, `e2e/`, `integration_tests/`, `LICENSE`, `LICENSES`, `CONTRIBUTOR_LICENSE_AGREEMENT.md`, `SECURITY.md`, `AGENTS.md`, `CLAUDE.md`, `funding.json`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **NetBird** (`netbirdio/netbird`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `netbirdio/netbird` | SPDX `BSD-3-Clause` + `AGPL-3.0` (`NOASSERTION`) | release `v0.86.0` | stars `32,089` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Go `netbird` client and server binaries built from `client/`, `management/`, `signal/`, `relay/`, and `combined/`. |
| **TUI** | None | No built-in full-screen terminal UI inside the Go repo. |
| **Desktop GUI** | Full | Ships cross-platform UI build configs (`.goreleaser_ui.yaml`, `.goreleaser_ui_darwin.yaml`, `.goreleaser_ui_gtk3.yaml`, `.goreleaser_ui_linux_arm64.yaml`). |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, and `.coderabbit.yaml`. |
| **Web** | Partial | Web dashboard is separate from the core Go repository; `proxy/` handles reverse-proxy access. |
| **Mobile** | Partial | Separate mobile client repos connect to the NetBird overlay (outside this Go repo). |
| **Tablet** | None | No dedicated tablet layout inside this repository. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `wiretrustee/wiretrustee` redirects on GitHub to `netbirdio/netbird`.
* **Verified repository scale:** `32,089` stars, `1,971` forks, and `449` open issues on `netbirdio/netbird` (`main` branch).
* **Critical split-license finding:** Root `LICENSE` applies `BSD-3-Clause` **except** `management/`, `signal/`, `relay/`, and `combined/`, which are **`AGPL-3.0`**, plus `CONTRIBUTOR_LICENSE_AGREEMENT.md` — triggering **`Disqualified`** under `AGENTS.md` Section 1.
* **Release cadence:** Latest `v0.86.0` (`2026-12-24`), preceded by `v0.86.0-rc.3` (`2026-12-24`) and `v0.86.0-rc.2` (`2026-12-23`).

---

## Core Concepts and Technical Mechanisms

* **Split-license gate (`LICENSE`, `LICENSES`, `CONTRIBUTOR_LICENSE_AGREEMENT.md`):** **`AGPL-3.0`** governs `management/`, `signal/`, `relay/`, and `combined/`, barring code and server-component reuse inside Sharbh's `Apache-2.0` core.
* **Client runtime (`client/`, `shared/`, `sharedsock/`):** Manages WireGuard peer setup, socket handling, and overlay networking on endpoints.
* **Management plane (`management/` — `AGPL-3.0`):** Coordinates peers, policies, keys, and identity synchronization.
* **Signal and STUN services (`signal/` — `AGPL-3.0`, `stun/`):** Brokers peer-to-peer connection negotiation across NATs.
* **Relay and combined server (`relay/`, `combined/` — `AGPL-3.0`):** Provides relay fallback and single-binary combined server packaging.
* **AI agent networking (`agent-network/`):** Dedicated directory targeting identity-based connectivity for AI agents across networks.
* **Identity provider sync (`idp/`):** Integrates external identity providers for user, machine, and group sync.
* **DNS and routing (`dns/`, `route/`):** Manages private overlay DNS resolution and subnet routing rules.
* **Encryption and flow logging (`encryption/`, `flow/`):** Handles transport encryption helpers and network flow telemetry.
* **Proxy and trusted proxy (`proxy/`, `trustedproxy/`, `upload-server/`):** Exposes reverse-proxy access and upload-server utilities.
* **Testing infrastructure (`e2e/`, `integration_tests/`):** Validates end-to-end overlay connectivity and policy propagation.
* **Why Sharbh marks it Disqualified:** In-repo **`AGPL-3.0`** control-plane directories (`management/`, `signal/`, `relay/`, `combined/`) plus CLA violate `AGENTS.md` Section 1; Sharbh builds clean-room **`Apache-2.0`** P2P transport on **`iroh`** (`srx-mesh`, `Foundation`) and local policy on **`cedar-policy`** (`srx-policy`) (`ADR-0008`).

```mermaid
flowchart LR
    Repo["NetBird v0.86.0 (Split BSD + AGPL-3.0)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (AGPL-3.0 Control Plane + CLA)"]
    Sharbh["Sharbh / srx-mesh (iroh Apache-2.0 / MIT)"] --> Policy["srx-policy (cedar-policy)"]
    Sharbh --> Alt["Tailscale Interop (Optional External)"]
```

---

## Release Notes and Feature Evolution

* **`v0.86.0` (`2026-12-24`, pushed `2026-12-24`, `32,089` stars, split `BSD-3-Clause` / `AGPL-3.0`):** Latest stable release with active daily commits.
* **`v0.86.0-rc.3` (`2026-12-24`) and `v0.86.0-rc.2` (`2026-12-23`):** Release candidates shipped immediately before `v0.86.0` (note rapid `0.86.x` iteration).
* **Legacy repo alias:** Historical `wiretrustee/wiretrustee` URLs redirect on GitHub to `netbirdio/netbird`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `infrastructure_files/`, `release_files/`, `.goreleaser.yaml`, `.goreleaser_ui.yaml`, `.golangci.yaml`, `magefiles/`, and `funding.json`.
* **Sharbh integration rule:** Zero code copying, control-plane embedding, or runtime dependency inside Sharbh's `Apache-2.0` workspace.
* **Keybindings:** None in the core server/client binaries; desktop UI wrappers are built separately via `.goreleaser_ui*.yaml`.

---

## Developer Workflow Analysis

1. **Enforce split-license audit:** Check root `LICENSE` text rather than trusting SPDX headers alone (`NOASSERTION` hides in-repo **`AGPL-3.0`** dirs).
2. **Study public concepts only:** Read public docs about `agent-network/` identity-based AI-agent networking without copying Go code or schemas.
3. **Use pure-Rust `iroh` natively:** Run P2P sync and relays directly inside `srx-mesh` (`Foundation`, `ADR-0008`).
4. **Interop optionally with Tailscale:** Connect to user-managed external tailnets when enterprise teams mandate a VPN overlay.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `32,089` stars, `1,971` forks, and `449` open issues on `netbirdio/netbird` (`NOASSERTION` / split `AGPL-3.0`).
* **Overlay throughput, relay latency, and idle RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Agent-network scaling (`agent-network/`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Split-license trap:** Automated scanners that read only the `BSD-3-Clause` paragraph miss the **`AGPL-3.0`** exclusion for `management/`, `signal/`, `relay/`, and `combined/`.
* **CLA governance:** `CONTRIBUTOR_LICENSE_AGREEMENT.md` grants broad relicensing rights upstream — incompatible with Sharbh's DCO-only posture.
* **User pain points:** Self-hosting requires managing management, signal, relay, STUN, and IdP sync components carefully alongside frequent pre-1.0 releases (`v0.86.0`).

---

## Architectural Trade-offs and Limitations

* **Self-hostable Zero Trust vs. split `AGPL-3.0` control plane:** Publishing the control plane source aids transparency for end-users, yet **`AGPL-3.0`** + CLA blocks reuse in permissive `Apache-2.0` ADEs.
* **Clean-room separation:** Sharbh keeps zero code or protocol-implementation lineage from `netbirdio/netbird`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Strong `32,089`-star Zero Trust WireGuard platform (`v0.86.0`). | In-repo **`AGPL-3.0`** control plane (`management/`, `signal/`, `relay/`, `combined/`) + CLA. |
| Dedicated `agent-network/`, `flow/`, `idp/`, and desktop UI build configs. | Split license creates `NOASSERTION` compliance ambiguity for embedders. |

| Opportunities | Threats |
| :--- | :--- |
| Validates demand for identity-based AI-agent networking (`agent-network/`). | `Tailscale` (`BSD-3-Clause` client) and `Headscale` compete for WireGuard teams. |
| Strong self-hosting community rejects closed SaaS control planes. | Pre-1.0 release churn (`v0.86.0-rc.*`) and `AGPL-3.0` deter commercial embedding. |

* **Strategic takeaway:** Keep `NetBird` **`Disqualified`** due to its in-repo **`AGPL-3.0`** control plane and CLA; deliver identity-based agent networking cleanly inside pure-Rust `srx-mesh` (`iroh`) + `srx-policy` (`cedar-policy`).

---

## Competitive Positioning and TCO

| Dimension | NetBird (`v0.86.0`) | Tailscale (`v1.106.7`) | Teleport (`v18.11.10`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Split `BSD-3-Clause` / **`AGPL-3.0`** | `BSD-3-Clause` client (SaaS control) | **`AGPL-3.0`** + `CLA.md` | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | `Interop` | **`Disqualified`** | Core platform |
| Transport | WireGuard + STUN/relay | WireGuard + DERP | Short-lived certs / SSH | Pure Rust `iroh` (QUIC) |
| Pricing / cost | `$0` AGPL self-host / SaaS | Free tier / paid SaaS | `$0` AGPL / paid enterprise | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` AGPL self-host license; commercial hosted pricing is `Undisclosed` from the repo alone, and teams fund control-plane infrastructure plus compliance review.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Network engineer:** Wants a self-hostable WireGuard Zero Trust mesh with built-in relay, DNS, and IdP sync.
* **AI platform developer:** Wants identity-scoped networking for distributed AI agents (`agent-network/`).
* **Compliance operator:** Wants explicit license clarity — split **`AGPL-3.0`** control plane plus CLA triggers immediate disqualification in `Apache-2.0` builds.
* **Switching costs and lock-in:** Moderate for self-hosted `management/` databases, `idp/` sync rules, and `proxy/` configs.

---

## STRIDE Threat Model

| Category | Risk in NetBird (`v0.86.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stale `wiretrustee/wiretrustee` repo redirect | Normalize alias to `netbirdio/netbird` in `sources.md` |
| **Tampering** | **`AGPL-3.0`** control-plane code copied into Sharbh | Enforce clean-room gate in `srx-verify` |
| **Repudiation** | Split-license misclassified as pure `BSD-3-Clause` | Inspect root `LICENSE` headers explicitly |
| **Information Disclosure** | Relay or flow logs expose agent topology | Encrypt and isolate P2P relays via `iroh` |
| **Denial of Service** | Relay or signaling outage halts peer discovery | Use redundant `iroh` relays inside `srx-mesh` |
| **Elevation of Privilege** | Overbroad `agent-network/` or IdP group grants | Enforce fail-closed `cedar-policy` per agent |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Split `AGPL-3.0` missed in review | Critical | Medium | Workspace license breach | Root `LICENSE` header audit | Revert dependency and keep clean-room |
| Pre-1.0 upgrade regression | High | Medium | Mesh connectivity outage | `e2e/` / release note check | Pin verified tag or roll back |
| Signaling/relay outage | High | Low | Peers fail NAT traversal | Relay health alert | Fail over relay or run local-first |
| IdP sync drift | Medium | Medium | Stale agent/user peer access | Sync reconciliation alert | Re-sync groups and revoke stale peers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-conscious teams and enterprises wanting identity-based WireGuard networking for people, machines, and AI agents. |
| **Positioning & Messaging** | Markets "NetBird securely connects people, machines and AI agents across any network with one identity-based Zero Trust platform." |
| **Distribution & Acquisition Channels** | Distributed via `netbirdio/netbird` (`32,089` stars), `netbird.io`, GoReleaser, and desktop UI releases. |
| **Pricing, Packaging & Monetization** | Split `BSD-3-Clause`/`AGPL-3.0` OSS (`$0`); hosted cloud and enterprise pricing is `Undisclosed` in the repo. |
| **Sales Motion & Adoption Loop** | Self-hosted OSS traction (`32,089` stars) funnels enterprises toward managed cloud plans and support. |
| **Ecosystem, Partnerships & Moats** | Integrated client + control plane + `agent-network/` story with strong open-source WireGuard positioning. |
| **Retention, Expansion & Risks** | Fleet deployment retains teams; split `AGPL-3.0` + CLA and `Tailscale` brand power create headwinds. |

### Sharbh Counter-GTM Playbook

* **100% permissive mesh:** Build agent and workspace P2P networking on **`iroh`** (`Apache-2.0`/`MIT`) inside `srx-mesh` (`ADR-0008`).
* **Zero split-license surprises:** Maintain clean **`Apache-2.0`** DCO-only governance with zero CLA.
* **Built-in agent policy:** Bind agent network access directly to local `cedar-policy` rules inside `srx-policy`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NetBird Effective Today

* Combines a popular `32,089`-star WireGuard Zero Trust overlay (`v0.86.0`) with STUN/relay, IdP sync, flow logs, and explicit AI-agent networking (`agent-network/`).

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero code, schema, or control-plane linkage enters Sharbh due to in-repo **`AGPL-3.0`** directories (`management/`, `signal/`, `relay/`, `combined/`) and `CONTRIBUTOR_LICENSE_AGREEMENT.md`.
* **Native Rust agent mesh:** Implements peer-to-peer workspace and agent connectivity cleanly on **`iroh`** (`srx-mesh`, `ADR-0008`).
* **DCO-only `Apache-2.0`:** Eliminates split-license traps and CLA relicensing risk completely.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Split-license traps that hide **`AGPL-3.0`** server directories behind a `BSD-3-Clause` header (`NOASSERTION`).
* Contributor License Agreement (`CONTRIBUTOR_LICENSE_AGREEMENT.md`) granting asymmetric relicensing control.
* Multi-service Go control-plane footprint (`management/`, `signal/`, `relay/`) for local agent sync.

---

## Primary Sources

* [netbirdio/netbird Repository (Split BSD-3-Clause / AGPL-3.0)](https://github.com/netbirdio/netbird)
* [NetBird Official Site](https://netbird.io)
* [NetBird `v0.86.0` Release Notes](https://github.com/netbirdio/netbird/releases/tag/v0.86.0)
* [NetBird `LICENSE`](https://github.com/netbirdio/netbird/blob/main/LICENSE)
* [NetBird `SECURITY.md`](https://github.com/netbirdio/netbird/blob/main/SECURITY.md)

---

## Cross-References

* [Tailscale Dossier](../tailscale/README.md)
* [Headscale Dossier](../headscale/README.md)
* [Teleport Dossier](../teleport/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
