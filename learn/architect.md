# Sharbh Architect Handbook

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

---

## 1. Four-Plane Isolation Architecture

Sharbh separates user interaction, transport, policy orchestration, and untrusted execution into four distinct planes. A compromise in an outer plane cannot read host secrets or rewrite immutable history:

```mermaid
flowchart TD
    P4["Plane 04: Six Native Surfaces (CLI, TUI, GUI, Web, Mobile, TV)"]
    P3["Plane 03: Typed IPC and srx-relay (Blind E2EE)"]
    P2["Plane 02: srxd Kernel, Cedar Gate, and CAS Storage"]
    P1["Plane 01: Tier 1-3 Sandbox (MicroVM, OS LSM, CoW Worktree)"]

    P4 -->|"Typed Protocol"| P3
    P3 -->|"Encrypted Frames"| P2
    P2 -->|"Policy-Gated Spawn"| P1
```

Read the full process topology and ownership boundaries in [design/architecture.md](../design/architecture.md).

## 2. Kernel and Wire Protocol Contracts

Two normative specifications anchor runtime state and cross-surface communication:

* **`srx-kernel` ([specs/kernel.md](../specs/kernel.md)):** Owns session lifecycle, `srx-kernel.db` tables, `CAS` checkpoints, monotonic `srx-audit.db` logs, and `AgentPolicyGate` evaluation.
* **`srx-proto` ([specs/proto.md](../specs/proto.md)):** Defines typed framing, bounded `OSC` parsing, packed viewport frames (`PackedViewportFrameV1`), and versioned capability negotiation.

Every `Foundation` crate wraps behind a first-party Sharbh trait so future forks or clean-room replacements stay local to one adapter module.

## 3. Accepted Architecture Decision Records

All major substrate decisions live as numbered records in [adr/README.md](../adr/README.md) (31 accepted ADRs at `VERSION 0.0.1`):

| Scope | Why Sharbh Chose It |
| :--- | :--- |
| Native UI & Renderer | Pure-Rust GPU rendering with zero Electron/Chromium idle bloat |
| Collaborative State | Permissive `MIT` CRDT engine behind a clean adapter trait |
| Search & Indexing | Local SQLite `FTS5` and bounded symbol indexing for offline speed |
| Terminal Emulation | Memory-safe `VT` state machine and compact viewport frames |
| Encrypted Transport | Blind QUIC/TLS relay forwarding opaque ciphertext only |
| OS Sandbox & LSM | Defense in depth across Landlock/AppArmor, Seatbelt, and Job Objects |
| Local Inference | Zero-lock-in local model routing with structured grammar gates |
| MicroVM Isolation | Out-of-process `Tier 1` microVM interop without `GPL` kernel bundling |

## 4. Blind Relay and `Airgap-Local` Closure

Remote surfaces connect across `srx-relay` without exposing workspace plaintext to network intermediaries:

* Inner frames use end-to-end encryption negotiated directly between paired endpoints.
* `srx-relay` splices opaque ciphertext packets and cannot decrypt prompts, code, or terminal output.
* Under `Airgap-Local`, `srxd` blocks outbound relay traffic and external endpoints completely.
* `app.sharbh.dev` (`v0.3.0`) runs on an isolated origin with strict `COOP`, `COEP`, and `CSP` headers (`INV-SURF-06`).

Verify every transport invariant in [specs/collab.md](../specs/collab.md#4-security-privacy-and-failure-invariants).

## 5. Frozen 44-Crate Runtime Partition

Sharbh keeps standalone repository tools outside the frozen `44`-crate runtime partition:

| Release Window | Runtime Crates | Primary Scope |
| :--- | :---: | :--- |
| `v0.1.0` | `38` | Core kernel, proto, PTY, sandbox, TUI, Desktop UI, index, verify, oracle, and IDE |
| `v0.2.0` | `3` | Bots, extended integrations, and desktop workflows |
| `v0.3.0` | `0` | Origin-isolated web workspace and TV kiosk surfaces |
| `v0.4.0` | `3` | Computer use, voice, and extended automation crates |

Standalone tooling crates (`srx-xtask`, `srx-docgen`, `srx-track`, `srx-flow`, `srx-research`, `srx-dossier`, `srx-site`) remain separate from this `38 + 3 + 0 + 3 = 44` count.

## 6. Recommended Architect Drills

Challenge your threat model with these two interactive browser labs on `sharbh.dev`:

* **[Cedar Gatekeeper (`cedar`)](https://sharbh.dev/learn/play/cedar/):** Test precedence edge cases between `forbid`, `@advice`, and `permit`.
* **[Trishula Matrix (`lattice`)](https://sharbh.dev/learn/play/lattice/):** Verify hard-block combinations across `Autonomy`, `Sandbox`, and `Egress` axes.

Review product scope, economics, and licensing next in the [Product Manager Handbook](manager.md).
