# Content-Verified Blob and Torrent Distribution for Sharbh (`srx-blob`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9
* **Cross-References:** [ADR-0016: Content-Verified Blob and Torrent Distribution](../adr/0016-blobs.md) | [ADR-0011: Local-First Hybrid LLM Inference](../adr/0011-inference.md) | [ADR-0014: Dedicated Platforms and Signed Hub](../adr/0014-platforms.md) | [ADR-0015: Unified Plugin Ecosystem](../adr/0015-plugin.md) | [Design Index](./README.md)

---

## Overview

Sharbh distributes multi-GiB developer artifacts without Git LFS quotas or cloud egress bills. Artifacts include team datasets, build caches, media assets, and local LLM weights (`WeightCasStore`). This design defines the content-verified distribution subsystem inside existing `crates/srx-collab` for release `v0.3.0`.

Sharbh uses three default components behind one `BlobSwarm` trait:

1. Private team swarms transfer bytes over authenticated `iroh` (`1.7.0`) and `iroh-blobs` (`0.105.0`). That transport uses `BLAKE3` streams over QUIC with `tls-ring-ml-kem`.
2. Verified HTTPS weights, datasets, and allowlisted `BEP 19` WebSeeds reuse `crates/srx-sandbox/src/hub_download.rs` and `srx-proxy` ([ADR-0014](../adr/0014-platforms.md)). Sharbh extends that path with `BEP 52` `16 KiB` `SHA-256` Merkle checks.
3. Offline `.torrent` `Interop` uses a first-party pure-Rust `BEP 52` codec inside `crates/srx-collab/src/swarm.rs`. Teams import and export standard `.torrent` files for external CI or NAS seedboxes.

Phase 0 tested `librqbit 9.1.0` against [deny.toml](../deny.toml) and upstream source code. `librqbit 9.1.0` failed six license, crypto, and security gates. Sharbh excludes `librqbit 9.1.0` per [ADR-0016](../adr/0016-blobs.md). Future native BitTorrent peer-wire support stays behind default-off `--features blob-bt`.

All peer network parsing and multi-GiB writes run inside a lazy binary `srx-blob` under `crates/srx-collab`. This preserves the frozen `38 + 3 + 0 + 3 = 44`-crate workspace cap. It also keeps `rustls`, `iroh`, and BitTorrent code out of `srxd`. Git stores only `<= 4 KiB` canonical TOML pointer manifests (`.srx/blobs/<name>.toml`).

---

## The Problem

Six defects block content-verified blob and torrent distribution in Sharbh today:

1. **False `BEP 52` and `< 2 KiB` assumptions in the old spec:** [specs/collab.md](../specs/collab.md) assumes `librqbit 9.1.0` ships native `BEP 52` peer-wire support. It also caps `.srx/blobs/<name>.torrent` in Git at `2048` bytes. In reality, hybrid v1+v2 torrents store `SHA-1` pieces inside `info` and exceed `2048` bytes for multi-GiB files. `BEP 9` (`ut_metadata`) carries only `info` and omits `BEP 52` `piece layers`.
2. **Failed `librqbit 9.1.0` Phase 0 audit:** Live Cargo checks show `librqbit 9.1.0` pulls banned `aws-lc-rs`, `aws-lc-sys`, `MPL-2.0` `option-ext`, and `axum`. It also omits `SessionOptions::peer_filter` and ignores errors from `TorrentStorage::on_piece_completed`.
3. **Default-permit `Cedar` policy and untrusted repository risk:** [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) ends with `permit(principal, action, resource);`. Existing `inv-5a-airgap-forbid-egress` omits `Srx::User` and `Srx::Peer`. New blob actions fail open unless wired into every applicable `forbid` rule.
4. **OS sandbox gaps and SSRF exposure:** macOS Seatbelt ([sbpl.rs](../crates/srx-sandbox-sys/src/sbpl.rs)) grants write access to `worktree_root` and emits blanket `(allow network-outbound)`. Linux Landlock ([process.rs](../crates/srx-sandbox-sys/src/process.rs)) filters TCP only. [ssrf.rs](../crates/srx-sandbox/src/ssrf.rs) blocks `100.64.0.0/10` and `fc00::/7` even under `LanVpnMesh`.
5. **POSIX open-FD TOCTOU and `16 GiB` page-cache pressure:** A live writable FD held by a seeder survives `chmod 0400` and `rename()`. `KernelStore::promote_aged_batch` ([kernel_db.rs](../crates/srx-store/src/kernel_db.rs)) promotes aged `Batch` leases after `30 s`. Random multi-GiB writes fill OS unified-memory cache and trigger `CRITICAL_AVAILABLE_BYTES` (`1536 MiB`, [broker.rs](../crates/srx-kernel/src/broker.rs)).
6. **Namespace and schema drift:** `CapFlags::SWARM_V1` (`1 << 16`) belongs to multi-agent swarms, and `CapFlags::PLUGIN_V1` (`1 << 18`) belongs to plugins ([version.rs](../crates/srx-proto/src/version.rs)). `baseline.cedar` already uses `inv-10*` for PQC and `inv-11*` for plugins. `srx-kernel.db` is at `KERNEL_V4_USER_VERSION = 4`, and [ADR-0015](../adr/0015-plugin.md) reserves version `5`.

---

## Goals

* **Canonical TOML pointers in Git:** Commit only `<= 4 KiB` TOML manifests (`.srx/blobs/<name>.toml`, `schema_version = 1`). Match `.srx/config.toml` and `.srx/plugins.toml`. Reuse workspace `toml = "0.8"` with zero YAML crate (`FF-002`, `FF-126`). Sign canonical RFC 8785 `JCS` bytes with `SSHSIG`.
* **Default `iroh-blobs` plus `hub_download.rs`:** Ship authenticated `iroh 1.7.0` and `iroh-blobs 0.105.0` for private team swarms (`blob-iroh`). Reuse `crates/srx-sandbox/src/hub_download.rs` and `srx-proxy` for verified HTTPS weights and allowlisted `BEP 19` WebSeeds.
* **Pure-Rust offline `BEP 52` codec:** Parse, validate, and export `BEP 52` and hybrid `.torrent` files in `crates/srx-collab/src/swarm.rs`. Reject pure-v2 external peer-only manifests with `BlobError::V2WirePeersUnsupported` when no `iroh` peer or allowlisted WebSeed exists.
* **Fail-closed `Cedar` policy:** Add `FetchBlob` and `SeedBlob` to [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema). Add `inv-12a` through `inv-12d` to [baseline.cedar](../crates/srx-policy/policies/baseline.cedar). Block all principals under `AirgapLocal` and restrict non-human principals to trusted `HEAD` pointers or human approvals.
* **Exit-before-verify promotion:** Confine `srx-blob` writes to flat numeric slots under `<data_dir>/blobs/.staging/<nonce>/<file_idx>.part`. Reap `srx-blob` before `srxd` runs one cache-bypassed sequential verify pass, applies `chmod 0400`, and calls atomic `rename()`.
* **`16 GiB` laptop stability and `0 MiB` idle RSS:** Keep `srx-blob` absent when idle. Add `ResourcePriority::BackgroundIo = 0` in [broker.rs](../crates/srx-kernel/src/broker.rs) with zero `srx-kernel.db` schema bump. Target `0` OOM or Jetsam kills during `cargo check` and local LLM runs.
* **Single-word CLI and audit telemetry:** Ship `srx blob import|export|fetch|seed|status|stop|explain`. Propagate `EXT_TAG_TRACE_CTX` (`0x0001`). Record privacy counters in `srx-audit.db` (`ext_jcs`) with `AuditCategory::BlobTransfer` and strip tracker URL secrets before logs.

---

## Non-Goals

* **No consumer BitTorrent GUI client:** Sharbh does not replace Transmission or qBittorrent on desktop, web, mobile, or TV.
* **No `librqbit 9.1.0` linkage:** Sharbh excludes `librqbit 9.1.0` from default and feature builds per [ADR-0016](../adr/0016-blobs.md).
* **No clean-room BitTorrent wire engine in `v0.3.0`:** A native `Apache-2.0` `BEP 52` peer-wire engine stays a gated Phase 5 option behind `--features blob-bt`.
* **No multi-KiB `.torrent` files or binary weights in Git:** `.git/objects` never stores binary blobs or large piece arrays.
* **No autonomous agent fetches of arbitrary magnets or trackers:** AI agents never dial unverified `magnet:` URIs or untrusted repository trackers.
* **No 45th runtime crate:** `srx-blob` compiles as a feature-gated `[[bin]]` inside `crates/srx-collab`.
* **No silent public seeding on laptops:** Future public BitTorrent transfers default to leech-then-stop unless the user passes `--seed`.

