# Feature Spec: Orchestration and Task DAG

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srxd` (`srx-kernel`), `srx-agent`, `srx-ui`
* **ADRs:** [ADR-0006](../adr/0006-transport.md), [ADR-0007](../adr/0007-sandbox.md)
* **References:** [Feature Matrix](./matrix.md) | [OmO](../dossiers/omo/README.md) | [Orca](../dossiers/orca/README.md)

`srx-kernel` turns single prompts and multi-agent plans into durable, lease-fenced Task DAGs inside SQLite WAL.

---

## 1. Execution Flow

```mermaid
flowchart TD
    Goal["User Prompt or Spec (Manual / Pair / Wave / Dark Factory)"] --> Plan["Task DAG IR in srx-kernel.db"]
    Plan --> Lease["Resource Lease Broker + Single-Active Lease Claim"]
    Lease --> Workers["Parallel Disposable Workers (CoW Worktrees)"]
    Workers --> Sidecar["Read-Only Advisory Sidecar (TrustRank Guard)"]
    Workers --> Egm["Cold-Context EGM Review (Fresh Reviewers)"]
    Workers --> Break["5 SQLite Circuit Breakers in srx-audit.db"]
    Sidecar --> Workers
    Egm --> Gate["srx-oracle Holdout Barrier + Refinery"]
    Break -->|"Tripped"| Halt["Fail-Closed Stop + User Alert"]
```

---

## 2. Core Mechanisms

* **Single-active-lease claiming:** Store leases inside `srx-kernel.db` with `UNIQUE WHERE released_ns IS NULL` so two workers never execute one task concurrently.
* **Unified ORCA-core model (`v0.1.0`):** Map `Run` to `orchestration_runs`, `Task` to `dag_nodes`, `Dispatch` to `task_leases` (`parent_dispatch_id`, `nesting_depth <= 4`), FIFO `run_mailbox`, and atomic `decision_gates` (`first-wins`). Split `Settled` (`NodeState`) from `WorkerLifecycle`. Add `local_automations` capped by budget and `AutonomyMode`. Self-hosted `srx-bots` (webhooks, `SOUL.md`/`MEMORY.md` trust ranks, Slack/Linear/GitHub bridges) arrives in `v0.2.0`.
* **Parallel fan-out (`ultrawork` / `mass ulw` equivalent):** Expand complex specs into dependency DAGs across isolated CoW worktrees with zero `SUL-1.0` code copied from `OmO`.
* **Live DAG view (`Herdr`-style):** Stream `OSC 7501` and `AdeSpanEvent` updates into both GPU and TUI DAG panes.
* **Cold-context EGM review and `/hyperplan`:** Default `/hyperplan` to two stages (Stage 1 parallel scouts and Stage 2 blind cold audit, `B2`). Gate the bounded two-round `--council` Debate-to-Artifact Firewall behind opt-in `v0.2.0` benchmarks (`FF-133`, `FF-136`).
* **Five-command lifecycle and `6+2` functional roles:** Ship read-only `/brainstorm`, `/hyperplan`, and `/map` doors in `v0.0.1` (`FF-132`), `PlanProposalBatch` (`0x0133`) and `6+2` functional roles (`Observer` and `Council` off by default, `0` `Zone 0` tokens) in `v0.1.0` (`FF-133`, `FF-134`), and multi-task `/work` plus unified `/loop` (`FF-023` merge) in `v0.2.0` (`FF-135`, `FF-136`). See [design/swarm.md](../design/swarm.md).
* **Read-only advisory sidecar:** Run a zero-write watcher inspired by `Kibitzer` that queries `srx-index`, `srx-audit.db`, and `.srx/taste.md` under `TrustRank` non-amplification.
* **Host-wide Resource Lease Broker:** Track CPU RSS, GPU VRAM, codec slots, and priority (`Interactive > Foreground > Batch`). Age queued `Batch` requests to stop starvation and attach TTLs to parent-donated slots.
* **Five persistent SQLite circuit breakers:** Record spend, retry loops, clean-pass rates, wall time, and crash counts in append-only `srx-audit.db`. Quarantine any worker after 5 crashes in 60 s.

---

## 3. Trade-offs and Mitigations

* **Same-UID worker impersonation:** Split sockets into `client`, `worker`, and `admin`. Deliver capability tokens via inherited `socketpair` FDs only, never on disk.
* **Overnight token burn:** Enforce per-DAG spend caps in `srx-audit.db` before any new dispatch lease activates.
* **Sidecar privilege creep:** Deny all write and network capabilities to the advisory sidecar so recalled memories never escalate permissions.

---

## 4. Verification Targets

* Run `turmoil` fault-injection tests to confirm single-active-lease invariants under crashes and reconnect storms.
* Confirm tripped circuit breakers remain open across daemon restarts.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`2308.00352v7`](https://arxiv.org/abs/2308.00352v7) | `baseline` | [orchestration](../research/orchestration.md) | MetaGPT defines SOP-guided multi-agent orchestration baselines. |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657v3) | `threat` | [orchestration](../research/orchestration.md) | Multi-agent failure taxonomy motivates single-active-lease DAGs and circuit breakers. |
| [`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) | `validate` | [orchestration](../research/orchestration.md) | `WorkflowArena` validates executable checks across coordinated task graphs. |
| [`2611.19140v1`](https://arxiv.org/abs/2611.19140v1) | `validate` | [orchestration](../research/orchestration.md) | Coordination-overhead analysis bounds parallel worker fan-out inside swarms. |
| [`10.18653/v1/2024.acl-long.810`](https://doi.org/10.18653/v1/2024.acl-long.810) | `baseline` | [orchestration](../research/orchestration.md) | ChatDev serves as a phased multi-agent baseline replaced by deterministic DAG leases. |
