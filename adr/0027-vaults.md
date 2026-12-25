# ADR-0027: Sensitive Identity Vaults and Recovery Rotation

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **Amends:** [ADR-0025](./0025-identity.md)
* **Scope:** Vault `2` (`SecurityPolicy`), Vault `3` (`Secrets`), Vault `4` (`HistoryMemory`), `RecoveryKeySet` rotation, `VaultPurgeChunk` tombstones, `Cedar` `inv-16e`/`inv-16f`, `0x0D79..=0x0D7B` RPCs, and `FF-223`–`FF-225`.

## Context

[ADR-0025](./0025-identity.md) shipped local `SrxId`, causal DAG `IdLog`, and two non-secret vaults (`AppearanceWallboard` and `Workspace`).

Three sensitive data classes need stricter controls before cross-device sync in `v0.3.0`:

1. **Security Policy (Vault `2`):** Silent policy sync lets a compromised device weaken approvals or egress rules across the fleet.
2. **Secrets (Vault `3`):** Static `PK_rec` lacks post-compromise secrecy if a user loses an `SRX-RK1-` Recovery Kit. Unbounded secret leases expose BYOK keys on disk.
3. **History and Memory (Vault `4`):** Synced transcripts and `memory_facts` can leak encoded secrets or resurrect deleted data on offline peers.

## Decision

1. **Vault `2` (`SecurityPolicy`, `FF-223`):** Require a valid, non-expired `Ed25519` `ApprovalReceipt` (`srx.bio.v1`) bound to the policy digest before any apply. Enforce `Cedar` invariant `inv-16e-identity-policy-vault-approval` on `SyncVaultWrite`. Reject missing, expired, mismatched, or invalid receipts with `ApprovalReceiptRequired`.
2. **Vault `3` (`Secrets`, `FF-224`):** Allow only `ByokSecretKind::StaticApiKey` entries (`<= 4 KiB`) and reject OAuth cookies or refresh tokens. Require `DeviceAttestationTier >= OsKeychainBiometric` (`Cedar` `inv-16f-identity-secrets-vault-attestation`), `lease_ttl_secs` in `1..=300`, and `disk_persist == false` for JIT unwrap. Sign `IdLogKind::RecoveryKeySet` rotations with `OfflineRoot`, enforce monotonic `min_envelope_ver`, and return a sorted BYOK rotation checklist.
3. **Vault `4` (`HistoryMemory`, `FF-225`):** Hash each chunk with `BLAKE3("srx:vault:history:chunk:v1\0" || parent_or_zero || scrubbed_utf8)`. Force remote `memory_facts` to enter `MemoryFactQuarantineState::Quarantined`. Scan chunks with `LinearSecretMatcher`, and stream chunks through `StreamingSecretScrubber` behind opt-in `srx-collab` feature `vault-history-scrub`. Reject leaks with `SecretLeakBlocked`. Record signed non-`TvKiosk` `VaultPurgeChunk` tombstones in `vault_purge_tombstones` and reject resurrections with `PurgedChunkRejected`.
4. **Schema, RPCs, and Walls:** Upgrade `srx-identity.db` to `user_version = 2` (`vault_id IN (0, 1, 2, 3, 4)` plus append-only `vault_purge_tombstones` with `ABORT` triggers). Keep `srx-audit.db` frozen at `user_version = 1` and `SRX_MOBILE_ABI_VERSION = 1`. Allocate `CMD_ID_RECOVERY_ROTATE` (`0x0D79`), `CMD_ID_VAULT_PURGE_CHUNK` (`0x0D7A`), and `CMD_ID_POLICY_APPLY` (`0x0D7B`) on the Client socket plane only. Keep `srx-collab` at `default = []` and zero new crates in `Cargo.lock`.

## Consequences

### Positive

* Every remote security-policy update requires explicit human approval bound to the policy digest.
* Lost Recovery Kits rotate cleanly without downgrading `min_envelope_ver` or leaving stale BYOK providers unlisted.
* Tombstoned history chunks stay deleted across offline merges, and `TvKiosk` peers cannot read or purge Vaults `2`–`4`.

### Negative

* Users must rotate external BYOK provider keys manually after a `RecoveryKeySet` rotation.
* Software-only devices (`SoftwareLocal`) cannot unwrap Vault `3` secrets until OS keychain or hardware attestation is enabled.
* Classical `X25519` stanzas remain until `v0.4.0` activates `X-Wing` hybrid encapsulation (`min_envelope_ver = 2`).

## Alternatives Considered

* **Auto-apply Vault `2` policy snapshots:** Rejected because one compromised peer could silently relax `AirgapLocal` or `Cedar` rules fleet-wide.
* **Store OAuth refresh tokens or session cookies in Vault `3`:** Rejected because short-lived bearer credentials amplify blast radius and break static BYOK audits.
* **Enable `srx-sandbox` unconditionally in `srx-collab`:** Rejected to keep `srx-collab` default features lean behind `vault-history-scrub` (`K-INV-15`).

## Exit Trigger

Revisit this ADR when:

* `v0.4.0` activates `X-Wing` hybrid key agreement (`min_envelope_ver = 2`) or stateless OIDC/JWKS federation (`RFC 8628`).
* Vault `3` gains automatic provider-side key rotation integrations.
* Mobile clients require `SRX_MOBILE_ABI_VERSION = 2` for native Vault `2`–`4` biometric approval flows.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | *Cedar* enforces `inv-16e` (`SecurityPolicy` approval) and `inv-16f` (`Secrets` attestation). |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | *Defeating Prompt Injections by Design* grounds quarantine of remote `memory_facts` in Vault `4`. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | *Eg-walker* informs Merkle chunk validation and tombstone permanence across offline merges. |

## Cross-References

* [ADR-0025: Sharbh Identity Core and Two-Vault Sync](./0025-identity.md)
* [Sharbh Identity Design](../design/identity.md)
* [Feature Freeze Ledger](../features/freeze.md)
* [Kernel Specification](../specs/kernel.md)
* [Collaboration Specification](../specs/collab.md)