---

## Phase 0 Empirical Feasibility Gate Results

Phase 0 executed in an isolated Cargo crate outside the workspace on `2026-12-23`. It evaluated crates against `origin/main:deny.toml` and inspected upstream source code. Both earlier open questions are now closed.

| Candidate | Feature Set | `deny.toml` Result | Technical Hook Result | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| `iroh 1.7.0` + `iroh-blobs 0.105.0` | `iroh`: `default-features = false`, `["tls-ring-ml-kem", "fast-apple-datapath"]`; `iroh-blobs`: `default-features = false`, `["fs-store", "rpc"]` | **PASS.** Uses `ring 0.17.14`, `rustls 0.23.49`, and `webpki-roots 1.0.12` (allowed by existing exception `>= 0.26.11`). Zero `aws-lc-rs`, `aws-lc-sys`, `openssl-sys`, `native-tls`, `MPL-2.0`, or `axum`. | Authenticated QUIC NodeID peers and verified `BLAKE3` streams match Sharbh room trust. | **Selected default** (`blob-iroh`) |
| `librqbit 9.1.0` | `default-features = false`, `["rust-tls"]` | **FAIL.** Unconditionally pulls `aws-lc-rs 1.20.0`, `aws-lc-sys 0.48.0`, `MPL-2.0` `option-ext 0.2.0`, `axum 0.8.9`, and unexempted `Zlib` crates (`assert_cfg`, `const_panic`, `typewit`). Omits a `LICENSE` file in its crates.io tarball. | **FAIL.** `SessionOptions::peer_filter` does not exist. `on_piece_completed` logs `Err(e)` with `debug!` and still calls `transmit_haves()` (`src/torrent_state/live/mod.rs:850-853`). `librqbit-tracker-comms 9.1.0` uses raw `reqwest::Client` and `UdpSocket` with zero post-DNS IP-class hook. | **Excluded** ([ADR-0016](../adr/0016-blobs.md)) |
| Pointer manifest parser | Workspace `toml = "0.8"` | **PASS.** Already in workspace dependency graph with zero new crate. | Parses `.srx/blobs/<name>.toml` in `srxd`, `srx`, and `srx-collab`. Rejects floats, datetimes, duplicates, and unknown fields. | **Selected** (replaces YAML) |

---

## Critical User Journeys (CUJs)

### CUJ 1: Private Team Dataset Swarm over `LanVpnMesh`

* **Given:** Alice and Bob share a private repository under `EgressTier::LanVpnMesh`. Alice ran `srx blob import ./dataset/ --private`, committed `.srx/blobs/eval-corpus.toml` (`<= 4 KiB`, `SSHSIG`-signed), and holds the blobs in her local CAS.
* **When:** Bob pulls Git, checks out the commit, and runs `srx blob fetch eval-corpus` (or an agent fetches the `SSHSIG`-verified `HEAD` pointer).
* **Then:**
  * Bob's `srxd` parses `.srx/blobs/eval-corpus.toml` with `toml = "0.8"`. It verifies `SSHSIG` over RFC 8785 `JCS` bytes and confirms `Cedar` `FetchBlob` approval.
  * Running `srx-collab` peers exchange pinned `HashSeq` root digests via direct `HaveBlob(root)` messages on the room control stream (rate-limited to `4 req/min/peer`).
  * If Alice runs a room session, `srx-collab` serves read-only `0400` CAS FDs on its active `iroh` endpoint. Otherwise, Alice's `srxd` spawns lazy `srx-blob --mode iroh-private --seed-oneshot` and reaps it after transfer or `300 s` idle.
  * Bob's sandboxed `srx-blob` writes flat staging slots with `F_NOCACHE` and exits at `100%`.
  * Bob's `srxd` verifies `BLAKE3` and `BEP 52` `SHA-256` roots in one cache-bypassed pass, applies `chmod 0400`, and moves files into CAS via `rename()`.
  * Bob checks out the dataset via `srx-sys::NativeCowClone` (`1x` SSD footprint). `srx-audit.db` records zero DHT, PEX, and LSD packets.

### CUJ 2: Verified HTTPS Weight Pull into `WeightCasStore` (`InternetRelay`)

* **Given:** A developer runs on a `16 GiB` laptop under `EgressTier::InternetRelay`. The developer obtains a signed `.srx/blobs/<name>.toml` pointer or allowlisted HTTPS/`BEP 19` WebSeed URL for a `3B Q4` `.gguf` weight.
* **When:** The developer runs `srx blob fetch <pointer-or-url> --to-model` and approves the `srx_proto::ApprovalReceipt` size and host disclosure.
* **Then:**
  * `srxd` checks `BlobFetchBytesCap` (`16 GiB` default), `WeightCasStore` quota (`16 GiB` default), free disk headroom (`total_bytes + 4 GiB`), and `estimate_model_mib(total_bytes)` before download starts.
  * `srxd` acquires a `ResourcePriority::BackgroundIo` lease and downloads chunks via `crates/srx-sandbox/src/hub_download.rs` through `srx-proxy` with `4 MiB` chunks and DNS SSRF pinning.
  * When `BEP 52` piece layers exist, Sharbh verifies each `16 KiB` block against the `SHA-256` Merkle tree during staging.
  * After download exits, `srxd` runs one bounded, cache-bypassed sequential pass to compute `file_sha256`, applies `chmod 0400`, and calls `CMD_LLM_MODEL_IMPORT` with `move_from_staging` on the unified platform data root (`<data_dir>/weights/`).

### CUJ 3: Multi-GiB Transfer Coexisting with `cargo check` and Local LLM on `16 GiB` Hardware

* **Given:** A `3B Q4` model stays resident on a `16 GiB` laptop while `srx-blob` fetches a `4 GiB` dataset at `Nominal` pressure for `45 s`.
* **When:** The developer starts `cargo check` (`OSC 133` build start) and free memory drops through `Elevated` to `Critical` (`1536 MiB`).
* **Then:**
  * Because the blob lease uses `ResourcePriority::BackgroundIo = 0`, `promote_aged_batch` never promotes it after `30 s`.
  * `F_NOCACHE` (macOS) or `sync_file_range` + `POSIX_FADV_DONTNEED` (Linux) keeps staging writes out of unified-memory page cache.
  * At `Elevated` pressure, `srxd` throttles `srx-blob` I/O (`IOPOL_THROTTLE` / `IOPRIO_CLASS_IDLE`) and caps peer concurrency.
  * At `Critical` pressure, `KernelStore::update_pressure` revokes `BackgroundIo` leases first. `srx-blob` flushes fast-resume state under `$XDG_CACHE_HOME/srx/swarm/` and exits within `2 s` (`<= 5 s` hard reap). `cargo check` and the local LLM survive with `0` OOM or Jetsam kills.

### CUJ 4: Untrusted Cloned Repository and AI Agent Prompt-Injection Defense

* **Given:** A developer clones an untrusted repository (`TrustRank::RepoUnverified`). The repository commits `.srx/blobs/exfil.toml` pointing to `https://attacker.example/announce?token=leak` and a `100 GiB` size.
* **When:** An AI agent tries `FetchBlob` on `.srx/blobs/exfil.toml` or an arbitrary `magnet:` URI, or the operator switches to `EgressTier::AirgapLocal`.
* **Then:**
  * `inv-12b-blob-nonhuman-trust` forbids `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin` from `FetchBlob` unless the pointer is committed at `HEAD` and `SSHSIG`-verified (`pinnedAllowlistMatch`) or human-approved (`humanApproved`). It forbids `SeedBlob` unconditionally for those principals.
  * Even after human approval of the content root, `srxd` strips untrusted advisory `hints` unless allowlisted in `UserGlobal` or `OrgMdm` config.
  * `srxd` rejects `100 GiB` against `BlobFetchBytesCap` (`16 GiB`). `srx-sandbox::ssrf` drops redirects to `127.0.0.1`, `169.254.169.254`, or RFC 1918 addresses under `InternetRelay`.
  * Under `EgressTier::AirgapLocal`, `inv-12a-blob-airgap-forbid` blocks `FetchBlob` and `SeedBlob` for every principal, including `Srx::User` and `Srx::Peer`.

