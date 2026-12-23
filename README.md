<p align="center">
  <img src="./brand/assets/mark.svg" width="84" height="84" alt="Sharbh S-Enclave mark: two octagonal titanium S-jaws lock around a central forged-rust diamond kernel" />
</p>

<h1 align="center">Sharbh</h1>

<!-- srx:sync:start:narrative_hero -->
<p align="center">
  <strong>Run agents locally. Keep secrets contained.</strong><br />
  Pronounced <strong><code>SHAHRB</code></strong> (<code>/ʃɑːrb/</code>). One immutable pure-Rust kernel governs six native surfaces, eight lazy worker domains, and fail-closed Cedar policies.<br />
  Zero Docker · Zero leaked secrets · Zero telemetry by default.
</p>
<!-- srx:sync:end:narrative_hero -->

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-EA580C?style=flat-square" alt="License: Apache-2.0" /></a>
  <a href="./Cargo.toml"><img src="https://img.shields.io/badge/Rust-Edition_2024_%C2%B7_1.92.0+-0D1117?style=flat-square&logo=rust&logoColor=white" alt="Rust Edition 2024, MSRV 1.92.0+" /></a>
  <a href="./specs/README.md"><img src="https://img.shields.io/badge/Workspace-44_Crates_%C2%B7_6_Surfaces-161D29?style=flat-square" alt="44 crates across 6 native surfaces" /></a>
  <a href="https://sharbh.dev/"><img src="https://img.shields.io/badge/Docs_Portal-0_B_JS_%C2%B7_0_B_WASM-16A34A?style=flat-square" alt="Static portal with 0 B JS and 0 B WASM" /></a>
  <a href="https://github.com/SharbhDev/sharbh/actions/workflows/ci.yml"><img src="https://github.com/SharbhDev/sharbh/actions/workflows/ci.yml/badge.svg" alt="CI status" /></a>
  <a href="https://github.com/SharbhDev/sharbh/actions/workflows/docs.yml"><img src="https://github.com/SharbhDev/sharbh/actions/workflows/docs.yml/badge.svg" alt="Docs check status" /></a>
</p>

<p align="center">
  <a href="https://sharbh.dev/"><strong>Website</strong></a> &nbsp;·&nbsp;
  <a href="#choose-your-path">Quickstart</a> &nbsp;·&nbsp;
  <a href="#see-it-in-action">Preview</a> &nbsp;·&nbsp;
  <a href="#problem-statement">Budgets</a> &nbsp;·&nbsp;
  <a href="#six-native-surfaces">Surfaces</a> &nbsp;·&nbsp;
  <a href="#architecture">Architecture</a> &nbsp;·&nbsp;
  <a href="#security-model">Security</a> &nbsp;·&nbsp;
  <a href="#why-the-name-sharbh">Story</a> &nbsp;·&nbsp;
  <a href="#roadmap">Roadmap</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/hero-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/hero-light.svg" />
    <img alt="Sharbh S-Enclave 4-plane local architecture: six native surfaces connect through srxd and fail-closed Cedar policy to isolated lanes, holdout checks, blocked egress, and atomic CAS undo" src="./brand/assets/hero-dark.svg" width="100%" />
  </picture>
</p>
<p align="center"><sub>S1 — S-Enclave 4-plane runtime architecture (<code>VERSION 0.0.1</code> active scaffold · <code>v0.1.0</code> target design)</sub></p>

> **In one line:** One local-first pure-Rust runtime to run, isolate, and verify code agents across six native surfaces with zero Docker and zero leaked secrets.

**Sharbh** replaces heavy Electron shells and permissive agent wrappers with one resident Rust daemon (`srxd`), typed IPC, and fail-closed defaults. Zero accounts, zero cloud lock-in, zero bundled copyleft code.

* **44 pure-Rust crates across 6 surfaces:** Desktop (`gpui`), Terminal (`ratatui`), Mobile & Tablet (`libsrx_mobile`), CLI & Daemon (`srx` / `srxd`), thin Web (`wasm32`), and read-only TV Kiosk.
* **Fail-closed Cedar firewall and scoped credential proxy:** Child processes receive zero raw API keys or SSH sockets; `ScopedReverseProxy` injects tokens only on pinned routes.
* **Independent verification and instant rollback:** Hidden holdout tests (`srx-oracle`), three check lanes (`srx-verify` with `cvc5`), and per-turn `CAS` snapshots power `/undo`.

<!-- srx:sync:start:readme_status -->
> [!NOTE]
> **Release status (`VERSION 0.0.1`):** This repository holds architecture specs, 15 core principles, 20 accepted ADRs, and a release roadmap. **Available today:** the [Cross-ADE feature matrix](./features/matrix.md), the [664-tool audit](./dossiers/README.md), [226 papers](./research/README.md), and [10 crate specs](./specs/README.md). **Next milestone (`v0.1.0`):** a 3-OS Desktop, TUI, Mobile/Relay, Verify/Index, and full pure-Rust RSCode IDE ADE (`38` crates; `9` CLI binaries, `16` desktop binaries, `srx-mobile`, and `srx-relay`).
<!-- srx:sync:end:readme_status -->

## Choose Your Path

Start directly from the track that fits your role:

