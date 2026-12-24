# Feature Spec: Sensible Defaults

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srxd`, `srx`, `srx-ui`, `srx-tui`, `srx-sandbox`, `srx-agent`, `srx-collab`, `srx-kit`
* **ADRs:** [ADR Index](../adr/README.md)
* **References:** [Core Principles](../principles/README.md) | [P-14 Ergonomics](../principles/ergonomics.md) | [P-02 Confinement](../principles/confinement.md) | [Feature Matrix](./matrix.md) | [Surfaces](./surfaces.md) | [Security](./security.md) | [Editor](./editor.md) | [Tokens](./tokens.md) | [Orchestration](./orchestration.md) | [Frontier](./frontier.md) | [Workspace Rules](../AGENTS.md)

Sharbh follows the principle of sensible defaults. Users launch safely and fast with zero config files. Power users override only specific deltas.

---

## 1. Zero-Config Startup and Precedence Flow

```mermaid
flowchart TD
    Launch["Launch srx or srx-ui (Zero Config)"] --> Detect["Auto-Detect Repo, Git Hash, OS Sandbox, Display/SSH, Env"]
    Detect --> Start["Start srxd (under 50 MB) + srx-pty (under 15 MB), 8 Workers Lazy"]
    Start --> Merge["Resolve Precedence: CLI, Trusted .srx/, User, Built-In Defaults"]
    Merge --> Guard["Fail-Closed Gate: Repo Config Cannot Weaken Sandbox, Egress, or URLs"]
```

---

## 2. Canonical Built-In Sensible Defaults

| Subsystem | Built-In Default | Why It Wins | Explicit Override |
| :--- | :--- | :--- | :--- |
| **Autonomy × Sandbox × Egress** | `Pair/XP` × `Tier 2` (Landlock/seccomp or Seatbelt) × `Airgap-Local` (pinned proxy if key set) | Safe out of the box; rejects `Full Access` without read-only prompt spam. | `Shift+Tab` cycle or `Cedar` policy |
| **Surface auto-select** | `srx-ui` on desktop; `srx-tui` over SSH or headless; `srx-ui --kiosk-tv` / `srx-kit::tv` on TVs | Zero display crashes over SSH; fast `<30 MB` TUI fallback. | `--tui`, `--ui`, `--web`, `--kiosk-tv` |
| **Editor keys and layout** | Standard CUA keys plus morphing 3-pane layout; Vim and Helix one toggle away | Zero barrier on first launch; fast modal switch with `SPC` leader HUD. | `.srx/config.toml` or palette |
| **Token budget and context** | `<1k` minimal prompt, `50–100` `SKILL.md` stubs, Stage 1–6 lossless `CAS` ON | Cuts `19.5K–120K+` hello tax from turn one with `read_cas_span` recovery. | `tokens.mode = minimal|full` |
| **Auth and model routing** | OS-keyring vault, `sticky-cache` pin, local engine auto-detect, Lead-Worker ON | Zero plaintext keys on disk; keeps KV-cache hits and survives HTTP `429`. | `srx auth login` or user config |
| **VCS and checkpoints** | Auto-detect repo hash (`SHA-1` for new repos), CoW worktrees, shadow `ghost_commit` ON | Protects main history; detects Git 3.0 `SHA-256` automatically. | `srx init --sha256`, `vcs.cow` |
| **Workers and resource caps** | All 8 workers lazy (`0 MB` idle); `compute.routes.* = local`; LRU LSP (`400 MB–2 GB`); VAD `<15 MB` | Keeps 16 GB laptops fast with zero Docker, K8s, or auto-cloud bills. | `srx compute`, user config |
| **Collaboration and blobs** | Local Git refs (`refs/sharbh/*`), `loro` CRDT, LAN `iroh` P2P, `BEP 27` `private=1` ON | Zero SaaS accounts needed; blocks public DHT metadata leaks. | `srx collab relay`, `--public` |
| **Verification and breakers** | Tier 0 (`<200 ms`: `cargo check`, `ast-grep-core`, `srx-lint`) ON; 5 SQLite breakers armed | Catches syntax, AST, and STE-100 errors before loops burn tokens. | `.srx/policy.cedar`, `--tier` |
| **Iconography and a11y** | `Lucide` (`ISC`), monochrome mark, `AccessKit` `10–15 Hz`, auto `--ascii-icons` on dumb `TERM` | Clear across high-DPI, SSH, monochrome, and screen readers; never color-only. | `--ascii-icons`, `NO_COLOR`, `UserGlobal` theme |
| **Adaptive fidelity (`[surface]`)** | `profile = "auto"`, `backdrop_mode = "auto"`, uncapped VRR pacing, `INV-SURF-02` repo lockdown | Scales from `F0` SSH to `> 120 Hz` desktop while failing closed under pressure. | `--fidelity-profile`, `--backdrop-mode`, Morph Slider |

---

## 3. Five Non-Negotiable Rules for Defaults

1. **Zero-config first run:** `srx` and `srx-ui` launch cleanly with zero `.srx/` files, zero Docker, and zero cloud accounts.
2. **Progressive disclosure:** Show core controls by default. Reveal advanced DAGs, `Cedar` editors, `WASI 0.3` plugins, and `srx-cluster` on demand.
3. **Fail-closed precedence:** Project `.srx/config.toml` may tighten limits. It never styles ADE chrome, relaxes `reduced_motion`, enables `nerd-font`, weakens sandboxes, widens egress, injects URLs, or disables breakers.
4. **Inspectable provenance:** `srx config show --defaults` prints each resolved value with its source (`default`, `user`, `project`, `cli`). `srx doctor` flags unsafe drift.
5. **Standard environment respect:** Honor `NO_COLOR`, `EDITOR`, `VISUAL`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `SSH_CONNECTION`, and OS theme or reduced-motion flags automatically.

---

## 4. Verification Targets

* Launch `srx` and `srx-ui` inside an empty `HOME` directory and verify zero errors with zero config files.
* Supply a repository `.srx/config.toml` that sets `Tier 3` or custom LLM URLs and verify fail-closed rejection.
* Run `srx config show --defaults` and confirm every key reports its exact source layer.
* Run `srx` with `NO_COLOR=1` and `TERM=dumb` and confirm automatic ASCII icon fallback.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar deny-wins defaults prevent repository configs from relaxing security rules. |
| [`2512.01295`](https://arxiv.org/abs/2512.01295) | `adopt` | [security](../research/security.md) | Systems security foundations place zero-config trust walls around tool execution. |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | `threat` | [decoding](../research/decoding.md) | Grammar-constrained jailbreaks keep policy checks active after token decoding. |
