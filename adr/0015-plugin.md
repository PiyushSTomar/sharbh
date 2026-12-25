# ADR-0015: Unified Plugin Ecosystem and Supply-Chain Boundary

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-23`
* **Amends:** [ADR-0007](./0007-sandbox.md), [ADR-0014](./0014-platforms.md)
* **Scope:** Staged unified `Plugin` ecosystem (`v0.1.0` through `v0.4.0`), `plugin.toml` convergence over `srx-mcp::customizations`, `srx-policy::hub` `DSSE`/`TUF` reuse, non-rewindable trust tables (`KERNEL_SCHEMA_VERSION = 5`), `O(1)` `Cedar` templates, and `UiSlotTree`.

## Context

Sharbh currently holds four overlapping plugin/manifest schemas (`srx-mcp::customizations::PluginBundleManifest` `plugin.json`, `srx-wit::manifest::PluginManifest`, `srx-proto::hub::HubManifest`/`HubDsseEnvelope`, and `srx-verify::dsse::DsseEnvelope`). Rival ecosystems depend on Node/Bun JavaScript extension hosts, native `.dylib`/`.so` dynamic libraries, or mandatory SaaS marketplaces that violate Sharbh's `<50 MiB` `srxd` idle-RSS budget, `AirgapLocal` default, clean-room `Apache-2.0` boundary, and `Cedar` confinement rules.

Live checks on `origin/main` also confirm four gaps:

1. `crates/srx-store/src/ddl.rs` is at `KERNEL_SCHEMA_VERSION = 4` (`57` tables) with zero plugin trust tables and no `HolisticCheckpoint` reconciliation.
2. `crates/srx-policy/src/engine.rs` overloads `peer_verified` on `Srx::Plugin` principals (lines `328`–`339`, line `336`) and hardcodes `signed = false` on `Srx::Plugin` resources (line `385`, line `391`).
3. `crates/srx-proto/src/version.rs` allocates `CapFlags` bits `16` (`SWARM_V1`) and `17` (`PQC_ENVELOPE_V2`), both missing from [specs/proto.md](../specs/proto.md).
4. `crates/srx-wit/wit/sharbh-core.wit` already declares `package sharbh:core@1.0.0;` (`world plugin`, `world codemode-runner`), while `crates/srx-wasm/Cargo.toml` has zero `wasmtime` dependency yet (pure-Rust `module.rs` interpreter).

[ADR-0014](./0014-platforms.md) already locks **DSSE v1 PAE with Ed25519** and a **`TUF`-aligned delegated hierarchy** inside shared `srx-policy::hub` and `srx-proto::hub`, plus the static `< 2 MiB` `Sharbh Hub` (`SharbhDev/hub`, Git sparse-index).

## Decision

Sharbh adopts one staged, pure-Rust, decentralized plugin ecosystem across `v0.1.0` through `v0.4.0` inside the frozen `38 + 3 + 0 + 3 = 44`-crate Track A cap:

1. **Manifest convergence and canonical lockfile (`plugin.toml`, `plugins.lock`):** Use `plugin.toml` (`schema_version = 1`, `[ext.<feature>]` for future stanzas, zero YAML crates per `FF-002`/`FF-126`) parsed in `crates/srx-mcp/src/customizations.rs`, bridging legacy `plugin.json` during `v0.1.0`. Compile normalized manifests (banning TOML floats/datetimes) to RFC 8785 `JCS` JSON via Sharbh's existing pure-Rust serializer. Compute regular-file `BLAKE3` Merkle roots inside `srx-mcp` (zero `0C -> 0F` dependency on `srx-verify`), pinning algorithm-prefixed digests (`blake3:<hex>` / `sha256:<hex>`), rejecting symlinks/hardlinks/LFS/case/NFC-NFD collisions and tar escapes (`FF-164`), reusing `srx-policy::hub::ALLOWED_BASE_SPDX`, and pinning portable `.wasm` only (never `.cwasm`).
2. **Canonical staging (zero 45th crate):**
   * **`v0.1.0` (`0A`–`0F`):** Lean declarative kernel (`UserGlobal` local and pinned Git bundles, `SKILL.md` `manual_only: true`, `MCP`, `UserGlobal`-only themes under `INV-SURF-02`, `.scm` + bounded `syntect` + operator-approved `SandboxTier 2` LSP, and `srx-kit::UiSlotTree` as the sole required `v0.1.0` plugin UI IR). `srx-webview` binary lands at `0F` for workbench/browser/PDF panels (`FF-144`, `FF-154`).
   * **`v0.1.0` (`0G`):** Existing pure-Rust `srx-wasm` (`module.rs`) + live `sharbh:core@1.0.0` `srx-wit` (`FF-116`, `FF-154`, `FF-164`).
   * **`v0.2.0`:** Repo `.srx/plugins.toml` (`TrustedRepoHead`, `PlainFolder`/unhashed `path:` banned), `DSSE`/`TUF`/`Ed25519` static Git `Tap` (`Sharbh Hub` via `srx-policy::hub` + custom private `Tap`s/`SSHSIG`), highest-assurance witness `72 h` age-gate (`FF-037`, exempting direct `UserGlobal` local installs), 3-state `crlState` (`Fresh | Stale | UnboundLocal`), `[plugins.mirrors]`, declarative-only foreign imports (`FF-101`, shell hooks marked `Quarantined` — zero automatic shell-hook lifting), and optional third-party plugin `ui://` frames in `srx-webview` (`FF-095`).
   * **`v0.3.0`:** `srx-web` sandboxed iframe `ui://` (`FF-106`) and read-only `TV` projection (`FF-080`).
   * **`v0.4.0`:** `wasmtime >= 48.0.12` LTS AOT, `.cwasm` caching, `HubArtifactClass::WasiPlugin`, `sharbh:core@2.0.0` modular worlds (`cas-handle`, 4-state `policy-gate`), OCI transport (`rustls` + `ring`), offline Sigstore/Rekor `TrustedRoot`, `iroh` CRL gossip, and `srx-cluster`/`wasmCloud` burst.
