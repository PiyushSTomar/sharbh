# Apache Beam

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/beam](https://github.com/apache/beam) *(`beam.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** + **Python** + **Go** + **TypeScript** unified batch and streaming SDK/runner platform (`sdks/`, `runners/`, `model/`, `playground/`, `examples/`, `plugins/`, `it/`, `infra/`, `release/`, `scripts/`, `vendor/`, `website/`, `build.gradle.kts`, `settings.gradle.kts`, `gradle.properties`, `AI_POLICY.md`, `AGENTS.md`, `LICENCE.cloudpickle`, `LICENSE.python`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Beam** (`apache/beam`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/beam` | SPDX `Apache-2.0` | release `v2.79.0` | stars `8,752` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Gradle build tasks (`gradlew`), SDK launchers, and runner submission CLIs in `sdks/` and `runners/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Pipeline framework compiled and submitted to external runners. |
| **IDE** | Partial | Ships `AGENTS.md`, `.agents/`, `AI_POLICY.md`, and multi-language SDK project files. |
| **Web** | Partial | Ships `playground/` interactive sandbox and documentation `website/`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `apache/incubator-beam` redirects on GitHub to `apache/beam`.
* **Verified repository scale:** `8,751` stars, `4,820` forks, and `3,723` open issues on `apache/beam`.
* **AI contribution policy:** Repository root includes `AI_POLICY.md`, `AGENTS.md`, and `.agents/` alongside `.yamllint.yml`.
* **Serialization licensing:** Root ships `LICENCE.cloudpickle` and `LICENSE.python` reflecting Python SDK closure serialization.

---

## Core Concepts and Technical Mechanisms

* **Unified programming model (`model/`):** Defines portable Protobuf pipeline graphs, windows, watermarks, triggers, and stateful `DoFn` transforms.
* **Multi-language SDKs (`sdks/`):** Supports Java, Python, Go, and TypeScript pipeline authoring on top of the shared Beam model.
* **Pluggable execution runners (`runners/`):** Compiles one pipeline graph onto Dataflow, Flink, Spark, Samza, DirectRunner, and portable Fn API backends.
* **Cross-language Expansion Service:** Lets Python or Go pipelines invoke Java IO connectors over gRPC expansion endpoints.
* **Serialization & coders (`LICENCE.cloudpickle`):** Encodes Python callables via cloudpickle/pickle when schema-encoded or Arrow coders are not selected.
* **Interactive playground (`playground/`):** Runs sandboxed snippet verification across supported SDK languages.
* **Integration & infra suites (`it/`, `infra/`, `.test-infra/`):** Drives end-to-end IO benchmarks and cloud runner test matrices.
* **Build system (`build.gradle.kts`, `settings.gradle.kts`, `buildSrc/`):** Coordinates polyglot SDK, plugin, and runner artifacts.
* **Examples & learning (`examples/`, `learning/`, `plugins/`):** Provides starter batch/streaming pipelines and extensible transform packs.
* **Release automation (`release/`, `CHANGES.md`, `CI.md`):** Ships frequent multi-SDK releases with synchronized version tags.
* **Why Sharbh uses it as Interop:** Sharbh keeps polyglot Beam pipelines outside `srxd`; developers author and test pipelines inside `srx-sandbox`, inject cloud runner tokens ephemerally via `srx-vault`, and prefer Arrow/Schema-encoded coders over pickle (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Dev["Sharbh / srx-sandbox"] --> SDK["sdks/ (Java / Py / Go / TS)"]
    SDK --> Model["model/ (Portable Pipeline Proto)"]
    Model --> Expand["Expansion Service (gRPC)"]
    Model --> Runner["runners/ (Flink / Spark / Dataflow)"]
    Vault["srx-vault Ephemeral Creds"] --> Runner
```

---

## Release Notes and Feature Evolution

* **`v2.79.0` (`2026-12-16`, pushed `2026-12-25`, `8,751` stars, `Apache-2.0`):** Latest multi-SDK release of the unified batch and streaming model.
* **Preceding tags:** `v2.78.0` (`2026-11-02`) and `v2.77.0` (`2026-10-07`) confirm a disciplined roughly six-week release cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build & repo config:** `build.gradle.kts`, `settings.gradle.kts`, `gradle.properties`, `.pre-commit-config.yaml`, and `.yamllint.yml`.
* **Runtime options:** PipelineOptions flags passed per SDK and runner (staging buckets, service accounts, worker machine types, expansion addresses).
* **Contributor guidance:** `AI_POLICY.md`, `AGENTS.md`, `CONTRIBUTING.md`, `CI.md`, and `contributor-docs/`.
* **Keybindings:** None; SDK/CLI framework only.

---

## Developer Workflow Analysis

1. **Author pipeline:** Write unified batch or streaming transforms inside `sdks/` using schema-encoded coders where possible.
2. **Test locally:** Run unit and DirectRunner checks inside `srx-sandbox` with stripped cloud credentials.
3. **Audit cross-language ports:** Bind Expansion Service endpoints to loopback or authenticated private networks.
4. **Submit remotely:** Broker runner service-account tokens ephemerally through `srx-vault` (`srx-exec`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,751` stars, `4,820` forks, and `3,723` open issues on `apache/beam` (`Apache-2.0`).
* **Pipeline throughput, shuffle cost, and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `apache/beam` GitHub repository endpoint as of `2026-12-26`; ASF tracks CVEs through `security@apache.org` and NVD.
* **Pickle/cloudpickle deserialization risk:** Python pipelines relying on `cloudpickle` (`LICENCE.cloudpickle`) risk arbitrary code execution if untrusted artifacts reach workers.
* **Expansion Service exposure:** Cross-language gRPC Expansion Services left open on shared networks risk unauthorized transform execution.
* **Runner credential sprawl:** Hardcoded staging bucket keys or overly broad worker IAM roles persist across cloud jobs.
* **User pain points:** Large `3,723` open-issue backlog, complex Gradle polyglot builds, subtle runner-portability gaps, and verbose debugging across Fn API workers.

---

## Architectural Trade-offs and Limitations

* **Write-once multi-runner portability vs. lowest-common-denominator friction:** One `model/` graph targets Flink, Spark, and Dataflow cleanly, yet runner-specific tuning, polyglot serialization, and Expansion Service ops add friction.
* **External data-pipeline framework:** Sharbh keeps Beam strictly as an external `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature ASF `Apache-2.0` standard (`8,751` stars, `v2.79.0`) spanning Java, Python, Go, and TypeScript. | Heavy `3,723` open-issue backlog and complex Gradle polyglot builds. |
| Single `model/` targets `Flink`, `Spark`, Dataflow, and portable runners. | `cloudpickle` deserialization and gRPC Expansion Service exposure expand risk. |

| Opportunities | Threats |
| :--- | :--- |
| Schema-encoded and Arrow coders cut pickle risk and improve cross-language speed. | Direct `Apache Flink`, `Spark`, and `DataFusion` APIs attract teams skipping portability layers. |
| `AI_POLICY.md` and `AGENTS.md` show active readiness for agent-assisted engineering. | Cloud-lock-in around Dataflow-specific options undercuts theoretical portability. |

* **Strategic takeaway:** Treat Apache Beam as an external `Interop` pipeline SDK developed inside `srx-sandbox`, favoring Arrow/Schema coders and ephemeral `srx-vault` runner tokens.

---

## Competitive Positioning and TCO

| Dimension | Apache Beam (`v2.79.0`) | Apache Flink (`2.x`) | Apache Spark (`4.x`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Unified portable model | Stateful streaming engine | Batch + SQL + streaming | Multi-surface Rust ADE |
| Languages | Java / Py / Go / TS | Java / Scala / Py / SQL | Scala / Java / Py / R / SQL | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for underlying runners (Dataflow/Flink/Spark), cross-language JVM/Python worker overhead, and cloud storage staging.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants one batch-and-streaming pipeline definition across local tests and cloud runners.
* **Backend developer:** Wants Go, TypeScript, or Python transforms with Java IO connector reuse.
* **Security operator:** Wants isolated Expansion Services, scoped runner IAM roles, and reduced pickle usage.
* **Switching costs and lock-in:** Low runner lock-in in principle, moderate to high in practice due to `DoFn` state semantics, custom coders, and Dataflow-specific flags.

---

## STRIDE Threat Model

| Category | Risk in Apache Beam (`v2.79.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Broad static runner/bucket keys in configs | Inject ephemeral tokens via `srx-vault` |
| **Tampering** | Malicious pickle/cloudpickle worker payloads | Prefer Arrow/Schema coders; isolate in `srx-sandbox` |
| **Repudiation** | Unattributed pipeline submissions | Audit submissions inside `srx-telemetry` |
| **Information Disclosure** | Staging buckets left readable or unencrypted | Enforce private staging ACLs and bucket policies |
| **Denial of Service** | Unbounded streaming autoscaling cost spikes | Cap worker counts and job quotas |
| **Elevation of Privilege** | Unauth gRPC Expansion Service invocation | Bind Expansion Service to loopback/private mTLS |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted `cloudpickle` deserialization | Critical | Low | Worker RCE / secret theft | Coder policy audit | Migrate to Schema/Arrow coders; isolate workers |
| Exposed Expansion Service gRPC port | High | Medium | Unauthorized transform launch | Port/network scan | Bind loopback or enforce mTLS |
| Over-scoped runner IAM role | High | Medium | Cross-bucket data access | IAM policy audit | Scope per-pipeline IAM via `srx-vault` |
| Subtle runner portability bug | Medium | High | Incorrect watermark/output | Integration suite (`it/`) | Test against target runner before rollout |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud data-engineering teams running mixed batch/streaming workloads, especially on GCP Dataflow. |
| **Positioning & Messaging** | Markets "a unified programming model for Batch and Streaming data processing" (`beam.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via ASF releases, Maven/PyPI/Go/npm, `apache/beam` (`8,751` stars), and Google Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Google Cloud Dataflow usage pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Portable SDK templates feed multi-cloud adoption and managed Dataflow compute consumption. |
| **Ecosystem, Partnerships & Moats** | Strong ASF heritage, polyglot SDKs, and deep Google Cloud Dataflow alignment. |
| **Retention, Expansion & Risks** | Multi-language pipelines retain teams; direct `Flink`/`Spark`/`DataFusion` adoption slows growth. |

### Sharbh Counter-GTM Playbook

* **Schema over pickle:** Guide developers toward typed Arrow/Schema coders rather than `cloudpickle` closures (`srx-verify`).
* **Ephemeral runner auth:** Broker cloud runner credentials via `srx-vault` instead of long-lived keys (`ADR-0008`).
* **Light local loop:** Keep polyglot JVM/Python SDK builds inside `srx-sandbox` outside `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Beam Effective Today

* Offers a mature `Apache-2.0` unified batch/streaming programming model (`8,751` stars, `v2.79.0`) spanning Java, Python, Go, and TypeScript with pluggable runners.

### 2. How Sharbh Outperforms or Uses It

* **Sandboxed pipeline authoring:** Runs local Beam tests inside `srx-sandbox` and brokers remote runner credentials via `srx-vault` (`srx-exec`, `ADR-0008`).
* **Security checks:** Flags exposed Expansion Services and pickle coders in `srx-verify` and `srx-policy`.
* **Zero polyglot runtime inside `srxd`:** Keeps Sharbh's core binary pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on `cloudpickle`/pickle serialization for untrusted cross-process code transport.
* Exposing unauthenticated cross-language gRPC Expansion Services on shared networks.
* Pulling heavy Gradle polyglot SDK toolchains into local ADE binaries.

---

## Primary Sources

* [apache/beam Repository (Apache-2.0)](https://github.com/apache/beam)
* [Apache Beam Official Site](https://beam.apache.org/)
* [Apache Beam `v2.79.0` Release Notes](https://github.com/apache/beam/releases/tag/v2.79.0)
* [Apache Beam AI Policy](https://github.com/apache/beam/blob/master/AI_POLICY.md)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [Apache Flink Dossier](../flink/README.md)
* [Apache Spark Dossier](../spark/README.md)
* [Apache Arrow Dossier](../arrow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
