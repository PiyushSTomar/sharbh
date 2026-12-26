# Nebula

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [slackhq/nebula](https://github.com/slackhq/nebula)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`, Slack Technologies, Inc.)
* **Language / Stack:** **Go** Noise-protocol overlay networking tool (`cmd/`, `cert/`, `config/`, `firewall/`, `handshake/`, `header/`, `localapi/`, `logging/`, `nicfinder/`, `noiseutil/`, `overlay/`, `pkclient/`, `ratelimit/`, `routing/`, `service/`, `sshd/`, `udp/`, `util/`, `wfp/`, `wintun/`, `e2e/`, `nebula.proto`, `lighthouse.go`, `relay_manager.go`, `punchy.go`, `firewall.go`, `pki.go`, `handshake_manager_kem.go`, `handshake_manager_ix.go`, `hostmap.go`, `dns_server.go`, `LOGGING.md`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Nebula** (`slackhq/nebula`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `slackhq/nebula` | SPDX `MIT` | release `v1.12.0` | stars `18,677` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nebula` and `nebula-cert` Go binaries built from `cmd/` for overlay nodes and PKI certificate issuance. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless daemon using OS TUN interfaces (`overlay/`, `wintun/`, `wfp/`). |
| **IDE** | Partial | Ships `nebula.proto`, `examples/`, `docs/`, and `localapi/`. |
| **Web** | None | No bundled web admin console in the core repository. |
| **Mobile** | None | Mobile clients live outside the core Go repo. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `18,677` stars, `1,223` forks, and `61` open issues on `slackhq/nebula` (`master` branch).
* **Pure permissive license:** Root `LICENSE` is standard **`MIT`** (Slack Technologies, Inc.) with no CLA or enterprise split.
* **Post-quantum hybrid tests:** Root ships `handshake_manager_kem.go`, `handshake_manager_hybrid_fuzz_test.go`, `pki_hybrid_test.go`, and `handshake_manager_kem_bench_test.go`.
* **Release cadence:** Latest `v1.12.0` (`2026-10-29`), preceded by `v1.11.2` (`2026-09-22`) and `v1.11.1` (`2026-08-21`).

---

## Core Concepts and Technical Mechanisms

* **Certificate-bound Noise overlay (`cert/`, `pki.go`, `noiseutil/`, `handshake/`):** Ties every peer identity, IP, and group strictly to a signed certificate.
* **Hybrid post-quantum KEM handshake (`handshake_manager_kem.go`, `handshake_manager_kem_initiator.go`, `handshake_manager_kem_responder.go`, `handshake_manager_hybrid_fuzz_test.go`):** Adds KEM-hardened handshake flows with fuzz coverage.
* **Lighthouse discovery (`lighthouse.go`, `hostmap.go`):** Tracks dynamic peer endpoints so nodes discover one another across NATs without a SaaS control plane.
* **NAT hole punching (`punchy.go`, `udp/`):** Maintains direct UDP tunnels through stateful firewalls and NAT devices.
* **Relay fallback (`relay_manager.go`, `outside_relay_test.go`):** Forwards encrypted traffic through designated relay nodes when direct UDP fails.
* **Built-in stateful firewall (`firewall.go`, `firewall/`):** Enforces group- and port-level packet rules directly on each overlay host.
* **Local API and DNS (`localapi/`, `dns_server.go`, `hostdns.go`):** Exposes local control APIs and embedded DNS resolution for overlay hosts.
* **Admin SSH daemon (`sshd/`, `ssh.go`):** Offers embedded diagnostic SSH control with live reload tests (`sshd_reload_test.go`).
* **Platform network adapters (`overlay/`, `inside.go`, `inside_bsd.go`, `wfp/`, `wintun/`):** Supports Linux, BSD, and Windows Filtering Platform / Wintun drivers.
* **Rate limiting and telemetry (`ratelimit/`, `stats.go`, `graphite.go`, `message_metrics.go`, `LOGGING.md`):** Bounds handshake load and exports structured diagnostics.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust **`iroh`** (`Apache-2.0`/`MIT`, QUIC + relays) natively inside `srx-mesh` (`Foundation`). It interops cleanly with self-hosted **`MIT`** `Nebula` overlays as an optional external encrypted network substrate (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-mesh (iroh Native Rust)"] --> Choice["Optional Nebula Interop"]
    Choice --> LH["lighthouse.go (Peer Discovery)"]
    LH --> HS["handshake_manager_kem.go + cert/"]
    HS --> Punch["punchy.go Direct UDP"]
    HS --> Relay["relay_manager.go Fallback"]
    Punch --> FW["firewall.go (Group Rules)"]
    Relay --> FW
```

---

## Release Notes and Feature Evolution

* **`v1.12.0` (`2026-10-29`, pushed `2026-12-23`, `18,677` stars, `MIT`):** Latest minor release of the overlay networking tool.
* **`v1.11.2` (`2026-09-22`) and `v1.11.1` (`2026-08-21`):** Steady monthly patch cadence ahead of `v1.12.0`.
* **Low open-issue backlog:** Only `61` open issues across `18,677` stars indicates mature stability.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `config/`, `examples/`, `nebula.proto`, `LOGGING.md`, `SECURITY.md`, `Makefile`, `docker/`, and `go.mod`.
* **Security controls:** Keep CA signing keys strictly offline or inside `srx-vault`, enforce least-privilege group rules inside `firewall.go`, and rotate expiring host certificates.
* **Keybindings:** None; headless CLI and daemon.

---

## Developer Workflow Analysis

1. **Prefer native Sharbh mesh:** Run peer-to-peer workspace sync on pure-Rust **`iroh`** inside `srx-mesh` (`ADR-0008`).
2. **Interop with existing Nebula meshes:** Route remote devbox and CI traffic across self-hosted **`MIT`** Nebula overlays when teams already run lighthouses.
3. **Protect CA keys:** Keep `nebula-cert` root CA keys outside agent sandboxes and store node secrets in `srx-vault`.
4. **Audit firewall rules:** Review `firewall/` group policies and cert expiry dates inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `18,677` stars, `1,223` forks, and `61` open issues on `slackhq/nebula` (`MIT`).
* **Tunnel throughput, KEM handshake latency, and daemon RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Upstream `handshake_manager_kem_bench_test.go`:** `Unmeasured` by Sharbh; run upstream Go benchmarks directly for hardware figures.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **CA key compromise:** Anyone holding the Nebula CA private key can mint valid overlay certificates for any IP and group.
* **Certificate rotation:** Nebula uses static signed certs without a built-in hosted control plane; operators automate rotation and CRL/blocklist distribution.
* **User pain points:** Manual PKI lifecycle operations compared to SaaS `Tailscale`, and OS TUN driver requirements for host-level routing.

---

## Architectural Trade-offs and Limitations

* **Self-hosted `MIT` simplicity vs. manual PKI ops:** Zero SaaS dependency and hybrid post-quantum handshakes give high sovereignty, yet teams manage CA issuance and CRLs themselves.
* **Go TUN overlay vs. embedded Rust QUIC:** Sharbh keeps **`iroh`** native inside `srx-mesh` so zero-config P2P sync requires no root TUN interface or separate Go daemon.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`MIT`** license (`18,677` stars, `61` issues, `v1.12.0`). | Manual CA / certificate rotation and blocklist distribution. |
| Built-in `firewall.go`, `lighthouse.go`, `relay_manager.go`, and hybrid KEM. | Requires OS TUN interface and separate Go daemon process. |

| Opportunities | Threats |
| :--- | :--- |
| Zero SaaS lock-in appeals to air-gapped and sovereign deployments. | `Tailscale` wins turnkey UX; `iroh` removes TUN/daemon overhead. |
| Hybrid KEM fuzzing (`handshake_manager_hybrid_fuzz_test.go`) hardens crypto. | Mismanaged CA keys compromise the entire overlay network. |

* **Strategic takeaway:** Keep Sharbh P2P transport pure Rust via **`iroh`** (`srx-mesh`), and treat **`MIT`** `Nebula` as the preferred fully permissive self-hosted overlay **`Interop`** option.

---

## Competitive Positioning and TCO

| Dimension | Nebula (`v1.12.0`) | Tailscale (`v1.106.7`) | NetBird (`v0.86.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | `BSD-3-Clause` client (SaaS control) | Split `BSD-3-Clause` / **`AGPL-3.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Disqualified`** | Core platform |
| Transport | Noise + UDP + KEM | WireGuard + DERP | WireGuard + STUN/relay | Pure Rust `iroh` (QUIC) |
| Pricing / cost | `$0` MIT OSS | Free tier / paid SaaS | `$0` AGPL / SaaS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` MIT license cost; teams fund lightweight lighthouse/relay VMs and PKI certificate lifecycle automation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Network engineer:** Wants a simple, fully self-hosted **`MIT`** overlay with built-in host firewalls and zero SaaS dependency.
* **Security developer:** Wants certificate-bound peer identities and hybrid post-quantum handshake options (`handshake_manager_kem.go`).
* **Infrastructure operator:** Wants predictable low-issue Go binaries (`61` open issues) that run on Linux, BSD, and Windows.
* **Switching costs and lock-in:** Low to moderate — self-contained YAML configs and standard certificate PKI avoid proprietary SaaS traps.

---

## STRIDE Threat Model

| Category | Risk in Nebula (`v1.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen host cert joins overlay | Rotate short-lived certs; isolate CA in `srx-vault` |
| **Tampering** | Compromised lighthouse redirects traffic | Noise certs cryptographically authenticate peers |
| **Repudiation** | Missing audit log of cert issuance | Track CA signing outside agent workspaces |
| **Information Disclosure** | Unscoped `firewall.go` allows lateral scans | Enforce strict group allowlists and `srx-policy` |
| **Denial of Service** | Handshake flood targets lighthouse | Tune `ratelimit/` and maintain redundant relays |
| **Elevation of Privilege** | Broad overlay group grants prod access | Keep Sharbh agent capabilities fail-closed in Cedar |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Root CA key leaked | Critical | Low | Full overlay trust compromise | Security audit | Rotate root CA and reissue all node certs |
| Host cert expires unexpectedly | High | Medium | Node drops from overlay | Cert expiry monitoring | Issue fresh cert via `nebula-cert` |
| Lighthouse unreachable | High | Low | New peer discovery stalls | `stats.go` / health check | Fail over to secondary lighthouse |
| Overbroad firewall rule | High | Medium | Lateral network exposure | Config review in `srx-verify` | Tighten `firewall/` group rules |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-conscious engineering orgs and self-hosters wanting zero-SaaS encrypted overlay meshes. |
| **Positioning & Messaging** | Markets "A scalable overlay networking tool with a focus on performance, simplicity and security." |
| **Distribution & Acquisition Channels** | Distributed via `slackhq/nebula` (`18,677` stars), GitHub releases, and OS package repos. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Strong Slack engineering pedigree and minimal operational dependencies drive organic adoption. |
| **Ecosystem, Partnerships & Moats** | Pure **`MIT`** license, hybrid KEM crypto, `firewall.go`, and remarkably low `61` open issues. |
| **Retention, Expansion & Risks** | Simplicity retains teams; turnkey SaaS UX (`Tailscale`) competes for teams avoiding PKI ops. |

### Sharbh Counter-GTM Playbook

* **Zero-TUN pure-Rust mesh:** Deliver built-in P2P sync via **`iroh`** (`srx-mesh`, `ADR-0008`) without root TUN setup.
* **Preferred permissive overlay:** Choose **`MIT`** `Nebula` over **`AGPL-3.0`** split `NetBird` when external overlay networking is needed.
* **Automated secret hygiene:** Isolate CA and node keys inside `srx-vault` and verify firewall policies via `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Nebula Effective Today

* Offers a battle-tested **`MIT`** overlay mesh (`18,677` stars, `v1.12.0`, `61` issues) with Noise certs, `lighthouse.go`, `relay_manager.go`, `firewall.go`, and hybrid KEM handshakes.

### 2. How Sharbh Outperforms or Uses It

* **Native `iroh` mesh (`Foundation`):** Runs pure-Rust QUIC + relay transport natively inside `srx-mesh` with zero root TUN requirement (`ADR-0008`).
* **Preferred `MIT` overlay `Interop`:** Pairs cleanly with self-hosted Nebula meshes without copyleft or SaaS control-plane baggage.
* **Vaulted PKI discipline:** Stores external CA/node credentials inside `srx-vault` and checks policy boundaries via `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Manual root-CA and static certificate rotation overhead.
* Requiring OS-level TUN drivers and a separate Go daemon for local workspace P2P sync.
* Host-wide overlay access decoupled from fine-grained per-agent `cedar-policy` checks.

---

## Primary Sources

* [slackhq/nebula Repository (MIT)](https://github.com/slackhq/nebula)
* [Nebula `v1.12.0` Release Notes](https://github.com/slackhq/nebula/releases/tag/v1.12.0)
* [Nebula `SECURITY.md`](https://github.com/slackhq/nebula/blob/master/SECURITY.md)
* [Nebula `LOGGING.md`](https://github.com/slackhq/nebula/blob/master/LOGGING.md)

---

## Cross-References

* [Tailscale Dossier](../tailscale/README.md)
* [NetBird Dossier](../netbird/README.md)
* [HashiCorp Boundary Dossier](../boundary/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
