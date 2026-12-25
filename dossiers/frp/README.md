# frp

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [fatedier/frp](https://github.com/fatedier/frp) *(`github.com/fatedier/frp`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`) fast reverse proxy for exposing local services behind NAT or firewalls (`.circleci/`, `.github/`, `assets/`, `client/`, `cmd/`, `conf/`, `doc/`, `dockerfiles/`, `hack/`, `pkg/`, `server/`, `test/`, `web/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **frp** (`fatedier/frp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fatedier/frp` | SPDX `Apache-2.0` | release `v0.72.1` | stars `111,289` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `frps` server binary and `frpc` client binary (`cmd/`, `server/`, `client/`) configured via TOML/YAML/JSON. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless reverse-proxy daemon pair. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Embedded dashboard UI (`web/`) exposing proxy status, traffic stats, and admin endpoints. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Default branch quirk:** Repository uses `dev` as its default Git branch rather than `main`.
* **Legacy `pprof_enable` bug fix (`v0.72.1`):** Previous releases ignored `pprof_enable` in legacy server configs unless dashboard TLS was enabled.
* **December `2026-12-11` advisory wave:** Five advisories landed with `v0.72.1`, covering `httpUser`/`httpPassword` bypass, yamux pre-login memory exhaustion, XTCP QUIC auth, `allowUsers` bypass, and WebSocket admission stalls.
* **Binary UDP codec:** `v0.72.1` reduces CPU and memory overhead when forwarding UDP packets with the binary codec.

---

## Core Concepts and Technical Mechanisms

* **Client-server tunnel pair (`client/`, `server/`):** Connects private `frpc` agents behind NAT to a public `frps` relay exposing TCP, UDP, HTTP, HTTPS, STCP, and XTCP proxies.
* **QUIC and NAT traversal (`go.mod`):** Uses `quic-go` (`v0.65.0`) and hole punching (`xtcp`) for peer-to-peer NAT traversal.
* **Stream multiplexing (`fatedier/yamux` `v0.4.0`):** Multiplexes tunnel traffic over persistent TCP, KCP, WebSocket, and QUIC connections.
* **OIDC authentication (`coreos/go-oidc/v3` `v3.22.0`):** Validates token- or OIDC-authenticated `frpc` logins alongside TOML configs (`pelletier/go-toml/v2` `v2.4.3`).
* **Proxy protocol and metrics (`go.mod`):** Supports `pires/go-proxyproto` (`v0.15.0`) and `prometheus/client_golang` (`v1.25.0`).
* **Listener leak and race fixes (`v0.72.1`):** Fixes `frps` port-allocation race on reserved ports, releases opened listeners after failed startup, and closes underlying `tcpmux`/HTTP vhost/WebSocket listeners properly.
* **NAT-punched XTCP peer lock (`v0.72.1`):** Restricts `xtcp` QUIC serving strictly to the peer address learned during NAT hole punching.
* **WebSocket and KCP admission fix (`v0.72.1`, `GHSA-m3x8-pv32-xxx2`):** Stops idle WebSocket or KCP peers from serially blocking new client admissions while waiting for first bytes.
* **HTTP basic-auth bypass (`CVE-2026-155322`, `GHSA-gpq3-9rvw-2jh4`):** High-severity `2026-12-11` flaw bypassed `httpUser`/`httpPassword` when a `Host` header named a pooled upstream connection.
* **Pre-login yamux OOM (`CVE-2026-155323`, `GHSA-m5jp-qc7p-f2f6`):** High-severity `2026-12-11` flaw let unauthenticated yamux streams exhaust `frps` memory before login completed.
* **Why Sharbh uses it as Interop:** Sharbh keeps reverse-proxy tunnel daemons outside `srxd` and checks `frps`/`frpc` configs for `v0.72.1+`, OIDC auth, and strict `xtcp` ACLs inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Local["Local Service (Behind NAT)"] --> Frpc["frpc Client"]
    Frpc --> Frps["frps Relay v0.72.1 (Apache-2.0)"]
    Frps --> Ext["External TLS Client"]
    Frps --> Srx["Sharbh srx-verify Config and CVE Audit"]
```

---

## Release Notes and Feature Evolution

* **`v0.72.1` (`2026-12-11`, pushed `2026-12-25`, `111,288` stars, `Apache-2.0`):** Cut UDP binary codec CPU/memory overhead, fixed `frps` reserved-port race, released listeners on init failure and mux shutdown, fixed legacy `pprof_enable` behavior, locked `xtcp` QUIC to NAT-punched peer addresses, fixed idle WebSocket/KCP admission stalls, and shipped five coordinated security fixes.
* **Earlier releases:** `v0.72.0` (`2026-11-04`) and `v0.71.1` (`2026-10-14`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/fatedier/frp`, `go 1.26.0`, `quic-go v0.65.0`, `coreos/go-oidc/v3 v3.22.0`, `fatedier/yamux v0.4.0`, `prometheus/client_golang v1.25.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.circleci/`, `assets/`, `client/`, `cmd/`, `conf/`, `doc/`, `dockerfiles/`, `hack/`, `pkg/`, `server/`, `test/`, `web/`.
* **Configuration surface:** `frps.toml`/`frpc.toml` (auth tokens, OIDC, `allowUsers`, `httpUser`/`httpPassword`, TLS, `pprof_enable`, vhost routing, `xtcp` settings).
* **Keybindings:** None (CLI daemons and web dashboard).

---

## Developer Workflow Analysis

1. **Upgrade immediately to `v0.72.1+`:** Close High-severity `CVE-2026-155322` (HTTP auth bypass) and `CVE-2026-155323` (pre-login yamux OOM).
2. **Audit `xtcp` and HTTP vhost ACLs:** Verify `allowUsers` enforcement (`CVE-2026-155321`) and avoid unauthenticated default routes.
3. **Disable `pprof_enable` in production:** Never expose profiling endpoints on public `frps` dashboards.
4. **Keep tunnels external to Sharbh:** Connect optionally over TLS while `srx-verify` validates config files read-only (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `111,288` stars on `fatedier/frp` (`Apache-2.0`), release `v0.72.1`.
* **Tunnel throughput and `frps` idle RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-155322` / `GHSA-gpq3-9rvw-2jh4` (High, `2026-12-11`):** `frps` `httpUser`/`httpPassword` bypass via `Host` header naming pooled upstream connection.
* **`CVE-2026-155323` / `GHSA-m5jp-qc7p-f2f6` (High, `2026-12-11`):** Unauthenticated yamux streams exhaust `frps` memory before login.
* **`CVE-2026-155321` / `GHSA-983r-g5hf-5j7h` (Medium, `2026-12-11`):** `XTCP allowUsers` access control not enforced on NAT session path.
* **`GHSA-r5mx-g35w-pj6r` (Medium, `2026-12-11`):** Missing session authentication in XTCP QUIC allowing unauthorized backend access.
* **`GHSA-m3x8-pv32-xxx2` (Medium, `2026-12-11`):** Idle WebSocket peer serially blocks later `frps` WebSocket admissions.
* **`CVE-2026-73564` / `GHSA-26gq-p25f-99cp` (Medium, `2026-07-23`):** Unauthenticated remote DoS in SSH tunnel gateway via integer overflow.
* **User pain points:** High public exposure risk of misconfigured `frps` relays, recurring `2026` tunnel auth/DoS advisories, and legacy config format migrations.

---

## Architectural Trade-offs and Limitations

* **Self-hosted reverse proxy simplicity vs. public relay attack surface:** Runs anywhere without cloud vendor lock-in, yet exposes a self-managed `frps` edge that suffered six `2026` security advisories across auth, yamux, SSH gateway, and XTCP paths.
* **External network utility:** Sharbh never embeds Go reverse-proxy relays inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive `Apache-2.0` ecosystem (`111,288` stars, `v0.72.1`) with single-binary TCP/UDP/HTTP/QUIC tunneling. | Six `2026` advisories including two High flaws (`CVE-2026-155322` auth bypass, `CVE-2026-155323` yamux OOM). |
| Fully self-hosted with zero SaaS dependency, OIDC support, and Prometheus metrics. | Users must harden public `frps` servers, TLS certs, and `allowUsers` policies manually. |

| Opportunities | Threats |
| :--- | :--- |
| Strong self-hosted complement to [cloudflared](../cloudflared/README.md) and [Headscale](../headscale/README.md). | Zero-trust mesh tools ([Headscale](../headscale/README.md)) reduce the need to expose raw public reverse-proxy ports. |
| UDP binary codec optimization and `xtcp` peer locks improve `v0.72.1` reliability. | Unpatched `frps` nodes remain high-value targets for automated scanners. |

* **Strategic takeaway:** Model frp strictly as external `Apache-2.0` `Interop`, requiring `v0.72.1+` and auditing auth/ACL settings inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | frp (`v0.72.1`) | cloudflared (`2026.12.2`) | Headscale (`v0.29.9`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `BSD-3-Clause` | Clean-room `Apache-2.0` core |
| Network model | Self-hosted reverse proxy | SaaS outbound tunnel | Self-hosted WireGuard mesh | Local-first + optional relay |
| Pricing / cost | `$0` OSS (+ relay VM) | `$0` binary (SaaS tiers) | `$0` OSS (+ node VM) | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted LAN/WAN | Needs cloud edge | Fully self-hosted | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; relay VM hosting, TLS automation, and urgent patch cadence drive ops cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Self-hosting engineer:** Wants a fast, self-hosted NAT traversal proxy to expose local dev or homelab services.
* **Platform operator:** Wants strict `v0.72.1+` patching against yamux OOM (`CVE-2026-155323`) and pooled-host auth bypasses (`CVE-2026-155322`).
* **Security team:** Wants enforced `xtcp` session auth (`GHSA-r5mx-g35w-pj6r`) and disabled `pprof_enable`.
* **Switching costs and lock-in:** Low for standard TOML port-forward configs; recurring `2026` CVEs and public-relay risk push teams toward [Headscale](../headscale/README.md) or [cloudflared](../cloudflared/README.md).

---

## STRIDE Threat Model

| Category | Risk in frp (`v0.72.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Missing XTCP QUIC session auth (`GHSA-r5mx-g35w-pj6r`) | Require `v0.72.1+` + NAT peer lock |
| **Tampering** | `Host` header pooled-upstream auth bypass | Upgrade past `CVE-2026-155322` |
| **Repudiation** | Unlogged dashboard or proxy changes | Store `frps`/`frpc` TOML in Git PRs |
| **Information Disclosure** | Exposed `pprof_enable` diagnostics | Disable `pprof_enable` in `srx-verify` audits |
| **Denial of Service** | Pre-login yamux OOM (`CVE-2026-155323`), SSH DoS | Pin `v0.72.1+`; rate-limit relay edge |
| **Elevation of Privilege** | Bypassed `XTCP allowUsers` (`CVE-2026-155321`) | Audit `allowUsers` + enforce OIDC auth |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Pooled-upstream HTTP auth bypass (`CVE-2026-155322`) | High | Medium | Unauthenticated proxy access | Version + config audit | Upgrade to `v0.72.1+` immediately |
| Pre-login yamux OOM (`CVE-2026-155323`) | High | Medium | Public `frps` outage | Memory/OOM alerts | Upgrade to `v0.72.1+`; cap connections |
| WebSocket admission stall (`GHSA-m3x8-pv32-xxx2`) | Medium | Medium | Client reconnect outage | Handshake timeout logs | Upgrade to `v0.72.1+` |
| Reserved-port race (`< v0.72.1`) | Medium | Low | Proxy port collision | `frps` startup logs | Upgrade to `v0.72.1+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Developers, SMBs, and self-hosters exposing internal TCP/UDP/HTTP services without SaaS tunnels. |
| **Positioning & Messaging** | Markets "fast reverse proxy to help you expose a local server behind a NAT or firewall" (`v0.72.1`). |
| **Distribution & Acquisition Channels** | Distributed via `fatedier/frp` (`111,288` stars), GitHub releases, and Docker images. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no commercial ARR disclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Viral developer utility: one binary pair solves NAT traversal in minutes. |
| **Ecosystem, Partnerships & Moats** | Massive `111,288`-star adoption and broad protocol coverage (TCP/UDP/HTTP/STCP/XTCP/KCP). |
| **Retention, Expansion & Risks** | Simplicity retains users; `2026` CVEs and zero-trust meshes create migration pressure. |

### Sharbh Counter-GTM Playbook

* **Read-only tunnel audit:** Check `frps`/`frpc` configs for `v0.72.1+`, `pprof_enable`, and `allowUsers` inside `srx-verify`.
* **Fail-closed transport posture:** Never accept unauthenticated multiplexed streams before login completes (`ADR-0008`).
* **Zero relay bundling:** Keep Go proxy binaries outside `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes frp Effective Today

* Offers lightweight, zero-SaaS NAT traversal across TCP, UDP, HTTP, QUIC, and KCP under `Apache-2.0` (`111,288` stars, `v0.72.1`).

### 2. How Sharbh Outperforms or Uses It

* **Pre-login resource safety:** Mirrors `CVE-2026-155323` lessons by authenticating transport sessions before allocating multiplexed streams (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).
* **Strict Host/upstream isolation:** Prevents pooled-connection credential bypasses like `CVE-2026-155322`.
* **External utility only:** Connects optionally without embedding Go tunnel relays inside Sharbh.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allocating unbounded yamux streams before client authentication succeeds (`CVE-2026-155323`).
* Keying pooled HTTP connections loosely enough for `Host` headers to bypass auth (`CVE-2026-155322`).
* Allowing idle peers to stall admission loops serially (`GHSA-m3x8-pv32-xxx2`).

---

## Primary Sources

* [fatedier/frp Repository (Apache-2.0)](https://github.com/fatedier/frp)
* [frp `v0.72.1` Release Notes](https://github.com/fatedier/frp/releases/tag/v0.72.1)
* [GHSA-gpq3-9rvw-2jh4 (`CVE-2026-155322`)](https://github.com/fatedier/frp/security/advisories/GHSA-gpq3-9rvw-2jh4)
* [GHSA-m5jp-qc7p-f2f6 (`CVE-2026-155323`)](https://github.com/fatedier/frp/security/advisories/GHSA-m5jp-qc7p-f2f6)
* [GHSA-983r-g5hf-5j7h (`CVE-2026-155321`)](https://github.com/fatedier/frp/security/advisories/GHSA-983r-g5hf-5j7h)
* [GHSA-r5mx-g35w-pj6r (XTCP QUIC Session Auth)](https://github.com/fatedier/frp/security/advisories/GHSA-r5mx-g35w-pj6r)
* [GHSA-m3x8-pv32-xxx2 (WebSocket Admission Stall)](https://github.com/fatedier/frp/security/advisories/GHSA-m3x8-pv32-xxx2)
* [GHSA-26gq-p25f-99cp (`CVE-2026-73564`)](https://github.com/fatedier/frp/security/advisories/GHSA-26gq-p25f-99cp)

---

## Cross-References

* [cloudflared Dossier](../cloudflared/README.md)
* [Headscale Dossier](../headscale/README.md)
* [k3s Dossier](../k3s/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Alertmanager Dossier](../alertmanager/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
