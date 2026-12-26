# Feature Spec: Zero-Subscription Collaboration, Git + BitTorrent, and Voice

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx-collab`, `srx-voice`, `srx-vcs`, `srx-index`
* **ADRs:** [ADR-0002](../adr/0002-crdt.md), [ADR-0003](../adr/0003-search.md), [ADR-0016](../adr/0016-blobs.md)
* **References:** [Feature Matrix](./matrix.md) | [Surfaces](./surfaces.md) | [Radicle](../dossiers/radicle/README.md) | [rqbit / mtorrent](../dossiers/rqbit-mtorrent/README.md) | [git-bug](../dossiers/git-bug/README.md) | [git-appraise](../dossiers/git-appraise/README.md) | [OpenTunnel](../dossiers/opentunnel/README.md) | [Iconography](../brand/ICONOGRAPHY.md)

Sharbh replaces paid tools such as Notion, Linear, Jira, Confluence, Slack, Discord, Zoom, Git LFS, and Drive. It uses Git, `loro` CRDTs, `iroh` QUIC, and BitTorrent v2 (`BEP 52`).

---

## 1. Zero-SaaS Collaboration Stack

```mermaid
flowchart TD
    UI["All 6 Interfaces (CLI, GUI, Web, Mobile, Tablet, TV)"] --> CRDT["loro CRDT Store (Eg-walker algorithm)"]
    CRDT --> GitRefs["Git 3.0 Refs (docs, issues, boards, reviews)"]
    CRDT --> Iroh["iroh QUIC E2EE P2P Mesh + Offline Mailboxes"]
    GitRefs --> Index["srx-index.db (FTS5 Tables, Views, Backlinks)"]
    GitRefs --> Ptr["Tiny .srx/blobs TOML Pointers (up to 4 KiB)"]
    Ptr --> Swarm["BlobSwarm (iroh-blobs 0.105 + WebSeed + opt-in blob-bt BEP 52)"]
    Iroh --> Av["Built-in Text, Audio, and Video (webrtc-rs / LiveKit)"]
