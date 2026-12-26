# `rqbit` (`librqbit`) and `mtorrent` — Pure-Rust BitTorrent Engines

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [ikatson/rqbit](https://github.com/ikatson/rqbit) (`librqbit`) and `mtorrent` on `crates.io`
* **Access & License:** Open-source, **Apache-2.0** (`rqbit` GitHub API reports `NOASSERTION` due to license-file formatting; `librqbit` crates declare `Apache-2.0` on crates.io)
* **Language / Stack:** Pure Rust async BitTorrent workspace (`librqbit`, `librqbit-core`, `librqbit-dht`, Rust 2024 Edition in `v9.1.0`, optional `uTP`, `rust-tls`, HTTP API, Web UI / Tauri desktop app); `mtorrent` BitTorrent v1 crate
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`rqbit` / `mtorrent`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ikatson/rqbit` | SPDX `NOASSERTION` | release `v9.1.0` | stars `2,087` | pushed `2026-11-03` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`librqbit` (`rqbit` `v9.1.0`) and `mtorrent` provide pure-Rust peer-to-peer BitTorrent swarming for distributing large binaries, datasets, or model weights without Git LFS fees or S3 egress charges.

* **Rust 2024 Edition (`rqbit` `v9.1.0`):** Upgraded workspace targeting modern stable Rust with modular reusable crates (`librqbit`, `librqbit-core`, `librqbit-dht`).
* **Embeddable `librqbit` engine:** Implements bencode parsing, peer wire protocol, Kademlia `DHT`, async disk I/O, and streaming file reads inside pure Rust.
* **`uTP` transport support:** `v9.x` adds toggleable Micro Transport Protocol (`uTP`) support alongside TCP peer connections.
* **Selective and sequential downloads:** Downloads individual files via regex filters and supports sequential piece fetching for streaming media or early model reads.
* **Local discovery and UPnP:** Includes Local Service Discovery (`LSD`), UPnP port forwarding (`--upnp-port-forward`), and mDNS advertising for the HTTP API.
* **Built-in HTTP API and CLI:** Exposes programmatic torrent creation, pause/resume, file deletion, and streaming endpoints over HTTP plus a terminal CLI.
* **Chunk-level integrity:** Verifies downloaded pieces cryptographically before committing blobs into Sharbh's local content-addressed store (`CAS`).
* **Privacy flag (`BEP 27`):** Requires setting `private=1` on internal team manifests to forbid leaking info-hashes to public `DHT` (`BEP 5`), `PEX` (`BEP 11`), or `LSD` (`BEP 14`).
* **`mtorrent` v1 scope correction:** `mtorrent` focuses on BitTorrent v1 (`DHT`, `PEX`, `uTP`, protocol encryption, HTTP/UDP trackers); `BEP 52` (BitTorrent v2) remains unchecked on its roadmap.
* **Private-swarm pairing (`iroh-blobs`):** Sharbh excludes `librqbit 9.1.0` ([ADR-0016](../../adr/0016-blobs.md), banned in `deny.toml`) and drops `mtorrent` (v1-only). `BlobSwarm` pairs `iroh-blobs 0.105.0` with allowlisted `BEP 19` WebSeeds and default-off clean-room `BEP 52` `blob-bt`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `rqbit` binary manages downloads, creation, `--upnp-port-forward`, and HTTP API server startup. |
| TUI | None | Command-line progress logs and HTTP API; no dedicated interactive TUI dashboard. |
| Desktop GUI | Full | Cross-platform desktop app wrapping the built-in Web UI with `Tauri`. |
| IDE | None | No first-party IDE extension. |
| Web | Full | Embedded browser Web UI served over HTTP alongside JSON management endpoints. |
| Mobile | None | No official mobile app. |
| Tablet | None | No official tablet app. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **TLS feature hygiene:** Enable `rust-tls` inside `librqbit` Cargo dependencies to avoid pulling `openssl-sys` (preserving `BoringSSL`/`rustls` workspace hygiene).
* **Privacy hard-locks:** Private team torrents must enforce `private=1` (`BEP 27`) and explicitly disable public `DHT`, `PEX`, `LSD`, UPnP, and `WebSeeds` (`BEP 19`).
* **SPDX `NOASSERTION` check:** GitHub API returns `NOASSERTION` on `ikatson/rqbit`; verify exact `LICENSE` text and `Cargo.toml` license metadata (`Apache-2.0`) during `cargo deny` audits.
* **Upstream `v9` note:** `uTP` transport may ship disabled by default or toggleable via CLI/config flags depending on the exact `v9.1.x` build.

---

## Architecture

```mermaid
flowchart LR
  Task["Sharbh Artifact Transfer (Large Weights / Assets)"] --> Trait["BlobSwarm Trait (srx-collab)"]
  Trait --> Iroh["iroh-blobs 0.105 (Private Authenticated QUIC Swarms)"]
  Trait --> WebSeed["BEP 19 WebSeeds via srx-proxy"]
  Trait --> Bt["Clean-Room BEP 52 blob-bt (Default-Off, librqbit Excluded)"]
  Bt --> Gate["Egress Tier Gate (Disable DHT / PEX / LSD / UPnP)"]
  WebSeed --> CAS["Verified Local CAS Store"]
  Gate --> CAS
  Iroh --> CAS
```

* `BlobSwarm` unifies `iroh-blobs 0.105`, allowlisted `BEP 19` WebSeeds, and default-off clean-room `blob-bt` while excluding `librqbit 9.1.0` and blocking public DHT leaks.

---

## Release Notes and Feature Evolution

* **`v9.1.0` (verified `2026-11-03`, `2,080` stars):** Upgrades `ikatson/rqbit` to Rust `Edition 2024` across modular crates (`librqbit`, `librqbit-core`, `librqbit-dht`).
* **`uTP` transport toggle (`v9.x`):** Adds optional Micro Transport Protocol (`uTP`) support alongside TCP peer connections.
* **Selective and sequential fetching:** Supports regex file filters, sequential streaming piece reads, `LSD`, UPnP (`--upnp-port-forward`), and mDNS HTTP API advertising.
* **`v9.1.0` Phase 0 audit (`2026-12-23`, [ADR-0016](../../adr/0016-blobs.md)):** Live `deny.toml` and source checks excluded `librqbit 9.1.0` from default `v0.3.0` builds (`aws-lc-rs`, `aws-lc-sys`, `MPL-2.0` `option-ext`, `axum`, missing crates.io `LICENSE`, absent `peer_filter`, swallowed `on_piece_completed` errors, and unfiltered tracker sockets).
* **`mtorrent` scope correction:** Clarifies `mtorrent` targets BitTorrent v1 only (`BEP 52` v2 remains unimplemented), so Sharbh drops `mtorrent` in favor of `iroh-blobs 0.105.0`, `hub_download.rs`, and a first-party `BEP 52` codec.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `BEP 27` `private=1` | Manifest flag | Blocks public `DHT`, `PEX`, and `LSD` broadcasts | Mandatory on all internal team swarms |
| Feature `rust-tls` | Cargo build | Selects pure-Rust TLS instead of `openssl-sys` | Enforced in `srx-collab` (`cargo tree` gate) |
| Disable `DHT`/`PEX`/`LSD`/UPnP/`WebSeeds` | Egress policy | Prevents info-hash leaks on private repos | Hard-locked under `AirgapLocal` / `LanVpnMesh` |
| `--upnp-port-forward` | CLI flag | Requests NAT port mapping automatically | Disabled inside private/air-gapped profiles |
| `BlobSwarm` trait | Sharbh wrapper | Unifies `iroh-blobs 0.105`, allowlisted WebSeeds, and opt-in clean-room `blob-bt` (`librqbit` excluded) | Replaces paid Git LFS and S3 egress |

---

## Developer Workflow Analysis

1. **Zero-LFS artifact fetch:** Teams pull large model weights, videos, or datasets over LAN peers through `BlobSwarm` without Git LFS quotas.
2. **Cryptographic piece check:** `iroh-blobs` verifies `BLAKE3` roots and clean-room `BEP 52` verifies `SHA-256` Merkle roots before staging or `CAS` promotion.
3. **Privacy-locked internal swarms:** Internal manifests enforce `private=1` (`BEP 27`) and route over `iroh-blobs` or WireGuard meshes (`LanVpnMesh`).
4. **Excluded upstream crate:** Sharbh excludes `librqbit` completely (zero Tauri/Web UI and zero `librqbit` library linkage) per [ADR-0016](../../adr/0016-blobs.md).

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,080` GitHub stars, release `v9.1.0`, pushed `2026-11-03`, SPDX `NOASSERTION` on GitHub API (`ikatson/rqbit`).
* **Egress savings:** Peer-to-peer LAN swarming avoids cloud object-storage egress fees and Git LFS quotas for large shared blobs, though Sharbh has not run a local throughput benchmark comparing `librqbit` vs `iroh-blobs`.
* **Build footprint:** Pure-Rust workspace compiles cleanly under Edition 2024 without external C++ BitTorrent libraries like `libtorrent-rasterbar`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Public `DHT` leak hazard:** Default BitTorrent configurations broadcast info-hashes to public `DHT` (`BEP 5`), risking metadata leaks for private team repositories if `BEP 27` guards fail.
* **Corporate firewall NAT issues:** Raw BitTorrent TCP/uTP ports are routinely blocked on enterprise networks unless routed over `iroh` QUIC relays or WireGuard meshes.
* **`mtorrent` `BEP 52` gap:** Older notes confused `mtorrent`'s roadmap for shipped support; `BEP 52` (BitTorrent v2) remains unimplemented in `mtorrent`, making it unsuitable for SHA-256 v2-only pointers.
* **SPDX metadata discrepancy:** `NOASSERTION` on GitHub API requires explicit `LICENSE` review during automated compliance audits rather than blind allowlisting.
* **Tauri/Web UI unnecessary inside ADE:** Sharbh consumes only the headless `librqbit` library crate, never the standalone desktop or Web UI.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pure-Rust `Edition 2024` `librqbit` (`v9.1.0`, `2,080` stars); eliminates Git LFS/S3 egress fees; selective/sequential downloads; `rust-tls` support; zero C++ `libtorrent` FFI. |
| **Weaknesses** | GitHub API reports `NOASSERTION` SPDX (needs manual `LICENSE` check); corporate firewalls block raw TCP/`uTP`; `mtorrent` lacks `BEP 52` v2. |
| **Opportunities** | Offloads large shared datasets and model weights onto LAN peers behind `BlobSwarm` paired with `iroh-blobs`. |
| **Threats** | Default public `DHT` (`BEP 5`) leaking private info-hashes if `BEP 27` guards fail; unverified `BEP 52` pointer assumptions. |

### Strategic Takeaways

* **SO:** Use `iroh-blobs 0.105.0` and `hub_download.rs` behind `BlobSwarm` ([ADR-0016](../../adr/0016-blobs.md)) inside `srx-collab`, exclude `librqbit 9.1.0`, and drop `mtorrent`.
* **WO:** Pair with a clean-room `BEP 52` v2 pointer validator and verify `Apache-2.0` `LICENSE` text inside `cargo-deny`.
* **ST:** Enforce `private=1` (`BEP 27`) and disable `DHT`, `PEX`, `LSD`, UPnP, and `WebSeeds` on every internal manifest.
* **WT:** Lock `BlobSwarm` to loopback under `AirgapLocal` and authenticated `iroh-blobs` / WireGuard under `LanVpnMesh`.

---

## Competitive Positioning and TCO

| Dimension | `librqbit` (`v9.1.0`) | Alternatives (`Git LFS`, S3/Cloud, C++ `libtorrent`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`Apache-2.0` crate); LAN P2P | Git LFS and S3 bill per GB egress | Zero LFS/S3 fees on team LANs |
| **Idle Footprint** | Headless crate inside `srx-collab` (`0 MB` solo) | `libtorrent` C++ FFI heavy | Lazy spawn on artifact sync |
| **Offline / Air-Gap** | Loopback/LAN only (`BEP 14` off in air-gap) | Cloud LFS/S3 require internet | `AirgapLocal` + `LanVpnMesh` |
| **Extensibility** | Selective regex fetch + streaming reads | LFS monolithic object fetch | `BlobSwarm` (`iroh-blobs` + opt-in `blob-bt`) |
| **Governance / License** | `Apache-2.0` (verify root `NOASSERTION`) | Proprietary LFS quota tiers | `Apache-2.0` core + `deny.toml` `librqbit` ban |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ML / Asset Team Lead** | Share multi-GB weights without LFS bills | S3 egress and LFS quotas scale painfully | Low behind `BlobSwarm` trait | Verified LAN peer swarming |
| **Privacy / SecOps Owner** | Keep internal hashes off public DHT | Default BitTorrent leaks to `BEP 5` | Low; enforced by `BEP 27` gate | `private=1` + `iroh-blobs` |
| **Build Engineer** | Avoid C++ `libtorrent` cross-builds | Complex FFI/Boost build toolchains | Zero; pure-Rust `Edition 2024` | Clean Cargo `rust-tls` build |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue peer injects fake swarm metadata | Authenticated `iroh-blobs` + piece hashes | Public torrent without signature |
| **Tampering** | Corrupted piece modifies downloaded weight | Cryptographic piece hash before `CAS` write | SHA-1 collision risk on v1 only |
| **Repudiation** | Unrecorded artifact download source | Log manifest hash and tier in `srx-audit.db` | External manual CLI pulls |
| **Information Disclosure** | Info-hash broadcast to public `DHT`/`PEX`/`LSD` | `BEP 27` `private=1` + hard-disabled flags | Misconfigured standalone `rqbit` |
| **Denial of Service** | Flooded peer connections saturate disk/NIC | Bounded peer/bandwidth caps + `EgressTier` | LAN link saturation on big pull |
| **Elevation of Privilege** | Path traversal inside torrent file names | Canonicalized path checks before disk write | Kernel symlink race if unsandboxed |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Public `DHT` leak of private manifest** | Critical | Low | Repo metadata exposure | `BEP 27` manifest validator | Block swarm start; require `private=1` |
| **Corporate firewall blocks TCP/`uTP`** | Medium | High | Transfer stalled | Peer connection timeout | Fall back to `iroh` QUIC relay |
| **Unimplemented `BEP 52` in `mtorrent`** | Medium | Medium | Broken v2 pointers | Dropped `mtorrent` dep | Use clean-room `BEP 52` validator |
| **SPDX `NOASSERTION` blocks `cargo-deny`** | Low | Medium | CI license gate | Automated audit alert | Verify `Apache-2.0` crate header |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust infrastructure teams and ML/asset groups who share multi-GB weights, datasets, or build blobs across LAN peers without Git LFS or S3 egress bills. |
| **Positioning & Messaging** | Pure-Rust `Edition 2024` BitTorrent engine (`librqbit` `v9.1.0`) that removes C++ `libtorrent-rasterbar` FFI and adds selective file fetch, `uTP`, and `rust-tls`. |
| **Distribution & Acquisition Channels** | `crates.io` (`librqbit`, `librqbit-core`, `librqbit-dht`, `mtorrent`), `ikatson/rqbit` GitHub (`2,087` stars, `v9.1.0`), Tauri desktop app, and HTTP/Web UI releases. |
| **Pricing, Packaging & Monetization** | Free open-source `Apache-2.0` Rust crates (`rqbit` GitHub API reports `NOASSERTION` due to license format); zero commercial SaaS tiers. |
| **Sales Motion & Adoption Loop** | Zero-sales OSS adoption: engineers embed headless `librqbit` or run the `rqbit` binary over LANs to bypass paid cloud object-storage and Git LFS quotas. |
| **Ecosystem, Partnerships & Moats** | Clean `Edition 2024` pure-Rust modularity (`rust-tls`, zero Boost/C++ cross-compile tax), in contrast with `mtorrent`'s BitTorrent v1-only scope. |
| **Retention, Expansion & Risks** | Default public `DHT` (`BEP 5`) info-hash leaks, firewall TCP/`uTP` blocks, `NOASSERTION` SPDX friction, and `mtorrent` missing `BEP 52` v2 pose deployment risks. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait attribution:** Exclude `librqbit 9.1.0` per [ADR-0016](../../adr/0016-blobs.md) Phase 0 audit. Use `iroh-blobs 0.105.0` (`tls-ring-ml-kem`) and `hub_download.rs` behind `srx-collab`'s `BlobSwarm` trait. Skip the Tauri/Web UI and drop `mtorrent`.
* **Permissive hedge and governance:** Run `cargo deny --features blob-iroh check` (`ring` + `rustls`, zero `aws-lc-rs`, zero `MPL-2.0`). Gate any future compliant BitTorrent peer-wire backend behind default-off `--features blob-bt`. Lock `BEP 27` `private=1` (`DHT`/`PEX`/`LSD`/UPnP/`WebSeeds` off) with a clean-room `BEP 52` codec.
* **Boundary messaging:** Default to `iroh-blobs` and HTTPS/`BEP 19` WebSeeds plus deterministic `.torrent` export. Re-evaluate BitTorrent peer-wire only when an engine passes every `ADR-0016` gate.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces paid Git LFS quotas and S3 egress bills with content-verified pure-Rust P2P swarming.
* Modern Rust 2024 `librqbit` (`v9.1.0`) provides clean library boundaries, selective file downloads, and `rust-tls` support.
* Eliminates C++ `libtorrent` FFI maintenance and cross-compilation pain.

### How Sharbh Outperforms or Uses It
* **`BlobSwarm` trait wrapper in `srx-collab` (`Disqualified` upstream, clean-room replacement per [ADR-0016](../../adr/0016-blobs.md)):** Defaults to `iroh-blobs 0.105.0` (private teams), `srx-sandbox::hub_download.rs` (HTTPS/`BEP 19` WebSeeds), and a clean-room `BEP 52` codec. Excludes `librqbit 9.1.0` after Phase 0 `deny.toml` and API failures; ships clean-room BitTorrent peer-wire behind default-off `--features blob-bt`. Drops `mtorrent`.
* **Mandatory `BEP 27` privacy gate:** Internal manifests always enforce `private=1`, hard-disabling public `DHT` (`BEP 5`), `PEX` (`BEP 11`), `LSD` (`BEP 14`), UPnP, and `WebSeeds` (`BEP 19`).
* **`Egress Tier` alignment:** Restricts `BlobSwarm` to loopback under `Airgap-Local` (`BEP 14` hard-disabled) and authenticated `iroh-blobs` or WireGuard meshes under `LanVpnMesh`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No public `DHT` broadcast of private repository info-hashes or metadata.
* No multi-gigabyte binary weights, videos, or datasets committed directly into Git history.
* No unverified `mtorrent` `BEP 52` assumptions inside Sharbh's pointer validator.

---

## Primary Sources

* [ikatson/rqbit GitHub repository](https://github.com/ikatson/rqbit)
* [ikatson/rqbit releases (v9.1.0)](https://github.com/ikatson/rqbit/releases)
* [librqbit crate on crates.io](https://crates.io/crates/librqbit)

---

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [Feature Matrix](../../features/matrix.md)
* [iroh Dossier](../iroh/README.md)
* [Design Directory Index](../README.md)
