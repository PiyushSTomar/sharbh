# Compute and Inference Mesh for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted (Phase 1, Phase 1.5, and Phase 2 Core Implemented; ADR-0022)
* **Date:** `2026-12-23`
* **Standard:** ASD-STE100 Issue 9
* **Target Release:** `v0.4.0+` ([ADR-0022](../adr/0022-mesh.md); amends [ADR-0011](../adr/0011-inference.md) and extends [ADR-0016](../adr/0016-blobs.md); follows `v0.4.0` `srx-remote`)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Compute Spec](../specs/compute.md) | [Collaboration Spec](../specs/collab.md) | [Local Inference Design](./inference.md) | [Blob Distribution](./blobs.md) | [Air-Gap Operation](./airgap.md) | [Proximity Mesh](./proximity.md) | [ADR-0006](../adr/0006-transport.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0011](../adr/0011-inference.md) | [ADR-0016](../adr/0016-blobs.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0018](../adr/0018-proximity.md) | [P-02](../principles/confinement.md) | [P-07](../principles/frugality.md) | [P-08](../principles/offline.md) | [P-13](../principles/inference.md)

---

## Overview

Developers on a `16 GiB` laptop hit RAM, GPU, and CPU limits during Rust builds, tests, and local LLM inference. Many developers also own a desktop or GPU host, or work near teammates with idle machines. Today Sharbh cannot pool those machines without manual SSH target lists or external cluster tools.

This design defines a peer-to-peer (P2P) compute and inference mesh over authenticated `iroh` QUIC. It has no central master server. It stays inside the frozen `44`-crate cap, `#![forbid(unsafe_code)]`, `Apache-2.0` core, and the [deny.toml](../deny.toml) Cargo license allowlist ([AGENTS.md](../AGENTS.md) §1). It holds `0 MiB` idle RSS when disabled and obeys `P-02` confinement.

Sharbh delivers this mesh in three gated phases:

* **Phase 1 (`v0.4.0+`):** Offload whole compute jobs (builds, tests, evals) and whole LLM requests across a user's `PersonalFleet`. Allow inference-only offload (such as cross-family `ModelIntent::Verify`) to opt-in `TeamPeer` hosts. Route multi-host model sharding in v1 to `Interop` clusters (`Exo`, `vllm`, `mlx.distributed`) behind `LlmTransport`.
* **Phase 1.5:** Add Distributed Speculative Decoding. A local `3B–4B` model drafts tokens. One paired GPU host verifies token batches (`< 1 KiB` token IDs) over LAN or WAN.
* **Phase 2:** Add pure-Rust layer-sharded pipeline parallelism (PP) inside `srx-llm-local`, gated to wired `--dedicated` `PersonalFleet` hosts (`RTT <= 2 ms`, `BW >= 5 Gbps`). Add `TeamPeer` arbitrary code execution only after `SandboxTier::Tier1MicroVm` microVMs ship.

---

## The Problem

Six concrete codebase, security, and hardware barriers block multi-machine offload today:

1. **Two of three prerequisite layers remain incomplete:**
   `srx-collab` links `iroh = "=1.7.0"` and `iroh-blobs = "=0.105.0"` behind `--features blob-iroh` ([crates/srx-collab/Cargo.toml](../crates/srx-collab/Cargo.toml)) and binds the single host `iroh::Endpoint` in `IrohBlobNode::start` ([crates/srx-collab/src/iroh.rs](../crates/srx-collab/src/iroh.rs)) per [ADR-0016](../adr/0016-blobs.md). However, `LocalMeshTransport` ([crates/srx-collab/src/mesh.rs](../crates/srx-collab/src/mesh.rs)) and `LocalBlobSwarm` ([crates/srx-collab/src/swarm.rs](../crates/srx-collab/src/swarm.rs)) remain in-memory fakes. `srx-remote` lacks network transport (`FederatedDispatchRouter` in [dispatch.rs](../crates/srx-remote/src/dispatch.rs) is a synchronous `BTreeMap` validator). `srx-llm-local` has not yet passed its 30-minute `16 GiB` soak ([ADR-0011](../adr/0011-inference.md)).
2. **`ResourceLeaseBroker` cannot protect donor local work:**
   `KernelStore::request_slot` ([kernel_db.rs](../crates/srx-store/src/kernel_db.rs)) lacks admission-time preemption. `idx_resource_grants_single_heavy_gpu` ([ddl.rs](../crates/srx-store/src/ddl.rs)) allows only one heavy GPU grant in `Active` or `Revoking` state. That blocks local `EditPredict` (inline code completion) during the `2–5 s` soft unload window and exceeds the `<= 250 ms` TTFT target ([inference.md](./inference.md)). `KernelStore::promote_aged_batch` elevates `Batch (1)` grants to `Foreground (2)` after `30 s`. Inside [local.rs](../crates/srx-llm/src/local.rs), a held mutex blocks `LeaseRevoke` during active generation, and macOS Metal cannot preempt an active command buffer.
3. **`baseline.cedar` fails open, `Srx::Peer` lacks trust tiers, and activations leak prompts:**
   [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) ends with `base-permit-safe-defaults` (`permit (principal, action, resource);`). New mesh actions fail open unless explicit `forbid` rules block them. Rule `inv-5a-airgap-forbid-egress` omits `Srx::User` and `Srx::Peer`. [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema) has no `trustTier` field on `Srx::Peer` and omits `Srx::Peer` from `appliesTo.resource`. `CedarPolicyEngine::build_entities` ([engine.rs](../crates/srx-policy/src/engine.rs)) omits `Srx::Peer` attributes when `Peer` is the resource. Transformer residual streams (`residual` in [gqa.rs](../crates/srx-llm/src/gqa.rs)) invert to near-verbatim prompt tokens, so PP across `TeamPeer` leaks plaintext prompts.
4. **`LocalPrivate` single-host rules block `PersonalFleet` offload:**
   `AirgapLlmGate::check_remote_allowed` ([guard.rs](../crates/srx-llm/src/guard.rs)) permits `ModelIntent::LocalPrivate` only on `RuntimeClass::SupervisedAirgap`. `select_route` ([router.rs](../crates/srx-llm/src/router.rs)) never routes `LocalPrivate` to `LanVpnMesh`. [inference.md](./inference.md) states that `LocalPrivate` never leaves the device. To route `LocalPrivate` to a user desktop requires an opt-in amendment to [ADR-0011](../adr/0011-inference.md).
5. **Network limits and monolithic `srx-llm` block opportunistic laptop PP:**
   Analytical estimates for dense `qwen2.5-coder-32b-instruct` Q4_K_M (`18.12 GiB`) across four `16 GiB` Apple Silicon laptops (with `75 GB/s` effective bandwidth, Wi-Fi 6 at `18–35 MiB/s`, and `5%/min` Poisson preemption hazard) give `3.95 tok/s` pure compute max (`2.0–3.86 tok/s` after hops), `9.6–19.2 s` Wi-Fi 6 prefill (`8K` prompt), `5.4–6.0 GiB` per donor (above the `4.5 GiB` active-build cap), and `34–71%` multi-stage abort rates. [gqa.rs](../crates/srx-llm/src/gqa.rs) rejects MoE (`n_expert > 1`) and lacks CUDA. [kv.rs](../crates/srx-llm/src/kv.rs) hardcodes two slots. `MAX_WAN_FRAME_BYTES = 512 KiB` ([mesh.rs](../crates/srx-collab/src/mesh.rs)) cannot carry one `128`-token `32B` prefill chunk (`1.25–2.5 MiB`).
6. **Frozen `44`-crate cap, endpoint contention, and `handshake` capability echo:**
   Root [Cargo.toml](../Cargo.toml) holds `44` crates (`0` free slots). Compile boundaries keep `iroh` and `rustls` out of `srxd` (the local daemon kernel) and default `srx-llm`. Two processes cannot share one host Ed25519 `NodeID` endpoint ([blobs.md](./blobs.md)). `DaemonRuntime::handshake` ([crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs)) echoes `hello.client_caps` without an intersection check, so older daemons advertise unsupported mesh flags.

---

## Goals

### Phase 1 Goals (`v0.4.0+`)

* **Single host `iroh::Endpoint` within `44` crates:** Add a dedicated persistent binary `srx-mesh` in `crates/srx-collab` behind `--features compute-mesh` for `sharbh/mesh/1` and `iroh_blobs::ALPN`. Leave one-shot `srx-blob` unchanged for `ADR-0016` exit-before-verify when mesh stays disabled. Keep `srxd` and default `srx-llm` free of `iroh` and `rustls`, with `0 MiB` idle RSS when disabled.
* **Isolated control and execution planes (`P-02`):** Run only authenticated QUIC transport inside `srx-mesh`. Bridge mesh frames over local UDS RPC (`0x0B00..=0x0B0F`) to `srxd`. Keep `srx-remote::FederatedDispatchRouter` as a pure planning library linked by `srxd` with zero cycle to `srx-collab`.
* **Whole-job and whole-request offload:** Offload `PersonalFleet` builds, tests, and evals under `Tier2OsSandbox` with zero ambient secrets. Forward whole-request LLM calls to the donor `srx-llm` router (`srx-llm-local`, `llama-server`, `vllm`, `mlx-lm`, `Exo`). Add zero Python or CUDA supervisors inside `srxd`. Route v1 multi-host sharding to `Interop` clusters behind `LlmTransport`.
* **No background gossip:** Discover headroom with one uniform `< 100 B` `CapacityProbe` fanout (cap `<= 16` peers, `250 ms` timeout) and tie-break eligible peers by `req.prefix_hash`. Admit work with donor `SQLite BEGIN IMMEDIATE` `TryReserve` checks after an in-memory pre-filter and per-peer rate limit.
* **Donor protection and decoupled preemption:** Pin guest leases to `BackgroundIo (0)` with `lease_origin` tracking. Spawn a separate standard `srx-llm-local` worker for guest leases and track its OS `pid` in `resource_grants.pid`. Execute `SIGKILL` and bounded OS exit wait inside `srxd`. Restrict GPU donation to `--dedicated` hosts or idle `> 16 GiB` hosts while local sessions stay active. Apply a `60 s` cooldown after each eviction.
* **Fail-closed trust, policy, and downgrade rules:**
  * Restrict `TeamPeer` (`Srx::Peer`) to inference-only (`TrustRank::UntrustedExternal`, clean committed `HEAD` prompt/diff, zero PP).
  * Keep `ModelIntent::LocalPrivate` single-host by default. Allow `PersonalFleet` offload only with explicit `private_scope = "personal-fleet"` opt-in and `RuntimeClass::PersonalMeshSupervised`.
  * Block mesh activity under `EgressTier::AirgapLocal`. Allow direct LAN, Thunderbolt, or VPN links only under `LanVpnMesh`.
  * Cap `SelfHostedIrohRelay` traffic at `16 MiB` per transfer and `256 MiB/day` UTC-day cumulative in the transport layer.
  * Never downgrade a preempted turn to a smaller model silently. Emit `AvailabilityHold` (`HoldReason::DonorPreempted`, CLI exit status `75`, receipt `exit_code = NULL`) and prompt the user.
* **Unified pairing, minimal schema, and telemetry:**
  * Enroll peers through `srx pair` and `paired_devices` with Trust On First Use (`TOFU`) disabled. Match pre-paired `NodeID`s only.
  * Reserve `KERNEL_V7_USER_VERSION = 7` (after live `v6`), `CapFlags::COMPUTE_MESH_V1 = 1 << 24`, `EXT_TAG_MESH_JOB_CTX = 0x0005`, `rpc_kind` `0x0B00..=0x0B0F`, `WORKER_ID_MESH_NET_BYTES`, `TargetKind::MeshPeer = 6`, `SpanBucket::MeshOffload = 8`, `Cedar` `inv-15a..inv-15e`, and `FF-208..=FF-212`.
  * Update `DaemonRuntime::handshake` to intersect `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()`.
  * Append `<= 256 B/hop` monotonic telemetry trailers to requester `compute_receipts.ext_jcs` for `srx mesh explain` and `srx mesh diag <trace_id>`.

### Post-Phase 1 Goals

