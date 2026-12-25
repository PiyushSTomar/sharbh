# DVC

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [treeverse/dvc](https://github.com/treeverse/dvc) *(`dvc.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** data versioning and ML experiment CLI (`dvc/`, `tests/`, `pyproject.toml`, `.pre-commit-hooks.yaml`, `.dvc/`, `.dvcignore`, `CITATION.cff`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `README.rst`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **DVC** (`treeverse/dvc`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `treeverse/dvc` | SPDX `Apache-2.0` | release `3.68.0` | stars `16,066` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dvc` command suite for `add`, `push`, `pull`, `repro`, and experiment tracking. |
| **TUI** | Partial | Terminal progress bars and tabular experiment comparison output. |
| **Desktop GUI** | None | No native desktop app (companion VS Code extension exists separately). |
| **IDE** | Partial | Ships `.pre-commit-hooks.yaml` and integrates with Git repositories and external editors. |
| **Web** | None | Core OSS CLI has no built-in web server. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `iterative/dvc` redirects on GitHub to `treeverse/dvc`.
* **Verified repository scale:** `16,066` stars, `1,367` forks, and `261` open issues on `treeverse/dvc`.
* **Security patch date:** `3.68.0` shipped `2026-12-25` alongside medium advisory `GHSA-q99v-x3gx-qh5f` (path traversal on `dvc pull`).
* **Local config overrides:** Reads `.dvc/config.local` for per-developer credentials and remote overrides, requiring careful secret hygiene.

---

## Core Concepts and Technical Mechanisms

* **Git-backed data pointers (`dvc/`, `.dvc/`):** Commits tiny `.dvc` metadata hash files in Git while storing large blobs in S3, GCS, Azure, SSH, or HTTP remotes.
* **Ignore rules (`.dvcignore`):** Excludes irrelevant workspace paths during directory hashing and pipeline scans.
* **Content-addressed remote cache:** Deduplicates datasets and model weights by content hash across branches and experiments.
* **Reproducible pipelines (`dvc.yaml` / `repro`):** Tracks stage dependencies, parameters, metrics, and outputs in a deterministic DAG.
* **Experiment tracking:** Records lightweight parameter/metric runs without bloating Git branch lists.
* **Remote directory traversal bug (`GHSA-q99v-x3gx-qh5f`, `2026-12-25`):** `dvc pull` accepted traversal `relpath` entries inside remote directory cache objects, writing files outside the repository.
* **Git hooks (`.pre-commit-hooks.yaml`):** Validates `.dvc` pointer consistency and metadata before commits land.
* **Packaging & metadata (`pyproject.toml`, `CITATION.cff`, `.zenodo.json`):** Manages Python packaging and academic citation records.
* **Test suite (`tests/`):** Covers remote adapters, cache locking, and pipeline DAG execution.
* **Mailmap & governance (`.mailmap`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`):** Documents contributor attribution and maintenance workflow.
* **Why Sharbh uses it as Interop:** Sharbh pins `dvc >= 3.68.0` (fixing `GHSA-q99v-x3gx-qh5f`), runs `dvc pull` / `dvc repro` inside workspace-bounded `srx-sandbox` mounts, and brokers remote credentials via `srx-vault` instead of `.dvc/config.local` (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Git["Git Repo (.dvc / dvc.yaml)"] --> CLI["dvc >= 3.68.0 (srx-sandbox)"]
    CLI --> Cache["Local Cache (.dvc/cache)"]
    CLI --> Remote["Remote Store (S3 / GCS / SSH)"]
    Vault["srx-vault Ephemeral Creds"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`3.68.0` (`2026-12-25`, pushed `2026-12-25`, `16,066` stars, `Apache-2.0`):** Latest release shipping alongside path-traversal advisory `GHSA-q99v-x3gx-qh5f`.
* **Preceding tags:** `3.67.1` (`2026-03-31`) and `3.67.0` (`2026-03-14`) show active maintenance under `treeverse/dvc`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository config:** `.dvc/config`, `.dvc/config.local`, `.dvcignore`, `pyproject.toml`, and `.pre-commit-hooks.yaml`.
* **Trust scope:** Never trust arbitrary remote directory cache objects or untrusted `dvc.yaml` shell commands outside `srx-sandbox`.
* **Credential hygiene:** Keep secrets out of `.dvc/config.local`; inject ephemeral tokens at runtime through `srx-vault`.
* **Keybindings:** None; CLI-first workflow.

---

## Developer Workflow Analysis

1. **Pin safe CLI:** Verify `dvc >= 3.68.0` inside `srx-verify` to remediate `GHSA-q99v-x3gx-qh5f`.
2. **Pull datasets safely:** Run `dvc pull` inside workspace-bounded `srx-sandbox` mounts so traversal paths cannot escape the repo.
3. **Run pipelines:** Execute `dvc repro` with ephemeral remote credentials injected by `srx-vault`.
4. **Commit pointers:** Track `.dvc` and `dvc.yaml` metadata in Git while excluding large binaries from commits (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,066` stars, `1,367` forks, and `261` open issues on `treeverse/dvc` (`Apache-2.0`).
* **Large-file transfer throughput and cache RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-q99v-x3gx-qh5f` (Medium, `2026-12-25`, no CVE):** `dvc pull` accepts traversal relpaths in remote directory cache objects, allowing files to be created outside the repository.
* **Shell command execution in `dvc.yaml`:** Running `dvc repro` on untrusted repositories executes arbitrary stage commands.
* **Plaintext local credentials:** Storing cloud or SSH tokens in `.dvc/config.local` risks accidental leakage on shared workstations.
* **User pain points:** Slow Python startup for large repositories, complex remote credential flags across cloud backends, and organization rename transition (`iterative/dvc -> treeverse/dvc`).

---

## Architectural Trade-offs and Limitations

* **Git-native data versioning vs. Python CLI & traversal risk:** Committing content-addressed pointers fits Git workflows cleanly, yet `GHSA-q99v-x3gx-qh5f` proves remote cache metadata needs strict canonical path confinement.
* **External data-versioning tool:** Sharbh keeps DVC strictly as an external `Interop` CLI.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` CLI (`16,066` stars, `3.68.0`) integrating tightly with Git. | `GHSA-q99v-x3gx-qh5f` path traversal on remote directory cache pulls. |
| Broad object-storage remote support and deterministic `repro` DAGs. | Slow Python CLI overhead on large repos and plaintext `.dvc/config.local` habit. |

| Opportunities | Threats |
| :--- | :--- |
| Clean Git-pointer model pairs naturally with `srx-vcs` worktrees. | Open lakehouse formats (`Iceberg`, `Hudi`, `Delta`) and `Git LFS` compete on large data. |
| Sandboxed `dvc pull` gives safe ML dataset hydration inside `srx-sandbox`. | Remote cache tampering risks if teams stay below `3.68.0`. |

* **Strategic takeaway:** Keep DVC as a pinned `>= 3.68.0` `Interop` CLI executed inside workspace-bounded `srx-sandbox` mounts with credentials injected by `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | DVC (`3.68.0`) | Metaflow (`2.19.41`) | Apache Hudi (`release-1.2.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Git data versioning & ML CLI | ML/AI FlowSpec DAGs | Incremental lakehouse format | Multi-surface Rust ADE |
| Runtime | Python CLI | Python + R | Java / Spark / Flink | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for object-storage remotes (S3/GCS/Azure), egress bandwidth, and CI runner compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML engineer:** Wants Git-tracked dataset versions and reproducible training pipelines without committing multi-GB blobs.
* **Research developer:** Wants simple CLI experiment comparisons tied directly to Git commits.
* **Security operator:** Wants path-traversal protection (`>= 3.68.0`), sandboxed `repro`, and vaulted remote tokens.
* **Switching costs and lock-in:** Low for underlying blobs stored in standard S3/GCS buckets; moderate for `dvc.yaml` DAGs and `.dvc` pointer history.

---

## STRIDE Threat Model

| Category | Risk in DVC (`3.68.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Plaintext tokens in `.dvc/config.local` | Inject ephemeral credentials via `srx-vault` |
| **Tampering** | Path traversal relpaths (`GHSA-q99v-x3gx-qh5f`) | Pin `>= 3.68.0`; enforce `srx-sandbox` root mount |
| **Repudiation** | Unlogged manual cache pushes to shared remotes | Audit remote operations in `srx-telemetry` |
| **Information Disclosure** | Overbroad remote bucket read permissions | Scope bucket IAM read-only per project |
| **Denial of Service** | Huge dataset pulls exhaust local disk | Enforce workspace disk quotas in `srx-sandbox` |
| **Elevation of Privilege** | Untrusted `dvc.yaml` commands during `dvc repro` | Require approval and sandbox untrusted repos |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Remote cache path traversal (`GHSA-q99v-x3gx-qh5f`) | High | Medium | Arbitrary file write outside repo | Version check (`< 3.68.0`) | Upgrade to `3.68.0+`; run in `srx-sandbox` |
| Untrusted `dvc.yaml` stage execution | High | Medium | Host compromise on `repro` | Repo trust check | Require explicit approval + sandbox |
| Credential leak from `.dvc/config.local` | Medium | Medium | Object-storage compromise | Secret scan | Rotate keys; move creds to `srx-vault` |
| Disk exhaustion on large `dvc pull` | Medium | High | Broken local workspace | Disk quota monitor | Prune `.dvc/cache`; pull selective paths |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML engineers and data-science teams versioning datasets and experiments alongside Git. |
| **Positioning & Messaging** | Markets "Data Versioning and ML Experiments" built around Git workflows (`dvc.org`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, Homebrew, `treeverse/dvc` (`16,066` stars), and VS Code ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); companion commercial studio pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Zero-server Git CLI adoption pulls teams into shared remotes and optional Studio governance. |
| **Ecosystem, Partnerships & Moats** | Strong Git-native developer brand (`16,066` stars) and broad storage-backend support. |
| **Retention, Expansion & Risks** | Existing `.dvc` histories retain teams; lakehouse tables and `Git LFS` compete directly. |

### Sharbh Counter-GTM Playbook

* **Confined remote hydration:** Wrap untrusted pulls in `srx-sandbox` mounts so remote metadata bugs cannot escape the repo (`GHSA-q99v-x3gx-qh5f`, `ADR-0008`).
* **Zero plaintext local configs:** Replace `.dvc/config.local` secrets with `srx-vault` ephemeral credentials.
* **Fast Rust Git core:** Keep `srx-vcs` pure Rust and treat DVC strictly as an external `Interop` CLI.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes DVC Effective Today

* Provides a widely adopted `Apache-2.0` Git-native CLI (`16,066` stars, `3.68.0`) for content-addressed data pointers, reproducible DAGs, and ML experiments.

### 2. How Sharbh Outperforms or Uses It

* **Sandboxed CLI interop:** Pins `dvc >= 3.68.0` inside `srx-verify` and runs `dvc pull`/`dvc repro` within workspace-bounded `srx-sandbox` mounts (`ADR-0008`).
* **Vaulted remote credentials:** Injects temporary storage tokens from `srx-vault` instead of `.dvc/config.local`.
* **Pure-Rust VCS core:** Keeps Sharbh's Git/worktree engine (`srx-vcs`) fast and memory-safe.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting unvalidated relative traversal paths from remote cache manifests (`GHSA-q99v-x3gx-qh5f`).
* Storing plaintext cloud/SSH credentials inside local repository override files (`.dvc/config.local`).
* Executing untrusted pipeline stage shell commands without sandbox boundaries.

---

## Primary Sources

* [treeverse/dvc Repository (Apache-2.0)](https://github.com/treeverse/dvc)
* [DVC Official Site](https://dvc.org)
* [DVC `3.68.0` Release Notes](https://github.com/treeverse/dvc/releases/tag/3.68.0)
* [GHSA-q99v-x3gx-qh5f (`dvc pull` Path Traversal)](https://github.com/treeverse/dvc/security/advisories/GHSA-q99v-x3gx-qh5f)

---

## Cross-References

* [Metaflow Dossier](../metaflow/README.md)
* [Apache Hudi Dossier](../hudi/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
