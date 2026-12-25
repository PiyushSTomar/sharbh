# Flyte

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [flyteorg/flyte](https://github.com/flyteorg/flyte) *(`flyte.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** + **Python** + **Rust** + **TypeScript** distributed orchestration platform (`actions/`, `app/`, `cache_service/`, `charts/`, `dataproxy/`, `docker/`, `docs/`, `events/`, `executor/`, `flytecopilot/`, `flyteidl2/`, `flyteplugins/`, `flytestdlib/`, `gen/`, `manager/`, `monitoring/`, `runs/`, `secret/`, `go.mod`, `buf.yaml`, `buf.gen.rust.yaml`, `buf.gen.go.yaml`, `buf.gen.python.yaml`, `buf.gen.ts.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Flyte** (`flyteorg/flyte`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `flyteorg/flyte` | SPDX `Apache-2.0` | release `v2.0.60` | stars `7,816` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Build/control CLIs via `go.Makefile`, `Makefile`, `scripts/`, and companion SDK CLIs. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Kubernetes-backed orchestration control plane. |
| **IDE** | Partial | Ships polyglot Protobuf codegen (`buf.gen.rust.yaml`, `buf.gen.go.yaml`, `buf.gen.python.yaml`, `buf.gen.ts.yaml`). |
| **Web** | Partial | Ships `app/` and monitoring dashboards deployed alongside the control plane. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `lyft/flyte` redirects on GitHub to `flyteorg/flyte`.
* **Verified repository scale:** `7,816` stars, `932` forks, and `259` open issues on `flyteorg/flyte`.
* **Flyte v2 monorepo shape:** Targets type-safe orchestration of agents, ML pipelines, and real-time inference on Kubernetes with Rust, Go, Python, and TS proto generation (`buf.gen.rust.yaml`).
* **Rapid release cadence:** Shipped `v2.0.58` (`2026-11-30`), `v2.0.59` (`2026-12-08`), and `v2.0.60` (`2026-12-18`).

---

## Core Concepts and Technical Mechanisms

* **Action & run execution (`actions/`, `runs/`, `executor/`):** Schedules distributed agent steps, ML tasks, and inference workloads on Kubernetes pods.
* **Control-plane manager (`manager/`, `events/`):** Tracks workflow state transitions, event dispatch, and durable run metadata.
* **Type-safe IDL v2 (`flyteidl2/`, `buf.yaml`, `buf.lock`, `gen/`):** Generates strongly typed bindings across Go, Python, Rust, and TypeScript (`buf.gen.*.yaml`).
* **Data proxy (`dataproxy/`):** Issues presigned object-storage URLs for task input/output artifacts without handing raw bucket keys to clients.
* **Secret service (`secret/`):** Manages Kubernetes and external secret mounts injected into worker containers.
* **Sidecar copilot (`flytecopilot/`):** Streams task inputs and outputs between object storage and containers without modifying user images.
* **Memoization & caching (`cache_service/`):** Deduplicates deterministic task outputs across repeated runs to save GPU and compute cost.
* **Plugins & stdlib (`flyteplugins/`, `flytestdlib/`):** Integrates external compute engines, storage layers, telemetry, and config loaders.
* **Observability (`monitoring/`, `app/`):** Exposes operational metrics and web management interfaces.
* **Deployment charts (`charts/`, `docker/`, `gen.Dockerfile`):** Packages Helm deployments, images, and code-generation containers.
* **Why Sharbh uses it as Interop:** Sharbh keeps Kubernetes workflow planes outside `srxd`; it dispatches Flyte v2 runs via `srx-exec` / `srx-mcp` with scoped secrets from `srx-vault` and immutable container image digests verified by `srx-verify` (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / srx-exec"] --> Mgr["manager + runs (Go v2)"]
    Mgr --> IDL["flyteidl2 (Rust / Go / Py / TS)"]
    Mgr --> Exec["executor + flytecopilot (K8s)"]
    Exec --> Data["dataproxy Presigned URLs"]
    Vault["srx-vault Scoped Creds"] --> Secret["secret/ Service"]
    Secret --> Exec
```

---

## Release Notes and Feature Evolution

* **`v2.0.60` (`2026-12-18`, pushed `2026-12-24`, `7,816` stars, `Apache-2.0`):** Latest patch release in the Flyte v2 series.
* **Preceding tags:** `v2.0.59` (`2026-12-08`) and `v2.0.58` (`2026-11-30`) demonstrate rapid roughly weekly shipping cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Proto & build config:** `buf.yaml`, `buf.lock`, `buf.gen.rust.yaml`, `buf.gen.go.yaml`, `buf.gen.python.yaml`, `buf.gen.ts.yaml`, `go.mod`, and `go.Makefile`.
* **Cluster manifests:** `charts/`, `docker/`, `boilerplate/`, and `secret/`.
* **Trust scope:** Enforce immutable image digests on Kubernetes executors and scope `dataproxy/` presigned URL TTLs tightly.
* **Keybindings:** Browser navigation inside `app/` only.

---

## Developer Workflow Analysis

1. **Define typed tasks:** Author workflows against `flyteidl2/` bindings (Python, Rust, Go, or TypeScript).
2. **Pin container digests:** Enforce immutable OCI image digests before scheduling runs on Kubernetes `executor/`.
3. **Scope data & secrets:** Limit `dataproxy/` presigned URL lifetimes and broker secrets from `srx-vault` into `secret/`.
4. **Dispatch from Sharbh:** Trigger and inspect runs via `srx-exec` / `srx-mcp` gated by `srx-policy` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,816` stars, `932` forks, and `259` open issues on `flyteorg/flyte` (`Apache-2.0`).
* **Scheduler latency, cache hit rate, and pod RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `flyteorg/flyte` GitHub repository endpoint as of `2026-12-26`.
* **`dataproxy/` & `secret/` blast radius:** Overbroad presigned URL TTLs or leaky secret mounts expose artifacts and cloud keys to compromised worker pods.
* **Sidecar & image supply chain:** `flytecopilot/` sidecars and mutable container tags increase risk if executors pull unverified images.
* **User pain points:** Kubernetes-only control plane complexity, rapid `v2.0.x` weekly patch churn, and operational tuning of `cache_service/` and `dataproxy/`.

---

## Architectural Trade-offs and Limitations

* **Type-safe polyglot K8s orchestration vs. cluster weight:** First-class `flyteidl2/` bindings (including Rust) and `cache_service/` suit large ML teams, yet require a full Kubernetes control plane.
* **External orchestrator:** Sharbh keeps Flyte strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` v2 platform (`7,816` stars, `v2.0.60`) with Rust/Go/Py/TS IDL bindings. | Kubernetes-heavy deployment footprint and fast weekly `v2.0.x` patch churn. |
| Built-in `cache_service/`, `dataproxy/`, and `flytecopilot/` abstractions. | Secret mounts, presigned URLs, and image tags demand disciplined cluster security. |

| Opportunities | Threats |
| :--- | :--- |
| Native Rust proto bindings (`buf.gen.rust.yaml`) ease clean `srx-mcp` integration. | `Kestra`, `Temporal`, `Airflow`, and `Metaflow` overlap on workflow orchestration. |
| Explicit agent-orchestration focus aligns with enterprise multi-step AI pipelines. | Rapid v2 architecture churn can create upgrade fatigue for conservative teams. |

* **Strategic takeaway:** Keep Flyte v2 as an external `Interop` Kubernetes orchestrator dispatched via `srx-exec`, enforcing immutable image digests, short-lived `dataproxy/` URLs, and `srx-vault` secret scoping.

---

## Competitive Positioning and TCO

| Dimension | Flyte (`v2.0.60`) | Kestra (`v2.1.2`) | Metaflow (`2.19.41`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Type-safe K8s ML/agent DAGs | YAML event-driven flows | Python ML FlowSpec DAGs | Multi-surface Rust ADE |
| Runtime | Go + K8s + polyglot IDL | Java | Python + R | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for Kubernetes clusters, object storage, database metadata, and optional Union.ai managed tiers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML platform engineer:** Wants type-safe distributed workflows with caching (`cache_service/`) and Kubernetes scaling.
* **Agent developer:** Wants polyglot Python, Rust, Go, or TypeScript task contracts via `flyteidl2/`.
* **Security operator:** Wants short-lived `dataproxy/` URLs, scoped `secret/` mounts, and immutable image digests.
* **Switching costs and lock-in:** Low for container logic; moderate for `flyteidl2/` contracts, Helm wiring, and cached artifact histories.

---

## STRIDE Threat Model

| Category | Risk in Flyte (`v2.0.60`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen presigned URLs from `dataproxy/` | Enforce short URL TTLs and private network ACLs |
| **Tampering** | Mutable image tags run unverified worker code | Verify immutable OCI digests in `srx-verify` |
| **Repudiation** | Unattributed remote workflow launches | Log `srx-exec` / MCP triggers in `srx-telemetry` |
| **Information Disclosure** | Overbroad `secret/` mounts inside task pods | Inject minimal per-task secrets via `srx-vault` |
| **Denial of Service** | Unbounded parallel `actions/` exhaust GPU quotas | Enforce namespace quotas and `srx-policy` caps |
| **Elevation of Privilege** | Privileged `flytecopilot/` sidecar or pod RBAC | Restrict pod security standards and RBAC roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Compromised mutable worker container image | Critical | Low | Cluster secret/data exposure | Digest admission check | Pin immutable SHA256 digests; rotate secrets |
| Overbroad `secret/` mount leak | High | Medium | Cross-service credential theft | RBAC/secret audit | Scope secrets per task via `srx-vault` |
| Long-lived `dataproxy/` URL leakage | Medium | Medium | Unauthorized artifact read | URL TTL config check | Lower TTLs and restrict bucket access |
| Weekly `v2.0.x` upgrade regression | Medium | Medium | Failed run scheduling | Staging smoke test | Pin tested release and roll back via Helm |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML/AI platform teams running reproducible Python and multi-language pipelines on Kubernetes. |
| **Positioning & Messaging** | Markets "Type-safe, distributed orchestration of agents, ML pipelines, and real-time inference" (`flyte.org`). |
| **Distribution & Acquisition Channels** | Distributed via `flyteorg/flyte` (`7,816` stars), Helm charts, PyPI, and Union.ai cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Union.ai managed platform pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Open-source K8s orchestration pulls scaling teams into managed Union.ai offerings. |
| **Ecosystem, Partnerships & Moats** | Lyft heritage (`lyft/flyte`), `flyteidl2/` polyglot codegen, and strong `cache_service/` story. |
| **Retention, Expansion & Risks** | Typed contracts and cache histories retain orgs; `Temporal`, `Kestra`, and `Ray` compete actively. |

### Sharbh Counter-GTM Playbook

* **Local-first Rust DAGs:** Keep local multi-agent orchestration inside `srx-flow` without requiring Kubernetes (`ADR-0008`).
* **Digest-verified dispatch:** Enforce immutable image digests before `srx-exec` triggers remote Flyte tasks.
* **Least-privilege secret mounts:** Broker task credentials via `srx-vault` instead of cluster-wide shared secrets.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Flyte Effective Today

* Offers a modern `Apache-2.0` Kubernetes orchestrator (`7,816` stars, `v2.0.60`) with `flyteidl2/` bindings across Python, Go, Rust, and TypeScript plus `cache_service/` and `dataproxy/`.

### 2. How Sharbh Outperforms or Uses It

* **Typed interop consumer:** Dispatches Flyte v2 runs via `srx-exec` / `srx-mcp` using `buf.gen.rust.yaml` IDL contracts and `srx-vault` secret brokering (`ADR-0008`).
* **Supply-chain checks:** Enforces immutable container image digests and short `dataproxy/` TTLs inside `srx-verify`.
* **Zero K8s runtime in `srxd`:** Keeps Sharbh's local ADE fast and pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a Kubernetes cluster for developer-local agent orchestration.
* Allowing mutable container image tags inside production task specs.
* Distributing long-lived presigned storage URLs or overbroad pod secret mounts.

---

## Primary Sources

* [flyteorg/flyte Repository (Apache-2.0)](https://github.com/flyteorg/flyte)
* [Flyte Official Site](https://flyte.org)
* [Flyte `v2.0.60` Release Notes](https://github.com/flyteorg/flyte/releases/tag/v2.0.60)
* [Flyte `buf.gen.rust.yaml` Config](https://github.com/flyteorg/flyte/blob/main/buf.gen.rust.yaml)

---

## Cross-References

* [KServe Dossier](../kserve/README.md)
* [Metaflow Dossier](../metaflow/README.md)
* [Kestra Dossier](../kestra/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
