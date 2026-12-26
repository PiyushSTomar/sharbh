# moonrepo proto

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [moonrepo/proto](https://github.com/moonrepo/proto) *(`moonrepo.dev/proto`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`, moonrepo, Inc)
* **Language / Stack:** **Rust** pluggable multi-language version manager (`crates/`, `plugins/`, `registry/`, `package/`, `e2e/`, `docs/`, `dev/`, `version/`, `Cargo.toml`, `Cargo.lock`, `.prototools`, `.protolock`, `dist-workspace.toml`, `flake.nix`, `flake.lock`, `justfile`, `rust-toolchain.toml`, `.agents/`, `.claude/`, `depot.json`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **moonrepo proto** (`moonrepo/proto`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `moonrepo/proto` | SPDX `MIT` | release `v0.65.2` | stars `1,474` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Pure-Rust `proto` CLI built from `crates/` and `Cargo.toml` managing pinned language runtimes and WASM plugins. |
| **TUI** | Partial | Interactive prompts and progress output inside terminal runs. |
| **Desktop GUI** | None | CLI-first version manager. |
| **IDE** | Partial | Ships `.prototools`, `.protolock`, `.vscode/`, `.agents/`, and `.claude/`. |
| **Web** | None | No bundled web console inside the repository. |
| **Mobile** | None | Workstation/CI CLI tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,474` stars, `106` forks, and `22` open issues on `moonrepo/proto` (`master` branch).
* **WASM plugin architecture:** Component tags highlight `warpgate-v0.39.2`, `proto_pdk_api-v0.37.1`, `proto_core-v0.65.2`, and `proto_cli-v0.65.2`.
* **Declarative lockfiles:** Repository tracks `.prototools` and `.protolock` alongside `dist-workspace.toml`.
* **Release cadence:** Latest `v0.65.2` (`2026-12-22`), preceded by `v0.65.1` (`2026-12-21`) and `v0.65.0` (`2026-12-11`).

---

## Core Concepts and Technical Mechanisms

* **Modular Rust workspace (`crates/`, `Cargo.toml`, `Cargo.lock`):** Separates `proto_core`, `proto_cli`, `proto_pdk_api`, and `warpgate` cleanly for reuse and maintenance.
* **WASM plugin isolation (`plugins/`, `registry/`, `warpgate`):** Executes extensible tool plugins inside WebAssembly rather than unsandboxed host shell scripts.
* **Tool declarations and lockfiles (`.prototools`, `.protolock`):** Pins language/runtime versions and checksums deterministically per workspace.
* **PDK contract (`proto_pdk_api`):** Exposes a typed plugin development kit API for third-party tool backends.
* **Toolchain pin (`rust-toolchain.toml`, `version/`):** Controls compiler versions and release metadata strictly.
* **Packaging and distribution (`dist-workspace.toml`, `package/`, `depot.json`):** Automates cross-platform binary packaging and builds.
* **End-to-end verification (`e2e/`):** Validates plugin resolution, lockfile verification, and CLI commands end to end.
* **Contributor tooling (`justfile`, `dev/`, `flake.nix`, `flake.lock`):** Standardizes reproducible development commands.
* **Documentation (`docs/`, `CHANGELOG.md`, `CONTRIBUTING.md`):** Publishes user guides and version history.
* **Agent config metadata (`.agents/`, `.claude/`, `.vscode/`):** Guides AI-assisted contributor workflows.
* **Why Sharbh uses it as Interop:** Sharbh keeps core builds native and pure Rust (`srx-xtask`, `srx-sandbox`). It interops cleanly with **`MIT`** `proto` inside `srx-sandbox` when user repositories define `.prototools` and `.protolock` (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-sandbox (Pure Rust)"] --> Tools["User Repo (.prototools + .protolock)"]
    Tools --> CLI["proto_cli (v0.65.2, MIT)"]
    CLI --> Core["proto_core Resolver"]
    Core --> Gate["warpgate WASM Host"]
    Gate --> Plug["plugins/ + registry/ (proto_pdk_api)"]
    Plug --> Bin["Pinned Language Runtimes"]
```

---

## Release Notes and Feature Evolution

* **`v0.65.2` (`2026-12-22`, pushed `2026-12-23`, `1,474` stars, `MIT`):** Latest patch release alongside `proto_core-v0.65.2` and `proto_cli-v0.65.2`.
* **`v0.65.1` (`2026-12-21`) and `v0.65.0` (`2026-12-11`):** Active release cadence with very low `22` open issues.
* **WASM runtime tags:** `warpgate-v0.39.2` and `proto_pdk_api-v0.37.1` evolve cleanly alongside the CLI.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `.prototools`, `.protolock`, `dist-workspace.toml`, `Cargo.toml`, `rust-toolchain.toml`, and `justfile`.
* **Security controls:** Pin WASM plugin sources and checksums in `.protolock`, quarantine untrusted third-party plugins inside `srx-sandbox`, and keep download tokens in `srx-vault`.
* **Keybindings:** None; headless CLI tool.

---

## Developer Workflow Analysis

1. **Keep Sharbh native:** Build Sharbh itself strictly with `cargo xtask` (`srx-xtask`, `ADR-0008`).
2. **Detect `.prototools` repos:** Run external `proto` inside `srx-sandbox` only when user repositories opt in to `.prototools`.
3. **Require `.protolock` pinning:** Verify locked plugin and binary checksums inside `srx-verify`.
4. **Vault auth tokens:** Store private registry or GitHub download tokens strictly inside `srx-vault`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,474` stars, `106` forks, and `22` open issues on `moonrepo/proto` (`MIT`).
* **WASM plugin startup latency and shim overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Install speed vs. `asdf`/`mise`:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Remote plugin fetching:** Fetching unpinned WASM plugins from remote registries introduces supply-chain risk unless locked via `.protolock`.
* **Pre-1.0 churn:** Rapid `0.65.x` releases require CI pinning to avoid unexpected behavior changes.
* **User pain points:** Smaller community footprint (`1,474` stars) than `asdf` (`25,717` stars) or `mise` (`37,421` stars), and separate plugin ecosystem from `.tool-versions`.

---

## Architectural Trade-offs and Limitations

* **WASM plugin isolation vs. smaller ecosystem:** Using WebAssembly (`warpgate`) beats unsandboxed shell plugins on security, yet has a smaller community catalog than `asdf`.
* **External Rust CLI vs. embedded core:** Sharbh keeps workspace tooling lean in `srx-xtask` and treats `proto` as an **`Interop`** target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`MIT`** pure-Rust architecture (`1,474` stars, `22` issues, `v0.65.2`). | Smaller ecosystem than `asdf` (`25,717`) and `mise` (`37,421`). |
| WASM plugin isolation (`warpgate`) + `.protolock` checksum locking. | Rapid pre-1.0 releases (`v0.65.x`) require disciplined pinning. |

| Opportunities | Threats |
| :--- | :--- |
| Strong security model aligns closely with Sharbh `WASI`/sandbox posture. | `mise` captures broader developer mindshare with `.tool-versions` parity. |
| Modular crates (`proto_core`, `warpgate`) demonstrate clean Rust design. | Unpinned remote WASM plugins still require supply-chain verification. |

* **Strategic takeaway:** Favor WASM-isolated **`MIT`** `proto` alongside `mise` and `pixi` as clean permissive toolchain **`Interop`** options inside `srx-sandbox`.

---

## Competitive Positioning and TCO

| Dimension | proto (`v0.65.2`) | asdf (`v0.20.3`) | Pixi (`v0.87.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | **`BSD-3-Clause`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Pure Rust (WASM) | Go + shell plugins | Pure Rust | Pure Rust (`srx-sandbox`) |
| Lockfile support | `.protolock` | Limited | `pixi.lock` | `Cargo.lock` + `srx-verify` |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund only local runtime storage and CI caching.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants reproducible, checksum-locked multi-language toolchains without unsandboxed shell plugins.
* **Rust/JS developer:** Wants fast native version switching with `.prototools` and WASM extensibility (`proto_pdk_api`).
* **Security operator:** Wants tighter plugin sandboxing (`warpgate`) than legacy shell-based version managers.
* **Switching costs and lock-in:** Low — `.prototools` declares standard language versions and `MIT` licensing keeps exit friction low.

---

## STRIDE Threat Model

| Category | Risk in proto (`v0.65.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue registry serves forged WASM plugin | Pin plugin sources and verify `.protolock` |
| **Tampering** | Mutated runtime archive during download | Verify checksums inside `srx-verify` |
| **Repudiation** | Unrecorded `.prototools` changes | Sign config commits in Git |
| **Information Disclosure** | Private download tokens in shell env | Store tokens strictly inside `srx-vault` |
| **Denial of Service** | Remote plugin download outage | Cache pinned WASM plugins locally |
| **Elevation of Privilege** | Plugin requests excessive host capabilities | Enforce fail-closed `srx-sandbox` and `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Checksum mismatch in `.protolock` | High | Low | Supply-chain block | `proto` / `srx-verify` | Abort install and verify upstream hash |
| Pre-1.0 CLI breaking change | Medium | Medium | CI setup failure | Pinned CLI version | Revert `proto` tag cleanly |
| Plugin registry outage | Medium | Low | Cold setup fails | Network timeout | Fall back to local cache |
| Missing runtime version | Low | Medium | Command fails to start | Pre-flight check | Prompt user to install locked version |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Modern Rust, TypeScript, and moonrepo teams seeking WASM-extensible runtime version management. |
| **Positioning & Messaging** | Markets "A pluggable multi-language version manager." |
| **Distribution & Acquisition Channels** | Distributed via `moonrepo/proto` (`1,474` stars), `moonrepo.dev/proto`, Cargo, and installers. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Pairs with `moon` monorepo tooling to drive adoption across multi-language teams. |
| **Ecosystem, Partnerships & Moats** | WASM PDK (`warpgate`, `proto_pdk_api`), `.protolock`, and clean **`MIT`** Rust crates. |
| **Retention, Expansion & Risks** | `.prototools` workflows retain teams; `mise` and `asdf` hold larger install bases. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust self-hosting:** Keep Sharbh internal automation self-contained inside `srx-xtask` (`ADR-0008`).
* **Sandbox-aligned interop:** Pair cleanly with WASM-isolated **`MIT`** `proto` inside `srx-sandbox` for `.prototools` repos.
* **Vaulted download creds:** Store private registry tokens inside `srx-vault` and verify `.protolock` hashes via `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes moonrepo proto Effective Today

* Combines a clean **`MIT`** pure-Rust workspace (`1,474` stars, `v0.65.2`, `22` issues) with WASM plugin isolation (`warpgate`), `proto_pdk_api`, and `.protolock` determinism.

### 2. How Sharbh Outperforms or Uses It

* **Optional `.prototools` interop:** Runs external `proto` inside `srx-sandbox` when user repositories define `.prototools` (`ADR-0008`).
* **Zero extra version-manager dep:** Keeps Sharbh's own builds pure Rust inside `srx-xtask`.
* **Vaulted & locked hygiene:** Verifies `.protolock` checksums in `srx-verify` and isolates download creds inside `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Pre-1.0 rapid release churn requiring strict CI pinning.
* Remote plugin fetching without offline-first locked verification.
* Depending on an external version manager for core ADE operation.

---

## Primary Sources

* [moonrepo/proto Repository (MIT)](https://github.com/moonrepo/proto)
* [proto Official Site](https://moonrepo.dev/proto)
* [proto `v0.65.2` Release Notes](https://github.com/moonrepo/proto/releases/tag/v0.65.2)
* [proto `LICENSE`](https://github.com/moonrepo/proto/blob/master/LICENSE)

---

## Cross-References

* [asdf Dossier](../asdf/README.md)
* [Pixi Dossier](../pixi/README.md)
* [mise Dossier](../mise/README.md)
* [Flox Dossier](../flox/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
