# cloudflared

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [cloudflare/cloudflared](https://github.com/cloudflare/cloudflared) *(`developers.cloudflare.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) Cloudflare Tunnel connector daemon (`bootstrap/`, `carrier/`, `cfapi/`, `client/`, `cmd/`, `config/`, `connection/`, `credentials/`, `crypto/`, `datagramsession/`, `diagnostic/`, `edgediscovery/`, `flow/`, `ingress/`, `ipaccess/`, `management/`, `metrics/`, `orchestration/`, `overwatch/`, `packet/`, `proxy/`, `quic/`, `quicktunnelauth/`, `socks/`, `sshgen/`, `stream/`, `supervisor/`, `tlsconfig/`, `token/`, `tracing/`, `tunnelrpc/`, `tunnelstate/`, `validation/`, `watcher/`, `websocket/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cloudflared** (`cloudflare/cloudflared`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cloudflare/cloudflared` | SPDX `Apache-2.0` | release `2026.12.2` | stars `17,085` | pushed `2026-12-22` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cloudflared` Go binary (`cmd/`) managing tunnels, DNS routing, SSH/SOCKS access, diagnostics, and quick tunnels. |
| **TUI** | None | Streaming logs and Prometheus metrics only. |
| **Desktop GUI** | None | Headless daemon; Cloudflare Zero Trust dashboard is external SaaS. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | Management UI lives in external Cloudflare One SaaS. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **FIPS Linux artifacts (`2026.12.2`):** Ships dedicated `cloudflared-fips-linux-amd64` binaries, `.deb`, and `.rpm` packages alongside standard builds.
* **SHA256 release manifests:** `2026.12.2` release body publishes SHA256 checksums for every OS/arch artifact (`darwin`, `linux`, `windows`).
* **Quick-tunnel subsystem:** Includes `quicktunnelauth/` for ephemeral unauthenticated dev URLs — keep disabled in governed environments.
* **Date-based CalVer:** Uses `YYYY.MM.N` versioning (`2026.12.2`, `2026.12.1`).

---

## Core Concepts and Technical Mechanisms

* **Outbound-only tunnel daemon (`connection/`, `quic/`):** Establishes persistent outbound QUIC/HTTP2 connections from private hosts to Cloudflare's edge with zero inbound firewall ports.
* **Edge discovery and failover (`edgediscovery/`, `orchestration/`):** Selects healthy edge PoPs and manages tunnel reconnects with `cloudflare/backoff`.
* **Ingress rule routing (`ingress/`, `validation/`):** Maps public hostnames and paths onto local HTTP, TCP, SSH (`sshgen/`), SOCKS (`socks/`), and WebSocket (`websocket/`) services.
* **OIDC and JOSE auth hooks (`go.mod`):** Pulls `coreos/go-oidc/v3` (`v3.17.0`), `go-jose/v4` (`v4.1.6`), and `sentry-go` (`v0.43.0`) on `go 1.27.5`.
* **Datagram and packet proxying (`datagramsession/`, `packet/`):** Uses `google/gopacket` (`v1.1.19`) for UDP/ICMP and private-network routing.
* **Signed token and credential storage (`credentials/`, `token/`):** Authenticates connector sessions via scoped tunnel tokens or JSON credential files.
* **Observability and diagnostics (`diagnostic/`, `metrics/`, `management/`):** Exposes Prometheus metrics, tracing hooks, and local diagnostic bundles.
* **Historical installer LPE (`GHSA-7mjv-x3jf-545x` / `CVE-2023-1314`):** High-severity `2023` flaw affected installer privilege escalation; fixed upstream.
* **Historical local LPE (`GHSA-hgwp-4vp4-qmm2` / `CVE-2020-24356`):** Medium-severity `2020` local privilege escalation; fixed upstream.
* **FIPS packaging (`2026.12.2`):** Ships `cloudflared-fips-linux-amd64` with published SHA256 verification checksums.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust `iroh` QUIC P2P for first-party remote access (`srx-relay`, `srx-net`, `ADR-0008`), treating `cloudflared` strictly as an optional external `Apache-2.0` `Interop` connector for Cloudflare One teams.

```mermaid
flowchart LR
    Local["Local Service / Private Host"] --> CFD["cloudflared 2026.12.2 (Apache-2.0)"]
    CFD --> Edge["Cloudflare Edge (Outbound QUIC)"]
    Srx["Sharbh srx-relay (iroh P2P Primary)"] -. Optional Interop .-> CFD
```

---

## Release Notes and Feature Evolution

* **`2026.12.2` (`2026-12-17`, pushed `2026-12-22`, `17,085` stars, `1,599` forks, `Apache-2.0`):** Published SHA256 checksums across Linux (including FIPS), macOS, and Windows `.pkg`/`.tgz`/`.deb`/`.rpm`/`.msi`/`.exe` builds.
* **Rapid CalVer cadence:** Follows `2026.12.1` (`2026-12-16`) by one day.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/cloudflare/cloudflared`, `go 1.27.5`, `go-oidc/v3 v3.17.0`, `go-jose/v4 v4.1.6`, `gopacket v1.1.19`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `bootstrap/`, `carrier/`, `cfapi/`, `client/`, `cmd/`, `config/`, `connection/`, `credentials/`, `crypto/`, `datagramsession/`, `diagnostic/`, `edgediscovery/`, `ingress/`, `ipaccess/`, `management/`, `metrics/`, `orchestration/`, `proxy/`, `quic/`, `quicktunnelauth/`, `socks/`, `sshgen/`, `stream/`, `tlsconfig/`, `token/`, `tunnelrpc/`, `validation/`, `watcher/`, `websocket/`.
* **Configuration surface:** YAML `config.yml` (`ingress`, `tunnel`, `credentials-file`, `no-tls-verify` — keep off), tunnel tokens, and systemd/launchd service files.
* **Keybindings:** None (CLI and daemon).

---

## Developer Workflow Analysis

1. **Verify SHA256 checksums on download:** Match release hashes from `2026.12.2` (use `cloudflared-fips-linux-amd64` where FIPS is required).
2. **Never pass `no-tls-verify` in production:** Enforce full origin TLS verification on ingress targets.
3. **Disable ad-hoc quick tunnels on governed machines:** Block accidental public exposure of local dev ports in `srx-policy`.
4. **Prefer `iroh` P2P for Sharbh remote access:** Reserve `cloudflared` strictly for optional Cloudflare One org integrations (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,085` stars and `1,599` forks on `cloudflare/cloudflared` (`Apache-2.0`), release `2026.12.2`.
* **Tunnel latency and daemon RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-7mjv-x3jf-545x` / `CVE-2023-1314` (High, `2023-03-21`):** Historical local privilege escalation in installer; fixed upstream.
* **`GHSA-hgwp-4vp4-qmm2` / `CVE-2020-24356` (Medium, `2020-09-16`):** Historical local privilege escalation; fixed upstream.
* **Control-plane trust boundary:** All tunnel traffic terminates at Cloudflare's edge SaaS (requires Cloudflare One account and policy trust).
* **User pain points:** SaaS control-plane coupling, sparse inline changelog text on GitHub release pages (checksums only), and risk of accidental quick-tunnel exposure.

---

## Architectural Trade-offs and Limitations

* **Zero inbound ports vs. third-party edge termination:** `cloudflared` eliminates NAT/port-forwarding pain cleanly, yet terminates TLS and routing through Cloudflare's commercial edge rather than direct peer-to-peer encryption.
* **P2P primary runtime:** Sharbh keeps direct `iroh` QUIC P2P as primary remote transport inside `srx-relay`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `Apache-2.0` tunnel connector (`17,085` stars, `1,599` forks) with QUIC/HTTP2 failover, FIPS builds, and SHA256 release manifests. | Ties remote ingress to Cloudflare's external SaaS edge and lacks direct P2P E2EE. |
| Supports HTTP, TCP, UDP, SSH, and SOCKS without opening inbound ports. | GitHub release bodies omit feature changelogs (checksums only), and quick tunnels risk accidental exposure. |

| Opportunities | Threats |
| :--- | :--- |
| Clean optional `Interop` bridge for enterprises already standardized on Cloudflare One Zero Trust. | Pure P2P transports like `iroh` eliminate third-party TLS termination for private developer sessions. |
| FIPS Linux artifacts strengthen regulated enterprise deployments. | Alternative open reverse proxies ([Caddy](../caddy/README.md), [Traefik](../traefik/README.md)) remain fully self-hosted. |

* **Strategic takeaway:** Keep `cloudflared` strictly as optional external `Apache-2.0` `Interop` for Cloudflare One buyers while shipping `iroh` P2P natively in `srx-relay`.

---

## Competitive Positioning and TCO

| Dimension | `cloudflared` (`2026.12.2`) | Caddy (`Apache-2.0`) | Sharbh Relay (`srx-relay` / `iroh`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` (SaaS separate) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Outbound SaaS tunnel connector | Self-hosted auto-TLS proxy | P2P E2EE QUIC remote access |
| Pricing / cost | `$0` CLI (Cloudflare plan req.) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | No (needs Cloudflare edge) | Yes | Local LAN P2P default |
| E2EE privacy | Terminates at edge | End-to-end controlled | True P2P E2EE |

* **Operational TCO:** `$0` client license cost; Cloudflare One seat/traffic tiers govern enterprise TCO.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants outbound-only private service exposure without managing inbound NAT or firewall rules.
* **Security operator:** Wants FIPS connector binaries (`2026.12.2`) tied to centralized Zero Trust policies.
* **Developer team:** Wants quick access to remote environments without exposing raw SSH ports publicly.
* **Switching costs and lock-in:** Moderate; client binary is `Apache-2.0`, but Access policies, DNS routes, and identity rules lock into Cloudflare One SaaS; privacy/air-gap needs trigger churn toward self-hosted proxies or `iroh` P2P.

---

## STRIDE Threat Model

| Category | Risk in `cloudflared` (`2026.12.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Leaked tunnel token impersonates host | Store tokens in OS keyring; rotate regularly |
| **Tampering** | Compromised binary download | Verify SHA256 release manifests |
| **Repudiation** | Unlogged ephemeral quick tunnels | Gate quick tunnels in `srx-policy` |
| **Information Disclosure** | Edge TLS termination exposes plaintext | Prefer `iroh` P2P E2EE for sensitive sessions |
| **Denial of Service** | Edge outage drops SaaS tunnels | Keep local/LAN `srx-relay` independent |
| **Elevation of Privilege** | Installer LPE history (`CVE-2023-1314`) | Keep connector pinned and unprivileged |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Accidental quick-tunnel exposure | High | Medium | Publicly reachable local port | Process + policy check | Terminate tunnel; block in `srx-policy` |
| Tunnel token compromise | Critical | Low | Host service impersonation | Edge connection audit | Revoke token in Cloudflare One; rotate |
| `no-tls-verify` origin MITM | Medium | Low | Local-hop traffic hijack | `config.yml` lint | Remove flag; pin origin CA |
| Cloudflare edge outage | High | Low | Remote tunnel downtime | Health probe | Fall back to local/LAN access |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SMBs, DevOps teams, and enterprises adopting Cloudflare One Zero Trust remote access and private networking. |
| **Positioning & Messaging** | Markets an open-source Cloudflare Tunnel connector with zero inbound ports (`developers.cloudflare.com`). |
| **Distribution & Acquisition Channels** | Distributed via `cloudflare/cloudflared` (`17,085` stars), Homebrew, apt/rpm, Windows MSI, and FIPS packages. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` daemon (`$0`); monetized via Cloudflare One / Zero Trust commercial subscriptions (`Undisclosed` ARR). |
| **Sales Motion & Adoption Loop** | Freemium wedge: devs install `cloudflared` free to expose apps, then expand into paid Zero Trust identity/DLP controls. |
| **Ecosystem, Partnerships & Moats** | Cloudflare's global edge PoP network, `17,085`-star community, and frictionless Zero Trust dashboard. |
| **Retention, Expansion & Risks** | Deep edge DNS/Access lock-in retains accounts; privacy-first teams favor self-hosted or P2P E2EE alternatives. |

### Sharbh Counter-GTM Playbook

* **True P2P E2EE differentiation:** Ship `iroh` QUIC P2P natively in `srx-relay` so Sharbh sessions never terminate plaintext at a third-party edge.
* **Optional bridge compatibility:** Interoperate cleanly for Cloudflare One customers without bundling Go binaries.
* **Boundary messaging:** Block unauthenticated quick tunnels, verify `2026.12.2` SHA256 hashes, and keep `srx-policy` fail-closed (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes `cloudflared` Effective Today

* Offers a polished, FIPS-ready `Apache-2.0` tunnel daemon (`17,085` stars, `2026.12.2`) eliminating inbound firewall rules.

### 2. How Sharbh Outperforms or Uses It

* **True P2P E2EE default:** `srx-relay` uses pure-Rust `iroh` QUIC P2P without third-party edge TLS termination (`ADR-0008`).
* **Local-first resilience:** Works on air-gapped LANs without needing Cloudflare SaaS reachability.
* **Zero accidental exposure:** `srx-policy` forbids ad-hoc public quick tunnels on sensitive developer hosts.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a third-party commercial edge to terminate TLS for remote developer sessions.
* Exposing local dev servers via ephemeral unauthenticated quick tunnels.
* Shipping GitHub release tags with checksums only and no readable changelog.

---

## Primary Sources

* [cloudflare/cloudflared Repository (Apache-2.0)](https://github.com/cloudflare/cloudflared)
* [Cloudflare Tunnel Official Docs](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/)
* [cloudflared `2026.12.2` Release](https://github.com/cloudflare/cloudflared/releases/tag/2026.12.2)
* [GHSA-7mjv-x3jf-545x (`CVE-2023-1314`)](https://github.com/cloudflare/cloudflared/security/advisories/GHSA-7mjv-x3jf-545x)
* [GHSA-hgwp-4vp4-qmm2 (`CVE-2020-24356`)](https://github.com/cloudflare/cloudflared/security/advisories/GHSA-hgwp-4vp4-qmm2)

---

## Cross-References

* [Caddy Dossier](../caddy/README.md)
* [Traefik Dossier](../traefik/README.md)
* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
