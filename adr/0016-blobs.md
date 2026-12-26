# ADR-0016: Content-Verified Blob and Torrent Distribution

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-23`
* **Amends:** [ADR-0002](./0002-crdt.md), [ADR-0011](./0011-inference.md), [ADR-0014](./0014-platforms.md)
* **Scope:** Content-verified blob distribution (`srx-blob` inside `crates/srx-collab`), `iroh 1.7.0` + `iroh-blobs 0.105.0` default transport, `hub_download.rs` `BEP 52` WebSeed reuse, `.srx/blobs/<name>.toml` pointers, `librqbit 9.1.0` Phase 0 exclusion, and default-off `--features blob-bt` gate.

## Context

Sharbh distributes multi-GiB team datasets, build caches, and local LLM weights (`WeightCasStore`) without Git LFS quotas or cloud egress bills. [specs/collab.md](../specs/collab.md) originally proposed wrapping `librqbit 9.1.0` behind `BlobSwarm` in `crates/srx-collab` with `< 2048`-byte `.torrent` pointers in Git.

On `2026-12-23`, Phase 0 ran a live isolated Cargo, [deny.toml](../deny.toml), and upstream source audit comparing `iroh 1.7.0` + `iroh-blobs 0.105.0` against `librqbit 9.1.0`:

1. **`iroh 1.7.0` + `iroh-blobs 0.105.0` passed `deny.toml`:** Using `iroh` with `default-features = false, features = ["tls-ring-ml-kem", "fast-apple-datapath"]` and `iroh-blobs` with `default-features = false, features = ["fs-store", "rpc"]` resolves strictly onto `ring 0.17.14`, `rustls 0.23.49`, and `webpki-roots 1.0.12` (allowed by the existing `>= 0.26.11` exception). It pulls zero `aws-lc-rs`, zero `aws-lc-sys`, zero `openssl-sys`, zero `native-tls`, zero `MPL-2.0`, and zero `axum`.
2. **`librqbit 9.1.0` failed `deny.toml` and API security checks on six counts:**
   * Pulls banned `aws-lc-rs 1.20.0` and `aws-lc-sys 0.48.0` unconditionally via `librqbit-sha1-wrapper 9.1.0` and `reqwest 0.13.5`.
   * Pulls excluded `MPL-2.0` `option-ext 0.2.0` unconditionally via `librqbit-core 9.1.0 -> directories 6.0.0 -> dirs-sys 0.5.0`.
   * Pulls `axum 0.8.9` (`axum-extra 0.12.7`, `librqbit-dualstack-sockets 0.7.0`) and unexempted `Zlib` crates (`assert_cfg`, `const_panic`, `typewit`), and omits a `LICENSE` file in its crates.io tarball.
   * `SessionOptions::peer_filter` does not exist in `9.1.0`.
   * `TorrentStorage::on_piece_completed` logs `Err(e)` with `debug!` and still marks the piece complete and calls `transmit_haves()` (`src/torrent_state/live/mod.rs:850-853`).
   * `librqbit-tracker-comms 9.1.0` dials raw `reqwest::Client` and `UdpSocket` with zero post-DNS IP-class hook.

At the same time, `origin/main` already provides `crates/srx-collab` (`swarm.rs`, `store.rs`, `srx-collab.db`), `crates/srx-sandbox/src/hub_download.rs`, `srx-proxy`, `ssrf.rs`, `srx-sys::NativeCowClone`, and `KERNEL_V4_USER_VERSION = 4` (with `5` reserved by [ADR-0015](./0015-plugin.md)).

## Decision

Sharbh adopts the following architecture for `v0.3.0` blob and torrent distribution inside the frozen `38 + 3 + 0 + 3 = 44`-crate cap:

1. **Default private swarm transport (`blob-iroh`):** Use authenticated `iroh 1.7.0` + `iroh-blobs 0.105.0` (`tls-ring-ml-kem`, `fs-store`, `rpc`) behind `BlobSwarm` inside `crates/srx-collab`. Reuse the active `srx-collab` `iroh::Endpoint` with direct `HaveBlob(root)` control messages (`4 req/min/peer`) instead of Bloom filters or a second endpoint. Spawn lazy `srx-blob --mode iroh-private` only when no room endpoint holds the NodeID.
2. **HTTPS weights and allowlisted `BEP 19` WebSeeds:** Reuse `crates/srx-sandbox/src/hub_download.rs` and `srx-proxy` ([ADR-0014](./0014-platforms.md)). Extend that path with `BEP 52` `16 KiB` `SHA-256` Merkle range verification.
3. **First-party pure-Rust offline `.torrent` codec:** Implement `#![forbid(unsafe_code)]` `BEP 52` / hybrid `.torrent` parsing, path/alias validation (`MAX_PIECE_LENGTH = 16 MiB`, `piece_count <= 262_144`), and deterministic export in `crates/srx-collab/src/swarm.rs`. Fail closed with `BlobError::V2WirePeersUnsupported` when a pure-v2 external `.torrent` lacks `iroh` peers, allowlisted WebSeeds, or an enabled `blob-bt` backend.
4. **Exclude `librqbit 9.1.0`; gate BitTorrent peer-wire behind `--features blob-bt`:** `deny.toml` explicitly bans `librqbit`. Default-off `--features blob-bt` ships the clean-room `Apache-2.0` pure-Rust `BEP 52` engine (`crates/srx-collab/src/bt.rs`) with post-DNS IP-class dialers, `ut_metadata`, checked HTTP and `BEP 15` UDP trackers, multi-file fast-resume, and piece checks before `Have`.
5. **Canonical `.srx/blobs/<name>.toml` pointers:** Store `<= 4 KiB` TOML manifests (`schema_version = 1`) parsed with existing workspace `toml = "0.8"` (zero YAML crate, matching `.srx/plugins.toml`). Sign and verify `sshsig` over RFC 8785 `JCS` bytes excluding `sshsig` and advisory `hints`.
6. **Exit-before-verify promotion, `Cedar` `inv-12a..12d`, and zero kernel DB bump:** Reap `srx-blob` before `srxd` runs one cache-bypassed sequential verify pass, applies `chmod 0400`, and calls same-mount `rename()` (or `CMD_LLM_MODEL_IMPORT` `move_from_staging` on `<data_dir>/weights/`). Add `inv-12a..12d` in [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) (`AirgapLocal` blocks all principals; `Agent`/`Worker`/`Plugin` need `HEAD` + `SSHSIG` or `humanApproved`). Add `ResourcePriority::BackgroundIo = 0` in [broker.rs](../crates/srx-kernel/src/broker.rs) and persist file-tree metadata in `srx-collab.db` (`srx-kernel.db` stays at version `4`).

