---
name: triage
description: "Triage pending srx-track, plan/, and GitHub issues with an EGM swarm."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `--plan-only`, `--kind <kind>`, `--slug <slug>`, `--label <name>`, `--type <Bug|Feature>`).

1. Run `cargo xtask track pending` (passing any `--kind` or `--slug` filter).
2. Run `cargo xtask backlog list --status todo` and `cargo xtask flow issue fetch --json` (passing any `--label` or `--type` filter).
3. Group findings by crate owner, release milestone, and severity.
4. Run a parallel cold EGM triage swarm (zero prior reasoning shared):
   - `egm-zoom-out`: spot duplicates, overlapping issues, and anti-features to reject.
   - `egm-design`: check architecture fit, security rules, and release milestone alignment.
   - `egm-codebase-details`: check license impact, missing reproduction facts, and stale claims older than 4 hours.
   - `egm-synthesizer`: deduplicate findings and rank action priority.
   Deterministic `Bucket D` checks govern heuristic `Bucket N` output. Log `AirgapLocal` `AvailabilityHold` if offline.
5. Present a concise decision table with EGM notes and ask the user for approval before any write.
6. Stop before writes under `--plan-only`.
7. After explicit approval, apply updates:
   - `cargo xtask track approve|reject|defer <id> --note "<reason>"`
   - `cargo xtask flow issue claim <n>` or `cargo xtask flow issue comment <n> --body "<question>" --clarify`
8. Run `cargo xtask track check` and report counts of approved, rejected, deferred, clarified items, and EGM status.

<!-- srx:door:generated -->
