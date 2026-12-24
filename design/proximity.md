# Orthogonal BLE 5 Proximity Mesh for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed (Post-Review Revision)
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9
* **Target Release:** `v0.3.0+` ([ADR-0018](../adr/0018-proximity.md); paired with `v0.2.0` [airgap.md](./airgap.md) / [ADR-0017](../adr/0017-airgap.md))
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Air-Gap Operation](./airgap.md) | [Blob Distribution](./blobs.md) | [Master Architecture](./architecture.md) | [Collaboration Spec](../specs/collab.md) | [ADR-0002](../adr/0002-crdt.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0016](../adr/0016-blobs.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0018](../adr/0018-proximity.md) | [Shulni Pointer](./shulini.md) | [Prangri GUI Pointer](./gui.md) | [P-02](../principles/confinement.md) | [P-07](../principles/frugality.md) | [P-08](../principles/offline.md)

---

## Overview

During local internet outages or Wi-Fi shutdowns, nearby pre-paired developers cannot reach `srx-relay` or LAN networks. Those developers still need to exchange compact collaboration updates: encrypted `MailboxEntry` items, `plan/` `loro` deltas, review notes, and small patches.

**Proximity Mesh** provides an optional, default-off BLE 5 GATT link for single-hop pre-paired desktop peers (`v0.3.0+`). It runs as a feature-gated worker binary `srx-proximity` (`--features proximity-ble`) inside existing crate `crates/srx-collab` (`v0.1.0` `0H`, seven modules) with `0 MiB` idle RSS when disabled.

Proximity Mesh stays orthogonal to `IpEgress` (`IpEgress::None` alone permits `PairedTeamDtn`), stays forbidden under `AirgapLocal` (`inv-13d-airgap-excludes-proximity`), and reuses existing Sharbh framing and crypto primitives (`WanFrame`, `MailboxEntry`, `SSHSIG`, and `x25519`).

---

## The Problem

Four verified platform, license, and architecture barriers block naive Bluetooth integration:

1. **Outages strand collaboration updates without justifying weaker air-gap rules:**
   [airgap.md](./airgap.md) (`v0.2.0`) covers zero-RF removable media (`.srx-depot/`). [collab.md](../specs/collab.md) covers IP `iroh` QUIC and TCP/443 `srx-relay`. Allowing Bluetooth inside `AirgapLocal` breaks `P-02` confinement.
2. **Cross-OS BLE API gaps and GPL `libdbus-1` risk:**
   Windows WinRT provides zero user-mode BLE L2CAP CoC API (`GATT` only, `15–60 KiB/s` typical, `2–8 KiB/s` congested). `btleplug` lacks Peripheral, GATT-server, and L2CAP support. Both `btleplug` and `bluer` pull `libdbus-sys` (`GPL-2.0+ OR AFL-2.1`). Live [deny.toml](../deny.toml) does not ban those three crates yet.
