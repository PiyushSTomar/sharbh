# NGINX

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [nginx/nginx](https://github.com/nginx/nginx) *(`nginx.org`)*
* **Access & License:** Open-source, **BSD-2-Clause** (`LICENSE`)
* **Language / Stack:** **C** event-driven HTTP, HTTP/2, HTTP/3 (QUIC), TLS, and stream reverse proxy (`.github/`, `auto/`, `conf/`, `contrib/`, `docs/`, `misc/`, `src/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NGINX** (`nginx/nginx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nginx/nginx` | SPDX `BSD-2-Clause` | release `release-1.31.11` | stars `34,622` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nginx` C binary controlled via `nginx.conf`, `-t` syntax test, `-s reload`, and signal handling. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless web server and reverse proxy. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | Serves external web apps; no built-in OSS admin UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Mainline vs. stable release tracks:** `release-1.31.11` (`2026-12-09`) is the mainline release alongside stable `release-1.30.9` (`2026-12-09`).
* **Six December `2026` memory-safety CVEs:** Advisories live at `nginx.org/en/security_advisories.html` rather than GitHub GHSAs.
* **No `nginx/nginx.org` redirect:** `nginx/nginx.org` stays a separate website repository.
* **Compile-time module model (`auto/`):** Features such as HTTP/3, OCSP, and `ngx_http_mp4_module` toggle during `./configure` builds.

---

## Core Concepts and Technical Mechanisms

* **Event-driven C worker loop (`src/`):** Multiplexes high-concurrency HTTP, HTTP/2, HTTP/3 (QUIC), TLS, and TCP/UDP stream sockets across worker processes.
* **Six memory-safety fixes (`release-1.31.11`):** Patches `CVE-2026-137663` (request-body discard UAF), `CVE-2026-141128` (TLS 1.3 keepalive segfault), `CVE-2026-141132` (`underscores_in_headers` overflow), `CVE-2026-141133` (`$document_root` memory disclosure), `CVE-2026-141135` (HTTP/3 OCSP UAF), and `CVE-2026-141138` (`ngx_http_mp4_module` heap overflow, `#2020`).
* **DNS resolver hardening (`release-1.31.11`):** Adds name-length limits (`#1858`) and avoids signed overflow assembling DNS response values (`#1680`).
* **HTTP/2 window validation (`#2033`):** Fixes `INITIAL_WINDOW_SIZE` handling when delta exceeds bounds.
* **QUIC handshake and path safety (`release-1.31.11`):** Disables QUIC connection reuse during SSL handshake (`c8cc6db`), shares zero-length client CIDs (`#1950`), and avoids retired/backup path misuse (`#1634`, `#1882`).
* **Buffer and string boundary fixes:** Validates send-chain buffer sizes (`#2032`), fixes `ngx_test_full_name()` empty-string read (`#1837`), and fixes copying null-byte names (`6e3fa7d`).
* **Subrequest body fix (`0cc54fb`):** Avoids discarding request bodies unexpectedly inside subrequests.
* **Upstream proxy foundation:** Underlies OpenResty gateways including [Kong](../kong/README.md) and [Apache APISIX](../apisix/README.md).
* **Zero GitHub GHSAs:** Tracks security advisories exclusively through `nginx.org/en/security_advisories.html` and `CHANGES`.
* **Why Sharbh uses it as Interop:** Sharbh validates `nginx.conf` security posture and `release-1.31.11+` floors read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping memory-unsafe C proxies strictly outside the pure-Rust ADE (`rustls`/`quinn`).

```mermaid
flowchart LR
    Conf["nginx.conf / TLS Config"] --> NGX["NGINX 1.31.11 (C, BSD-2-Clause)"]
    NGX --> Up["Upstream Web / API Services"]
    Conf --> Srx["Sharbh srx-verify Config and CVE Gate"]
```

---

## Release Notes and Feature Evolution

* **`release-1.31.11` (`2026-12-09`, pushed `2026-12-23`, `34,622` stars, `8,434` forks, `BSD-2-Clause`):** Fixed 6 CVEs (`CVE-2026-137663`, `CVE-2026-141128`, `CVE-2026-141132`, `CVE-2026-141133`, `CVE-2026-141135`, `CVE-2026-141138`), hardened DNS resolver (`#1858`, `#1680`), HTTP/2 (`#2033`), and QUIC (`#1958`, `#1950`, `#1634`, `#1882`, `c8cc6db`).
* **Stable branch:** `release-1.30.9` (`2026-12-09`) carries matching maintenance fixes for stable deployments.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration surface:** `conf/nginx.conf`, `server`/`location` blocks, `ssl_protocols`, `underscores_in_headers` (keep off), `ngx_http_mp4_module` (disable unless needed), and `nginx -t` dry checks.
* **Repository layout:** `.github/`, `auto/`, `conf/`, `contrib/`, `docs/`, `misc/`, `src/`.
* **License:** `BSD-2-Clause` (`LICENSE`).
* **Keybindings:** None (CLI and config daemon).

---

## Developer Workflow Analysis

1. **Pin `release-1.31.11+` (or `release-1.30.9+`):** Close all six December `2026` C memory-safety CVEs immediately.
2. **Minimize compiled modules:** Disable `ngx_http_mp4_module`, mail proxy, and `underscores_in_headers` unless strictly required.
3. **Run `nginx -t` in CI:** Validate syntax before reloading production workers.
4. **Lint `nginx.conf` inside Sharbh:** Check TLS ciphers, `$document_root` rules, and header sanitization read-only via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `34,622` stars and `8,434` forks on `nginx/nginx` (`BSD-2-Clause`), release `release-1.31.11`.
* **RPS, tail latency, and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-137663` (fixed `1.31.11`):** Use-after-free when discarding request body.
* **`CVE-2026-141128` (fixed `1.31.11`):** Segmentation fault in TLS 1.3 keepalive connections.
* **`CVE-2026-141132` (fixed `1.31.11`):** Buffer overflow when using `underscores_in_headers`.
* **`CVE-2026-141133` (fixed `1.31.11`):** Memory disclosure via `$document_root`.
* **`CVE-2026-141135` (fixed `1.31.11`):** Use-after-free in HTTP/3 with OCSP.
* **`CVE-2026-141138` (fixed `1.31.11`, `#2020`):** Heap buffer overflow in `ngx_http_mp4_module`.
* **User pain points:** Recurring C use-after-free and buffer-overflow CVEs, fragile regex/location parsing, and non-GitHub advisory feeds.

---

## Architectural Trade-offs and Limitations

* **Battle-tested speed vs. C memory unsafety:** NGINX remains the ubiquitous `BSD-2-Clause` web proxy, yet manual C memory management drives a steady stream of UAF, overflow, and disclosure CVEs.
* **Memory-safe core:** Sharbh builds local transport strictly in pure Rust (`rustls`/`quinn`) and never links NGINX C code.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Ubiquitous `BSD-2-Clause` reverse proxy (`34,622` stars, `8,434` forks) with tiny baseline overhead and HTTP/3 support. | Six C memory-safety CVEs in `release-1.31.11` alone (UAFs, buffer overflows, memory disclosure). |
| Clean `auto/` compile-time modularity and fast active patch releases (`1.31.11` / `1.30.9`). | Complex `location` normalization rules and advisories outside GitHub GHSAs. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs broadly with external web/API stacks audited read-only inside `srx-verify`. | [Caddy](../caddy/README.md) (`Apache-2.0`) and [Envoy](../envoy/README.md) (`Apache-2.0`) compete on automatic TLS and memory-safe Go/modern tooling. |
| Stable/mainline dual release cadence supports conservative enterprise patching. | Memory-safe proxies reduce tolerance for C buffer-overflow exposure at the internet edge. |

* **Strategic takeaway:** Treat NGINX strictly as external `BSD-2-Clause` `Interop` pinned to `1.31.11+` / `1.30.9+` while keeping Sharbh transport pure Rust.

---

## Competitive Positioning and TCO

| Dimension | NGINX (`1.31.11`) | Caddy (`Apache-2.0`) | Sharbh Transport (`srxd` / `rustls`) |
| --- | --- | --- | --- |
| Primary license | `BSD-2-Clause` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Language / safety | C (manual memory) | Go (memory-safe) | Pure Rust (`#forbid(unsafe_code)`) |
| Focus | HTTP/2/3 + stream proxy | Auto-TLS web proxy | Local-first ADE RPC/TLS |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; frequent C CVE patching and downstream OpenResty/image rebuilds drive real cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants fast, ubiquitous static serving and reverse proxying with predictable configs.
* **SRE operator:** Wants rapid patched binaries for `1.31.11`/`1.30.9` with minimal worker downtime reloads.
* **Security team:** Wants `underscores_in_headers` and unused C modules (`mp4`, `mail`) disabled globally.
* **Switching costs and lock-in:** Low to moderate for basic proxy rules; complex rewrite/subrequest rules create migration friction, while memory-safety CVEs or auto-TLS needs drive churn toward Caddy or Envoy.

---

## STRIDE Threat Model

| Category | Risk in NGINX (`1.31.11`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | TLS 1.3 / HTTP/3 OCSP edge bugs | Require `1.31.11+`; keep `srxd` on `rustls` |
| **Tampering** | Request-body / `underscores_in_headers` flaws | Disable `underscores_in_headers`; patch |
| **Repudiation** | Weak access-log correlation | Forward structured request IDs cleanly |
| **Information Disclosure** | `$document_root` memory leak (`CVE-2026-141133`) | Patch `1.31.11+`; audit `alias`/`root` paths |
| **Denial of Service** | Keepalive segfault / DNS overflow | Pin `1.31.11+` and bound worker limits |
| **Elevation of Privilege** | `mp4` heap overflow (`CVE-2026-141138`) | Disable unused C modules (`ngx_http_mp4_module`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Request-body / OCSP UAF (`< 1.31.11`) | Critical | Medium | Crash or RCE risk | Advisory + version check | Upgrade to `1.31.11+` / `1.30.9+` |
| `mp4` heap overflow (`CVE-2026-141138`) | High | Low | Worker compromise | Module audit | Disable `ngx_http_mp4_module`; patch |
| `$document_root` disclosure | High | Low | Memory leak | Config + version lint | Patch and audit `root` directives |
| Broken reload config | Medium | Medium | Dropped config update | `nginx -t` CI gate | Fix syntax; keep last good workers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Virtually every web, SaaS, and platform engineering team running HTTP reverse proxies or static asset tiers. |
| **Positioning & Messaging** | Markets "The official NGINX Open Source repository" (`nginx.org`, `1.31.11`) under `BSD-2-Clause`. |
| **Distribution & Acquisition Channels** | Distributed via OS packages, Docker official images, `nginx/nginx` (`34,622` stars), and downstream Kong/OpenResty forks. |
| **Pricing, Packaging & Monetization** | Free `BSD-2-Clause` OSS (`$0`); commercial NGINX Plus revenue reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Decades-long default-install flywheel; developers reach for NGINX instinctively on Linux servers. |
| **Ecosystem, Partnerships & Moats** | Unmatched install base, `8,434` forks, OS packaging ubiquity, and OpenResty ecosystem. |
| **Retention, Expansion & Risks** | Config inertia sustains use; memory-safety CVEs and Go/Rust rivals erode greenfield share. |

### Sharbh Counter-GTM Playbook

* **Memory-safe core positioning:** Run Sharbh's native networking on pure-Rust `rustls` and `quinn` with zero C proxy bugs (`ADR-0008`).
* **Read-only config auditing:** Validate `nginx.conf` against `1.31.11+` floors and dangerous directives inside `srx-verify`.
* **Zero-lock-in boundary:** Interoperate cleanly via standard HTTP/TLS without bundling C NGINX binaries.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NGINX Effective Today

* Sets the universal `BSD-2-Clause` reverse-proxy standard (`34,622` stars, `1.31.11`) with tiny runtime footprint and HTTP/3 support.

### 2. How Sharbh Outperforms or Uses It

* **Memory-safe Rust networking:** Eliminates C UAF and heap-overflow classes (`CVE-2026-137663`, `CVE-2026-141132`, `CVE-2026-141135`, `CVE-2026-141138`) via `rustls`/`quinn` (`srxd`, `ADR-0008`).
* **Static config hygiene:** `srx-verify` flags `< 1.31.11` images, `underscores_in_headers`, and unsafe `$document_root` patterns.
* **Zero C build surface:** Keeps Sharbh free of OpenSSL and NGINX C modules.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Manual C pointer/buffer management causing recurring UAFs and heap overflows (`release-1.31.11`).
* Publishing security advisories outside standard machine-readable GitHub GHSA feeds.
* Relying on brittle string/location normalization in front of auth backends.

---

## Primary Sources

* [nginx/nginx Repository (BSD-2-Clause)](https://github.com/nginx/nginx)
* [NGINX Official Website](https://nginx.org/)
* [NGINX `release-1.31.11` Release Notes](https://github.com/nginx/nginx/releases/tag/release-1.31.11)
* [NGINX Security Advisories](https://nginx.org/en/security_advisories.html)

---

## Cross-References

* [Kong Dossier](../kong/README.md)
* [Apache APISIX Dossier](../apisix/README.md)
* [Envoy Dossier](../envoy/README.md)
* [Caddy Dossier](../caddy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
