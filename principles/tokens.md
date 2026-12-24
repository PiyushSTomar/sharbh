# P-10: Minimal Token Overhead and Lossless CAS Context

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** Net verified-task token efficiency, minimal prompt floor, lazy stubs, KV-cache stability, six-stage compaction, and lossless `CAS` recovery.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Token Feature Spec](../features/tokens.md) | [Agent Spec](../specs/agent.md)

---

## 1. Normative Rule

Minimize net tokens per *verified completed task*, never single-turn prompt length at the cost of extra retry loops. Compact verbose machine traffic losslessly behind content-addressed storage (`CAS`, `BLAKE3`-hashed immutable blobs) so agents recover exact raw spans on demand.

* **Lean prompt floor and lazy discovery:** Keep the baseline system prompt minimal (target under `1K` tokens), load `50–100`-token `SKILL.md` stubs at startup, and expose full tool or skill bodies only on trigger.
* **Byte-stable KV-cache prefix:** Place static instructions, trees, and stub lists strictly before volatile timestamps, diffs, and tool output tails so provider and local KV caches hit consistently.
* **Six-stage lossless compaction:** Stabilize prefix, filter verbose shell blocks (`OSC 133`), compact repeated JSON/ASTs (keeping `SAFETY:` comments), virtualize oversized output into FTS5/BM25, store exact raw bytes in `CAS` with `read_cas_span(hash, offset, len)`, and enforce minimal prompt/stub budgets.
* **Deterministic pre-checks first:** Run fast local compiler, AST, and lint checks before spending another LLM turn.
* **No silent model swaps:** Keep pinned models explicit, expose `Retry-After` and cache-miss reasons, and never silently downgrade models mid-task.
* **Channel separation:** Restrict terse compaction strictly to agent-to-tool traffic; human-facing prose obeys `P-15` (ASD-STE100 Issue 9).

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-agent`, `srx-pty`, `srx-llm`, `srx-index`, and `srx-onnx`.
* **Context inspection:** `/context` (`ContextAuditSnapshot`, `U-07`) reports exact prompt tokens, cached input tokens, and cache-miss reasons.
* **Current bindings:** SQLite FTS5 + optional `srx-onnx` (`bge-small` INT8) in `srx-index.db` ([ADR-0003](../adr/0003-search.md)); patched `opencode-ai` transport with `sticky-cache` pools ([ADR-0006](../adr/0006-transport.md)).
* **Normative anchors:** [features/tokens.md](../features/tokens.md), [specs/agent.md](../specs/agent.md), and `FF-020`/`FF-026`.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| Three-value `ToolOutputEnvelope` and compaction tests | Live | `crates/srx-agent/` unit tests (`FF-020`, `FF-026`) |
| `srx-llm` `sticky-cache` and `Retry-After` tests | Live | `crates/srx-llm/` unit tests (`FF-031`) |
| `srx-index` FTS5, hybrid RRF, and LSP LRU pool | Live | `crates/srx-index/tests/index.rs` and `K-INV-15` wall (`ci.yml`) |
| `CAS` byte-exact span `proptest` (`read_cas_span`) | Live | `crates/srx-index/tests/cas.rs` (`CasSpanStore`, `V-AGT-02`) |
| `V-AGT-01` hello-tax (`<1,000` tokens) and `ADEMark` `Bucket D` gate | Live | `cargo xtask bench hooks`, `srx-agent prompt-budget --json`, `crates/srx-verify/tests/bench.rs`, and `.github/workflows/ci.yml` |

## 4. Refused Anti-Patterns

* Sending `19.5K–120K+` idle MCP schemas and boilerplate system prompts before user input ([design/architecture.md](../design/architecture.md)).
* Lossy neural compression run over source code, diffs, JSON, paths, or stack traces.
* Silent peak-hour swaps to weaker models without operator notice ([features/wishlist.md](../features/wishlist.md) Section 5).
* Auto-loading all 15 `principles/*.md` files into default agent prompts (keep only a compact Rank 1–4 pointer).

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Fetching missed raw spans via `read_cas_span` adds an occasional tool round-trip. Strict prefix pinning reduces dynamic reordering flexibility per turn.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-10` sits in Rank 3. Fast `P-04` `VerifyLane 0` checks act as a net token reducer; `P-09` cold-context reviews share read-only `CAS` digests rather than duplicating transcripts.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-10` |
| :--- | :--- | :--- | :--- |
| [`2612.02442`](https://arxiv.org/abs/2612.02442) | arXiv 2026 | [agents](../research/agents.md) | `Freehand` validates lean, low-tax agent harnesses over bloated prompt scaffolding. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | arXiv 2024 | [decoding](../research/decoding.md) | `CachedAttention` grounds byte-stable prefix reuse across multi-turn conversations. |
| [`10.1145/3600006.3613165`](https://doi.org/10.1145/3600006.3613165) | SOSP 2023 | [decoding](../research/decoding.md) | `PagedAttention` shows memory-efficient KV-cache sharing cuts serving overhead. |
| [`2406.18665v4`](https://arxiv.org/abs/2406.18665v4) | ICLR 2025 | [decoding](../research/decoding.md) | `RouteLLM` validates routing simple turns to lower-cost models with preference data. |
| [`10.1145/1571941.1572114`](https://doi.org/10.1145/1571941.1572114) | SIGIR 2009 | [memory](../research/memory.md) | Reciprocal Rank Fusion merges BM25 and semantic retrieval cleanly inside `srx-index`. |
| [`2612.21797v1`](https://arxiv.org/abs/2612.21797v1) | arXiv 2026 | [memory](../research/memory.md) | Diagnoses information loss between retrieval and prompt construction, backing lossless `CAS`. |
| [`2612.28759v1`](https://arxiv.org/abs/2612.28759v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | Limits parallel worker dispatch to disjoint tasks or cold-context reviews, not trivial edits. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`10.1162/tacl_a_00638`](https://doi.org/10.1162/tacl_a_00638) | TACL 2024 | [memory](../research/memory.md) | Liu et al. show LLMs lose accuracy on facts buried in long mid-contexts; Sharbh places pinned rules first, task tails last, and retrieves targeted FTS5/RRF spans instead of dumping huge logs. |
| [`2603.03305v2`](https://arxiv.org/abs/2603.03305v2) | arXiv 2026 | [decoding](../research/decoding.md) | Constrained decoding introduces hidden latency and distribution costs; Sharbh restricts grammar masks to narrow tool-call schemas. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [features/tokens.md](../features/tokens.md) · [specs/agent.md](../specs/agent.md) · [adr/0003-search.md](../adr/0003-search.md) · [adr/0006-transport.md](../adr/0006-transport.md)
