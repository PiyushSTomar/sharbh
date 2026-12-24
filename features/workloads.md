# Feature Spec: De-Facto ADE Host for Complex Software Factories

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srxd`, `srx-vcs`, `srx-sandbox`, `srx-oracle`, `srx-index`, `srx-llm`, `srx-cluster`
* **ADRs:** [ADR Index](../adr/README.md)
* **References:** [Feature Matrix](./matrix.md) | [Orchestration](./orchestration.md) | [Security](./security.md) | [Tokens](./tokens.md) | [Auth](./auth.md) | [Surfaces](./surfaces.md)

Sharbh serves as the de-facto ADE host for complex, multi-agent software factories.

> **Clean-Room Boundary:** Sharbh runs user-owned workspaces inside isolated sandboxes. Sharbh copies zero source code, prompts, templates, or schemas from unlicensed repositories into its `Apache-2.0` Rust core.

---

## 1. Factory Hosting Architecture

```mermaid
flowchart TD
    UI["All 6 Surfaces (CLI, GUI, Web, Mobile, Tablet, TV)"] --> Kernel["srxd (Task DAG, 5 Breakers, HolisticCheckpoint)"]
    Kernel --> Gate["AgentPolicyGate (Cedar + Z3 + Deny-Wins OPA)"]
    Gate --> Tri["Long-Horizon Polyglot Factory (1.17M LOC Python, 13 DBs, 10-14 h Runs)"]
    Gate --> Myc["High-Assurance Security Pipeline (Security Pipelines, Evidence Custody)"]
    Gate --> Yan["Multi-Submodule Service Hub (11 Submodules, ERP Hot-Path Stack)"]
    Kernel --> Llm["srx-llm (6-Stage Tokens + sticky-cache Auth)"]
    Kernel --> Idx["srx-index (LRU LSPs + FTS5 + SCIP)"]
    Kernel --> Oracle["srx-oracle (Separate-NS Holdouts)"]
    Kernel --> Burst["Lazy srx-cluster (Optional K8s Burst)"]
```

---

## 2. Target Workload Requirements

| Workload Class | Observed Scale Challenge | Sharbh Native Host Capability |
| :--- | :--- | :--- |
| **Long-horizon polyglot** | `1.17M LOC` Python `>=3.15`, 13 submodule DBs, 533-module cycles, `10–14 h` / `~$125` runs, 286 unverified scenarios. | Resumable `srx-pty`, `HolisticCheckpoint`, 6-stage compaction, `sticky-cache` rotation, `srx-oracle` barriers, 5 breakers, dual-arch `srx compute` (`@arm + @amd`), and optional `srx-cluster` burst. |
| **High-assurance security** | Security and evidence pipelines, `Bucket D` / `Bucket N`, `TrustRank × ActionRisk`, `O_NOFOLLOW` custody. | `Tier 1`/`Tier 2` Landlock, seccomp, Seatbelt, or microVM confinement, `Cedar` + Z3 checks, hash-chained `srx-audit.db`, and cold EGM review. |
| **Multi-submodule service** | 11 submodules, Odoo/ERP hot-path isolation, single-lease claiming, multi-stage `PIPELINE_STAGE`. | CoW submodule worktrees (`clonefile`/`FICLONE`), LRU `LSP` eviction (`400 MB–2 GB` cap), supervised cgroup v2 / kqueue service trees, and single-active SQLite leases. |

---

## 3. Operational Guarantees

* **Zero orphan service trees:** Supervise Python, DB, ERP, and test subprocesses inside Linux cgroup v2 or macOS `kqueue` (and Windows job objects). Reap every child cleanly on cancel or crash.
* **Bounded daemon memory:** Keep `srxd` under `50 MB` idle RSS while hosting million-line polyglot workspaces. Evict idle `LSP` servers automatically under pressure.
* **Cost and rate-limit resilience:** Pair Stage 1–6 token savings with `sticky-cache` rotation and 5 SQLite breakers. This protects `10–14 h` runs from HTTP `429` storms and runaway bills.
* **Zero host secret exposure:** Run hosted factories through the host credential-injecting reverse proxy (with opt-in local-CA mode). Pass zero long-lived API keys into child environments.
* **Native dual-arch remote compute:** Offload heavy polyglot builds and evals with `srx compute`. Use `@arm` and `@amd` SSH or TTL-capped cloud pools without emulation.
* **Multi-surface supervision:** Watch factory DAGs, inspect oracle verdicts, and approve `Cedar` gates. Use CLI, GUI (macOS, Windows, Linux), Web, Mobile, Tablet, or TV.

---

## 4. Verification Targets

* Cancel a simulated multi-DB factory tree and assert zero orphan child processes remain.
* Host a `1M+ LOC` synthetic workspace and confirm `srxd` stays under `50 MB` idle RSS.
* Verify zero host bearer keys appear inside hosted workspace `/proc/<pid>/environ`, logs, or SQLite files.
* Restart `srxd` mid-run and verify tripped SQLite breakers and `SessionManifest` PTY streams resume intact.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker microVMs isolate multi-service factory workloads safely. |
| [`RFC 9000`](https://www.rfc-editor.org/rfc/rfc9000) | `adopt` | [transport](../research/transport.md) | QUIC carries multiplexed control and log streams across hosted workspaces. |
| [`2309.16395v1`](https://arxiv.org/abs/2309.16395v1) | `counterpoint` | [transport](../research/transport.md) | High-rate QUIC variance motivates TCP/TLS relay fallback and buffer metrics. |
| [`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) | `validate` | [orchestration](../research/orchestration.md) | `WorkflowArena` validates executable orchestration under multi-step loads. |