3. **Trust state (`KERNEL_SCHEMA_VERSION = 5`) and `HolisticCheckpoint`:** Reconcile `specs/kernel.md` (`54` -> `57` tables at `v4`), then add five `STRICT` tables in `v4 -> v5` (`62` total): `plugins_installed`, `plugin_repo_approvals`, `plugin_revocations` (with `target_kind CHECK` and non-expiring `BundleDigest` tombstones), ephemeral `plugin_health`, and `plugin_taps`. Keep `plugin_revocations` and `plugin_taps` strictly non-rewindable; reconcile `plugins_installed` and `plugin_repo_approvals` against restored `HEAD` `.srx/plugins.lock`; have `run_orphan_gc` protect digests in `plugins_installed` directly. Keep `srx-audit.db` frozen at `7` tables and `14` triggers (`AuditCategory::PluginEvent`).
4. **Crate wall, `Cedar`, and `UiSlotTree`:** Keep `srxd` free of `srx-mcp`, `srx-kit`, and `srx-verify` dependencies (IPC over `srx-proto`). Fix `crates/srx-policy/src/engine.rs:328-339`/`336` and `385`/`391`, preserve `PqcKem`/`PqcSign`/`Entropy`, expand `Srx::Plugin`, add 3-state `crlState` and `ApproveRepoPlugin`/`RunPluginHook`/`MountPluginSlot`, guard root `plugin.toml` in `paths.rs` (`segments.len() == 1`), forbid `Peer` with `surfaceKind == "TvKiosk"` (no `Srx::TvKiosk` entity) from approvals, and allocate `CapFlags::PLUGIN_V1 = 1 << 18` + `0x0F00..=0x0FFF` (`PushEventKind::Plugin = 4` stays `<= 2,600 B` mobile push box).
5. **Resource bounds and emergency kill:** Default plugin `SKILL.md` stubs to `manual_only: true` (`Zone 0 <= 8` / `<= 600` tokens), idle plugins to `0 MiB` RAM (Eviction Rank `0`), active stdio `MCP` to `128 MiB` (`512 MiB` aggregate plugin ceiling), quarantine per `(plugin_id, bundle_digest)` (`5`/`60 s`), emergency CRL kill via `CancellationToken` + `SIGKILL <= 1 s` (`INV-SURF-08`), and `srx --safe-mode`/`--no-plugins`.

## Consequences

### Positive

* Eliminates schema fragmentation by converging `plugin.json`, `HubManifest`, and `srx-wit` contracts under one manifest and `srx-policy::hub` verifier.
* Preserves the 44-crate cap, `srxd` crate wall, zero-YAML runtime wall, frozen `srx-audit.db`, and `AirgapLocal` default.
* Fixes `min()` age-gate inversion, `cas_pins` rewind GC loss, and `engine.rs` `Srx::Plugin` attribute bugs.
* Delivers native plugin UIs on six surfaces without WebView overhead.

### Trade-offs and Mitigations