* **Phase 1.5 (Distributed Speculative Decoding):** Pair a local `3B–4B` draft model with one GPU host for batch verification (`< 1 KiB` token IDs). Require identical tokenizer vocabulary and a positive RTT break-even check.
* **Phase 1.5/2 (Stateless Token-Frontier Failover):** Replay `[prompt || emitted[0..t]]` onto an equivalent paired peer once fleets commonly hold two identical GPU donors and tokenizer-digest discovery ships.
* **Phase 2 (Wired `--dedicated` `PersonalFleet` PP):** Add unified `GqaStage`, Ring topology, group-wise 3D activation quantization, and `HashSeq` layer virtual sharding. Gate to wired `--dedicated` `PersonalFleet` hosts (`RTT <= 2 ms`, `BW >= 5 Gbps`).
* **Phase 2+ (`TeamPeer` Compute):** Enable `TeamPeer` arbitrary code execution only after `SandboxTier::Tier1MicroVm` microVMs ship (`donor.sandbox_tier == Tier1MicroVm`).

---

## Non-Goals

* **No 45th workspace crate** and no `#![allow(unsafe_code)]` inside core crates.
* **No second `iroh::Endpoint` host** inside `srx-relay` or `srx-remote`, and no `iroh` inside `srxd` or default `srx-llm`.
* **No cyclic dependency** between `srx-collab` and `srx-remote`, and no `srx-remote` feature flag named `p2p-mesh`.
* **No in-process build execution** inside the `srx-mesh` network worker.
* **No Tensor Parallelism (TP)** over Wi-Fi, `1 GbE`, or WAN.
* **No layer-sharded PP across `TeamPeer`**, opportunistic `16 GiB` laptops, Wi-Fi, or WAN `srx-relay`.
* **No background gossip daemon** or central scheduler.
* **No live KV-cache migration** across peers.
* **No silent capability downgrade** to smaller models on preemption or stream errors.
* **No Python, PyTorch, or CUDA supervisors** (`vllm`, `mlx-lm`) inside `srxd`.
* **No `TOFU` LAN discovery** and no agent-step offload in Phase 1 stateless compute workers.

---

## Glossary of Key Terms

* **`CapacityProbe`:** On-demand `< 100 B` request sent to paired peers (`<= 16`) to read RAM, VRAM, GPU backend, and donor state.
* **`COBs`:** Collaborative Objects stored in Git refs for review, plan, and document sync (`srx-collab`).
* **`EgressTier`:** Closed policy enum with `AirgapLocal` (zero network), `LanVpnMesh` (direct LAN, Thunderbolt, or VPN only), and `InternetRelay` (optional WAN `srx-relay`).
* **`GqaStage`:** Phase 2 `gqa.rs` struct with optional `token_embd`, a `layer_range`, and optional `output_norm` / `lm_head`.
* **`HashSeq`:** An `iroh-blobs` `BLAKE3` ordered hash sequence that indexes model metadata and layer slices under one signed root.
* **`Interop` / `Supersede`:** Sharbh verdict tiers. `Supersede` means Sharbh builds a pure-Rust replacement. `Interop` means Sharbh invokes an optional external tool without making it primary.
* **`LoopThrashGuard`:** Kernel guard that halts repeated identical tool or agent failures.
* **`ModelIntent`:** Route intent enum. `Standard` handles general coding turns. `Verify` runs cross-family diff review. `LocalPrivate` enforces private execution.
* **`PersonalFleet`:** Pre-paired devices owned by the same user (`Peer.trustTier == "PersonalFleet"`). Eligible for uncommitted worktrees and opt-in `LocalPrivate` offload.
* **`Refinery`:** Parallel worktree merge and verification queue inside `srx-vcs`.
* **`RuntimeClass::PersonalMeshSupervised`:** `ADR-0011` class that permits `LocalPrivate` offload inside a confined `PersonalFleet` donor sandbox when `private_scope = "personal-fleet"` is set.
* **`SandboxTier`:** Confinement lattice. `Tier1MicroVm = 1` is strongest (microVM). `Tier2OsSandbox = 2` uses Seatbelt or Landlock. `Tier3WorktreeOnly = 3` is weakest (same-UID worktree only).
* **`SAS`:** Short Authentication String compared visually by users to confirm key identity during pair setup or key rotation.
* **`TeamPeer`:** Opt-in teammate device (`Srx::Peer`, `Peer.trustTier == "TeamPeer"`). Phase 1 restricts it to inference-only on clean `HEAD` with `TrustRank::UntrustedExternal` output.
* **`TOFU`:** Trust On First Use. Sharbh disables `TOFU` for mesh discovery and requires prior cryptographic pair setup.
* **`Trinity`:** Sharbh's three-repository architecture: `Sharbh` (Track A ADE), `Prangri` (GUI toolkit: `srx-sbc`, `srx-gui`, plus shared `srx-kit` types separated from Track A desktop `srx-ui`), and `Shulni` (Track B language and SBC target).
* **`TryReserve`:** Donor-local `SQLite BEGIN IMMEDIATE` admission check inside `KernelStore::request_slot_or_preempt` that grants, denies, or requests preemption for a lease.

---

## Open Questions

Both empirical questions are now resolved:

* **Question 1 — `srx-mesh` active-transfer overhead (Resolved):** Release benchmarks passed all budgets (`idle_rss = 10.44 MiB < 40 MiB`, `cpu_share = 4.71% < 5.0%`, `probe_p99 = 9.877 ms < 20 ms`).
* **Question 2 — Phase 2 MoE readiness gate (Resolved):** `gqa.rs` supports sparse MoE (`qwen3moe`, `qwen2moe`, and `llama`/`mistral` MoE) alongside Ring topology and Stage-0 `llguidance`.

---

## Critical User Journeys (CUJs)

### CUJ 1: `PersonalFleet` Whole-Request LLM and Build Offload

* **Given:** A developer runs Sharbh on a `16 GiB` laptop paired with an idle `64 GiB` desktop under `LanVpnMesh`. The user opts in to `private_scope = "personal-fleet"` only when offloading `LocalPrivate` prompts.
* **When:** The developer runs a `cargo test` build and a `32B` `Standard` coding turn.
* **Then:**
  * `srxd` calls `srx-remote::FederatedDispatchRouter` to fan out `< 100 B` `CapacityProbe` frames (`<= 16` peers, `250 ms` timeout) through `srx-mesh`.
  * Eligible peers are tie-broken by `req.prefix_hash` for KV-cache affinity, then reserved with `TryReserve`.
  * The desktop grants `BackgroundIo (0)` leases (`lease_origin = PersonalMesh`), runs `cargo test` inside `Tier2OsSandbox` in an isolated `CARGO_TARGET_DIR`, and proxies the LLM call to the donor `srx-llm` router.
  * Completion returns output plus a `<= 256 B/hop` monotonic trailer stored in the laptop `compute_receipts.ext_jcs`.

### CUJ 2: Donor Preemption and Zero Silent Downgrade

* **Given:** An idle `> 16 GiB` or `--dedicated` donor runs a `PersonalMesh` guest inference lease (`BackgroundIo (0)`) inside a dedicated standard `srx-llm-local` worker process tracked by `resource_grants.pid`. (Opportunistic `<= 16 GiB` laptops reject guest GPU leases during active local sessions.)
* **When:** The owner triggers local `Foreground` or `Interactive` GPU work.
* **Then:**
  * `KernelStore::request_slot_or_preempt` returns `SlotDecision::PreemptRequired { victims }`. `srxd` sends `SIGKILL` to the victim `srx-llm-local` `pid`, waits up to `500 ms` for OS exit, marks the row `'Released'`, and retries local admission. Warm local `EditPredict` holds `<= 250 ms` TTFT on hosts that keep it resident; cold reload after preemption reports its measured reload time.
  * The donor applies a `60 s` cooldown in `srxd` RAM before it accepts new guest leases.
  * The requester emits `AvailabilityHold` (`HoldReason::DonorPreempted`, CLI exit status `75`, receipt `exit_code = NULL`), marks partial output, and prompts `[Retry on mesh] [Run on local <model>] [Cancel]`.

### CUJ 3: `TeamPeer` Inference-Only Cross-Family `ModelIntent::Verify`

* **Given:** A developer pairs with a teammate GPU host (`--trust team`) under `LanVpnMesh`. The host serves a distinct model family behind `srx-llm`.
* **When:** The developer invokes `ModelIntent::Verify`. Case A has clean committed `HEAD`. Case B has uncommitted edits or a dirty submodule (`./shulni`).
* **Then:**
  * Case A scrubs a bounded prompt and diff from clean `HEAD` with `LinearSecretMatcher` (block on match) and checks `inv-3` / `DeclassificationReceipt`. It sends no full repository archive. Output receives `TrustRank::UntrustedExternal`.
  * Case B fails closed locally with `HoldReason::DirtyWorktree` and lists each dirty root.
  * `Cedar` `inv-15b` blocks any `TeamPeer` compute job or PP shard until `donor.sandbox_tier == Tier1MicroVm`.

### CUJ 4: `AirgapLocal` Exclusion and WAN `srx-relay` Cost Guard

* **Given:** Case A sets `EgressTier::AirgapLocal`. Case B runs under `InternetRelay` over `SelfHostedIrohRelay` (no direct UDP hole-punch).
* **When:** Case A runs `srx mesh enable` or triggers offload. Case B attempts a `19 GiB` weight pull, a `120 MiB` artifact transfer, or cumulative transfers over `256 MiB/day`.
* **Then:**
  * Case A fails closed under `Cedar` `inv-15a` with `0 MiB additional RSS`.
  * Case B blocks transfers over `16 MiB` (or past the `256 MiB/day` UTC-day cap) inside `srx-mesh`, prints estimated egress cost and `--allow-relay-bulk`, and allows control or `<= 16 MiB` requests within budget.

---

## Technical Plan (Architecture)

### 1. Single Host `iroh::Endpoint` (`srx-mesh` Binary in `srx-collab`)

Sharbh extends [crates/srx-collab/src/iroh.rs](../crates/srx-collab/src/iroh.rs) ([ADR-0016](../adr/0016-blobs.md)) with a dedicated persistent binary `srx-mesh` rather than a second `iroh::Endpoint` inside `srx-relay`. Live [crates/srx-relay/src/bridge.rs](../crates/srx-relay/src/bridge.rs) remains a `16 KiB` JSON TCP listener (`127.0.0.1:7841`) for pair setup and webhooks.

One-shot `srx-blob` (`crates/srx-collab/src/bin/blob.rs`) stays untouched so `ADR-0016` exit-before-verify holds unchanged when mesh is disabled. When mesh is enabled, `srxd` spawns persistent `srx-mesh`. `srx-mesh` writes each staged blob, flushes and closes the file descriptor, and sends `CMD_MESH_VERIFY_STAGED_BLOB` over UDS to `srxd`. `srxd` atomically renames the staged file out of the writable directory of `srx-mesh` before `BLAKE3` verification and CAS move. This amends `ADR-0016` Decision #6 for persistent mesh mode only.

```mermaid
flowchart LR
    Srxd["srxd Kernel (No iroh, No rustls)"] -->|"In-Process Pure Library"| Remote["srx-remote::FederatedDispatchRouter"]
    Srxd -->|"UDS RPC 0x0B00..0x0B0F + Cedar inv-15"| MeshBin["srx-mesh Binary (srx-collab compute-mesh)"]
    Srxd -->|"Tier2OsSandbox Spawn"| Build["Isolated Cargo Build"]
    Srxd -->|"UDS + LeaseBroker v7"| SrxLlm["srx-llm Router"]
    SrxLlm -->|"Local Pipe (Separate Guest PID)"| SrxLlmLocal["srx-llm-local (Metal / CPU)"]
    SrxLlm -->|"HyperLocalClient"| Interop["Interop (llama-server, vllm, mlx-lm, Exo)"]
    MeshBin -->|"In-Process Router"| Blob["iroh-blobs (iroh_blobs::ALPN)"]
    MeshBin -->|"QUIC tls-ring-ml-kem"| Peers["Paired PersonalFleet / TeamPeer Nodes"]
```

| ALPN String | Owner | Purpose | Status |
| :--- | :--- | :--- | :--- |
| `iroh_blobs::ALPN` | `srx-collab :: IrohBlobNode` | In-process `BLAKE3` content-verified blob transfer | Shipped (`ADR-0016`, in-process) |
| `sharbh/collab/1` | `srx-collab` | CRDT, COBs, and room presence frames | Planned (`v0.3.0`) |
| `sharbh/mesh/1` | `srx-mesh` (`srx-collab`) | Length-prefixed binary frames for `CapacityProbe`, `TryReserve`, jobs, LLM calls, cancel, and trailers | Phase 1 (`v0.4.0+`) |

`srx-collab` has zero dependency on `srx-remote`. `srx-remote` has zero dependency on `srx-collab`, `iroh`, `tokio`, or `srx-sandbox`. `srxd` keeps `srx-collab` at `default-features = false` and stops `srx-mesh` under `AirgapLocal` (`0 MiB` idle RSS).

### 2. Uniform Discovery, Admission, and Anti-DoS Controls

