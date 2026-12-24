# Feature Spec: All Six User Interfaces (CLI, GUI, Web, Mobile, Tablet, TV)

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx`, `srx-tui`, `srx-ui`, `srx-kit`, `srx-drive`, `srx-editor`, `srx-design`, `srx-web`, `srx-mobile`, `srx-icons`
* **ADRs:** [ADR-0001](../adr/0001-ui.md), [ADR-0002](../adr/0002-crdt.md), [ADR-0004](../adr/0004-buffer.md)
* **References:** [Features Index](./README.md) | [Feature Matrix](./matrix.md) | [Editor](./editor.md) | [Collaboration](./collaboration.md) | [Iconography](../brand/ICONOGRAPHY.md)

Sharbh ships six first-party interfaces over one immutable `srxd`, one framed `srx-proto` RPC schema, and one `ICONOGRAPHY` token system. It supports macOS (Metal), Windows (DirectX), Linux (Vulkan), Web, Mobile, Tablet, and TV (10-foot UI). It uses ConPTY on Windows and Unix PTY on macOS and Linux.

---

## 1. Shared Multi-Surface Architecture

```mermaid
flowchart TD
    Daemon["Immutable srxd (srx-proto RPC + loro CRDT + Git Refs)"]
    Daemon -->|"UDS / Named Pipe RPC + Unix PTY / ConPTY"| Cli["CLI (srx scriptable JSON / SARIF) and Ratatui TUI (macOS, Windows, Linux)"]
    Daemon -->|"UDS / Named Pipe RPC + Unix PTY / ConPTY"| Gui["GUI Desktop (gpui: Metal, DirectX, Vulkan on macOS, Windows, Linux)"]
    Daemon -->|"TLS WebTransport / WebSocket"| Web["Web Thin Client (Rust wasm32 + WebGPU)"]
    Daemon -->|"iroh QUIC E2EE + Blind-TLS 443 Fallback"| Mob["Mobile App (iOS / Android Phone, under 600 px)"]
    Daemon -->|"iroh QUIC E2EE + Blind-TLS 443 Fallback"| Tab["Tablet App (iPadOS / Android Tablet, 768 px plus)"]
    Daemon -->|"iroh QUIC E2EE + Blind-TLS 443 Fallback"| Tv["TV App (tvOS, Android TV, Kiosk, 10-Foot UI)"]
    Mob --- Core["Shared srx-mobile Rust FFI"]
    Tab --- Core
    Tv --- Core