| Explore Live (`0 B JS`) | Verify Locally (`v0.0.1`) | Read Specs & Architecture |
| :--- | :--- | :--- |
| Browse [sharbh.dev](https://sharbh.dev/) and test zero-JS drills in the browser. | Clone the repo and run pure-Rust `cargo xtask` checks right now. | Inspect trait contracts, IPC frames, Cedar rules, and 20 ADRs. |
| [Token Lab](https://sharbh.dev/learn/play/tokens/) · [Lattice Drill](https://sharbh.dev/learn/play/lattice/) · [Undo DAG](https://sharbh.dev/learn/play/undo/) · [CEDAR: BREACH](https://sharbh.dev/learn/play/cedar/) | `cargo xtask docs check` · `cargo xtask validate` | [specs/README.md](./specs/README.md) · [design/architecture.md](./design/architecture.md) |

---

## See It in Action

Inspect sandbox status with `srx doctor`, check hidden holdouts with `srx-oracle`, verify policy rules with `srx-verify`, and inspect exact prompt tokens with `/context`:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/terminal-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/terminal-light.svg" />
    <img alt="Sharbh v0.1.0 terminal workflow preview showing srx doctor, srx-verify, srx-oracle, and /context" src="./brand/assets/terminal-dark.svg" width="100%" />
  </picture>
</p>

<p align="center"><sub>Planned <code>v0.1.0</code> workflow preview — active scaffold (<code>VERSION 0.0.1</code>). Web workspace (<code>app.sharbh.dev</code>) is <code>v0.3.0</code> staged — Access-Gated.</sub></p>

<details>
<summary><strong>Watch 3-scene animated walkthrough (live <code>v0.0.1</code> check → <code>v0.1.0</code> Cedar &amp; <code>/undo</code>)</strong></summary>

<p align="center">
  <img src="./brand/assets/demo.gif" alt="Animated three-scene Sharbh terminal walkthrough: live cargo xtask verification (664 dossiers, 44 crates, 226 papers, 20 ADRs), srx doctor Cedar firewall check, and srx-oracle holdout plus CAS /undo flow" width="100%" />
</p>

Interactive zero-JS browser drills: [Token overhead simulator](https://sharbh.dev/learn/play/tokens/) · [Cedar policy lattice](https://sharbh.dev/learn/play/lattice/) · [CAS `/undo` commit DAG](https://sharbh.dev/learn/play/undo/) · [CEDAR: BREACH containment arcade](https://sharbh.dev/learn/play/cedar/).

</details>

---

## Problem Statement

Current code-agent environments introduce five structural failures for local developers and security-sensitive teams:

| Failure Mode | Without Sharbh | With Sharbh (`v0.1.0` Target) |
| :--- | :--- | :--- |
| **Heavy Electron shells** | Chromium and Node consume `741–2,397 MiB` idle RAM before workspace open. | One resident `srxd` daemon (`<50 MB`) and native `gpui` desktop (`<= 180 MiB` PSS). |
| **Large idle prompts** | Tools send `19.5K–120K+` background tokens and lose exact logs after compaction. | `<1k`-token base prompt with hash-backed `CAS` log spans. |
| **Secret leakage** | Raw API keys and SSH sockets sit inside untrusted child environments. | Zero raw keys in child env; `ScopedReverseProxy` injects tokens on pinned routes. |
| **Unverified edits** | Agents read tests, ignore failures, and overwrite files without rollback. | Isolated hidden holdouts (`srx-oracle`), 3 check lanes, and per-turn `CAS` `/undo`. |
| **External lock-in** | Tools demand Docker, cloud accounts, or proprietary relays to start locally. | Zero Docker, local-first defaults (`AirgapLocal`), and `Apache-2.0` core. |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/budgets-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/budgets-light.svg" />
    <img alt="Sharbh resource and prompt budgets bar chart comparing CI exit budgets against common baselines" src="./brand/assets/budgets-dark.svg" width="100%" />
  </picture>
</p>

All Sharbh figures below are **CI exit budgets**, not released measurements:

| Dimension | Common Code-Agent Tools | Sharbh Target | Release |
| :--- | :--- | :--- | :--- |
| **Idle memory** | `741–2,397 MiB` RAM (Electron shells) | `<50 MB` `srxd`, `<15 MB` `srx-pty`, `<30 MB` `srx-tui` | `v0.1.0` |
| **Desktop memory** | Multi-process Chromium and Node runtimes | `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS` at `1440p`) | `v0.1.0` |
| **Prompt overhead** | `19.5K–120K+` idle tokens per turn | `<1k`-token base prompt and hash-backed log spans (`CAS`) | `v0.1.0` |
| **Secret safety** | API keys and SSH sockets in child env | Zero keys in child env; host proxy injects scoped tokens | `v0.1.0` |
| **Edit rollback** | Manual `git checkout` or lost history | Per-turn `CAS` snapshots and `/undo` rollback | `v0.1.0` |
| **Checks and proofs** | Agents read tests or ignore failures | Isolated hidden holdouts (`srx-oracle`) and 3 check lanes | `v0.1.0` |

---

## Six Native Surfaces

Every surface connects to the same resident `srxd` kernel over authenticated IPC or encrypted relay:

| Surface | Stack | Transport | Release | Role |
| :--- | :--- | :--- | :--- | :--- |
| **Desktop** | `gpui` (Metal, Vulkan, DirectX) | Native SHM / UDS | `v0.1.0` | Multi-pane editor, diff review, terminal, and agent workspace. |
| **Terminal** | `ratatui` over `srx-pty` | Local UDS / Pipe | `v0.1.0` | Low-RSS client for local shells, tmux replacement, and SSH hosts. |
| **Mobile & Tablet** | `libsrx_mobile` + `srx-relay` | Blind E2EE QUIC | `v0.1.0` | Encrypted iOS and Android companion approvals and session handoff. |
| **CLI & Daemon** | `srx` + `srxd` | Local UDS / Pipe | `v0.1.0` | Scriptable automation, policy checks, audit export, and headless CI. |
| **Web** | `wasm32` DOM + Canvas2D PTY | Zero Trust Relay | `v0.3.0` | Thin browser client (`<= 2.0 MiB` gzip core; `app.sharbh.dev` — Access-Gated). |
| **TV Kiosk** | `srx-kit::tv` (10-foot read-only UI) | Read-only LAN | `v0.3.0` | D-pad wallboard (`<= 2 Hz` redraw) with phone step-up approvals. |

<details>
<summary><strong>Planned <code>v0.1.0</code> CLI Preview and Core Capabilities</strong></summary>

**Design preview only — no packaged `v0.1.0` release exists yet (`VERSION 0.0.1`).** Target platforms for `v0.1.0` are macOS, Linux, Windows (ConPTY and Job Objects), iOS, and Android.

```bash
# Planned v0.1.0 workflow (no install package exists yet)
srx doctor                    # Check OS sandbox, Cedar rules, and audit chain
srx config show --defaults    # Show built-in fail-closed defaults and layers
srx --ui                      # Start gpui desktop on macOS, Linux, or Windows
srx --tui                     # Start local TUI on SSH or headless hosts

# In-session commands (planned v0.1.0)
:setup                        # Select a local loopback, BYOK, or BYO CLI agent
/context                      # Inspect exact prompt tokens and tokens per second
/undo                         # Restore files from the last CAS turn checkpoint

srx-lint README.md            # Check prose against Simplified Technical English
```

Core `v0.1.0` scope and guardrails:

* **Worktrees, orchestration, and review:** Ships copy-on-write worktrees (`srx-vcs`), unified task DAG orchestration, hash-anchored diff comments, GitHub plus read-only Linear/Jira views, Markdown/Image/PDF-metadata previews, and code indexing (`srx-index`).
* **Independent verification:** Runs three check lanes (`srx-verify` with `cvc5` policy proofs) and isolated hidden holdout tests (`srx-oracle`) before `Ship` verdicts.
* **Autonomy caps:** Default startup stays at `Manual` or `PairXp` (`SupervisedWave` with gates); `DarkFactory` requires explicit opt-in.
* **Optional external CLI interop:** First-party `srx-agent` runs under native Cedar checks. Optional API-key CLIs run behind scoped proxy injection (`OsSandboxOnly`), and OAuth CLIs require explicit opt-in escrow. Full details live in [design/roadmap.md](./design/roadmap.md) and [specs/README.md](./specs/README.md).

</details>

---

## Architecture

Three strictly isolated web origins pair with six native surfaces over one resident Rust daemon (`srxd`):

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/topology-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/topology-light.svg" />
    <img alt="Sharbh three-surface web and six-surface native topology diagram showing isolated origins, blind srx-relay, and local srxd daemon" src="./brand/assets/topology-dark.svg" width="100%" />
  </picture>
</p>

Terminal sessions (`srx-pty`) survive daemon restarts, and worker processes start only on demand:

```mermaid
flowchart TD
    subgraph Clients["Clients (Framed UDS / Named Pipe RPC)"]
        Cli["srx CLI, Ratatui TUI, gpui Desktop (v0.1.0)"]
        Mob["srx-mobile Phone, Tablet, TV + srx-relay (v0.1.0)"]
        Web["srx-web wasm32 Thin Client (v0.3.0)"]
    end

    subgraph Kernel["Trusted Kernel (srxd, under 50 MB)"]
        Core["srx-kernel: DAG, Leases, Breakers"]
        Pol["srx-policy: Cedar Policy Gate"]
        Sup["srx-sandbox: Supervisor Facade"]
    end

    subgraph Helpers["Isolated OS Peers and Helpers"]
        Pty["srx-pty: Session Mux + ConPTY (v0.1.0)"]
        Proxy["srx-proxy and srx-jail (v0.1.0)"]
        Oracle["srx-oracle: Hidden Tests (v0.1.0)"]
    end

    subgraph Workers["Lazy Disposable Workers"]
        W1["v0.1.0: agent, llm, vcs, mcp, lint, relay, index, verify"]
        W2["v0.2.0: webview, bots, design, dream"]
        W3["v0.3-0.4: collab, voice, computer, wasm, cluster"]
    end

    Clients -->|"UDS + Peer Creds"| Kernel
    Kernel -->|"Reconnect Secret"| Pty
    Sup -->|"Spawns"| Proxy
    Kernel -->|"AuditorView Barrier"| Oracle
    Kernel -->|"Lease-Bound RPC"| Workers
    Proxy -->|"Scoped Credentials"| Ext["LLM APIs, MCP, Interop Tools"]

    classDef client fill:#0D1117,stroke:#38BDF8,color:#F8FAFC,stroke-width:1.5px
    classDef kernel fill:#161D29,stroke:#EA580C,color:#F8FAFC,stroke-width:2px
    classDef helper fill:#0D1117,stroke:#4ADE80,color:#F8FAFC,stroke-width:1.5px
    classDef worker fill:#070A0F,stroke:#7E8C9E,color:#CBD5E1,stroke-width:1.2px
    classDef ext fill:#161D29,stroke:#F59E0B,color:#FDE68A,stroke-width:1.4px

    class Cli,Mob,Web client
    class Core,Pol,Sup kernel
    class Pty,Proxy,Oracle helper
    class W1,W2,W3 worker
    class Ext ext
```

### Sharbh Trinity and Two-Track Architecture

<!-- srx:sync:start:narrative_trinity -->
Sharbh (Track A) builds and ships in pure Rust with zero dependency on Track B research repositories (ADR-0009).

| Track / Wing | Repository | Role |
| :--- | :--- | :--- |
| **ACT-1 PRODUCT** (`sr / srx`) | [SharbhDev/sharbh](https://github.com/SharbhDev/sharbh) | Local-first pure-Rust runtime that isolates code agents with OS sandboxes, Cedar policies, and instant /undo rollback. |
| **SHARBH LABS · ACT-2 R&D** (`pn`) | [SharbhDev/prangri](https://github.com/SharbhDev/prangri) | Shulni-exclusive (.sn) UI toolkit for desktops, thin browsers, TVs, and 512 MiB ARM boards. |
| **SHARBH LABS · ACT-2 R&D** (`sn / .sn`) | [SharbhDev/shulni](https://github.com/SharbhDev/shulni) | Independent systems language that compiles explicit effects to strict ISO C11 for constrained hardware. |
<!-- srx:sync:end:narrative_trinity -->

<details>
<summary><strong>Component Memory Budgets (16 GB Host Targets)</strong></summary>

A host **Resource Lease Broker** tracks CPU RSS, GPU VRAM, codec slots, and priority (`Interactive > Foreground > Batch`). It hooks Linux PSI and macOS `memorystatus`.

| Component | Target Budget | Milestone | Notes |
| :--- | :--- | :--- | :--- |
| `srxd` | `<50 MB` idle (`<150 ms` start) | `v0.1.0` | Never evicted; owns `srx-kernel.db` and `srx-audit.db`. |
| `srx-pty` | `<15 MB` base (`<50 ms` start) | `v0.1.0` | One mux per workspace group; survives restarts. |
| `srx-proxy`, `srx-jail` | `<15 MB` proxy per session | `v0.1.0` | Built outside `srxd` to keep `srxd` minimal. |
| `srx-agent`, `srx-llm` | `<40 MB` / `<25 MB` idle | `v0.1.0` | Native `CAS` compaction; local models lease VRAM. |
| `srx-ui`, `srx-tui` | `<= 180 MiB` PSS / `<30 MB` | `v0.1.0` | `gpui` desktop (`<= 250 MiB` `VmRSS`); SSH/CLI client. |
| `srx-relay`, `srx-mobile` | `<25 MB` (`0 MB` idle) / `<80–140 MB` | `v0.1.0` | Lazy `srx-relay bridge` + push; iOS/Android `libsrx_mobile.{a,so}`. |
| `srx-oracle`, `srx-verify`, `srx-index` | `<30 MB` / `<40 MB` / `<30 MB` | `v0.1.0` | Hidden holdouts; `VerifyLane 0/1/2` + `cvc5`; LRU LSP pool. |
| `srx-webview`, `srx-bots`, `srx-dream` | Lazy (`0 MB`) / `<30 MB` / Lazy | `v0.2.0` | Out-of-process browser/PDF (`srx-design`); self-hosted webhooks. |
| `srx-collab`, `srx-web` | `<40 MB` / `<= 2.0 MiB` gzip | `v0.3.0` | `loro`, `iroh`, `BEP 52` COBs/A-V; DOM + Canvas2D PTY client. |
| `srx-voice`, `srx-computer` | `10–15 MB` VAD / Lazy (`0 MB`) | `v0.4.0` | `Parakeet` wakes on speech; pure-Rust 3-OS AX + emulator pane. |
| `srx-wasm`, `srx-cluster` | `<25 MB` / `<50 MB` idle | `v0.4.0` | AOT `WASI 0.3`; K8s crates stay walled inside `srx-cluster`. |

Full budget details live in [design/architecture.md](./design/architecture.md).

</details>

<!-- srx:sync:start:readme_adr_drawer -->
<details>
<summary><strong>Accepted Architecture Decisions (20 ADRs)</strong></summary>

Each external library sits behind a first-party Sharbh trait in [adr/README.md](./adr/README.md):

| ADR | Title | Scope |
| :--- | :--- | :--- |
| [ADR-0001](./adr/0001-ui.md) | GPU UI Framework | Desktop client (`srx-ui`), `AccessKit`, and multi-surface UI strategy |
| [ADR-0002](./adr/0002-crdt.md) | CRDT Engine | `ChangeId` provenance, single-writer per-peer COB refs, and `srx-collab` sync schema |
| [ADR-0003](./adr/0003-search.md) | Local Search Backend | `srx-index` storage and crash contract (`srx-index.db`) |
| [ADR-0004](./adr/0004-buffer.md) | Text Buffer Line | `srx-editor` text storage and offset conversions |
| [ADR-0005](./adr/0005-vt.md) | VT Parser Backend | `srx-pty` `VtBackend` trait and terminal escape parsing |
| [ADR-0006](./adr/0006-transport.md) | Agent Runtime and LLM Transport | `srx-agent` loop and `srx-llm` `LlmTransport` |
| [ADR-0007](./adr/0007-sandbox.md) | PTC and Extension Boundary | `v0.1.0` `0G` pure-Rust `srx-wasm`/`srx-wit` (`sharbh:core@1.0.0`), deferred `v0.4.0` `wasmtime >= 48.0.12` LTS AOT (`sharbh:core@2.0.0`), and `srx-policy` (`Cedar`, zero `OPA`/`Z3`). |
| [ADR-0008](./adr/0008-microvm.md) | Cross-Platform MicroVM Sandbox Interop | Optional out-of-process `Tier1MicroVm` `SandboxProvider` using `microsoft/nvx` (`MIT`, `Interop`) on Windows WHP and Linux KVM. |
| [ADR-0009](./adr/0009-shulini.md) | Two-Track Architecture (Track A Baseline and Track B Shulini) | Track A Rust baseline isolation and excluded Track B (`srx-sn`, `srx-sbc`, `Shulini`, `Pratyangira`) |
| [ADR-0010](./adr/0010-pqc.md) | Track A Post-Quantum Cryptography Trust Plane | Track A hybrid PQC TLS 1.3 (`X25519MLKEM768`), external non-LTO `srx-pqc-sys` archive, `srx-policy`/`srx-relay`/`srx-sandbox` trust-plane boundaries, and `G17.1`–`G17.7` |
| [ADR-0011](./adr/0011-inference.md) | Local-First Hybrid LLM Inference | Local-first hybrid LLM routing, `srxd`-owned supervision, 16 GiB `ResourceLeaseBroker`, gated Phase 2 `srx-llm-local`, and Phase 3 DSL rejection |
| [ADR-0012](./adr/0012-font.md) | First-Party Clean-Room Apache-2.0 Nerd Font Suite | Zero-dependency `crates/srx-font`, `Normal` and `Mono` `Apache-2.0` Nerd Font `.ttf` generation, pure-Rust `.ttf` patcher, and `U+E900..=U+E936` `PUA` allocation |
| [ADR-0013](./adr/0013-arcade.md) | Procedural 3D Developer Arcade (`srx-arcade`) | — |
| [ADR-0014](./adr/0014-platforms.md) | Dedicated Platforms, Signed Hub, and Aggregator Interop | `Sharbh Hub`, `Sharbh Gateway`, sibling-repo topology, `DSSE`/`TUF` manifest trust, `ZdrAssurance`, and Hugging Face / OpenCode Zen & Go `Interop` |
| [ADR-0015](./adr/0015-plugin.md) | Unified Plugin Ecosystem and Supply-Chain Boundary | Staged unified `Plugin` ecosystem (`v0.1.0` through `v0.4.0`), `plugin.toml` convergence over `srx-mcp::customizations`, `srx-policy::hub` `DSSE`/`TUF` reuse, non-rewindable trust tables (`KERNEL_SCHEMA_VERSION = 5`), `O(1)` `Cedar` templates, and `UiSlotTree`. |
| [ADR-0016](./adr/0016-blobs.md) | Content-Verified Blob and Torrent Distribution | Content-verified blob distribution (`srx-blob` inside `crates/srx-collab`), `iroh 1.7.0` + `iroh-blobs 0.105.0` default transport, `hub_download.rs` `BEP 52` WebSeed reuse, `.srx/blobs/<name>.toml` pointers, `librqbit 9.1.0` Phase 0 exclusion, and default-off `--features blob-bt` gate. |
| [ADR-0017](./adr/0017-airgap.md) | Zero-RF Air-Gap Operation and Offline Transfer Bundles | Zero-RF `AirgapLocal` verification (`srx doctor --airgap`), `.srx-depot/` offline transfer bundles (`srx-sys --features depot`), `G17.5` `id-MLDSA65-Ed25519-SHA512` detached signing, `StreamingSecretScrubber` + `AirgapExportReceipt`, `KERNEL_V6_USER_VERSION = 6` replay ledger, three-lane `0700` quarantine, and `Shulni`/`Prangri` Trinity boundaries. |
| [ADR-0018](./adr/0018-proximity.md) | Orthogonal BLE 5 Proximity Mesh | Default-off desktop GATT-only BLE 5 sync (`srx-proximity` inside `crates/srx-collab`), `ForegroundManual` session-TTL pairing, `WanFrame`/`x25519`/`SSHSIG` reuse, `bao-tree` `1–4 KiB` leaves, zero-GPL `zbus` Linux adapter, `deny.toml` bans, frozen `SRX_MOBILE_ABI_VERSION = 1`, and `Shulni`/`Prangri` Trinity boundaries. |
| [ADR-0019](./adr/0019-licensing.md) | Sole Apache-2.0 Licensing, DCO, and Sovereignty Boundary | Sole `Apache-2.0` licensing across all `SharbhDev` OSS repositories (`44` workspace crates + `11` excluded crates), `sn-base` `LLVM-exception`, DCO-only contributions, explicit `REUSE.toml`, `4`-submodule HTTPS allowlist, and provenance notes. |
| [ADR-0020](./adr/0020-commercial.md) | Commercial Boundary, Zero-Entitlement Open Core, and Act-2 Trinity Gating | Zero-entitlement `Apache-2.0` workspace boundary, one-way `SharbhDev/sharbh-enterprise` separation, Phase-1 headless seams (`AuditExporter`, `CMD_AUDIT_EXPORT`/`CMD_DIAG_BUNDLE`, `OrgMdm` ACLs, `V-INV-21` DSSE), Act-2 `Shulni`/`Prangri` proof-gate stop-loss, and `cargo xtask validate` enforcement. |

</details>
<!-- srx:sync:end:readme_adr_drawer -->

---

## Security Model

Three orthogonal axes compile into [Cedar](https://www.cedarpolicy.com/) as the single policy source:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/security-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/security-light.svg" />
    <img alt="Sharbh containment flow showing untrusted agent lane entering fail-closed Cedar policy gate: pinned routes pass via ScopedReverseProxy while tainted shell or secret exfil stops at deny gate and logs to srx-audit.db" src="./brand/assets/security-dark.svg" width="100%" />
  </picture>
</p>

| Axis | Levels | Hard Guard |
| :--- | :--- | :--- |
| **Autonomy** | `Manual` · `PairXp` · `SupervisedWave` · `DarkFactory` | `DarkFactory` plus `Tier 3` blocks without a signed override. |
| **Sandbox** | `Tier 1` (microVM) · `Tier 2` (OS jail) · `Tier 3` (worktree) | `Tier 3` receives zero sockets or tokens; same-UID risk recorded. |
| **Egress** | `AirgapLocal` · `LanVpnMesh` · `InternetRelay` | Default `AirgapLocal`; tainted inputs block high-risk calls in all tiers. |

Five security invariants govern every session:

1. **Scoped credential proxy:** `ScopedReverseProxy` injects tokens only on pinned routes while child tools keep native OS TLS roots. Operators may enable local-CA MITM explicitly.
2. **Action-scoped taint gates:** Untrusted reads mark data spans. `Cedar` blocks tainted shell, plugin, protected-path write, and unpinned network actions without explicit approval.
3. **Hybrid post-quantum trust plane:** Track A pairs `ring` with `libcrux-ml-kem` for `X25519MLKEM768` TLS 1.3 inside the external `-fno-lto` `srx-pqc-sys` archive ([ADR-0010](./adr/0010-pqc.md)).
4. **Honest OS sandbox limits:** macOS `Seatbelt` and older Linux kernels cannot enforce strict kernel airgap alone. `srx doctor` reports `BestEffort` instead of silent downgrade.
5. **Hash-chained local audit ledgers:** Isolated SQLite databases separate kernel state, append-only hash-chained audit logs, search indexes, and rebuildable caches. Details live in [specs/sandbox.md](./specs/sandbox.md).

---

## Verify Locally

Clone the repository and use the live research catalog, normative specs, fonts, documentation portal, and pure-Rust validators right now:

| Resource | What You Get Today |
| :--- | :--- |
| [sharbh.dev](https://sharbh.dev/) | Dedicated pure-Rust documentation portal, architecture guides, and verified literature browser. |
| [ADE Tool Audit](./dossiers/README.md) | Verdict-classified dossiers across terminals, IDEs, agents, sandboxes, and orchestrators. |
| [Feature & Token Matrix](./features/matrix.md) | Side-by-side capability, prompt-overhead, and auth-flow comparisons across tools. |
| [Verified Academic Papers](./research/README.md) | `catalog.yaml`, PRISMA-S receipts, BibTeX, and Sharbh domain briefs. |
| [Normative Crate Specs](./specs/README.md) | Rust trait contracts, IPC frames, SQLite schemas, Cedar rules, and test gates. |
| [Core Principles](./principles/README.md) | Normative Rank 1–4 design rules with conflict precedence and literature backing. |
| [Accepted ADRs](./adr/README.md) | Locked foundation choices, trade-offs, fork paths, and exit triggers. |
| [Sharbh Apache-2.0 Nerd Fonts](./brand/fonts/README.md) | Zero-dependency `srx-font` suite (`Normal`, `Mono`, `Symbols`) with TrueType hinting, Extended Latin, Greek/Math, and Devanagari; generates local `.ttf` files in `dist/fonts/`. |
| [CEDAR: BREACH Arcade](https://sharbh.dev/learn/play/cedar/) | Procedural WebGL2 containment trainer (`srx-arcade`) behind a route-scoped CSP airlock ([ADR-0013](./adr/0013-arcade.md)). |

```bash
git clone https://github.com/SharbhDev/sharbh.git && cd sharbh
cargo xtask docs check                                     # Verify links, counts, and style rules
cargo xtask validate                                       # Check pure-Rust layout, TOML, SVGs, and hooks
cargo test --manifest-path crates/srx-docgen/Cargo.toml    # Run zero-dependency pure-Rust doc tests
cargo xtask package --target all --dry-run                 # Preview cross-platform package steps
```

---

## Roadmap

<!-- srx:sync:start:readme_roadmap_summary -->
All `44` crates map across four releases (`38 + 3 + 0 + 3 = 44`). Sharbh self-hosts at Checkpoint `0C` (`19` crates).
<!-- srx:sync:end:readme_roadmap_summary -->

| Release | Crates | Scope | Platforms |
| :--- | ---: | :--- | :--- |
| **`v0.1.0`** *(Next)* | `38` | Desktop, TUI, Mobile/Relay, Verify (`cvc5`), Oracle, Index, RSCode, Zed, OpenCode, Web & Voice parity. | macOS, Linux, Windows, iOS, Android, Web |
| **`v0.2.0`** | `+3` (`41`) | Design preview, webhook bots, and dream consolidation. | macOS, Linux, Windows |
| **`v0.3.0`** | `+0` (`41`) | TV and Web marketplace parity (`srx-web` promoted to `v0.1.0` `0I`). | Web, TV |
| **`v0.4.0`** | `+3` (`44`) | 3-OS accessibility automation, remote compute, optional K8s, and OTLP telemetry. | AX, SSH, optional K8s |
| **`v1.0.0`** | `44` frozen | Frozen wire and SQLite schemas, `10M` fuzz runs, Miri, `72 h` soak, SBOM, and `sigstore`. | All supported targets |

Full exit gates and per-crate milestones live in [design/roadmap.md](./design/roadmap.md).

---

## Why the Name Sharbh?

<p align="center">
  <img src="./brand/assets/hero.jpg" alt="Sharbh architectural hardware hero render: matte-obsidian chassis with dual titanium corridors and central kernel bay" width="100%" />
</p>

In classical Indian iconography, **Sharabha** is an eight-armed winged guardian that calms unchecked force. **Sharbh** (`SHAHRB`) applies that discipline to autonomous code agents: fast parallel workers governed by one calm, immutable kernel.

The **`S1 — S-Enclave`** mark encodes that story in pure geometry: two octagonal titanium **S-jaws** lock around one central **forged-rust diamond kernel**. Public web surfaces and this repository pair that flat vector mark (`mark.svg`, `mono.svg`, `wordmark.svg`) with anodized hardware plates.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="./brand/assets/emblem.jpg" alt="Sharbh S-Enclave anodized CNC hardware plate with forged-rust diamond core" width="320" /><br />
      <sub><strong>S1 — S-Enclave CNC Plate</strong> · Interlocking titanium jaws guard the core</sub>
    </td>
    <td align="center" width="50%">
      <img src="./brand/assets/face.jpg" alt="Sharbh vertical macro hardware study: dark aluminum fins framing a precision titanium core slit" width="240" /><br />
      <sub><strong>Thermal Core Study</strong> · Dual containment rails around the kernel slit</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="./brand/assets/trinity-banner.jpg" alt="Sharbh Trinity architectural banner showing Prangri in Storm Cobalt on the left behind StranglerSeam, Sharbh S-Enclave in Forged Rust at the center, and Shulni in Emerald on the right across a zero-link build air-gap" width="100%" />
</p>

The **Sharbh Trinity** pairs [**Sharbh**](https://sharbh.dev/) (`sr` / `srx`, center, Forged Rust) with two wing repositories: [**Prangri**](https://prangri.dev/) ([GitHub](https://github.com/SharbhDev/prangri), `pn`, left wing, Storm Cobalt), a Shulni-exclusive (`.sn`) UI toolkit per `ADR-0003`, and [**Shulni**](https://shulni.dev/) ([GitHub](https://github.com/SharbhDev/shulni), `sn` / `.sn`, right wing, Emerald), a systems and UI language emitting strict ISO C11 and `WASI 0.3`. See [brand/ICONOGRAPHY.md](./brand/ICONOGRAPHY.md) for asset standards and [brand/social/README.md](./brand/social/README.md) for platform brand kits.

---

## Documentation

<!-- srx:sync:start:readme_docs_table -->
| Doc | Contents |
| :--- | :--- |
| [principles/README.md](./principles/README.md) | 15 normative core principles (`P-01`–`P-15`), Rank 1–4 precedence, and literature backing. |
| [design/roadmap.md](./design/roadmap.md) | `v0.1.0`–`v1.0.0` crate partition (`38 + 3 + 0 + 3 = 44`), exit gates, and pre-kickoff freeze checklist. |
| [specs/README.md](./specs/README.md) | 10 normative Rust crate specifications, workspace DAG, and config map. |
| [design/architecture.md](./design/architecture.md) | Master system architecture, CUJs, alternatives, NFRs, and file-by-file plan. |
| [features/matrix.md](./features/matrix.md) | Cross-ADE feature matrix, token-overhead matrix, and auth-rotation matrix. |
| [adr/README.md](./adr/README.md) | 20 accepted Architecture Decision Records and exit triggers. |
| [AGENTS.md](./AGENTS.md) | Clean-room rules, license allowlist, Mermaid standard, and ASD-STE100 rules. |
<!-- srx:sync:end:readme_docs_table -->

<details>
<summary><strong>Research, Competitive Audit, and Packaging Index</strong></summary>

<!-- srx:sync:start:readme_research_drawer -->
* [principles/README.md](./principles/README.md) — 15 normative core principles (`P-01`–`P-15`), conflict precedence, and literature backing.
* [dossiers/README.md](./dossiers/README.md) — Master index of 664 tool dossiers, 3 workspace audits, and 23 `anomalyco` projects.
* [design/landscape.md](./design/landscape.md) — 16-track verdict ledger (`263 Supersede`, `65 Foundation`, `261 Interop`, `75 Disqualified`), crate audit, and threat model.
* [features/README.md](./features/README.md) — 20 feature docs (`16` subsystem specs, `matrix.md`, `freeze.md`, `unified.md`, and `wishlist.md`).
* [research/README.md](./research/README.md) — 226 verified academic papers (`catalog.yaml`, `papers.yaml`, `references.bib`, and 12 domain briefs).
* [design/sharbh.md](./design/sharbh.md) — Concept brief and cross-track analysis.
* [design/gtm.md](./design/gtm.md) — Master Go-to-Market (GTM) strategy, ICPs, PLG flywheel, and 16-track displacement playbook.
* [design/business.md](./design/business.md) — Business model, two-pillar commercial boundary, unit economics, and permanent Apache-2.0 pledge.
* [design/venture.md](./design/venture.md) — Trinity 90/10 priority, `M0`–`M4` proof gates, and angel-readiness controls.
* [design/narrative.md](./design/narrative.md) — Canonical problem-led narrative, `brand/narrative.yaml` schema, and honesty gates.
* [design/platforms.md](./design/platforms.md) — Dedicated platforms (`hub.sharbh.dev`, `api.sharbh.dev`, `ADR-0014`), manifest trust, and aggregator interop.
* [design/marketplace.md](./design/marketplace.md) — Federated marketplace catalog, static discovery, and verified distribution.
* [design/plugins.md](./design/plugins.md) — Unified plugin ecosystem (`ADR-0015`), `plugin.toml`, and `O(1)` `Cedar` templates.
* [design/blobs.md](./design/blobs.md) — Content-verified blob and BitTorrent distribution (`srx-blob`, `ADR-0016`).
* [design/inference.md](./design/inference.md) — Local-first hybrid LLM inference (`ADR-0011`), `WeightCasStore`, and KV telemetry.
* [design/sovereignty.md](./design/sovereignty.md) — Hostile-takeover and copyright-claim defense across Sharbh, Shulni, and Prangri.
* [design/airgap.md](./design/airgap.md) — Zero-RF air-gap operation and offline transfer bundles.
* [design/proximity.md](./design/proximity.md) — Orthogonal BLE 5 proximity mesh DTN for offline sync.
* [design/swarm.md](./design/swarm.md) — Swarm command lifecycle, functional roles, and merge orchestration.
* [design/settings.md](./design/settings.md) — Cross-ADE application settings, sensible defaults, and keybindings matrix.
* [design/journeys.md](./design/journeys.md) — End-to-end developer workflow and journey analysis.
* [design/portal.md](./design/portal.md) — Unified web platform design (`sharbhdev.github.io/sharbh`, `sharbh.dev`, `app.sharbh.dev`).
* [design/arcade.md](./design/arcade.md) — Procedural 3D developer arcade (`srx-arcade`, `ADR-0013`).
* [design/icons.md](./design/icons.md) — Clean-room `Apache-2.0` vector icon system (`srx-icons` and `srx-font`).
* [design/workbench.md](./design/workbench.md) — Native GPUI desktop workbench redesign RFC.
* [design/diligence.md](./design/diligence.md) — M0 CISO discovery guide and 90-second technical angel diligence brief.
* [design/mesh.md](./design/mesh.md) — Decentralized distributed compute and inference mesh architecture.
* [design/narrative.md](./design/narrative.md) — Trinity canonical narrative playbook.
* [design/pitch.md](./design/pitch.md) — Trinity pitch deck and `/investors/` structure.
* [design/sublime.md](./design/sublime.md) — `0.1.0` Sublime Text core editing parity specification.
* [design/morph.md](./design/morph.md) — Core auto-detected Morphing UI (`F0`–`F4`), uncapped VRR refresh, and dual `UiCore`/`UiGlamour` leases.
* [design/voice.md](./design/voice.md) — Trinity verbal identity kit (`brand/VOICE.md`), locked taglines, phonetics, and `Apache-2.0` copy rules.
* [brand/DESIGN.md](./brand/DESIGN.md) — Visual design system, OKLCH themes, typography, and Safety Capsule rules.
* [brand/ICONOGRAPHY.md](./brand/ICONOGRAPHY.md) — Brand rules, color tokens, first-party `Apache-2.0` vector IR icons, and TUI glyph fallbacks.
* [brand/fonts/README.md](./brand/fonts/README.md) — Clean-room `Apache-2.0` Sharbh Nerd Font suite (14 Normal, Mono, and Symbols variants).
* [scripts/README.md](./scripts/README.md) — pure-Rust `cargo xtask` automation and cross-platform packager (2 manifests/tools, dry-run ready ahead of `v0.1.0`).
<!-- srx:sync:end:readme_research_drawer -->

</details>

* **Investor thesis (informational only):** [pitch/README.md](./pitch/README.md) · [sharbh.dev/investors/](https://sharbh.dev/investors/) (zero-JS thesis deck, pre-revenue and pre-incorporation at `0.0.1`).

---

## License and Author

Apache-2.0 License — Copyright 2026 Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`). Zero CLA required (DCO-only via `Signed-off-by:`). Clean-room `Apache-2.0` core ([LICENSE](./LICENSE), [NOTICE](./NOTICE), [DCO](./DCO), [TRADEMARKS.md](./TRADEMARKS.md)); see [AGENTS.md](./AGENTS.md) for the strict Cargo license allowlist.

* **Follow releases:** Star or Watch this repository and track [Releases](https://github.com/SharbhDev/sharbh/releases).
* **Contribute & security:** [CONTRIBUTING.md](./CONTRIBUTING.md) · [SECURITY.md](./SECURITY.md) · [CONDUCT.md](./CONDUCT.md) · [GOVERNANCE.md](./GOVERNANCE.md) · [MAINTAINERS.md](./MAINTAINERS.md) · [SUPPORT.md](./SUPPORT.md) · [CHANGELOG.md](./CHANGELOG.md).
* **Writing standard:** All Sharbh documentation follows Simplified Technical English (`ASD-STE100 Issue 9`) with zero bundled copyrighted dictionary files.

<p align="center"><sub><a href="#sharbh">Back to top</a></sub></p>