### CUJ 5: Offline `.torrent` Interoperability and Pure-v2 Fail-Closed Handling

* **Given:** A team exports a Sharbh artifact for an external CI or NAS BitTorrent seedbox. Or a user imports a pure-v2 (`btmh`-only, no `btih`) `.torrent` file with no `iroh` peers or allowlisted WebSeeds.
* **When:** The user runs `srx blob export eval-corpus --out ./eval.torrent` or `srx blob fetch ./pure-v2.torrent`.
* **Then:**
  * `srx blob export` loads the companion `.torrent` blob (`torrent_meta_blake3`) or builds a deterministic `BEP 52` / hybrid `.torrent` from `srx-collab.db` file-tree metadata and `0400` CAS files, with `private=1` intact.
  * `srx blob fetch ./pure-v2.torrent` validates the bencode file offline. It sees zero `iroh` peers, zero allowlisted WebSeeds, and default-off `blob-bt`, then fails closed with `BlobError::V2WirePeersUnsupported`.

---

## Technical Plan (Architecture)

### 1. Component Topology and Process Isolation

Sharbh preserves the frozen `38 + 3 + 0 + 3 = 44`-crate workspace cap. It adds one feature-gated binary target `srx-blob` (`[[bin]] name = "srx-blob"`, `required-features = ["blob-iroh"]`) inside existing `crates/srx-collab` (`v0.3.0`). Feature flags split trust domains:

* `blob-iroh` (default in `v0.3.0` `srx-collab`): `iroh 1.7.0`, `iroh-blobs 0.105.0`, `--mode iroh-private`, quarantine key `WORKER_ID_BLOB_IROH_BYTES`.
* `blob-bt` (default-off, Phase 5): future compliant BitTorrent peer-wire engine, `--mode bt-public`, quarantine key `WORKER_ID_BLOB_BT_BYTES`.
* `blob-swarm`: convenience feature enabling `blob-iroh` and `blob-bt`.

```mermaid
flowchart TD
    Cli["srx CLI / TUI / GUI (srx blob ... / srx model import)"] -->|"ClientPlane 0x0A10..0x0A16 + EXT_TAG_TRACE_CTX"| Srxd["srxd Kernel (Zero rustls / iroh / BitTorrent)"]
    Srxd --> Policy["Cedar PolicyGate (FetchBlob / SeedBlob, inv-12a..12d)"]
    Srxd --> Broker["ResourceLeaseBroker (BackgroundIo = 0)"]
    Srxd --> Store["srx-kernel.db (v4, cas_pins) + srx-collab.db + srx-audit.db"]
    Srxd -->|"HTTPS / BEP 19 WebSeed"| HubDl["srx-sandbox hub_download.rs + srx-proxy"]
    Srxd -->|"Spawn + JailPlan + WorkerPipe 0x0A17..0x0A1A"| Worker["srx-blob [[bin]] inside srx-sandbox (0 MiB Idle)"]
    Collab["srx-collab Room Endpoint (Direct HaveBlob + 0400 CAS FDs)"] -->|"Authenticated QUIC"| IrohNet["Private Team Peers"]
    Worker -->|"--mode iroh-private"| IrohNet
    Worker -->|"--mode bt-public (Phase 5, default-off)"| BtNet["Future Compliant BEP 52 Engine"]
    HubDl -->|"F_NOCACHE Write Only"| Stage["Same-Mount Staging (.staging/nonce/idx.part)"]
    Worker -->|"F_NOCACHE Write Only"| Stage
    Worker -->|"Exit + Reap Before Verify"| Srxd
    Srxd -->|"Single Cache-Bypassed Verify + chmod 0400 + rename"| GenCas["Platform Data Root (data_dir/blobs/)"]
    Srxd -->|"CMD_LLM_MODEL_IMPORT (0x031A) Same-Mount Move"| WeightCas["WeightCasStore (data_dir/weights/)"]
    GenCas -->|"srx-sys NativeCowClone"| Workspace["Workspace Checkout (1x SSD Footprint)"]
```

* `srxd` contains zero `rustls`, `iroh`, or BitTorrent crates.
* When `srx-collab` already runs a room session, `srx-collab` owns the single host `iroh::Endpoint` and serves read-only `0400` CAS FDs directly.
* `srxd` spawns `srx-blob --mode iroh-private` lazily only when no active `srx-collab` endpoint owns the NodeID. When idle, `srx-blob` does not run (`0 MiB` RSS).

### 2. Canonical Git Pointer Manifest (`.srx/blobs/<name>.toml`)

Repositories commit only diffable, `<= 4096`-byte TOML pointer manifests under `.srx/blobs/<name>.toml`:

```toml
schema_version = 1
name = "eval-corpus"
private = true
total_bytes = 4294967296
piece_length = 1048576
file_count = 12
artifact_kind = "dataset" # dataset | model_gguf | cache | archive
torrent_meta_blake3 = "6b86b273ff34fce19d6b804eff5a3f5747ada4eaa22f1d49c01e52ddb7875b4b"
sshsig = "-----BEGIN SSH SIGNATURE-----\n...\n-----END SSH SIGNATURE-----"

[digests]
btmh_sha256 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
iroh_blake3 = "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
btih_sha1 = "da39a3ee5e6b4b0d3255bfef95601890afd80709" # optional hybrid v1 interop

[hints] # advisory only; stripped unless UserGlobal/OrgMdm allowlisted or human-confirmed
trackers = []
webseeds = []
```

Pointer invariants:

* **Zero YAML dependency:** `.srx/blobs/*.toml` reuses workspace `toml = "0.8"` across `srxd`, `srx` CLI, and `srx-collab`. This aligns with `.srx/plugins.toml` ([ADR-0015](../adr/0015-plugin.md)) and keeps `FF-002`/`FF-126` intact.
* **Note on `AGENTS.md` §3:** Sharbh prefers YAML for general data ledgers, while security-critical runtime manifests (`.srx/config.toml`, `.srx/plugins.toml`, `.srx/blobs/*.toml`) use strict TOML.
* **Strict parsing rules:** Reject files `> 4096` bytes, floats, datetimes, duplicate keys, unknown fields (`#[serde(deny_unknown_fields)]`), and `schema_version > 1`.
* **No policy authority in Git:** Pointer files omit `EgressTier` and seeding policy. `private = true` tightens privacy only; `private = false` never opens public discovery under `AirgapLocal` or `LanVpnMesh`.
* **Canonical `SSHSIG` input:** Before sign or verify, Sharbh serializes the parsed manifest (excluding `sshsig` and advisory `hints`) into RFC 8785 `JCS` JSON bytes using the existing pure-Rust serializer.
* **Offline metadata resolution:** Full `.torrent` files and `BEP 52` `piece layers` live in a companion CAS blob keyed by `torrent_meta_blake3`.

### 3. Transport Routing, `BEP 52` Bounds, and Exit-Before-Verify Promotion

Sharbh extends the existing `BlobSwarm` trait in `crates/srx-collab/src/lib.rs` with async `iroh-blobs` and offline codec methods while keeping synchronous helper checks compatible with `LocalBlobSwarm`.

#### Transport Selection
* **Private team swarms (`private = true`):** Route over authenticated `iroh 1.7.0` and `iroh-blobs 0.105.0` (`tls-ring-ml-kem`, Ed25519 NodeID auth, blind-TLS `srx-relay` TCP/443 fallback under `LanVpnMesh` and `InternetRelay`).
* **HTTPS weights, datasets, and allowlisted `BEP 19` WebSeeds:** Route through `crates/srx-sandbox/src/hub_download.rs` and `srx-proxy` (`4 MiB` chunks, DNS SSRF pin, `<= 5` redirects, cross-origin `Authorization` strip). When `piece layers` exist, verify `16 KiB` `SHA-256` Merkle blocks per range.
* **Offline `.torrent` `Interop`:** Always enabled via first-party pure-Rust `BEP 52` bencode parser and deterministic exporter in `crates/srx-collab/src/swarm.rs`.
* **Pure-v2 and `magnet:` honesty bounds:**
  * `BEP 9` (`ut_metadata`) omits `piece layers`. Public `magnet:` URIs cannot perform incremental per-piece `BEP 52` checks and lack authoritative pre-spawn size.
  * Out-of-order BitTorrent pieces cannot update sequential linear `SHA-256`. Sharbh computes linear `file_sha256` strictly during `srxd`'s zero-network sequential promotion pass.
  * Without an `iroh` peer, allowlisted `BEP 19` WebSeed, or enabled Phase 5 `--features blob-bt` backend, pure-v2 external `.torrent` files fail closed with `BlobError::V2WirePeersUnsupported`.

