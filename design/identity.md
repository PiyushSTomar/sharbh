# Sharbh Identity Core and Two-Vault Sync (`v0.2.0`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted (ADR-0025; v0.2.0 Core Slice Implemented)
* **Date:** `2026-12-24`
* **Standard:** ASD-STE100 Issue 9
* **Target Release:** `v0.2.0` (accepted [ADR-0025](../adr/0025-identity.md); amends [ADR-0002](../adr/0002-crdt.md) and [ADR-0010](../adr/0010-pqc.md) follow-on symbols)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Core Principles](../principles/README.md) | [Dedicated Platforms](./platforms.md) | [Business Model](./business.md) | [Settings Matrix](./settings.md) | [Compute Mesh](./mesh.md) | [Fidelity Morph](./morph.md) | [Benchmarks](./benchmarks.md) | [Collaboration Spec](../specs/collab.md) | [Surfaces Spec](../specs/surfaces.md) | [Kernel Spec](../specs/kernel.md) | [Sandbox Spec](../specs/sandbox.md) | [Protocol Spec](../specs/proto.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0015](../adr/0015-plugin.md) | [ADR-0016](../adr/0016-blobs.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0018](../adr/0018-proximity.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [ADR-0022](../adr/0022-mesh.md)

---

## Overview

Developers use Sharbh across Desktop, Mobile, Tablet, and TV surfaces. Today, `ui-state.v1.json` stays local to one host, and paired devices tie to a single daemon (`srxd`). Developers cannot share themes, layouts, or workspace bookmarks across devices without manual file copies.

This design defines the minimal `v0.2.0` **Sharbh Identity (`srx-id`)** core inside the frozen `44`-crate workspace. Every user starts offline in `AirgapLocal` mode with no account requirement (`P-08`). When a user opts in, Sharbh creates a local cryptographic identity (`SrxId`) backed by an offline root key, a causal DAG key log (`IdLog`), and a `32 B` Recovery Kit (`SRX-RK1-` header prefix).

Devices sync **two** encrypted vaults over existing `srx-collab` (`LocalCrdtStore`) and self-hosted `srx-relay` (`BlindMailbox`):

* **Appearance & Wallboard** (Vault `0`): non-executable UI preferences and `TvSanitizedView` status feeds. TV kiosks may read this vault only.
* **Workspace** (Vault `1`): pinned repository bookmarks, prompt templates marked untrusted, and advisory skill/plugin catalog lists.

Sensitive vaults (**Security Policy**, **Secrets**, **History & Memory**) and mobile ABI updates move to a `v0.3.0` follow-on ADR. Enterprise federation (`OIDC/JWKS`, `did:web`, multi-profile daemons, `X-Wing` envelope upgrade) moves to a `v0.4.0` follow-on ADR. A hosted `SharbhDev/id` service stays deferred behind a post-GA ADR trigger.

---

## The Problem

Four concrete barriers block safe multi-surface identity and preference sync in `v0.2.0`:

1. **No cross-device identity or preference sync exists:**
   `srx-collab` pairs devices directly to one `srxd` via `PeerIdentity` and `PairingTicket`. Visual preferences and pinned workspace bookmarks do not follow the user to a second laptop, tablet, or TV wallboard.
2. **A central hosted IAM breaks `P-08`, `ADR-0019`, and pre-GA economics:**
   A new `SharbhDev/id` repository breaks the `4`-submodule allowlist in `ADR-0019` and adds a 7th origin outside [platforms.md](./platforms.md). Operating a global `@handle` registry and custom OIDC Provider creates uptime, abuse, moderation, and GDPR obligations that violate the pre-GA no-SaaS boundary in [business.md](./business.md).
3. **Standard Rust IAM crates violate `deny.toml`:**
   `webauthn-rs*` carries `MPL-2.0`, and `samael/xmlsec` links C `openssl`, `xmlsec1`, and `libxml2`. `reqwest`, `openssl-sys`, and `aws-lc-rs` conflict with the pure-Rust `rustls` + `ring` baseline (`P-01`).
4. **Offline forks, symmetric TV keys, and linear logs create security bugs:**
   A linear `IdLog` keyed by `seq` collides when two offline devices add peers at the same time. A symmetric AEAD key on a TV kiosk lets a compromised TV forge display updates. A single unseparated design bundling five vaults, multi-profile daemons, and OIDC/JWKS creates unnecessary implementation risk before `v0.2.0` ships.

---

## Goals (`v0.2.0` Core Slice)

* **Zero-account startup:** Keep `AirgapLocal` default with no mandatory account, no added idle RSS when disabled, and no entitlement checks (`P-08`, `ADR-0020`).
* **Self-certifying `SrxId` and `NodeID` adoption:** Create `SrxId` locally from a genesis composite public key without double-encoding `Ed25519`. Cross-sign the existing host `NodeID` so live `srx-pty`, `paired_devices`, and Git COBs stay intact. Support reversible `srx id unlink`.
* **Three-role key custody and causal DAG `IdLog`:** Separate the Offline Root Signing Key, Delegated Device-Admin Key, and Per-Device Operational Key. Store `IdLog` as a hash-linked causal DAG (`entry_hash PRIMARY KEY`) with a revocation-dominates merge lattice.
* **Uniform `O(N)` `ChaCha20-Poly1305` multi-recipient envelope:** Wrap each vault DEK per active device plus static `PK_rec` (`age`-style stanzas; no `mls-rs`). Use classical `X25519` interim wrapping in `v0.2.0`, with deterministic derivation from the `32 B` `SRX-RK1-` seed so printed kits survive the `v0.4.0` `X-Wing` upgrade.
* **Two cryptographically isolated vaults:** Sync **Appearance & Wallboard** (Vault `0`, with detached non-`TvKiosk` writer signatures) and **Workspace** (Vault `1`, advisory bookmarks only) over `LocalCrdtStore` (`export_shallow_snapshot` + deltas) and `srx-relay` `BlindMailbox`.
* **Reuse existing workspace walls and stores:** Reuse `peer_identities` inside `srx-collab.db` (`user_version = 3`). Store only non-rewindable `identity_root`, `id_log_entries`, and `vault_epochs` in `srx-identity.db` (`STRICT`, `0600`, `O_NOFOLLOW`, `WAL`). Keep `ConfigLayer` (`#[repr(u8)]`), `SRX_MOBILE_ABI_VERSION = 1`, `srx-audit.db` (`v1`, `7` tables, `14` triggers), and the `44`-crate workspace intact.
* **Clean namespace reservations:** Reserve `adr/0025-identity.md`, `CapFlags::IDENTITY_V1 = 1 << 26`, `EXT_TAG_IDENTITY_CTX = 0x0006`, `SpanBucket::IdentitySync = 9`, `rpc_kind` `0x0D70..=0x0D78` (`0x0D79..=0x0D8F` reserved), `Cedar` `inv-16a..inv-16d`, `FF-217..=FF-222`, and `AuditCategory::IdentityEvent`.

---

## Non-Goals (`v0.2.0`)

* **No** `SharbhDev/id` repository, custom OIDC Provider, central `@handle` registry, or hosted `id.sharbh.dev`.
* **No** **Security Policy**, **Secrets**, or **History & Memory** vault sync in `v0.2.0` (deferred to `v0.3.0` ADR).
* **No** `did:web`, GitHub/Sigstore attestation, external OIDC/JWKS verifier, or `RFC 8628` Device Flow in `v0.2.0` (deferred to `v0.4.0` ADR).
* **No** `ConfigLayer::OrgSynced`, simultaneous multi-profile `srxd` daemons, or cross-profile VRAM lease counters in `v0.2.0` (rely on `XDG_DATA_HOME` or OS users).
* **No** `mls-rs`, `loro` crate additions, `SRX-SH1-` Shamir math, or extra dumb-storage backends (S3, R2, WebDAV, private Git) in `v0.2.0`.
* **No** `webauthn-rs*` (`MPL-2.0`), `samael` (C `openssl`/`xmlsec1`/`libxml2`), `reqwest`, `openssl-sys`, or `aws-lc-rs`.
* **No** changes to `SRX_MOBILE_ABI_VERSION = 1` (`adr/0018-proximity.md` keeps `v1` frozen).
* **No** HTTP, TLS, `iroh`, or `argon2` inside `srxd`, `srx-kernel`, `srx-store`, or `srx-proto` (`K-INV-15`).

---

## Glossary

* **`AirgapLocal`:** Default `EgressTier` that blocks all outbound network traffic (`P-08`).
* **`ApprovalReceipt`:** Signed human consent token bound to an action digest and expiry (`P-03`).
* **`BlindMailbox`:** Store-and-forward queue in `srx-relay` that holds encrypted `<= 64 KiB` blobs with a `14 d` TTL.
* **`COB`:** Signed Git Collaborative Object stored under `refs/sharbh/*` (`SSHSIG`).
* **`DEK`:** Data Encryption Key (`256`-bit random symmetric key per vault epoch).
* **`DeviceCert`:** Signed certificate that binds a host `NodeID`, `SurfaceKind`, and `vault_mask` to an `SrxId`.
* **`DSSE`:** Dead Simple Signing Envelope (`v1` PAE with Ed25519) used by `ADR-0014`.
* **`EncryptedPushBox`:** Fixed-ceiling (`<= 2,600 B`) AEAD wakeup envelope sent to mobile devices.
* **`IdLog`:** Append-only causal DAG of signed identity events (`Genesis`, `DeviceAdd`, `DeviceRevoke`, `RecoveryKeySet`).
* **`Interop`:** Sharbh verdict tier for optional external tools invoked out-of-process.
* **`NodeID`:** Existing host `Ed25519` public key used by `iroh` and `paired_devices`.
* **`OrgMdm`:** OS root-owned organization policy file at `ConfigLayer::OrgMdm = 4` (`P-02`).
* **`PCS`:** Post-Compromise Security (future epochs stay unreadable to revoked keys).
* **`PK_rec` / `SK_rec`:** Asymmetric Recovery Kit keypair derived from the `32 B` offline master seed (`SRX-RK1-` header prefix).
* **`SrxId`:** Immutable principal ID: `srx:id:<64-lowercase-hex-blake3>`.
* **`SSHSIG`:** OpenSSH signature format used for detached `COB` and Vault `0` writer signatures.
* **`StranglerSeam`:** Renderer-agnostic `ViewModel`/`UiIntent` trait boundary inside `srx-kit`.
* **`TOFU`:** Trust On First Use pinning on first verified contact.
* **`TUF`:** The Update Framework delegated signing hierarchy (`ADR-0014`).
* **`TvSanitizedView`:** Secret-free display projection allowed on shared TV kiosks.
* **`XOF`:** Extendable-Output Function (such as `SHAKE256` or `BLAKE3` XOF).

---

## Critical User Journeys (CUJs)

### CUJ 1: Zero-Account Start, Local `SrxId`, and Offline Recovery Kit

* **Given:** A developer runs Sharbh in `AirgapLocal` with an existing `NodeID`, live `srx-pty` sessions, `paired_devices`, and Git `COB`s.
* **When:** The developer runs `srx id init` and `srx id recovery export`.
* **Then:**
  * `SrxId` derives locally from a genesis composite key. The existing `NodeID` and `profile_hash` stay unchanged.
  * `srx id recovery export` prints an offline Recovery Kit with header prefix `SRX-RK1-` wrapping the `32 B` master seed (`~64` ASCII chars).
  * `LinearSecretMatcher` blocks `SRX-RK1-` from prompts, commits, and telemetry (`K-INV-12`).
  * `srx id unlink` detaches the host back to plain local mode with no loss of `srx-kernel.db`, `srx-audit.db`, or Git state.

### CUJ 2: Multi-Surface Pairing and Read-Only TV Kiosk Enrollment

* **Given:** A user owns a Desktop, a Laptop, and a shared office TV running `srx-ui --kiosk-tv`.
* **When:** The user runs `srx id device add` for the Laptop, and runs `srx id link-tv ABCD-1234` for the TV (scanning or typing the TV code).
* **Then:**
  * Desktop and Laptop sync Vault `0` (**Appearance & Wallboard**) and Vault `1` (**Workspace**) over `LocalCrdtStore` and `srx-relay`.
  * The TV receives Vault `0` DEKs only. Desktop and Laptop drop any Vault `0` frame signed by a `TvKiosk` key.
  * TV enrollment UI stays visually distinct from Action Step-Up QR prompts (`INV-SURF-10`). The owner revokes the TV from a trusted Desktop or Laptop, never by an unauthenticated tap on the TV.

### CUJ 3: Offline Fork and Device Revocation

* **Given:** Desktop and Laptop go offline. Desktop revokes a lost Tablet (`DeviceRevoke`) while Laptop adds a new workstation (`DeviceAdd`) from the same `IdLog` parent hash.
* **When:** Both hosts reconnect to `srx-relay`.
* **Then:**
  * Both entries persist inside the `id_log_entries` causal DAG (`entry_hash PRIMARY KEY`) with zero `seq` collision.
  * Deterministic merge applies `DeviceRevoke` over any concurrent `DeviceAdd` signed by the revoked key.
  * Affected vaults rotate `vault_epoch` by `max(parent_epochs) + 1`, wrap a fresh DEK to active devices plus static `PK_rec`, and emit `AuditCategory::IdentityEvent`.

### CUJ 4: Total Device Loss Recovery (`SK_rec`)

* **Given:** A user loses every paired device, then installs Sharbh on a fresh workstation and runs `srx id recovery import`.
* **When:** The user supplies the offline `SRX-RK1-` Recovery Kit.
* **Then:**
  * The fresh host derives `SK_rec` and the Offline Root Signing Key, unwraps Vault `0` and Vault `1` snapshots from `srx-relay`, and signs a new `DeviceAdd` for itself.
  * If the user loses both all devices **and** `SRX-RK1-`, old encrypted vault snapshots stay permanently unreadable (no server escrow exists).

---

## Technical Plan (Architecture)

### 1. Crate Topology (`44`-Crate Freeze and `K-INV-15` Preserved)

```mermaid
flowchart LR
    Surfaces["CLI / TUI / Desktop / TV (srx, srx-kit, srx-ui)"] -->|"srx-proto RPC (0x0D70..=0x0D78)"| Daemon["srxd (under 50 MiB RSS, zero TLS/HTTP/iroh)"]
    Daemon --> IdDb["srx-identity.db (0600, Non-Rewindable)"]
    Daemon --> Policy["srx-policy (Cedar inv-6, inv-16a..d, SRX-RK1-)"]
    Daemon --> Audit["srx-audit.db (v1, IdentityEvent)"]
    Daemon -->|"IPC"| Collab["srx-collab (LocalCrdtStore + srx-collab.db peer_identities)"]
    Collab -->|"O(N) ChaCha20-Poly1305"| Relay["srx-relay (BlindMailbox, EncryptedPushBox)"]
    Pqc["srx-pqc-sys (Excluded -fno-lto Archive)"] -.->|"v0.4.0 X-Wing"| Collab
```

| Crate | `v0.2.0` Responsibility | Preserved Wall |
| :--- | :--- | :--- |
| `srx-proto` | `#![no_std]` DTOs (`srx_proto::identity`), `CapFlags::IDENTITY_V1`, `EXT_TAG_IDENTITY_CTX`, `SpanBucket::IdentitySync`, `rpc_kind` `0x0D70..=0x0D78`, canonical JCS test vectors | Zero `std`/HTTP/TLS/`iroh` |
| `srx-policy` | `SyncVault` entity, `SyncVaultRead`/`SyncVaultWrite`/`BindIdentity` actions, `inv-6` TV exemption, `inv-16a..inv-16d`, `SRX-RK1-` in `SECRET_PREFIXES` | Zero `cvc5`, zero HTTP |
| `srx-kernel` + `srx-store` | `AuditCategory::IdentityEvent`, `IdentityStore` (`srx-identity.db`: `identity_root`, `id_log_entries`, `vault_epochs`, `vault_dek_wraps`) | `srx-audit.db` stays `v1`; `ConfigLayer` untouched |
| `srx-collab` + `srx-relay` | `LocalCrdtStore::export_shallow_snapshot`, `O(N)` `ChaCha20-Poly1305` envelope (`X25519` interim), detached Vault `0` writer signature verification, reuse `srx-collab.db` `peer_identities`, `BlindMailbox` + `EncryptedPushBox` | `#![forbid(unsafe_code)]`; `< 40 MiB` idle RSS |
| `srxd` | Route `0x0D70..=0x0D78` in `lib.rs::handle_rpc` / `server.rs`; emit `AuditCategory::IdentityEvent` and `AdeSpanEvent` | Zero HTTP/TLS/`iroh`/`argon2`; `< 50 MiB` RSS |
| `srx`, `srx-kit` | `srx id` CLI, `srx doctor --identity` (`CoreCommands::Doctor`), TV enrollment view models over `StranglerSeam` | `SRX_MOBILE_ABI_VERSION = 1` frozen; no `Prangri` crypto links |

### 2. Three-Role Key Custody and `IdLog` Causal DAG

* **Root Key Custody Split (no single online god-key):**
  1. **Offline Root Signing Key** (`id-MLDSA65-Ed25519-SHA512`, OID `1.3.6.1.5.5.7.6.48`, derived from the `32 B` offline master seed): lives inside the printed `SRX-RK1-` kit only. Signs `Genesis`, `RecoveryKeySet`, and emergency `DeviceRevoke`.
  2. **Delegated Device-Admin Signing Key** (`Ed25519`, held on hardware-trusted non-`TvKiosk` desktops/laptops): signs routine `DeviceAdd` and `DeviceRevoke` entries. Cannot sign `RecoveryKeySet`.
  3. **Per-Device Operational Key** (existing host `NodeID` `Ed25519`, adopted via `BindIntent`): signs `COB`s, `iroh` sessions, and detached Vault `0` writer signatures (when `surface != TvKiosk`).
* **`SrxId` Derivation (no double-encoding):**
  * `SrxId = BLAKE3("srx:id:v1\0" || composite_mldsa65_ed25519_pk)` (the `1,984 B` composite PK already contains the `32 B` `Ed25519` key per `ADR-0010`).
  * Formatted text form: `srx:id:<64 lowercase hex chars>`.
* **Domain Separation:**
  * Sign every `IdLog` entry over `b"SRX-IDLOG-ENTRY-V1\0" || rfc8785_jcs(entry_body)`.
* **Causal DAG Merge Rules (`id_log_entries`):**
  * Key every entry by `entry_hash` (`BLAKE3` over signed envelope), with `parent_hashes` referencing 0..N prior entries.
  * Concurrent valid `DeviceAdd` branches union cleanly.
  * Any `DeviceRevoke` dominates concurrent entries signed by the revoked key.
  * Conflicting `RecoveryKeySet` entries trigger `KeyEquivocationDetected` and halt vault rotation until an Offline Root signature resolves the branch.
* **Recovery Kit Format (`SRX-RK1-`):**
  * `SRX-RK1-` is a `< 32 B` ASCII armor **header prefix** registered in `srx-policy/src/secrets.rs` `SECRET_PREFIXES`.
  * Body holds the `32 B` master seed plus a `4 B` CRC32C checksum (Base32-encoded, `~64` chars total).
  * Deterministic KDF expands the `32 B` seed into both the `v0.2.0` `X25519` recovery keypair and the `v0.4.0` `X-Wing` recovery keypair. Printed kits survive the `v0.4.0` upgrade without reprinting.
  * If users request optional passphrase encryption of the exported kit file, invoke `srx-sandbox/src/kdf.rs` with explicit pinned `memory_kib = 65_536` (`64 MiB` × `MAX_CONCURRENT_KDF = 2` = `<= 128 MiB` peak, overriding the `512 MiB` ceiling).

### 3. Two-Vault `O(N)` Multi-Recipient Envelope (`ChaCha20-Poly1305`)

* **Single AEAD:** `ChaCha20-Poly1305` (`12 B` nonce, `16 B` tag). Associated data binds `(srx_id, vault_id, vault_epoch, vault_fmt_ver)`.
* **`O(N)` Recipient Stanzas (`age`-style; zero `mls-rs`):**
  * Each `VaultEpochHeader` holds `N` recipient stanzas (`N <= 16` devices plus `PK_rec`).
  * `v0.2.0` wraps the `32 B` DEK via `ring` `X25519` + `HKDF-SHA256` (classical interim wrap).
  * `v0.4.0` upgrades to `X-Wing` hybrid wrap (`srx-pqc-sys` exports `mlkem768_encapsulate`/`decapsulate` and `xwing_combine`; full AEAD wrapper lives in `srx-collab`).
* **Two Vaults (`v0.2.0`):**

| `vault_id` | Display Name | `Cedar` `vaultKind` | `CrdtStore` Doc ID | Allowed Readers | Writer Auth |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `0` | **Appearance & Wallboard** | `"AppearanceWallboard"` | `srx:vault:display:v1` | Desktop, Laptop, Tablet, Mobile, **TV** | Detached non-`TvKiosk` `Ed25519` sig required |
| `1` | **Workspace** | `"Workspace"` | `srx:vault:workspace:v1` | Desktop, Laptop, Tablet, Mobile (never TV) | Non-`TvKiosk` `DeviceCert` sig required |

* **Transport and Metadata Blindness:**
  * Export snapshots with `LocalCrdtStore::export_shallow_snapshot` from Day 1 (zero throwaway format).
  * Send deltas and snapshots through existing `srx-relay` `BlindMailbox` (`4 KiB` or `64 KiB` padded `BlindMailboxEnvelope`; larger snapshots chunk into `64 KiB` parts).
  * Keep `vault_id` and `vault_epoch` **inside** `EncryptedPushBox` ciphertext (`<= 2,600 B`). `srx-relay` and push providers see only an opaque `box_id` and ciphertext.

### 4. Wire Contracts, `Cedar` Text, and `srx-identity.db` Schema

* **Namespace Reservations (Verified Clear on `origin/main`):**
  * `CapFlags::IDENTITY_V1 = 1 << 26` (`morph` uses `23`; `mesh` uses `24–25`).
  * `EXT_TAG_IDENTITY_CTX = 0x0006` (non-critical TLV, `40 B` body: `srx_id: [u8; 32]` + `vault_epoch: u64` LE).
  * `SpanBucket::IdentitySync = 9` (`MeshOffload = 8`).
  * `rpc_kind` `0x0D70..=0x0D78` (`0x0D79..=0x0D8F` reserved):
    * `0x0D70` `CMD_ID_INIT` · `0x0D71` `CMD_ID_STATUS` · `0x0D72` `CMD_ID_UNLINK` · `0x0D73` `CMD_ID_DEVICE_LIST` · `0x0D74` `CMD_ID_DEVICE_ADD` · `0x0D75` `CMD_ID_DEVICE_REVOKE` · `0x0D76` `CMD_ID_LINK_TV` · `0x0D77` `CMD_ID_RECOVERY_EXPORT` · `0x0D78` `CMD_ID_VAULT_SYNC`
  * `FF-217..=FF-222`: `FF-217` `SrxId` genesis & `NodeID` adopt · `FF-218` DAG `IdLog` & 3-role keys · `FF-219` `SRX-RK1-` Recovery Kit · `FF-220` Vault `0` detached TV sig · `FF-221` Vault `1` Workspace sync · `FF-222` `srx id` CLI & `doctor --identity`.
* **Key `srx-proto::identity` DTOs (all `#[serde(deny_unknown_fields)]`, `#![no_std]` + `alloc`):**
  * `VaultId` (`#[repr(u8)]`, `AppearanceWallboard = 0`, `Workspace = 1`).
  * `IdLogKind` (`#[repr(u8)]`, `Genesis = 0`, `DeviceAdd = 1`, `DeviceRevoke = 2`, `RecoveryKeySet = 3`).
  * `SignerRole` (`#[repr(u8)]`, `OfflineRoot = 0`, `DeviceAdmin = 1`, `Operational = 2`).
  * `DeviceCert { srx_id: [u8; 32], node_id: [u8; 32], device_label: String, surface_kind: SurfaceKind, vault_mask: u8, role: SignerRole, issued_entry_hash: [u8; 32] }`.
  * `BindIntent { srx_id: [u8; 32], node_id: [u8; 32], sig_ed25519: [u8; 64] }`.
  * `IdLogEntry { entry_hash: [u8; 32], parent_hashes: Vec<[u8; 32]>, kind: IdLogKind, signer_role: SignerRole, signer_pk: Vec<u8>, payload_jcs: String, sig: Vec<u8> }`.
  * `RecipientStanza { recipient_id: [u8; 32], encap_pk: Vec<u8>, wrapped_dek: Vec<u8> }`.
  * `VaultEpochHeader { srx_id: [u8; 32], vault_id: VaultId, vault_epoch: u64, envelope_ver: u16, writer_node_id: [u8; 32], writer_sig: [u8; 64], stanzas: Vec<RecipientStanza> }`.
  * `IdentityFailureCode` (`#[repr(u8)]`, `AeadTagMismatch = 1`, `EpochRollbackRejected = 2`, `KeyEquivocationDetected = 3`, `TvWriteRejected = 4`, `AirgapBlocked = 5`).
* **`Cedar` Schema and Policy Text (`crates/srx-policy`):**
  * Add `entity SyncVault = { vaultId: String, vaultKind: String };` and action block:
    `action SyncVaultRead, SyncVaultWrite appliesTo { principal: [User, Peer], resource: [SyncVault], context: SecurityContext };`
    `action BindIdentity appliesTo { principal: [User], resource: [Peer], context: SecurityContext };`
  * Update `inv-6-tv-kiosk-wallboard-only`: forbid `TvKiosk` unless `action == Srx::Action::"ReadWallboard"` or `(action == Srx::Action::"SyncVaultRead" && resource is Srx::SyncVault && resource.vaultKind == "AppearanceWallboard")`.
  * Add:
    * `inv-16a`: forbid `SyncVaultRead` / `SyncVaultWrite` for `TvKiosk` when `resource is Srx::SyncVault && resource.vaultKind != "AppearanceWallboard"`.
    * `inv-16b`: forbid `SyncVaultWrite` when `principal is Srx::Peer && principal.surfaceKind == "TvKiosk"`.
    * `inv-16c`: forbid `SyncVaultRead` / `SyncVaultWrite` network relay actions when `context.axes.egressTier == "AirgapLocal"`.
    * `inv-16d`: forbid `BindIdentity` when `context.sourceTrustRank < 4` (blocks untrusted repositories).
* **Non-Rewindable `srx-identity.db` (`IDENTITY_V1_DDL`, `0600`, `O_NOFOLLOW`, `WAL`, `user_version = 1`):**
  * `identity_root (srx_id BLOB PRIMARY KEY CHECK(length(srx_id)=32), genesis_pk BLOB NOT NULL, pk_rec_x25519 BLOB NOT NULL CHECK(length(pk_rec_x25519)=32), min_envelope_ver INTEGER NOT NULL DEFAULT 1, created_ns INTEGER NOT NULL) STRICT`
  * `id_log_entries (entry_hash BLOB PRIMARY KEY CHECK(length(entry_hash)=32), parent_hashes_jcs TEXT NOT NULL, kind INTEGER NOT NULL, signer_role INTEGER NOT NULL, signer_pk BLOB NOT NULL, payload_jcs TEXT NOT NULL, sig BLOB NOT NULL) STRICT` + `BEFORE UPDATE/DELETE ABORT` triggers
  * `vault_epochs (vault_id INTEGER PRIMARY KEY CHECK(vault_id IN (0, 1)), current_epoch INTEGER NOT NULL, envelope_ver INTEGER NOT NULL, last_head_hash BLOB NOT NULL, updated_ns INTEGER NOT NULL) STRICT`
  * `vault_dek_wraps (vault_id INTEGER NOT NULL, vault_epoch INTEGER NOT NULL, recipient_id BLOB NOT NULL CHECK(length(recipient_id)=32), stanza_bytes BLOB NOT NULL, PRIMARY KEY (vault_id, vault_epoch, recipient_id)) STRICT`
  * Reuse `peer_identities` inside `srx-collab.db` (`user_version = 3`) for paired device labels, `surface_kind`, and `revoked` flags.
  * Reuse `crates/srx-store/src/ddl.rs` helpers (`open_db_nofollow`, `apply_pragmas`, `chmod_sidecars_0600_nofollow`).

### 5. Trinity Boundaries (`Shulni` and `Prangri`)

* **`Prangri` (`pn`, `srx-sbc` / `srx-gui`):** Renders TV enrollment codes and identity status strictly via `srx-kit` `ViewModel`/`UiIntent` over `StranglerSeam`. Zero crypto, `srx-pqc-sys`, `iroh`, or `srx-collab` links enter `Prangri`.
* **`Shulni` (`sn`, `RP2350`):** Outside `v0.2.0` scope. No Track A identity worker runs on `RP2350`.

### 6. Open Questions

* **OQ-1 (Follow-on `v0.3.0`):** Should Mobile/Tablet/TV vault sync use additive `ext_bytes` TLV on `SRX_MOBILE_ABI_VERSION = 1`, or a dedicated `SRX_MOBILE_ABI_VERSION = 2` (independent of `ADR-0018`, which stays frozen at `v1`)?
* **OQ-2 (Follow-on `v0.3.0+`):** Between `vsss-rs` and `sharks` (`MIT OR Apache-2.0`), which passes constant-time GF(256) and `ZeroizeOnDrop` checks if optional Enterprise Shamir recovery is added later?

---

## Alternatives Considered

### Alternative A: Hosted `SharbhDev/id`, Custom OIDC Provider, and Central `@handle` Registry

* **Pros:** Provides a single hosted `@handle` namespace and native "Sign in with Sharbh" across web origins.
* **Cons:** Violates `ADR-0019` (`4`-submodule allowlist), adds a 7th origin outside [platforms.md](./platforms.md), duplicates [openauth](../dossiers/openauth/README.md) (`Interop`), and imposes pre-GA uptime, abuse, moderation, and GDPR obligations that violate [business.md](./business.md).
* **Reason for Rejection:** Deferred to a post-GA ADR trigger requiring demand proof, P&L sign-off, SRE staffing, and GDPR readiness.

### Alternative B: Bundle All Five Vaults, Multi-Profile Daemons, and OIDC/JWKS Into `v0.2.0`

* **Pros:** Delivers the full end-state vision in one specification.
* **Cons:** Combines four separable architectures, pushes unbuilt `loro`/`mls-rs`/keyring/`hyper` dependencies across five crates, and forces AST policy diffing, `did:web` parsing, and `3,000 LOC` OIDC hardening before basic preference sync ships.
* **Reason for Rejection:** Split into `v0.2.0` core (`design/identity.md` / `adr/0025-identity.md`), `v0.3.0` sensitive vaults + mobile sync ADR, and `v0.4.0` federation + `X-Wing` ADR.

### Alternative C: `mls-rs` (`RFC 9420`) Group Key Agreement for Personal Vaults

* **Pros:** Scales logarithmically for large teams with hundreds or thousands of members.
* **Cons:** Requires ordered Delivery Service commits that split-brain over unordered `14 d` `BlindMailbox` queues and needs non-standard `X-Wing` ciphersuites.
* **Reason for Rejection:** For `N <= 16` paired devices, `age`-style `O(N)` multi-recipient envelopes use `~5.5 KiB` for `N = 5` and avoid commit-ordering complexity. `mls-rs` remains reserved for future large Org vaults (`N >> 16`).

### Alternative D: `ConfigLayer::OrgSynced (3.5)` Above `Cli`

* **Pros:** Pushes remote org rules ahead of user settings on BYOD laptops.
* **Cons:** Breaks the `#[repr(u8)]` `ConfigLayer` wire enum (`BuiltIn = 0..OrgMdm = 4`) and overrides explicit local safety flags (`--safe-mode`, `--no-plugins`, `--airgap`).
* **Reason for Rejection:** Reuse `ConfigLayer::OrgMdm = 4` unchanged. Any future BYOD overlay stays strictly below `Cli = 3`.

### Alternative E: Linear `IdLog` (`seq PRIMARY KEY`) and Symmetric TV-Only Enforcement

* **Pros:** Simpler table schema and zero detached writer signatures.
* **Cons:** Legitimate offline device edits collide on `seq PRIMARY KEY`. A symmetric AEAD key lets a compromised `TvKiosk` forge Vault `0` updates.
* **Reason for Rejection:** Replaced with causal DAG `IdLog` (`entry_hash PRIMARY KEY`) and detached non-`TvKiosk` `Ed25519` writer signatures.

### Alternative F: Native SAML 2.0 XML-DSig and `webauthn-rs`

* **Pros:** Matches legacy SAML checklists and turnkey Rust WebAuthn crates.
* **Cons:** `webauthn-rs*` is `MPL-2.0` and `samael/xmlsec` binds C `openssl`/`xmlsec1`/`libxml2`, both banned by `deny.toml` (`P-01`). Custom XML-DSig/C14N invites XSW and XXE vulnerabilities.
* **Reason for Rejection:** Deferred enterprise federation (`v0.4.0`) uses pure-Rust OIDC/JWKS (`Interop`) only; legacy SAML orgs deploy an external OIDC bridge.

---

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Static `PK_rec` leak exposes past and future epochs (no PCS against kit theft) | Low | High | Disclose trade-off plainly; restrict `v0.2.0` vaults to non-secret Vault `0` and Vault `1`. Require `RecoveryKeySet` rotation before Vault `3` (**Secrets**) ships in `v0.3.0`. |
| Classical `X25519` interim wrap (`v0.2.0`) harvested before `X-Wing` (`v0.4.0`) | Low | Medium | Limit `v0.2.0` to non-secret appearance and workspace metadata; derive `X25519` and `X-Wing` deterministically from the `32 B` `SRX-RK1-` seed so kits upgrade cleanly. |
| Compromised `TvKiosk` attempts to forge Vault `0` preferences | Medium | Low | Mandatory detached non-`TvKiosk` `Ed25519` signature on every Vault `0` write; receivers drop unsigned or TV-signed frames (`inv-16b`, `TvWriteRejected`). |
| Concurrent offline `IdLog` edits fork | Medium | Low | Hash-linked causal DAG (`entry_hash PRIMARY KEY`, `parent_hashes`); revocation-dominates merge lattice; conflicting `RecoveryKeySet` halts rotation (`KeyEquivocationDetected`). |
| User loses both all devices and `SRX-RK1-` Recovery Kit | Low | Medium | State permanent vault-data loss explicitly during `srx id recovery export`; no server escrow exists. |
| `srx-relay` observes IP addresses, timing, and blob counts | High | Low | Disclose metadata visibility; pad `BlindMailboxEnvelope` to `4 KiB` / `64 KiB` and keep `vault_id` / `vault_epoch` inside `EncryptedPushBox` ciphertext. |

---

## Non-Functional Requirements

* **Security:** Zero plaintext `SRX-RK1-` seeds in logs, prompts, commits, or `srx-audit.db` (`K-INV-12`). Zero outbound traffic under `AirgapLocal` (`inv-16c`). Ban `webauthn-rs*`, `samael`, and `reqwest` in `deny.toml`.
* **Performance and Budgets:** `0 MiB` added idle RSS when unlinked; `srxd < 50 MiB` idle RSS; `srx-collab < 40 MiB` idle RSS (`CLB-10` caps: `512 KiB` frame, `16:1` ratio, `10,000` ops, `<= 256` docs); `kdf.rs` pinned to `65_536 KiB` (`<= 128 MiB` peak); `EncryptedPushBox <= 2,600 B`.
* **Compatibility:** `ConfigLayer` (`#[repr(u8)]`), `srx-audit.db` (`v1`), and `SRX_MOBILE_ABI_VERSION = 1` stay unchanged. `srx id unlink` returns cleanly to standalone local mode.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* enforces `inv-6` and `inv-16a..inv-16d`. |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | `adopt` | [crdt](../research/crdt.md) | *Local-First Software* grounds zero-account `SrxId` ownership and offline-first sync. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | *Collaborative Text Editing with Eg-walker* informs causal DAG merging for `IdLog` and `LocalCrdtStore` snapshots. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | *Defeating Prompt Injections by Design* keeps untrusted repository data outside `BindIdentity` (`inv-16d`). |
| [`RFC9420`](https://www.rfc-editor.org/rfc/rfc9420) | `baseline` | [transport](../research/transport.md) | *The Messaging Layer Security (MLS) Protocol* serves as the deferred reference for large future Org vaults (`N >> 16`). |

---

## Additional Resources

* [ADR-0002: CRDT Engine](../adr/0002-crdt.md)
* [ADR-0010: Track A PQC Trust Plane](../adr/0010-pqc.md)
* [ADR-0014: Dedicated Platforms and Signed Hub](../adr/0014-platforms.md)
* [ADR-0015: Unified Plugin Ecosystem](../adr/0015-plugin.md)
* [ADR-0016: Content-Verified Blob Distribution](../adr/0016-blobs.md)
* [ADR-0018: Orthogonal BLE 5 Proximity Mesh](../adr/0018-proximity.md)
* [ADR-0019: Sole Apache-2.0 Licensing](../adr/0019-licensing.md)
* [ADR-0020: Commercial Boundary](../adr/0020-commercial.md)
* [ADR-0022: P2P Compute and Inference Mesh](../adr/0022-mesh.md)
* [OpenAuth Dossier](../dossiers/openauth/README.md) · [Radicle Dossier](../dossiers/radicle/README.md) · [Age Dossier](../dossiers/age/README.md)

---

## Future Improvements (Follow-On ADRs)

* **Follow-On ADR 1 (`v0.3.0`, [ADR-0027](../adr/0027-vaults.md), Accepted and Implemented) — Sensitive Vaults and Recovery Rotation:** Added Vault `2` (**Security Policy** with mandatory local `Ed25519` `ApprovalReceipt`), Vault `3` (**Secrets** with static BYOK-only entries, JIT unwrap, two-tier attestation, and `RecoveryKeySet` rotation checklist), and Vault `4` (**History & Memory** with Merkle chunks, opt-in `vault-history-scrub` `StreamingSecretScrubber`, quarantined `memory_facts`, and signed `VaultPurgeChunk` tombstones). Keeps `SRX_MOBILE_ABI_VERSION = 1`.
* **Follow-On ADR 2 (`v0.4.0`, [ADR-0031](../adr/0031-federation.md), Accepted and Implemented) — `X-Wing` Envelopes, Stateless Federation, and Multi-Profile Isolation:** Added opt-in `identity-pqc` hybrid `X-Wing` (`envelope_ver = 2`, `enforce_min_envelope_ver`), pure-Rust stateless `OIDC/JWKS` (`EdDSA`/`Ed25519`), `did:web`, and `RFC 8628` verification (`Cedar` `inv-16g`, `federated_bindings` `v3`), and isolated `<state_dir>/profiles/<slug>` profiles (`0x0D7C..=0x0D7F`). Keeps `ES256`/`Sigstore` online checks, `srx-proxy` JWKS refresh, mobile ABI `v2`, and optional `mls-rs` (`N >> 16`) for future triggers.
* **Post-GA Trigger (`SharbhDev/id`):** Evaluate a 5th sibling repository and hosted origin only after demand proof, P&L sign-off, SRE staffing, and GDPR readiness pass formal ADR review.

---

## Detailed Implementation Plan (`v0.2.0` Core Slice)

All paths are repository-relative. `ConfigLayer`, `srx-audit.db` (`v1`), `SRX_MOBILE_ABI_VERSION = 1`, `srx-cluster`, `srx-remote`, `srx-mobile`, `srx-ui`, `srx-tui`, and `srx-web` stay outside the `v0.2.0` write set.

### 1. `deny.toml` (`Modify`)

* **Scope:** Supply-chain bans
* **Changes:** Add `[bans].deny` entries for `webauthn-rs`, `webauthn-rs-core`, `webauthn-rs-proto`, `samael`, and `reqwest` with explicit `reason` strings. (`openssl-sys` and `aws-lc-rs` already exist in `deny.toml`.)
* **Why:** Blocks `MPL-2.0`, C XML/SSL libraries, and `reqwest` across all feature checks.

### 2. `crates/srx-proto/src/version.rs`, `surfaces.rs`, `identity.rs`, `lib.rs` (`Modify` / `Create`)

* **Scope:** `#![no_std]` + `alloc` wire contracts
* **Changes:** Add `CapFlags::IDENTITY_V1 = 1 << 26`, `EXT_TAG_IDENTITY_CTX = 0x0006` (`40 B` LE layout: `srx_id[32] || vault_epoch u64`), `SpanBucket::IdentitySync = 9`, and `rpc_kind` `0x0D70..=0x0D78` (`0x0D79..=0x0D8F` reserved). Create `identity.rs` with the exact structs and `#[repr(u8)]` enums from Technical Plan §4 plus RFC 8785 JCS test vectors. Export via `pub mod identity; pub use identity::*;` in `lib.rs`.
* **Why:** Gives one `#![no_std]` DTO contract with no collision against `srx_policy::PolicyDecision`, `morph.md`, or `mesh.md`.

### 3. `crates/srx-policy/schema/srx.cedarschema`, `policies/baseline.cedar`, `src/engine.rs`, `src/secrets.rs`, `src/lib.rs` (`Modify`)

* **Scope:** `Cedar` schema, invariants, and Recovery Kit prefix redaction
* **Changes:** Add `entity SyncVault` and `appliesTo` blocks for `SyncVaultRead`, `SyncVaultWrite`, and `BindIdentity` in `srx.cedarschema`. Update `inv-6` and add `inv-16a..inv-16d` text from Technical Plan §4 in `baseline.cedar`. Add `evaluate_with_identity_attrs` in `engine.rs` and export from `lib.rs`. Add `"SRX-RK1-"` to `SECRET_PREFIXES` in `secrets.rs`.
* **Why:** Passes `ValidationMode::Strict`, enforces read-only TV isolation, blocks `AirgapLocal` sync, and stops Recovery Kit leaks (`K-INV-12`).

### 4. `crates/srx-kernel/src/audit.rs`, `crates/srx-store/src/audit_db.rs`, `identity_db.rs`, `lib.rs` (`Modify` / `Create`)

* **Scope:** Audit category and non-rewindable `srx-identity.db`
* **Changes:** Add `AuditCategory::IdentityEvent` in `audit.rs` and matching `"IdentityEvent"` arms in `audit_db.rs` (keeping `srx-audit.db` at `v1`, `7` tables, `14` triggers). Create `identity_db.rs` with `IDENTITY_V1_DDL` (`4` `STRICT` tables + `ABORT` triggers + `user_version = 1`), `IdentityStore` (`init_root`, `append_id_log`, `list_id_log`, `rotate_vault_epoch`, `get_dek_wrap`, `clear_unlink`), and `ddl::{open_db_nofollow, apply_pragmas, chmod_sidecars_0600_nofollow}` reuse. Re-export from `lib.rs`.
* **Why:** Keeps `IdLog` and `vault_epochs` outside `HolisticCheckpoint` reverts while reusing `srx-collab.db` `peer_identities`.

### 5. `crates/srx-collab/src/crdt.rs`, `identity.rs`, `lib.rs`, `Cargo.toml` and `crates/srx-relay/src/push.rs` (`Modify` / `Create`)

* **Scope:** `O(N)` `ChaCha20-Poly1305` envelope, DAG merge, Vault `0` writer sig, and blind mailbox
* **Changes:** Add `export_shallow_snapshot` / `import_shallow_snapshot` to `LocalCrdtStore` (`crdt.rs`). Pin `chacha20poly1305` and `ring` in `srx-collab/Cargo.toml` (only if not already transitive; zero `loro`, zero `mls-rs`). Create `crates/srx-collab/src/identity.rs` with `SrxId` derivation, `32 B` `SRX-RK1-` armor encode/decode, causal DAG merge (`DeviceRevoke` dominates concurrent `DeviceAdd`), `O(N)` `X25519` stanza wrap/unwrap, and detached Vault `0` non-`TvKiosk` `Ed25519` sig check. Export from `lib.rs`. Add `4 KiB` / `64 KiB` padding on `BlindMailboxEnvelope` and `PushEventKind::IdentitySync` opaque pointer in `srx-relay/src/push.rs`.
* **Why:** Delivers both `v0.2.0` vaults with zero throwaway formats and keeps `srx-relay` blind to `vault_id` and `vault_epoch`.

### 6. `crates/srx-sandbox/src/kdf.rs` (`Modify`)

* **Scope:** Optional Recovery Kit passphrase derivation cap
* **Changes:** Add `pub const RECOVERY_KDF_MEMORY_KIB: u32 = 65_536;` so optional encrypted kit exports stay at `<= 128 MiB` peak (`2 × 64 MiB`).
* **Why:** Prevents callers from hitting the `512 MiB × 2 = 1 GiB` upper bound.

### 7. `crates/srxd/src/lib.rs`, `server.rs` (`Modify`)

* **Scope:** Daemon RPC handlers and revocation drop
* **Changes:** Handle sync opcodes `0x0D70..=0x0D78` in `lib.rs::handle_rpc` and async `srx-collab` relay/drop calls in `server.rs`. Emit `AuditCategory::IdentityEvent` and `AdeSpanEvent` (`SpanBucket::IdentitySync = 9`, zero secrets/handles). Add `#[serde(default)] pub identity_active: bool` on `DaemonStatus`.
* **Why:** Keeps `srxd` free of HTTP, TLS, `iroh`, and `argon2` (`K-INV-15`).

### 8. `crates/srx/src/main.rs`, `id.rs`, `diag.rs` and `crates/srx-kit/src/tv.rs`, `lib.rs` (`Modify` / `Create`)

* **Scope:** CLI commands, diagnostics, and TV view models
* **Changes:** Add `srx id <init|status|unlink|device list|device add|device revoke|link-tv|recovery export|sync>` in `id.rs` (wired in `main.rs`) with 3-part ASD-STE100 error messages (`<= 25` words descriptive, `<= 20` words procedural). Add `--identity` to `CoreCommands::Doctor` in `main.rs` with collector helper in `diag.rs`. Add `TvEnrollmentView` struct in `srx-kit/src/tv.rs` and export from `lib.rs`.
* **Why:** Separates `srx id` from `srx auth` and keeps TV UI decoupled behind `StranglerSeam`.

### 9. Integration Tests (`Create`)

* `crates/srx-policy/tests/identity_cedar.rs`: Tests `inv-6`, `inv-16a..inv-16d`, `TvKiosk` write denial, and `SRX-RK1-` redaction.
* `crates/srx-store/tests/identity_db.rs`: Tests `IDENTITY_V1_DDL`, `0600` mode, `O_NOFOLLOW` symlink rejection, `ABORT` triggers, and `HolisticCheckpoint` isolation.
* `crates/srx-collab/tests/identity_envelope.rs`: Tests `SrxId` derivation, `SRX-RK1-` round-trip, concurrent offline DAG fork (`DeviceRevoke` dominates `DeviceAdd`), `KeyEquivocationDetected`, `O(N)` `ChaCha20-Poly1305` wrap/unwrap, `TvKiosk` `TvWriteRejected`, and `CLB-10` caps.
* `crates/srx-relay/tests/identity_mailbox.rs`: Tests `4 KiB` / `64 KiB` `BlindMailboxEnvelope` padding and `<= 2,600 B` `EncryptedPushBox`.
* `crates/srxd/tests/identity_rpc.rs`: Tests opcodes `0x0D70..=0x0D78`, `AirgapBlocked`, `AuditCategory::IdentityEvent`, and `DaemonStatus` backward compatibility.
* `crates/srx/tests/identity_cli.rs`: Tests `CUJ 1`–`CUJ 4`, `srx id unlink`, and `srx doctor --identity`.

### 10. Docs, ADR, Specs, and Freeze Ledger (`Create` / `Modify`)

* `adr/0025-identity.md` (`Create`) and `adr/README.md` (`Modify`): Record `v0.2.0` decision, `ADR-0002` / `ADR-0010` notes, and follow-on ADR triggers.
* `specs/proto.md`, `specs/kernel.md`, `specs/collab.md`, `specs/surfaces.md`, `specs/README.md` (`Modify`): Sync normative DTOs, `IDENTITY_V1_DDL`, `inv-6`/`inv-16a..inv-16d`, and `FF-217..=FF-222`.
* `features/freeze.md` and `features/ledger.yaml` (`Modify`): Append `FF-217..=FF-222`.

---

### Verification Plan

* `cargo deny check --all-features` (verify zero `webauthn-rs*`, `samael`, `reqwest`, `openssl-sys`, `aws-lc-rs`)
* `cargo check -p srx-proto --no-default-features` and `cargo tree -p srx-proto --no-default-features` (verify `#![no_std]`)
* `cargo tree -p srxd --no-default-features` and `cargo tree -p srxd --all-features` (verify zero HTTP, TLS, `iroh`, `argon2`)
* `cargo tree -p srx-ui --edges no-dev` (verify zero `srx-pqc-sys`, `iroh`, `argon2`)
* `cargo test -p srx-policy --test identity_cedar`
* `cargo test -p srx-store --test identity_db`
* `cargo test -p srx-collab --test identity_envelope`
* `cargo test -p srx-relay --test identity_mailbox`
* `cargo test -p srxd --test identity_rpc`
* `cargo test -p srx --test identity_cli`
* `cargo xtask docs sync && cargo xtask docs check`
* `cargo xtask research check`
* `cargo xtask track check`
* `cargo xtask validate`