```

---

## 2. Subscription Tools Replaced Natively

| Replaced SaaS | Sharbh Native Replacement | Storage and Transport | Key Capability |
| :--- | :--- | :--- | :--- |
| **Notion / Confluence** | `srx-docs` (`refs/sharbh/docs/*`) | Git Markdown + TOML metadata + `loro` CRDT | Live co-editing, relational tables, backlinks, FTS5 search, `SSHSIG` signatures. |
| **Linear / Jira** | `plan/` ([plan.md](./plan.md); subsumes `refs/sharbh/{issues,boards}/*` in `v0.3.0`) | `plan/tasks/*.md` + sharded `loro` CRDT (`1` index doc + `<= 8` hot prose docs) | Epics, Kanban tables, Mermaid DAGs, `ChangeId` and `plan_exec_links` bindings. |
| **GitHub PR Review** | `srx-reviews` (`refs/sharbh/reviews/*`) | Rebase-stable `ChangeId` review threads (`git-appraise` pattern) | Inline diff comments, `SSHSIG` approvals, EGM and `VerificationEnvelope` badges. |
| **Slack / Discord / Zoom** | `srx-collab` rooms | `iroh 1.7` QUIC + audio-first `webrtc`/`str0m` (opt `srx-av-livekit` `v0.4.0`) | Threaded chat, `<15 s` QR + SAS, `ViewOnly` terminal share (`Esc` Co-Drive revoke). |
| **Git LFS / S3 / Drive** | Shared Artifacts (`srx-blob://`) | `iroh-blobs 0.105` (private), `BEP 19` WebSeeds (`srx-proxy`), and opt-in clean-room `blob-bt` (`BEP 52`) | `<= 4 KiB` `.srx/blobs/<name>.toml` Git pointers swarm models, datasets, videos, and build caches P2P. |

---

## 3. Git + BitTorrent v2 (`BEP 52`) Artifact Rules

* **Single CRDT engine:** Standardize on `loro 1.20.0` (`MIT`), based on `Eg-walker` ([2409.14252v1](https://arxiv.org/abs/2409.14252v1)), behind `CrdtStore` (per [ADR-0002](../adr/0002-crdt.md)).
* **Single-writer per-peer refs:** Store COBs under `refs/sharbh/peers/<node_id>/cob` with pure-Rust `ssh-key 0.6.7`. Keep `Auto-Wiki` under `refs/sharbh/wiki/<branch-slug>`.
* **Small Git objects:** Store only text, Markdown, CRDT ops, and `<= 4 KiB` `.srx/blobs/<name>.toml` pointer manifests inside Git. Pointer manifests carry `iroh` `BLAKE3` roots, `BEP 52` `SHA-256` Merkle roots, optional `SSHSIG` signatures, and allowlisted `BEP 19` WebSeeds.
* **Verified chunk swarming:** `BlobSwarm` verifies `BLAKE3` (`iroh-blobs`) and `BEP 52` `SHA-256` Merkle roots before staging or local `CAS` promotion. Sharbh excludes `librqbit 9.1.0` (`deny.toml` ban) and drops `mtorrent` (v1-only) per [ADR-0016](../adr/0016-blobs.md).
* **Strict `BEP 27` private-swarm lock:** Private `iroh-private` swarms use authenticated `iroh-blobs` only, with zero BitTorrent DHT, PEX, or LSD traffic. Private `.torrent` exports always set `private=1`.
* **`Egress Tier` alignment:** Restrict `BlobSwarm` to loopback only under `AirgapLocal` (`BEP 14` hard-disabled). Allow authenticated `iroh-blobs` or WireGuard under `LanVpnMesh`. Allow explicit public swarms under `InternetRelay`.

---

## 4. Local Voice Dictation (`srx-voice`)

See [voice.md](./voice.md) for full `srx-voice` (`v0.4.0`) contracts. Default activation uses `Hold Fn`/`RightAlt` PTT with four voice icons. Split `srx-vad` runs beside disposable `srx-speech` (`Parakeet`/`Kokoro`, `loqui-g2p 0.4.0`, `ort = "=2.0.0-rc.15"`). Barge-in meets `<= 150 ms` behind `ApprovalReceipt` gating.

---

## 5. Trade-offs and Mitigations

* **Zero online seeders for rare blobs:** Designate an optional team NAS, CI runner, or self-hosted `iroh` seed peer to pin critical artifacts persistently.
* **Large CRDT history growth:** Compact old `loro` snapshots periodically into signed Git tree checkpoints while retaining verifiable history.
* **NAT traversal:** Fall back from `iroh` QUIC P2P to self-hosted `iroh-relay` or a blind-TLS port-443 SNI relay when firewalls block UDP. Permit relay fallback only under `LAN/VPN-Mesh` or `Internet-Relay`.
* **Noisy dictation transcripts:** Stage voice transcripts inside diff or prompt previews rather than direct silent shell execution.

---

## 6. Verification Targets

* Run `turmoil` partition tests proving deterministic `loro` convergence across offline edits to docs, issues, and boards.
* Confirm `BlobSwarm` enforces `private=1` on private exports, rejects untrusted WebSeeds, emits zero public DHT packets under `AirgapLocal`, and keeps `librqbit` absent from `cargo tree`.
* Verify `srx-voice` stays under `15 MB` RSS while idle on VAD and blocks unconfirmed `Non-Reversible` actions.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`2305.00583v3`](https://arxiv.org/abs/2305.00583v3) | `adopt` | [crdt](../research/crdt.md) | Fugue maximal non-interleaving guides concurrent collaborative text inserts in `loro`. |
| [`10.1109/TPDS.2021.3118603`](https://doi.org/10.1109/tpds.2021.3118603) | `adopt` | [crdt](../research/crdt.md) | Cycle-free replicated tree moves ground collaborative workspace layout sync. |
| [`10.1145/3517209.3524041`](https://doi.org/10.1145/3517209.3524041) | `validate` | [crdt](../research/crdt.md) | Invariant-preserving merge-or-fork boundaries pair CRDT sync with Git and `Refinery`. |
| [`2606.31759v2`](https://arxiv.org/abs/2606.31759v2) | `threat` | [crdt](../research/crdt.md) | Post-compromise revocation uses epoch keys without breaking shared causal history. |
| [`2604.23560v1`](https://arxiv.org/abs/2604.23560v1) | `validate` | [crdt](../research/crdt.md) | Local-first access-control verification maps epoch rules to `Cedar` policies and property tests. |
| [`10.1016/j.jpdc.2017.08.003`](https://doi.org/10.1016/j.jpdc.2017.08.003) | `adopt` | [crdt](../research/crdt.md) | Delta-state CRDTs ground compact incremental `DeltaDB` synchronization. |