#### Flat Staging and Exit-Before-Verify Two-Stage Commit
1. **Flat opaque staging:** Write all payloads strictly to `<data_dir>/blobs/.staging/<nonce>/<file_idx>.part` on the unified platform data mount. Validate untrusted `.torrent` relative paths in memory (canonical UTF-8, zero `..`, zero absolute paths, zero Windows reserved names or trailing dots/spaces, zero NTFS ADS `:`, APFS/NTFS case and Unicode NFC/NFD collision checks, `BEP 47` symlink and exec-bit strip). Never pass untrusted paths to `open()` or `mkdir()`.
2. **Exit-before-verify contract:** On completion, `srx-blob` flushes staging, emits `CMD_BLOB_WORKER_PROGRESS(Staged)` over `stdout`, and **exits before promotion** (even if the user passed `--seed`). `srxd` reaps the child PID so zero writable FDs survive.
3. **One bounded off-loop verification pass:** `srxd` verifies staged files sequentially in a zero-network context with `F_NOCACHE` (macOS) or `POSIX_FADV_DONTNEED` (Linux). It computes `BEP 52` `SHA-256` Merkle root, `BLAKE3` root, and (for `model_gguf`) linear `file_sha256`. Any mismatch aborts with `BlobError::PointerEquivocation`.
4. **Atomic promotion and read-only re-seed:** `srxd` applies `chmod 0400` and calls same-mount `rename()` into `<data_dir>/blobs/<algo>/<digest_hex>`. For `artifact_kind == model_gguf`, `srxd` invokes `CMD_LLM_MODEL_IMPORT` (`0x031A`) with `move_from_staging` into `<data_dir>/weights/`. If the user passed `--seed`, `srxd` spawns a **fresh read-only seeder** against `0400` CAS FDs.
5. **File-tree index and CoW checkout:** Persist `(manifest_root, file_idx, rel_path, byte_len, cas_digest)` in existing `srx-collab.db` (`crates/srx-collab/src/store.rs`). Reuse `cas_pins` in `srx-kernel.db`. Workspace materialization calls `srx-sys::NativeCowClone` directly (`clonefile` -> `0400` hardlink -> cross-mount copy, zero `mmap` refcount DB table).

### 4. Security, `Cedar` Policy, OS Sandbox, and SSRF Reuse

#### Egress Tier Discovery Matrix

| `EgressTier` | `srx-blob` Spawn | `iroh-blobs` | `BEP 5` DHT / `BEP 11` PEX | `BEP 14` LSD | UPnP / `BEP 19` WebSeeds | Allowed Peer/Tracker IPs |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `AirgapLocal` | Denied (zero worker) | Disabled (local CAS read/export only) | Hard-disabled | Hard-disabled | Hard-disabled | None (fail closed) |
| `LanVpnMesh` | Allowed (`private = true` only) | Authenticated room peers | Hard-disabled | Hard-disabled | Hard-disabled | RFC 1918, ULA (`fc00::/7`), CGNAT (`100.64.0.0/10`), user-global VPN CIDRs |
| `InternetRelay` | Allowed | Authenticated room peers | Phase 5 public only (`private = false` + gate) | Hard-disabled | UPnP off; WebSeeds only if allowlisted | Public unicast only (block loopback, link-local, RFC 1918, ULA, multicast) |

#### `Cedar` Schema and Baseline Invariants (`inv-12a..12d`)
Extend [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema) with `FetchBlob` and `SeedBlob` actions plus two `SecurityContext` booleans: `blobIsPublic: Bool` and `blobPointerPath: Bool`. Add `is_blob_pointer_path` in `crates/srx-policy/src/paths.rs`. Reuse existing `pinnedAllowlistMatch`, `humanApproved`, `declassified`, and `sourceTrustRank`.

* Wire `FetchBlob` and `SeedBlob` into existing `forbid` rules (`inv-3`, `inv-4`, `inv-9`, `inv-9b-plan-explore-write-tools`, `inv-9b-plan-explore-egress`, `inv-9b-plan-explore-secret`) and `permit` advice rule `inv-5-egress-require-approval`.
* Exempt authenticated room `SeedBlob` from `inv-8-peer-biometric-required` while keeping biometric checks on interactive human prompts.
* Add four new rules in [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) (avoiding `inv-10*` PQC and `inv-11*` plugin collisions):

```cedar
@id("inv-12a-blob-airgap-forbid")
forbid (
    principal,
    action in [Srx::Action::"FetchBlob", Srx::Action::"SeedBlob"],
    resource
) when {
    context.axes.egressTier == "AirgapLocal"
};

@id("inv-12b-blob-nonhuman-trust")
forbid (
    principal,
    action in [Srx::Action::"FetchBlob", Srx::Action::"SeedBlob"],
    resource
) when {
    (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) &&
    (action == Srx::Action::"SeedBlob" ||
     !(context.pinnedAllowlistMatch || context.humanApproved))
};

@id("inv-12c-blob-public-gate")
forbid (
    principal,
    action in [Srx::Action::"FetchBlob", Srx::Action::"SeedBlob"],
    resource
) when {
    context.blobIsPublic &&
    (context.axes.egressTier != "InternetRelay" ||
     !(context.humanApproved || context.pinnedAllowlistMatch))
};

@id("inv-12d-blob-protected-pointer")
forbid (
    principal,
    action == Srx::Action::"WriteFile",
    resource
) when {
    context.blobPointerPath &&
    (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) &&
    !context.humanApproved
};
```

`srxd` sets `context.pinnedAllowlistMatch = true` for a blob pointer only when the file exists at Git `HEAD` and passes `SSHSIG` against `UserGlobal`, `OrgMdm`, or `paired_devices` keys.

#### OS Sandbox and SSRF Reuse
Reuse existing `crates/srx-sandbox/src/ssrf.rs`, `srx-proxy`, and `srx_sandbox::EgressEnforcement` (`Strict`, `BestEffort`, `None`). Do **not** create `firewall.rs` or a second proxy.

* **Extend `ssrf.rs`:** Add `SsrfPolicy::LanVpnMesh` permitting RFC 1918, ULA (`fc00::/7`), CGNAT (`100.64.0.0/10`), and user-global VPN CIDRs while blocking loopback and link-local addresses.
* **macOS Seatbelt** ([sbpl.rs](../crates/srx-sandbox-sys/src/sbpl.rs)): Update `JailPlan` and `SbplConfig`. Suppress default RW access to `worktree_root` when `writable_dirs` is non-empty. Never emit blanket `(allow network-outbound)`: deny `(remote unix-socket)` and unpinned `localhost:*`, `127.0.0.1:*`, and `[::1]:*` (allow only the explicit `srx-proxy` port when configured).
* **Linux Landlock and `seccomp`** ([process.rs](../crates/srx-sandbox-sys/src/process.rs)): Restrict writes to staging and cache dirs. Apply `seccomp` `SOCK_DGRAM` (`MaskedEq(0xF)`) filtering only on TCP/proxy-only profiles; keep UDP open on `iroh-private` QUIC profiles while blocking `AF_PACKET` and raw sockets. Report `EgressEnforcement::BestEffort` when kernel UDP parity is unavailable.
* **Windows:** Reuse existing `Win32_System_JobObjects` in `crates/srx-sandbox-sys/Cargo.toml` to attach every `srx-blob` child to `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. Report `EgressEnforcement::BestEffort` until AppContainer network filtering lands.
* **Phase 5 BitTorrent trackers:** Disable `udp://` trackers unless dialed through a post-DNS IP-class-verified socket.

#### Parser and Metadata Ceilings
* `#![forbid(unsafe_code)]` bencode parser limits: `ut_metadata <= 16 MiB`, nesting depth `<= 32`, `file_count <= 10_000`, `piece_length` power-of-2 in `16 KiB..=16 MiB`, `piece_count <= 262_144` (matching `MAX_PIECE_LENGTH` in `crates/srx-collab/src/swarm.rs`), `.srx/blobs/*.toml <= 4096` bytes.

