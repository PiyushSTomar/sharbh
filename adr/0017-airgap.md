# ADR-0017: Zero-RF Air-Gap Operation and Offline Transfer Bundles

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-23`
* **Amends:** [ADR-0002](./0002-crdt.md), [ADR-0009](./0009-shulini.md), [ADR-0010](./0010-pqc.md), [ADR-0015](./0015-plugin.md), [ADR-0016](./0016-blobs.md)
* **Scope:** Zero-RF `AirgapLocal` verification (`srx doctor --airgap`), `.srx-depot/` offline transfer bundles (`srx-sys --features depot`), `G17.5` `id-MLDSA65-Ed25519-SHA512` detached signing, `StreamingSecretScrubber` + `AirgapExportReceipt`, `KERNEL_V6_USER_VERSION = 6` replay ledger, three-lane `0700` quarantine, and `Shulni`/`Prangri` Trinity boundaries.

## Context

Air-gapped developer workstations run with zero IP egress and zero RF radios. Teams still move Git repositories, `loro` CRDT snapshots, offline mailboxes, pinned model weights, vendored Cargo crates, and Track B compiler artifacts across physical media.

Five live workspace gaps motivate this record:

1. **False positives in `HostSandboxProbe`:** In [probe.rs](../crates/srx-sandbox-sys/src/probe.rs#L92), Linux checks `has_kvm || landlock_abi >= 4 || has_bwrap`, where `has_bwrap` searches `PATH` without netns verification. On macOS ([probe.rs](../crates/srx-sandbox-sys/src/probe.rs#L177-L203)), `has_apple_container` checks `container` in `PATH` and sets `can_enforce_airgap_alone: has_apple_container`.
2. **RAM-buffered tar and missing streaming open:** [tar.rs](../crates/srx-sys/src/tar.rs) buffers entries up to `64 MiB` per file and `256 MiB` total in RAM. [srx-onnx/src/lib.rs](../crates/srx-onnx/src/lib.rs) caps reads at `MAX_ONNX_ARTIFACT_BYTES = 256 MiB`, and `OsFs` lacks a streaming `O_NOFOLLOW` open helper.
3. **Outbound secret exposure:** `LinearSecretMatcher` misses encoded tokens (`%XX`, `\u00XX`, hex, base64). Exports need pre-pack screening and replay-safe receipts across all `EgressTier` modes.
4. **Untrusted media import risk:** Removable media can carry malicious Git hooks or tampered crates. [runner.rs](../crates/srx-vcs/src/runner.rs) needs stricter import hardening (`transfer.fsckObjects=true`, empty `core.attributesFile`, disabled `filter.*`).
5. **Sequential schema and policy slots:** Live `origin/main` already lands `ADR-0015` (`KERNEL_SCHEMA_VERSION = 5`, `inv-11a`–`inv-11d`) and `ADR-0016` (`BLOB_SWARM_V1 = 1 << 19`, `inv-12a`–`inv-12d`). `srx-audit.db` stays frozen at `user_version = 1` (`7` `STRICT` tables, `14` `ABORT` triggers).

## Decision

Sharbh adopts the architecture in [design/airgap.md](../design/airgap.md) for `v0.2.0` inside the frozen `38 + 3 + 0 + 3 = 44`-crate workspace cap:

1. **Decoupled `IpEgress` and `AirgapLocal` interlock:** Keep `EgressTier` discriminants (`0`, `1`, `2`) unchanged. Add `IpEgress::{None = 0, LanVpnMesh = 1, InternetRelay = 2}`. `AirgapLocal` forbids wireless proximity (`inv-13d-airgap-excludes-proximity`), while `IpEgress::None` alone permits `PairedTeamDtn` under [ADR-0018](./0018-proximity.md).
2. **Single `.srx-depot/` format and feature-gated `depot`:** Ship `.srx-depot/` directories with `<= 3.5 GiB` immutable slices verified sequentially with `BLAKE3` and `SHA-256`. Cut `SRXB\x01` and defer `bao-tree` to [ADR-0018](./0018-proximity.md). Gate `crates/srx-sys/src/depot.rs` behind non-default `--features depot` so `srxd` links zero transfer code.
3. **Detached `G17.5` hybrid PQC signatures:** Sign `manifest.toml` (`<= 256 KiB` canonical UTF-8) with `id-MLDSA65-Ed25519-SHA512` (`COMPSIG_SIG_BYTES = 3,405` bytes) via one narrow `#[allow(unsafe_code)]` FFI wrapper calling excluded `srx-pqc-sys` (`srx_pqc_compsig_{keypair,sign,verify}`, domain `b"SRX-BUNDLE-MANIFEST-V1\0"`). Fail closed when the `.a` archive is absent.
4. **Pre-pack `StreamingSecretScrubber` and replay-safe receipts:** Scan immutable staged OIDs, Git commit/tag metadata, ref names, `loro` op-log history, and `.crate` contents with `StreamingSecretScrubber`. Export `ExportScanClass::{Clean, MatchedSecret, OpaqueUnscannable}` (keeping `srx-policy::secrets::ScrubStatus` unchanged). Store zero secret prefix hashes. Across all `EgressTier` modes, block tainted exports without a single-use `AirgapExportReceipt` (`inv-13a`) and block `OpaqueUnscannable` exports without `OrgMdm` plus receipt (`inv-13b`). Seal locally before committing `receipt_id`, then copy to media.
5. **Frozen `srx-audit.db` and `srx-kernel.db` `v6`:** Keep `srx-audit.db` at `user_version = 1` and emit append-only `AuditCategory::OfflineTransfer` rows (updating `audit_db.rs:1407-1442`). Add non-rewindable `STRICT` tables `consumed_receipts` and `quarantine_imports` (with length `CHECK` constraints and `ABORT` triggers) in `KERNEL_V6_USER_VERSION = 6` after `ADR-0015` `v5`.
6. **Fail-closed `srx doctor --airgap` and fixed-path probes:** Resolve `bwrap` (`probe.rs:92`) and Apple `container` (`probe.rs:177-203`) from fixed system paths only. Treat Linux `operstate` `"up"` and `"unknown"` as active. Read `/proc/net/ipv6_route`. Enforce deterministic exit precedence `13 > 10 > 12 > 11 > 0` (`--advisory` downgrades `10` to SARIF `warning`).
7. **Manifest-first single-pass `0700` quarantine:** Remove two-pass `srx bundle verify`. Verify `manifest.toml`, `manifest.sig`, `ADR-0015` `crlState`, and free quota before streaming slices via `O_NOFOLLOW`. Lane A auto-promotes exact **local pre-import** `Cargo.lock` matches and single-file pinned models (reusing `WeightProvenance.license_spdx`, `is_allowed_hub_spdx`, and `OnnxModelKind::license()`). Lane B strips ANSI, BiDi, and control bytes. Lane C runs `HardenedGitRunner`.
8. **Namespace allocations:** Assign `CapFlags::AIRGAP_BUNDLE_V1 = 1 << 21` (leaving `1 << 20` for `MARKET_V1`), `EXT_TAG_OFFLINE_DEPOT_ID = 0x0003`, `rpc_kind` `0x0A02..=0x0A08` (clear of `0x0A10..=0x0A1A` in `ADR-0016`), `SpanBucket::OfflineTransferIo = 6`, `Cedar` `inv-13a`–`inv-13d`, and `FF-195`–`FF-199` (leaving `FF-175`–`FF-178` for `design/sublime.md` and `FF-179`–`FF-194` for Checkpoints `0I`/`0J`).

