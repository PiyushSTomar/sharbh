# BentoML

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [bentoml/BentoML](https://github.com/bentoml/BentoML) *(`bentoml.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** AI app and model-serving framework (`src/`, `tests/`, `docs/`, `examples/`, `bazel/`, `scripts/`, `skills/`, `tools/`, `typings/`, `.claude-plugin/`, `pyproject.toml`, `pdm.lock`, `noxfile.py`, `BUILD.bazel`, `WORKSPACE`, `SECURITY.md`, `GOVERNANCE.md`, `CITATION.cff`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **BentoML** (`bentoml/BentoML`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bentoml/BentoML` | SPDX `Apache-2.0` | release `v1.4.40` | stars `8,994` | pushed `2026-12-10` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `bentoml` CLI runs `serve`, `build`, `containerize`, and deployment packaging. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Server framework packaged into OCI containers. |
| **IDE** | Partial | Ships `.claude-plugin/`, `skills/`, `typings/`, and Python SDK stubs. |
| **Web** | Partial | Exposes HTTP/OpenAPI inference endpoints and Swagger docs; cloud console sits outside OSS repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `8,994` stars, `1,101` forks, and `353` open issues on `bentoml/BentoML`.
* **Agent directories:** Root ships `.claude-plugin/` and `skills/` alongside `.devcontainer/` and `.hyperlint/`.
* **Build manifests:** Uses `pyproject.toml`, `pdm.lock`, `noxfile.py`, `BUILD.bazel`, and `WORKSPACE`.
* **Bento archive manifest:** `bentofile.yaml` drives Dockerfile generation and model packaging, creating critical injection vectors before `v1.4.40`.

---

## Core Concepts and Technical Mechanisms

* **Service runtime (`src/`):** Wraps Python models, LLMs, and multi-model pipelines behind typed HTTP and gRPC endpoints with adaptive batching.
* **Bento packaging (`bentofile.yaml`):** Bundles source code, Python locks, model references, and Docker build instructions into portable archives.
* **Dockerfile generator:** Renders container build templates via Jinja2; unsandboxed templates caused `CVE-2026-35044` SSTI RCE.
* **Cloud deployment setup (`deployment.py`):** Automates cloud runtime setup scripts; incomplete quoting caused `CVE-2026-35043` command injection.
* **Build context packaging (`bentoml build`):** Copies declared files into archives; symlink traversal caused `CVE-2026-40610` information disclosure.
* **Base image & env templating:** `docker.base_image` and `envs[*].name` injection caused `CVE-2026-44345` and `CVE-2026-44346` in `2026-05`.
* **Bazel & PDM toolchain (`BUILD.bazel`, `WORKSPACE`, `bazel/`, `pdm.lock`):** Supports reproducible wheel builds and multi-version CI tests (`noxfile.py`).
* **Skills & editor plugin (`.claude-plugin/`, `skills/`, `typings/`):** Ships typed Python definitions and assistant workflow skills.
* **Examples & docs (`examples/`, `docs/`, `scripts/`, `tools/`):** Provides starter LLM, job queue, and multi-model serving templates.
* **Governance & security (`GOVERNANCE.md`, `SECURITY.md`, `CITATION.cff`):** Documents contributor model and vulnerability reporting contacts.
* **Why Sharbh uses it as Interop:** Sharbh pins `v1.4.40+`, runs `bentoml build` strictly inside `srx-sandbox` on reviewed `bentofile.yaml` inputs, and keeps cloud deploy tokens inside `srx-vault` (`srx-policy`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    Repo["Reviewed bentofile.yaml"] --> Build["bentoml build (srx-sandbox)"]
    Build --> Archive["Bento Archive + OCI Image"]
    Archive --> Serve["BentoML HTTP / gRPC Service"]
    Sharbh["Sharbh / srx-llm"] --> Serve
    Vault["srx-vault Deploy Tokens"] --> Serve
```

---

## Release Notes and Feature Evolution

* **`v1.4.40` (`2026-10-23`, pushed `2026-12-10`, `8,994` stars, `Apache-2.0`):** Latest maintenance release on `main` following the `2026` security patch wave.
* **`v1.4.39` (`2026-05-07`):** Coordinated security patch covering `CVE-2026-44345`, `CVE-2026-44346`, and `CVE-2026-40610`.
* **`v1.4.38` (`2026-04-02`):** Addressed `CVE-2026-35043` and `CVE-2026-35044` in deployment setup and Dockerfile Jinja2 rendering.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package config:** `bentofile.yaml`, `pyproject.toml`, `pdm.lock`, `.python-version-default`, and `.yamllint.yml`.
* **CI & build layout:** `BUILD.bazel`, `WORKSPACE`, `Makefile`, `noxfile.py`, and `.pre-commit-config.yaml`.
* **Trust scope:** Treat third-party `.bento` archives and `bentofile.yaml` manifests as untrusted build inputs requiring `srx-sandbox` isolation.
* **Keybindings:** None; CLI and Python SDK service framework.

---

## Developer Workflow Analysis

1. **Review build manifest:** Inspect `docker.base_image`, `envs[*].name`, and symlink paths inside `bentofile.yaml`.
2. **Build in sandbox:** Execute `bentoml build` inside `srx-sandbox` pinned to `v1.4.40+`.
3. **Broker deploy secrets:** Inject cloud registry and deployment tokens ephemerally via `srx-vault`.
4. **Consume inference API:** Route client traffic through `srx-llm` and `srx-policy` with strict request timeouts (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,994` stars, `1,101` forks, and `353` open issues on `bentoml/BentoML` (`Apache-2.0`).
* **Inference latency, batching throughput, and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-78f9-r8mh-4xm2` / `CVE-2026-44345` (High, `2026-05-07`):** Dockerfile command injection via `docker.base_image`.
* **`GHSA-w2pm-x38x-jp44` / `CVE-2026-44346` (High, `2026-05-07`):** Dockerfile command injection via `envs[*].name` in `bentofile.yaml`.
* **`GHSA-mcfx-4vc6-qgxv` / `CVE-2026-40610` (Medium, `2026-05-07`):** Information disclosure in `bentoml build` via symlink traversal in build context.
* **`GHSA-fgv4-6jr3-jgfw` / `CVE-2026-35043` (Critical, `2026-04-02`):** Incomplete fix command injection in cloud deployment setup script (`deployment.py:1648`).
* **`GHSA-v959-cwq9-7hr6` / `CVE-2026-35044` (High, `2026-04-02`):** Jinja2 SSTI RCE in Dockerfile generation from malicious bento archives.
* **User pain points:** Repeated command-injection fix bypasses across `v1.4.38 -> v1.4.39`, Python dependency bloat, and sensitive build-context symlink handling.

---

## Architectural Trade-offs and Limitations

* **Turnkey Python model packaging vs. template/build attack surface:** Generating Dockerfiles and cloud setup scripts from `bentofile.yaml` speeds deployment, yet Jinja2 SSTI and shell-quoting bugs caused five `2026` advisories.
* **External serving runtime:** Sharbh keeps BentoML strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` Python framework (`8,994` stars, `v1.4.40`) for multi-model and LLM serving. | Five `2026` advisories including critical command injection (`CVE-2026-35043`) and SSTI RCE. |
| Portable bento archive model plus `.claude-plugin/` and typed Python SDK. | Heavy Python/container build footprint and repeated Dockerfile-generation fix bypasses. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `srx-sandbox` and `srx-llm` for isolated model-API packaging. | `KServe`, `Triton`, `vLLM`, and direct OCI builds erode standalone serving share. |
| Clean `Apache-2.0` license fits teams avoiding proprietary inference wrappers. | Repeated `2026` injection CVEs raise enterprise security-review friction. |

* **Strategic takeaway:** Keep BentoML as a pinned `v1.4.40+` `Interop` serving tool built inside `srx-sandbox`, validating `bentofile.yaml` inputs and never passing untrusted `.bento` archives to host shells.

---

## Competitive Positioning and TCO

| Dimension | BentoML (`v1.4.40`) | KServe (`v0.21.0`) | Triton (`v2.76.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `BSD-3-Clause` (source) | Clean-room `Apache-2.0` core |
| Primary focus | Python model APIs & packaging | K8s inference control plane | GPU/edge inference server | Multi-surface Rust ADE |
| Runtime | Python + OCI | Go + Python on K8s | C++ + Python | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS source | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for GPU/CPU container hosting, registry storage, and BentoCloud if adopted.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML engineer:** Wants simple Python definitions that package models and LLM pipelines into reproducible containers.
* **Backend developer:** Wants typed HTTP/gRPC inference APIs with adaptive batching and OpenAPI schemas.
* **Security operator:** Wants safe `bentofile.yaml` validation, symlink confinement, and zero shell-injection templates.
* **Switching costs and lock-in:** Low for underlying model weights and Python logic; moderate for `bentofile.yaml` build pipelines and BentoCloud deployments.

---

## STRIDE Threat Model

| Category | Risk in BentoML (`v1.4.40`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Exposed cloud deploy tokens during builds | Inject short-lived tokens via `srx-vault` |
| **Tampering** | Dockerfile command injection (`CVE-2026-44345`, `CVE-2026-44346`) | Pin `v1.4.40+`; allowlist `bentofile.yaml` fields |
| **Repudiation** | Unrecorded builds of unverified bento archives | Audit build hashes in `srx-telemetry` |
| **Information Disclosure** | Symlink traversal leaks host files (`CVE-2026-40610`) | Run `bentoml build` inside `srx-sandbox` root |
| **Denial of Service** | Unbounded batching or request queue pressure | Enforce HTTP timeouts and concurrency caps |
| **Elevation of Privilege** | Jinja2 SSTI RCE (`CVE-2026-35044`) / setup script (`CVE-2026-35043`) | Never build untrusted archives outside sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Command injection in deploy/Dockerfile (`CVE-2026-35043`, `44345`, `44346`) | Critical | Medium | Build host compromise | Version check (`< v1.4.40`) | Pin `v1.4.40+`; isolate builds in `srx-sandbox` |
| Jinja2 SSTI RCE (`CVE-2026-35044`) | Critical | Low | Host code execution | Archive provenance check | Reject untrusted `.bento` archives |
| Symlink traversal file leak (`CVE-2026-40610`) | Medium | Medium | Secret inclusion in OCI image | Build-context scan | Confinement in `srx-sandbox` + rotate leaked secrets |
| Dependency skew in `pdm.lock` | Medium | Medium | Broken model startup | Lockfile hash check | Rebuild pinned image in CI |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML engineering teams shipping custom Python models, LLM apps, and multi-model pipelines. |
| **Positioning & Messaging** | Markets "the easiest way to serve AI apps and models" (`bentoml.com`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, `bentoml/BentoML` (`8,994` stars), GitHub releases, and BentoCloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); BentoCloud commercial pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Local Python serving and `bentofile.yaml` packaging convert teams toward managed BentoCloud. |
| **Ecosystem, Partnerships & Moats** | Early LLM/serving developer brand, adaptive batching, and `.claude-plugin/` tooling. |
| **Retention, Expansion & Risks** | Packaged bento workflows retain teams; `2026` injection CVEs and `Triton`/`KServe` pressure growth. |

### Sharbh Counter-GTM Playbook

* **Zero shell-templated builds:** Never render container scripts through unsandboxed Jinja2 or unescaped YAML strings (`CVE-2026-35044`, `CVE-2026-44345`).
* **Confined build contexts:** Execute external packagers inside `srx-sandbox` mounts so symlink bugs cannot leak host files (`CVE-2026-40610`).
* **Pure-Rust inference client:** Route remote BentoML APIs through `srx-llm` without pulling Python runtimes into `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes BentoML Effective Today

* Offers a straightforward `Apache-2.0` Python packaging and serving layer (`8,994` stars, `v1.4.40`) for multi-model and LLM inference APIs.

### 2. How Sharbh Outperforms or Uses It

* **Sandboxed external packaging:** Pins `v1.4.40+` inside `srx-verify`, executes builds in `srx-sandbox`, and brokers deploy credentials through `srx-vault` (`ADR-0008`).
* **Policy-gated inference:** Consumes BentoML HTTP/gRPC endpoints via `srx-llm` and `srx-policy`.
* **Zero Python runtime in `srxd`:** Keeps Sharbh's local ADE fast and memory-safe.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Unsandboxed Jinja2 template rendering inside build generators (`CVE-2026-35044`).
* Shell command construction from raw YAML fields (`CVE-2026-35043`, `CVE-2026-44345`, `CVE-2026-44346`).
* Following arbitrary symlinks out of build contexts into packed archives (`CVE-2026-40610`).

---

## Primary Sources

* [bentoml/BentoML Repository (Apache-2.0)](https://github.com/bentoml/BentoML)
* [BentoML Official Site](https://bentoml.com)
* [BentoML `v1.4.40` Release Notes](https://github.com/bentoml/BentoML/releases/tag/v1.4.40)
* [GHSA-78f9-r8mh-4xm2 (`CVE-2026-44345` `docker.base_image` Injection)](https://github.com/bentoml/BentoML/security/advisories/GHSA-78f9-r8mh-4xm2)
* [GHSA-w2pm-x38x-jp44 (`CVE-2026-44346` `envs[*].name` Injection)](https://github.com/bentoml/BentoML/security/advisories/GHSA-w2pm-x38x-jp44)
* [GHSA-mcfx-4vc6-qgxv (`CVE-2026-40610` Symlink Traversal)](https://github.com/bentoml/BentoML/security/advisories/GHSA-mcfx-4vc6-qgxv)
* [GHSA-fgv4-6jr3-jgfw (`CVE-2026-35043` `deployment.py` Injection)](https://github.com/bentoml/BentoML/security/advisories/GHSA-fgv4-6jr3-jgfw)
* [GHSA-v959-cwq9-7hr6 (`CVE-2026-35044` Jinja2 SSTI RCE)](https://github.com/bentoml/BentoML/security/advisories/GHSA-v959-cwq9-7hr6)

---

## Cross-References

* [KServe Dossier](../kserve/README.md)
* [Triton Inference Server Dossier](../triton/README.md)
* [Ray Dossier](../ray/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