### 5. `16 GiB` Memory Stability, Direct `HaveBlob`, and Operational Defaults

```mermaid
flowchart LR
    Build["OSC 133 Build Start / Pressure Sample"] --> Broker["srxd ResourceLeaseBroker (BackgroundIo = 0)"]
    Broker -->|"Elevated: keep BackgroundIo"| Throttle["Throttle srx-blob I/O (IOPOL_THROTTLE / IOPRIO_CLASS_IDLE)"]
    Broker -->|"Critical (1536 MiB): Revoke BackgroundIo First"| SoftUnload["CMD_BLOB_WORKER_SOFT_UNLOAD (2 s Grace)"]
    SoftUnload --> Checkpoint["Flush Fast-Resume to XDG_CACHE_HOME/srx/swarm/"]
    SoftUnload -->|"Timeout after 2 s"| HardReap["HardReap (Kill Process Tree, max 5 s Cap)"]
    Checkpoint --> Exit["srx-blob Exits (0 MiB RSS)"]
    HardReap --> Exit
```

* **Page-cache bypass:** Open staging FDs with `F_NOCACHE` (macOS). On Linux, flush dirty piece ranges with `sync_file_range` or `fdatasync` before calling `POSIX_FADV_DONTNEED`. Skip `POSIX_FADV_DONTNEED` on active `WeightCasStore` `mmap` seeding FDs.
* **Zero `srx-kernel.db` schema bump:** Add `ResourcePriority::BackgroundIo = 0` (`< Batch = 1 < Foreground = 2`) in [broker.rs](../crates/srx-kernel/src/broker.rs). Update `KernelStore::promote_aged_batch` to skip `BackgroundIo`. Update `KernelStore::update_pressure` to revoke `BackgroundIo` first, then `Batch`, then `Foreground`. Route revocation signals in `srxd` supervision (`sup.rs`) to both `llm_serve_tx` and `blob_worker_tx`. `srx-kernel.db` stays at `KERNEL_V4_USER_VERSION = 4` (zero collision with [ADR-0015](../adr/0015-plugin.md)'s version `5`).
* **Pre-flight model checks in `srxd`:** Before spawning downloads for `model_gguf`, `srxd` checks `WeightCasStore` quota (`16 GiB` default), `BlobFetchBytesCap`, free disk headroom (`total_bytes + 4 GiB`), and `estimate_model_mib(total_bytes)`. No format-specific GGUF piece-0 parser runs inside `srx-blob`.
* **Direct `HaveBlob(root)` discovery:** Running `srx-collab` peers exchange pinned `HashSeq` root digests over their existing room control stream (rate-limited to `4 req/min/peer`). No Bloom filters or delegation tickets exist.
* **Concurrency and crash recovery:** `srxd` deduplicates concurrent fetches by canonical root digest, tracks in-flight disk reservations, runs startup orphan-staging GC under `<data_dir>/blobs/.staging/`, aborts active workers immediately when `EgressTier` tightens, and applies 5 failures in 60 seconds crash quarantine keyed by `WORKER_ID_BLOB_IROH_BYTES` and `WORKER_ID_BLOB_BT_BYTES`. `srx-blob` flushes fast-resume and exits cleanly on `Critical` pressure (no speculative auto-resume loop in `v0.3.0`).

#### Default Operational Caps (Tighten-Only via `[collab.blob]` in `.srx/config.toml`)

Config follows the `LlmConfig` / `PartialLlmConfig` pattern with `BlobConfig`, `PartialBlobConfig`, and `ConfigResolver::resolve_blob`. Ratios use integer basis points (`u32`) for `#![no_std]` determinism.

| Parameter | Default | Behavior |
| :--- | :--- | :--- |
| `max_fetch_bytes` (`BlobFetchBytesCap`) | `16 GiB` | Pre-spawn fetch cap; override requires `UserGlobal` config or `srx_proto::ApprovalReceipt` |
| `cas_quota_bytes` | `50 GiB` | Total CAS and staging quota; requires `>= 4 GiB` free disk headroom |
| `ring_buffer_bytes` | `24 MiB` (`16–32 MiB`) | Broker-tracked assembly buffer with `F_NOCACHE` / `POSIX_FADV_DONTNEED` |
| `max_concurrent_swarms` | `2` | Parallel fetches or seeds per host |
| `max_peers_per_swarm` | `64` (`128` max FDs) | Bounds socket fan-out and open file descriptors |
| `public_inflight_upload_ratio_bps` | `10_000` (`1.0x`) | Phase 5 tit-for-tat cap during public leech; exits at `100%` unless `--seed` |
| `private_seed_idle_timeout_s` | `300 s` (`5 min`) | Reaps headless `srx-blob --mode iroh-private --seed-oneshot` back to `0 MiB` RSS |
| `soft_unload_grace_ms` | `2000 ms` (`<= 5000 ms` reap) | Aligned to [ADR-0011](../adr/0011-inference.md); flushes fast-resume before exit |

### 6. Protocol Opcodes, Wire DTOs, CLI Surface, and Audit Redaction

* **Capability & worker IDs** ([version.rs](../crates/srx-proto/src/version.rs) and [llm.rs](../crates/srx-proto/src/llm.rs)):
  * `CapFlags::BLOB_SWARM_V1 = 1 << 19` (next bit after `PLUGIN_V1 = 1 << 18`).
  * `WORKER_ID_BLOB_IROH_BYTES = 0x0194_0000_0000_7000_8000_0000_0000_0004` (UUID v7 layout following `llm.rs` constants `0001..0003`).
  * `WORKER_ID_BLOB_BT_BYTES = 0x0194_0000_0000_7000_8000_0000_0000_0005`.
* **Opcode table and `SocketPlane` rules** (`COLLAB_START = 0x0A01`):

| Opcode | Constant | Plane | Request / Response DTO |
| :--- | :--- | :--- | :--- |
| `0x0A10` | `CMD_BLOB_IMPORT` | `ClientPlane` | `BlobImportRequest` -> `BlobPointerManifest` |
| `0x0A11` | `CMD_BLOB_EXPORT` | `ClientPlane` | `BlobExportRequest` -> `BlobExportResponse` |
| `0x0A12` | `CMD_BLOB_FETCH` | `ClientPlane` | `BlobFetchRequest` -> `StagedBlobReport` |
| `0x0A13` | `CMD_BLOB_SEED` | `ClientPlane` | `BlobSeedRequest` -> `SeedSessionStats` |
| `0x0A14` | `CMD_BLOB_STATUS` | `ClientPlane` | `BlobStatusRequest` -> `BlobStatusResponse` |
| `0x0A15` | `CMD_BLOB_STOP` | `ClientPlane` | `BlobStopRequest` -> `()` |
| `0x0A16` | `CMD_BLOB_EXPLAIN` | `ClientPlane` | `BlobExplainRequest` -> `BlobExplainResponse` |
| `0x0A17` | `CMD_BLOB_WORKER_FETCH` | `WorkerPipe` | `BlobFetchRequest` -> `StagedBlobReport` |
| `0x0A18` | `CMD_BLOB_WORKER_SEED` | `WorkerPipe` | `BlobSeedRequest` -> `SeedSessionStats` |
| `0x0A19` | `CMD_BLOB_WORKER_PROGRESS` | `WorkerPipe` | `BlobWorkerProgress` (event push) |
| `0x0A1A` | `CMD_BLOB_WORKER_SOFT_UNLOAD` | `WorkerPipe` | `SoftUnloadRequest` -> `()` |

* **DTO name collision fix:** Name the manifest digest struct `BlobDigestSet` in `crates/srx-proto/src/blob.rs` to avoid colliding with `srx_proto::BlobDigest` (`crates/srx-proto/src/llm.rs:36`). Full `.torrent` files stream via staged paths rather than `INLINE_PAYLOAD_CAP` (`64 KiB`).
* **Single-word CLI commands:** `srx blob import <path>`, `export <name> --out <file>`, `fetch <target> [--to-model] [--seed-after] [--out <dir>] [--room-peer <json|@file>] [--webseed <url>] [--peer <addr>] [--tracker <url>]`, `seed <name>`, `status [--json]`, `stop <id>`, `explain <target>`, `verify <path> --pubkey-hex <hex>`, `anchor [--allow-peer <hex>]`, `inspect-torrent <path>`, `create-torrent <src> --out <file>`, and `magnet <path>`.
* **Audit & URL redaction:** Add `AuditCategory::BlobTransfer` in `crates/srx-kernel/src/audit.rs`. Propagate `EXT_TAG_TRACE_CTX` (`0x0001`) across `srx -> srxd -> srx-blob -> CAS`. Append `BlobAuditCounters` (`dht_packets_sent`, `pex_peers_exchanged`, `lsd_packets_sent`, `ssrf_tracker_blocks`, `byzantine_pieces_dropped`, `egress_enforcement`, `tracker_host_sanitized`) to frozen 7-table `srx-audit.db` (`ext_jcs`). Strip URL query strings and userinfo with `sanitize_url_for_audit` inside blob logging; do **not** modify `LinearSecretMatcher`.

---

## Alternatives Considered

### Alternative 1: General-Purpose BitTorrent Client Across All Surfaces
* **Pros:** Supports consumer downloads on CLI, TUI, Desktop GUI, and Web.
* **Cons:** Expands `srx-ui` and `srx-web` with download-manager surfaces, widens untrusted parser exposure, and diverts work from ADE artifact distribution.
* **Disposition:** Rejected. Consumer torrent management falls outside Sharbh's developer-artifact and model-weight scope.

### Alternative 2: Include `librqbit 9.1.0` in Default `v0.3.0` Builds
* **Pros:** Ships `.torrent` and `magnet:` peer-wire transfers in `v0.3.0` without writing a peer-wire engine.
* **Cons:** Pulls banned `aws-lc-rs`, `aws-lc-sys`, `MPL-2.0` `option-ext`, and `axum`. Omits `peer_filter`, ignores `on_piece_completed` errors, and dials raw tracker sockets.
* **Disposition:** Rejected. Phase 0 proved `librqbit 9.1.0` fails both `deny.toml` and Sharbh's security gates.

### Alternative 3: Immediate Vendored Fork of `librqbit 9.1.0`
* **Pros:** Lets Sharbh remove `axum`, replace `aws-lc-rs`, replace `directories`, and add `peer_filter` under `vendor/`.
* **Cons:** Creates immediate fork maintenance debt across cryptographic, socket, and `BEP 52` layers before measuring real user demand beyond `iroh-blobs` and HTTPS WebSeeds.
* **Disposition:** Rejected for `v0.3.0`. Forking stays viable only if a future clean-room or compliant upstream option fails Phase 5 gates.

### Alternative 4: Clean-Room Pure-Rust `BEP 52` Peer-Wire Engine in `v0.3.0`
* **Pros:** Full control over `#![forbid(unsafe_code)]`, native `BEP 52` messages (`21`–`23`), post-DNS sockets, and zero third-party BitTorrent crate.
* **Cons:** Requires writing and hardening a peer-wire, choking, endgame, and tracker state machine before `v0.3.0` ships.
* **Disposition:** Deferred to Phase 5 (`--features blob-bt`). Default `iroh-blobs` + `hub_download.rs` + offline `.torrent` codec cover `v0.3.0` without delaying delivery.

### Alternative 5: External `Interop` BitTorrent Client as Primary Runtime
* **Pros:** Zero BitTorrent linkage or license surface inside Sharbh binaries.
* **Cons:** Third-party clients do not enforce Sharbh's `EgressTier`, `Cedar`, post-DNS SSRF filter, `F_NOCACHE`, or `ResourceLeaseBroker` rules.
* **Disposition:** Rejected as primary runtime. Teams can still export `.torrent` files via `srx blob export` to run on external CI or NAS seedboxes.

### Alternative 6: Keep `.srx/blobs/<name>.yaml` Pointer Manifests
* **Pros:** Matches YAML preference for human-readable repository data ledgers.
* **Cons:** Workspace has no YAML crate, `serde_yaml` is archived, and `FF-002`/`FF-126` forbid YAML parsers in `srx-kernel`.
* **Disposition:** Rejected. `.srx/blobs/<name>.toml` reuses workspace `toml = "0.8"` and matches `.srx/config.toml` and `.srx/plugins.toml`.

### Alternative 7: Store Raw `.torrent` Files in Git
* **Pros:** External BitTorrent clients open raw `.torrent` files without running `srx blob export`.
* **Cons:** Hybrid v1+v2 and multi-file `.torrent` files exceed `2 KiB`, bloat Git history, and omit `iroh_blake3` and `SSHSIG` provenance fields.
* **Disposition:** Rejected. Git stores `<= 4 KiB` TOML pointers while companion `.torrent` blobs live in CAS.

### Alternative 8: Host `srx-blob` in `v0.1.0` `srx-relay` or Add a 45th Crate
* **Pros:** Moves transfer logic into an earlier release (`srx-relay`) or separates dependency graphs cleanly (45th crate).
* **Cons:** Inflates the `< 25 MiB` `v0.1.0` `srx-relay` binary or breaks the frozen `38 + 3 + 0 + 3 = 44`-crate workspace cap.
* **Disposition:** Rejected. Feature-gated `[[bin]]` `srx-blob` inside `crates/srx-collab` keeps `srx-relay` lean and preserves `44` crates.

### Alternative 9: Default Public Seeding on Laptops or Autonomous Agent Magnet Fetches
* **Pros:** Raises public swarm reciprocity and lets agents pull unpinned external datasets directly.
* **Cons:** Drains battery and upload bandwidth, triggers corporate IDS alerts, and opens prompt-injection tracker exfiltration paths.
* **Disposition:** Rejected. Public seeding requires `--seed`, and AI agents require `HEAD` + `SSHSIG` or human approval.

---

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Supply-chain license or crypto regression (`aws-lc-rs`, `MPL-2.0`) | High (seen in `librqbit 9.1.0`) | Critical | Exclude `librqbit 9.1.0`. Run `cargo deny --features blob-iroh check` in CI (`all-features = false` otherwise hides optional graphs). |
| POSIX open-FD TOCTOU corrupts `0400` CAS blobs | Medium | Critical | Exit-before-verify contract: `srxd` reaps `srx-blob` before verification, `chmod 0400`, and `rename()`. Respawn read-only seeder if `--seed` is active. |
| SSRF or tracker secret leak via URL query strings | Medium | High | Reuse `srx-sandbox::ssrf` (`LanVpnMesh` extension) and `srx-proxy`. Strip query strings and userinfo in `sanitize_url_for_audit`. Deny `localhost:*` and `remote unix-socket` in Seatbelt. |
| `16 GiB` unified-memory page-cache exhaustion and OOM kills | Medium | High | Use `F_NOCACHE` (macOS) or `sync_file_range` + `POSIX_FADV_DONTNEED` (Linux), `24 MiB` buffer, and `ResourcePriority::BackgroundIo = 0` evicted first at `Critical`. |
| `BEP 52` missing `piece layers` on `magnet:` URIs | High | Medium | Fail closed with `BlobError::V2WirePeersUnsupported` when no `iroh` peer or allowlisted WebSeed exists; document limit plainly. |
| Untrusted repo `.srx/blobs/*.toml` prompt injection | High | High | Enforce `inv-12a..12d` (`AirgapLocal` blocks all principals; `Agent`/`Worker`/`Plugin` need `HEAD` + `SSHSIG` or `humanApproved`), strip unallowlisted `hints`, and cap `BlobFetchBytesCap` at `16 GiB`. |
| Asymmetric Linux/Windows OS sandbox enforcement | Medium | Medium | Report `EgressEnforcement::BestEffort` honestly when kernel UDP/AppContainer parity is absent; enforce `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` on Windows. |

---

## Non-Functional Requirements

* **Security and Privacy:**
  * Zero `openssl-sys`, `native-tls`, `aws-lc-rs`, `aws-lc-sys`, `option-ext`, or `MPL-2.0` transitive crates under `cargo deny --features blob-iroh check`.
  * Zero `BEP 5` DHT, `BEP 11` PEX, `BEP 14` LSD, UPnP, or unallowlisted `BEP 19` WebSeed packets on `private = true` swarms, verified in integration tests and logged in `srx-audit.db` (`ext_jcs`).
  * Every `FetchBlob` and `SeedBlob` call passes `Cedar` evaluation with zero default-permit escape under `AirgapLocal`, `Plan`, `Explore`, or untrusted repositories.
  * `sanitize_url_for_audit` removes URL query strings and userinfo before logs, CLI output, or `srx-audit.db`.
* **Performance and `16 GiB` Resource Budgets:**
  * `srx-blob` idle RSS equals `0 MiB` (process absent when idle).
  * Active `srx-blob` stays `<= 96 MiB` `VmRSS` with a `16–32 MiB` ring buffer and OS page-cache bypass.
  * `soft_unload` flushes fast-resume and exits within `2 s` (`<= 5 s` hard reap cap), targeting `0` OOM/Jetsam kills and `< 10 MiB/s` sustained swap-in during concurrent `cargo check` and `3B–4B Q4` local LLM runs.
  * Single-pass `srxd` sequential verification saturates gigabit LAN (`>= 100 MiB/s` on modern x86_64/ARM64 SIMD) with zero duplicate copies on `CMD_LLM_MODEL_IMPORT` atomic move.
* **Rollout, Compatibility, and Rollback:**
  * `srx-blob` compiles behind `blob-iroh` in `crates/srx-collab` (`v0.3.0`); `blob-bt` stays default-off.
  * Pointer manifests enforce `schema_version = 1` (fail closed on `> 1`).
  * Committed CAS under `<data_dir>/blobs/` stays engine-agnostic; fast-resume cache under `$XDG_CACHE_HOME/srx/swarm/` is disposable.
  * `srx-kernel.db` stays at `KERNEL_V4_USER_VERSION = 4`. File-tree metadata lives in `srx-collab.db`.
  * **Rollback:** Disable `blob-iroh` via `--no-default-features` or `[collab.blob] enabled = false` while keeping local CAS export and `hub_download.rs` active.

---

## Additional Resources

* [Sharbh Workspace Rules](../AGENTS.md)
* [ADR-0016: Content-Verified Blob and Torrent Distribution](../adr/0016-blobs.md)
* [ADR-0011: Local-First Hybrid LLM Inference](../adr/0011-inference.md) and [Local-First Hybrid LLM Inference Design](./inference.md)
* [ADR-0014: Dedicated Platforms and Signed Hub](../adr/0014-platforms.md)
* [ADR-0015: Unified Plugin Ecosystem](../adr/0015-plugin.md)
* [Normative Collaboration Specification](../specs/collab.md)
* [Collaboration Feature Specification](../features/collaboration.md)
* [Sharbh Release Roadmap](./roadmap.md)
* [`rqbit` and `mtorrent` Dossier](../dossiers/rqbit-mtorrent/README.md)
* [BitTorrent Enhancement Proposals Index (`BEP 0000`)](https://www.bittorrent.org/beps/bep_0000.html) and [`BEP 52` (BitTorrent v2)](https://www.bittorrent.org/beps/bep_0052.html)

---

## Future Improvements

Sharbh now implements default-off `--features blob-bt`, headless `srx-blob --anchor`, anchor deployment profiles, and private-import warnings. It also implements safetensors bundle indexing and the Windows AppContainer/WFP egress policy builder (`crates/srx-sandbox-sys/src/wfp.rs`). One follow-up item remains:

* **Windows live kernel WFP verification:** Run live Win32 `CreateAppContainerProfile` and `FwpmEngineOpen0` checks on a Windows CI runner. Complete that check before `LocalSandboxProvider` upgrades from `EgressEnforcement::BestEffort` to `EgressEnforcement::Strict`.

---

## Detailed Implementation Plan

### Phase 0: Empirical Dependency and API Gate (Completed `2026-12-23`)

Reproducible scratch crate preserved outside the workspace verified:

1. `iroh 1.7.0` + `iroh-blobs 0.105.0` passed `origin/main:deny.toml` (`ring 0.17.14`, `rustls 0.23.49`, `webpki-roots 1.0.12`, zero banned crates).
2. `librqbit 9.1.0` failed `origin/main:deny.toml` (`aws-lc-rs`, `aws-lc-sys`, `MPL-2.0` `option-ext`, `axum`, unexempted `Zlib` crates, missing crates.io `LICENSE`) and failed API checks (missing `peer_filter`, swallowed `on_piece_completed` errors, raw tracker sockets).
3. Workspace `toml = "0.8"` selected for `.srx/blobs/<name>.toml` pointers.

### Phase 1: Protocol, `Cedar` Policy, Lease Priority, Config, and Audit (Implemented)

1. `crates/srx-proto/src/version.rs` (`Modify`): Add `CapFlags::BLOB_SWARM_V1 = 1 << 19`, opcodes `CMD_BLOB_IMPORT (0x0A10)` through `CMD_BLOB_WORKER_SOFT_UNLOAD (0x0A1A)`, and `WORKER_ID_BLOB_IROH_BYTES` / `WORKER_ID_BLOB_BT_BYTES` (`..._0004` / `..._0005`).
2. `crates/srx-proto/src/blob.rs` (`Create`) and `crates/srx-proto/src/lib.rs` (`Modify`): Define `#![no_std]` postcard and serde DTOs (`BlobPointerManifest`, `BlobDigestSet`, `BlobArtifactKind`, `BlobHints`, `BlobFetchRequest`, `BlobSeedRequest`, `BlobWorkerProgress`, `StagedBlobReport`, `BlobAuditCounters`, `BlobError`, `BlobImportRequest`, `BlobExportRequest`, `BlobExportResponse`, `BlobStatusRequest`, `BlobStatusResponse`, `BlobStopRequest`, `BlobExplainRequest`, `BlobExplainResponse`, `SeedSessionStats`, `SoftUnloadRequest`).
3. `crates/srx-proto/src/llm.rs` (`Modify`): Add `pub move_from_staging: Option<String>` to `ModelImportRequest` (`deny_unknown_fields`).
4. `crates/srx-policy/schema/srx.cedarschema`, `crates/srx-policy/policies/baseline.cedar`, and `crates/srx-policy/src/paths.rs` (`Modify`): Add `FetchBlob`, `SeedBlob`, `blobIsPublic`, `blobPointerPath`, `is_blob_pointer_path`, wire existing rules, and add `inv-12a..12d`.
5. `crates/srx-kernel/src/broker.rs`, `crates/srx-kernel/src/audit.rs`, `crates/srx-kernel/src/config.rs`, `crates/srx-store/src/kernel_db.rs`, and `crates/srx-store/src/lib.rs` (`Modify`): Add `ResourcePriority::BackgroundIo = 0`, `AuditCategory::BlobTransfer`, `BlobConfig` / `PartialBlobConfig` / `ConfigResolver::resolve_blob` (`public_inflight_upload_ratio_bps: u32`), skip `BackgroundIo` in `promote_aged_batch`, and add staged eviction in `KernelStore::update_pressure`. Zero `srx-kernel.db` schema bump (`v4`).
* **Phase 1 Checkpoint:** `cargo check -p srx-proto --no-default-features`, `cargo test -p srx-proto -p srx-policy -p srx-kernel -p srx-store`, and `cargo clippy -p srx-proto -p srx-policy -p srx-kernel -p srx-store --all-targets -- -D warnings`.

### Phase 2: OS Sandbox and `ssrf.rs` Extension (Implemented)

6. `crates/srx-sandbox/src/ssrf.rs` (`Modify`): Add `SsrfPolicy::LanVpnMesh` (RFC 1918, ULA `fc00::/7`, CGNAT `100.64.0.0/10`, user-global VPN CIDRs; block loopback and link-local).
7. `crates/srx-sandbox-sys/src/process.rs`, `crates/srx-sandbox-sys/src/sbpl.rs`, `crates/srx-sandbox-sys/src/lib.rs`, `crates/srx-sandbox/src/srx_jail.rs`, and `crates/srx-sandbox/src/provider.rs` (`Modify`): Add `writable_dirs`, `allow_network_bind`, `allow_network_inbound`, and `allow_udp` to `JailPlan` and `SbplConfig`. Suppress `worktree_root` RW when `writable_dirs` is non-empty. Deny `remote unix-socket` and unpinned loopback in Seatbelt. Scope Linux `seccomp` `SOCK_DGRAM` (`MaskedEq(0xF)`) to TCP/proxy-only profiles. Reuse `Win32_System_JobObjects` on Windows.
* **Phase 2 Checkpoint:** `cargo test -p srx-sandbox-sys -p srx-sandbox` and `cargo clippy -p srx-sandbox-sys -p srx-sandbox --all-targets -- -D warnings`.

### Phase 3: `srx-collab` `iroh-blobs`, `BEP 52` Codec, File-Tree Store, and `hub_download.rs` (Implemented)

8. `crates/srx-collab/Cargo.toml` (`Modify`), `NOTICE` (`Modify`): Add optional `iroh = "1.7"` (`default-features = false`, `features = ["tls-ring-ml-kem", "fast-apple-datapath"]`), `iroh-blobs = "0.105"` (`default-features = false`, `features = ["fs-store", "rpc"]`), and `ssh-key` behind `blob-iroh`. Update `NOTICE` for `iroh` / `webpki-roots` attribution. Declare `[[bin]] name = "srx-blob"`, `required-features = ["blob-iroh"]`.
9. `crates/srx-collab/src/store.rs` and `crates/srx-collab/src/lib.rs` (`Modify`): Add `(manifest_root, file_idx, rel_path, byte_len, cas_digest)` table in `srx-collab.db` (`CollabDb`). Keep `cas_pins` in `srx-kernel.db`.
10. `crates/srx-collab/src/swarm.rs` and `crates/srx-collab/src/bencode.rs` (`Modify` / `Create`): Implement strict `.srx/blobs/<name>.toml` loader/writer, `JCS` + `SSHSIG` verification, `#![forbid(unsafe_code)]` `BEP 52` / hybrid `.torrent` codec (`MAX_PIECE_LENGTH = 16 MiB`, `piece_count <= 262_144`, 3-OS path aliasing and `BEP 47` strip), deterministic export, and `sanitize_url_for_audit`.
11. `crates/srx-collab/src/iroh.rs`, `crates/srx-collab/src/mesh.rs`, and `crates/srx-collab/src/bin/blob.rs` (`Create` / `Modify`): Implement `iroh-blobs` transport, authenticated `HAVE_BLOB_ALPN` (`sharbh/have-blob/1`) discovery via `HaveBlobProtocolHandler` (`4 req/min/peer` by `conn.remote_id()`, anti-spoof checks, optional peer allowlist), `--anchor`, `--seed-oneshot`, `F_NOCACHE` / `sync_file_range + POSIX_FADV_DONTNEED`, and exit-before-verify flush.
12. `crates/srx-sandbox/src/hub_download.rs` (`Modify`): Add optional `BEP 52` `16 KiB` `SHA-256` Merkle range verification for allowlisted `BEP 19` WebSeeds.
* **Phase 3 Checkpoint:** `cargo deny check licenses bans advisories` with `--features blob-iroh`, `cargo test -p srx-collab --features blob-iroh`, and `cargo clippy -p srx-collab --features blob-iroh --all-targets -- -D warnings`.

### Phase 4: `srxd` Supervision, Atomic Promotion, `srx-llm`, and `srx blob` CLI (Implemented)

13. `crates/srxd/src/sup.rs`, `crates/srxd/src/lib.rs`, and `crates/srxd/src/blob.rs`: Wire `BackgroundIo` leases (`ResourceLeaseBroker`), `CMD_PRESSURE_UPDATE` and supervisor poll-tick soft-unload, `seed_after` read-only seeder respawn, `status` seeder rows, allowlisted `BEP 19` WebSeed proxy routing, `SSHSIG` pointer signing and hint-strip audits, exit-before-verify promotion, pre-flight quota checks, dedup, orphan-staging GC, `EgressTier` abort, and 5-in-60-s crash quarantine.
14. `crates/srx-llm/src/main.rs`, `crates/srx-llm/src/cas.rs`, and `crates/srxd/src/blob.rs` (`Modify`): Support zero-copy same-mount `move_from_staging` for single-file GGUF weights and multi-file safetensors bundles through `CMD_LLM_MODEL_IMPORT` and `verify_staged_to_model_path`.
15. `crates/srx/src/main.rs`, `crates/srx/src/client.rs`, `crates/srx/src/blob.rs`, and `crates/srx/tests/blob_cli.rs`: Implement all 12 `srx blob` subcommands (`--room-peer`, `--webseed`, `verify`, `anchor`), `NativeCowClone` checkout, and offline plus live UDS CLI tests.
* **Phase 4 Checkpoint:** Full workspace tests for touched crates, `cargo tree -p srxd --no-default-features` confirming zero `rustls`/`iroh`, and `cargo xtask docs check`.

### Phase 5 (Implemented, Default-Off `--features blob-bt`): BitTorrent v2 Peer-Wire Backend

16. `crates/srx-collab/src/bt.rs` implements a clean-room `Apache-2.0` pure-Rust `BEP 52` peer-wire engine (`BtLeechClient`, `BtSeedServer`) behind default-off `--features blob-bt`. It includes `BEP 10` + `BEP 9` `ut_metadata` discovery, checked HTTP and `BEP 15` UDP tracker announces, chunked Merkle `proof_layers`, multi-file fast-resume, and cooperative `SoftUnload`. `private = true` swarms keep DHT, PEX, and LSD disabled.

### Verification Plan

* `#![no_std]` check: `cargo check -p srx-proto --no-default-features`.
* Supply-chain check: `deny.toml` sets `all-features = true` and explicitly bans `librqbit`, `aws-lc-rs`, `aws-lc-sys`, `openssl-sys`, `native-tls`, and `MPL-2.0` crates. Run `cargo deny check licenses bans advisories` and `cargo tree -p srx-collab --features blob-iroh,blob-bt`.
* Unit & lint checks: `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test` across touched crates.
* Required integration & security tests:
  1. `Cedar` matrix for `inv-12a..12d` across `AirgapLocal`, `LanVpnMesh`, `InternetRelay`, `Plan`, `Explore`, `Agent`, `Worker`, `Plugin`, `User`, and `Peer`.
  2. Exit-before-verify TOCTOU test verifying zero writable FDs survive before `chmod 0400` and `rename()`.
  3. `4 GiB` soak test on `16 GiB` host alongside `cargo check` and resident `3B Q4` LLM confirming `BackgroundIo` never promotes, `soft_unload` exits in `<= 2 s`, and `0` OOM/Jetsam kills occur.
  4. Pre-flight GGUF `estimate_model_mib` and `16 GiB` `WeightCasStore` quota rejection before download starts.
  5. Mid-transfer `EgressTier` tightening immediately stops active `srx-blob` workers.
  6. 5-in-60-s crash quarantine keyed independently by `WORKER_ID_BLOB_IROH_BYTES` and `WORKER_ID_BLOB_BT_BYTES`.
  7. Concurrent fetch deduplication and startup orphan-staging GC under `<data_dir>/blobs/.staging/`.
  8. `[collab.blob]` tighten-only config precedence (`OrgMdm` > `UserGlobal` > `Repo`) and `sanitize_url_for_audit` redaction of `?passkey=`, `&passkey=`, and `user:pass@`.
  9. Seatbelt (`remote unix-socket` and unpinned `localhost:*` denied), Linux `seccomp`, and Windows Job Object tree-kill confinement tests.
  10. Untrusted `hints` stripping, deterministic `.torrent` export round-trip, `BlobError::V2WirePeersUnsupported` fail-closed test, `srx-audit.db` zero-leak counters, and `EXT_TAG_TRACE_CTX` end-to-end propagation.
  11. Phase 5 only: public leech-then-stop (`public_inflight_upload_ratio_bps = 10_000`, exit at `100%` without `--seed`).
* Documentation gate: `cargo xtask docs sync && cargo xtask docs check && cargo xtask track check`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`rfc:9000`](https://www.rfc-editor.org/rfc/rfc9000) | `adopt` | [transport](../research/transport.md) | QUIC multiplexing and TLS 1.3 encryption ground `iroh-blobs` verified peer transfers. |
| [`rfc:9162`](https://www.rfc-editor.org/rfc/rfc9162) | `adopt` | [security](../research/security.md) | Merkle tree log structures motivate verifiable chunk hashing and tamper-evident blob receipts. |
| [`cs/0603074`](https://arxiv.org/abs/cs/0603074) | `adopt` | [transport](../research/transport.md) | Peer-to-peer NAT traversal informs direct `iroh` blob peering without public tracker leaks. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar policies gate egress tiers, WebSeed hosts, and non-seeding leech rules. |
