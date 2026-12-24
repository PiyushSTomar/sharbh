# P-08: Local-First Sovereignty and Zero-K8s-Tax

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** Offline solo laptop execution, zero Docker/K8s/SaaS/telemetry defaults, Git 3.0 + CRDT + P2P sync, and nine-trait cluster wall.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Collab Feature Spec](../features/collaboration.md) | [Compute Spec](../specs/compute.md)

---

## 1. Normative Rule

A solo developer owns all code, plans, history, and collaboration data locally on a standard laptop with zero mandatory cloud accounts, Docker daemons, Kubernetes clusters, or phone-home telemetry. Remote compute and team clusters are optional opt-in extensions behind stable local-first traits.

* **Zero-K8s-tax local core:** Never link cluster SDKs (`kube`, `k8s-openapi`, `async-nats`, `spiffe`) into daemon, kernel, protocol, or VCS crates. Define local-first traits with opaque IDs so remote runners attach strictly outside the core build graph.
* **Zero SaaS lock-in or default telemetry:** Default `telemetry.otlp.enabled = false` and ignore ambient exporter env vars unless opted in. Replace mandatory hosted services with self-hosted relays, signed Git refs, local-first CRDT documents, and private Merkle-verified blob swarms (`BEP 27` `private=1`, `BEP 14` disabled under `AirgapLocal`).
* **Explicit offline states:** Operate predictably in `Local-Full`, `Degraded-Queued` (durable `sync_queue` replay), or `Blocked-Requires-Network`. Never auto-launch paid cloud instances without explicit operator caps and committed-`HEAD` policies.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-vcs`, `srx-relay`, `srx-store`, `srx-kernel`, `srx-collab`, `srx-remote`, `srx-cluster`, and `srx-telemetry`.
* **Nine local-default traits:** `Principal`, `SandboxProvider`, `LocalIpcTransport`, `ClusterEventBus`, `WorkflowRunner`, `PolicyEngine`, `ArtifactSigner`, `DbBranchProvider`, and `TelemetrySink` ([features/compute.md](../features/compute.md)).
* **Current bindings:** `loro` (`MIT`, Eg-walker CRDT, [ADR-0002](../adr/0002-crdt.md)), Git 3.0 dual-hash support (`gix` reads, CLI writes), `iroh` QUIC + self-hosted blind-TLS `srx-relay`, and `BEP 52`/`BEP 27` private torrents.
* **Normative anchors:** [specs/collab.md](../specs/collab.md), [specs/compute.md](../specs/compute.md), and [features/collaboration.md](../features/collaboration.md).

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| Zero K8s/NATS/SPIFFE/OpenSSL in core trees | Live | `cargo tree` `K-INV-15` wall in `.github/workflows/ci.yml` |
| `srx-relay` bounded hub, TTL blind mailbox, and mobile offline guard | Live | `crates/srx-relay/tests/relay.rs` and `crates/srx-mobile/tests/mobile.rs` (`FF-089`–`FF-094`) |
| `srx-collab` CRDT partition convergence and `BEP 27` tests | Live | `crates/srx-collab/tests/{collab,partition}.rs` (`COL-01`, `COL-02`, `CLB-01`, `CLB-04`, `BEP 27`/`BEP 14`) |
| Nine-trait `srx-cluster` burst wall | Live | `crates/srx-cluster/tests/cluster.rs` and `srx-cluster` `--no-default-features` `K-INV-15` CI gate |
| `v1.0.0` primary SQLite schema freeze across all five primary DBs | Live | `crates/srx-{store,index,oracle,collab}/tests/schema_freeze.rs` |

## 4. Refused Anti-Patterns

* Mandatory hosted relay lock-in (private `onorca.dev`, external Cloudflare push workers) or login walls to open a shell ([features/freeze.md](../features/freeze.md) Section 12).
* Default-on analytics or silent upload of shell history, prompts, or workspace files.
* Storing gigabyte media or model weights inside `.git/objects` instead of `< 2 KB` `BEP 52` pointers.
* Bursting macOS Xcode or Metal jobs onto incompatible Linux cluster pods.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Self-hosted P2P and private blob swarms lack guaranteed always-on availability unless teams designate an optional seed peer or NAS. CRDT histories require periodic compaction into signed Git checkpoints.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-08` sits in Rank 3. Rank 1 security (`P-02`) disables `BEP 14` local peer discovery inside `AirgapLocal`. Rank 2 provenance (`P-05`) restricts CRDT undo strictly to forward-compensating operations on the Reversible Projection Plane.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-08` |
| :--- | :--- | :--- | :--- |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | Onward! 2019 | [crdt](../research/crdt.md) | Kleppmann et al. establish the seven ideals of local-first, user-owned software. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | EuroSys 2025 | [crdt](../research/crdt.md) | Eg-walker drives `loro` CRDT merging with low memory and fast offline replay. |
| [`0907.0929v1`](https://arxiv.org/abs/0907.0929v1) | arXiv 2009 | [crdt](../research/crdt.md) | Shapiro et al. formalize CRDT strong eventual consistency without central locks. |
| [`RFC9000`](https://www.rfc-editor.org/rfc/rfc9000) | IETF RFC 2021 | [transport](../research/transport.md) | `QUIC` underpins multiplexed, encrypted peer streams in `iroh`. |
| [`RFC9114`](https://www.rfc-editor.org/rfc/rfc9114) | IETF RFC 2022 | [transport](../research/transport.md) | `HTTP/3` standardizes modern multiplexed transport across lossy networks. |
| [`RFC9420`](https://www.rfc-editor.org/rfc/rfc9420) | IETF RFC 2023 | [transport](../research/transport.md) | `MLS` provides forward-secret group key agreement for multi-peer rooms. |
| [`RFC8445`](https://www.rfc-editor.org/rfc/rfc8445) | IETF RFC 2018 | [transport](../research/transport.md) | `ICE` specifies standards-based NAT traversal for peer-to-peer connections. |
| [`cs/0603074`](https://arxiv.org/abs/cs/0603074) | USENIX ATC 2005 | [transport](../research/transport.md) | Ford et al. prove practical hole-punching for direct peer-to-peer links. |
| [`10.1145/357401.357402`](https://doi.org/10.1145/357401.357402) | ACM TOCS 1984 | [transport](../research/transport.md) | End-to-end arguments keep encryption and integrity at peer endpoints, not relays. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`2006.10494v1`](https://arxiv.org/abs/2006.10494v1) | arXiv 2020 | [crdt](../research/crdt.md) | General CRDTs lack universal undo; Sharbh restricts undo to local checkpoint layers and uses `ConflictPolicy` (`Ours`, `Theirs`, `BranchIsolate`, `PromptHuman`) on offline replay. |
| [`1708.04754v4`](https://arxiv.org/abs/1708.04754v4) | arXiv 2017 | [crdt](../research/crdt.md) | Replicated list protocols expose subtle convergence and interleaving edge cases; Sharbh mandates `turmoil` partition tests and `SSHSIG`-signed single-writer per-peer refs. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [adr/0002-crdt.md](../adr/0002-crdt.md) · [specs/collab.md](../specs/collab.md) · [specs/compute.md](../specs/compute.md) · [features/collaboration.md](../features/collaboration.md)