```

---

## 2. Six Surface Specifications

| Surface | Binary / Target | Primary Runtime | Key Workflows | Budget and Constraint |
| :--- | :--- | :--- | :--- | :--- |
| **CLI and TUI** | `srx` (links `srx-tui` lib) | Pure Rust + `Ratatui` (`MIT`) | One binary: interactive TTY launches full-screen TUI; subcommands and piped I/O output plain text, JSON, or SARIF. | Under `30 MB` RSS; BMP Unicode, `--ascii-icons`; macOS, Windows, Linux. |
| **GUI Desktop** | `srx-ui` | `gpui` (`Apache-2.0`, [ADR-0001](../adr/0001-ui.md)) + `srx-kit` | Morphing `ThreadFirst <-> IdeFull`, editor, SHM GPU PTY, stacked diff review, `ChangeId` provenance, `/report` composer (`SPC h r`), native `tui_fallback` `MCP Apps`. | `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS` @ `1440p`); Metal, DirectX, Vulkan; built-in `AccessKit` (`0 ms` typing / `10–15 Hz` streams). |
| **Web Thin Client** | `srx-web` | Rust `wasm32` (DOM + Canvas2D PTY; optional `WebGPU` island) | Browser access to `srx web serve`, docs, boards, diffs, and terminal attach. | `<= 2 MB` gzip core (`<8 MB` CI cap); Worker WebCrypto P-256 PoP; zero storage secrets. |
| **Mobile (Phone)** | `srx-mobile` | Unified `libsrx_mobile.{a,so}` (8-symbol `srx_mobile.h` C-ABI) | One-hand hardware P-256 `Cedar` approvals, `OSC 7501` status, diff glance, voice PTT. | Under `600 px`; `<= 12 MiB` zero-secret iOS NSE; `iroh 1.7` + QR pairing. |
| **Tablet** | `srx-mobile` + `srx-kit::breakpoints` | Universal iOS/iPadOS + Adaptive Android shells | Adaptive split panes, hardware keyboard parity, native Scribble (vector ink `v0.4.0`). | `768 px` and wider; `120 ms` resize debounce; zero duplicate staticlib. |
| **TV (10-Foot)** | `srx-kit::tv` + `srx-ui --kiosk-tv` + `srx-web?mode=tv` | Kiosk, Web, Android TV Leanback (Apple tvOS gated `rustc >= 1.95.0`) | Read-only `TvSanitizedView` wallboard, 3 D-pad layouts, OLED shift, opaque claim QR. | `1080p`/`4K`, `5%` overscan, `<= 2 Hz` redraws, `STALE` after `60 s` offline. |

---

## 3. Adaptive Breakpoints and Handoff Contract

* **Compact (`<600 px` phone):** Single-column navigation bar, bottom approval sheet, push-to-talk voice button, and swipe diff cards.
* **Narrow Desktop (`600–767 px`):** Collapsible slide-over rail drawer and single active pane inside `srx-ui`.
* **Medium (`768–1023 px` foldable / portrait tablet):** Two-pane split pairing file/issue list with active editor, doc, or PTY.
* **Expanded (`>= 1024 px` landscape tablet / desktop / web):** Full morphing multi-pane workspace matching desktop keybindings and palette commands.
* **Adaptive fidelity (`F0`–`F4`, `FF-213`–`FF-216`):** Scale rendering effects with `MorphSliderState`, `OverlayKind::MorphPopover`, `PacingTier::InteractiveNative { refresh_mhz }`, and `/showcase/` (`0 B` JS) per [morph.md](../design/morph.md) and [ADR-0021](../adr/0021-morph.md).
* **TV / 10-Foot (`>= 1920 px`, 3 m viewing):** High-contrast D-pad focus rings, `>= 24 sp` body text, `>= 40 sp` headers, voice remote briefings, and companion phone handoff.
* **Live session handoff:** Switch an active terminal, review, doc, or call across all six surfaces via `TransferManifest`. `srx-mobile` and `srx-relay` ship in `v0.1.0` (`0E`); `loro` team sync and `srx-web` ship in `v0.3.0`. `v0.1.0` ships zero in-process OS WebViews inside `srx-ui`. Out-of-process `srx-webview` ships in `v0.1.0` (`0F`), and `srx-debug`, `srx-wasm`, and `srx-wit` ship in `v0.1.0` (`0G`). `srx-design` arrives in `v0.2.0`, and pure-Rust `srx-computer` arrives in `v0.4.0`.

---

## 4. Security and Offline Rules Across Surfaces

* **Zero SaaS relays required:** Desktop, web, mobile, and tablet connect directly over UDS, Windows named pipe, LAN TLS, or `iroh` QUIC E2EE.
* **Blind-TLS port-443 SNI fallback:** When firewalls block UDP/QUIC, `srx-collab` opens an encrypted WebSocket or TCP/443 stream through a self-hosted blind-SNI relay. `srxd` terminates TLS locally with OS-keyring keys and never exposes plaintext payloads or public CT-log hostnames.
* **QR pairing and device revocation:** Pair phones and tablets via short-lived QR keys stored in OS keychains. Revoke lost devices from `srxd` immediately.
* **Biometric `Non-Reversible` gate:** Voice commands and mobile taps require explicit confirmation before destructive edits, pushes, or policy overrides.
* **Read-only TV kiosk role and companion step-up:** Shared office TVs run under a read-only `Cedar` wallboard identity. Destructive `Non-Reversible` approvals require companion phone or tablet biometric confirmation, never a TV remote click.
* **Offline resilience:** Cache docs, issues, and pending approvals locally inside `loro` and `iroh` mailboxes (`Degraded-Queued` state).

---

## 5. Verification Targets

* Test `srx-proto` schema compatibility across `srx-tui`, `srx-ui`, `srx-web` (`wasm32`), and `srx-mobile`.
* Confirm `srx-web` stores zero bearer tokens or API keys inside browser `localStorage` or cookies.
* Verify responsive layout snapshots at `390 px`, `768 px`, and `1440 px` with `AccessKit` labels active.
* Verify Windows ConPTY attach and DirectX startup on `srx-tui` and `srx-ui`.
* Verify blind-TLS port-443 relay fallback forwards only ciphertext while OS-keyring keys never touch disk as plaintext PEM files.
* Verify D-pad focus traversal, `5%` overscan safe-area margins, and read-only TV kiosk `Cedar` denials on TV mode (`srx-kit::tv`).

---

## 6. Cross-Platform Packaging Targets

Sharbh builds all six interfaces for macOS, Windows, Linux, web, mobile, tablet, and TV. See [scripts/README.md](../scripts/README.md) for the release orchestrator and dry-run usage.

| Command | Interface / OS | Formats Produced |
| :--- | :--- | :--- |
| [scripts/README.md](../scripts/README.md) | All targets (`cargo xtask package`) | `SHA256SUMS` and optional `SSHSIG` |
| `cargo xtask package --target cli` | CLI and TUI (`macOS`, `Linux`, `Windows`) | `.tar.gz`, `.zip`, Homebrew formula, Scoop manifest |
| `cargo xtask package --target macos` | GUI Desktop (`macOS` Universal, Metal) | `Sharbh.app`, `.dmg`, `.pkg` |
| `cargo xtask package --target linux` | GUI Desktop (`Linux` `x86_64`/`aarch64`, Vulkan) | `.deb`, `.rpm`, `.AppImage`, `.tar.zst` |
| `cargo xtask package --target windows` | GUI Desktop (`Windows` native or `cargo-xwin`, DirectX) | `.msi`, `.msix`, `.zip`, `winget`/`scoop` manifests |
| `cargo xtask package --target web` | Web (`wasm32`, DOM + `Canvas2D` + WebGPU) | `sharbh-web-v<VERSION>.tar.gz` (`<= 2.0 MiB` payload), `srx web serve` `Containerfile` |
| `cargo xtask package --target mobile` | Universal Mobile and Tablet (`iOS`/`iPadOS`, `Android`) | `SrxMobile.xcframework` zip, `16 KB` ELF Android `cdylib` tar |
| `cargo xtask package --target relay` | Self-hosted `srx-relay` (`iroh-relay 1.4.2`) | `sharbh-relay-v<VERSION>.tar.gz`, `Containerfile.relay` |
| `cargo xtask package --target tv` | TV (`Android TV`, Kiosk, gated `tvOS` `>= 1.95.0`) | Kiosk `.tar.gz` (`srx-ui` + `wasm32` `srx-web`), Leanback `jniLibs` tar |

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Loop-Blinn GPU vector curves support crisp UI icons and glyphs across DPI tiers. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | Myers UI toolkit survey documents complexity limits across multi-surface toolkits. |
| [`2611.17955v1`](https://arxiv.org/abs/2611.17955v1) | `validate` | [agents](../research/agents.md) | `WebArena-Pro` validates reproducible multimodal web-surface evaluation checks. |
| [`2612.00173v1`](https://arxiv.org/abs/2612.00173v1) | `validate` | [terminal](../research/terminal.md) | `TerminalWorld` checks rendered terminal layout and visual state fidelity. |