* Automatic shell-hook lifting is cut in `v0.2.0` due to parser-differential risk (`ParseGap`). Foreign shell hooks stay `Quarantined` with clear manual migration guidance.
* `wasmtime` AOT, `.cwasm` caching, and `sharbh:core@2.0.0` modular worlds wait until `v0.4.0`. Pure-Rust `srx-wasm` (`0G`) satisfies `v0.1.0` contract parity without pulling Cranelift into `v0.1.0`.

## First-Party Library and Fork Path

Sharbh extends `crates/srx-mcp/src/customizations.rs`, `skill.rs`, `manager.rs`, `crates/srx-policy/src/hub.rs`, `crates/srx-kit/src/mcp_host.rs`, and `crates/srx-store/src/ddl.rs`. Optional `wasmtime = "=48.0.12"` stays isolated (`default-features = false`) inside `srx-wasm`. Clean-room pure-Rust modules implement OCI Distribution v1.1 (`srx-sandbox/src/oci.rs`) and offline Sigstore/Rekor (`srx-policy/src/sigstore.rs`) with zero extra crates.

## Future Enhancements

* Add `wasmtime >= 48.0.12` AOT, portable-`.wasm`-pinned local `.cwasm` caching, `sharbh:core@2.0.0` (`cas-handle`, 4-state `policy-gate`), and `wasmCloud` burst in `v0.4.0`.
* Author pure-Rust `srx-ptc` if `wasmtime` hits CVE or startup exit triggers ([ADR-0007](./0007-sandbox.md)).
* Add `M-of-N` enterprise `Tap` quorum signing aligned with `ADR-0014` Root.

## Alternatives Rejected

* **45th `srx-plugin` crate:** Breaks the frozen 44-crate cap and duplicates `srx-mcp::customizations`.
* **Parallel `DSSE`/`TUF` stack in `srx-verify`:** Violates `ADR-0014` Decision 3 and duplicates `srx-policy::hub`.
* **Mutating `sharbh:core@1.0.0` in place:** Breaks live `crates/srx-wit/src/capability.rs`.
* **Edge-parsed `plugin.yaml`:** Adds a YAML parser dependency and diverges from `FF-002`/`FF-126`.
* **Automatic shell-hook lifting:** Unsound parser-differential risk (`ParseGap`).
* ** witness `min()` age-gate / `.cwasm` in lockfiles / dynamic `Cedar` rules:** Forgeable timestamps, cross-arch native execution hazard, and unbounded SMT policy sets.

## Addendum (`2026-12-26`, `ADR-0029` / `design/ptc.md`)

[ADR-0029](./0029-ptc.md) ships pure-Rust `#![forbid(unsafe_code)]` `srx-ptc` (`PtcVmRunner`) inside `crates/srx-wasm/src/ptc/` for `v0.1.0` `0G` read-only `FF-039`:

* Reconciles `crates/srxd/Cargo.toml` depending on `srx-mcp` for `CMD_MCP_SEARCH` and pinned read-only MCP dispatch while keeping zero `srx-wasm`, `wasmtime`, `rustls`, or `argon2` edges in `srxd`.
* Deletes `CodemodeRunner` and the `0G` `PtcOutcome::Suspended` path; keeps `sharbh:core@1.0.0` intact and defers `wasmtime >= 48.0.12` LTS AOT to `v0.4.0` (`FF-172`).

## Exit Trigger

Revisit if `wasmtime` LTS misses CVE or startup budgets (triggering `srx-ptc` per [ADR-0007](./0007-sandbox.md)), or if `KERNEL_SCHEMA_VERSION = 5` collides with another `v0.2.0` schema migration.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies formally analyzable `O(1)` template authorization for `Srx::Plugin` and `TrustedRepoHead` boundaries. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability-scoped authority motivates `Transpile != Endorse`, `DSSE` manifests, and non-rewindable approval receipts. |

## Cross-References

* [ADR Index](./README.md)
* [ADR-0007: PTC and Extension Boundary](./0007-sandbox.md)
* [ADR-0014: Dedicated Platforms, Signed Hub, and Aggregator Interop](./0014-platforms.md)
* [Sharbh Plugin Ecosystem Design](../design/plugins.md)
* [Normative Protocol Spec](../specs/proto.md) | [Kernel Spec](../specs/kernel.md) | [Sandbox Spec](../specs/sandbox.md) | [Compute Spec](../specs/compute.md) | [Agent Spec](../specs/agent.md) | [Surfaces Spec](../specs/surfaces.md)
* [Feature Freeze Ledger](../features/freeze.md)
