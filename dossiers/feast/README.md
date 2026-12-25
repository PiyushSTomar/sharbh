# Feast

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [feast-dev/feast](https://github.com/feast-dev/feast) *(`feast.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** + **Go** + **Java** ML feature store (`.claude/`, `.cursor/`, `.github/`, `.prow/`, `community/`, `docs/`, `examples/`, `go/`, `infra/`, `java/`, `protos/`, `scripts/`, `sdk/`, `skills/`, `ui/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Feast** (`feast-dev/feast`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `feast-dev/feast` | SPDX `Apache-2.0` | release `v0.69.0` | stars `7,413` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `feast` CLI (`apply`, `materialize`, `serve`, `ui`) inside `sdk/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless feature store server and Python SDK. |
| **IDE** | None | No official IDE extension (`.cursor/` and `.claude/` hold repo agent config only). |
| **Web** | Partial | Optional feature-registry browser UI (`ui/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `gojek/feast` redirects on GitHub to `feast-dev/feast`.
* **Agent & skill directories:** Repo root includes `.claude/`, `.cursor/`, and `skills/` alongside `protos/`, `go/`, `java/`, and `ui/`.
* **`pull_request_target` CI secret leak (`CVE-2026-55563`):** High advisory (`GHSA-2j2x-r73g-hrr5`, `2026-06-23`) warns untrusted fork code could run with production cloud secrets via persistent `ok-to-test` labels on `synchronize`.
* **Steady minor cadence (`2026-10` to `2026-12`):** Published `v0.67.0` (`2026-10-13`), `v0.68.0` (`2026-11-10`), and `v0.69.0` (`2026-12-04`).

---

## Core Concepts and Technical Mechanisms

* **Offline + online feature store (`sdk/`, `protos/`):** Keeps ML training features and low-latency online serving synchronized using declarative Python definitions and shared Protobuf contracts.
* **Multi-language serving servers (`go/`, `java/`):** Offers Go and Java feature-serving runtimes alongside the core Python SDK for lower online inference latency.
* **Registry browser UI (`ui/`):** Exposes read-only metadata exploration of entities, feature views, and data sources over HTTP.
* **`v0.69.0` reliability fixes (`2026-12-04`):** Accepts `uuid.UUID` values during DataFrame online writes (`a6d2e7a`) and permits scaling a `FeatureStore` when the online store is disabled (`#7070`, closes `#6865`).
* **Cloud infra & community (`infra/`, `community/`, `examples/`):** Packages Terraform/Kubernetes reference setups for cloud offline and online stores.
* **AI skills directory (`skills/`):** Ships reusable agent workflow skills directly inside the repository tree.
* **CI `pull_request_target` vulnerability (`CVE-2026-55563` / `GHSA-2j2x-r73g-hrr5`):** High advisory (`2026-06-23`) details how `ok-to-test` label persistence across `synchronize` events let untrusted fork PRs execute with production cloud secrets.
* **Permissive `Apache-2.0` licensing:** Fits cleanly into Sharbh's permissive ecosystem boundary (`AGENTS.md` Section 1).
* **Polyglot ML stack vs. Rust ADE:** Targets external ML feature pipelines rather than local developer ADE runtime tasks.
* **External store coupling:** Relies on backing stores (e.g., [Valkey](../valkey/README.md), Postgres, warehouses) outside Sharbh core.
* **Why Sharbh uses it as Interop:** Sharbh interacts with Feast strictly over external CLI/Protobuf APIs and enforces `pull_request_target` CI safety rules in `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Off["Offline Warehouse / Parquet"] --> Feast["Feast v0.69.0 SDK (Apache-2.0)"]
    Feast --> Proto["protos Feature Registry"]
    Proto --> Serve["go / java Online Feature Server"]
    Proto --> UI["ui Registry Browser"]
    Feast --> Srx["Sharbh srx-verify CI and Auth Audit"]
```

---

## Release Notes and Feature Evolution

* **`v0.69.0` (`2026-12-04`, pushed `2026-12-24`, `7,413` stars, `Apache-2.0`):** Accepts `uuid.UUID` values in DataFrame online writes (`a6d2e7a`) and allows scaling a `FeatureStore` when the online store is disabled (`#7070`, closes `#6865`).
* **Preceding releases:** `v0.68.0` (`2026-11-10`) and `v0.67.0` (`2026-10-13`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `community/`, `docs/`, `examples/`, `go/`, `infra/`, `java/`, `protos/`, `scripts/`, `sdk/`, `skills/`, `ui/`.
* **Configuration surface:** `feature_store.yaml` defining project, registry, offline store, online store, provider, and TLS/auth settings.
* **Keybindings:** Browser `ui/` navigation only.

---

## Developer Workflow Analysis

1. **Pin `v0.69.0+`:** Pick up `uuid.UUID` online writes and disabled-online-store scaling fixes (`#7070`).
2. **Audit `pull_request_target` workflows:** Never run untrusted fork code with production cloud secrets behind sticky labels (`CVE-2026-55563`).
3. **Restrict `ui/` and serving endpoints:** Apply external auth/TLS around online feature servers and registry UIs.
4. **Invoke externally from Sharbh:** Keep Python/Go/Java ML pipelines outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,413` stars on `feast-dev/feast` (`Apache-2.0`), latest release `v0.69.0`.
* **Online serving p99 latency and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-55563` / `GHSA-2j2x-r73g-hrr5` (High, `2026-06-23`):** `pull_request_target` integration tests executed untrusted fork code with production cloud secrets because `ok-to-test` persisted on `synchronize`.
* **User pain points:** Complex offline/online store glue (`feature_store.yaml`), multi-language parity lag across Python/Go/Java, and CI secret-exposure lessons.

---

## Architectural Trade-offs and Limitations

* **Composable open feature store vs. backing-store ops:** Decoupling registry definitions (`protos/`) from offline/online stores keeps Feast cloud-agnostic under `Apache-2.0`, yet leaves teams operating separate storage, materialization, and auth layers.
* **External ML boundary:** Sharbh never embeds Feast; it targets it strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` ML feature store (`7,413` stars, `v0.69.0`) with Python/Go/Java runtimes. | High `pull_request_target` CI secret exposure (`CVE-2026-55563`); pre-`1.0` API churn. |
| Vendor-neutral `feature_store.yaml` + `protos/` model with `skills/` and `ui/`. | Requires external offline/online stores and materialization schedulers. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` feature-layer companion to [Ray](../ray/README.md) and [MLflow](../mlflow/README.md). | Cloud-native ML platforms bundle managed feature stores with lower glue cost. |
| `CVE-2026-55563` reinforces Sharbh's strict CI fork-isolation checks inside `srx-verify`. | Smaller contributor base slows multi-language parity (`sdk/` vs `go/` vs `java/`). |

* **Strategic takeaway:** Keep Feast as an external `Apache-2.0` `Interop` ML feature store, applying its `CVE-2026-55563` `pull_request_target` lesson directly to Sharbh CI audits.

---

## Competitive Positioning and TCO

| Dimension | Feast (`v0.69.0`) | Ray (`ray-2.61.0`) | MLflow (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Role | ML feature store | Distributed AI compute | Experiment/model registry | Multi-surface Rust ADE |
| Runtime | Python + Go + Java | Python / C++ / Java | Python | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for backing online stores (`Valkey`/Postgres), offline warehouses, and materialization compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML engineer:** Wants consistent point-in-time feature definitions across training notebooks and online serving.
* **MLOps team:** Wants `Apache-2.0` multi-cloud serving (`go/`, `java/`) without vendor lock-in.
* **Security engineer:** Wants hardened CI triggers immune to `pull_request_target` sticky-label leaks (`CVE-2026-55563`).
* **Switching costs and lock-in:** Low for underlying Parquet/store data, moderate for `feature_store.yaml` schemas and online materialization jobs; operational glue cost can trigger migration to managed feature stores.

---

## STRIDE Threat Model

| Category | Risk in Feast (`v0.69.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Sticky `ok-to-test` label spoofing | Block `pull_request_target` on fork code |
| **Tampering** | Unauthorized feature registry writes | Enforce RBAC & signed GitOps `apply` |
| **Repudiation** | Unlogged materialization runs | Capture external run receipts |
| **Information Disclosure** | Prod cloud secrets exposed in CI | Never expose secrets to fork PR triggers |
| **Denial of Service** | Heavy backfill/materialize spikes | Bound batch windows and online store caps |
| **Elevation of Privilege** | Overbroad CI IAM roles | Scope minimal ephemeral OIDC CI roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `pull_request_target` secret leak | High | Low | Prod cloud credential leak | Workflow YAML scan | Remove sticky-label trigger; rotate creds |
| Online/offline feature skew | Medium | Medium | Degraded ML model accuracy | Skew monitor alert | Re-materialize views; verify timestamps |
| Disabled online store scale error | Low | Medium | Scaling job crash | Version check | Upgrade to `v0.69.0+` (`#7070`) |
| Unauth `ui/` registry exposure | Medium | Low | Feature schema disclosure | Ingress ACL check | Place `ui/` behind SSO/TLS proxy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML platform teams and enterprises serving real-time features across training and inference. |
| **Positioning & Messaging** | Markets "the open source feature store for machine learning" (`feast.dev`, `v0.69.0`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI (`feast`), `feast-dev/feast` (`7,413` stars), LF AI & Data, and Docker. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); ecosystem vendors monetize managed/integrated stacks (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Lightweight local SQLite/Parquet quickstart scales into cloud online stores. |
| **Ecosystem, Partnerships & Moats** | LF AI & Data governance, Go/Java serving options, and broad backing-store adapters. |
| **Retention, Expansion & Risks** | Production feature registries retain teams; managed cloud rivals compete on lower ops effort. |

### Sharbh Counter-GTM Playbook

* **Zero `pull_request_target` secret traps:** Mirror `CVE-2026-55563` directly inside Sharbh CI checks — never expose production secrets to fork PR workflows (`srx-verify`, `ADR-0008`).
* **External ML store boundary:** Keep Python/Go/Java feature stores strictly outside `srxd`.
* **Declarative GitOps `apply`:** Gate registry mutations behind signed commits and automated checks.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Feast Effective Today

* Provides a vendor-neutral `Apache-2.0` ML feature store (`7,413` stars, `v0.69.0`) with Python/Go/Java runtimes, `protos/` contracts, and `skills/`.

### 2. How Sharbh Outperforms or Uses It

* **External ML interop:** Connects out of process and audits CI trigger hygiene and serving auth inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Hardened CI rules:** Eliminates sticky-label `pull_request_target` credential exposures (`CVE-2026-55563`).
* **Zero-Python core:** Keeps Sharbh local tooling fast and pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing privileged `pull_request_target` workflows with persistent approval labels on fork PRs (`CVE-2026-55563`).
* Fragmenting parity across separate Python, Go, and Java SDK implementations.
* Requiring external backing stores and schedulers for basic serving tests.

---

## Primary Sources

* [feast-dev/feast Repository (Apache-2.0)](https://github.com/feast-dev/feast)
* [Feast Official Site](https://feast.dev)
* [Feast `v0.69.0` Release Notes](https://github.com/feast-dev/feast/releases/tag/v0.69.0)
* [GHSA-2j2x-r73g-hrr5 (`CVE-2026-55563` `pull_request_target` Secret Leak)](https://github.com/feast-dev/feast/security/advisories/GHSA-2j2x-r73g-hrr5)

---

## Cross-References

* [Ray Dossier](../ray/README.md)
* [MLflow Dossier](../mlflow/README.md)
* [Valkey Dossier](../valkey/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
