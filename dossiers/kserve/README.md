# KServe

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [kserve/kserve](https://github.com/kserve/kserve) *(`kserve.github.io/website/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** + **Python** Kubernetes AI inference platform (`cmd/`, `pkg/`, `python/`, `charts/`, `config/`, `install/`, `kernelcache/`, `qpext/`, `docs/`, `test/`, `tools/`, `release/`, `hack/`, `go.mod`, `ruff.toml`, `AGENTS.md`, `CLAUDE.md`, `SECURITY.md`, `llmisvc-controller.Dockerfile`, `localmodel-agent.Dockerfile`, `router.Dockerfile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KServe** (`kserve/kserve`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kserve/kserve` | SPDX `Apache-2.0` | release `v0.21.0` | stars `6,355` | pushed `2026-12-23` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubectl`/Helm deployment manifests (`charts/`, `install/`) plus `Makefile` and Go binaries (`cmd/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Kubernetes controller and inference data plane. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `ruff.toml`, and Python runtime SDKs (`python/`). |
| **Web** | None | Core OSS repo omits a standalone web dashboard; serves HTTP/gRPC inference APIs. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `kubeflow/kfserving` redirects on GitHub to `kserve/kserve`.
* **Verified repository scale:** `6,355` stars, `1,877` forks, and `394` open issues on `kserve/kserve`.
* **Specialized container images:** Root ships `llmisvc-controller.Dockerfile`, `localmodel-agent.Dockerfile`, `kernelcache-agent.Dockerfile`, `agent.Dockerfile`, and `router.Dockerfile`.
* **Pre-release track:** `v0.22.0-rc1` (`2026-12-09`) and `v0.22.0-rc0` (`2026-11-28`) precede `v0.22.0` GA.

---

## Core Concepts and Technical Mechanisms

* **Control plane (`cmd/`, `pkg/`, `config/`):** Reconciles Kubernetes CRDs such as `InferenceService`, autoscaling, routing, and canary rollouts in Go.
* **LLM inference controller (`llmisvc-controller.Dockerfile`):** Manages distributed generative AI serving topologies and KV-cache routing.
* **Request router (`router.Dockerfile`, `qpext/`):** Routes inference traffic across predictor, transformer, and explainer pods.
* **Storage initializer & SSRF risk (`GHSA-9qqf-96g5-8234`, `2026-10-07`):** Resolves `storageUri` model locations, which permitted SSRF attacks when unvalidated.
* **Local model cache (`localmodel-agent.Dockerfile`, `kernelcache/`):** Pre-stages model weights on cluster nodes to reduce cold-start latency.
* **Python model servers (`python/`):** Ships multi-framework runtime adapters for PyTorch, scikit-learn, XGBoost, and Hugging Face serving.
* **Helm charts & installers (`charts/`, `install/`):** Packages CRD installation, webhooks, and cluster RBAC defaults.
* **Build & image matrices (`Makefile.image.mk`, `kserve-deps.env`, `kserve-images.env`):** Pins container versions and code generation targets.
* **Testing & CI (`test/`, `prow_config.yaml`, `tools/`, `hack/`):** Runs end-to-end Kubernetes conformance and predictor regression suites.
* **Governance & roadmap (`OWNERS`, `MAINTAINERS.md`, `ROADMAP.md`, `RELEASES.md`):** Documents CNCF-aligned maintainer ownership and release windows.
* **Why Sharbh uses it as Interop:** Sharbh leaves Kubernetes inference planes outside `srxd`; it invokes KServe endpoints read-only via `srx-llm` and `srx-policy`, enforces `storageUri` allowlists against `GHSA-9qqf-96g5-8234`, and brokers tokens inside `srx-vault` (`ADR-0008`).

```mermaid
flowchart LR
    Client["Sharbh / srx-llm"] --> Router["KServe Router (qpext)"]
    Ctrl["Go Controller (cmd + pkg)"] --> ISVC["InferenceService CRDs"]
    ISVC --> Fetch["storageUri Fetcher (Allowlist)"]
    Router --> Pod["python/ Runtime + LLM Pods"]
    Cache["localmodel / kernelcache"] --> Pod
```

---

## Release Notes and Feature Evolution

* **`v0.21.0` (`2026-09-25`, pushed `2026-12-23`, `6,355` stars, `Apache-2.0`):** Latest stable release for generative and predictive Kubernetes inference.
* **Release candidates:** `v0.22.0-rc1` (`2026-12-09`) and `v0.22.0-rc0` (`2026-11-28`) advance the next minor series.
* **Security advisory:** `GHSA-9qqf-96g5-8234` (High, `2026-10-07`) disclosed SSRF via `storageUri` in `InferenceService`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Kubernetes manifests:** `config/`, `charts/`, `install/`, and `kserve-images.env`.
* **Build configs:** `go.mod`, `ruff.toml`, `setup.cfg`, `.golangci.yml`, and `Makefile.*.mk`.
* **Security controls:** Restrict `storageUri` egress via network policy and URI allowlists; isolate cluster RBAC per namespace.
* **Keybindings:** None; Kubernetes CRD control plane.

---

## Developer Workflow Analysis

1. **Deploy control plane:** Install CRDs and controllers from `charts/` or `install/` with strict egress policies.
2. **Restrict `storageUri`:** Apply allowlists for approved object-storage buckets to block `GHSA-9qqf-96g5-8234` SSRF.
3. **Publish `InferenceService`:** Roll out pinned container digests from `kserve-images.env` with canary traffic splits.
4. **Consume from Sharbh:** Call predictor HTTP/gRPC endpoints via `srx-llm` using tokens from `srx-vault` (`srx-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,355` stars, `1,877` forks, and `394` open issues on `kserve/kserve` (`Apache-2.0`).
* **Cold-start latency, GPU utilization, and controller RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-9qqf-96g5-8234` (High, `2026-10-07`, no CVE):** SSRF via `storageUri` in `InferenceService` allows unauthorized internal network requests from storage-initializer pods.
* **Multi-tenant cluster risk:** Unscoped `InferenceService` CRDs and shared `localmodel-agent` caches expose weights or internal metadata endpoints.
* **User pain points:** Steep Kubernetes/Knative/Gateway dependency stack, frequent minor RC churn (`v0.21.0 -> v0.22.0-rc1`), and debugging `python/` runtime cold starts.

---

## Architectural Trade-offs and Limitations

* **Standardized K8s multi-framework serving vs. cluster complexity:** Declarative CRDs, `kernelcache/`, and `llmisvc-controller` scale well on Kubernetes, yet demand heavy networking, RBAC, and egress controls.
* **External serving target:** Sharbh keeps KServe strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` Kubernetes standard (`6,355` stars, `v0.21.0`) for predictive and LLM serving. | Heavy Kubernetes/Gateway operational stack and cold-start complexity. |
| Dedicated `llmisvc-controller`, `localmodel-agent`, and `kernelcache/` subsystems. | `GHSA-9qqf-96g5-8234` SSRF via `storageUri` highlights egress validation risk. |

| Opportunities | Threats |
| :--- | :--- |
| Standardized inference API pairs cleanly with `srx-llm` routing across enterprise clusters. | `vLLM`, `Triton`, and managed API endpoints bypass Kubernetes CRD overhead. |
| Strong open governance avoids vendor source-available license drift. | Storage-initializer SSRF risks stall security approval on multi-tenant clusters. |

* **Strategic takeaway:** Consume KServe strictly as an external `Interop` inference plane via `srx-llm`, enforcing `storageUri` allowlists and egress policies against `GHSA-9qqf-96g5-8234`.

---

## Competitive Positioning and TCO

| Dimension | KServe (`v0.21.0`) | BentoML (`v1.4.40`) | Triton (`v2.76.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `BSD-3-Clause` (source) | Clean-room `Apache-2.0` core |
| Primary focus | K8s multi-framework serving | Python model packaging | GPU/edge inference server | Multi-surface Rust ADE |
| Runtime | Go + Python on K8s | Python + OCI | C++ + Python | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS source | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund Kubernetes control planes, GPU node pools, ingress/gateway controllers, and artifact storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML platform engineer:** Wants standardized Kubernetes CRDs for autoscaling, canary rollouts, and GPU model serving.
* **Application developer:** Wants stable HTTP/gRPC inference endpoints across PyTorch, XGBoost, and LLM backends.
* **Security operator:** Wants strict `storageUri` allowlists, namespace isolation, and blocked metadata-endpoint egress.
* **Switching costs and lock-in:** Low for underlying model weights; moderate to high for `InferenceService` CRDs, autoscaling rules, and cluster gateway wiring.

---

## STRIDE Threat Model

| Category | Risk in KServe (`v0.21.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated predictor or router endpoints | Require cluster auth; broker tokens via `srx-vault` |
| **Tampering** | Mutated `storageUri` loads unverified weights | Pin immutable digests and allowlist buckets |
| **Repudiation** | Unlogged inference routing or model swaps | Audit endpoint calls in `srx-telemetry` |
| **Information Disclosure** | SSRF via `storageUri` (`GHSA-9qqf-96g5-8234`) | Block private CIDRs/IMDS; enforce egress policies |
| **Denial of Service** | Heavy LLM requests saturate GPU pods | Apply rate limits and request timeouts in `srx-policy` |
| **Elevation of Privilege** | Overbroad controller or `localmodel-agent` RBAC | Scope per-namespace RBAC and node mounts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `storageUri` SSRF (`GHSA-9qqf-96g5-8234`) | High | Medium | Internal metadata/credential leak | Admission policy audit | Allowlist bucket hosts + block IMDS egress |
| Cold-start timeout on large LLM weights | Medium | High | Inference 5xx errors | Pod startup telemetry | Enable `localmodel-agent` / `kernelcache/` |
| CRD/controller version skew | Medium | Medium | Reconcile failures | `charts/` version pin check | Align controller and image matrix |
| Shared GPU cache exhaustion | Medium | Medium | Request queue stalls | Node memory metrics | Cap concurrent requests and shard models |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams standardizing generative and predictive model serving on Kubernetes. |
| **Positioning & Messaging** | Markets "Standardized Distributed Generative and Predictive AI Inference Platform" (`kserve.github.io/website/`). |
| **Distribution & Acquisition Channels** | Distributed via `kserve/kserve` (`6,355` stars), Helm charts, OpenShift AI, and Kubeflow ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise Kubernetes distributions price separately (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Kubernetes-native CRDs drive adoption across existing Kubeflow and OpenShift AI clusters. |
| **Ecosystem, Partnerships & Moats** | Vendor-neutral `Apache-2.0` governance, K8s CRD standard, and `llmisvc-controller` investment. |
| **Retention, Expansion & Risks** | Cluster CRD workflows retain orgs; direct `vLLM`/`Triton` deployments and complexity limit SMB pull. |

### Sharbh Counter-GTM Playbook

* **Zero SSRF-prone URI fetchers:** Validate every remote artifact URI against explicit host allowlists (`GHSA-9qqf-96g5-8234`, `srx-policy`).
* **Local-first simplicity:** Keep `srx-llm` lightweight locally and call KServe strictly for remote cluster inference.
* **Vault-scoped tokens:** Never embed cluster or bucket credentials in CRD YAML (`srx-vault`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KServe Effective Today

* Provides a vendor-neutral `Apache-2.0` Kubernetes inference plane (`6,355` stars, `v0.21.0`) covering predictive models, `llmisvc-controller`, and `localmodel-agent` caching.

### 2. How Sharbh Outperforms or Uses It

* **External inference consumer:** Calls KServe HTTP/gRPC endpoints via `srx-llm` and `srx-policy` while brokering tokens inside `srx-vault` (`ADR-0008`).
* **SSRF guard checks:** Audits `storageUri` allowlists and network egress rules inside `srx-verify`.
* **Zero K8s runtime in `srxd`:** Keeps Sharbh's desktop/CLI core lean and pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting unvalidated external `storageUri` fetches inside privileged initializer pods (`GHSA-9qqf-96g5-8234`).
* Requiring Kubernetes, gateway controllers, and multi-image stacks for local developer inference.
* Granting broad ambient cluster egress to untrusted model loaders.

---

## Primary Sources

* [kserve/kserve Repository (Apache-2.0)](https://github.com/kserve/kserve)
* [KServe Documentation Site](https://kserve.github.io/website/)
* [KServe `v0.21.0` Release Notes](https://github.com/kserve/kserve/releases/tag/v0.21.0)
* [GHSA-9qqf-96g5-8234 (`storageUri` SSRF in `InferenceService`)](https://github.com/kserve/kserve/security/advisories/GHSA-9qqf-96g5-8234)
* [KServe Security Policy](https://github.com/kserve/kserve/blob/master/SECURITY.md)

---

## Cross-References

* [BentoML Dossier](../bentoml/README.md)
* [Triton Inference Server Dossier](../triton/README.md)
* [Flyte Dossier](../flyte/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