Sharbh omits any background gossip daemon. Most fleets hold `2–10` paired machines, where gossip drains battery and drifts behind fast `16 GiB` memory shifts.

```mermaid
flowchart TD
    Req["Requester srxd + FederatedDispatchRouter"] -->|"max 16 peers, 250 ms timeout"| Probe["CapacityProbe (under 100 B)"]
    Probe -->|"Tie-break by req.prefix_hash"| Reserve["TryReserve over srx-mesh"]
    Reserve -->|"Rate Limit + RAM Pre-Filter"| Broker{"Donor request_slot_or_preempt"}
    Broker -->|"Denied or Cooldown (60 s)"| Next["Next Peer / Hold (exit 75)"]
    Broker -->|"Granted (BackgroundIo = 0)"| Exec["srxd Tier2OsSandbox or Donor srx-llm"]
    Exec -->|"Output + max 256 B/hop Trailer"| Receipt["Requester compute_receipts.ext_jcs"]
```

* **Single discovery path:** Every offload request sends bounded-timeout `< 100 B` `CapacityProbe` frames to up to `16` paired peers. Eligible peers are tie-broken by `req.prefix_hash` or last-used peer for KV-cache affinity, then reserved via `TryReserve`.
* **Donor DoS protection:** Donors pre-filter requests in RAM and apply per-peer token-bucket rate limits before `SQLite BEGIN IMMEDIATE`. Safe-Rust OS checks pause opportunistic donors on battery, thermal, or memory pressure without `#![allow(unsafe_code)]`.
* **Hysteresis and retries:** Donors enforce a `60 s` cooldown in `srxd` RAM (monotonic plus wall-clock) after eviction. Requesters enforce `max_mesh_retries = 2` per peer.

### 3. Minimal `v7` Storage Ownership and Decoupled `srxd` Preemption

Live `srx-kernel.db` uses `KERNEL_V6_USER_VERSION = 6` (`64` tables, [ADR-0017](../adr/0017-airgap.md)). This design reserves `KERNEL_V7_USER_VERSION = 7` (`65` tables) with one additive column and one additive `STRICT` table. Exact SQL DDL lives in `Detailed Implementation Plan §5` and `adr/0022-mesh.md`.

| State | Storage Owner | Lifetime and Retention |
| :--- | :--- | :--- |
| `lease_origin` (`Local`, `PersonalMesh`, `TeamMesh`) | `srx-kernel.db` (`resource_grants`) | Per active or historical lease row |
| Peer trust tier, compute/infer flags, cache cap | `srx-kernel.db` (`mesh_peer_trust`, `ON DELETE RESTRICT`) | Persistent until peer revocation |
| Donor profile, caps, `private_scope` | `MeshConfig` (`TOML`) | Persistent user/org config (tighten-only repo override) |
| Post-eviction `60 s` cooldown | `srxd` RAM | Volatile; reset on daemon restart |
| Redacted mesh audit receipts | `srx-audit.db` (`AuditCategory::MeshEvent`) | Append-only (`user_version = 1` unchanged) |
| Hop telemetry trailers | Requester `compute_receipts.ext_jcs` | Per completed job or LLM call (`<= 256 B/hop`) |
| UTC-day relay byte counter | `<data_dir>/mesh-relay-usage.json` | Resets at UTC `00:00` (`{ utc_day, bytes }`) |

`KernelStore::init` rejects online downgrade; rollback restores the pre-migration `.pre-v7.bak` snapshot. Direct `v5 -> v7` migration chains `v5 -> v6 -> v7`.

Preemption stays cleanly split between `srx-store` and `srxd`:

* **Guest priority:** Guest leases (`lease_origin != 0`) enter at `ResourcePriority::BackgroundIo (0)`. `KernelStore::promote_aged_batch` already filters `effective_priority = 1` (`Batch`), so guests stay exempt from `30 s` elevation.
* **Decoupled takeover:** `ResourceLeaseBroker::request_slot` stays intact for existing callers. New additive `request_slot_or_preempt` never calls `SIGKILL`. On budget or `idx_resource_grants_single_heavy_gpu` collision with a guest row, it returns `SlotDecision::PreemptRequired { victims }`. `srxd` releases the SQLite lock, sends `SIGKILL` to the victim standard `srx-llm-local` worker `pid`, waits up to `500 ms` for OS exit, marks the row `'Released'`, and retries local admission.
* **`16 GiB` laptop gate:** Opportunistic `<= 16 GiB` laptops reject guest GPU leases while any local Sharbh session or build holds a lease.

### 4. Whole-Request Inference Offload and `ADR-0011` Amendment

* **Donor proxy:** `sharbh/mesh/1` forwards `LlmRequest` through `srxd` to the donor `srx-llm` router ([http.rs](../crates/srx-llm/src/http.rs), `HyperLocalClient`). `srxd` adds zero Python or CUDA supervisors. Non-preemptible `DiscoveredBestEffort` backends (`vllm`, `mlx-lm`, `Exo`) accept guest calls only on `--dedicated` donors.
* **Frame format, cancel, and heartbeat:** `sharbh/mesh/1` uses dedicated length-prefixed binary frames (`4 MiB` prompt limit, `16 MiB` control limit), separate from `WanFrame` (`512 KiB`). An explicit `Cancel` frame and `5 s` heartbeat (`15 s` TTL) free donor GPUs when requesters drop.
* **Capability tables over cold-load probes:** Control frames rely on mutual Ed25519 QUIC auth (no per-probe signatures inside `srx-llm`). [probe.rs](../crates/srx-llm/src/probe.rs) currently performs HTTP GET discovery only (`MAX_PROBE_BUDGET_MS = 150`). It gains a static lookup table over all `12` `EngineKind` variants with two grammar tiers: `JsonSchemaConstrained` and `JsonSchemaPostValidated` (single-shot fail-closed check via `GrammarValidator::validate`, no retry change to `LlmError::GrammarRejected`).
* **OpenAI schema fix:** Add `"name": "srx_structured_output"` and `"strict": true` to `response_format.json_schema` in both match arms of [http.rs](../crates/srx-llm/src/http.rs) so strict `vllm` backends stop returning HTTP `400`.
* **Preemption UX:** On mid-stream donor preemption in Phase 1, the requester emits `AvailabilityHold` (`HoldReason::DonorPreempted`, exit `75`, `exit_code = NULL`), marks partial output, and prompts `[Retry on mesh] [Run on local <model>] [Cancel]`.
* **`ADR-0011` amendment:** Add `RuntimeClass::PersonalMeshSupervised` (confined donor sandbox only, never `DiscoveredBestEffort`). Keep `LocalPrivate` single-host by default. Permit `PersonalFleet` offload only with explicit `private_scope = "personal-fleet"` opt-in.

### 5. Whole-Job Compute Offload and Confinement

* **Donor sandbox:** `srxd` executes `PersonalFleet` builds, tests, and evals inside `SandboxTier::Tier2OsSandbox` with zero ambient secrets (`P-02`). It checks `TrustRank::RepoUnverified` before `build.rs` or proc-macros run. It runs Cargo dependency prefetch (`cargo fetch --locked`) before the offline build sandbox starts.
* **Toolchain and cache isolation:** Peers exchange `ToolchainCapabilityManifest` (`target_triple`, `os`, `arch`, `rustc_semver`, `installed_targets`, `xcode_sdk`, `sandbox_tier`) over QUIC. Cross-OS or cross-arch runs fail closed (`CMP-02`, `HoldReason::PlatformUnavailable`). Remote caches live in `cache_ledger` ([ddl.rs](../crates/srx-store/src/ddl.rs)) keyed by `sha256(peer_pubkey || repo_id || toolchain_hash)` (`owner_marker = 'srx-compute-v1'`) with a `16 GiB` default quota, LRU eviction at `90%`, and `TransferCaps` limits.
* **Two-layer sync vs. clean `HEAD`:** `PersonalFleet` jobs pack a Git base OID plus a `DeterministicTarArchive` (created in `crates/srx-remote/src/archive.rs`) for `srxd` to extract onto an ephemeral `NativeCowStrategyBackend` / `clone_worktree_cow` worktree. Phase 1 `TeamPeer` `ModelIntent::Verify` sends only a bounded prompt and diff scrubbed by `LinearSecretMatcher` (block on match, checked against `inv-3` and `DeclassificationReceipt`). Full `gix` ODB archive export waits for Phase 2+ `Tier1MicroVm` compute.

### 6. Namespaces, Policy Invariants, and Transport Guards

Namespace allocations verified against [version.rs](../crates/srx-proto/src/version.rs), [surfaces.rs](../crates/srx-proto/src/surfaces.rs), [blob.rs](../crates/srx-proto/src/blob.rs), [ADR-0017](../adr/0017-airgap.md), and [ADR-0018](../adr/0018-proximity.md):

| Namespace | Phase 1 Allocation | Notes |
| :--- | :--- | :--- |
| `CapFlags` | `COMPUTE_MESH_V1 = 1 << 24` | `21` live (`AIRGAP_BUNDLE_V1`); `22` live (`PROXIMITY_V1`, `ADR-0018`); `23` reserved (`MORPH_FIDELITY_V1`, proposed `adr/0021-morph.md`) |
| `EXT_TAG_*` | `EXT_TAG_MESH_JOB_CTX = 0x0005` | `0x0003` live; `0x0004` reserved in `ADR-0018` |
| `rpc_kind` | `0x0B00..=0x0B0F` (`16` opcodes) | Between `VOICE_START` (`0x0A20`) and `DREAM_START` (`0x0BE0`) |
| `WORKER_ID_MESH_NET_BYTES` | `..._0006` | Continues `0001..=0005` in `llm.rs` and `blob.rs` |
| `TargetKind` | `MeshPeer = 6` | Live values in `surfaces.rs` are `1..=5` |
| `SpanBucket` | `MeshOffload = 8` | `6` live; `7` reserved in `ADR-0018` |
| Feature Freeze | `FF-208..=FF-212` | Live `origin/main` has `FF-200..=FF-203` (`ADR-0018`, Proof) and `FF-204..=FF-207` (Zed and Zed Delta parity); `FF-208..=FF-212` landed in `features/freeze.md` |

* **DTO reuse and handshake fix:** Add versioned `#[serde(deny_unknown_fields)]` DTOs in `crates/srx-proto/src/mesh.rs`. Define canonical `HoldReason` in `crates/srx-proto/src/surfaces.rs` from [specs/compute.md](../specs/compute.md) plus four mesh variants. Update `DaemonRuntime::handshake` ([crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs)) to intersect `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()`. (`decode_ext_tlv` already rejects unknown `EXT_TLV_MUST_UNDERSTAND` tags on `RpcEnvelope::ext_bytes`.)
* **Policy invariants (fail-closed over `base-permit-safe-defaults`):** Exact `srx.cedarschema` and `baseline.cedar` definitions live in `Detailed Implementation Plan §4`. High-level invariants:
  * **Additive evaluation:** Add `evaluate_with_mesh` on `PolicyEngine` (matching `evaluate_with_plugin_attrs`) so all existing `PolicyEngine::evaluate` callers stay intact.
  * **Existing invariant reuse:** Add the mesh actions to taint/declassification (`inv-3`), untrusted read isolation (`inv-4`), air-gap egress wall (`inv-5a-airgap-forbid-egress`), and read-only `Plan`/`Explore` agent mode (`inv-9-plan-explore-readonly`). Omit `PairMeshPeer` (`User`-only) from `inv-5a` and `inv-9`. Leave `inv-5` (`@advice("require_approval")`) and `inv-11d` (`Srx::Plugin`-only) intact.
  * **`inv-15a` (Air-gap wall):** Block all four mesh actions under `AirgapLocal` for every principal.
  * **`inv-15b` (MicroVM gate):** Block `TeamPeer` compute dispatch until donor confinement reaches `Tier1MicroVm`.
  * **`inv-15c` (Private scope gate):** Block `LocalPrivate` offload unless target is `PersonalFleet`, `private_scope` is `"personal-fleet"`, and runtime class is `PersonalMeshSupervised`.
  * **`inv-15d` (Role and flag gate):** Block compute or inference actions when either principal or resource peer holds `Observer`/`KioskViewer`, or when the peer capability flag is false.
  * **`inv-15e` (Revocation gate):** Block all mesh actions when the target peer is revoked or unverified.
