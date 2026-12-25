# ClearML

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [clearml/clearml](https://github.com/clearml/clearml) *(`clear.ml/docs`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** MLOps and LLMOps SDK (`clearml/`, `docs/`, `examples/`, `requirements.txt`, `dev-requirements.txt`, `lint-requirements.txt`, `setup.py`, `setup.cfg`, `.flake8`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`, `_config.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ClearML** (`clearml/clearml`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `clearml/clearml` | SPDX `Apache-2.0` | release `v2.4.2` | stars `6,990` | pushed `2026-12-22` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `clearml-init`, `clearml-data`, `clearml-task`, and SDK automation helpers. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Python SDK reporting to an external ClearML server. |
| **IDE** | Partial | Python SDK integrates directly with training scripts and notebooks (`examples/`). |
| **Web** | Partial | Web experiment UI ships inside separate server repository, not this Python SDK repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect aliases:** `allegroai/clearml` and `allegroai/trains` both redirect on GitHub to `clearml/clearml`.
* **Verified repository scale:** `6,990` stars, `831` forks, and `465` open issues on `clearml/clearml`.
* **Plaintext local config risk:** `clearml-init` writes API keys and secrets to plaintext `~/clearml.conf`.
* **Auto-capture hygiene:** Automatic `git diff`, installed-package, and environment-variable capture can accidentally leak secrets into remote experiment logs.

---

## Core Concepts and Technical Mechanisms

* **Experiment tracking SDK (`clearml/`):** Intercepts metrics, logs, hyperparameters, models, and artifacts from PyTorch, TensorFlow, and scikit-learn scripts automatically.
* **Plaintext credential config (`~/clearml.conf`):** Stores ClearML server API credentials locally in plaintext unless replaced by env injection from `srx-vault`.
* **Automatic git-diff & env capture:** Uploads uncommitted repository diffs and selected environment metadata to the remote tracking server.
* **Artifact & model registry:** Logs pickled/serialized Python outputs to external S3/GCS/server stores for remote reproduction.
* **Remote agent execution:** Works with companion ClearML Agent workers that clone Git commits and replay environments automatically.
* **Packaging metadata (`setup.py`, `setup.cfg`, `requirements.txt`):** Manages Python SDK distribution on PyPI (`PyPI v2.4.2`).
* **Dev & lint tooling (`dev-requirements.txt`, `lint-requirements.txt`, `.flake8`):** Configures CI testing and style checks.
* **Examples & docs (`examples/`, `docs/`, `_config.yml`):** Demonstrates pipelines, data versioning, hyperparameter optimization, and serving hooks.
* **Governance & security (`SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`):** Documents issue reporting and disclosure process.
* **Fast patch cadence (`v2.4.0 -> v2.4.1 -> v2.4.2`):** Ships multiple December `2026` PyPI updates within a single week.
* **Why Sharbh uses it as Interop:** Sharbh dispatches ClearML runs via `srx-exec` with secret-scrubbed environments (`srx-vault` instead of `~/clearml.conf`), disables unreviewed remote pickle artifact execution inside `srx-sandbox`, and audits auto-capture env leaks (`srx-policy`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    Script["Sharbh / srx-exec (Scrubbed Env)"] --> SDK["clearml/ Python SDK v2.4.2"]
    Vault["srx-vault API Creds"] --> SDK
    SDK --> Server["External ClearML Server"]
    SDK --> Store["Object Store (Artifacts)"]
    Server --> Worker["Remote Agent (srx-sandbox)"]
```

---

## Release Notes and Feature Evolution

* **`v2.4.2` (`2026-12-13`, pushed `2026-12-22`, `6,990` stars, `Apache-2.0`):** Latest PyPI SDK release in the `2.4.x` line.
* **Preceding tags:** `v2.4.1` (`2026-12-10`) and `v2.4.0` (`2026-12-08`) show rapid patch iteration.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config paths:** `~/clearml.conf`, environment variables (`CLEARML_API_*`), `setup.cfg`, and `requirements.txt`.
* **Trust scope:** Never store long-lived API secrets in plaintext `~/clearml.conf` or let auto-capture upload sensitive env vars or uncommitted secret diffs.
* **Keybindings:** None; Python SDK and CLI wrappers.

---

## Developer Workflow Analysis

1. **Scrub environment:** Remove unrelated tokens before invoking `clearml` scripts so auto-capture never leaks secrets.
2. **Inject API auth:** Supply ClearML credentials ephemerally from `srx-vault` instead of plaintext `~/clearml.conf`.
3. **Isolate remote artifacts:** Load unverified pickled artifacts only inside `srx-sandbox`.
4. **Verify pins:** Track exact `clearml==2.4.2` PyPI version inside `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,990` stars, `831` forks, and `465` open issues on `clearml/clearml` (`Apache-2.0`).
* **Logging latency and SDK memory overhead:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `clearml/clearml` GitHub repository endpoint as of `2026-12-26`.
* **Plaintext `~/clearml.conf` risk:** Local API keys sit unencrypted on disk where local malware or misconfigured backups can read them.
* **Secret leak via auto-capture:** Uncommitted `git diff` snapshots and environment variables uploaded to shared servers risk exposing secrets.
* **Pickle deserialization across agents:** Remote workers deserializing shared pickled artifacts risk RCE when storage ACLs are loose.
* **User pain points:** Separate server/agent repos needed for full MLOps stack, `465` open issues, and surprising implicit monkey-patching behavior inside `clearml/`.

---

## Architectural Trade-offs and Limitations

* **Zero-boilerplate auto-logging vs. implicit secret capture:** Intercepting training runs in two lines simplifies experimentation, yet automatic `git diff`/env logging and plaintext `~/clearml.conf` demand strict scrubbing.
* **External MLOps SDK:** Sharbh keeps ClearML strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` SDK (`6,990` stars, `v2.4.2`) with low-friction auto-logging. | Plaintext `~/clearml.conf` credentials and secret-leak risk via auto-capture. |
| Broad PyTorch/ML ecosystem reach and active December `2026` release cadence. | Implicit monkey-patching, `465` open issues, and separate server repo ops. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` alternative for teams avoiding hosted-only trackers. | `ZenML`, `MLflow`, and `Metaflow` compete across MLOps tracking and orchestration. |
| Pairs safely with `srx-vault` and scrubbed `srx-exec` sandboxes. | Remote pickle artifacts and leaked diffs deter high-security enterprises. |

* **Strategic takeaway:** Run ClearML strictly as an `Interop` SDK inside scrubbed `srx-exec` environments with `srx-vault` credentials, disabling unreviewed remote pickle execution.

---

## Competitive Positioning and TCO

| Dimension | ClearML (`v2.4.2`) | ZenML (`0.100.0`) | Metaflow (`2.19.41`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | MLOps tracking & orchestration | Pluggable ML/agent stacks | FlowSpec ML DAGs | Multi-surface Rust ADE |
| Runtime | Python SDK (+ ext server) | Python + server | Python + R | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams operate separate ClearML server stacks, artifact object stores, GPU agent workers, and optional commercial enterprise tiers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML engineer:** Wants automatic experiment tracking, hyperparameter logging, and reproducible remote GPU runs.
* **Research developer:** Wants simple `clearml/` SDK hooks that work inside existing training scripts and notebooks.
* **Security operator:** Wants scrubbed env/diff logging, vaulted API keys (no plaintext `~/clearml.conf`), and sandboxed artifact loads.
* **Switching costs and lock-in:** Low for raw training code; moderate to high for logged experiment history, datasets, and ClearML Agent queue configs.

---

## STRIDE Threat Model

| Category | Risk in ClearML (`v2.4.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Plaintext API keys in `~/clearml.conf` | Broker ephemeral creds via `srx-vault` |
| **Tampering** | Poisoned pickled artifact in shared store | Verify digests; load inside `srx-sandbox` |
| **Repudiation** | Shared API key task submissions | Attribute runs inside `srx-telemetry` |
| **Information Disclosure** | Auto-capture uploads `git diff` / env secrets | Scrub env vars and diff secrets before dispatch |
| **Denial of Service** | Heavy log/artifact spam fills tracking server | Cap upload rates and artifact retention |
| **Elevation of Privilege** | Remote agent executes unreviewed repo commit | Require signed PR review + `srx-sandbox` worker |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Secret leaked via auto-captured env/`git diff` | High | Medium | Credential exposure on server | Pre-run secret scrub | Rotate leaked creds; tighten capture filters |
| Plaintext `~/clearml.conf` theft | High | Medium | Full ClearML project takeover | File/secret scan | Delete plaintext file; use `srx-vault` |
| Poisoned pickle artifact RCE | Critical | Low | Agent/host compromise | Storage ACL audit | Isolate loads inside `srx-sandbox` |
| Unintended monkey-patch regression | Medium | Medium | Broken training script | Pin `v2.4.2` CI test | Pin SDK version and isolate env |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML/LLMOps teams unifying experiment tracking, data management, and GPU scheduling. |
| **Positioning & Messaging** | Markets "Experiment Management, Data Management, Pipeline, Orchestration, Scheduling & Serving" (`clear.ml`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, `clearml/clearml` (`6,990` stars), Docker server, and ClearML Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); ClearML Enterprise/Cloud pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Two-line Python SDK onboarding converts research teams into paid enterprise governance. |
| **Ecosystem, Partnerships & Moats** | Legacy `Trains` lineage (`allegroai/trains`), strong auto-logging UX, and end-to-end suite. |
| **Retention, Expansion & Risks** | Accumulated experiment logs retain teams; `ZenML` and `MLflow` compete directly. |

### Sharbh Counter-GTM Playbook

* **Explicit telemetry consent:** Sharbh never silently uploads uncommitted `git diff` patches or ambient env vars (`srx-policy`).
* **Zero plaintext config secrets:** Use `srx-vault` OS-keyring-backed injection instead of `~/clearml.conf`.
* **Pure-Rust local control:** Keep `srxd` free of Python monkey-patching SDKs (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes ClearML Effective Today

* Offers a mature `Apache-2.0` Python MLOps/LLMOps SDK (`6,990` stars, `v2.4.2`) with low-friction experiment tracking and rapid PyPI updates.

### 2. How Sharbh Outperforms or Uses It

* **Scrubbed interop execution:** Runs ClearML jobs via `srx-exec` with secret-scrubbed environments and `srx-vault` API injection (`ADR-0008`).
* **Sandboxed artifact reads:** Isolates unverified pickled outputs inside `srx-sandbox`.
* **Zero ambient patching in `srxd`:** Keeps Sharbh's runtime explicit and pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Storing unencrypted API credentials in plaintext `~/clearml.conf`.
* Auto-capturing uncommitted `git diff` patches and ambient environment variables to remote servers.
* Passing pickled Python artifacts blindly across shared remote workers.

---

## Primary Sources

* [clearml/clearml Repository (Apache-2.0)](https://github.com/clearml/clearml)
* [ClearML Documentation](https://clear.ml/docs)
* [ClearML `v2.4.2` Release Notes](https://github.com/clearml/clearml/releases/tag/v2.4.2)
* [ClearML Security Policy](https://github.com/clearml/clearml/blob/master/SECURITY.md)

---

## Cross-References

* [ZenML Dossier](../zenml/README.md)
* [Metaflow Dossier](../metaflow/README.md)
* [DVC Dossier](../dvc/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
