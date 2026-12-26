# Canonical Agent Instructions (`.agents/`)

This directory holds the single source of truth for all Sharbh agent rules, command doors, skills, and hook configs.

Do not edit generated files under `AGENTS.md`, `.claude/`, `.gemini/`, `.opencode/`, `.cursor/`, or `.codex/` by hand.

## Canonical Sources

| Path | Role |
| :--- | :--- |
| [rules/sharbh.md](./rules/sharbh.md) | Canonical workspace rules, license allowlist, ASD-STE100 standard, and Git workflow. |
| [doors/](./doors/) | Canonical front-door command templates (see summary below). |
| [skills/](./skills/) | Hand-authored skills (`worktree-commit/`, `research/`, `design-refresh/`) and generated door skills. |
| [hooks.yaml](./hooks.yaml) | Canonical Antigravity `PreToolUse` hook config (best-effort UX hygiene). |

All front-doors invoke parallel cold EGM Goldfish subagents (`egm-*`, compiled by `egm-synthesizer`) with zero prior reasoning shared. Deterministic `Bucket D` checks govern heuristic `Bucket N` findings (max disposition `Hold`). Offline `AirgapLocal` runs log `AvailabilityHold` explicitly.

## Front-Door Command Summary

<!-- srx:sync:start:agent_doors_summary -->
`12` front-door command templates (`.agents/doors/*.md`):

| Door | Description |
| :--- | :--- |
| `/brainstorm` | Run read-only interactive ideation to align scope before planning or drafting. |
| `/fix` | Run read-only intake, PR review, or Red-First fixes on GitHub issues. |
| `/hyperplan` | Run read-only two-stage swarm research and blind cold-context planning. |
| `/land` | Verify, run a cold EGM pre-land audit, commit with DCO, land, and clean up a worktree. |
| `/map` | Build a read-only codebase and dependency map without creating AGENTS.md files. |
| `/promote` | Run a cold EGM wave audit and promote a verified Refinery wave to origin/main. |
| `/report` | Draft, audit via cold EGM, redact, and file a bug report or feature request. |
| `/review` | Run a read-only cold EGM Goldfish swarm review against Sharbh invariants. |
| `/scout` | Discover ADEs, drill into workflows, and audit dossiers with cold EGM. |
| `/ship` | Pick a backlog feature, run two-wave EGM review and tests, and release. |
| `/start` | Start a dedicated Sharbh worktree or fork branch with a cold EGM kickoff check. |
| `/triage` | Triage pending srx-track, plan/, and GitHub issues with an EGM swarm. |
<!-- srx:sync:end:agent_doors_summary -->

## Projected Runtime Files

Run `cargo xtask flow agents render` (alias: `cargo xtask flow doors render`) to project changes across all Core 6 runtimes:

* **Rules:** `AGENTS.md`, `GEMINI.md`, `.claude/rules/sharbh.md`, `.cursor/rules/sharbh.mdc`.
* **Skills:** `.claude/skills/<skill>/SKILL.md` (mirrored from hand-authored `.agents/skills/`).
* **Doors:** `.agents/skills/<door>/SKILL.md`, `.agents/skills/<door>/agents/openai.yaml`, `.claude/commands/<door>.md`, `.gemini/commands/<door>.toml`, `.opencode/commands/<door>.md`, `.cursor/commands/<door>.md`.
* **Hooks:** `.claude/settings.json`, `.gemini/settings.json`, `.codex/hooks.json`, `.cursor/hooks.json`.

## Verification

Run `cargo xtask flow agents check` to verify zero drift, zero orphans, size caps, and ASD-STE100 rules.
Both `.githooks/pre-commit` and `.github/workflows/docs.yml` run this check automatically.