## Consequences

### Positive

* Preserves `deny.toml` compliance (`ring` + `rustls`, zero `aws-lc-rs`, zero `MPL-2.0`, zero `axum`) and keeps `rustls`/`iroh` out of `srxd`.
* Eliminates open-FD TOCTOU on `0400` CAS blobs and removes `srx-blob` page-cache eviction of local LLMs on `16 GiB` laptops.
* Reuses existing `srx-collab`, `srx-collab.db`, `hub_download.rs`, `ssrf.rs`, `srx-proxy`, `cas_pins`, `toml = "0.8"`, and `srx-sys::NativeCowClone`.
* Avoids schema version collisions with [ADR-0015](./0015-plugin.md) (`KERNEL_SCHEMA_VERSION = 5`) and `Cedar` collisions with PQC (`inv-10*`) and plugins (`inv-11*`).

### Trade-offs and Mitigations

* **No live public BitTorrent swarm leeching in default `v0.3.0`:** Mitigated by `iroh-blobs` for team swarms, `hub_download.rs` for HTTPS/`BEP 19` WebSeeds, and deterministic `.torrent` export for external CI/NAS seedboxes.
* **`BEP 9` omits `piece layers` on `magnet:` URIs:** Mitigated by companion `.torrent` blobs keyed by `torrent_meta_blake3` and explicit `V2WirePeersUnsupported` errors.
* **No incremental linear `SHA-256` on out-of-order pieces:** Mitigated by one bounded, off-loop, cache-bypassed sequential pass in `srxd` after `srx-blob` exits.
* **Divergence from `AGENTS.md` §3 YAML preference for data ledgers:** Security-critical runtime manifests (`.srx/config.toml`, `.srx/plugins.toml`, `.srx/blobs/*.toml`) use strict `toml = "0.8"` to keep `srx-kernel` YAML-free (`FF-002`, `FF-126`).

## First-Party Library and Fork Path