3. **Closed mobile C-ABI and workspace `unsafe_code = "forbid"`:**
   Live [ffi.rs](../crates/srx-mobile/src/ffi.rs#L223-L275) decodes only five closed `MobileRequest` variants (`SRX_MOBILE_ERR_DECODE = -3`), clears queues on `SuspendNow`, and drops events past `1,024`. Root `Cargo.toml:79-80` sets `unsafe_code = "forbid"`, which forbids `#![deny(unsafe_code)]` inside `crates/srx-collab`.
4. **Metadata leakage, audit disk exhaustion, and wormhole physics:**
   Global static BLE UUIDs reveal Sharbh users to sniffers. OS `0x2A00` Device Name leaks hostnames pre-auth. Per-packet reject logging can fill `srx-audit.db`. BLE 5 GATT provides zero physical distance-bounding against IP-bridged relay attacks.

---

## Goals

* **Minimal cohesive v1 scope:**
  * Ship desktop only (Linux, macOS, Windows), single-hop pre-paired `Srx::Peer` devices only, chunked GATT only (`<= 64 KiB` default, `<= 256 KiB` cap), and `ForegroundManual` discovery only.
  * Reuse `srx-collab::mesh::{WanFrame, MailboxEntry}`, `SSHSIG`, and `srx-mobile/src/x25519.rs` (`EncryptedPushBox` v2 pattern) instead of a bespoke `Noise IK` / `SenderChain` / `<= 128 B` header stack.
  * Use `bao-tree` with `1–4 KiB` BLE leaf chunks (not `airgap.md` slice sizes) for SACK chunk resume.
* **Strict policy isolation and honest limits:**
  * Keep `ProximityPosture::{Disabled = 0, PairedTeamDtn = 1}` orthogonal to `IpEgress` (`CarrierRelay = 2` reserved for future).
  * Allow `IpEgress::None` + `PairedTeamDtn` when `AirgapLocal` is unset. Block proximity under `AirgapLocal` via `inv-13d-airgap-excludes-proximity` ([airgap.md](./airgap.md)).
  * Reuse existing `inv-8-peer-biometric-required` for remote destructive actions (wormhole impact containment; do not claim physical wormhole rejection).
  * Default to `Disabled` with session-scoped TTL (`--ttl 4h`, bounded, checked against monotonic and wall-clock time after sleep/wake). State plainly that stopping `srx-proximity` stops listeners only, not OS Bluetooth controller power.
* **Zero-GPL, `44`-crate cap, and zero default-build bleed:**
  * Host `srx-proximity` behind `--features proximity-ble` inside existing `crates/srx-collab` (`0 MiB` idle RSS when disabled).
  * Add `deny.toml` bans for `btleplug`, `bluer`, and `libdbus-sys`, and verify optional deps with `cargo deny check --all-features`.
  * Register background BLE transfer I/O under `ResourcePriority::BackgroundIo` from accepted [ADR-0016](../adr/0016-blobs.md) / [blobs.md](./blobs.md).
  * Flush periodic aggregated counters to `srx-audit.db` instead of per-packet reject rows.

---

## Non-Goals

* **Mobile BLE in v1:** No iOS or Android BLE transport, no `TeamBackgroundDtn` background scanning, and zero changes to frozen `SRX_MOBILE_ABI_VERSION = 1` (`8` exported symbols).
* **`L2CAP CoC` fast path in v1:** Deferred until field throughput justifies extra OS code.
* **Multi-hop `CarrierPeer` relay in v1:** No `PeerRole::CarrierPeer`, no `max_hops = 4`, no `64 MiB` carrier spool, no `DeliveryTombstone`, and no rotating background `K_disc` UUIDs.
* **Bespoke crypto framing:** No static `8 B` HMAC gate, no custom `Noise IK` + `X-Wing` handshake, no `<= 128 B` mutable outer header, and no `SenderChain` ratchet in v1.
* **Open anonymous crowd-mesh or Bluetooth SIG Mesh:** Excluded for security, RF privacy, and `11 B`/`380 B` payload limits.
* **Bulk or real-time streams:** No live PTY, WebRTC A/V, `BlobSwarm` assets, or LLM weights over BLE.
* **Unshipped HFP coupling or downgrade CLI:** No `VOC-01` HFP lease coupling (unrelated unplug-reset test in `features/voice.md:63`), and no `srx config migrate --downgrade`.

---

## Glossary of Key Terms

* **`bao-tree`:** Verified BLAKE3 Merkle streaming format used with `1–4 KiB` leaves over lossy BLE GATT.
* **`HFP`:** Hands-Free Profile Bluetooth audio mode.
* **`L2CAP CoC`:** Logical Link Control and Adaptation Protocol Connection-Oriented Channel (deferred fast path).
* **`MailboxEntry`:** Offline peer message record defined in [mesh.rs](../crates/srx-collab/src/mesh.rs).
* **`PairingTicket`:** Signed offline pairing record (`#[serde(deny_unknown_fields)]`).
* **`plan/` / `loro`:** Repository planning directory synchronized with `loro` CRDT (`ADR-0002`).
* **`RevocationFrontier`:** Monotonic revocation epoch aligned with `ADR-0015` `crlState` (`Fresh | Stale | UnboundLocal`).
* **`RPA`:** Bluetooth Resolvable Private Address (rotates roughly every `15` minutes).
* **`SACK`:** Selective Acknowledgment chunk bitfield for resuming dropped GATT transfers.
* **`SSHSIG`:** OpenSSH signature armor used for peer verification (`CLB-03`).
* **`TCC`:** macOS Transparency, Consent, and Control Bluetooth permission prompt.
* **`TLV`:** Type-Length-Value extension record inside `RpcEnvelope.ext_bytes`.
* **`WanFrame`:** Fixed `12`-byte binary frame (`<= 512 KiB`) in [mesh.rs](../crates/srx-collab/src/mesh.rs).

---

## Open Questions

* **macOS and Windows `unsafe` isolation seam (`Phase 0` gate):** Root `Cargo.toml:79-80` enforces `unsafe_code = "forbid"`, and `crates/srx-collab/src/lib.rs:1` declares `#![forbid(unsafe_code)]`. Linux uses pure-safe `zbus` (`MIT`) to host `BlueZ` (`Interop`, zero `AF_BLUETOOTH`). Before macOS (`objc2-core-bluetooth`) and Windows (`windows-sys` WinRT) code lands, a Phase 0 spike must confirm either pure-safe wrappers or a compliant isolated seam outside `srx-collab` without adding a 45th workspace crate.
* **Sequential ADR slot and `CapFlags`:** Confirm `adr/0018-proximity.md` after `adr/0017-airgap.md` and `CapFlags::PROXIMITY_V1 = 1 << 22` after `version.rs` resolves `1 << 19` (`BLOB_SWARM_V1` vs. `MARKET_V1`).

---

## Critical User Journeys (CUJs)

### CUJ 1: Blackout Zero-IP Paired Desktop Sync

* **Given:** Two pre-paired desktop developers (Linux, macOS, or Windows) lose internet and Wi-Fi. Neither sets `AirgapLocal`.
* **When:** Both run `srx proximity enable --ttl 4h`, exchange a session discovery token via `srx proximity pair`, and run `srx proximity enqueue`.
* **Then:**
  * Both keep `IpEgress::None` with zero IP sockets opened.
  * Devices connect over chunked GATT (`<= 64 KiB` default), exchange `EncryptedPushBox` v2 (`x25519` + AEAD) `WanFrame` payloads using `1–4 KiB` `bao-tree` leaves, verify `SSHSIG` on `plan/` deltas (`CLB-03`), and log aggregated counters under `AuditCategory::ProximityDtn`.
  * At TTL expiry (checked monotonically and on wall-clock wake-up), `srxd` stops `srx-proximity` (`0 MiB` RSS) and notes that OS Bluetooth controller power may remain on.

### CUJ 2: Fail-Closed `AirgapLocal` Exclusion and Wormhole Impact Containment

* **Given:** Case A runs under `AirgapLocal`. Case B faces an IP-bridged BLE relay (wormhole) forwarding a remote destructive request.
* **When:** Case A runs `srx proximity enable`, or Case B sends `ConfirmDestructive` or `ForcePush`.
* **Then:**
  * Case A denies activation through `inv-13d-airgap-excludes-proximity` (`0 MiB` worker RSS).
  * Case B enforces existing `inv-8-peer-biometric-required` and `inv-1-force-push-non-human`. Physical BLE proximity grants zero trust elevation.

### CUJ 3: Oversized Payload Fallback

* **Given:** A developer queues a `2 MiB` Git diff over BLE GATT.
* **When:** `srx proximity enqueue` checks the `256 KiB` GATT hard ceiling.
* **Then:**
  * The command fails closed and prints `srx bundle export --change <id>` for removable-media transfer via [airgap.md](./airgap.md).

---

## Technical Plan (Architecture)

### 1. System Topology and Process Isolation Boundary

```mermaid
flowchart LR
    Srxd["srxd Kernel (forbid unsafe_code, zero BLE or TCC)"] -->|"Lazy IPC when TTL active"| WorkerBox
    subgraph WorkerBox["srx-collab --bin srx-proximity (--features proximity-ble, 0 MiB idle)"]
        DtnMod["srx_collab::dtn (forbid unsafe_code, MIT, WanFrame + x25519)"] -->|"Async RadioAdapter trait"| Shim["OS RadioAdapter Shim (Linux zbus; macOS/Win Phase 0 seam)"]
    end
    Shim --> Linux["Linux: zbus MIT to BlueZ D-Bus (zero libdbus-sys)"]
    Shim --> Mac["macOS: CoreBluetooth GATT (Info.plist usage string)"]
    Shim --> Win["Windows: WinRT GATT (512 B attr cap)"]
```

The real isolation boundary is `srxd` <-> `srx-proximity`. There is no intra-binary `UDS / socketpair` inside `srx-proximity`.

---

### 2. Unified Policy Posture, Session TTL, and `Cedar` Invariants

Use one enum `ProximityPosture::{Disabled = 0, PairedTeamDtn = 1}` (reserve `CarrierRelay = 2` for future). Do not add `carrier_relay: bool`, `proximitySessionActive`, or `proximityProvenanceOnly`.

* **Default:** `ProximityPosture::Disabled`, `ForegroundManual` discovery only.
* **Session TTL:** `srx proximity enable --ttl 4h` starts `srx-proximity` only for the bounded TTL (default `4 h`, max `24 h`). Check both monotonic timer and wall-clock deadline after system sleep/wake. At expiry or if any layer sets `AirgapLocal`, `srxd` stops the worker (`0 MiB` RSS) and updates the persistent radio badge across CLI, TUI, and GUI headers.
* **Zero IP leakage:** `ProximityPosture::PairedTeamDtn` never opens `iroh` UDP sockets, `BEP 14`, `BEP 5`, or `PEX` discovery.
* **`Cedar` rules (`baseline.cedar`):**
  * `inv-14a-proximity-requires-session-optin`: Forbid `ProximitySync` when `context.axes.proximityPosture == "Disabled"`.
  * Pair with `inv-13d-airgap-excludes-proximity` ([airgap.md](./airgap.md)): forbid `ProximitySync` when `context.axes.egressTier == "AirgapLocal"`.
  * Wire `ProximitySync` into existing `inv-3`, `inv-4`, `inv-8`, and `inv-9` rules.
  * Reuse existing `inv-8-peer-biometric-required` for remote destructive and plan-dispatch actions (no duplicate `inv-13b`).
  * Update `crates/srx-policy/src/engine.rs` `PolicyContext` with `proximityPosture`.

---

### 3. Desktop GATT-Only `RadioAdapter` Matrix

| Platform | Transport | Adapter Mechanism | License and Constraints |
| :--- | :--- | :--- | :--- |
| **Linux** | Chunked GATT (`MTU 23..512`, `<= 256 KiB`) | Pure-Rust `zbus` (`MIT`) to host `BlueZ` (`Interop`, `Profile1` FD passing, zero `AF_BLUETOOTH`) | Zero `libdbus-sys`; host `BlueZ` (`GPL-2.0`) runs out-of-process only. |
| **macOS** | Chunked GATT (`MTU 23..512`, `<= 256 KiB`) | `objc2-core-bluetooth` (`MIT` / `Apache-2.0` selected) | Requires `Info.plist` `NSBluetoothAlwaysUsageDescription` to avoid `SIGABRT`; never link into `srxd` or `srx-ui`. |
| **Windows** | Chunked GATT (`MTU 23..512`, `<= 256 KiB`) | `windows-sys` / WinRT GATT client and server | `GattServiceProvider` caps attribute writes at `512 B`; no peripheral MTU negotiation; `2–60 KiB/s` typical. |

Add explicit `deny.toml` bans for `btleplug`, `bluer`, and `libdbus-sys`. Run `cargo deny check --all-features` because default `deny.toml` sets `all-features = false`.

---

### 4. `ForegroundManual` Discovery, Framing, and Reuse of Existing Crypto

* **Discovery:** Only advertise and scan while the user enables a session via `srx proximity pair` / `enable`. Emit zero global static Sharbh UUIDs and zero background ads. Warn users that OS `0x2A00` Device Name may expose hostnames pre-auth and that stopping `srx-proximity` does not power off the OS Bluetooth controller.
* **Framing:** Reuse `srx-collab::mesh::WanFrame` (`12`-byte header, `<= 512 KiB` ceiling restricted to `<= 64 KiB` default / `<= 256 KiB` GATT cap) chunked over GATT notifications and writes.
* **Confidentiality and Auth:** Reuse `srx-mobile/src/x25519.rs` (`EncryptedPushBox` v2 pattern: RFC 7748 X25519 + AEAD) and `SSHSIG` (Ed25519) peer verification (`CLB-03` before applying `plan/` deltas). Verify `ADR-0015` `crlState` / `RevocationFrontier` after session setup. Defer `srx-pqc-sys` hybrid KEM wrapping until `srx-pqc-sys` exports encap, decap, and AEAD symbols.
* **Chunk resume:** Use `bao-tree` with `1–4 KiB` BLE leaf chunks (avoiding `32 s` single-leaf stalls on congested `2 KiB/s` GATT) and a bounded SACK bitfield per `(msg_id, chunk_idx)`.
* **Overflow and interactive rules:**
  * `<= 64 KiB`: default silent queue.
  * `64–256 KiB`: requires explicit `--confirm-large` flag on `srx proximity enqueue`.
  * `> 256 KiB`: fails closed; prints `srx bundle export --change <id>`.
  * Resource scheduling: register under `ResourcePriority::BackgroundIo` from accepted [blobs.md](./blobs.md).

---

### 5. Privacy-Safe Diagnostics and Audit Rollups

* Extend `AuditCategory` in [audit.rs](../crates/srx-kernel/src/audit.rs) with `ProximityDtn` and update exhaustive `match` arms in [audit_db.rs](../crates/srx-store/src/audit_db.rs#L1407-L1442) (`audit_category_name`, `parse_audit_category`).
* Extend `SpanBucket` in [surfaces.rs](../crates/srx-proto/src/surfaces.rs) with `ProximityRadio = 7` (following `OfflineTransferIo = 6` from [airgap.md](./airgap.md)) and update `ActiveSpanBuckets`.
* Keep per-packet reject counters in memory inside `srx-proximity`; flush aggregated rollups periodically to `srx-audit.db` to prevent disk-exhaustion DoS.
* Expose `srx proximity status --json` with typed schema:
  * `posture`, `ttl_remaining_secs`, `worker_rss_bytes`, `ble_mtu_bytes`, `queue_depth`, `evictions_total`, `auth_rejects_total`, and `last_reject_reason` enum.
* Never log MAC addresses, raw beacons, session tokens, or decrypted payloads (`telemetry.otlp.enabled = false`).

### 6. Trinity Coverage (`Shulni` and `Prangri`)

Per [ADR-0009](../adr/0009-shulini.md) and [ADR-0018](../adr/0018-proximity.md), Track A keeps zero build or runtime dependency on `./shulni` or `./prangri`.

* **`Prangri` (`pn`):** `srx-sbc` and `srx-gui` never link `CoreBluetooth`, `WinRT` BLE, `zbus`, `BlueZ`, or `libdbus-sys` (`0 MiB` radio RSS, zero macOS TCC prompts). Radio badge, TTL countdown, `ForegroundManual` pairing sheet, `0x2A00` hostname and controller-power disclosures, and `> 256 KiB` fallback guidance cross `StranglerSeam` (`srx-kit` `ViewModel`/`UiIntent`, `G16` additive-only `N-1` decoders) for identical rendering on `gpui` and `srx-sbc` (`G4` `<= 32 MiB` idle `VmRSS`).
* **`Shulni` (`sn`):** On `512 MiB` Linux ARM SBCs running `srx-sbc`, Track A `srx-proximity` runs out-of-process behind `srxd` via `zbus` to host `BlueZ`. `RP2350` (`520 KiB` SRAM, no MMU) and `sn-sys` do not run Track A `srx-proximity` in `v0.3.0+`. Any future `sn-sys` BLE GATT adapter lives in `SharbhDev/shulni`, fits `G5`/`G17` budgets, keeps crypto out of Stage 1 ISO C11 (`sn-emit-core`), and preserves `WanFrame`, `bao-tree` (`1–4 KiB` leaves), and `inv-8`.

---

## Alternatives Considered

### Alternative A: Five-OS Dual-Transport (`GATT` + `L2CAP CoC`) in v1

* **Pros:** Higher throughput outside Windows.
* **Cons:** Violates YAGNI for `<= 64 KiB` payloads (`1–4 s` over GATT), breaks frozen `SRX_MOBILE_ABI_VERSION = 1`, and expands OS adapter code past maintenance caps.
* **Reason for Rejection:** Ship desktop GATT-only v1; defer mobile BLE and `L2CAP CoC`.

### Alternative B: Multi-Hop `CarrierPeer` Relay and `K_disc` Rotating Background UUIDs in v1

* **Pros:** Extends reach through intermediate peers.
* **Cons:** Compromised carriers holding `K_disc` track all team beacons; `1–6 h` UUIDs chain RPA rotations; iOS Overflow Area limits locked discovery to iOS-to-iOS; `DeliveryTombstone` auth conflicts with blinded tags.
* **Reason for Rejection:** Ship single-hop pre-paired peers with `ForegroundManual` discovery first.

### Alternative C: Intra-Binary `UDS / socketpair` IPC Inside `srx-proximity`

* **Pros:** Looks like process separation on diagrams.
* **Cons:** Two threads inside one address space give zero memory isolation while adding framing overhead.
* **Reason for Rejection:** Use one async `RadioAdapter` trait inside `srx-proximity`.

### Alternative D: Bespoke `Noise IK` + `X-Wing` + `SenderChain` + `<= 128 B` Header Stack

* **Pros:** Custom-fit framing for multi-hop relays.
* **Cons:** Static `8 B` HMAC is replayable; `X-Wing` lacks encap/decap/AEAD symbols in `srx-pqc-sys`; header overflows `128 B` and mixes immutable signatures with mutable `hop_count`.
* **Reason for Rejection:** Reuse live `WanFrame`, `MailboxEntry`, `SSHSIG`, and `x25519`.

### Alternative E: Linking `btleplug` or `bluer`

* **Pros:** Reuses third-party Rust BLE crates.
* **Cons:** Both pull `libdbus-sys` (`GPL-2.0+ OR AFL-2.1`), and `btleplug` lacks Peripheral and GATT-server modes.
* **Reason for Rejection:** Ban all three crates in `deny.toml`; use `zbus` (`MIT`) to host `BlueZ` out-of-process on Linux.

---

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| IP-bridged BLE wormhole spoofs proximity | Medium | High | Physical proximity grants zero trust; `inv-8` biometrics protect remote destructive actions. |
| OS `0x2A00` Device Name leaks hostname | High | Medium | Show pre-session warning; use `ForegroundManual` only with zero background advertising. |
| Bluetooth controller stays on after worker exit | High | Medium | State plainly in CLI output and chain `srx doctor --airgap` exit `11`. |
| Unauthenticated BLE flood drains battery or fills disk | Medium | High | Cap concurrent attempts; flush aggregated counters only to `srx-audit.db`. |
| OS BLE stack CVE or macOS `SIGABRT` | Low | High | Isolate worker outside `srxd`/`srx-ui`; include `NSBluetoothAlwaysUsageDescription`; stop worker at TTL expiry. |
| `unsafe_code = "forbid"` blocks macOS/Win adapters | Medium | High | Resolve cleanly in Phase 0 spike before writing adapter code. |

---

## Strategic Frameworks (`AGENTS.md` §3)

### SWOT Analysis

| Dimension | Assessment |
| :--- | :--- |
| **Strengths** | Zero `libdbus-sys`, `0 MiB` idle RSS, reuses `WanFrame`/`x25519`/`SSHSIG`, strict `AirgapLocal` exclusion. |
| **Weaknesses** | Desktop-only in v1; no multi-hop relay or background discovery; manual pairing required. |
| **Opportunities** | Restores peer delta sync during outages and firewall blockades without Wi-Fi or USB drives. |
| **Threats** | Physical RF tracking, OS Bluetooth CVEs, and wormhole attacks against poorly configured policies. |

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Fake nearby peer | Pre-paired static keys + `SSHSIG` verification before accepting deltas. |
| **Tampering** | Modified GATT chunks | `bao-tree` `1–4 KiB` leaf verification + AEAD authentication. |
| **Repudiation** | Unlogged sync session | Aggregated `AuditCategory::ProximityDtn` rollup in `srx-audit.db`. |
| **Information Disclosure** | Pre-auth UUID or `0x2A00` leak | Zero global static UUIDs, `ForegroundManual` only, plain-English disclosure. |
| **Denial of Service** | Flood of BLE writes or reject rows | `256 KiB` cap, `ResourcePriority::BackgroundIo`, aggregated audit counters. |
| **Elevation of Privilege** | Proximity used to skip biometrics | `inv-8-peer-biometric-required` + `inv-13d-airgap-excludes-proximity`. |

### Competitive Positioning and TCO

| Metric | Cloud Collaboration | Ad-hoc LAN Tools | Sharbh Proximity Mesh v1 |
| :--- | :--- | :--- | :--- |
| Works without IP/Wi-Fi | No | No | Yes (desktop GATT) |
| Idle RSS when disabled | High | Variable | `0 MiB` (`srx-proximity` stopped) |
| `GPL` BLE deps | N/A | Often `libdbus-1` | Zero (`zbus` `MIT` on Linux) |

### Jobs-to-be-Done, Personas, and Switching Costs

* **Personas:** Field engineer working without routers; censored-network developer syncing `plan/` updates with an adjacent teammate.
* **Switching cost:** Minimal; users opt in per session with `srx proximity enable --ttl 4h` and fall back to `srx bundle export` for large diffs.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Detection | Action |
| :--- | :--- | :--- | :--- |
| GATT drop mid-transfer | Low | `bao-tree` SACK bitfield | Resume missing `1–4 KiB` leaves within TTL. |
| Payload exceeds `256 KiB` | Low | Pre-send size check | Fail closed; print `srx bundle export --change <id>`. |
| Host wakes past TTL | Medium | Monotonic + wall-clock check | Stop `srx-proximity` immediately (`0 MiB` RSS). |
| `AirgapLocal` toggled mid-session | High | Policy reload listener | Stop `srx-proximity` immediately and log rollup. |

### Go-to-Market (GTM) Strategy

* Ship opt-in `--features proximity-ble` in `v0.3.0+` behind clear desktop-only documentation.
* Keep `srxd` and `srx-ui` free of Bluetooth permissions by default to preserve zero-TCC onboarding.
* Expand to mobile or multi-hop relay only after desktop v1 telemetry-free field reports validate demand.

---

## Non-Functional Requirements

* **Security and Privacy:** Pre-paired `Srx::Peer` only, zero global static UUIDs, zero MAC addresses or raw beacons in logs, `telemetry.otlp.enabled = false`, and aggregated audit rollups only.
* **Resource Limits:** `0 MiB` idle RSS when disabled; `<= 64 KiB` default / `<= 256 KiB` GATT ceiling; `ResourcePriority::BackgroundIo` scheduling.
* **Exit Trigger:** Re-open `adr/0018-proximity.md` if desktop `RadioAdapter` shims exceed `1,500` LOC, incur recurring OS Bluetooth CVEs, or fail partition recovery tests.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` isolates `ProximityPosture` under `inv-13d`, `inv-14a`, and `inv-8`. |
| [`0907.0929v1`](https://arxiv.org/abs/0907.0929v1) | `adopt` | [crdt](../research/crdt.md) | Commutative CRDT operations keep offline `plan/` and `loro` deltas convergent over single-hop GATT. |

---

## Additional Resources

* [Zero-RF Air-Gap Operation](./airgap.md) (`v0.2.0`, proposed `adr/0017-airgap.md`)
* [Content-Verified Blob Distribution](./blobs.md) (`ADR-0016`, `ResourcePriority::BackgroundIo`)
* [ADR-0002: CRDT Engine](../adr/0002-crdt.md)
* [ADR-0010: Track A PQC Trust Plane](../adr/0010-pqc.md)
* [P-02: Capability Confinement](../principles/confinement.md)

## Future Improvements

* **Mobile BLE transport:** Requires a versioned extension to `srx-mobile` beyond closed `SRX_MOBILE_ABI_VERSION = 1` (decoupled spool, explicit backpressure, `BGAppRefreshTask`/`WorkManager` horizon refresh).
* **Multi-hop `CarrierPeer` relay:** Needs revocation-driven `K_disc` rotation, split control/bulk pools, one-time tombstone signing keys, and carrier metadata review.
* **`L2CAP CoC` fast path (`<= 1 MiB`):** Optional throughput upgrade on Linux, macOS, and mobile once GATT field limits appear.
* **Hybrid PQC KEM wrapping and `mls-rs` (`v0.4.0`):** Layer once `srx-pqc-sys` exports encap, decap, and AEAD symbols.
* **Compression-before-seal and `< 4 KiB` control preemption:** Tuning items deferred until real GATT throughput traces exist.

---

## Detailed Implementation Plan

### Phase 0: `unsafe` Isolation Spike and Dependency Audit

1. **`deny.toml` and `Cargo.toml` (`Modify`):**
   * Add explicit `deny.toml` bans for `btleplug`, `bluer`, and `libdbus-sys`.
   * Confirm desktop `zbus` (`MIT`, Linux), `objc2-core-bluetooth` (`MIT` / `Apache-2.0`, macOS), and `windows-sys` (already in `Cargo.toml:154`, Windows) pass `cargo deny check --all-features`.
   * Phase 0 `unsafe` seam decision: keep `srx-collab` strictly `#![forbid(unsafe_code)]`; host Linux `BlueZ` via pure-safe `zbus` (`MIT`); isolate future macOS (`objc2-core-bluetooth`) and Windows (`windows-sys` WinRT GATT) `#[allow(unsafe_code)]` leaf adapters inside existing `unsafe_code = "deny"` `srx-sandbox-sys` behind non-default `--features proximity-os` (`44`-crate cap intact; zero BLE code in `srxd` or `srx-ui`).

### Phase 1: Wire Types, Policy, Config, and Audit Arms

2. **`crates/srx-proto/src/version.rs`, `surfaces.rs`, `policy.rs` (`Modify`):**
   * Reserve `CapFlags::PROXIMITY_V1 = 1 << 22` (proposed; after `AIRGAP_BUNDLE_V1 = 1 << 21`).
   * Add `EXT_TAG_PROXIMITY_SESSION = 0x0004`.
   * Reserve `rpc_kind` opcodes `0x0A09..=0x0A0E` (`CMD_PROXIMITY_ENABLE = 0x0A09`, `CMD_PROXIMITY_DISABLE = 0x0A0A`, `CMD_PROXIMITY_STATUS = 0x0A0B`, `CMD_PROXIMITY_ENQUEUE = 0x0A0C`, `CMD_PROXIMITY_PAIR = 0x0A0D`, `CMD_PROXIMITY_WORKER_SYNC = 0x0A0E`). Keep `0x0A10..=0x0A1A` clear for `ADR-0016` `blobs.md`.
   * Add `SpanBucket::ProximityRadio = 7` (following `OfflineTransferIo = 6`) and update `ActiveSpanBuckets` (`surfaces.rs:571`).
   * Add `ProximityPosture::{Disabled = 0, PairedTeamDtn = 1}` (reserve `CarrierRelay = 2`).
3. **`crates/srx-policy/schema/srx.cedarschema`, `policies/baseline.cedar`, `src/engine.rs` (`Modify`):**
   * Add `ProximitySync` action and `proximityPosture: String` in `Srx::SecurityContext` and `PolicyContext`.
   * Add `inv-14a-proximity-requires-session-optin` (paired with `inv-13d-airgap-excludes-proximity` from [airgap.md](./airgap.md)). Wire `ProximitySync` into `inv-3`, `inv-4`, `inv-8`, and `inv-9`.
4. **`crates/srx-kernel/src/audit.rs`, `src/config.rs`, `crates/srx-store/src/audit_db.rs` (`Modify`):**
   * Add `AuditCategory::ProximityDtn` and update `audit_db.rs:1407-1442` (`audit_category_name`, `parse_audit_category`).
   * Add `ProximityConfig` (`posture = "disabled"`, `default_ttl_secs = 14400`, `max_ttl_secs = 86400`, `max_payload_bytes = 262144`) with `PartialConfig` and `toml_to_jcs` wiring. Do not add `migrate --downgrade`.

### Phase 2: Worker Binary inside Existing `crates/srx-collab`

5. **`crates/srx-collab/Cargo.toml`, `src/lib.rs`, `src/dtn.rs`, `src/bin/srx_proximity.rs` (`Modify` / `Create`):**
   * Add optional feature `proximity-ble = ["dep:bao-tree", ...]` and `[[bin]] name = "srx-proximity" path = "src/bin/srx_proximity.rs" required-features = ["proximity-ble"]`.
   * Implement `srx_collab::dtn` reusing `mesh::{WanFrame, MailboxEntry}`, `SSHSIG`, `srx-mobile/src/x25519.rs`, and `bao-tree` (`1–4 KiB` leaves + SACK resume).
   * Define one async `RadioAdapter` trait inside `srx-proximity` (zero intra-binary UDS). Implement Linux `zbus` (`BlueZ` `Profile1`), macOS/Windows Phase 0 adapters, and a mock fault-injection adapter for tests.
   * Keep `crates/srx-collab` linked cleanly without pulling `rusqlite` into mobile builds; flush aggregated audit counter rollups over IPC to `srxd`.
   * Verify `crates/srx-mobile/src/ffi.rs` remains unchanged (`SRX_MOBILE_ABI_VERSION == 1`, `8` exported symbols).

### Phase 3: Supervisor, CLI, and Named Tests

6. **`crates/srxd/` supervisor and `crates/srx/src/main.rs`, `src/proximity.rs` (`Modify` / `Create`):**
   * Spawn and stop `srx-proximity` from `srxd` with monotonic + wall-clock TTL checks and immediate stop on `AirgapLocal`.
   * Add `srx proximity enable [--ttl 4h]`, `srx proximity disable`, `srx proximity status [--json]`, `srx proximity pair`, and `srx proximity enqueue [--confirm-large] <path>`.
   * Print `srx bundle export --change <id>` for payloads exceeding `256 KiB`. Display persistent radio badge across CLI/TUI/GUI headers when active.
7. **Named test files (`Create`):**
   * `crates/srx-policy/tests/proximity_cedar.rs`: `inv-13d`, `inv-14a`, `inv-8` wormhole impact containment, and `IpEgress::None` + `PairedTeamDtn` allow check.
   * `crates/srx-collab/tests/proximity_dtn.rs`: GATT chunk resume (`1–4 KiB` `bao-tree` leaves), `WanFrame`/`x25519` round-trip, `SSHSIG` verification, `64–256 KiB` confirmation gate, and aggregated rollup counters.
   * `crates/srx-store/tests/proximity_audit.rs`: `AuditCategory::ProximityDtn` round-trip and rollup cap.
   * `crates/srx/tests/proximity_cli.rs`: `CUJ 1`–`CUJ 3`, wake-up TTL stop, `2 MiB` fallback hint, and privacy-safe `status --json` (zero MAC addresses, tokens, or payloads).

### Phase 4: Docs, ADR, Specs, and Freeze Ledger

8. **Documentation updates (`Modify` / `Create`):**
   * `Modify` [design/proximity.md](./proximity.md) (this file) and [design/README.md](./README.md).
   * `Modify` [adr/0018-proximity.md](../adr/0018-proximity.md) (accepted and registered in [adr/README.md](../adr/README.md)).
   * `Modify` [specs/proto.md](../specs/proto.md), [specs/sandbox.md](../specs/sandbox.md), [specs/kernel.md](../specs/kernel.md), [specs/collab.md](../specs/collab.md) (add `ProximityPosture` isolation note), [specs/surfaces.md](../specs/surfaces.md), and [specs/verify.md](../specs/verify.md).
   * `Modify` [features/freeze.md](../features/freeze.md): append `FF-200` through `FF-202` (following `ADR-0017` `FF-195`–`FF-199`: desktop GATT-only `srx-proximity`, `ForegroundManual` session-TTL pairing, `WanFrame`/`x25519` + `bao-tree` `1–4 KiB` resume).

### Verification Plan

* `cargo tree -p srxd` and `cargo tree -p srx-ui` (without `--no-default-features`; confirm zero `zbus`, `objc2-core-bluetooth`, `windows-sys` BLE, or `libdbus-sys`)
* `cargo tree -p srx-collab --no-default-features` (confirm default build excludes BLE deps)
* `cargo deny check --all-features` (confirm `btleplug`, `bluer`, `libdbus-sys`, and `openmls` stay blocked)
* Confirm `srx-mobile` exports the exact `8` symbols and `SRX_MOBILE_ABI_VERSION == 1`
* `cargo test -p srx-policy --test proximity_cedar`
* `cargo test -p srx-collab --features proximity-ble --test proximity_dtn`
* `cargo test -p srx-store --test proximity_audit`
* `cargo test -p srx --test proximity_cli`
* `cargo xtask docs sync && cargo xtask docs check`
* `cargo xtask research check`