* **Transport, relay, and pair guards:** Enforce `RelayMode::Disabled` under `LanVpnMesh`. Enforce `16 MiB` per-transfer and `256 MiB/day` UTC-day `SelfHostedIrohRelay` caps inside `srx-mesh` (with `--allow-relay-bulk` single-transfer override). Extend `srx pair` with `--trust personal|team --capabilities compute,infer` backed by `paired_devices`. Key rotation changes `NodeID` and requires re-enrollment with `SAS` comparison. Add `srx mesh setup|enable|disable|status|pause --for 2h|evict|explain|diag <trace_id>`. Note [deny.toml](../deny.toml) enables `all-features = true` on `origin/main`; CI also runs explicit `srx-collab` feature checks.

### 7. Trace Propagation, Telemetry Trailers, and Typed Holds

* **Trace propagation:** Add `trace_ctx: Option<[u8; 24]>` on `LlmRequest` and `WorkerInferReq`. Forward `EXT_TAG_TRACE_CTX` in `RpcEnvelope::ext_bytes` through [ipc.rs](../crates/srx-llm/src/ipc.rs), `sharbh/mesh/1`, and W3C `traceparent` headers (`01` flags, preserved `TraceId`, fresh child `SpanId` per hop) inside [http.rs](../crates/srx-llm/src/http.rs). Strip untrusted `srx.policy_applied` headers or attributes at ingress per `CMP-18` ([specs/compute.md](../specs/compute.md)).
* **Monotonic trailers:** Attach `<= 256 B/hop` trailers (monotonic durations immune to clock skew) with `peer_short_id`, `transport_path`, `active_device`, `grammar_mode`, `cas_sync_ms`, `queue_ms`, `net_rtt_us`, `compute_ms`, `pressure_level`, and `abort_reason`. Persist them in requester `compute_receipts.ext_jcs` and redacted donor records in `srx-audit.db` (`AuditCategory::MeshEvent`).
* **Typed holds:** Map donor preemption holds to `ExitDisposition::AvailabilityHold` (`HoldReason::DonorPreempted`, CLI exit status `75`, receipt `exit_code = NULL`) so `Refinery` and `LoopThrashGuard` do not treat preemption as code failure.

### 8. Deferred Seams (Phase 1.5 and Phase 2)

* **Phase 1.5 — Distributed Speculative Decoding:** Local `3B–4B` drafts `M = 6–8` tokens; one paired GPU host verifies batches (`< 1 KiB` token IDs). Requires identical draft/target tokenizer vocabularies and positive WAN RTT break-even.
* **Phase 1.5/2 — Stateless Token-Frontier Failover and `HeadroomHint`:** Add partial-output replay across equivalent paired peers and optional `<= 24 B` hint caching only after telemetry shows multi-donor fleets or probe RTT bottlenecks.
* **Phase 2 — Wired `--dedicated` `PersonalFleet` PP:** Refactor `GqaModel` into unified `GqaStage` in [gqa.rs](../crates/srx-llm/src/gqa.rs). Use Ring topology (Stage `0` retains `token_embd`, `output_norm`, `lm_head`, `Tokenizer`, `llguidance`). Add a dedicated group-wise 3D activation quantizer (not private 4D `kv.rs::quantize_q8_0`), `KvSlot::truncate` rollback, `HashSeq` virtual layer sharding, `TentativeHold` gang leases, and cross-OS Thunderbolt link-local SSRF verification.

### 9. Trinity Coverage (`Prangri` and `Shulni`)

Per [ADR-0009](../adr/0009-shulini.md), Track A keeps zero build or runtime dependency on `./shulni` or `./prangri`:

* **`Prangri` (`pn`) GUI toolkit:** `srx-sbc` (Track B SBC renderer), `srx-gui`, and Track A desktop `srx-ui` never link `iroh` or mesh stacks. Donor badges, pause states, and preemption prompts flow through `MeshBannerState`, `MeshPeerBadge`, and `MeshUiIntent` in `crates/srx-kit/src/mesh.rs`.
* **`Shulni` (`sn`) Track B boundary:** On `512 MiB` Linux ARM SBCs, `srx-mesh` runs out-of-process behind `srxd` (`0 MiB` idle when disabled). `RP2350` microcontrollers do not run `srx-mesh` workers.

---

## Alternatives Considered

### Alternative A: Full Original Scope in v1

Ship background gossip, opportunistic `16 GiB` laptop PP, remote `vllm`/`mlx-lm` supervisors inside `srxd`, and `TeamPeer` compute in one release.

* **Pros:** Covers every requested capability in one milestone.
* **Cons:** Analytical bounds project `2.0–3.86 tok/s` dense `32B` PP, `5.4–6.0 GiB` per `16 GiB` donor, and `34–71%` abort rates under `5%/min` preemption hazard. Activation inversion leaks prompts to `TeamPeer`. Remote Python/CUDA supervisors bloat `srxd`.
* **Reason for Rejection:** Physics and security limits make opportunistic PP and remote Python supervisors unviable for Phase 1. Phase 1 ships whole-job and whole-request offload first.

### Alternative B: Permanent `Interop`-Only Multi-Host Sharding

Keep `srx-llm-local` single-host indefinitely and route all sharded models to external `Interop` clusters (`Exo`, `llama.cpp --rpc`, `vllm`, `mlx.distributed`).

* **Pros:** Avoids `gqa.rs`, `kv.rs`, and `cas.rs` complexity. Provides immediate MoE, CUDA, and MLX parity ([dossiers/exo/README.md](../dossiers/exo/README.md)).
* **Cons:** Omits Sharbh-native per-stage lease preemption and pure-Rust `Supersede` ownership if multi-host sharding becomes a core workflow.
* **Reason for Rejection:** Adopted for v1 multi-host needs, not as a permanent limit. Phase 2 revisits native `GqaStage` PP on wired `--dedicated` `PersonalFleet` hosts.

### Alternative C: Tensor Parallelism (TP) Across Local Peers

Split attention heads and MLP layers across peers with `AllReduce` barriers per layer (`128` barriers per `32B` token).

* **Pros:** Parallelizes memory bandwidth across GPUs.
* **Cons:** Needs `< 10 µs` NVLink or RDMA interconnects. Wi-Fi, `1 GbE`, and WAN latency stall every decode step.
* **Reason for Rejection:** Consumer network physics excludes TP on LAN, Wi-Fi, and WAN links.

### Alternative D: Separate `iroh::Endpoint` or UDS Proxy in `srx-relay bridge`

Place a second `iroh::Endpoint` in `srx-relay bridge` and proxy `iroh-blobs` across local UDS.

* **Pros:** Leaves `crates/srx-collab/src/iroh.rs` untouched.
* **Cons:** `srx-collab` already ships `IrohBlobNode` (`iroh = "=1.7.0"`, `iroh-blobs = "=0.105.0"`) under [ADR-0016](../adr/0016-blobs.md), while `srx-relay/src/bridge.rs` is a `16 KiB` JSON TCP listener. Raw QUIC stream proxy over UDS adds an unbuilt multiplexer protocol and duplicates `iroh` dependency trees.
* **Reason for Rejection:** A persistent `srx-mesh` binary inside `srx-collab` keeps `iroh_blobs::ALPN` in-process, preserves single-`NodeID` ownership, and leaves `srx-blob` intact.

### Alternative E: Background Gossip, Speculative Hints, and Live KV-Cache Migration

Run a continuous headroom gossip daemon, speculative `1-RTT` hint cache, and migrate `100–300 MiB` KV caches to backup peers on preemption.

* **Pros:** Keeps a continuous cluster table and resumes mid-stream without prefill replay.
* **Cons:** With a `5–10 s` gossip interval, state drifts `100x–200x` behind `50 ms` `16 GiB` memory shifts and drains battery. Speculative hints add two-branch state to shave `< 5 ms` LAN RTT on multi-second jobs. Live KV migration consumes hundreds of megabytes of RAM and link bandwidth.
* **Reason for Rejection:** One uniform `CapacityProbe` with `req.prefix_hash` tie-break, atomic `TryReserve`, and typed `AvailabilityHold` exit `75` achieve lower idle cost and simpler Phase 1 state.

### Alternative F: Ship Phase 1 Over `ssh` / Direct TLS Without `iroh`

Build Phase 1 whole-job and whole-request offload solely on `ssh` and direct TLS (`ALLOWED_FEDERATED_TRANSPORTS` in [dispatch.rs](../crates/srx-remote/src/dispatch.rs)).

* **Pros:** Works today without `srx-mesh`.
* **Cons:** Requires manual firewall/IP setup, lacks built-in NAT hole-punch and `SelfHostedIrohRelay` fallback for roaming laptops, and duplicates identity management outside `srx-collab`.
* **Reason for Rejection:** `srx-collab` already binds `iroh 1.7.0`; `srx-mesh` gives one authenticated transport across blobs, collaboration, and mesh offload.

---

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Activation inversion leaks prompts across `TeamPeer` | High | High | Forbid `TeamPeer` PP in Phase 1 and Phase 2; enforce `inv-15b` for compute. |
| `base-permit-safe-defaults` exposes new mesh actions | Medium | High | Wire actions into `inv-3/4/5a/9` and `inv-15a..inv-15e`; add negative CI tests. |
| `16 GiB` donor OOM or Metal non-preemptibility | High | High | Restrict GPU donation on `<= 16 GiB` laptops to idle state; decouple `SIGKILL` + `500 ms` exit wait in `srxd`; enforce `60 s` cooldown. |
| Silent `SelfHostedIrohRelay` egress costs (modeled at `$0.09/GB`) | Medium | High | Block `> 16 MiB` transfers and `> 256 MiB/day` UTC-day relay bytes in `srx-mesh`. |
| Dirty worktree yields false-green `TeamPeer` `Verify` | Medium | Medium | Export scrubbed prompt/diff from clean `HEAD` only; fail closed with `DirtyWorktree`. |
| `Interop` grammar and template drift (`http.rs` / `mlx-lm`) | High | Medium | Add `"name"` and `"strict": true` in both `http.rs` arms; use static capability tables with single-shot `GrammarValidator::validate`. |
| `DaemonRuntime::handshake` echoes unsupported `CapFlags` | High | High | Intersect `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()` and test `EXT_TLV_MUST_UNDERSTAND`. |
| Adversarial `TryReserve` floods `BEGIN IMMEDIATE` | Medium | High | Pre-filter in RAM and enforce per-peer token-bucket rate limits before SQLite writes. |

---

## Strategic Frameworks (`AGENTS.md` §3)

### SWOT Analysis

| Dimension | Assessment |
| :--- | :--- |
| **Strengths** | Zero new workspace crates (`44`-crate cap), zero-cycle crate graph, `P-02` network/exec split via `srx-mesh`, `0 MiB` idle RSS, decoupled `srxd` preemption, and `AirgapLocal` exclusion. |
| **Weaknesses** | Needs `srx-mesh` transport and `srx-llm-local` 30-minute soak before promotion; Phase 1 defers native PP, token-frontier failover, and `TeamPeer` compute. |
| **Opportunities** | Uses idle desktops and teammate GPU hosts for private compute and cross-family `Verify` with zero cloud token bills. |
| **Threats** | Compromised `TeamPeer` output poisoning, cumulative WAN relay egress, and upstream `Interop` schema drift. |

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue LAN host impersonates a peer | Pre-paired `NodeID` match only (no `TOFU`), mutual QUIC auth (`tls-ring-ml-kem`), and `SAS` re-enrollment on key rotation. |
| **Tampering** | Compromised `TeamPeer` alters outputs or claims | Inference-only in Phase 1, `TrustRank::UntrustedExternal` output clamp, and `CMP-18` ingress removal of `srx.policy_applied`. |
| **Repudiation** | Unlogged guest compute or inference | Redacted donor receipts in `srx-audit.db` (`AuditCategory::MeshEvent`) and requester `<= 256 B/hop` trailers in `compute_receipts.ext_jcs`. |
| **Information Disclosure** | Prompt leak via activation inversion or `LocalPrivate` | No `TeamPeer` PP; `LinearSecretMatcher` block on match for `Verify`; `inv-15c` opt-in `PersonalMeshSupervised` gate. |
| **Denial of Service** | Flood exhausts donor RAM, SQLite lock, or relay quota | `BackgroundIo (0)`, RAM pre-filter + rate limits, `60 s` cooldown, `max_mesh_retries = 2`, `16 MiB` / `256 MiB/day` relay caps. |
| **Elevation of Privilege** | Mesh bypasses `AirgapLocal` or `base-permit-safe-defaults` | Fail-closed `inv-15a..inv-15e` covering all principals and roles; `Tier2OsSandbox` on `PersonalFleet` donors. |

### Competitive Positioning and TCO

