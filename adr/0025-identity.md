# ADR-0025: Sharbh Identity Core and Two-Vault Sync

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-24`
* **Amends:** [ADR-0002](./0002-crdt.md), [ADR-0010](./0010-pqc.md)
* **Scope:** Local `SrxId`, three-role key custody, causal DAG `IdLog`, `SRX-RK1-` Recovery Kit, two-vault `O(N)` `ChaCha20-Poly1305` sync, `srx-identity.db`, `Cedar` `inv-6`/`inv-16a`–`inv-16d`, `0x0D70..=0x0D78` RPCs, `srx id` CLI, `TvEnrollmentView`, and `FF-217`–`FF-222`.

## Context

Sharbh users operate across Desktop, Mobile, Tablet, and TV surfaces. Local `ui-state.v1.json` files stay on one host, and paired devices bind to one daemon (`srxd`).

Four constraints block a hosted IAM server in the current `44`-crate workspace:

1. A separate `SharbhDev/id` repository violates the submodule allowlist in [ADR-0019](./0019-licensing.md).
2. Operating a central `@handle` registry and custom OIDC Provider violates [business.md](../design/business.md) and offline startup (`P-08`).
3. Common Rust IAM crates (`webauthn-rs*`, `samael`, `reqwest`) conflict with `deny.toml` and pure-Rust `rustls` rules (`P-01`).
4. Linear `IdLog` sequence keys collide on offline forks, and symmetric TV keys allow compromised TV kiosks to forge display updates.

## Decision

1. **Offline-first local `SrxId` (`FF-217`):** Keep `AirgapLocal` as the zero-account default (`0 MiB` added idle RSS when unlinked). Derive `SrxId` locally from `BLAKE3("srx:id:v1\0" || genesis_pk)` and cross-sign the existing host `NodeID` via `BindIntent`. Provide reversible `srx id unlink` without data loss.
2. **Three-role key custody and causal DAG `IdLog` (`FF-218`):** Separate the Offline Root key, Delegated Device-Admin key, and Per-Device Operational key. Store `IdLog` entries by `entry_hash` (`PRIMARY KEY`) inside non-rewindable `srx-identity.db` (`4` `STRICT` tables, `ABORT` triggers, `0600` mode, `O_NOFOLLOW`). Let `DeviceRevoke` dominate concurrent `DeviceAdd` entries signed by the revoked key. Emit `KeyEquivocationDetected` on conflicting concurrent `RecoveryKeySet` heads.
3. **Deterministic `SRX-RK1-` Recovery Kit (`FF-219`):** Encode the `32 B` offline master seed with CRC32C and Base32 under prefix `SRX-RK1-`. Register `SRX-RK1-` in `srx-policy` `SECRET_PREFIXES` (`K-INV-12`). Pin optional passphrase KDF exports in `srx-sandbox/src/kdf.rs` to `RECOVERY_KDF_MEMORY_KIB = 65_536` (`<= 128 MiB` peak). Derive `X25519` and future `X-Wing` recovery keys deterministically from the same seed.
4. **Two-vault `O(N)` envelope (`FF-220`, `FF-221`):** Implement Vault `0` (`AppearanceWallboard`, TV-readable) and Vault `1` (`Workspace`, never TV-readable) with `ChaCha20-Poly1305` and per-recipient `X25519` stanzas behind `srx-collab` feature `identity-sync`. Keep `ring` absent from `srx-collab` default features, `srxd`, `srx-sandbox`, and `srx-ui` (`K-INV-15`). Require detached non-`TvKiosk` `Ed25519` writer signatures on Vault `0` updates. Pad `BlindMailboxEnvelope` payloads to `4 KiB` or `64 KiB`, and seal `IdentitySync` pointers inside `EncryptedPushBox` (`<= 2,600 B`).
5. **Protocol, policy, audit, and CLI (`FF-222`):** Allocate `CapFlags::IDENTITY_V1 = 1 << 26`, `EXT_TAG_IDENTITY_CTX = 0x0006` (`40 B` LE), `SpanBucket::IdentitySync = 9`, `PushEventKind::IdentitySync = 6`, and `rpc_kind` `0x0D70..=0x0D78`. Update `inv-6` and add `inv-16a` through `inv-16d` via `evaluate_with_identity_attrs`. Append `AuditCategory::IdentityEvent` while keeping `srx-audit.db` frozen at `user_version = 1`. Keep `ConfigLayer` and `SRX_MOBILE_ABI_VERSION = 1` frozen. Add `srx id`, `srx doctor --identity`, and `srx_kit::TvEnrollmentView`.

## Consequences

### Positive

* Users share appearance preferences and workspace bookmarks across devices without accounts or SaaS lock-in.
* `srxd`, `srx-sandbox`, `srx-proto`, and `srx-ui` retain strict `K-INV-15` isolation with zero new crates added to `Cargo.lock`.
* Offline forks merge deterministically, and compromised TV kiosks cannot forge Vault `0` state.

### Negative

* Static `PK_rec` offers no post-compromise secrecy against Recovery Kit theft; Vault `3` (**Secrets**) requires key rotation in `v0.3.0`.
* Users who lose both all paired devices and the `SRX-RK1-` Recovery Kit lose old encrypted vault snapshots permanently.
* Classical `X25519` wrap serves as the interim key agreement until `v0.4.0` activates `X-Wing` hybrid stanzas.

## Alternatives Considered

* **Hosted `SharbhDev/id` and custom OIDC Provider:** Rejected because it breaks [ADR-0019](./0019-licensing.md), adds a seventh origin, and violates pre-GA no-SaaS rules.
* **Bundle all five vaults and OIDC/JWKS into `v0.2.0`:** Rejected to isolate risk across follow-on `v0.3.0` and `v0.4.0` records.
* **`mls-rs` (`RFC 9420`) for personal vaults:** Rejected because unordered `14 d` blind mailboxes conflict with MLS commit ordering for `N <= 16` devices.
* **Linear `IdLog` (`seq PRIMARY KEY`) and symmetric TV keys:** Rejected because offline edits collide and compromised TVs can forge updates.
* **Native SAML 2.0 (`samael`) and `webauthn-rs`:** Rejected because `MPL-2.0` and C OpenSSL/XML libraries violate `deny.toml` (`P-01`).

## Exit Trigger

Re-open this record if any condition below occurs:

* Sensitive vault sync (**Security Policy**, **Secrets**, **History & Memory**) or mobile ABI changes start (`v0.3.0` follow-on ADR).
* Enterprise federation (`OIDC/JWKS`, `did:web`, multi-profile daemons, `X-Wing` envelope `v2`) starts (`v0.4.0` follow-on ADR).
* Post-GA demand proof, P&L sign-off, SRE staffing, and GDPR review justify a hosted `SharbhDev/id` service.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | *Cedar* enforces `inv-6` and `inv-16a` through `inv-16d`. |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | `adopt` | [crdt](../research/crdt.md) | *Local-First Software* grounds zero-account `SrxId` ownership and offline-first sync. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | *Eg-walker* informs causal DAG merging for `IdLog` and shallow CRDT snapshots. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | *Defeating Prompt Injections by Design* keeps untrusted repositories outside `BindIdentity` (`inv-16d`). |
| [`RFC9420`](https://www.rfc-editor.org/rfc/rfc9420) | `baseline` | [transport](../research/transport.md) | *MLS* remains the deferred reference for large future organization vaults (`N >> 16`). |

## Cross-References

* [ADR Index](./README.md)
* [Sharbh Identity Core Design](../design/identity.md)
* [ADR-0002: CRDT Engine](./0002-crdt.md)
* [ADR-0010: Track A Post-Quantum Cryptography Trust Plane](./0010-pqc.md)
* [Protocol Specification](../specs/proto.md)
* [Kernel Specification](../specs/kernel.md)
* [Collaboration Specification](../specs/collab.md)
* [Surfaces Specification](../specs/surfaces.md)