## Trinity Coverage (Shulni and Prangri)

Per [ADR-0009](./0009-shulini.md), Track A keeps zero build or runtime dependency on `./shulni` ([SharbhDev/shulni](https://github.com/SharbhDev/shulni)) or `./prangri` ([SharbhDev/prangri](https://github.com/SharbhDev/prangri)).

### Shulni (`sn`) Track B Language Boundary

* **Offline Track B artifact transport:** `.srx-depot/` transports pinned `OQ-1` ISO C11 toolchain digests, `G8` `Stage 2a == Stage 2b` reproducible bootstrap binaries, `sn-base` and `sn-sys` source snapshots, and external `-fno-lto` `.a` PQC archives (`G17`).
* **Quarantine lane mapping:** Exact local pre-import `OQ-1` and `G8` SHA-256 matches qualify for Lane A auto-promotion. `.sn` source diffs route to Lane B human review. Unpinned C11 emit outputs stay in Lane C quarantine.
* **Stage 1 ISO C11 crypto wall:** `sn-emit-core` (`-std=c11 -pedantic-errors -Werror`) never compiles bundle signing, hashing, `subtle`, `zeroize`, `HostOsSlab`, or `McuStaticVault` code.
* **Embedded target boundary:** `RP2350` devices (`G5`/`G17`: `<= 256 KiB` static SRAM, `<= 24 KiB` PQC SRAM, `<= 64 KiB` Flash) receive verified firmware images strictly over offline USB or SWD. Linux ARM SBC hosts run `srx doctor --airgap` with identical exit codes (`11` and `13`).
* **Artifact routing:** Route future `.sn` compiler changes for offline bundles to `SharbhDev/shulni`.

### Prangri (`pn`) GUI Toolkit Boundary

* **Zero-dependency offline UI contract:** All air-gap UI views (`AirgapLocal` badge, `HostRadioAdvisory`, Lane B ANSI/BiDi-stripped diffs, and `AirgapExportReceipt` confirmations) emit strictly as semantic `srx-kit` `ViewModel` and `UiIntent` records across `StranglerSeam` (`G16` additive-only `N-1` decoders).
* **Dual-backend parity:** Both `SRX_GUI_BACKEND=gpui` and Track B `SRX_GUI_BACKEND=srx-sbc` (`<= 32 MiB` idle `VmRSS` on `512 MiB` ARM SBCs per `G4`) render offline with zero network calls and zero web font fetches.
* **Toolkit isolation wall:** `srx-sbc` and `srx-gui` never link `srx-sys/depot`, `srx-pqc-sys`, or `CoreBluetooth`.
* **Artifact routing:** Route future `srx-sbc` and `srx-gui` air-gap widget work to `SharbhDev/prangri`.

## Consequences

### Positive

* Delivers verifiable zero-RF readiness (`SARIF`) and `G17.5` signed offline media transfers inside the `44`-crate cap.
* Keeps `srx-audit.db` frozen, `srxd` free of transfer dependencies, and Track A decoupled from Track B.
* Prevents BadUSB two-pass TOCTOU, encoded secret leaks, and transient USB receipt burns.
* Provides one consistent offline transfer path for Track A Rust, Track B `Shulni` (`OQ-1`/`G8`/`G17`), and `Prangri` `StranglerSeam` UI backends.

### Trade-offs and Mitigations

* **No `X-Wing` encrypted offline mailboxes in `v0.2.0`:** `srx-pqc-sys` exports only `srx_pqc_xwing_combine` today. Mitigated by signed plaintext `< 4 KiB` `SyncFrontier` waterlines and deferring encrypted mailboxes until encap/decap/AEAD symbols land.
* **Manual media handling:** Physical USB steps add operator effort. Mitigated by deterministic `.srx-depot/` layouts, Lane A auto-promotion for exact local pins, and `srx depot sync`.
* **External `.a` build requirement:** `srx-pqc-sys` remains excluded from the Cargo workspace. Mitigated by fail-closed refusal when the prebuilt archive is absent.

## First-Party Library and Fork Path

* Keep `.srx-depot/` framing, `manifest.toml` checks, and `HardenedGitRunner` first-party (`Apache-2.0`, `#![forbid(unsafe_code)]` outside the narrow `srx-pqc-sys` FFI seam).
* Reuse workspace `StreamingSecretScrubber`, `ConfinedDir`, `WeightProvenance`, and `is_allowed_hub_spdx`.
* Swap `srx-pqc-sys` to future pure-Rust audited `ML-DSA-65` crates behind the same `G17.5` wrapper trait when licensing and constant-time gates pass.

## Future Enhancements

* Add optional `bao-tree` streaming verification for lossy wireless links under [ADR-0018](./0018-proximity.md).
* Add `X-Wing` sealed-sender offline mailboxes once `srx-pqc-sys` exports encap, decap, and AEAD symbols.
* Add optional `mls-rs` application frames in `v0.4.0` without running MLS `Commit` frames offline.
* Add optical QR bootstrap for `< 4 KiB` signed `SyncFrontier` waterlines.

## Alternatives Rejected

* **Dual `SRXB\x01` single-file container:** Rejected because it duplicates `.srx-depot/` and adds unspecified parser surface.
* **Include `bao-tree` in `v0.2.0`:** Rejected because removable media reads are sequential local streams.
* **Store `consumed_export_receipts` inside `srx-audit.db`:** Rejected because `srx-audit.db` is frozen at `user_version = 1` (`7` tables, `14` triggers).
* **Extend `WeightSidecar` with `spdx_license`:** Rejected because `WeightProvenance` already stores `license_spdx`.
* **Two-pass `srx bundle verify`:** Rejected because it introduces BadUSB TOCTOU between check and import.
* **Compile bundle crypto in `Shulni` Stage 1 ISO C11:** Rejected because optimizing C11 breaks constant-time and `zeroize` guarantees (`ADR-0009`).

## Exit Trigger

Re-open this ADR when any of the following occurs:

1. `srx-pqc-sys` ships audited encap, decap, and AEAD symbols enabling `X-Wing` encrypted offline mailboxes.
2. `srx-sys/src/depot.rs` exceeds bounded `<= 16 MiB` streaming RAM on a `>= 600 MiB` fixture or leaks transfer deps into `srxd`.
3. `Shulni` reaches `OQ-5` (native emitters vs. permanent ISO C11) or `G14` archives `srx-sbc`, requiring updates to the Trinity artifact routing rules.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces monotonic `inv-13a`–`inv-13d` checks across all `EgressTier` values. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability-scoped authority gates offline bundle exports behind explicit single-use receipts. |

## Cross-References

* [Zero-RF Air-Gap Design](../design/airgap.md)
* [Orthogonal BLE 5 Proximity Mesh Design](../design/proximity.md)
* [ADR-0009: Two-Track Architecture (Shulni and Prangri)](./0009-shulini.md)
* [ADR-0010: Track A PQC Trust Plane](./0010-pqc.md)
* [ADR-0015: Unified Plugin Ecosystem](./0015-plugin.md)
* [ADR-0016: Content-Verified Blob and Torrent Distribution](./0016-blobs.md)
* [ADR-0018: Orthogonal BLE 5 Proximity Mesh](./0018-proximity.md)
* [Shulni Design Pointer](../design/shulini.md)
* [Prangri GUI Design Pointer](../design/gui.md)
