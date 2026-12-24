# P-07: Microkernel Minimality and Lease-Bounded Resources

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** Minimal resident kernel, crash-surviving OS peers, lazy zero-idle workers, `ResourceLeaseBroker`, and perceptual latency gates.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Master Architecture](../design/architecture.md) | [Kernel Spec](../specs/kernel.md)

---

## 1. Normative Rule

The always-resident control plane stays minimal and never embeds heavy compilers, browsers, model weights, or cluster SDKs. Every expensive capability runs on demand inside a lease-bound, disposable worker process that releases all RAM and VRAM when work stops.

* **Resident microkernel discipline:** Keep the resident daemon small, fast to start, and free of LLM, GUI, K8s, and OpenSSL dependency trees.
* **Crash-surviving OS peers:** Isolate persistent terminal multiplexers outside the daemon process group so live shells survive daemon crashes and upgrades with bounded metadata handover.
* **Host-wide resource leasing:** Track CPU RSS, GPU VRAM or unified memory, hardware codec slots, and priority (`Interactive > Foreground > Batch`) through one broker. Hook OS memory pressure signals, age queued batch work to prevent starvation, issue soft unload notices before force-kill, and reclaim idle workers automatically.
* **Perceptual latency budgets:** Keep interactive scrolling, typing echo, and quick-open below human perceptual thresholds, with zero dormant redraws when idle.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srxd`, `srx-kernel`, `srx-pty`, `srx-pty-sys`, `srx-tui`, `srx-relay`, `srx-editor`, `srx-kit`, `srx-ui`, and `srx-drive`.
* **Exit budgets (16 GB host targets):** `srxd` under `50 MB` idle RSS (`< 150 ms` start), `srx-pty` under `15 MB` base (`< 50 ms` start), `srx-tui` under `30 MB`, `srx-ui` `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS` at `1440p`), and lazy workers at `0 MB` idle ([design/sharbh.md](../design/sharbh.md)).
* **Latency gates (`FF-067`):** Scroll under `8 ms`, `50k`-line type/echo under `16 ms`, `100k`-file quick-open under `150 ms`, and `0` uninvolved pane redraws.
* **Current bindings:** `ropey` text buffer ([ADR-0004](../adr/0004-buffer.md)) and `alacritty_terminal` VT parser behind `VtBackend` ([ADR-0005](../adr/0005-vt.md)); zero Electron, Chromium, Bun, or Python runtimes.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| `K-INV-15` lean dependency wall | Live | `cargo tree` checks in `.github/workflows/ci.yml` |
| `srx-pty` handover and `FlowControl` tests | Live | `crates/srx-pty/` and `crates/srx-pty-sys/` unit tests |
| `srx-kernel` `ResourceLeaseBroker` tests | Live | `crates/srx-kernel/tests/kernel.rs` |
| Headless morph stability, `VER-SURF-01/02/03/04/08/09/16/26/50`, and bench harness | Live | `crates/srx-drive/tests/drive.rs` and `srx-drive bench` in `ci.yml` |
| Desktop `W1`–`W4` RSS, leak-slope, hardware-tier, and `120 Hz` gates | Live | `crates/srx-drive/tests/def_005.rs` and `srx-drive def005 --json` in `ci.yml` (`DEF-005` closed) |
| `v1.0.0` multi-surface soak and RSS leak-slope harness | Live | `cargo xtask bench soak`, `.github/workflows/soak.yml`, `crates/srxd/tests/soak.rs`, and `crates/srx-collab/tests/soak.rs` |

## 4. Refused Anti-Patterns

* Electron, Node.js, or Bun core runtimes with `234–2,397 MiB` idle RAM ([design/architecture.md](../design/architecture.md)).
* Embedding `mistral.rs`, `wasmtime`, `kube-rs`, `libwebkit*`, or `duckdb` inside `srxd`.
* `Vec<String>` line buffers with `20 MB` cutoffs or game-rate TUI redraw loops draining laptop batteries.
* Terminating live shell sessions on daemon restart or upgrade.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Process isolation adds IPC serialization, `SCM_RIGHTS` shared-memory setup, and cold-wake latency when evicted workers restart.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-07` sits in Rank 3. Rank 1 security (`P-01`–`P-03`) and Rank 2 verdict integrity (`P-04`–`P-06`) outrank minimality, while `P-04` heavy verification *scheduling* and `P-13` model residency obey `ResourceLeaseBroker` limits.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-07` |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | SOSP 1995 | [orchestration](../research/orchestration.md) | Liedtke microkernel construction defines minimality: keep only irreducible primitives in the kernel. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | AFIPS 1968 | [editor](../research/editor.md) | Miller grounds perceptual response-time limits for interactive typing and feedback loops. |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | SPE 1995 | [editor](../research/editor.md) | Ropes replace flat string arrays to scale large-file edits with bounded latency. |
| [`10.1145/3359061.3361085`](https://doi.org/10.1145/3359061.3361085) | SPLASH 2019 | [editor](../research/editor.md) | Incremental GLR parsing keeps syntax updates fast inside the edit loop. |
| [`W1709547319`](https://openalex.org/W1709547319) | USENIX ATC 2012 | [terminal](../research/terminal.md) | `Mosh` proves state-synchronized, reconnectable terminal UX under intermittent links. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`10.1145/168619.168629`](https://doi.org/10.1145/168619.168629) | SOSP 1993 | [orchestration](../research/orchestration.md) | Chen and Bershad show microkernel IPC and cache misses degrade throughput vs monoliths; Sharbh uses sealed `SCM_RIGHTS` shared-memory rings above `64 KiB` and direct `PROT_READ` viewport frames to bypass copy overhead. |
| [`2612.18011v1`](https://arxiv.org/abs/2612.18011v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | Multi-process crash points multiply inconsistency risks; Sharbh persists `SessionManifest` rows and uses HMAC-authenticated reconnects. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [design/architecture.md](../design/architecture.md) · [adr/0004-buffer.md](../adr/0004-buffer.md) · [adr/0005-vt.md](../adr/0005-vt.md) · [specs/pty.md](../specs/pty.md)
