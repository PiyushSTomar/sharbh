# ZenML

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [zenml-io/zenml](https://github.com/zenml-io/zenml) *(`zenml.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`; note `CLA.md`)
* **Language / Stack:** **Python** MLOps, LLMOps, and agent pipeline platform (`src/`, `tests/`, `docs/`, `examples/`, `docker/`, `helm/`, `infra/`, `scripts/`, `zen-dev/`, `zen-test/`, `alembic.ini`, `pyproject.toml`, `trivy-secret.yaml`, `.trivyignore`, `.agents/`, `.claude/`, `.cursor/`, `AGENTS.md`, `CLAUDE.md`, `CLA.md`, `SECURITY.md`, `ROADMAP.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ZenML** (`zenml-io/zenml`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zenml-io/zenml` | SPDX `Apache-2.0` | release `0.100.0` | stars `5,674` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `zenml` CLI manages stacks, secrets, pipelines, artifacts, and server lifecycle. |
| **TUI** | Partial | Formatted CLI tables and status output without a full interactive TUI. |
| **Desktop GUI** | None | Browser-delivered dashboard paired with Python SDK. |
| **IDE** | Partial | Ships `.agents/`, `.claude/`, `.cursor/`, `AGENTS.md`, and `CLAUDE.md`. |
| **Web** | Full | Ships dashboard UI served alongside the ZenML server (`docker/`, `helm/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive web dashboard viewing. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,674` stars, `688` forks, and `211` open issues on `zenml-io/zenml`.
* **Agent & review tooling:** Root ships `.agents/`, `.claude/`, `.cursor/`, `.coderabbit.yaml`, `lychee.toml`, and `trivy-secret.yaml`.
* **Installer script caution:** Root ships `install.sh` and `install-zenml.sh`; prefer pinned PyPI wheels over curl-pipe shell installs.
* **CLA requirement:** Repository includes `CLA.md` alongside `Apache-2.0` `LICENSE`.

---

## Core Concepts and Technical Mechanisms

* **Pipeline & stack framework (`src/`):** Decouples `@pipeline`/`@step` Python code from pluggable orchestrators, artifact stores, and secret stores.
* **Artifact materializers:** Serializes Python objects across remote buckets; custom or pickle materializers pose deserialization risks on shared storage.
* **Database migrations (`alembic.ini`):** Tracks server metadata schema upgrades across rapid `0.98 -> 0.100` minor releases.
* **Deployment charts (`helm/`, `docker/`, `infra/`):** Packages self-hosted ZenML server deployments for Kubernetes and Docker.
* **Secret scanning config (`trivy-secret.yaml`, `.trivyignore`):** Documents repository secret-scan rules and container vulnerability suppressions.
* **Agent context files (`.agents/`, `.claude/`, `.cursor/`, `AGENTS.md`, `CLAUDE.md`):** Guides coding agents editing pipelines and docs.
* **Docs & link hygiene (`docs/`, `lychee.toml`, `RELEASE_NOTES.md`, `ROADMAP.md`):** Tracks documentation links, release notes, and agentic roadmap milestones.
* **Dev & test harnesses (`zen-dev/`, `zen-test/`, `tests/`, `.test_durations`):** Coordinates integration matrices and test-timing shards.
* **Examples & scripts (`examples/`, `scripts/`, `pyproject.toml`, `changelog.json`):** Provides starter AI/agent pipeline blueprints and packaging metadata.
* **Installer scripts (`install.sh`, `install-zenml.sh`):** Convenience bootstrap scripts that should be bypassed in favor of pinned PyPI wheel installs.
* **Why Sharbh uses it as Interop:** Sharbh dispatches ZenML runs via `srx-exec`, isolates custom materializers inside `srx-sandbox`, brokers stack secrets through `srx-vault`, and installs pinned PyPI wheels rather than running `install.sh` (`srx-policy`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    Dev["Sharbh / srx-exec"] --> Pipe["src/ @pipeline + @step"]
    Pipe --> Stack["Pluggable Orchestrator / Store"]
    Pipe --> Mat["Materializers (srx-sandbox)"]
    Vault["srx-vault Stack Secrets"] --> Stack
    Stack --> DB["Metadata Server (alembic.ini)"]
```

---

## Release Notes and Feature Evolution

* **`0.100.0` (`2026-12-17`, pushed `2026-12-24`, `5,674` stars, `Apache-2.0`):** Milestone `0.100` release positioning ZenML as one AI platform from pipelines to agents.
* **Preceding tags:** `0.99.0` (`2026-11-19`) and `0.98.1` (`2026-11-04`) confirm a fast monthly release train.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package & infra config:** `pyproject.toml`, `alembic.ini`, `docker-compose.yml`, `helm/`, and `trivy-secret.yaml`.
* **Trust scope:** Never load unverified pickle artifacts from shared artifact stores outside `srx-sandbox`; prefer typed JSON/Parquet materializers.
* **Install hygiene:** Use pinned PyPI wheels and lockfiles rather than `install.sh` or `install-zenml.sh`.
* **Keybindings:** Browser dashboard navigation only.

---

## Developer Workflow Analysis

1. **Install cleanly:** Pin `zenml==0.100.0` in an isolated Python venv instead of executing shell bootstrap scripts.
2. **Isolate materializers:** Run custom artifact materializers inside `srx-sandbox` and forbid untrusted pickle reads.
3. **Broker stack secrets:** Store cloud/orchestrator tokens inside `srx-vault` and scope per-stack access tightly.
4. **Dispatch from Sharbh:** Execute pipeline runs via `srx-exec` and record metadata checks inside `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,674` stars, `688` forks, and `211` open issues on `zenml-io/zenml` (`Apache-2.0`).
* **Pipeline dispatch overhead and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `zenml-io/zenml` GitHub repository endpoint as of `2026-12-26`.
* **Pickle materializer deserialization risk:** Shared S3/GCS artifact stores paired with pickle-based materializers allow arbitrary code execution if compromised.
* **Stack secret store blast radius:** Broad stack secret scopes let unreviewed steps read unrelated cloud credentials.
* **User pain points:** Rapid `0.x` breaking-change pace (`0.98 -> 0.100`), heavy integration dependency bloat, and `CLA.md` corporate contribution requirements.

---

## Architectural Trade-offs and Limitations

* **Portable ML/agent stacks vs. `0.x` churn & pickle risk:** Swapping orchestrators and artifact stores cleanly speeds experimentation, yet frequent `0.x` updates and pickle materializers demand version pinning and sandboxing.
* **External MLOps platform:** Sharbh keeps ZenML strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` MLOps/agent platform (`5,674` stars, `0.100.0`) with pluggable stacks. | Still pre-`1.0` with rapid monthly upgrades and `CLA.md` requirements. |
| Rich `.agents/`, `helm/`, and `trivy-secret.yaml` operational hygiene. | Pickle-based default materializers widen deserialization risk on shared buckets. |

| Opportunities | Threats |
| :--- | :--- |
| Connects cleanly with `srx-exec` and `srx-vault` across cloud ML orchestrators. | `Metaflow`, `Flyte`, `ClearML`, and `Ray` compete directly on MLOps orchestration. |
| Expanding agentic workflow focus matches enterprise AI demand. | Heavy plugin dependency trees increase Python environment conflicts. |

* **Strategic takeaway:** Dispatch ZenML strictly as an `Interop` MLOps runner via `srx-exec`, isolating custom materializers in `srx-sandbox` and scoping stack secrets in `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | ZenML (`0.100.0`) | ClearML (`v2.4.2`) | Metaflow (`2.19.41`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Pluggable ML/agent stacks | MLOps/LLMOps suite | FlowSpec ML DAGs | Multi-surface Rust ADE |
| Runtime | Python + server | Python + server | Python + R | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund metadata server hosting, artifact buckets, underlying orchestrators, and optional ZenML Pro tiers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML platform engineer:** Wants pluggable orchestrator and artifact-store stacks without rewriting `@pipeline` code.
* **AI agent developer:** Wants structured artifact lineage and fast iteration across local and cloud stacks.
* **Security operator:** Wants pinned PyPI installs, non-pickle materializers, and scoped stack secrets.
* **Switching costs and lock-in:** Low for underlying model code; moderate for custom materializers, stack definitions, and dashboard lineage state.

---

## STRIDE Threat Model

| Category | Risk in ZenML (`0.100.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen stack secret-store tokens | Broker ephemeral secrets via `srx-vault` |
| **Tampering** | Poisoned pickle materializer artifact | Run inside `srx-sandbox`; prefer JSON/Parquet |
| **Repudiation** | Unrecorded manual stack mutations | Audit CLI/exec runs in `srx-telemetry` |
| **Information Disclosure** | Overbroad secret access across pipeline steps | Scope stack secrets per pipeline |
| **Denial of Service** | Unbounded artifact uploads exhaust buckets | Enforce size caps and lifecycle policies |
| **Elevation of Privilege** | Curl-pipe `install.sh` or untrusted plugin | Install pinned wheels; verify provenance |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Poisoned pickle materializer load | Critical | Low | Worker/host RCE | Bucket ACL & digest check | Isolate in `srx-sandbox`; ban untrusted pickles |
| Overbroad stack secret exposure | High | Medium | Cross-service credential leak | Secret-scope audit | Rotate keys; scope via `srx-vault` |
| Pre-`1.0` breaking upgrade | Medium | High | Broken pipeline/server sync | CI matrix check | Pin exact `0.100.0` client & server |
| Unverified `install.sh` execution | Medium | Low | Supply-chain risk | Install policy gate | Replace with pinned PyPI wheel |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML/AI teams avoiding vendor lock-in across heterogeneous cloud orchestrators and stores. |
| **Positioning & Messaging** | Markets "One AI Platform from Pipelines to Agents" (`zenml.io`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, `zenml-io/zenml` (`5,674` stars), Helm charts, and ZenML Pro. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); ZenML Pro pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Local Python stack tutorials pull scaling teams into managed RBAC and Pro workspaces. |
| **Ecosystem, Partnerships & Moats** | Wide stack-integration matrix, agentic docs, and active monthly releases (`0.100.0`). |
| **Retention, Expansion & Risks** | Stack abstractions retain teams; `Metaflow`, `Flyte`, and `ClearML` compete closely. |

### Sharbh Counter-GTM Playbook

* **Zero curl-pipe bootstrap:** Install external Python runners via verified pinned packages (`srx-verify`).
* **Typed local orchestration:** Keep `srx-flow` pure Rust and zero-pickle for Sharbh agent DAGs (`ADR-0008`).
* **Vault-scoped stack secrets:** Replace ambient secret stores with `srx-vault` ephemeral injection.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes ZenML Effective Today

* Offers a flexible `Apache-2.0` ML/agent stack abstraction (`5,674` stars, `0.100.0`) separating pipeline code from orchestrator and storage backends.

### 2. How Sharbh Outperforms or Uses It

* **Sandboxed dispatch:** Launches ZenML pipelines via `srx-exec`, isolates custom materializers in `srx-sandbox`, and brokers secrets through `srx-vault` (`ADR-0008`).
* **Pinned package hygiene:** Audits exact PyPI pins instead of `install.sh` bootstrap scripts inside `srx-verify`.
* **Light pure-Rust core:** Keeps `srxd` free of heavy Python MLOps dependency graphs.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Default pickle-based artifact serialization across shared remote buckets.
* Convenience curl-pipe shell installers (`install.sh`, `install-zenml.sh`).
* Rapid pre-`1.0` server/client breaking upgrades inside core ADE runtimes.

---

## Primary Sources

* [zenml-io/zenml Repository (Apache-2.0)](https://github.com/zenml-io/zenml)
* [ZenML Official Site](https://zenml.io)
* [ZenML `0.100.0` Release Notes](https://github.com/zenml-io/zenml/releases/tag/0.100.0)
* [ZenML Security Policy](https://github.com/zenml-io/zenml/blob/main/SECURITY.md)
* [ZenML CLA Policy](https://github.com/zenml-io/zenml/blob/main/CLA.md)

---

## Cross-References

* [ClearML Dossier](../clearml/README.md)
* [Metaflow Dossier](../metaflow/README.md)
* [Flyte Dossier](../flyte/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