| Metric | Cloud APIs and VMs | Ad-Hoc `Exo` / SSH Scripts | Sharbh Compute and Inference Mesh |
| :--- | :--- | :--- | :--- |
| Marginal cost on owned hardware | Per-token / per-hour plus egress | Zero after manual setup | Zero direct LAN/TB; WAN relay capped |
| Idle daemon footprint | External | Persistent Python common | `0 MiB` disabled; `< 40 MiB` `srx-mesh` idle RSS |
| `16 GiB` laptop safety | External | Manual kill or OOM | Decoupled `srxd` kill/reap; idle-only GPU donation |
| Policy and audit | Provider-dependent | None by default | `Cedar` `inv-15a..inv-15e`, monotonic trailers, exit `75` |

### Jobs-to-be-Done, Personas, and Switching Costs

* **Jobs-to-be-Done:** Offload heavy Rust builds and `32B` coding turns from a `16 GiB` laptop to owned hardware, and run cross-family `Verify` reviews without cloud egress.
* **Personas:**
  * **Solo multi-machine developer:** Owns a `16 GiB` laptop plus a desktop or GPU host and avoids manual SSH scripts.
  * **Air-gap-conscious team lead:** Needs cross-family `ModelIntent::Verify` reviews with zero cloud egress and zero uncommitted-file leaks.
* **Switching cost:** Low. Users run `srx mesh setup` once to enable default-off settings, enroll peers with `srx pair`, and fall back locally when no peer is paired.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Detection | Action |
| :--- | :--- | :--- | :--- |
| Donor preempts guest inference mid-stream | Medium | `HoldReason::DonorPreempted` frame | Emit `AvailabilityHold` exit `75` (`exit_code = NULL`) and prompt `[Retry on mesh] [Run on local <model>] [Cancel]`. |
| Peer drops mid-build | Medium | QUIC timeout or disconnect | Retry next peer up to `max_mesh_retries = 2`, then fail closed with `Hold`. |
| `mlx-lm` ignores `response_format` | High | Static capability table | Mark `JsonSchemaPostValidated`; run single-shot `GrammarValidator::validate` (fail closed on reject). |
| `SelfHostedIrohRelay` exceeds `16 MiB` or `256 MiB/day` | Medium | Transport byte counter | Block transfer, print estimated cost and `--allow-relay-bulk`. |
| `AirgapLocal` toggled mid-session | High | Policy reload listener | Stop `srx-mesh` (`0 MiB` RSS) and log redacted receipt. |
| `NodeID` key changes | High | QUIC auth rejection | Block peer (`inv-15e` / `inv-7`); require `srx pair` re-enrollment with `SAS` check. |

### Go-to-Market (GTM) Strategy

* Ship opt-in in `v0.4.0+` behind `--features compute-mesh` after `srx-mesh` transport and `srx-llm-local` soak gates pass.
* Keep zero-config installs local-first (`0 MiB` mesh RSS, zero background broadcasts).
* Onboard users with one `srx mesh setup` wizard highlighting `0 MiB` idle RSS, `<= 250 ms` warm `EditPredict` TTFT protection, and zero cloud token bills.

---

## Non-Functional Requirements

* **Security and Privacy:** Mutual QUIC auth (`tls-ring-ml-kem`) on pre-paired `NodeID`s only; zero `TOFU`; zero prompts or code in donor audit logs; `telemetry.otlp.enabled = false` default; fail-closed `Cedar` `inv-15a..inv-15e`.
* **Performance and Resource Budgets:**
  * `0 MiB` idle RSS when mesh is disabled or under `AirgapLocal`.
  * `< 40 MiB` `srx-mesh` idle RSS ([specs/collab.md](../specs/collab.md)); `< 5%` of total logical CPU cores during `1–10 Gbps` LAN transfers.
  * `< 100 B` `CapacityProbe` payload (`250 ms` timeout, `<= 16` peers); `<= 256 B/hop` monotonic trailer.
  * `4 MiB` prompt / `16 MiB` control limits on `sharbh/mesh/1`.
  * `16 MiB` per-transfer and `256 MiB/day` UTC-day cumulative `SelfHostedIrohRelay` caps.
  * `60 s` donor cooldown in `srxd` RAM; `500 ms` OS reap timeout; `max_mesh_retries = 2` circuit breaker.
* **Rollout and Rollback:**
  * Gated behind `--features compute-mesh` in `srx-collab` (`srx-mesh` binary). `srx-remote` stays feature-free.
  * Root [deny.toml](../deny.toml) sets `all-features = true`; CI runs explicit `srx-collab` feature checks.
  * `v7` migration takes `VACUUM INTO .pre-v7.bak` first; `v5 -> v7` chains `v5 -> v6 -> v7`.
  * `DaemonRuntime::handshake` intersection stops mixed-version false capability claims.
