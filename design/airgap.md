# Zero-RF Air-Gap Operation and Offline Transfer Bundles

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed (Post-Review Revision)
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9
* **Target Release:** `v0.2.0` ([ADR-0017](../adr/0017-airgap.md); paired with `v0.3.0+` [proximity.md](./proximity.md) / [ADR-0018](../adr/0018-proximity.md))
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Proximity Mesh](./proximity.md) | [Blob Distribution](./blobs.md) | [Marketplace](./marketplace.md) | [Unified Plugins](./plugins.md) | [ADR-0002](../adr/0002-crdt.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0015](../adr/0015-plugin.md) | [ADR-0016](../adr/0016-blobs.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0018](../adr/0018-proximity.md) | [Shulni Pointer](./shulini.md) | [Prangri GUI Pointer](./gui.md) | [P-02](../principles/confinement.md) | [P-04](../principles/determinism.md) | [P-08](../principles/offline.md)

---

## Overview

Air-gapped developer workstations operate with zero IP egress and zero RF radios. Teams still need to move Git repositories, `loro` CRDT snapshots, offline mailboxes, verified model weights, and vendored Cargo crates across physical media.

This document specifies zero-RF `AirgapLocal` verification and signed `.srx-depot/` offline transfer bundles for Sharbh `v0.2.0`. It keeps `srx-audit.db` frozen, stays inside the `44`-crate workspace cap, and separates offline media transfers from `v0.3.0+` [proximity.md](./proximity.md).

---

## The Problem

Five live repository gaps block safe air-gapped operation today:

