# Feature Spec: Local LLMs, Routed Remote Compute, and Cluster Burst

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx-llm`, `srx-remote`, `srx-cluster`, `srx-telemetry`
* **ADRs:** [ADR-0006](../adr/0006-transport.md)
* **References:** [Feature Matrix](./matrix.md) | [Auth Rotation](./auth.md) | [Defaults](./defaults.md) | [ADR-0006](../adr/0006-transport.md)

Sharbh runs local-first on a 16 GB laptop. It routes heavy multi-arch work over SSH or TTL-capped cloud VMs, and bursts to CNCF clusters on demand.

---

## 1. Three-Tier Compute Fabric

```mermaid
flowchart TD
    Cmd["Heavy Command or DAG Step (build, container, test, eval, gpu, dev)"] --> Resolve["Route Resolver (CLI, Env, Session, User, Committed HEAD, Local)"]
    Resolve --> Local["Local Host (Zero Config Default, srx-llm + srx-sandbox)"]
    Resolve --> Remote["srx-remote (SSH Boxes, TTL Cloud VMs, Multi-Arch Pools)"]
    Resolve --> K8s["Lazy srx-cluster (K8s Pods, Argo/Tekton, Zero Default Dep Tax)"]
    Remote --> Audit["srx-audit.db Receipts + Per-Target Cache Ledger"]
    K8s --> Audit