* **ADR Exit Trigger:** Re-open `adr/0022-mesh.md` if `srx-mesh` active CPU exceeds `5%` of total logical CPU cores on `1–10 Gbps` transfers, if `srx-mesh` idle RSS reaches `40 MiB`, if network isolation fails `AirgapLocal` verification, or if `srx-llm-local` MoE changes Phase 2 PP bounds.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`2211.17192v2`](https://arxiv.org/abs/2211.17192v2) | `adopt` | [decoding](../research/decoding.md) | Grounds Phase 1.5 speculative decoding with matched draft/target tokenizers. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | `adopt` | [decoding](../research/decoding.md) | `Cerberus` informs Phase 2 adaptive parallel decoding (requires trained auxiliary heads). |
| [`2406.18665v4`](https://arxiv.org/abs/2406.18665v4) | `adopt` | [decoding](../research/decoding.md) | `RouteLLM` supports capability-aware routes between local `3B–4B` and larger peers. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` motivates `req.prefix_hash` KV-affinity tie-break and deferred Phase 1.5/2 failover. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces fail-closed `inv-15a..inv-15e` trust-tier and policy walls. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Anjali et al. (ACM VEE 2020) container/microVM research informs Phase 2+ `Tier1MicroVm` isolation. |

---

## Additional Resources

* [Local-First Hybrid LLM Inference Design](./inference.md)
* [Content-Verified Blob Distribution](./blobs.md) (`ADR-0016`)
* [Zero-RF Air-Gap Operation](./airgap.md) (`ADR-0017`)
* [Orthogonal BLE 5 Proximity Mesh](./proximity.md) (`ADR-0018`)
* [Normative Compute Specification](../specs/compute.md)
* [Normative Collaboration Specification](../specs/collab.md)
* [Exo Dossier](../dossiers/exo/README.md) (`Interop` verdict)
* [ADR-0011: Local-First Hybrid LLM Inference](../adr/0011-inference.md)

---

## Future Improvements

* **Phase 1.5 — Distributed Speculative Decoding:** Matched-tokenizer local `3B–4B` draft with single-peer GPU batch verification after WAN RTT break-even verification.
* **Phase 1.5/2 — Token-Frontier Failover and `HeadroomHint`:** Partial-output replay across equivalent paired peers and optional `<= 24 B` hint cache once telemetry justifies them.
* **Phase 2 — Wired `--dedicated` `PersonalFleet` PP:** Unified `GqaStage`, Ring topology, group-wise 3D activation quantization, `HashSeq` virtual sharding, `TentativeHold`, MoE support, and Thunderbolt link-local SSRF verification.
* **Phase 2+ — `TeamPeer` Arbitrary Compute:** Unlock committed-`HEAD` remote builds and tests once `SandboxTier::Tier1MicroVm` microVMs ship.
* **Gated CUDA / Vulkan Backends in `srx-llm-local`:** Extend pure-Rust inference beyond Metal and CPU while default builds stay GPU-crate-free.

---

## Detailed Implementation Plan

### Workstream 0: Empirical Checks, Workspace Dep, and License Gates

#### 1. `Cargo.toml` (`Modify`), `crates/srx-xtask/src/main.rs` (`Modify`), `.github/workflows/ci.yml` (`Modify`), and `crates/srx-collab/tests/mesh_bench.rs` (`Create`)

* **What:**
  * Add `srx-remote = { path = "crates/srx-remote", version = "0.0.1" }` to `[workspace.dependencies]` in `Cargo.toml`.
  * Add explicit `cargo deny` and `K-INV-15` feature checks for `srx-collab` (`compute-mesh`) via `cargo xtask mesh deny` in `crates/srx-xtask/src/main.rs` and `.github/workflows/ci.yml`. (Root `deny.toml` sets `all-features = true` and lacks per-feature syntax.)
  * Update the `K-INV-15` check in `.github/workflows/ci.yml` to run `srx-collab` with `--no-default-features` separately from `--features compute-mesh`. Confirm `srx-collab --features compute-mesh` excludes `srxd` and `candle`.
  * Create `crates/srx-collab/tests/mesh_bench.rs` as an `#[ignore]` harness. Run it with `cargo xtask mesh bench` (`cargo test -p srx-collab --features compute-mesh --test mesh_bench -- --ignored --nocapture`).
  * Measure idle RSS of `srx-mesh` with `VmRSS` on Linux or `ps -o rss=` on macOS. Fail the gate at `40 MiB` or above.
  * Stream `100 MiB` `BLAKE3` loopback transfers for `10 s` at `1` and `4` concurrent streams. Measure CPU as a share of all logical CPU cores. Fail the gate at `5%` or above.
  * Send concurrent `< 100 B` `CapacityProbe` frames during the stream test. Fail the gate if p99 RTT reaches `20 ms`.
* **Why:** This gate measures active transfer headroom and checks license compliance before runtime code starts.
* **Checkpoint:** `cargo check --workspace` and `cargo deny check` pass.

### Workstream 1: Protocol, Handshake Fix, `Cedar` Policy, and Minimal `v7` Schema

#### 2. `crates/srx-proto/src/version.rs` (`Modify`), `crates/srx-proto/src/surfaces.rs` (`Modify`), `crates/srx-proto/src/daemon_rpc.rs` (`Modify`), `crates/srx-proto/src/mesh.rs` (`Create`), and `crates/srx-proto/src/lib.rs` (`Modify`)

* **What:**
  * Add `CapFlags::COMPUTE_MESH_V1 = 1 << 24`, `EXT_TAG_MESH_JOB_CTX = 0x0005`, and `HOLD_EXIT_CODE: i32 = 75` to `version.rs`. Note `1 << 22` (`PROXIMITY_V1`), `0x0004`, and `SpanBucket` `7` belong to `ADR-0018`, and `1 << 23` (`MORPH_FIDELITY_V1`) belongs to proposed `adr/0021-morph.md`.
  * Add `TargetKind::MeshPeer = 6` and `SpanBucket::MeshOffload = 8` to `surfaces.rs`.
  * Create `HoldReason` in `surfaces.rs` and re-export it from `lib.rs`. Define the `10` variants from `specs/compute.md` (`TransportLost`, `FetchExpired`, `PoolSaturated`, `PlatformUnavailable`, `HostKeyMismatch`, `SpendCapHeld`, `QuotaExhausted`, `CloudProvisionTimeout`, `TransferCapExceeded`, `PolicyDenied`). Append four mesh variants: `DonorPreempted`, `DonorCooldown`, `RelayCapExceeded`, `DirtyWorktree`.
  * Add `WORKER_ID_MESH_NET_BYTES: [u8; 16] = 0x0194_0000_0000_7000_8000_0000_0000_0006u128.to_be_bytes()` to `mesh.rs` (after `0001..=0005` in `llm.rs` and `blob.rs`).
  * Define `16` opcodes (`0x0B00..=0x0B0F`) in `daemon_rpc.rs`:

    | Opcode | Constant | Opcode | Constant |
    | :--- | :--- | :--- | :--- |
    | `0x0B00` | `CMD_MESH_ENABLE` | `0x0B08` | `CMD_MESH_TRY_RESERVE` |
    | `0x0B01` | `CMD_MESH_DISABLE` | `0x0B09` | `CMD_MESH_CANCEL_LEASE` |
    | `0x0B02` | `CMD_MESH_STATUS` | `0x0B0A` | `CMD_MESH_SUBMIT_JOB` |
    | `0x0B03` | `CMD_MESH_PAUSE` | `0x0B0B` | `CMD_MESH_STREAM_INFER` |
    | `0x0B04` | `CMD_MESH_EVICT` | `0x0B0C` | `CMD_MESH_VERIFY_STAGED_BLOB` |
    | `0x0B05` | `CMD_MESH_EXPLAIN` | `0x0B0D` | `CMD_MESH_LIST_PEERS` |
    | `0x0B06` | `CMD_MESH_DIAG` | `0x0B0E` | `CMD_MESH_UPDATE_PEER_TRUST` |
    | `0x0B07` | `CMD_MESH_PROBE_PEERS` | `0x0B0F` | `CMD_MESH_HEARTBEAT` |

  * Keep `PairCreateReq` in `daemon_rpc.rs` unchanged to preserve existing callers across `srx-ui`, `srx-web`, `srx`, and `srxd`. Update peer trust and capabilities through `MeshPeerTrustUpdateReq` on `CMD_MESH_UPDATE_PEER_TRUST` (`0x0B0E`).
  * Create `#[serde(deny_unknown_fields)]` DTOs in `#![no_std]` `mesh.rs` with `[u8; 16]` wire IDs (zero `uuid` dependency) and re-export `mesh` from `lib.rs`:
    * `MeshTrustTier` (`PersonalFleet = 1`, `TeamPeer = 2`), `LeaseOrigin` (`Local = 0`, `PersonalMesh = 1`, `TeamMesh = 2`), `DonorProfile` (`Off`, `Opportunistic`, `Dedicated`), and `MeshPrivateScope` (`LocalOnly` = `"local-only"`, `PersonalFleet` = `"personal-fleet"`).
    * `CapacityProbeReq { probe_id: [u8; 16], want_compute: bool, want_infer: bool, model_id: Option<String>, prefix_hash: Option<[u8; 32]> }` (`< 100 B`).
    * `CapacityProbeResp { probe_id: [u8; 16], free_ram_mib: u32, free_vram_mib: u32, gpu_backend: String, donor_profile: DonorProfile, pressure_level: PressureLevel, cooldown_remaining_ms: u32, prefix_warm: bool }`.
    * `TryReserveReq { lease_id: [u8; 16], peer_device_id: [u8; 16], origin: LeaseOrigin, cpu_rss_bytes: u64, gpu_vram_bytes: u64, ttl_ms: u32, model_id: Option<String> }`.
    * `TryReserveResp { lease_id: [u8; 16], granted: bool, hold_reason: Option<HoldReason>, cooldown_remaining_ms: u32 }`.
    * `ToolchainCapabilityManifest { target_triple: String, os: String, arch: String, rustc_semver: String, installed_targets: Vec<String>, xcode_sdk: Option<String>, sandbox_tier: SandboxTier }`.
    * `TransferCaps { max_archive_bytes: u64, max_file_count: u32, max_single_file_bytes: u64, max_artifact_bytes: u64 }` (defaults: `64 MiB`, `10_000`, `16 MiB`, `128 MiB`).
    * `MeshHopTrailer { peer_short_id: String, transport_path: String, active_device: String, grammar_mode: String, cas_sync_ms: u32, queue_ms: u32, net_rtt_us: u32, compute_ms: u32, pressure_level: PressureLevel, abort_reason: Option<HoldReason> }` (`<= 256 B`).
* **Why:** Typed DTOs reject unknown fields, define canonical `HoldReason`, preserve `#![no_std]`, and reserve only Phase 1 constants.

#### 3. `crates/srxd/src/lib.rs` (`Modify`)

* **What:** Define `pub const DAEMON_SUPPORTED_CAPS: CapFlags` with compiled daemon flags (`COMPUTE_MESH_V1` set only when `srx-mesh` is installed and enabled). Update `DaemonRuntime::handshake` to return `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()`. Leave `ClientHello` unchanged because `crates/srx-proto/src/codec.rs::decode_ext_tlv` already rejects unknown `EXT_TLV_MUST_UNDERSTAND` tags on `RpcEnvelope::ext_bytes`.
* **Why:** This intersection makes sure older daemons report only supported capabilities.

#### 4. `crates/srx-policy/schema/srx.cedarschema` (`Modify`), `crates/srx-policy/policies/baseline.cedar` (`Modify`), `crates/srx-policy/src/engine.rs` (`Modify`), and `crates/srx-policy/src/lib.rs` (`Modify`)

* **What:**
  * Add `trustTier: String` to `entity Peer` and add `entity MeshJob = { jobId: String, trustTier: String, donorSandboxTier: String, cleanHead: Bool };` in `srx.cedarschema`.
  * Add `meshIsLocalPrivate: Bool`, `meshPrivateScope: String`, `meshRuntimeClass: String`, `meshAllowCompute: Bool`, `meshAllowInfer: Bool`, and `donorSandboxTier: String` to `SecurityContext`.
  * Add four explicit per-action `appliesTo` blocks (leave prior actions untouched):
    * `DispatchMeshJob`: `principal: [User, Agent, Worker, Plugin]`, `resource: [Peer, MeshJob]`.
    * `AcceptMeshJob`: `principal: [Peer]`, `resource: [MeshJob, Repo]`.
    * `OffloadInference`: `principal: [User, Agent, Worker, Plugin, Peer]`, `resource: [Peer, Endpoint]`.
    * `PairMeshPeer`: `principal: [User]`, `resource: [Peer]`.
  * Define `MeshPolicyContext` (`Default`: `target_peer_id: Option<String>`, `target_peer_surface_kind: Option<String>`, `target_peer_role: Option<String>`, `target_peer_trust_tier: Option<String>`, `target_peer_verified: bool`, `target_peer_revoked: bool`, `job_id: Option<String>`, `job_clean_head: bool`, `mesh_is_local_private: bool`, `mesh_private_scope: String`, `mesh_runtime_class: String`, `mesh_allow_compute: bool`, `mesh_allow_infer: bool`, `donor_sandbox_tier: String`) in `engine.rs` and re-export it from `crates/srx-policy/src/lib.rs`.
  * Add `pub fn evaluate_with_mesh(&self, request: &PolicyRequest, mesh: &MeshPolicyContext, now_ns: i64) -> Result<PolicyDecision, PolicyError>` matching `evaluate_with_plugin_attrs`. Keep `PolicyEngine::evaluate(&self, request: &PolicyRequest, now_ns: i64)` unchanged (delegates with `&MeshPolicyContext::default()`).
  * Update `build_entities` in `engine.rs` to emit `trustTier` on principal `Srx::Peer` (default `"PersonalFleet"` or mapped from `mesh.target_peer_trust_tier`), target `Srx::Peer` attributes, and all four `Srx::MeshJob` attributes (`jobId`, `trustTier`, `donorSandboxTier`, `cleanHead`).
  * Add the mesh actions to `inv-3`, `inv-4`, `inv-5a-airgap-forbid-egress`, and `inv-9-plan-explore-readonly` in `baseline.cedar`. Omit `PairMeshPeer` (`User`-only) from `inv-5a` and `inv-9` so `ValidationMode::Strict` has zero unreachable branches. Keep `inv-5` (`@advice("require_approval")`) and `inv-11d-plugin-stale-crl-privileged-forbid` (`Srx::Plugin`-only) separate and intact.
  * Add five `forbid` rules:
    * `inv-15a`: Forbid all four mesh actions when `context.axes.egressTier == "AirgapLocal"`.
    * `inv-15b`: Forbid `DispatchMeshJob` when `resource` is `Srx::Peer` or `Srx::MeshJob`, `resource.trustTier == "TeamPeer"`, and `context.donorSandboxTier != "Tier1MicroVm"`.
    * `inv-15c`: Forbid `OffloadInference` when `context.meshIsLocalPrivate` unless `resource is Srx::Peer`, `resource.trustTier == "PersonalFleet"`, `context.meshPrivateScope == "personal-fleet"`, and `context.meshRuntimeClass == "PersonalMeshSupervised"`.
    * `inv-15d`: Forbid `AcceptMeshJob` or `OffloadInference` when principal or resource `Srx::Peer` has `role == "Observer"` or `role == "KioskViewer"`. Also forbid `AcceptMeshJob` when `!context.meshAllowCompute` and `OffloadInference` when `!context.meshAllowInfer`.
    * `inv-15e`: Forbid all four mesh actions when `resource is Srx::Peer && (resource.revoked || !resource.verified)`.
* **Why:** These rules override `base-permit-safe-defaults`, satisfy `ValidationMode::Strict`, match `PolicyEngine::evaluate`, and avoid breakage across prior callers.

#### 5. `crates/srx-store/src/ddl.rs` (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), `crates/srx-store/src/audit_db.rs` (`Modify`), `crates/srx-store/src/lib.rs` (`Modify`), `crates/srx-kernel/src/broker.rs` (`Modify`), `crates/srx-kernel/src/audit.rs` (`Modify`), and `crates/srx-kernel/src/config.rs` (`Modify`)

* **What:**
  * Set `KERNEL_V7_USER_VERSION = 7` and `KERNEL_V7_TABLE_COUNT = 65` in `ddl.rs` and re-export from `srx-store/src/lib.rs`.
  * Define `KERNEL_V7_DDL`:

    ```sql
    ALTER TABLE resource_grants
        ADD COLUMN lease_origin INTEGER NOT NULL DEFAULT 0 CHECK (lease_origin IN (0, 1, 2));
    -- 0 = Local, 1 = PersonalMesh, 2 = TeamMesh

    CREATE TABLE mesh_peer_trust (
        device_id BLOB PRIMARY KEY
            CHECK (length(device_id) = 16)
            REFERENCES paired_devices(device_id) ON DELETE RESTRICT,
        trust_tier INTEGER NOT NULL CHECK (trust_tier IN (1, 2)),
        allow_compute INTEGER NOT NULL DEFAULT 0 CHECK (allow_compute IN (0, 1)),
        allow_infer INTEGER NOT NULL DEFAULT 0 CHECK (allow_infer IN (0, 1)),
        max_cache_mib INTEGER NOT NULL DEFAULT 16384 CHECK (max_cache_mib >= 0),
        updated_ns INTEGER NOT NULL
    ) STRICT;
    ```

  * Concatenate `KERNEL_V7_DDL` into fresh-init DDL in `kernel_db.rs`. Execute `VACUUM INTO .pre-v7.bak` before `v6 -> v7` migration. Chain `v5 -> v6 -> v7`. Reject online downgrade. Update stale `"kernel v5 init failed: {e}"` in `kernel_db.rs`.
  * Leave `ResourceLeaseBroker::request_slot` unchanged for `LeaseOrigin::Local`. Add `SlotDecision { Granted(ResourceGrant), Denied, PreemptRequired { victims: Vec<ResourceGrant> } }` and `ResourceLeaseBroker::request_slot_or_preempt(&self, req: &ResourceRequest, origin: LeaseOrigin, now_ns: i64) -> Result<SlotDecision, KernelError>` with a default implementation that delegates to `request_slot`.
  * Override `request_slot_or_preempt` in `KernelStore` (`kernel_db.rs`). Write `origin` into `resource_grants.lease_origin`. Reject guest GPU leases on `<= 16 GiB` laptops when any local grant is `Active`. On GPU or budget collision, query victims with `WHERE lease_origin != 0 AND effective_priority = 0 AND state IN ('Active', 'Revoking')` and return `SlotDecision::PreemptRequired { victims }`. Leave `promote_aged_batch` unchanged (it already filters `effective_priority = 1`).
  * Add `AuditCategory::MeshEvent` in `srx-kernel/src/audit.rs`. Update `audit_category_name` and `parse_audit_category` in both `kernel_db.rs` and `audit_db.rs`. Keep `srx-audit.db` at `user_version = 1`. Record redacted JSON `{ event_kind, peer_short_id, lease_origin, transport_path, hold_reason, bytes_transferred, duration_ms }`.
  * Add top-level `[mesh]` `MeshConfig` in `srx-kernel/src/config.rs` alongside `BlobConfig` and `ProximityConfig`. Set defaults: `enabled = false`, `donor_profile = DonorProfile::Off`, `private_scope = MeshPrivateScope::LocalOnly`, `relay_transfer_cap_mib = 16`, `relay_daily_cap_mib = 256`, `probe_timeout_ms = 250`, `max_mesh_retries = 2`, `cooldown_secs = 60`. Enforce tighten-only merge rules so repo config cannot enable mesh, widen `private_scope`, or raise caps.
* **Why:** This schema fixes the `idx_resource_grants_single_heavy_gpu` deadlock, keeps `SIGKILL` out of `srx-store`, and avoids duplicate state or receipt tables.
* **Checkpoint:** `cargo test -p srx-proto -p srx-policy -p srx-kernel -p srx-store && cargo check -p srxd` passes.

### Workstream 2: `srx-mesh` Network Worker and Pure `FederatedDispatchRouter` Logic

#### 6. `crates/srx-collab/Cargo.toml` (`Modify`), `crates/srx-collab/src/iroh.rs` (`Modify`), `crates/srx-collab/src/bin/mesh.rs` (`Create`), and `crates/srx-collab/src/lib.rs` (`Modify`)

* **What:**
  * Add `compute-mesh = ["blob-iroh"]` and `[[bin]] name = "srx-mesh" path = "src/bin/mesh.rs" required-features = ["compute-mesh"]` in `crates/srx-collab/Cargo.toml`. Leave `crates/srx-collab/src/bin/blob.rs` untouched.
  * Add `IrohBlobNode::start_with_mesh(store_dir, mesh_handler, relay_mode)` in `iroh.rs`. Leave `IrohBlobNode::start(store_dir)` on `presets::Minimal`. Select `RelayMode::Disabled` under `LanVpnMesh` and `RelayMode::Custom(relay_map)` under `InternetRelay`.
  * Register `sharbh/mesh/1` alongside in-process `iroh_blobs::ALPN` inside `src/bin/mesh.rs`. Define the binary header (distinct from `WanFrame` `512 KiB` limit): `[magic: 4B "SRXM"][ver: u8 = 1][kind: u8][flags: u16][len: u32 BE][payload: len B]`.
  * Assign frame `kind` bytes: `0x00` `CapacityProbe`, `0x01` `TryReserve`, `0x02` `JobSubmit`, `0x03` `InferStream`, `0x04` `TrailerOrAbort`, `0x05` `Cancel`, and `0x06` `Heartbeat` (`5_000 ms` interval, `15_000 ms` TTL). Cap prompt payloads at `4 MiB` (`MAX_WORKER_PROMPT_BYTES`) and control or archive chunks at `16 MiB`.
  * Enforce caps on `SelfHostedIrohRelay` (`16 MiB` per transfer, `256 MiB` per UTC day) in `srx-mesh`. Persist `{ "utc_day": "YYYY-MM-DD", "bytes": u64 }` at `<data_dir>/mesh-relay-usage.json` and reset when `utc_day` changes. Support `--allow-relay-bulk` for a single transfer override.
  * Bridge `sharbh/mesh/1` frames over UDS RPC (`0x0B00..=0x0B0F`) to `srxd`. Flush and close each file descriptor for a staged blob before `srx-mesh` sends `CMD_MESH_VERIFY_STAGED_BLOB`.
  * Keep `srx-mesh` stopped under `AirgapLocal` or disabled config (`0 MiB additional RSS`).
* **Why:** This worker reuses the single host `iroh::Endpoint`, preserves `srx-blob` exit-before-verify, and isolates QUIC network code from `srxd` and `srx-remote`.

#### 7. `crates/srx-remote/src/dispatch.rs` (`Modify`), `crates/srx-remote/src/archive.rs` (`Create`), and `crates/srx-remote/src/lib.rs` (`Modify`)

* **What:**
  * Keep `crates/srx-remote/Cargo.toml` unchanged with zero `[features]` and zero `iroh`, `blake3`, or `srx-collab` dependencies.
  * Add `CapacityProbe` selection (`<= 16` peers, `250 ms` timeout) and `req.prefix_hash` tie-break to `FederatedDispatchRouter` in `dispatch.rs`.
  * Add rate limits per peer with a token bucket (`10 probes/s`, `4 reserves/s`) and a RAM pre-filter (`>= 1024 MiB` free headroom after allocation).
  * Verify `ToolchainCapabilityManifest` OS and arch parity before dispatch. Return `HoldReason::PlatformUnavailable` on mismatch.
  * Create `DeterministicTarArchive` in `archive.rs` with sorted PAX/ustar entries, `mtime = 0`, `uid/gid = 0`, and `TransferCaps` enforcement. Reject `..` traversal, absolute paths, symlinks, hardlinks, FIFOs, and device nodes.
  * Compute `cache_ledger` keys as `sha256(peer_pubkey || repo_id || toolchain_hash)` with `owner_marker = 'srx-compute-v1'`. Apply a `16 GiB` quota and LRU eviction at `90%`.
  * Specify two-phase Cargo setup for `srxd`: run `cargo fetch --locked` first, then run offline builds inside `Tier2OsSandbox`.
  * Reuse `LinearSecretMatcher` (`crates/srx-policy/src/secrets.rs`) to scrub `TeamPeer` `Verify` prompts and diffs from a clean `HEAD`. Block on secret match. Return `HoldReason::DirtyWorktree` on uncommitted edits or dirty submodules.
  * Enforce `max_mesh_retries = 2` and assemble `<= 256 B/hop` `MeshHopTrailer` payloads.
* **Why:** `srx-remote` stays a pure dispatch library, reuses `sha2`, `FederatedDispatchRouter`, and `cache_ledger`, and avoids cyclic dependencies.
* **Checkpoint:** `cargo test -p srx-collab --features compute-mesh && cargo test -p srx-remote && cargo tree -p srx-collab --no-default-features` passes (zero `iroh` in default tree).

### Workstream 3: `srx-llm` Offload, `srxd` Supervision, CLI, and `srx-kit` UI

#### 8. `crates/srx-llm/src/lib.rs` (`Modify`), `crates/srx-llm/src/guard.rs` (`Modify`), `crates/srx-llm/src/types.rs` (`Modify`), `crates/srx-llm/src/router.rs` (`Modify`), `crates/srx-llm/src/http.rs` (`Modify`), `crates/srx-llm/src/probe.rs` (`Modify`), and `crates/srx-llm/src/ipc.rs` (`Modify`)

* **What:**
  * Add `RuntimeClass::PersonalMeshSupervised` and `pub enum GrammarTier { JsonSchemaConstrained, JsonSchemaPostValidated }` in `types.rs`. Re-export both from `crates/srx-llm/src/lib.rs`.
  * Add `LlmError::AvailabilityHold { reason: HoldReason }` and `RouteDecision::AvailabilityHold { reason: HoldReason }`.
  * Update `AirgapLlmGate::check_remote_allowed(&self, intent: ModelIntent, class: Option<RuntimeClass>, scope: MeshPrivateScope) -> Result<(), LlmError>` (`guard.rs`) and `select_route(..., scope: MeshPrivateScope)` (`router.rs`). Permit `LocalPrivate` offload only when `scope == MeshPrivateScope::PersonalFleet` and `class == Some(RuntimeClass::PersonalMeshSupervised)`. Update all in-crate callers and unit tests.
  * Emit `RouteDecision::AvailabilityHold { reason: HoldReason::DonorPreempted }` (exit `75`, `exit_code = NULL`) on mid-stream preemption in `router.rs`. Prompt `[Retry on mesh] [Run on local <model>] [Cancel]`. Leave `LlmError::GrammarRejected` single-shot fail-closed unchanged.
  * Add `"name": "srx_structured_output"` and `"strict": true` inside `response_format.json_schema` in both match arms of `http.rs` (`LlamaServer` and OpenAI-compatible/`Proxy`).
  * Add static `engine_grammar_capability(EngineKind) -> GrammarTier` in `probe.rs` (no cold-load probes; keep `MAX_PROBE_BUDGET_MS = 150` HTTP GET only). Map `LlamaServer`, `Vllm`, `Sglang`, `MistralRs`, `LmStudio`, `DockerModelRunner`, and `Ktransformers` to `JsonSchemaConstrained`. Map `Ollama`, `MlxLm`, `Omlx`, `VllmMlx`, and `Proxy` to `JsonSchemaPostValidated` (single-shot `GrammarValidator::validate`).
  * Add `#[serde(default)] pub trace_ctx: Option<[u8; 24]>` to `LlmRequest` and `WorkerInferReq` (`types.rs`). Leave `WorkerRequest` enum shape unchanged and carry `EXT_TAG_TRACE_CTX` in `RpcEnvelope::ext_bytes` (`ipc.rs`).
  * Keep `TraceId` and assign a new child `SpanId` per hop. Emit W3C `traceparent` (`00-<trace_id>-<span_id>-01`) in `http.rs`. Strip untrusted `srx.policy_applied` headers and attributes at ingress (`CMP-18`).
  * Leave `local.rs` and `gguf_engine.rs` untouched (`gguf_engine.rs` already checks `cancel.is_cancelled()` per prefill chunk and decode step).
* **Why:** These edits enable donor `srx-llm` offload, prevent HTTP `400` errors and cold model loads, and preserve end-to-end trace context.

#### 9. `crates/srxd/Cargo.toml` (`Modify`), `crates/srxd/src/sup.rs` (`Modify`), `crates/srxd/src/lib.rs` (`Modify`), `crates/srxd/src/mesh.rs` (`Create`), `crates/srx/src/main.rs` (`Modify`), `crates/srx/src/orca_cli.rs` (`Modify`), `crates/srx/src/client.rs` (`Modify`), `crates/srx/src/mesh.rs` (`Create`), `crates/srx/src/diag.rs` (`Modify`), `crates/srx-kit/src/lib.rs` (`Modify`), and `crates/srx-kit/src/mesh.rs` (`Create`)

* **What:**
  * Add `srx-remote.workspace = true` to `crates/srxd/Cargo.toml` (`srx-collab` remains `default-features = false`).
  * Implement `srx-mesh` supervision in `crates/srxd/src/sup.rs` and `crates/srxd/src/mesh.rs`. Stop `srx-mesh` under `AirgapLocal`.
  * Call `srx-remote::FederatedDispatchRouter` from `srxd/src/mesh.rs`. Run donor builds inside `Tier2OsSandbox` on `NativeCowStrategyBackend` / `clone_worktree_cow` worktrees. Spawn a standard `srx-llm-local` process per guest lease and record its OS `pid` in `resource_grants.pid`.
  * Handle `SlotDecision::PreemptRequired { victims }` in `srxd/src/sup.rs` and `lib.rs`. Send `SIGKILL` to each victim `pid`. Wait up to `500 ms` with `waitpid`, `kqueue`, or `pidfd`. Mark the row `'Released'`. Retry local admission. Keep the `60 s` monotonic plus wall-clock cooldown in `srxd` RAM.
  * Atomically rename each staged blob out of the writable directory of `srx-mesh` before `BLAKE3` verification inside `srxd`.
  * Check donor battery, thermal, and memory pressure with safe Rust under `#![forbid(unsafe_code)]`. Read `/proc/pressure/memory` and `/sys/class/power_supply` on Linux. On macOS, reuse `srx-sys::{SystemMemoryProbe, MemoryPressureProbe, total_memory_bytes}` and out-of-process `pmset -g batt`.
  * Extend `PairAction` in `crates/srx/src/orca_cli.rs` with `--trust personal|team` and `--capabilities compute,infer`. Send trust updates via `MeshPeerTrustUpdateReq` on `CMD_MESH_UPDATE_PEER_TRUST` (`0x0B0E`).
  * Add `srx mesh` subcommands in `crates/srx/src/mesh.rs` and register them in `crates/srx/src/main.rs`:
    * `setup`, `enable`, `disable`, `status [--json]`, `pause --for <duration>` (for example `2h`), `evict [--peer <id>]`, `explain <job_id>`, and `diag <trace_id> [--allow-relay-bulk]`.
  * Define JSON views in `crates/srx/src/mesh.rs`: `MeshStatusView { enabled: bool, donor_profile: DonorProfile, paused_until_ns: Option<i64>, relay_utc_day: String, relay_bytes_today: u64, active_leases: usize, paired_peers: usize }` and `MeshExplainView { job_id: String, trace_id: String, hops: Vec<MeshHopTrailer>, hold_reason: Option<HoldReason> }`. Reuse redaction helpers in `crates/srx/src/diag.rs` without format edits to `DiagBundleV1`.
  * Define `MeshPeerBadge { peer_short_id: String, trust_tier: MeshTrustTier, online: bool, active_device: Option<String> }`, `MeshBannerState { enabled: bool, paused_until_ns: Option<i64>, hold_reason: Option<HoldReason>, peers: Vec<MeshPeerBadge> }`, and `MeshUiIntent` (`EnableMesh`, `PauseDonor { duration_secs }`, `RetryOnMesh`, `RunLocalFallback`, `CancelHold`) in `crates/srx-kit/src/mesh.rs`. Re-export them from `crates/srx-kit/src/lib.rs`.
* **Why:** Process supervision stays in `srxd`, `srx-kit` stays free of `iroh`, and `Prangri` and `srx-ui` receive typed UI payloads.
* **Checkpoint:** `cargo check -p srxd -p srx -p srx-llm -p srx-kit -p srx-ui && cargo tree -p srxd && cargo tree -p srx-ui` passes (zero `iroh`, `iroh-blobs`, `rustls`).

### Workstream 4: Named Integration Tests, ADR, Specs, and Freeze Ledger

#### 10. Named Integration Test Suites (`Create`)

* `crates/srx-policy/tests/mesh_cedar.rs`:
  * Assert `inv-3` denies taint without `DeclassificationReceipt`.
  * Assert `inv-4` denies untrusted read consumption.
  * Assert `inv-5a` and `inv-15a` deny mesh actions under `AirgapLocal`.
  * Assert `inv-9-plan-explore-readonly` denies `Agent` actions in `Plan` and `Explore` modes.
  * Assert `inv-15b` denies `TeamPeer` for `Tier2OsSandbox` and permits `Tier1MicroVm`.
  * Assert `inv-15c` enforces the `LocalPrivate` opt-in gate.
  * Assert `inv-15d` denies `Observer`, `KioskViewer`, and false capability flags.
  * Assert `inv-15e` denies revoked or unverified peer resources.
  * Assert `inv-11d` denies `Srx::Plugin` actions on stale CRL state.
* `crates/srx-store/tests/mesh_broker_v7.rs`:
  * Assert `v5 -> v6 -> v7` and `v6 -> v7` migrations create `.pre-v7.bak`.
  * Assert fresh init reaches `user_version = 7` with `65` tables.
  * Assert online downgrade fails.
  * Assert `mesh_peer_trust` rejects `15`-byte `device_id` and enforces `ON DELETE RESTRICT`.
  * Assert `request_slot_or_preempt` returns `PreemptRequired { victims }` on GPU collision without `SIGKILL`.
  * Assert `promote_aged_batch` leaves `BackgroundIo (0)` unpromoted.
* `crates/srx-collab/tests/mesh_iroh_mux.rs`:
  * Assert `srx-mesh` serves `iroh_blobs::ALPN` and `sharbh/mesh/1` on one `iroh::Endpoint` while `srx-blob` stays unchanged.
  * Reject `4 MiB + 1 B` prompt frames and `16 MiB + 1 B` control frames.
  * Release donor leases on `Cancel` or `15 s` missed heartbeat.
  * Enforce `RelayMode::Disabled` under `LanVpnMesh`.
  * Block `16 MiB + 1 B` and `256 MiB + 1 B` UTC-day relay transfers; allow UTC rollover and `--allow-relay-bulk`.
  * Confirm `0 MiB additional RSS` under `AirgapLocal`.
* `crates/srx-remote/tests/mesh_dispatch.rs`:
  * Assert `250 ms` `CapacityProbe` probes reach up to `16` peers with `req.prefix_hash` tie-break.
  * Assert token-bucket rate limits reject floods.
  * Assert `PlatformUnavailable` on OS or arch mismatch.
  * Assert reproducible `DeterministicTarArchive` hash and traversal/symlink rejection.
  * Assert `TransferCaps` overflow denial.
  * Assert `cache_ledger` uses `owner_marker = 'srx-compute-v1'` and evicts LRU above `90%` of `16 GiB`.
  * Assert `LinearSecretMatcher` blocks on match and dirty roots return `HoldReason::DirtyWorktree`.
  * Assert `max_mesh_retries = 2` and `<= 256 B/hop` `MeshHopTrailer` size.
* `crates/srx-llm/tests/mesh_infer.rs`:
  * Deny `LocalPrivate` under `local-only`. Permit `LocalPrivate` under `PersonalMeshSupervised` and `personal-fleet`.
  * Assert `AvailabilityHold` (`HoldReason::DonorPreempted`, exit `75`).
  * Assert `"name": "srx_structured_output"` and `"strict": true` in both `http.rs` arms.
  * Assert static lookup table for all `12` `EngineKind` variants plus single-shot `GrammarValidator::validate`.
  * Assert `EXT_TAG_TRACE_CTX` converts to `traceparent` (`01` flags, fresh `SpanId`).
  * Assert `CMP-18` removes `srx.policy_applied`.
* `crates/srxd/tests/handshake_caps.rs`:
  * Assert `DaemonRuntime::handshake` returns `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()`.
  * Assert `decode_ext_tlv` rejects unknown `EXT_TLV_MUST_UNDERSTAND` tags.
  * Assert `srxd` sends `SIGKILL`, waits `<= 500 ms`, sets `'Released'`, retries, and starts a `60 s` cooldown.
* `crates/srx/tests/mesh_cli.rs`:
  * Assert `CUJ 1`–`CUJ 4`, `srx pair --trust personal|team --capabilities compute,infer`, and all `srx mesh` subcommands.

#### 11. Docs, ADR, Specs, and Freeze Ledger (`Create` / `Modify`)

* `design/mesh.md` and `design/README.md` (`Modify`): Keep the proposed design and index entry aligned.
* `adr/0022-mesh.md` (`Create`, after `adr/0021-morph.md` lands) and `adr/README.md` (`Modify`): Record `ADR-0011` and `ADR-0016` amendments, `srx-mesh`, and the zero-cycle crate graph. Also record the `v7` schema, preemption outside `srx-store`, and `handshake` fix.
* `specs/compute.md` (`Modify`): Update `HoldReason` (`HOLD_EXIT_CODE: i32 = 75`), `TransferCaps`, and `MeshPeer` contracts.
* `specs/collab.md` (`Modify`): Update `sharbh/mesh/1` frame format and persistent `srx-mesh` lifecycle.
* `specs/proto.md` (`Modify`): Update `CapFlags`, `EXT_TAG_MESH_JOB_CTX`, `0x0B00..=0x0B0F`, and `WORKER_ID_MESH_NET_BYTES`.
* `specs/kernel.md` (`Modify`): Update `v7` schema, `request_slot_or_preempt`, and `AuditCategory::MeshEvent`.
* `features/freeze.md` (`Modify`): Append `FF-208..=FF-212`. `features/ledger.yaml` tracks dossier and wishlist items via `srx-track` only. [ADR-0022](../adr/0022-mesh.md) is accepted in `adr/0022-mesh.md`.

### Phase 1.5 and Phase 2 Status (Implemented Core vs. Gated Runtime)

* **Phase 1.5 implemented:** `SpecDraftVerify = 0x07` (`64 KiB` cap), tokenizer-digest admission, RTT break-even checks, integer-bps rejection sampling, and stateless token-frontier failover replay live in `srx-proto`, `srx-collab`, and `srx-llm`. Live runtime adds `srx-llm serve-verify`, `srx-llm spec-plan` (with header-only `gguf_header_tokenizer_sha256`), `srx-llm spec-run` (with repeatable `--spec-sock` automatic mid-stream failover), `srx-mesh --spec-sock` and `--spec-proxy`, `srx mesh enable --spec-sock` supervision forwarding, `SpecBridgeMeshFrameHandler`, `sharbh/mesh/1` QUIC verification soak, and `cargo xtask mesh gate`.
* **Phase 2 core implemented:** `CapFlags::PIPELINE_INFER_V1` (`1 << 25`), `Cedar` `inv-15f` (`Srx::InferenceShard`, `ServeInferenceShard`), Thunderbolt link-local SSRF gate (`srx-sandbox`), `HashSeq` layer shard maps (`srx-collab::swarm`), persistent `mesh_node.key` identity (`srx-collab::iroh`), `SRXT` `32 MiB` 3-ALPN mux (`sharbh/tensor/1`), `--tensor-sock` worker bridge (`StageWorkerBridgeTensorFrameHandler`), repeatable `--tensor-proxy <sock>=<peer_addr_file>` multi-stage UDS-to-QUIC proxy (`srx-mesh`, `--print-endpoint-id`), `srx mesh enable --enable-tensor --tensor-sock <path>` supervision forwarding, `srx-llm serve-stage`, `srx-llm pipe-plan` (capacity-weighted fleet stage planner), `srx-llm pipe-run` (Ring topology `--ring`, Stage-0 `project_wire_activation_to_logits`, 1-token final-stage hidden return, `--prompt` embedded GGUF tokenizer decoding, and Stage-0 `llguidance` `--grammar` constrained decoding with forced-token remote hop skipping), `cargo xtask mesh soak` (3-stage, 6-process Ring multi-prompt and constrained-JSON loopback QUIC soak), `GqaStage` and `GqaStageSession` UDS server (`bind_stage_session_uds`, `serve_stage_session_listener`, `serve_stage_session_uds`) with sparse MoE routing (`qwen3moe`, `qwen2moe`, `llama`/`mistral` MoE), `FinalLogits` wire codec, `24 B` `HeadroomHint` cache, `TentativeHold` gang coordinator, wired PP planner, and group-wise `i8` 3D activation quantization.
* **Still gated:** multi-host hardware soak orchestration across wired `--dedicated` `PersonalFleet` machines, and `TeamPeer` compute behind `SandboxTier::Tier1MicroVm`.

---

### Verification Plan

* **Crate dependency boundaries and license checks:**
  * `cargo tree -p srxd` (confirm zero `iroh`, `iroh-blobs`, `rustls`, `candle`)
  * `cargo tree -p srx-ui` (confirm zero `iroh`, `srx-collab` (`compute-mesh` feature), `rustls`)
  * `cargo tree -p srx-llm --no-default-features`
  * `cargo tree -p srx-collab --no-default-features` (confirm zero `iroh`)
  * `cargo deny check`
  * `cargo deny check --manifest-path crates/srx-collab/Cargo.toml --all-features`
* **Unit and integration tests:**
  * `cargo test -p srx-policy --test mesh_cedar`
  * `cargo test -p srx-store --test mesh_broker_v7`
  * `cargo test -p srx-collab --features compute-mesh --test mesh_iroh_mux`
  * `cargo test -p srx-remote --test mesh_dispatch`
  * `cargo test -p srx-llm --features local-infer --test mesh_infer`
  * `cargo test -p srxd --test handshake_caps`
  * `cargo test -p srx --test mesh_cli`
  * `cargo xtask mesh gate`
  * `cargo xtask mesh soak`
* **Docs, tracker, and workspace checks:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask design check --strict`
  * `cargo xtask research check`
  * `cargo xtask track check`
  * `cargo xtask validate`

---

### Physical Multi-Host LAN and Thunderbolt Soak Runbook

Use this procedure to validate Phase 1.5 and Phase 2 across physical `PersonalFleet` machines.

#### Prerequisites

* Use two or more `--dedicated` `PersonalFleet` hosts on a wired LAN or Thunderbolt link.
* Confirm measured link RTT is `<= 2 ms` and bandwidth is `>= 5 Gbps`.
* Stage identical GGUF model files (same SHA-256 digest) on all hosts.
* Print each host's persistent `mesh_node.key` identity with `srx-mesh --print-endpoint-id --store-dir <dir>`.

#### Procedure

1. Plan pipeline shards on the coordinator:
   `srx-llm pipe-plan --gguf <model.gguf> --node coord:<mib>:metal --node d1:<mib>:metal --node d2:<mib>:cpu --ctx 4096 --kv-quant q8_0 --json`
2. Plan speculative decoding with fallback verifiers on the coordinator:
   `srx-llm spec-plan --draft-gguf <draft.gguf> --target-gguf <target.gguf> --verifier d1:metal --verifier d2:cpu --rtt-ms <ms> --json`
3. Start each donor stage worker (`serve-stage`) or verifier worker (`serve-verify`) using the emitted `serve_stage_argv` or `serve_verify_argv`.
4. Start each donor `srx-mesh` worker with `--egress lan-vpn-mesh`, `--allow-peer <coord-endpoint-id>`, and `--enable-tensor --tensor-sock <sock>` or `--spec-sock <sock>`.
5. Save each donor startup line's `endpoint_addr` JSON object to `<state_dir>/<donor>/endpoint_addr.json` on the coordinator.
6. Start the coordinator `srx-mesh` worker using `--allow-peer` and repeatable `--tensor-proxy` or `--spec-proxy` flags from the plan.
7. Run the Ring pipeline verification check:
   `srx-llm pipe-run --gguf <model.gguf> --stage-spec <start:end:proxy>... --prompt "<text>" --steps 8 --ring --verify-full --json`
8. Run the speculative decoding check and confirm greedy parity:
   `srx-llm spec-run --draft-gguf <draft.gguf> --spec-sock <p1> --spec-sock <p2> --prompt "<text>" --steps 8 --draft-len 3 --greedy --verify-gguf <target.gguf> --json`
9. Stop Donor 1's `serve-verify` process while Donor 1 `srx-mesh` stays active, then repeat Step 8 to verify automatic failover.
10. Stop all `srx-mesh`, `serve-stage`, and `serve-verify` workers, and remove temporary sockets under `<sock_dir>`.

#### Pass Criteria

* `pipe-run` and `spec-run` report `verified_full_match: true` on every prompt.
* The failover run reports `failover_count: 1` and identical `emitted_tokens` as the baseline run.
* `srx-mesh` keeps active CPU under `5%` of logical cores and idle RSS under `40 MiB`.
* Disabled hosts run zero `srx-mesh` processes (`0 MiB` idle RSS).
