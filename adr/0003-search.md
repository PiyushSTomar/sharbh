# ADR-0003: Local Search Backend

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** 2026-12-19
* **Scope:** `srx-index` storage and crash contract (`srx-index.db`)

## Context

Sharbh needs hybrid local search combining exact identifier BM25 lookup, vector similarity, and `SCIP` symbol graphs. It must run inside disposable `srx-index` (`<30 MB` idle RSS) with safe crash recovery.

Two local backends qualify: bundled SQLite FTS5 and `tantivy 0.27.x`.

## Decision

Sharbh adopts **bundled SQLite FTS5** inside rebuildable `srx-index.db` behind an internal `SearchIndex` trait.

`srx-index` drops `fastembed-rs` and runs `bge-small-en-v1.5` INT8 directly over `srx-onnx` (`ort = "=2.0.0-rc.15"`), degrading to FTS5 without weights. It isolates `sqlite-vec` (`=0.1.7` / `=0.1.10-alpha.4`) inside `Once`-guarded `srx-index-sys`. Canonical `imported_transcript_manifests` and `memory_facts` live in `srx-kernel.db` (pure CQRS) with explicit Rust FTS5 writes and pre-RRF Abstention floors.

## Consequences

### Positive

* Zero `unsafe mmap` code eliminates `SIGBUS` crashes when external tools delete or truncate index files.
* One SQLite file (`srx-index.db`) simplifies backup, WAL recovery, and single-writer ownership.
* Keeps `srx-index` under `<30 MB` idle RSS with zero extra file-descriptor pools.
* Deterministic `adebench` tests validate recall, updates, temporal ordering, and abstention directly against SQLite.

### Trade-offs and Mitigations

* SQLite FTS5 trails `tantivy` on multi-million-file regex or faceted queries. Large enterprise mirrors may invoke optional external `Zoekt` (`Interop`).
* `sqlite-vec 0.1.10-alpha` can change storage layouts between versions. The rebuildable stamp rule isolates breaking changes from durable data.
* Full re-indexing after large branch switches uses extra CPU. Incremental Merkle hashing limits re-parses to changed files.

## First-Party Library and Fork Path

If FTS5 or `sqlite-vec` fails latency or format-stability requirements, Sharbh will build a safe pure-Rust `srx-search` crate. That crate combines trigram lexical search and quantized vectors with zero `unsafe mmap` `SIGBUS` risk, inspired clean-room by `Apache-2.0` `Zoekt` and SQLite FTS5. Sharbh may also isolate `tantivy` inside a dedicated crash-disposable child process.

## Future Enhancements

* Add Merkle SHA-256 incremental file hashing to skip unchanged directory subtrees.
* Tune adaptive RRF (`k=60`) rank weights fused with `SCIP` PageRank call graphs.
* Adopt quantized on-disk HNSW or IVF vectors once `sqlite-vec` reaches stable layouts.
* Route multi-repo enterprise mirror queries transparently to optional external `Zoekt` daemons.

## Alternatives Rejected

* **`tantivy 0.27.x` (`MIT`):** Uses `unsafe mmap`, which exposes processes to `SIGBUS` faults on truncated or deleted files and adds a second storage engine.

## Exit Trigger

Re-open this decision for `srx-search` or an isolated `tantivy` worker if FTS5 p95 query latency exceeds `50 ms` on a verified 1-million-file monorepo benchmark.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Decision |
| :--- | :--- | :--- | :--- |
| [`10.1145/1571941.1572114`](https://doi.org/10.1145/1571941.1572114) | `adopt` | [memory](../research/memory.md) | Reciprocal Rank Fusion merges lexical, vector, and symbol rankings without score calibration. |
| [`2303.12570v3`](https://arxiv.org/abs/2303.12570v3) | `baseline` | [memory](../research/memory.md) | RepoCoder defines iterative repository retrieval baselines for code completion tasks. |
| [`2612.21797v1`](https://arxiv.org/abs/2612.21797v1) | `validate` | [memory](../research/memory.md) | Retrieval-to-prompt diagnostics expose context loss between ranked chunks and final prompts. |
| [`10.1561/1500000019`](https://doi.org/10.1561/1500000019) | `adopt` | [memory](../research/memory.md) | BM25 probabilistic lexical scoring grounds SQLite `FTS5` code and doc search. |
| [`10.1109/TSE.2005.72`](https://doi.org/10.1109/tse.2005.72) | `adopt` | [memory](../research/memory.md) | Version-history co-change mining guides symbol and file retrieval ranking. |
| [`2611.20455v1`](https://arxiv.org/abs/2611.20455v1) | `counterpoint` | [memory](../research/memory.md) | Embeddings-vs-grep audit keeps lexical grep and `FTS5` first-class alongside vectors. |

## Cross-References

* [ADR Index](./README.md)
* [`adebench` Memory Dossier](../dossiers/adebench-memory/README.md)
* [Memory and Indexing Brief](../research/memory.md)
* [ADE Landscape Matrix](../design/landscape.md)
