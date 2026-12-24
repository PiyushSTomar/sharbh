# ADR-0020: Commercial Boundary, Zero-Entitlement Open Core, and Act-2 Trinity Gating

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-23`
* **Amends:** [ADR-0014](./0014-platforms.md), [ADR-0019](./0019-licensing.md)
* **Scope:** Zero-entitlement `Apache-2.0` workspace boundary, one-way `SharbhDev/sharbh-enterprise` separation, Phase-1 headless seams (`AuditExporter`, `CMD_AUDIT_EXPORT`/`CMD_DIAG_BUNDLE`, `OrgMdm` ACLs, `V-INV-21` DSSE), Act-2 `Shulni`/`Prangri` proof-gate stop-loss, and `cargo xtask validate` enforcement.

## Context

Under [ADR-0019](./0019-licensing.md), all public `SharbhDev` repositories ship under sole `Apache-2.0` with `DCO` 1.1 sign-off and zero relicensing CLA. Forks retain perpetual rights to the open-source code.

Sharbh targets a bootstrapped software company (`Regime 1`: `$1M–$20M` ARR, `1–20` staff) described in [design/business.md](../design/business.md). Optional `Regime 2` (`H3–H5`, `$20M–$200M` ARR) scale-up architecture lives in [design/enterprise.md](../design/enterprise.md) behind explicit revenue, margin, and capital gates. Commercial buyers require signed notarized releases, triaged vulnerability feeds, compliance crosswalks, SLA turnaround, indemnity, and source escrow. At the same time, regulated teams reject vendor accounts, license telemetry, token markups on `BYOK` keys, and runtime lockouts inside air-gapped networks.

This record locks the architectural boundary between the open-source Trinity repositories and the private commercial offering. It is engineering policy, not formal legal advice.

## Decision

1. **Zero-entitlement `Apache-2.0` boundary (`cargo xtask validate` and sibling `gates check`):** Keep all `44` workspace crates, `14` excluded first-party crates, `SharbhDev/shulni`, `SharbhDev/prangri`, and `SharbhDev/hub` free of commercial entitlement checks, expiry timers, account gates, and marketplace metering calls. Enforce this rule continuously with `check_zero_entitlement_boundary` in `crates/srx-xtask/src/validate.rs`, `SharbhDev/shulni` (`crates/sn-xtask/src/gates.rs`), and `SharbhDev/prangri` (`crates/pn-xtask/src/gates.rs`).
   * Prohibit `sharbh-enterprise` references in root and crate `Cargo.toml` manifests.
   * Prohibit `sharbh-enterprise`, `check_entitlement`, `license_expiry`, `license_key_expired`, `LicenseEnforcer`, `MeterUsage`, and `RegisterUsage` inside `crates/*/src/**/*.rs` (excluding the validator itself).
   * Keep optional prepaid quota logic strictly inside `SharbhDev/gateway` ([ADR-0014](./0014-platforms.md)).
2. **One-way private commercial repository:** Host commercial packaging, `srx-control`, `srx-mirror`, commercial `srx-advisory.db` builds, HSM signing pipelines, and compliance crosswalks exclusively inside private `SharbhDev/sharbh-enterprise`.
   * Consume versioned `Apache-2.0` `srx-*` crates and `ADR-0014` `DSSE`/`TUF` schemas strictly one-way with `NOTICE` attribution.
   * Send zero customer source code, bearer keys, prompts, or telemetry back to Sharbh infrastructure under Enterprise contracts.
3. **Phase-1 Zero-Infra Git/CI control plane:** Run stateless `cvc5` policy validation inside existing customer CI (`srx-control`) with zero Day-1 VPC servers.
   * Separate CI validation from policy signing so CI runners hold zero signing keys.
   * Sign approved `OrgMdm` bundles with an offline or protected organization key, accepting sync-interval MDM revocation latency (`15 min–24+ hr`).
   * Defer persistent HA `srx-control serve`, remote blind-holdout runners, and Year-2+ FIPS 140-3 builds until funded revenue triggers justify them.
4. **Standardized `Apache-2.0` enterprise seams:** Implement the minimum interoperable runtime seams inside the public `Apache-2.0` workspace with zero license gates:
   * Multi-table `AuditExporter` verifying all `7` `srx-audit.db` hash chains (`crates/srx-store`).
   * `CMD_AUDIT_EXPORT` (`0x0076`) and strict-allowlist `CMD_DIAG_BUNDLE` (`0x0077`) IPC RPCs (`crates/srx-proto`, `crates/srxd`).
   * Active `org_mdm_sha256`, `policy_bundle_version`, `policy_bundle_sha256`, and `advisory_db_sha256` fields on `DaemonStatus`.
   * `V-INV-21` in-toto DSSE proof bundle export (`srx audit export` / `srx diag bundle --via-daemon`).
   * POSIX `uid == 0` / mode `0o022` and Windows `SYSTEM`/`Administrators` owner SID plus DACL checks for `ConfigLayer::OrgMdm` (`crates/srx-proto-sys`, `crates/srx-kernel`).
5. **Act-2 Trinity proof-gate stop-loss:** Keep Act-1 `Sharbh` at `90%` focus and `Shulni`/`Prangri` at `10%` Sharbh Labs budget with zero Cargo edges from Track A (`K-INV-15`, [ADR-0009](./0009-shulini.md)).
   * Do not offer paid `Shulni` SKUs, SLAs, or marketing before `M4` (`G0`, `G2`, and `G14`) records a `Measured` pass. Keep `crates/sn-base` under `Apache-2.0 WITH LLVM-exception` with zero royalties.
   * Do not offer paid `Prangri` SKUs, SLAs, or marketing before `G14` (`512 MiB` Pi Zero 2 W) records a `Measured` pass (`G14 + M4` for Regulated HMI). Keep zero per-device royalties and hold desktop `srx-gui` behind a `P-12` Hard Fail trigger.
6. **Contractual PO enforcement with zero runtime lockouts:** Enforce seat bands and Isolated Security Enclaves for Customers `#1–#25` strictly through annual purchase orders (`POs`) and private download credentials. Never halt local `srxd`, active policy rules, emergency freeze commands, or audit writes upon license expiry.

## Consequences

* **Positive:** Preserves full developer trust under `Apache-2.0`, prevents accidental entitlement leakage in CI, unlocks air-gapped regulated pilots with zero VPC server ops, and protects Act-1 focus via explicit Act-2 stop-loss gates.
* **Trade-off:** Trust-based PO reconciliation applies before `$1M` ARR, and commercial differentiation relies on release notarization, curated VEX/advisory feeds, SLAs, indemnity, and escrow rather than DRM.
* **Deferred until revenue triggers:** Creating `SharbhDev/sharbh-enterprise` after Pilot `#1` LOI, optional offline entitlement attestation for Customer `#26+`, persistent HA `srx-control serve`, remote oracle pools, and funded Year-2+ FIPS 140-3 builds.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar authorization underpins verifiable `OrgMdm` policy bundles and `cvc5` pre-rollout checks. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation anchors zero-custody agent containment for regulated enterprises. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds `V-INV-21` DSSE proof bundles and reproducible air-gap release provenance. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults ground tighten-only `OrgMdm` ACLs and zero-lockout safety. |