* Wrap `iroh` and `iroh-blobs` behind `BlobSwarm` in `crates/srx-collab`.
* Keep the `BEP 52` bencode codec, path sanitizer, and deterministic exporter strictly first-party (`Apache-2.0`, `#![forbid(unsafe_code)]`) in `crates/srx-collab/src/swarm.rs` and `bencode.rs`.
* If `iroh-blobs` introduces incompatible licensing or runtime regressions, fork the last permissive tag under `MIT`/`Apache-2.0` attribution or implement a clean-room `BLAKE3`-over-QUIC stream transport behind `BlobSwarm`.

## Future Enhancements

Sharbh now implements default-off `--features blob-bt`, headless `srx-blob --anchor`, `[collab.blob] anchor_peers`, deployment profiles, and private-import warnings. It also implements multi-file safetensors CAS indexing, `to_model` bundle staging, and the Windows AppContainer/WFP policy engine (`crates/srx-sandbox-sys/src/wfp.rs`). One item remains:

* Verify live Win32 `CreateAppContainerProfile` and `FwpmEngineOpen0` attachment on a Windows CI runner before `LocalSandboxProvider` upgrades from `EgressEnforcement::BestEffort` to `EgressEnforcement::Strict`.

## Alternatives Rejected

* **Link `librqbit 9.1.0` in default builds:** Rejected because Phase 0 proved it violates `deny.toml` (`aws-lc-rs`, `MPL-2.0` `option-ext`, `axum`, missing `LICENSE`) and lacks safe piece rejection and IP filtering.
* **Immediate vendored fork of `librqbit 9.1.0`:** Rejected because stripping `axum`, replacing `aws-lc-rs`/`directories`, and patching peer/tracker hooks creates immediate fork debt before proving demand beyond `iroh-blobs` + WebSeeds.
* **Clean-room BitTorrent wire engine in `v0.3.0`:** Deferred to Phase 5 because hardening a full peer-wire, choking, and tracker stack would delay `v0.3.0` while `iroh-blobs` + `hub_download.rs` cover core workflows.
* **External BitTorrent client as primary runtime:** Rejected because external binaries do not honor Sharbh's `Cedar`, `EgressTier`, SSRF, `F_NOCACHE`, or `ResourceLeaseBroker` contracts.
* **`.srx/blobs/<name>.yaml` pointer files:** Rejected because Sharbh ships no YAML crate, `serde_yaml` is archived, and `FF-002`/`FF-126` forbid YAML parsers in `srx-kernel`.
* **45th runtime crate (`srx-swarm`):** Rejected to preserve the frozen `38 + 3 + 0 + 3 = 44`-crate workspace cap.

## Exit Trigger

Re-open this ADR and evaluate a replacement for `bt.rs` or `iroh-blobs` when any of these conditions occurs:

1. An upstream `librqbit` or alternative permissive BitTorrent crate passes `cargo deny --features blob-bt check` with zero banned crates, provides a post-DNS IP-class dialer for HTTP/UDP trackers and peers, and rejects corrupt pieces before `Have` broadcast.
2. Two or more production team workflows require live public BitTorrent peer-wire leeching without HTTPS WebSeeds or `iroh` peers.
3. `iroh` or `iroh-blobs` changes away from the cargo license allowlist, drops `tls-ring-ml-kem` (`ring`), or introduces an unpatched critical CVE without a release within `14` days.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`rfc:9000`](https://www.rfc-editor.org/rfc/rfc9000) | `adopt` | [transport](../research/transport.md) | QUIC multiplexing and TLS 1.3 encryption ground `iroh-blobs` verified peer transfers. |
| [`rfc:9162`](https://www.rfc-editor.org/rfc/rfc9162) | `adopt` | [security](../research/security.md) | Merkle tree log structures motivate verifiable chunk hashing and tamper-evident blob receipts. |
| [`cs/0603074`](https://arxiv.org/abs/cs/0603074) | `adopt` | [transport](../research/transport.md) | Peer-to-peer NAT traversal informs direct `iroh` blob peering without public tracker leaks. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar policies gate egress tiers, WebSeed hosts, and non-seeding leech rules. |

## Cross-References

* [Blob and Torrent Distribution Design](../design/blobs.md)
* [ADR-0002: CRDT Engine](./0002-crdt.md)
* [ADR-0011: Local-First Hybrid LLM Inference](./0011-inference.md)
* [ADR-0014: Dedicated Platforms and Signed Hub](./0014-platforms.md)
* [ADR-0015: Unified Plugin Ecosystem](./0015-plugin.md)
* [Normative Collaboration Specification](../specs/collab.md)
* [`rqbit` and `mtorrent` Dossier](../dossiers/rqbit-mtorrent/README.md)
