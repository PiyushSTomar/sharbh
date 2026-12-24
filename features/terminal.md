# Feature Spec: Terminal and Persistent Multiplexer

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owner:** `srx-pty`
* **ADRs:** [ADR-0005](../adr/0005-vt.md)
* **References:** [Feature Matrix](./matrix.md) | [RTK](../dossiers/rtk/README.md) | [Orca](../dossiers/orca/README.md) | [Canario](../dossiers/canario/README.md) | [Token Optimization](./tokens.md)

`srx-pty` provides persistent, low-RSS terminal sessions that survive daemon restarts and live upgrades.

---

## 1. Core Mechanisms

* **One shim per workspace group:** Run `srx-pty` outside `srxd`'s process group. Target `<15 MB` base RSS and `<50 ms` startup.
* **Daemon-restart reconnect:** Store a sealed OS-keyring reconnect secret separate from ephemeral client tokens. Reconnect through `SessionManifest` (`session_id`, `shim_pid`, `ctl_sock`, `vt_backend`, `last_seq_id`, `child_exit_status`).
* **Live shim binary upgrade:** Separate daemon reconnect from shim upgrade. Transfer PTY state with a `4 MiB` `prepareHandover` swap and `CMD_FENCED_WRITE`.
* **Skew policy:** Keep `N-1` `proto_minor` compatibility. Bump `proto_major` only with an explicit drain-or-restart prompt and no silent `N-2` fallback.
* **Swappable `VtBackend`:** Default to pure-Rust `alacritty_terminal 0.26.x`. Support optional feature-gated `libghostty-vt 1.0.2` behind the same trait (per [ADR-0005](../adr/0005-vt.md)).
* **Agent-aware escape sequences:** Parse `OSC 133` command boundaries, `OSC 7501` agent lifecycle states, and `OSC 7577` events natively.
* **Built-in output compaction:** Feed `OSC 133` blocks straight to Stage 2 of [tokens.md](./tokens.md) while raw bytes write to `CAS`.
* **Flood backpressure:** Enforce parse time slices and byte backpressure so runaway stdout never freezes the UI.
* **Composer-State Guard:** Hold automated PTY writes inside a queued pill while the user types (`1500 ms` quiescence) or views scrollback copy-mode.
* **Link safety and PiP crafts:** Show ASCII Punycode (`xn--`) link-safety hover cards with `Cmd+Shift+U` hints and `OSC 8` host-mismatch confirms. Support pop-out PiP panes (`srx pane float`), live `PackedViewportFrameV1` SHM hover previews, and bounded Kitty `t=d` / `OSC 1337` image peek.

---

## 2. Trade-offs and Mitigations

* **APFS socket link check:** Verify APFS `link()` behavior on Unix sockets before lockless `link -> probe -> rename` claim logic.
* **Optional Zig/C++ build weight:** Isolate `libghostty-vt` behind a non-default Cargo feature so standard builds stay pure Rust.
* **Same-UID hijack risk:** Require the OS-keyring-sealed daemon-to-shim secret on reconnect so rogue same-UID processes cannot attach.

---

## 3. Verification Targets

* Kill and restart `srxd` while interactive shells run; assert zero dropped bytes and exact `last_seq_id` resume.
* Replay 100 MB flood output and verify UI frame timing stays responsive under `ADEMark`.
* Render Cyrillic IDN homograph `OSC 8` links and confirm hover cards show `xn--` ASCII hosts and dwell confirmation on `sharbh://` links.
* Inject an automated doorbell during active human typing and confirm the message holds inside the queued pill.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`2601.11868`](https://arxiv.org/abs/2601.11868) | `baseline` | [terminal](../research/terminal.md) | Terminal-Bench anchors realistic interactive shell and PTY task harnesses. |
| [`2606.28480`](https://arxiv.org/abs/2606.28480) | `validate` | [terminal](../research/terminal.md) | `TUA-Bench` validates terminal state tracking and command-result parsing. |
| [`2412.06090v1`](https://arxiv.org/abs/2412.06090v1) | `threat` | [terminal](../research/terminal.md) | Terminal prompt-injection risks ground strict `OSC` and `CSI` sanitization. |
| [`W1709547319`](https://openalex.org/W1709547319) | `adopt` | [terminal](../research/terminal.md) | Mosh motivates resilient state-synchronized reconnects across mobile links. |
| [`10.1145/3371111`](https://doi.org/10.1145/3371111) | `adopt` | [terminal](../research/terminal.md) | Smoosh documents POSIX shell expansion divergences across implementations. |
| [`2611.29546v1`](https://arxiv.org/abs/2611.29546v1) | `threat` | [terminal](../research/terminal.md) | ParseGap drives direct `execve` dispatch instead of double-parsed shell strings. |
| [`2612.00693v1`](https://arxiv.org/abs/2612.00693v1) | `counterpoint` | [terminal](../research/terminal.md) | Leaderboard audit requires paired model-and-harness runs inside `srx-oracle` evaluations. |
| [`2612.04874v1`](https://arxiv.org/abs/2612.04874v1) | `threat` | [terminal](../research/terminal.md) | Terminal reward-hacking findings reinforce blind holdout verifiers outside agent PTY visibility. |