```

---

## 2. Local LLM Inference and Constrained Decoding (`srx-llm`)

* **Unified transport:** Wrap `opencode-ai` (`MIT`, MSRV `1.88.0`, 38 providers, `rustls`, `tear-pbt`) behind `LlmTransport` with `.no_auth()` pointing at the host credential proxy (per [ADR-0006](../adr/0006-transport.md)).
* **Local engines:** Support `mistral.rs` natively and optional external `llama-server`, `mlx-lm`, or `Exo` pools for airgapped and privacy-sensitive tasks.
* **Constrained decoding:** Apply `llguidance` grammars so local smaller models emit valid tool JSON, patch edits, and structured review envelopes reliably.
* **VRAM lease lifecycle:** Track GPU VRAM and Apple unified memory inside the Resource Lease Broker. Issue a 5 s soft unload ack before force-killing idle model workers.
* **Offline cost catalog:** Cache `models.dev` (`MIT`) locally to supply accurate context windows and pricing for the 5 SQLite breakers.
* **Local telemetry:** Write rotating local JSONL queried by embedded `duckdb`. Export opt-in `OTLP` GenAI spans (`gen_ai.*`) only when configured.
* **Distillation hooks:** Support local trace export (redacted via egress scrubber) for optional on-device router and LoRA tuning jobs.

---

## 3. Routed Remote Compute (`srx compute` and `srx-remote`)

Sharbh builds a clean-room, pure-Rust remote compute router from first principles. It copies zero code, prompts, or schemas from incompatible or unlicensed repositories.

* **Zero-config local default:** Route every class (`build`, `container`, `test`, `eval`, `gpu`, `dev`) to `local` when no route exists. Never launch paid cloud instances automatically without explicit operator caps.
* **Native-platform routing and matrix splits:** Match each platform (`linux/arm64`, `linux/amd64`, `darwin/arm64`, `windows/amd64`) to a native target. Refuse silent emulation and split multi-arch jobs across native legs.
* **Five target kinds and pools:** Support `local`, `ssh` (pinned keys), `k8s` (`srx-cluster`), eval runners, and TTL cloud VMs (`ec2`, `gce`, `azure`). Cloud VMs enforce spend caps and an orphan reaper. Combine targets into pools (`@arm + @amd`) with per-slot affinity, spillover, and jittered backoff.
* **Fail-closed precedence and committed-HEAD policy:** Resolve routes in order: CLI flag, env, session bind, user project, user global, committed `HEAD`, `local`. Read shared repo targets strictly from Git `HEAD`. Keep personal `@targets` in `0600` `~/.config/srx/compute.toml` with tighten-only overrides.
* **Isolated connection opener:** Open pinned private SSH control sockets inside a credential opener (`SSH_AUTH_SOCK` or OS keyring) before worker launch. Pass zero SSH agent sockets or host API keys to data workers.
* **Bounded transfers and disk streaming:** Enforce upload and download MiB and entry caps to stop archive bombs. Stream large logs and artifacts straight to disk so `srxd` stays under `50 MB`.
* **Provenance receipts, cache ledger, and fault split:** Record target, platform, digests, duration, and active-span buckets (`llm`, `remote_compute`, `queue`, `human_wait`) in `srx-audit.db`. Track remote caches per target so prunes delete only Sharbh artifacts. Classify transport loss or fetch expiry as typed availability holds, not fake test failures.
* **Operator CLI and six-surface visibility:** Ship `srx compute status` (offline), `probe`, `up`/`down`, `connect`/`disconnect`, and `run --class <c> --platform <p> -- <cmd>`. Show live slots and cost telemetry across CLI, GUI, Web, Mobile, Tablet, and TV.

---

## 4. Zero-K8s-Tax Cluster Burst (`srx-cluster`)

* **Offline footprint:** Do not spawn `srx-cluster` (`<50 MB` idle budget) in local-only mode.
* **Compile-time isolation wall:** CI checks `cargo tree --no-default-features` and `--all-features` on `srxd`, `srx-kernel`, `srx-proto`, and `srx-vcs`. Zero `kube`, `k8s-openapi`, `async-nats`, or `spiffe` crates may appear.
* **Nine local-default traits (opaque IDs, zero `PathBuf` or K8s types):**
  1. `Principal` (local peer creds and tokens; `SPIFFE` SVID in cluster).
  2. `SandboxProvider` (fail closed on platform mismatch; never burst Xcode/Metal builds to Linux pods).
  3. `LocalIpcTransport` (ordered FD-passing UDS).
  4. `ClusterEventBus` (`async-nats` JetStream with `idempotency_key` and lease fencing).
  5. `WorkflowRunner` (SQLite WAL DAG locally; `Argo` or `Tekton` remotely).
  6. `PolicyEngine` (in-process `cedar-policy` locally; optional `OPA` overlay).
  7. `ArtifactSigner` (offline Ed25519 and `sigstore` bundles; opt-in keyless Fulcio/Rekor/TUF).
  8. `DbBranchProvider` (SQLite snapshot, `Dolt`, or `Neon`).
  9. `TelemetrySink` (local JSONL + `duckdb`; opt-in `OTLP`).
* **One-way GitOps export:** Compile `.srx/` plus Git one-way into read-only `kagent` CRDs.
* **Offline state machine:** Operate cleanly in `Local-Full`, `Degraded-Queued`, or `Blocked-Requires-Network`.

---

## 5. Trade-offs and Mitigations

* **Platform burst mismatches:** Descriptor checks in `SandboxProvider` refuse cross-OS bursts (for example macOS Metal suites targeting Linux nodes).
* **Telemetry schema drift:** Map typed internal `AdeSpanEvent` values onto explicit `KeyValue` strings pinned to `semconv-genai-dev`.

---

## 6. Verification Targets

* Enforce the `cargo tree` K8s-crate wall on every pull request in CI.
* Verify `srx-llm` honors the 5 s soft unload ack before reclamation under memory pressure.
* Supply a dirty shared compute file and verify committed-HEAD refusal plus zero `SSH_AUTH_SOCK` inside data-worker environments.
* Run a dual-arch matrix step across `@arm` and `@amd` targets and verify native execution, TTL limits, and spend caps.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`2211.17192`](https://arxiv.org/abs/2211.17192) | `adopt` | [decoding](../research/decoding.md) | Speculative decoding accelerates local inference without output distribution drift. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | `adopt` | [decoding](../research/decoding.md) | `Cerberus` gates parallel decoding by entropy to avoid wasted compute on hard steps. |
| [`2305.14314`](https://arxiv.org/abs/2305.14314) | `adopt` | [decoding](../research/decoding.md) | `QLoRA` bounds 4-bit adapter memory for high-VRAM compute targets. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker microVMs isolate ephemeral remote compute jobs cleanly. |
