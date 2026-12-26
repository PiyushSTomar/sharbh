# Sharbh Product Manager Handbook

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

---

## 1. Product Posture and Differentiation

Sharbh ships one local-first, memory-safe Rust `ADE` instead of wrapping Electron or proprietary cloud agents. The clean-room strategy analyzes hundreds of developer tools across four strict verdict tiers:

* **`Supersede`:** Build native pure-Rust replacements where latency, idle memory, or security isolate Sharbh from rivals.
* **`Foundation`:** Reuse permissive open-source crates and open protocols (`MCP`, `ACP`, `LSP`, `DAP`, `SCIP`, `OTLP`, `SARIF`, `WASI`).
* **`Interop`:** Connect cleanly to external ecosystems users already operate without making them mandatory runtime dependencies.
* **`Disqualified`:** Exclude incompatible licenses and compromised tools while learning from public observable workflows.

This strategy keeps core code under `Apache-2.0` with zero copyleft or source-available contamination.

## 2. Target Resource and Prompt Economics

Every architectural trade-off targets measurable developer headroom and predictable inference cost:

| Metric | Sharbh Target | Baseline Comparison | User Impact |
| :--- | :---: | :---: | :--- |
| `PTY` Idle RSS | `11 MB` | `420+ MB` Electron ADE | Leaves RAM free for compilers and local models |
| `srxd` Daemon RSS | `38 MB` | Multi-process JS stacks | Fast cold start and low battery drain |
| Base Prompt Size | `842 tok` | `24,800 tok` raw context | Lower token spend and faster TTFT |
| Static Sites JS/WASM | `0 B` | Heavy SPA bundles | Instant load and strict `script-src 'none'` security |

> [!IMPORTANT]
> Before a signed release manifest activates `/downloads/`, all runtime figures carry clear pre-GA target budget badges.

## 3. Cross-ADE Matrix and Research Backing

Use [features/matrix.md](../features/matrix.md) to compare Sharbh capabilities, token-saving strategies, and auth-rotation policies side by side against tracked rivals.

For customer questions about architectural evidence, point directly to the verified academic paper catalog and domain briefs under `research/`. Every paper record tracks metadata integrity and BibTeX output automatically through `srx-research`.

## 4. Phased Release Roadmap

Track delivery milestones in [design/roadmap.md](../design/roadmap.md) across the `38 + 3 + 0 + 3 = 44` runtime crate schedule:

| Milestone | Scope | Customer Outcome |
| :--- | :--- | :--- |
| `v0.1.0` | `38` runtime crates | Self-hosted CLI, TUI, Desktop UI, IDE, sandbox, index, and verification wedge |
| `v0.2.0` | `3` runtime crates | Extended desktop integrations, bots, and rich graph views |
| `v0.3.0` | `0` runtime crates | Origin-isolated `app.sharbh.dev` live browser workspace and TV kiosk surfaces |
| `v0.4.0` | `3` runtime crates | Computer use, voice accessibility, and advanced automation |

Static documentation surfaces update automatically from repository truth on every merge to `main`. Signed release installers activate on `/downloads/` only after release manifests pass `SSHSIG` verification.

## 5. License Allowlist and IP Boundaries

Verify every roadmap dependency against the clean-room policy in [AGENTS.md](../AGENTS.md):

* **Allowed core license:** `Apache-2.0` for all first-party Sharbh code.
* **Allowed Cargo licenses:** `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, and `Apache-2.0 WITH LLVM-exception`.
* **Excluded licenses:** Proprietary, copyleft (`GPL`, `AGPL`, `LGPL`, `MPL`, `EPL`), `BSD-4-Clause`, and source-available terms.
* **Writing standard IP boundary:** Never commit copyrighted ASD-STE100 dictionary files or verbatim specification text.

## 6. Recommended Product Drills

Explore these two interactive browser labs on `sharbh.dev`:

* **[Token Golf (`tokens`)](https://sharbh.dev/learn/play/tokens/):** Watch how each compression stage reduces cost and time-to-first-token.
* **[Trishula Matrix (`lattice`)](https://sharbh.dev/learn/play/lattice/):** Balance user autonomy against enterprise containment posture.

For onboarding new team members, share the [Intern Handbook](intern.md) first.
