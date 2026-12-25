# HAProxy

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [haproxy/haproxy](https://github.com/haproxy/haproxy) *(`git.haproxy.org`)*
* **Access & License:** Open-source copyleft, **`GPL-2.0`** core with **`LGPL-2.1`** headers (`LICENSE`; GitHub API reports `NOASSERTION`)
* **Language / Stack:** **C** high-performance TCP/HTTP load balancer and reverse proxy (`.github/`, `addons/`, `admin/`, `dev/`, `doc/`, `examples/`, `include/`, `reg-tests/`, `scripts/`, `src/`, `tests/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **HAProxy** (`haproxy/haproxy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `haproxy/haproxy` | SPDX `NOASSERTION` | release `v3.6-dev2` | stars `7,086` | pushed `2026-12-23` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `haproxy` daemon binary, config checker (`-c`), and Runtime API admin socket (`src/`, `admin/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless C load balancer and proxy. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Optional built-in stats HTML page served over HTTP when enabled. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Tag-only GitHub mirror:** `haproxy/haproxy` GitHub Releases API returns `[]`; latest stable tag is `v3.5.0` alongside dev tags `v3.6-dev2`, `v3.6-dev1`, and `v3.6-dev0`.
* **GitHub Advisories API:** Returns `[]` on `haproxy/haproxy`; upstream tracks security fixes outside GitHub GHSAs.
* **Custom `LICENSE` text (`NOASSERTION`):** Documents `GPL-2.0` core plus `LGPL-2.1` exception on headers so external binary modules can link without copyleft propagation.
* **Regression test suite (`reg-tests/`):** Houses automated VTest-based proxy regression tests separate from `tests/`.

---

## Core Concepts and Technical Mechanisms

* **Event-driven C proxy engine (`src/`, `include/`):** Multiplexes massive TCP, HTTP/1.1, HTTP/2, and HTTP/3 connection pools across worker threads with low latency.
* **Copyleft license split (`LICENSE`):** Keeps core and standard protocol modules under **`GPL-2.0`** while applying **`LGPL-2.1`** to headers for external protocol modules.
* **Add-on ecosystem (`addons/`):** Hosts optional protocol, tracing, and integration modules outside core `src/`.
* **Runtime admin tooling (`admin/`, `dev/`):** Exposes Unix-socket Runtime API commands and developer diagnostics for live backend draining and stick-table inspection.
* **Stable vs. dev tag lines (`v3.5.0`, `v3.6-dev2`):** Tracks stable releases (`v3.5.0`) while actively advancing `v3.6-dev0` through `v3.6-dev2` on `master`.
* **Automated regression harness (`reg-tests/`):** Exercises edge-case HTTP framing, TLS, and ACL routing rules continuously.
* **Documentation & config samples (`doc/`, `examples/`):** Maintains dense text specifications covering ACL syntax, stick tables, and health-check primitives.
* **Memory-safety exposure (C):** Manual C buffer/header parsing carries ongoing memory-safety risk compared with pure-Rust HTTP proxies.
* **GitHub mirror caveat:** Primary development lives at `git.haproxy.org`; GitHub acts as a read-heavy mirror with empty Releases and Advisories APIs.
* **Allowlist conflict (`AGENTS.md` Section 1):** Both **`GPL-2.0`** and **`LGPL-2.1`** are explicitly excluded from Sharbh's permissive crate and source-code allowlist.
* **Why Sharbh disqualifies it:** Sharbh excludes `haproxy/haproxy` code, headers, configs, and runtime linkage due to **`GPL-2.0`** / **`LGPL-2.1`** copyleft; route external permissive proxy needs to `BSD-2-Clause` [NGINX](../nginx/README.md) or `Apache-2.0` proxies (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Traffic["Client TCP / HTTP Traffic"] --> HAP["HAProxy v3.5.0 (GPL-2.0 Core)"]
    HAP --> Headers["LGPL-2.1 Module Headers"]
    HAP --> Addons["addons and Runtime API"]
    HAP --> Block["Sharbh License Gate (Disqualified)"]
    Perm["Permissive NGINX / Envoy / Caddy"] --> Srx["Sharbh srx-policy Approved Targets"]
```

---

## Release Notes and Feature Evolution

* **`v3.5.0` (latest stable Git tag, pushed `2026-12-23`, `7,086` stars, `NOASSERTION` / `GPL-2.0` + `LGPL-2.1`):** Current stable branch mirrored on GitHub; Releases API returns `[]`.
* **Development tags:** `v3.6-dev2`, `v3.6-dev1`, and `v3.6-dev0` active on `master`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `addons/`, `admin/`, `dev/`, `doc/`, `examples/`, `include/`, `reg-tests/`, `scripts/`, `src/`, `tests/`.
* **Configuration surface:** Custom block-based `haproxy.cfg` DSL (`global`, `defaults`, `frontend`, `backend`, `listen`), Runtime API Unix socket, TLS cert lists, and stick tables.
* **Keybindings:** Headless daemon; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Block `haproxy/haproxy` inside Sharbh builds:** Enforce the permissive `Apache-2.0` allowlist by excluding `GPL-2.0`/`LGPL-2.1` source and headers.
2. **Select permissive external proxies:** Recommend `BSD-2-Clause` [NGINX](../nginx/README.md) or `Apache-2.0` `Envoy`/`Caddy`/`Traefik` for new deployments.
3. **Audit upstream advisories off GitHub:** Empty GitHub Advisories API does not indicate zero C CVEs; consult HAProxy mailing lists if operated externally.
4. **Keep proxy configs decoupled:** Sharbh emits standard HTTP/gRPC/WebTransport endpoints independent of any specific edge proxy (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,086` stars on `haproxy/haproxy` (`NOASSERTION` / `GPL-2.0` + `LGPL-2.1`), stable Git tag `v3.5.0`.
* **Requests per second, TLS handshake latency, and C RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **License compliance risk:** Core code is **`GPL-2.0`** and headers are **`LGPL-2.1`** (`LICENSE`); copying or linking violates Sharbh's clean-room permissive boundary.
* **GitHub Advisories API:** Returns `[]` on `haproxy/haproxy` (no machine-readable GitHub GHSA feed).
* **User pain points:** Steep `haproxy.cfg` DSL learning curve, manual C memory-safety patching cycles, and copyleft friction for commercial embedding.

---

## Architectural Trade-offs and Limitations

* **Ultra-fast C proxy vs. copyleft and memory-safety cost:** Hand-tuned C event loops deliver very low latency and tight memory footprints, yet force **`GPL-2.0`** / **`LGPL-2.1`** obligations and ongoing C parser auditing.
* **Strict disqualification:** Sharbh copies zero source, headers, DSL snippets, or templates from `haproxy/haproxy`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Proven C TCP/HTTP load balancer (`7,086` stars, tag `v3.5.0`) with deep ACL and stick-table controls. | **`GPL-2.0`** core and **`LGPL-2.1`** headers exclude it from Sharbh's allowlist (`Disqualified`). |
| Mature `reg-tests/` suite and low-overhead multi-threaded event engine. | Empty GitHub Releases/Advisories APIs; manual C memory-safety surface and dense config DSL. |

| Opportunities | Threats |
| :--- | :--- |
| Sharbh steers new proxy integrations cleanly to permissive [NGINX](../nginx/README.md) or `Apache-2.0` peers. | Cloud-native Kubernetes gateways and Rust/Go proxies erode standalone HAProxy mindshare. |
| Pure-Rust HTTP/3 and QUIC crates eliminate C buffer risk inside `srxd`. | Ongoing copyleft compliance barriers block commercial embedding. |

* **Strategic takeaway:** Keep HAProxy `Disqualified` under **`GPL-2.0`** / **`LGPL-2.1`**; route external proxy recommendations to `BSD-2-Clause` [NGINX](../nginx/README.md) or `Apache-2.0` alternatives.

---

## Competitive Positioning and TCO

| Dimension | HAProxy (`v3.5.0`) | NGINX (`release-1.31.11`) | Envoy (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `GPL-2.0` / `LGPL-2.1` (`Disqualified`) | `BSD-2-Clause` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Language | C | C | C++ | Pure Rust |
| Config surface | `haproxy.cfg` DSL | `nginx.conf` blocks | xDS API / YAML | Typed TOML / Rust policy |
| Pricing / cost | Copyleft OSS / HAProxy Enterprise | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** OSS carries copyleft legal review costs for embedded commercial products; teams pay for C security patching and specialized DSL expertise.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Network SRE operator:** Wants rock-solid L4/L7 load balancing with granular ACLs, health checks, and stick-table rate limits.
* **Legal/compliance lead:** Wants zero **`GPL-2.0`** / **`LGPL-2.1`** contamination inside commercial `Apache-2.0` distributions.
* **Cloud platform engineer:** Wants dynamic API-driven ingress without maintaining static `haproxy.cfg` templates.
* **Switching costs and lock-in:** Low for basic TCP forwarding, high for complex ACL, Lua, and stick-table logic; copyleft constraints and static config friction trigger migration to `BSD-2-Clause` [NGINX](../nginx/README.md) or `Apache-2.0` cloud gateways.

---

## STRIDE Threat Model

| Category | Risk in HAProxy (`v3.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Misconfigured mTLS/header forwarding | Disqualified; enforce strict TLS in `srxd` |
| **Tampering** | HTTP request smuggling in C parsers | Avoid C proxy embedding; use pure-Rust HTTP |
| **Repudiation** | Unstructured custom log strings | Emit signed/structured OTLP logs |
| **Information Disclosure** | Exposed stats page or Runtime API | Keep admin sockets strictly private |
| **Denial of Service** | C parser crash or stick-table flood | Use memory-safe bounded parsers |
| **Elevation of Privilege** | Copyleft drift or C memory bug | Block `haproxy/haproxy` at license gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Copyleft license contamination | High | Low | Legal release blocker | `cargo xtask` license audit | Remove code/headers; route to `NGINX`/`Apache-2.0` |
| Missed C CVE (empty GHSA API) | High | Medium | Edge proxy compromise | Upstream mailing list watch | Patch to latest `3.5.x` tag externally |
| Exposed Runtime API socket | Critical | Low | Live routing manipulation | Config/perm audit | Bind admin socket to local root-only path |
| Config reload error on live edge | Medium | Medium | Dropped ingress traffic | `haproxy -c` check | Validate config before reload |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises, CDNs, and high-throughput web operators running dedicated L4/L7 edge fleets. |
| **Positioning & Messaging** | Markets "reliable, high-performance TCP/HTTP load balancer" (`git.haproxy.org`, `v3.5.0`). |
| **Distribution & Acquisition Channels** | Distributed via `git.haproxy.org`, Linux distro repos, and GitHub mirror (`7,086` stars). |
| **Pricing, Packaging & Monetization** | Copyleft OSS (`$0`); HAProxy Technologies sells HAProxy Enterprise and ALOHA appliances (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Distro ubiquity and performance benchmarks pull ops teams into paid Enterprise support. |
| **Ecosystem, Partnerships & Moats** | Deep benchmark reputation, stick-table DDoS features, and decades of ISP/enterprise trust. |
| **Retention, Expansion & Risks** | Complex `haproxy.cfg` rulebases retain users; dynamic K8s/Rust proxies pressure new adoption. |

### Sharbh Counter-GTM Playbook

* **Enforce permissive license gate:** Keep **`GPL-2.0`** / **`LGPL-2.1`** HAProxy strictly `Disqualified` across crates, docs, and packaged bundles (`srx-policy`, `ADR-0008`).
* **Pure-Rust transport native:** Build Sharbh HTTP/3, QUIC, and WebTransport ingress directly in safe Rust (`iroh` / `rustls`) without external C proxies.
* **Permissive external guidance:** Point operators needing standalone external proxies to `BSD-2-Clause` [NGINX](../nginx/README.md) or `Apache-2.0` alternatives.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes HAProxy Effective Today

* Delivers a mature, high-speed C L4/L7 proxy (`7,086` stars, tag `v3.5.0`) with deep ACLs, stick tables, and `reg-tests/` coverage.

### 2. How Sharbh Outperforms or Uses It

* **License-clean `Apache-2.0` core:** Excludes all **`GPL-2.0`** / **`LGPL-2.1`** code and headers while using safe Rust transport stacks (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero C memory-safety risk:** Keeps HTTP parsing and TLS termination inside Rust (`rustls`) inside Sharbh binaries.
* **Clear permissive peers:** Recommends `BSD-2-Clause` [NGINX](../nginx/README.md) or `Apache-2.0` gateways when external proxies are required.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on **`GPL-2.0`** / **`LGPL-2.1`** copyleft headers that complicate commercial distribution (`LICENSE`).
* Implementing internet-facing HTTP/TLS parsing in manual memory-managed C.
* Operating without machine-readable GitHub Releases or GHSA feeds.

---

## Primary Sources

* [haproxy/haproxy GitHub Mirror (`GPL-2.0` / `LGPL-2.1`)](https://github.com/haproxy/haproxy)
* [HAProxy Official Git Portal](https://git.haproxy.org/)
* [HAProxy `v3.5.0` Git Tag](https://github.com/haproxy/haproxy/releases/tag/v3.5.0)
* [HAProxy `LICENSE` File](https://github.com/haproxy/haproxy/blob/master/LICENSE)

---

## Cross-References

* [NGINX Dossier](../nginx/README.md)
* [cloudflared Dossier](../cloudflared/README.md)
* [Apache APISIX Dossier](../apisix/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
