# P-09: Structured Multi-Agent Orchestration and Cold-Context Review

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** SQLite Task DAG, single-active-lease, CoW worktrees, zero shared mutable boards, contract-pinned dispatch, bounded cold review, and five breakers.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Orchestration Feature Spec](../features/orchestration.md) | [Workflows Brief](../design/workflows.md)

---

## 1. Normative Rule

Parallel coding agents run only against explicit, hash-pinned dependency graphs inside isolated worktrees with single-writer task ownership. Agents never communicate through mutable shared boards and never self-certify their own output at merge boundaries.

* **Sub-clause `P-09a` (Structured concurrency):** Persist tasks, leases, mailboxes, and decision gates in a durable Task DAG. Enforce single-active-lease ownership (`UNIQUE WHERE released_at IS NULL`), transactional idempotency keys, dynamic port leases, and copy-on-write worktrees. Ban global mutable shared agent memory; exchange only immutable, typed envelopes.
* **Contract-pinned autonomous fan-out:** Autonomous waves (`SupervisedWave`, `DarkFactory`) dispatch only against committed, hash-pinned tasks carrying explicit `DiffScopeCeiling` bounds. Planning modes stay proposal-only and cannot self-approve scope expansion.
* **Sub-clause `P-09b` (Bounded cold-context review):** Run fresh-context reviewers (zero builder conversation history) at trust and merge boundaries (`Refinery`, security, spec reviews). Pass shared read-only content-addressed diff digests to keep fan-out and token spend bounded.
* **Circuit-breaker throttle:** Enforce five persistent append-only circuit breakers (`AttemptCap`, `TaskUsdCap`, `CampaignUsdCap`, `SystemicFaultStreak`, `RollingCleanRate`). Scale parallelism strictly inside verified clean-pass health.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-kernel`, `srx-store`, `srx-vcs`, `srx-agent`, `srx-index`, and `srxd`.
* **Core tables:** `orchestration_runs`, `dag_nodes`, `task_leases` (`nesting_depth <= 4`), `run_mailbox`, `decision_gates`, `worktree_ports`, and `refinery_queue` in `srx-kernel.db`; `breaker_events` in `srx-audit.db`.
* **Default breaker thresholds:** `AttemptCap = 3`, `TaskUsdCap = $5`, `CampaignUsdCap = $50`, `SystemicFaultStreak = 3` (excluding HTTP `429`/`529`), `RollingCleanRate < 0.65` over `N = 20`.
* **Normative anchors:** [specs/kernel.md](../specs/kernel.md), [features/orchestration.md](../features/orchestration.md), [features/plan.md](../features/plan.md), and `FF-033`/`FF-128`/`FF-135`/`FF-136`.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| Single-active lease and idempotency invariants | Live | `crates/srx-kernel/tests/kernel.rs` (`K-INV-01`) |
| Append-only `breaker_events` triggers | Live | `crates/srx-store/tests/store.rs` (`DEF-002` closed) |
| CoW worktree isolation and port leases | Live | `crates/srx-vcs/` tests (`FF-003`, `FF-015`) |
| `Refinery` merge queue + `SCIP` conflict checks | Live | `crates/srx-vcs/tests/vcs.rs` and `crates/srx-index/tests/index.rs` (`scip_edges`) |
| `FF-135` `/work`/`/loop` guards and `FF-136` `--council` firewall | Live | `crates/srx-agent/tests/agent.rs` and `crates/srx-kernel/tests/kernel.rs` |
| Opt-in `srx-kernel` OR swarm scheduler and interactive `PLAN_LIST`/`PLAN_MUTATE` Roadmap CRUD | Live | `crates/srx-kernel/tests/kernel.rs`, `crates/srx-relay/tests/relay.rs`, and `crates/srx-ui/tests/ui.rs` |

## 4. Refused Anti-Patterns

* Global mutable shared agent boards causing race conditions, stale reads, and `409` retry loops ([features/wishlist.md](../features/wishlist.md) Section 5).
* Unstructured multi-agent group-chat theater burning tokens while burying real diffs.
* Fixed localhost port collisions (`EADDRINUSE`) or symlink escapes across concurrent worktrees.
* Unbounded recursive subagent spawning without `nesting_depth` or spend-cap enforcement.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Upfront contract authoring (`plan/` tasks and `DiffScopeCeiling`) slows trivial one-line edits. Wave-boundary `Refinery` queuing can trigger rebases when parallel tasks touch shared interfaces.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-09` sits in Rank 3. Against `P-06` (restraint), mechanized `Refinery` gates and `RollingCleanRate` breakers govern wave velocity automatically. Against `P-10` (tokens), cold-context review is mandatory only at merge/trust boundaries and shares read-only CAS digests to preserve prefix caching.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-09` |
| :--- | :--- | :--- | :--- |
| [`2612.25996v1`](https://arxiv.org/abs/2612.25996v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | SE 3.0 backs specification-driven, structured task decomposition for coding agents. |
| [`2611.35056v1`](https://arxiv.org/abs/2611.35056v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | Capturing design intent before code supports hash-pinned contracts before fan-out. |
| [`2611.19140v1`](https://arxiv.org/abs/2611.19140v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | Structured coordination mitigates Brooks-law scaling failures in multi-agent systems. |
| [`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | `WorkflowArena` grounds executable DAG workflow orchestration over free-form chat. |
| [`2308.00352v7`](https://arxiv.org/abs/2308.00352v7) | ICLR 2024 | [orchestration](../research/orchestration.md) | `MetaGPT` shows typed role interfaces reduce cascading errors in multi-agent runs. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657v3) | arXiv 2025 | [orchestration](../research/orchestration.md) | Multi-agent LLM systems fail frequently from coordination drift, ambiguous handoffs, and weak verification; Sharbh enforces typed `srx-proto` envelopes, single-active leases, and `Refinery` deterministic gates. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [specs/kernel.md](../specs/kernel.md) · [features/orchestration.md](../features/orchestration.md) · [design/workflows.md](../design/workflows.md) · [features/plan.md](../features/plan.md)