1. **False positive in `HostSandboxProbe`:**
   In [probe.rs](../crates/srx-sandbox-sys/src/probe.rs#L92), Linux computes `can_enforce_airgap_alone` from `has_kvm || landlock_abi >= 4 || has_bwrap`. That check accepts `bwrap` from `PATH` without verifying network-namespace enforcement. On macOS ([probe.rs](../crates/srx-sandbox-sys/src/probe.rs#L177-L203)), `has_apple_container` checks `container` in `PATH` and sets `can_enforce_airgap_alone: has_apple_container`.
2. **RAM-buffered tar writer and missing streaming open:**
   [tar.rs](../crates/srx-sys/src/tar.rs) supports `255 B` USTAR paths and `4,096 B` PAX paths, but buffers entries up to `64 MiB` per file and `256 MiB` total in RAM. [srx-onnx/src/lib.rs](../crates/srx-onnx/src/lib.rs) caps model reads at `MAX_ONNX_ARTIFACT_BYTES = 256 MiB`, which rejects `~600 MiB` models before hashing. `OsFs` also lacks a streaming `O_NOFOLLOW` open helper.
3. **Unprotected outbound bundle exports:**
   `LinearSecretMatcher` in [secrets.rs](../crates/srx-policy/src/secrets.rs) misses encoded secrets (`%XX`, `\u00XX`, hex, and base64). Without mandatory pre-pack scanning and replay-safe receipts, users can export secrets or binary blobs accidentally.
4. **No single-pass quarantine for untrusted media:**
   Removable USB media can deliver malicious Git hooks, tampered crates, or mismatched model weights. [runner.rs](../crates/srx-vcs/src/runner.rs) sets `core.hooksPath` to the null device and allows `protocol.file.allow=user`, so imports still need stricter Git hardening.
5. **Sequential slots after landed `ADR-0015` and `ADR-0016`:**
   Live `origin/main` accepts `ADR-0015` (`KERNEL_SCHEMA_VERSION = 5`, `inv-11a`–`inv-11d`) and `ADR-0016` (`BLOB_SWARM_V1 = 1 << 19`, `inv-12a`–`inv-12d`). Live [freeze.md](../features/freeze.md) assigns `FF-173` and `FF-174`. Live [secrets.rs](../crates/srx-policy/src/secrets.rs#L31-L35) already exports `ScrubStatus`.

---

## Goals

* **Zero-RF verification and live probe fix:**
  * Keep existing `EgressTier` discriminants (`0`, `1`, `2`) unchanged.
  * Add `IpEgress::{None = 0, LanVpnMesh = 1, InternetRelay = 2}` orthogonal to `AirgapLocal` policy enforcement.
  * Note that `AirgapLocal` forbids `v0.3.0+` Proximity Mesh (`inv-13d-airgap-excludes-proximity`), while `IpEgress::None` alone permits `PairedTeamDtn` in [proximity.md](./proximity.md).
  * Ship fail-closed `srx doctor --airgap` with deterministic exit codes and SARIF output.
* **Single offline depot format (`.srx-depot/`):**
  * Ship `.srx-depot/` directories containing immutable `<= 3.5 GiB` regular-file slices verified with `BLAKE3` and `SHA-256`.
  * Cut the duplicate `SRXB\x01` container format.
  * Defer `bao-tree` verified streaming to `v0.3.0+` lossy wireless links.
* **Hybrid PQC manifest signatures:**
  * Sign every bundle manifest with detached `id-MLDSA65-Ed25519-SHA512` (`G17.5`, `COMPSIG_SIG_BYTES = 3,405` bytes) via `srx-pqc-sys` ([composite.rs](../crates/srx-pqc-sys/src/composite.rs)).
  * Isolate the `unsafe` FFI wrapper outside `#![forbid(unsafe_code)]` crates `srx` and `srx-sys`.
* **Pre-pack secret screening and replay-safe receipts:**
  * Reuse `StreamingSecretScrubber` (`crates/srx-sandbox/src/scrub.rs`) across staged files, Git commit/tag metadata, ref names, `loro` op-log history, and `.crate` archives.
  * Classify binary or non-UTF-8 payloads as `ExportScanClass::OpaqueUnscannable`.
  * Require a single-use signed `AirgapExportReceipt` for tainted or `OpaqueUnscannable` exports across all `EgressTier` modes.
* **Three-lane `0700` quarantine promotion:**
  * Verify `manifest.toml`, `manifest.sig`, revocation epoch, and free disk quota before copying slice bytes.
  * Route imports through Lane A (auto-promote exact local pins), Lane B (UI-sanitized review), or Lane C (hardened quarantine staging).
* **Schema and workspace hygiene:**
  * Keep `srx-audit.db` frozen (`7` `STRICT` tables, `14` `ABORT` triggers, `user_version = 1`).
  * Store non-rewindable `consumed_receipts` and `quarantine_imports` in `srx-kernel.db` `KERNEL_V6_USER_VERSION = 6` (after `ADR-0015` `v5`).
  * Gate `depot.rs` behind non-default Cargo feature `--features depot` so `srxd` links zero transfer dependencies.

---

## Non-Goals

* **Proximity wireless transports:** No BLE, `ProximityPosture`, `CarrierPeer`, `PROXIMITY_V1`, or Bluetooth crate bans in `v0.2.0` (owned by `v0.3.0+` [proximity.md](./proximity.md)).
* **Duplicate single-file bundle container:** No `SRXB\x01` container format in `v0.2.0`.
* **Offline encrypted mailboxes:** No `X-Wing`/`SenderChain` offline mailboxes until `srx-pqc-sys` exports encap, decap, and AEAD symbols.
* **Multi-file ONNX external data:** No protobuf parser for external tensor sidecars in `v0.2.0` Lane A auto-promotion.
* **Global `baseline.cedar` inversion:** Replacing `base-permit-safe-defaults` requires a separate ADR.
* **Unrelated drift or downgrade migration:** No `ssh-key` crate, no unrelated `srx-proto` discriminant edits, and no `srx config migrate --downgrade` (`VERSION` is `0.0.1`).
* **Animated QR transport or `bao-tree`:** Deferred beyond `v0.2.0`.

---

## Glossary of Key Terms

* **`AirgapLocal`:** Strict zero-IP, zero-RF policy mode inside `EgressTier` (`0`).
* **`COB`:** Collaborative Object stored under Git refs (`ADR-0002`).
* **`Degraded-Queued`:** Offline queue state when a peer cannot reach `srx-relay`.
* **`ExportScanClass`:** Bundle scan enum (`Clean`, `MatchedSecret`, `OpaqueUnscannable`), distinct from `srx-policy::secrets::ScrubStatus`.
* **`HolisticCheckpoint`:** Atomic snapshot across `srx-kernel.db` and `srx-audit.db` (`ADR-0015`).
* **`OrgMdm`:** Organization-managed device policy layer holding signing authority for export overrides.
* **`TrustedRepoHead`:** Repo `HEAD` commit verified against pinned `SSHSIG` keys (`ADR-0015`).
* **`Tier1MicroVm` / `Tier2OsSandbox`:** MicroVM isolation (`KVM`/WHP/`container`) versus OS process sandbox (`Landlock`/Seatbelt/AppContainer).
* **`TrustRank`:** Ordered peer/input trust level checked by `Cedar` rules.
* **`actionConsumesTaintedInput` / `humanApproved`:** `Cedar` `SecurityContext` booleans indicating untrusted input lineage and explicit human confirmation.

---

## Open Questions

* **ADR slot order (Resolved):** Accepted records land in order as [ADR-0017](../adr/0017-airgap.md), [ADR-0018](../adr/0018-proximity.md), [ADR-0019](../adr/0019-licensing.md), and [ADR-0020](../adr/0020-commercial.md).
* **`CapFlags` bit `19`:** Both [blobs.md](./blobs.md) (`BLOB_SWARM_V1`) and [marketplace.md](./marketplace.md) (`MARKET_V1`) claim `1 << 19` while live [version.rs](../crates/srx-proto/src/version.rs) ends at `PLUGIN_V1 = 1 << 18`. This design tentatively proposes `1 << 21` for `AIRGAP_BUNDLE_V1` pending `version.rs` reconciliation.

---

## Critical User Journeys (CUJs)

### CUJ 1: Verify Zero-RF Host Readiness Before Air-Gap Session

* **Given:** A developer switches a workstation to `AirgapLocal`.
* **When:** The user runs `srx doctor --airgap --sarif`.
* **Then:**
  * The command checks active routes, interfaces, proxy variables, updater settings, and `HostSandboxProbe`.
  * On Linux with verified `KVM` or `Landlock ABI >= 4` and zero active routes, it exits `0`.
  * On `Tier2OsSandbox` macOS (Seatbelt without verified `container`) or Windows (AppContainer), it exits `10` unless `--advisory` is passed.

### CUJ 2: Export Clean Project Snapshot to Removable Media

* **Given:** A repository contains clean source commits, `loro` CRDT snapshots, and a single-file pinned model weight.
* **When:** The user runs `srx bundle export --out /media/usb/depot`.
* **Then:**
  * `StreamingSecretScrubber` scans all staged files, Git commit/tag metadata, ref names, and `loro` history.
  * The tool builds `.srx-depot/` locally with `<= 3.5 GiB` slices, `manifest.toml`, and detached `manifest.sig` (`G17.5`, `3,405` bytes).
  * After local seal succeeds, the tool copies the sealed directory to removable media.

### CUJ 3: Export Tainted or Binary Payload with Single-Use Receipt

* **Given:** Case A holds clean text derived from tainted input. Case B holds an `OpaqueUnscannable` binary blob.
* **When:** The user attempts `srx bundle export`.
* **Then:**
  * Both cases fail closed across all `EgressTier` values unless a valid single-use `AirgapExportReceipt` binds `manifest_commitment_xof48`.
  * Case B additionally requires `OrgMdm` policy authorization (`inv-13b-bundle-export-opaque-block`).
  * Only after local sealing succeeds does `srx-kernel.db` commit `receipt_id` into `consumed_receipts`.

### CUJ 4: Import and Promote Bundle Across Three Quarantine Lanes

* **Given:** An operator inserts removable media containing `.srx-depot/`.
* **When:** The user runs `srx bundle import --in /media/usb/depot`.
* **Then:**
  * Sharbh parses capped `manifest.toml`, verifies `manifest.sig`, checks `ADR-0015` revocation epoch, and reserves disk quota before copying slice bytes.
  * Slices stream once into `$XDG_DATA_HOME/srx/quarantine/<import_id>/` (`0700`) with `BLAKE3` and `SHA-256` verification.
  * Lane A auto-promotes exact local-pin matches (`Cargo.lock` pre-import checksums or pinned single-file models); Lane B opens ANSI/BiDi-stripped review; Lane C holds untrusted Git bundles under `HardenedGitRunner`.

---

## Technical Plan (Architecture)

### 1. System Topology and Feature-Gated `depot` Boundary

```mermaid
flowchart LR
    Cli["srx CLI (bundle export, import, inspect, promote, discard, doctor)"] --> Srxd["srxd Kernel (forbid unsafe_code, zero depot deps)"]
    Srxd --> Policy["srx-policy (Cedar inv-13a..13d, is_allowed_hub_spdx)"]
    Srxd --> KernelDb["srx-kernel.db v6 (consumed_receipts, quarantine_imports)"]
    Srxd --> AuditDb["srx-audit.db v1 (frozen 7 tables, append events)"]
    Cli --> Depot["srx-sys --features depot (streaming slice IO, O_NOFOLLOW)"]
    Depot --> Pqc["srx-pqc-bridge (narrow unsafe FFI to srx-pqc-sys G17.5)"]
    Depot --> Media["Removable Media (.srx-depot/, max 3.5 GiB slices)"]
```

`crates/srxd/Cargo.toml` unconditionally depends on `srx-sys`. Gating `depot.rs` behind non-default `--features depot` keeps `srxd` free of transfer code.

---

### 2. Decoupled Policy Posture and `Cedar` Invariants

Keep `EgressTier` discriminants (`0`, `1`, `2`) unchanged. Introduce `IpEgress::{None = 0, LanVpnMesh = 1, InternetRelay = 2}` for `v0.3.0+` interoperability:

* **`AirgapLocal`** forbids wireless proximity (`inv-13d-airgap-excludes-proximity`).
* **`IpEgress::None` alone** permits `v0.3.0+` `PairedTeamDtn` when `AirgapLocal` is not set.
* **`ConfigResolver::apply_layer`** (free function at `config.rs:774`) resolves layers monotonically so untrusted repo config cannot weaken `AirgapLocal`.

Add `BundleExport`, `BundleImport`, and `BundlePromote` actions plus `exportScanClass: String` and `laneAPinnedMatch: Bool` to `Srx::SecurityContext` in [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema).

New `forbid` rules in [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) (clear of `inv-11*` plugins and `inv-12*` blobs):

* `inv-13a-bundle-export-scrub-and-receipt`: Across **all** `EgressTier` modes, forbid `BundleExport` when `exportScanClass == "MatchedSecret"` or when `actionConsumesTaintedInput && !context.declassified`.
* `inv-13b-bundle-export-opaque-block`: Across **all** `EgressTier` modes, forbid `BundleExport` when `exportScanClass == "OpaqueUnscannable"` unless `OrgMdm` override plus single-use `AirgapExportReceipt` (`context.declassified`) are verified.
* `inv-13c-bundle-promote-quarantine`: Forbid `BundlePromote` for non-human principals (`Agent`, `Worker`, `Plugin`) unless `context.laneAPinnedMatch` is true.
* `inv-13d-airgap-excludes-proximity`: Reserved interlock forbidding `v0.3.0+` proximity actions whenever `context.axes.egressTier == "AirgapLocal"`.

Wire `BundleExport`, `BundleImport`, and `BundlePromote` into existing `inv-3`, `inv-4`, `inv-8`, and `inv-9` rules so tainted inputs, voice-only confirmations, unverified peers, and `Plan`/`Explore` modes cannot bypass policy. Note that `engine.rs` `protectedPath` applies to `WriteFile`/`MutatePlan` today; extend `build_context` and `PolicyContext` explicitly for bundle paths.

---

### 3. `.srx-depot/` Bundle Format, `manifest.toml`, and `G17.5` Signatures

Ship `.srx-depot/` only (no `SRXB\x01`). Directory layout:

* `manifest.toml` (capped at `256 KiB`, sorted keys, RFC 8785 / canonical UTF-8 byte serialization for signing)
* `manifest.sig` (detached `3,405`-byte `G17.5` `id-MLDSA65-Ed25519-SHA512` signature)
* `slices/part-NNNN.bin` (immutable regular files, `<= 3.5 GiB` each for FAT32 compatibility)
* `sync-frontier.toml` (optional signed plaintext `< 4 KiB` waterline summary; overflow forces full delta per repo)

Required `manifest.toml` fields:

* `format_version = 1`
* `bundle_id` (UUID v7 string)
* `created_unix_ns` (non-negative `i64`)
* `export_ttl_ns` (strictly `> 0`, default `7` days; reject if `created_unix_ns > now_ns` or `checked_add` overflows)
* `export_scan_class` (`"Clean"` | `"MatchedSecret"` | `"OpaqueUnscannable"`)
* `manifest_commitment_xof48` (`48`-byte hex-encoded `BLAKE3` XOF commitment covering canonical manifest bytes, slice digests, and optional `receipt_id`)
* `crl_epoch` (monotonic `u64` aligned with `ADR-0015` `plugin_taps.crl_epoch`)
* `slices` (ordered array of `{ name, byte_len, blake3_hex, sha256_hex }`)
* `entries` (ordered array of `{ kind, path, license_spdx, slice_ref }`)

**Signature FFI boundary:**
[srx-pqc-sys](../crates/srx-pqc-sys/src/composite.rs#L3) stays in `[workspace].exclude` (`-fno-lto` archive). Add one narrow `#[allow(unsafe_code)]` FFI wrapper module/binary seam outside `#![forbid(unsafe_code)]` `srx` and `srx-sys`. Call `srx_pqc_compsig_keypair`, `srx_pqc_compsig_sign`, and `srx_pqc_compsig_verify` with domain context `b"SRX-BUNDLE-MANIFEST-V1\0"`. Fail closed if the prebuilt `.a` archive is missing or signature length does not equal `COMPSIG_SIG_BYTES` (`3,405`).

---

### 4. Fail-Closed `srx doctor --airgap` and Live Probe Fixes

Fix [probe.rs](../crates/srx-sandbox-sys/src/probe.rs):

* **Linux (`probe.rs:92`):** Resolve `bwrap` strictly from fixed system paths (`/usr/bin/bwrap`), never arbitrary `PATH`. Do not set `can_enforce_airgap_alone = true` from `bwrap` presence alone unless netns unshare succeeds. Keep `has_kvm` and `landlock_abi >= 4` checks verified directly.
* **macOS (`probe.rs:177-203`):** Resolve Apple `container` strictly from fixed system paths (`/usr/local/bin/container` or `/usr/bin/container`). Seatbelt alone keeps `can_enforce_airgap_alone = false`.
* **Windows:** AppContainer and Job Objects keep `can_enforce_airgap_alone = false` (`Tier1MicroVm` required).

`srx doctor --airgap` composes with existing `Commands::Doctor` flags (`--sarif`, `--json`, `--verify-local`, `--state-dir`). Network and radio checks:

* Read Linux `/sys/class/net/*/operstate` and treat both `"up"` and `"unknown"` (used by `tun0`, `wg0`, and `tailscale0`) as active interfaces.
* Read `/proc/net/ipv6_route` and `/proc/net/route` for default routes.
* Check ambient egress config/env keys: `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `NO_PROXY`, `SRX_RELAY_URL`, `SRX_HUB_URL`, `SRX_UPDATE_CHECK`, and `telemetry.otlp.enabled`.
* Report `HostRadioAdvisory::{Clear, Active, Partial}` using existing OS crates (`windows-sys` on Windows, `IOKit`/interface scan on macOS, `/sys/class/rfkill` on Linux); emit `Partial` if platform radio APIs are unavailable.

Deterministic exit-code precedence (`highest` wins):

| Code | Priority | Condition |
| :--- | :--- | :--- |
| `13` | 1 | Active default IPv4/IPv6 route or `"up"`/`"unknown"` non-loopback interface |
| `10` | 2 | `can_enforce_airgap_alone == false` (`Tier2OsSandbox` without MicroVM); downgrades to warning under `--advisory` (`exit 0`, SARIF `warning`) |
| `12` | 3 | Ambient relay, proxy, updater, or OTLP egress configured |
| `11` | 4 | Active local radio detected (`HostRadioAdvisory::Active`) |
| `0` | 5 | Clean zero-RF air-gap state |

---

### 5. Pre-Pack `StreamingSecretScrubber`, `AirgapExportReceipt`, and Replay Ledger

Replace `LinearSecretMatcher` with `StreamingSecretScrubber` (`crates/srx-sandbox/src/scrub.rs`) to catch percent-encoded (`%XX`), Unicode-escaped (`\u00XX`), hex, and base64 secrets.

* **Scan scope:** Scan immutable staged OIDs and snapshots (preventing scan-to-pack TOCTOU), including file contents, Git commit/tag metadata, ref names, `loro` op-log history, and unpacked `.crate` entries.
* **No secret hashing:** Never persist `token_sha256_prefix_8hex` or any secret prefix hash. Do not cache `Clean` scan verdicts without a versioned `ruleset_hash`.
* **Receipt rules:**
  * Every export gets detached `manifest.sig`.
  * Tainted or `OpaqueUnscannable` exports additionally require one single-use `AirgapExportReceipt` containing `receipt_id`, `manifest_commitment_xof48`, `issuer_key_id`, `created_unix_ns`, and `export_ttl_ns`.
  * Seal `.srx-depot/` locally first. Commit `receipt_id` into `srx-kernel.db` `consumed_receipts` second. Copy the sealed bytes to removable media third. A transient USB write error never burns a receipt.
* **Frozen `srx-audit.db`:** Do not add tables to `srx-audit.db` (`user_version = 1`, `7` `STRICT` tables, `14` `ABORT` triggers). Emit an immutable `AuditCategory::OfflineTransfer` event row for export, import, promote, discard, and receipt consumption.

Store replay state in `srx-kernel.db` (`KERNEL_V6_USER_VERSION = 6`, after `ADR-0015` `v5`):

* `consumed_receipts`: non-rewindable `STRICT` table with `receipt_id TEXT PRIMARY KEY CHECK (length(receipt_id) <= 128)`, `manifest_commitment_hex TEXT NOT NULL CHECK (length(manifest_commitment_hex) = 96)`, `consumed_unix_ns INTEGER NOT NULL CHECK (consumed_unix_ns > 0)`, and `BEFORE UPDATE` / `BEFORE DELETE` `ABORT` triggers.
* `quarantine_imports`: non-rewindable `STRICT` table tracking `import_id`, `bundle_id`, `lane`, `state`, `crl_epoch`, `byte_size`, `created_unix_ns`, and length `CHECK` constraints.

---

### 6. Manifest-First `0700` Quarantine and Three-Lane Promotion

Drop two-pass `srx bundle verify` (prevents BadUSB TOCTOU). `srx bundle import` executes one ordered sequence:

1. Open and read `manifest.toml` (`<= 256 KiB`, `O_NOFOLLOW`), parse strictly, and check `export_ttl_ns`.
2. Verify detached `manifest.sig` (`G17.5`, `3,405` bytes) against pinned team trust anchors.
3. Check `crl_epoch` against `ADR-0015` `plugin_taps.crl_epoch`, `plugin_revocations`, and 3-state `crlState` (`Fresh | Stale | UnboundLocal`).
4. Reserve required disk quota on the destination mount (avoiding cross-device `EXDEV` failures during promotion).
5. Stream each slice once through `ConfinedDir` `O_NOFOLLOW` into `$XDG_DATA_HOME/srx/quarantine/<import_id>/` (`0700`), computing `BLAKE3` and `SHA-256` inline.
6. Delete partial quarantine directories on mismatch or EOF error.

Three promotion lanes:

* **Lane A (auto-promote):** Exact `SHA-256` match against **local pre-import** `Cargo.lock` checksums (never the bundle's copy) or single-file pinned model weights reusing `WeightProvenance.license_spdx`, `srx_policy::hub::is_allowed_hub_spdx`, and `OnnxModelKind::license()`. Reject multi-file ONNX external-data sidecars by default.
* **Lane B (human review):** Text diffs, `loro` snapshots, and `plan/` updates. Strip ANSI escapes, BiDi override characters, and control bytes before UI display.
* **Lane C (hardened quarantine):** Git bundles run inside `HardenedGitRunner` with `core.hooksPath=<null_device()>`, `transfer.fsckObjects=true`, empty `core.attributesFile`, disabled `filter.*` smudge/clean drivers, `protocol.file.allow=user`, and `rlimit` caps.

### 7. Trinity Coverage (`Shulni` and `Prangri`)

Per [ADR-0009](../adr/0009-shulini.md) and [ADR-0017](../adr/0017-airgap.md), Track A keeps zero build or runtime dependency on `./shulni` or `./prangri`.

* **`Shulni` (`sn`):** `.srx-depot/` transports pinned `OQ-1` ISO C11 toolchain digests, `G8` `Stage 2a == Stage 2b` reproducible bootstrap binaries, `sn-base`/`sn-sys` snapshots, and external `-fno-lto` `.a` PQC archives (`G17`). Exact local pre-import `OQ-1`/`G8` SHA-256 matches qualify for Lane A; `.sn` diffs go to Lane B; unpinned C11 emit outputs stay in Lane C. Stage 1 ISO C11 (`sn-emit-core`) never compiles signing, hashing, `subtle`, `zeroize`, `HostOsSlab`, or `McuStaticVault`. `RP2350` (`G5`/`G17`) receives verified firmware over offline USB or SWD only.
* **`Prangri` (`pn`):** All air-gap views (`AirgapLocal` badge, `HostRadioAdvisory`, Lane B ANSI/BiDi-stripped diffs, receipt confirmations) cross `StranglerSeam` (`srx-kit` `ViewModel`/`UiIntent`, `G16` additive-only `N-1` decoders). Both `gpui` and `srx-sbc` (`<= 32 MiB` idle `VmRSS` per `G4`) render offline with zero network calls, zero web font fetches, and zero `depot`/`CoreBluetooth` linkage.

---

## Alternatives Considered

### Alternative A: Dual `SRXB\x01` Single-File Container

* **Pros:** Offers one file on USB drives for users who prefer single-file copies.
* **Cons:** Duplicates `.srx-depot/`, adds parser attack surface, and lacks a binary framing specification.
* **Reason for Rejection:** Ship `.srx-depot/` slices only in `v0.2.0`.

### Alternative B: Including `bao-tree` Streaming Verification in `v0.2.0`

* **Pros:** Enables mid-file chunk resume over lossy transports.
* **Cons:** Removable media copies are sequential local reads; pulling `bao-tree` into `srx-sys` adds dependencies before `v0.3.0+` wireless needs exist.
* **Reason for Rejection:** Verify immutable slices sequentially with `BLAKE3` and `SHA-256`; defer `bao-tree` to [proximity.md](./proximity.md).

### Alternative C: Storing `consumed_export_receipts` Inside `srx-audit.db`

* **Pros:** Keeps all security records inside one database file.
* **Cons:** Breaks the frozen `srx-audit.db` schema contract (`7` `STRICT` tables, `14` `ABORT` triggers, `user_version = 1`).
* **Reason for Rejection:** Store non-rewindable `consumed_receipts` in `srx-kernel.db` `v6` and emit append-only `audit_events` rows.

### Alternative D: Extending `WeightSidecar` with `spdx_license`

* **Pros:** Keeps license metadata beside file hashes.
* **Cons:** `WeightSidecar` ([cas.rs](../crates/srx-llm/src/cas.rs#L89-L96)) intentionally excludes provenance, while sibling `WeightProvenance` (`provenance.json`) already stores `license_spdx`.
* **Reason for Rejection:** Reuse `WeightProvenance.license_spdx` and `is_allowed_hub_spdx`.

### Alternative E: Two-Pass `srx bundle verify` Before `srx bundle import`

* **Pros:** Allows dry-run checks before touching disk.
* **Cons:** Encourages BadUSB TOCTOU where a device swaps bytes between verification and import.
* **Reason for Rejection:** Use `srx bundle inspect` for manifest-only checks and single-pass `srx bundle import` for verified staging.

---

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| BadUSB swaps bytes between check and import | Medium | High | Remove `verify`; stream slices once after manifest/signature check into `0700` quarantine. |
| Encoded secret escapes export scan | Medium | High | Use `StreamingSecretScrubber` over immutable staged snapshots; block `OpaqueUnscannable` without `OrgMdm` + receipt. |
| Transient USB error burns single-use receipt | High | Low | Seal bundle locally before committing `consumed_receipts` row, then copy to media. |
| `srx-pqc-sys` archive absent on build host | Medium | High | Fail closed when `.a` is missing; do not fall back to classical-only signatures. |
| Cross-device `EXDEV` during promotion | Medium | Low | Reserve quota and stage quarantine on the destination mount when possible; otherwise copy atomically with fsync. |
| `srxd` binary bloats with transfer code | Low | Medium | Gate `depot.rs` behind non-default `--features depot` and assert zero transfer deps in `cargo tree -p srxd`. |

---

## Strategic Frameworks (`AGENTS.md` §3)

### SWOT Analysis

| Dimension | Assessment |
| :--- | :--- |
| **Strengths** | Pure-Rust streaming verification, `G17.5` hybrid PQC signatures, frozen `srx-audit.db`, and reuse of `StreamingSecretScrubber` and `HardenedGitRunner`. |
| **Weaknesses** | No `X-Wing` offline encrypted mailboxes until `srx-pqc-sys` expands; manual USB workflows require physical media handling. |
| **Opportunities** | Serves regulated defense, banking, and classified engineering teams blocked from SaaS ADEs. |
| **Threats** | BadUSB firmware attacks, compromised upstream `.crate` tarballs, and OS-level `Tier2OsSandbox` Mach/XPC bypasses. |

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Forged bundle manifest on USB drive | Detached `G17.5` `id-MLDSA65-Ed25519-SHA512` signature against pinned team anchors. |
| **Tampering** | Modified slice bytes or symlink attack | Inline `BLAKE3` + `SHA-256`, `O_NOFOLLOW`, `0700` quarantine, `HardenedGitRunner`. |
| **Repudiation** | Disputed secret override export | Non-rewindable `consumed_receipts` in `srx-kernel.db` `v6` + `audit_events` row. |
| **Information Disclosure** | Leaked token inside exported diff or metadata | `StreamingSecretScrubber` + zero secret prefix hashing + `OpaqueUnscannable` block. |
| **Denial of Service** | Giant manifest or disk-filling slice flood | `256 KiB` manifest cap, `3.5 GiB` slice cap, pre-copy quota reservation, orphan GC. |
| **Elevation of Privilege** | Malicious repo weakens `AirgapLocal` | Monotonic `ConfigResolver::apply_layer` + immutable `Cedar` `inv-13a`–`inv-13d`. |

### Competitive Positioning and TCO

| Metric | SaaS ADEs | Ad-hoc USB Scripts | Sharbh `.srx-depot/` |
| :--- | :--- | :--- | :--- |
| Zero-RF operation | Unavailable | Manual | Built-in (`srx doctor --airgap`) |
| PQC manifest signing | None | Manual GPG | `G17.5` (`3,405 B` detached sig) |
| Secret screening | Cloud-side | Rare | Local `StreamingSecretScrubber` |
| Maintenance cost | SaaS seat fees | High script drift | Single feature-gated Rust module |

### Jobs-to-be-Done, Personas, and Switching Costs

* **Personas:** Classified systems engineer (needs provable zero-RF readiness); air-gap release custodian (needs tamper-evident crate/model import); security auditor (needs `SARIF` reports and non-rewindable receipt logs).
* **Switching cost:** Low; teams replace fragile shell/rsync scripts with one `srx bundle` CLI and keep standard Git/Cargo artifacts inside `.srx-depot/`.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Detection | Action |
| :--- | :--- | :--- | :--- |
| `manifest.sig` invalid | Critical | `srx_pqc_compsig_verify` | Reject before copying any slice bytes. |
| Slice hash mismatch mid-stream | High | Inline `BLAKE3`/`SHA-256` | Delete `0700` quarantine directory; exit non-zero. |
| `crlState == Stale` on import | High | `ADR-0015` revocation check | Block Lane A auto-promote; require human decision. |
| Abandoned `.staging/` temp files | Low | `kernel_db::run_orphan_gc` | Remove files older than TTL with no active lock. |

### Go-to-Market (GTM) Strategy

* Ship `srx doctor --airgap` and `.srx-depot/` as part of the `v0.2.0` `Apache-2.0` core release.
* Target regulated engineering teams migrating from manual tarball workflows.
* Highlight verifiable `SARIF` zero-RF checks, `G17.5` PQC signatures, and zero telemetry defaults.

---

## Non-Functional Requirements

* **Security:** Fail closed on missing `.a` archive, invalid signatures, non-regular files, symlinks, and encoded secrets. Zero secret hashes stored in logs or SQLite.
* **Performance:** Streaming `O_NOFOLLOW` hashing uses bounded buffers (`<= 16 MiB` RAM) regardless of `3.5 GiB` slice or `600 MiB` model sizes. `srxd` adds `0` bytes of transfer code without `--features depot`.
* **Compatibility:** `#[serde(default)]` provides forward compatibility only; bump `format_version` for breaking manifest changes.
* **Telemetry:** `telemetry.otlp.enabled = false`. Local `SpanBucket::OfflineTransferIo = 6` emits timing only, never file paths or payloads.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces monotonic `inv-13a`–`inv-13d` checks across all `EgressTier` values. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability-scoped authority gates offline bundle exports behind explicit receipts. |

---

## Additional Resources

* [Orthogonal BLE 5 Proximity Mesh](./proximity.md) (`v0.3.0+`, proposed `adr/0018-proximity.md`)
* [Content-Verified Blob Distribution](./blobs.md) (`ADR-0016`)
* [Unified Plugin Ecosystem](./plugins.md) (`ADR-0015`)
* [ADR-0010: Track A PQC Trust Plane](../adr/0010-pqc.md)
* [P-02: Capability Confinement](../principles/confinement.md)

## Future Improvements

* **Optional `bao-tree` streaming (`v0.3.0+`):** Add incremental leaf verification when lossy wireless links ([proximity.md](./proximity.md)) require mid-file resume.
* **Encrypted offline mailboxes (`v0.3.0+`/`v0.4.0`):** Add `X-Wing` sealed-sender offline mailboxes once `srx-pqc-sys` exports encap, decap, and AEAD symbols.
* **Optional `mls-rs` application frames (`v0.4.0`):** Support group-encrypted application frames without running MLS `Commit` frames offline.
* **Optical QR bootstrap:** Exchange `< 4 KiB` signed `SyncFrontier` waterlines optically when removable media is unavailable.

---

## Detailed Implementation Plan

### Phase 1: Wire Types, Schema, Policy, and Audit Arms

1. **`crates/srx-proto/src/version.rs`, `surfaces.rs`, `policy.rs` (`Modify`):**
   * Reserve `CapFlags::AIRGAP_BUNDLE_V1 = 1 << 21` (proposed; clear of `1 << 19` `BLOB_SWARM_V1` and `1 << 20` `MARKET_V1`).
   * Add `EXT_TAG_OFFLINE_DEPOT_ID = 0x0003`.
   * Reserve `rpc_kind` opcodes `0x0A02..=0x0A08` (`CMD_BUNDLE_EXPORT = 0x0A02`, `CMD_BUNDLE_IMPORT = 0x0A03`, `CMD_BUNDLE_INSPECT = 0x0A04`, `CMD_BUNDLE_PROMOTE = 0x0A05`, `CMD_BUNDLE_DISCARD = 0x0A06`, `CMD_DEPOT_SYNC = 0x0A07`, `CMD_DOCTOR_AIRGAP = 0x0A08`). Keep `0x0A10..=0x0A1A` clear for `ADR-0016` `blobs.md`.
   * Add `SpanBucket::OfflineTransferIo = 6` and update `ActiveSpanBuckets` (`surfaces.rs:571`).
   * Add `IpEgress::{None = 0, LanVpnMesh = 1, InternetRelay = 2}`, `ExportScanClass::{Clean = 0, MatchedSecret = 1, OpaqueUnscannable = 2}`, `QuarantineLane::{AutoPinned = 1, HumanReview = 2, Hardened = 3}`, `HostRadioAdvisory::{Clear = 0, Active = 1, Partial = 2}`, and `AirgapExportReceipt`. Keep `srx-policy::secrets::ScrubStatus` unchanged.
2. **`crates/srx-policy/schema/srx.cedarschema`, `policies/baseline.cedar`, `src/engine.rs` (`Modify`):**
   * Add `BundleExport`, `BundleImport`, `BundlePromote`, `exportScanClass`, and `laneAPinnedMatch` to schema and `PolicyContext`.
   * Add `inv-13a` through `inv-13d` and wire bundle actions into `inv-3`, `inv-4`, `inv-8`, and `inv-9`.
3. **`crates/srx-store/src/ddl.rs`, `src/audit_db.rs`, `src/kernel_db.rs`, `crates/srx-kernel/src/audit.rs` (`Modify`):**
   * Keep `srx-audit.db` frozen at `user_version = 1`.
   * Add `AuditCategory::OfflineTransfer` and update exhaustive `match` arms in `audit_db.rs:1407-1442` (`audit_category_name`, `parse_audit_category`).
   * Add `KERNEL_V6_USER_VERSION = 6` (after `ADR-0015` `v5`) with `STRICT` `consumed_receipts` and `quarantine_imports`, length `CHECK` constraints, and `ABORT` triggers.
   * Hook `.staging/` TTL cleanup into `kernel_db::run_orphan_gc` with lock checks and `GcReport` output.

### Phase 2: Streaming IO, Probe Fixes, and PQC Seam

4. **`crates/srx-sandbox-sys/src/probe.rs` and `Cargo.toml` (`Modify`):**
   * Restrict `bwrap` (line `92`) and Apple `container` (lines `177-203`) lookups to fixed system paths.
   * Add `HostRadioAdvisory` probes using `windows-sys` (already in workspace) on Windows, `/sys/class/rfkill` on Linux, and optional `IOKit`/interface scan on macOS (`Partial` fallback).
5. **`crates/srx-sys/Cargo.toml`, `src/lib.rs`, `src/depot.rs`, `src/fs.rs` (`Modify` / `Create`):**
   * Add non-default feature `depot = []`. Gate `src/depot.rs` on `#[cfg(feature = "depot")]` so `srxd` compiles zero depot code.
   * Add streaming `O_NOFOLLOW` open helper on `ConfinedDir`/`OsFs`.
   * Implement `.srx-depot/` slice writing, `256 KiB` manifest cap, manifest-first import verification, quota reservation, `EXDEV` handling, and `BLAKE3`/`SHA-256` streaming.
6. **`crates/srx-llm/src/cas.rs`, `crates/srx-onnx/src/lib.rs`, `crates/srx-vcs/src/runner.rs` (`Modify`):**
   * Reuse `WeightProvenance.license_spdx`, `is_allowed_hub_spdx`, and `OnnxModelKind::license()`. Leave `WeightSidecar` unchanged.
   * Decouple `MAX_ONNX_ARTIFACT_BYTES` (`256 MiB`) from streaming hash buffer (`<= 16 MiB` RAM). Reject multi-file ONNX external-data references in Lane A.
   * Harden `HardenedGitRunner` (`transfer.fsckObjects=true`, empty `core.attributesFile`, disabled `filter.*`, `rlimit` bounds).
7. **`srx-pqc-sys` narrow FFI wrapper (`Create` / `Modify`):**
   * Wrap `srx_pqc_compsig_{keypair,sign,verify}` (`G17.5`, `3,405` bytes) inside one narrow `#[allow(unsafe_code)]` seam outside `srx` and `srx-sys`. Fail closed when the `.a` archive is missing.

### Phase 3: CLI Surface and Secret Screening

8. **`crates/srx/Cargo.toml`, `src/main.rs`, `src/airgap.rs` (`Modify` / `Create`):**
   * Enable `srx-sys/depot` only inside `srx` (`srx-sys` default stays lean).
   * Implement `srx bundle export`, `srx bundle import`, `srx bundle inspect`, `srx bundle promote`, `srx bundle discard`, and `srx depot sync` (drop `srx bundle verify`).
   * Extend `Commands::Doctor` with `--airgap` and `--advisory`, reusing existing `--sarif`, `--json`, `--verify-local`, and `--state-dir`.
   * Wire `StreamingSecretScrubber` (`crates/srx-sandbox/src/scrub.rs`) over immutable staged snapshots, Git metadata, ref names, `loro` history, and `.crate` contents. Strip ANSI/BiDi/control bytes on Lane B output.

### Phase 4: Verification Tests

9. **Named test files (`Create`):**
   * `crates/srx-policy/tests/airgap_cedar.rs`: `inv-13a`–`inv-13d` across all `EgressTier` values, `inv-3`/`4`/`8`/`9` wiring, and `OrgMdm` receipt overrides.
   * `crates/srx-store/tests/airgap_ledger.rs`: `consumed_receipts` `ABORT` triggers, `quarantine_imports` constraints, frozen `srx-audit.db` v1 assertion, and `run_orphan_gc` TTL cleanup.
   * `crates/srx-sys/tests/depot_streaming.rs`: `manifest.toml` cap, bad `G17.5` sig pre-copy rejection, `O_NOFOLLOW` symlink rejection, `EXDEV` fallback, and `<= 16 MiB` RSS streaming test.
   * `crates/srx/tests/airgap_cli.rs`: `CUJ 1`–`CUJ 4`, `srx doctor --airgap` exit-code precedence (`13 > 10 > 12 > 11 > 0`), `--advisory`, `inspect`, `discard`, `depot sync`, local pre-import `Cargo.lock` pin check, SPDX check, and USB failure preserving receipt.

### Phase 5: Docs, ADR, Specs, and Freeze Ledger

10. **Documentation updates (`Modify` / `Create`):**
    * `Modify` [design/airgap.md](./airgap.md) (this file) and [design/README.md](./README.md).
    * `Modify` [adr/0017-airgap.md](../adr/0017-airgap.md) (accepted and registered in [adr/README.md](../adr/README.md)).
    * `Modify` [specs/proto.md](../specs/proto.md), [specs/sandbox.md](../specs/sandbox.md), [specs/kernel.md](../specs/kernel.md), [specs/surfaces.md](../specs/surfaces.md), and [specs/verify.md](../specs/verify.md).
    * `Modify` [features/freeze.md](../features/freeze.md): append `FF-195` through `FF-199` (`IpEgress`/`inv-13*`, `.srx-depot/` format, `StreamingSecretScrubber` + receipts, `srx doctor --airgap` + probe fix, three-lane `0700` quarantine; `FF-175`–`FF-178` stay reserved for `design/sublime.md` and `FF-179`–`FF-194` cover Checkpoints `0I`/`0J`).

### Verification Plan

* `cargo tree -p srxd` (confirm zero `depot` transfer deps or `CoreBluetooth` linkage)
* `cargo test -p srx-policy --test airgap_cedar`
* `cargo test -p srx-store --test airgap_ledger`
* `cargo test -p srx-sys --features depot --test depot_streaming`
* `cargo test -p srx --test airgap_cli`
* On macOS, inspect `nm`/`otool -L` on `srxd` and `srx-ui` binaries to confirm zero `CoreBluetooth` or `CBCentralManager` symbols (zero TCC dialogs).
* Measure streaming import peak RSS (`/usr/bin/time -l` on macOS or `/usr/bin/time -v` on Linux) on a `>= 600 MiB` fixture and verify `<= 16 MiB` delta.
* `cargo xtask docs sync && cargo xtask docs check`
* `cargo xtask research check`
