# ADR-0019: Sole Apache-2.0 Licensing, DCO, and Sovereignty Boundary

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-23`
* **Amends:** [ADR-0009](./0009-shulini.md), [ADR-0012](./0012-font.md), [ADR-0013](./0013-arcade.md), [ADR-0014](./0014-platforms.md), [ADR-0015](./0015-plugin.md)
* **Scope:** Sole `Apache-2.0` licensing across all `SharbhDev` OSS repositories (`44` workspace crates + `14` excluded crates), `sn-base` `LLVM-exception`, DCO-only contributions, explicit `REUSE.toml`, `5`-submodule HTTPS allowlist, and provenance notes.

## Context

Sharbh originally licensed its root workspace and `14` excluded crates under `MIT`. `MIT` omits an explicit patent grant, Section 3 defensive patent termination, and Section 6 trademark carve-out.

At the same time, rival submodules (`zed` `GPL-3.0`, `rscode`, `opencode`, `orca`) sat in `.gitmodules`, `.githooks/` lacked a `commit-msg` DCO gate, and `.github/workflows/` used mutable Action tags. This ADR locks the Stage 8 Minimal Viable Defense Set (`0.0.1`) defined in [design/sovereignty.md](../design/sovereignty.md). It is engineering and licensing policy, not formal legal advice.

## Decision

1. **Sole `Apache-2.0` core license (`OQ-S5`):** License all `SharbhDev` public repositories (`sharbh`, `shulni`, `prangri`, `gateway`, `hub`, `catalog`) and all first-party crates under sole `Apache-2.0`.
   * Do not use `MIT OR Apache-2.0` dual licensing.
   * Keep `shulni/crates/sn-base` under `Apache-2.0 WITH LLVM-exception` for runtime library linking parity.
   * Keep vendored third-party directories under upstream licenses with `publish = false` and Section 4(b) modification headers (`vendor/gpui_platform_apple` `Apache-2.0`, `vendor/zed-font-kit` `MIT OR Apache-2.0`).
   * Keep `srx-ui` (`StranglerSeam`, [ADR-0001](./0001-ui.md), `P-12`) and `srx-drive` at `publish = false` so `[patch.crates-io]` never leaks to `crates.io` (`OQ-S4` closed).
2. **DCO-only contributor IP (`OQ-S5`):** Require Developer Certificate of Origin 1.1 (`DCO`) with `Signed-off-by:` trailers on every commit. Do not require a relicensing CLA. Enterprise value in [design/business.md](../design/business.md) shifts to indemnity, warranty, SLA, and escrow.
3. **Explicit `REUSE.toml` and `NOTICE`:** Maintain explicit path rules in `REUSE.toml` with zero bare `**` catch-all. Keep `NOTICE` focused on Section 4(d) attributions (`rscode`, `Orca` clean-room study, `Unicode-3.0`, `Zlib`, vendored crates).
4. **Trademark carve-out (`TRADEMARKS.md`):** Rely on `Apache-2.0` Section 6 to exclude brand rights. Anchor marks on `Sharbh`, `Shulni`, `Prangri`, and human-authored geometric SVG masters. Keep `srx` strictly as a technical prefix pending Juniper Networks Class 9/42 clearance (`OQ-S3`), with a pre-`v0.1.0` rename trigger on conflict.
5. **Five-repo HTTPS submodule allowlist:** Retain strictly `shulni`, `prangri`, `gateway`, `hub`, and `catalog` over `https://github.com/SharbhDev/<name>.git`. Evict rival submodules (`zed`, `rscode`, `opencode`, `orca`) from `.gitmodules` and `Cargo.toml`. Enforce the allowlist in `cargo xtask validate`.
6. **Linear SSH-signed history (`OQ-S7`):** Keep flat linear history on `main` with maintainer SSH-signed commits (`Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>`). Maintainers rebase and sign occasional `dependabot[bot]` PRs locally without `web-flow`.
7. **Sequential ADR slot (`OQ-S2`):** `adr/0015-plugin.md` and `adr/0016-blobs.md` occupy slots `0015` through `0018` on `origin/main` (including `0017-airgap.md` and `0018-proximity.md`). This record takes `ADR-0019`, and the future commercial ADR moves to `ADR-0020`.

