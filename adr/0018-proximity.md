# ADR-0018: Orthogonal BLE 5 Proximity Mesh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-23`
* **Amends:** [ADR-0002](./0002-crdt.md), [ADR-0009](./0009-shulini.md), [ADR-0010](./0010-pqc.md), [ADR-0016](./0016-blobs.md), [ADR-0017](./0017-airgap.md)
* **Scope:** Default-off desktop GATT-only BLE 5 sync (`srx-proximity` inside `crates/srx-collab`), `ForegroundManual` session-TTL pairing, `WanFrame`/`x25519`/`SSHSIG` reuse, `bao-tree` `1–4 KiB` leaves, zero-GPL `zbus` Linux adapter, `deny.toml` bans, frozen `SRX_MOBILE_ABI_VERSION = 1`, and `Shulni`/`Prangri` Trinity boundaries.

## Context

During local internet outages or Wi-Fi shutdowns, nearby pre-paired developers cannot reach `srx-relay` or LAN networks. They still need to exchange compact `MailboxEntry` messages, `plan/` `loro` deltas, review notes, and small patches.

Four live workspace constraints bound this decision:

1. **Cross-OS BLE asymmetry and GPL `libdbus-1` risk:** Windows WinRT exposes zero user-mode BLE L2CAP CoC API (`GATT` only, `2–60 KiB/s`). `btleplug` lacks Peripheral and GATT-server modes. Both `btleplug` and `bluer` pull `libdbus-sys` (`GPL-2.0+ OR AFL-2.1`). Live [deny.toml](../deny.toml) lacks bans for those three crates today.
2. **Closed mobile C-ABI:** Live [ffi.rs](../crates/srx-mobile/src/ffi.rs#L223-L275) decodes only five closed `MobileRequest` variants (`SRX_MOBILE_ERR_DECODE = -3`), clears queues on `SuspendNow`, and drops events past `1,024`.
3. **Workspace `unsafe_code = "forbid"`:** Root `Cargo.toml:79-80` forbids `unsafe_code`, and `crates/srx-collab/src/lib.rs:1` declares `#![forbid(unsafe_code)]`. Submodules inside `srx-collab` cannot weaken `forbid` to `deny`.
4. **Privacy, disk DoS, and wormhole physics:** Global static BLE UUIDs expose users to sniffers. OS `0x2A00` Device Name leaks hostnames pre-auth. Per-packet reject logging fills `srx-audit.db`. BLE 5 GATT provides zero physical distance-bounding against IP-bridged relay attacks.

## Decision

Sharbh adopts the downscoped v1 architecture in [design/proximity.md](../design/proximity.md) for `v0.3.0+` inside the frozen `38 + 3 + 0 + 3 = 44`-crate workspace cap:

1. **Minimal v1 scope:** Ship desktop only (Linux, macOS, Windows), single-hop pre-paired `Srx::Peer` devices only, chunked GATT only (`<= 64 KiB` default, `<= 256 KiB` cap; `--confirm-large` for `64–256 KiB`; `srx bundle export --change <id>` above `256 KiB`), and `ForegroundManual` discovery only. Defer mobile BLE, `L2CAP CoC`, `CarrierPeer` multi-hop relay, `TeamBackgroundDtn`, rotating background UUIDs, and `DeliveryTombstone`.
2. **Lazy worker inside existing `crates/srx-collab`:** Host `[[bin]] name = "srx-proximity"` behind `--features proximity-ble` inside existing `crates/srx-collab` (`v0.1.0` `0H`, seven modules). Disabled systems incur `0 MiB` idle RSS. Replace intra-binary `UDS / socketpair` with one in-process async `RadioAdapter` trait; the process isolation boundary is `srxd` <-> `srx-proximity`.
3. **Zero-GPL Linux adapter and Phase 0 `unsafe` seam:** Ban `btleplug`, `bluer`, and `libdbus-sys` in [deny.toml](../deny.toml) and verify optional deps with `cargo deny check --all-features`. Linux uses pure-safe `zbus` (`MIT`) to host `BlueZ` (`Interop`, `Profile1` FD passing, zero `AF_BLUETOOTH`). Phase 0 locks the `unsafe` seam: keep `srx-collab` strictly `#![forbid(unsafe_code)]`, and isolate future macOS (`objc2-core-bluetooth`, `NSBluetoothAlwaysUsageDescription`) and Windows (`windows-sys` WinRT GATT, `512 B` attr cap) `#[allow(unsafe_code)]` leaf adapters inside existing `unsafe_code = "deny"` `srx-sandbox-sys` behind non-default `--features proximity-os` (`44`-crate cap intact; zero BLE code in `srxd` or `srx-ui`).
4. **Reuse live framing, crypto, and resource classes:** Reuse `srx-collab::mesh::{WanFrame, MailboxEntry}`, `SSHSIG` (`CLB-03`), `srx-mobile/src/x25519.rs` (`EncryptedPushBox` v2 pattern), and `ResourcePriority::BackgroundIo` ([ADR-0016](./0016-blobs.md)). Add `bao-tree` with `1–4 KiB` BLE leaf chunks and bounded SACK resume. Cut the bespoke `Noise IK` / `X-Wing` / `SenderChain` / `<= 128 B` header / `8 B` static HMAC stack.
5. **Unified posture, `Cedar`, and honest limits:** Use one `ProximityPosture::{Disabled = 0, PairedTeamDtn = 1}` (`CarrierRelay = 2` reserved). `IpEgress::None` alone permits `PairedTeamDtn`, while `AirgapLocal` forbids it via `inv-13d-airgap-excludes-proximity` ([ADR-0017](./0017-airgap.md)). Add `inv-14a-proximity-requires-session-optin` and reuse `inv-8-peer-biometric-required` for wormhole impact containment (never claim physical wormhole rejection). Enforce monotonic + wall-clock TTL (`--ttl 4h` default, `24 h` max). State plainly that stopping `srx-proximity` stops listeners only, not OS Bluetooth controller power.
6. **Aggregated audit rollups and frozen mobile ABI:** Add `AuditCategory::ProximityDtn` (updating `audit_db.rs:1407-1442`) and flush periodic aggregated counters instead of per-packet reject rows. Leave `SRX_MOBILE_ABI_VERSION = 1` (`8` exported symbols) untouched in v1.
7. **Namespace allocations:** Assign `CapFlags::PROXIMITY_V1 = 1 << 22`, `EXT_TAG_PROXIMITY_SESSION = 0x0004`, `rpc_kind` `0x0A09..=0x0A0E` (clear of `0x0A10..=0x0A1A` in `ADR-0016`), `SpanBucket::ProximityRadio = 7`, `Cedar` `inv-14a`, and `FF-200`–`FF-202` (following `ADR-0017` `FF-195`–`FF-199`).

## Trinity Coverage (Shulni and Prangri)

Per [ADR-0009](./0009-shulini.md), Track A keeps zero build or runtime dependency on `./shulni` ([SharbhDev/shulni](https://github.com/SharbhDev/shulni)) or `./prangri` ([SharbhDev/prangri](https://github.com/SharbhDev/prangri)).

### Prangri (`pn`) GUI Toolkit Boundary

* **Strict zero-BLE toolkit wall:** `srx-sbc` and `srx-gui` never link `CoreBluetooth`, `WinRT` BLE, `zbus`, `BlueZ`, or `libdbus-sys`. Disabled or enabled radio state adds `0 MiB` radio RSS and zero macOS TCC dialogs inside the toolkit.
* **Semantic UI seam (`StranglerSeam`):** Persistent radio badge and TTL countdown, `ForegroundManual` sync/pairing sheet, `0x2A00` hostname and controller-power disclosures, and `> 256 KiB` fallback guidance (`srx bundle export --change <id>`) emit strictly as `srx-kit` `ViewModel` and `UiIntent` payloads (`G16` additive-only `N-1` decoders).
* **Dual-backend parity:** Both `SRX_GUI_BACKEND=gpui` and Track B `SRX_GUI_BACKEND=srx-sbc` (`<= 32 MiB` idle `VmRSS` on `512 MiB` ARM SBCs per `G4`) render identical proximity state.
* **Artifact routing:** Route future `srx-sbc` and `srx-gui` proximity widgets to `SharbhDev/prangri`.

### Shulni (`sn`) Track B Language Boundary

* **SBC deployment model:** On `512 MiB` Linux ARM SBCs running Track B `srx-sbc`, Track A `srx-proximity` runs out-of-process behind `srxd` via `zbus` to host `BlueZ` (`0 MiB` idle RSS when disabled).
* **No Track A worker on `RP2350`:** `RP2350` microcontrollers (`520 KiB` SRAM, no MMU) and `Shulni` `sn-sys` hardware effects do not run Track A `srx-proximity` in `v0.3.0+`.
* **Future embedded GATT contract:** Any future microcontroller BLE GATT adapter written in `Shulni` (`sn-sys`) belongs in `SharbhDev/shulni`, must fit `G5`/`G17` budgets (`<= 256 KiB` static SRAM, `<= 24 KiB` PQC SRAM, `<= 64 KiB` Flash), must keep all crypto (`x25519`, `Ed25519`, `G17.5`) out of Stage 1 ISO C11 (`sn-emit-core`), and must preserve `WanFrame`, `bao-tree` (`1–4 KiB` leaves), and `inv-8` zero-trust-elevation rules.

## Consequences

### Positive

* Restores compact peer delta sync during outages without Wi-Fi, USB media, or weakening `AirgapLocal`.
* Avoids `GPL-2.0+` `libdbus-sys`, avoids macOS TCC prompts on `srxd`/`srx-ui`/`Prangri`, and preserves `SRX_MOBILE_ABI_VERSION = 1`.
* Cuts premature multi-hop relay, `L2CAP CoC`, and bespoke crypto complexity from v1.
* Prevents `srx-audit.db` disk-exhaustion DoS via aggregated counter rollups.

### Trade-offs and Mitigations

* **Desktop-only in v1:** Mobile users wait for a versioned `srx-mobile` ABI extension. Mitigated by clear `Future Improvements` scoping and desktop `srx bundle export` fallback.
* **No background discovery or multi-hop relay:** Developers initiate sync manually within direct BLE range. Mitigated by zero global static UUIDs and simpler threat boundaries.
* **OS `0x2A00` hostname exposure and lingering controller power:** Mitigated by plain-English pre-session disclosures and `srx doctor --airgap` exit `11`.

## First-Party Library and Fork Path

* Keep `srx_collab::dtn` framing, `bao-tree` resume, and `RadioAdapter` traits first-party (`Apache-2.0`, `#![forbid(unsafe_code)]`).
* Wrap Linux `zbus` (`MIT`) to host `BlueZ` out-of-process (`Interop`).
* Keep `srx-sbc` and future `Shulni` `sn-sys` BLE adapters cleanly separated behind `StranglerSeam` and `WanFrame`.

## Future Enhancements

* Versioned `srx-mobile` extension for iOS/Android BLE transport with decoupled spool, explicit backpressure, and `BGAppRefreshTask`/`WorkManager` horizon refresh.
* Multi-hop `CarrierPeer` relay with revocation-driven `K_disc` rotation, split control/bulk pools, and one-time tombstone signing keys.
* Optional `L2CAP CoC` fast path (`<= 1 MiB`) on Linux, macOS, and mobile.
* Hybrid PQC KEM wrapping and optional `mls-rs` (`v0.4.0`) application frames once `srx-pqc-sys` exports encap, decap, and AEAD symbols.
* Compression-before-seal and `< 4 KiB` control preemption tuned against real GATT traces.

## Alternatives Rejected

* **Five-OS dual-transport (`GATT` + `L2CAP CoC`) in v1:** Rejected as YAGNI for `<= 64 KiB` payloads and incompatible with frozen `SRX_MOBILE_ABI_VERSION = 1`.
* **Multi-hop `CarrierPeer` and rotating background `K_disc` UUIDs in v1:** Rejected due to compromised-carrier beacon tracking, iOS Overflow Area limits, and tombstone blinding paradoxes.
* **Intra-binary `UDS / socketpair` IPC inside `srx-proximity`:** Rejected because shared address space gives zero memory isolation.
* **Bespoke `Noise IK` + `X-Wing` + `SenderChain` + `<= 128 B` header stack:** Rejected because live `WanFrame`, `MailboxEntry`, `SSHSIG`, and `x25519` already exist and `srx-pqc-sys` lacks encap/decap/AEAD.
* **Link `btleplug` or `bluer`:** Rejected due to `libdbus-sys` (`GPL-2.0+ OR AFL-2.1`) and missing Peripheral/GATT-server support.
* **Link `CoreBluetooth`/`BlueZ` into `Prangri` (`srx-sbc`/`srx-gui`) or run Track A worker on `RP2350`:** Rejected to preserve `P-02`, `G4`/`G5`, and zero-TCC boundaries (`ADR-0009`).

## Exit Trigger

Re-open this ADR when any of the following occurs:

1. Desktop `RadioAdapter` shims exceed `1,500` LOC, incur recurring OS Bluetooth CVEs, or fail partition recovery tests.
2. Phase 0 spike finds no clean macOS/Windows `unsafe` isolation seam compatible with `unsafe_code = "forbid"` and the `44`-crate cap.
3. Field demand requires mobile BLE transport, `L2CAP CoC`, or a `Shulni` `sn-sys` microcontroller GATT adapter.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces `inv-13d`, `inv-14a`, and `inv-8` proximity isolation and zero trust elevation. |
| [`0907.0929v1`](https://arxiv.org/abs/0907.0929v1) | `adopt` | [crdt](../research/crdt.md) | Commutative CRDT operations keep offline `plan/` and `loro` deltas convergent over single-hop GATT. |

## Cross-References

* [Orthogonal BLE 5 Proximity Mesh Design](../design/proximity.md)
* [Zero-RF Air-Gap Design](../design/airgap.md)
* [ADR-0009: Two-Track Architecture (Shulni and Prangri)](./0009-shulini.md)
* [ADR-0010: Track A PQC Trust Plane](./0010-pqc.md)
* [ADR-0016: Content-Verified Blob and Torrent Distribution](./0016-blobs.md)
* [ADR-0017: Zero-RF Air-Gap Operation and Offline Transfer Bundles](./0017-airgap.md)
* [Shulni Design Pointer](../design/shulini.md)
* [Prangri GUI Design Pointer](../design/gui.md)
