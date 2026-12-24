# Headscale

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [juanfont/headscale](https://github.com/juanfont/headscale) *(`headscale.net`)*
* **Access & License:** Open-source, **BSD-3-Clause** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) self-hosted Tailscale/WireGuard coordination control server (`.agents/`, `.github/`, `.tack/`, `client/`, `cmd/`, `cmdline/`, `docs/`, `gen/`, `hscontrol/`, `integration/`, `nix/`, `packaging/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Headscale** (`juanfont/headscale`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `juanfont/headscale` | SPDX `BSD-3-Clause` | release `v0.29.9` | stars `47,304` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `headscale` server and administration CLI (`cmd/`, `cmdline/`) managing users, nodes, routes, pre-auth keys, and ACL policies. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless coordination server; clients connect with standard Tailscale apps. |
| **IDE** | Partial | Repository includes `.agents/` contributor metadata; no official IDE extension. |
| **Web** | None | No official OSS web console bundled; REST/gRPC APIs serve external community UIs. |
| **Mobile** | None | Uses external Tailscale mobile clients pointed at the self-hosted login server. |
| **Tablet** | None | Uses external Tailscale tablet clients. |
| **TV** | None | No TV admin interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Minimum client floor (`v0.29.9`):** Enforces Tailscale client `v1.80.0` as the minimum supported peer version.
* **Post-quantum OIDC tokens (`v0.29.9`, `#3914`):** Accepts OIDC ID tokens signed with `ML-DSA-44`, `ML-DSA-65`, or `ML-DSA-87` when advertised by the provider.
* **Pre-release track:** Upstream published `v0.30.0-beta.1` (`2026-12-22`) alongside stable `v0.29.9` (`2026-12-22`) and `v0.30.0-alpha.1` (`2026-12-17`).
* **Zero GitHub GHSAs:** GitHub Security Advisories returns `[]` (`0` published GHSAs).

---

## Core Concepts and Technical Mechanisms

* **Tailscale control server (`hscontrol/`):** Coordinates node keys, network maps, subnet routes, exit nodes, and ACL policies for WireGuard mesh clients.
* **Embedded DERP relay option:** Supports self-hosted DERP relay endpoints when peers cannot traverse NAT directly.
* **Post-quantum OIDC support (`v0.29.9`, `#3914`):** Accepts `ML-DSA-44`, `ML-DSA-65`, and `ML-DSA-87` signed OIDC ID tokens via updated `go.mod` deps.
* **Go `1.27.5` security rebuild (`v0.29.9`, `#3914`):** Rebuilds with Go `1.27.5` to patch vulnerabilities inside `net/http`, `encoding/json`, and `mime`.
* **HTTP and OpenAPI stack (`go.mod`):** Uses `danielgtaylor/huma/v2` (`v2.41.0`), `go-chi/chi/v5` (`v5.5.0`), `go-chi/httprate` (`v0.16.1`), and `coder/websocket` (`v1.8.17`).
* **TLS and OIDC stack (`go.mod`):** Uses `caddyserver/certmagic` (`v0.25.6`) for automatic TLS and `coreos/go-oidc/v3` (`v3.22.0`) for identity federation.
* **Storage backend (`go.mod`):** Ships pure-Go SQLite support via `glebarez/sqlite` (`v1.11.0`) with `go-gormigrate/gormigrate/v2` (`v2.1.7`).
* **Client library and packaging (`client/`, `nix/`, `packaging/`):** Includes Nix expressions, distro packages, and integration test suites (`integration/`).
* **Metrics and observability (`go.mod`):** Exposes HTTP/Prometheus telemetry via `go-chi/metrics` (`v0.1.1`) and `arl/statsviz` (`v0.8.2`).
* **Agentic repo layout:** Tracks `.agents/` and `.tack/` alongside standard Go build folders.
* **Why Sharbh uses it as Interop:** Sharbh keeps mesh coordination daemons outside `srxd` and audits ACL JSON/HuJSON policies and OIDC settings read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Client["Mesh Client (v1.80.0+)"] --> HS["Headscale v0.29.9 (BSD-3-Clause)"]
    OIDC["OIDC Provider (ML-DSA / RS256)"] --> HS
    HS --> ACL["hscontrol ACL Policy + DERP"]
    ACL --> Srx["Sharbh srx-verify ACL Audit"]
```

---

## Release Notes and Feature Evolution

* **`v0.29.9` (`2026-12-22`, pushed `2026-12-24`, `47,302` stars, `BSD-3-Clause`):** Built with Go `1.27.5` (`#3914`) fixing stdlib flaws in `net/http`, `encoding/json`, and `mime`. Added OIDC ID token verification for `ML-DSA-44`, `ML-DSA-65`, and `ML-DSA-87`. Enforced minimum Tailscale client `v1.80.0`.
* **Prerelease line:** `v0.30.0-beta.1` (`2026-12-22`) followed `v0.30.0-alpha.1` (`2026-12-17`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/juanfont/headscale`, `go 1.27.5`, `coreos/go-oidc/v3 v3.22.0`, `caddyserver/certmagic v0.25.6`, `huma/v2 v2.41.0`, `glebarez/sqlite v1.11.0`, `LICENSE` (`BSD-3-Clause`).
* **Repository layout:** `.agents/`, `.github/`, `.tack/`, `client/`, `cmd/`, `cmdline/`, `docs/`, `gen/`, `hscontrol/`, `integration/`, `nix/`, `packaging/`, `tools/`.
* **Configuration surface:** YAML server config, ACL policy files, pre-auth key expiry, DERP maps, and OIDC issuer settings.
* **Keybindings:** None (CLI daemon and API).

---

## Developer Workflow Analysis

1. **Enforce client floor `v1.80.0+`:** Update mesh peers before upgrading Headscale to `v0.29.9` or `v0.30.0-beta.1`.
2. **Track Go stdlib rebuilds:** Pin `v0.29.9+` for Go `1.27.5` fixes across `net/http`, `encoding/json`, and `mime` (`#3914`).
3. **Adopt post-quantum OIDC where supported:** Validate `ML-DSA-44`/`65`/`87` compatibility with external IdPs (`#3914`).
4. **Audit ACL files strictly in Git:** Keep Headscale external while `srx-verify` checks least-privilege mesh rules (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `47,302` stars on `juanfont/headscale` (`BSD-3-Clause`), release `v0.29.9`.
* **Node map fan-out latency and idle RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs as of `2026-12-24`).
* **Go stdlib patch cadence:** `v0.29.9` explicitly rebuilds on Go `1.27.5` to close `net/http`, `encoding/json`, and `mime` issues (`#3914`).
* **User pain points:** Single-control-plane HA constraints when running SQLite, lack of official bundled web UI, and strict client-version floors (`v1.80.0+`).

---

## Architectural Trade-offs and Limitations

* **Simple self-hosted control plane vs. enterprise SaaS features:** Runs as one lean `BSD-3-Clause` Go binary with SQLite, yet omits an official admin web GUI and full multi-region control-plane clustering.
* **External mesh service:** Sharbh avoids embedding WireGuard control planes inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `BSD-3-Clause` control server (`47,302` stars, `v0.29.9`) compatible with stock mesh clients. | No bundled official web UI; depends on external community dashboards or CLI commands. |
| Early post-quantum OIDC support (`ML-DSA-44`/`65`/`87`) and fast Go `1.27.5` security rebuilds. | Single-node SQLite default complicates multi-region HA control planes. |

| Opportunities | Threats |
| :--- | :--- |
| Strong self-hosted private-network complement to [cloudflared](../cloudflared/README.md) outbound tunnels. | Upstream client protocol shifts force frequent minimum-version bumps (`v1.80.0+`). |
| Pure-Go deployment fits lean [k3s](../k3s/README.md) or single-VM ops stacks. | Misconfigured ACLs expose lateral mesh access across developer machines. |

* **Strategic takeaway:** Model Headscale strictly as external `BSD-3-Clause` `Interop`, auditing ACL policies and OIDC settings read-only inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Headscale (`v0.29.9`) | cloudflared (`2026.12.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- |
| Primary license | `BSD-3-Clause` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Network model | Self-hosted mesh coordination | Outbound SaaS edge tunnel | Local-first + optional relay |
| Pricing / cost | `$0` OSS | `$0` binary (SaaS tiers vary) | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Fully self-hosted | Requires cloud edge | Fail-closed local-first default |
| Extensibility | ACLs + REST/gRPC API | Ingress YAML + Access | Rust traits + `WASI` |

* **Operational TCO:** `$0` OSS license cost; TLS cert ops, backups, and peer upgrade coordination drive modest ops cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants sovereign, self-hosted private mesh networking without vendor SaaS lock-in.
* **Security operator:** Wants Go `1.27.5` HTTP/JSON patches (`#3914`), strict ACLs, and `ML-DSA` OIDC readiness.
* **Homelab and SMB team:** Wants low-maintenance single-binary coordination backed by SQLite and Nix/distro packages.
* **Switching costs and lock-in:** Low for standard WireGuard peer configs and OIDC issuers, moderate for ACL policy definitions and pre-auth automation; missing official web UI or HA needs create friction for large teams.

---

## STRIDE Threat Model

| Category | Risk in Headscale (`v0.29.9`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Stolen pre-auth keys or forged OIDC tokens | Short key TTLs + `ML-DSA` OIDC (`#3914`) |
| **Tampering** | Over-permissive ACL rule changes | Audit ACL files in Git PRs + `srx-verify` |
| **Repudiation** | Unlogged node approvals via CLI | Route admin calls through audited CI |
| **Information Disclosure** | Exposed SQLite DB or admin API socket | Bind admin socket locally; encrypt backups |
| **Denial of Service** | Unthrottled API/DERP traffic | Enforce `httprate` limits and TLS proxy |
| **Elevation of Privilege** | Broad tag/route auto-approval rules | Apply least-privilege tags in `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Outdated client below `v1.80.0` | Medium | Medium | Peer loses mesh registration | Control-plane logs | Upgrade client binary to `v1.80.0+` |
| SQLite corruption on host crash | High | Low | Control-plane outage | `certmagic`/DB health alert | Restore backed-up SQLite snapshot |
| Permissive wildcard ACL edit | High | Low | Unintended lateral access | ACL policy audit | Revert ACL file; rotate node keys |
| Go stdlib flaw in older binary | Medium | Low | HTTP/JSON parser exposure | Version check ([Alertmanager](../alertmanager/README.md)) | Upgrade to `v0.29.9+` (`#3914`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-focused engineering teams, SMBs, and homelabbers seeking self-hosted mesh networking. |
| **Positioning & Messaging** | Markets "open source, self-hosted implementation of the Tailscale control server" (`headscale.net`, `v0.29.9`). |
| **Distribution & Acquisition Channels** | Distributed via `juanfont/headscale` (`47,302` stars), GitHub releases, Nix, and distro packages. |
| **Pricing, Packaging & Monetization** | Free `BSD-3-Clause` OSS (`$0`); no commercial ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Grassroots community adoption driven by data-sovereignty needs and stock client compatibility. |
| **Ecosystem, Partnerships & Moats** | Large `47,302`-star community, OpenAPI/gRPC APIs, and Nix/packaging ecosystem. |
| **Retention, Expansion & Risks** | Simplicity retains small/mid fleets; protocol drift and lack of official HA UI pose risk. |

### Sharbh Counter-GTM Playbook

* **Sovereign network complement:** Pair optional external Headscale meshes cleanly with local-first Sharbh workspaces.
* **Post-quantum alignment:** Track Headscale's `ML-DSA` OIDC rollout (`#3914`) as an external identity reference (`ADR-0008`).
* **Zero daemon bloat:** Keep Go coordination servers and SQLite state strictly outside `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Headscale Effective Today

* Delivers a sovereign `BSD-3-Clause` mesh control plane (`47,302` stars, `v0.29.9`) with early `ML-DSA` OIDC verification (`#3914`).

### 2. How Sharbh Outperforms or Uses It

* **External network audit:** `srx-verify` checks ACL policies, pre-auth TTLs, and version floors read-only (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero Go runtime coupling:** Sharbh keeps mesh coordination servers outside the Rust ADE process budget.
* **Post-quantum hygiene:** Shares lessons from `#3914` (`ML-DSA-44`/`65`/`87`) when validating external OIDC issuers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Single-node SQLite control-plane default with no native built-in HA replication.
* Hard external client-version coupling (`v1.80.0+`) that breaks lagging peers on upgrade.
* Relying purely on CLI administration without signed, declarative audit logs.

---

## Primary Sources

* [juanfont/headscale Repository (BSD-3-Clause)](https://github.com/juanfont/headscale)
* [Headscale Official Documentation](https://headscale.net/)
* [Headscale `v0.29.9` Release Notes](https://github.com/juanfont/headscale/releases/tag/v0.29.9)
* [Headscale `go.mod` Dependencies](https://github.com/juanfont/headscale/blob/main/go.mod)

---

## Cross-References

* [cloudflared Dossier](../cloudflared/README.md)
* [k3s Dossier](../k3s/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Valkey Dossier](../valkey/README.md)
* [Alertmanager Dossier](../alertmanager/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