## Crate Coverage Table (`44` Workspace + `14` Excluded)

| Group | Count | License | Notes |
| :--- | :--- | :--- | :--- |
| Runtime workspace crates (`38` in `v0.1.0`) | `38` | `Apache-2.0` | Inherit `license.workspace = true` from root `Cargo.toml` |
| Tooling and site workspace crates (`3` in `v0.2.0`) | `3` | `Apache-2.0` | Inherit `license.workspace = true` |
| Remaining workspace release groups (`0 + 3`) | `3` | `Apache-2.0` | Part of canonical `38 + 3 + 0 + 3 = 44` workspace count |
| Excluded first-party crates (`srx-arcade-sys`, `srx-arcade`, `srx-docgen`, `srx-dossier`, `srx-flow`, `srx-font`, `srx-island`, `srx-island-sys`, `srx-pitch`, `srx-pqc-sys`, `srx-research`, `srx-site`, `srx-track`, `srx-xtask`) | `14` | `Apache-2.0` | Explicit `license = "Apache-2.0"` and standardized `authors` |
| Sibling `SharbhDev/shulni` (`crates/sn-base`) | `1` | `Apache-2.0 WITH LLVM-exception` | Runtime library exception; rest of `shulni` is `Apache-2.0` |
| Sibling `SharbhDev/prangri`, `gateway`, `hub`, `catalog` | `4` repos | `Apache-2.0` | Verified zero external human contributors (`OQ-S1`) |

## Sibling Audit and Historical Provenance (`OQ-S1`)

An audit on `2026-12-23` confirmed zero external third-party human contributors across all five sibling repositories:

* `SharbhDev/gateway`: `2` commits by `sarvex.jatasra@gmail.com` (cut over to `Apache-2.0` at `c673bb25`).
* `SharbhDev/hub`: `2` commits by `sarvex.jatasra@gmail.com` (cut over to `Apache-2.0` at `a0826663`).
* `SharbhDev/catalog`: zero external third-party human contributors (`Apache-2.0`, 10-file plus ruleset parity at `ad26778e`).
* `SharbhDev/shulni`: `110` commits by `sarvex.jatasra@gmail.com`, `1` founding commit (`8abe6a2`, `README.md`, 1 line) by `sarvex@ethara.ai` (cut over to `Apache-2.0` at `fce11051`).
* `SharbhDev/prangri`: `96` commits by `sarvex.jatasra@gmail.com`, `1` founding commit (`6ccb536`, 5 doc files, 7 lines) by `sarvex@ethara.ai` (cut over to `Apache-2.0` at `7d145bcf`).
* `SharbhDev/sharbh`: preserves pushed founding commits `25aefaa0` and `adb75978` containing `sarvex@ethara.ai` to avoid history rewriting or discovery spoliation.

Do not rewrite these pushed commits. Track offline employer IP waiver review under `OQ-S3` in [SECURITY.md](../SECURITY.md).

## Consequences

* **Positive:** Explicit patent grant, defensive patent termination, trademark carve-out, clean contributor provenance, and blocked rival submodule drift.
* **Trade-off:** Forks retain perpetual `Apache-2.0` code rights and must obey `NOTICE` and `TRADEMARKS.md`. Commercial differentiation rests on indemnity, warranty, SLA, and escrow rather than copyright lock-in.
* **Deferred to `v0.1.0` GA:** Custodial legal entity (Steward-Owned Purpose Trust or Golden-Share vehicle), multi-class global trademark filings, and external counsel sign-off on `OQ-S3`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds cryptographic supply-chain provenance across commit, build, and release steps. |
| [`10.1145/3798277`](https://doi.org/10.1145/3798277) | `adopt` | [verification](../research/verification.md) | Empirical unsafe-Rust study backs strict tooling gates and isolated `-sys` leaf boundaries. |
