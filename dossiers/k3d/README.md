# k3d

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [k3d-io/k3d](https://github.com/k3d-io/k3d) *(`k3d.io`; formerly `rancher/k3d`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified verbatim, Copyright 2019-2023 Thorsten Klein)
* **Language / Stack:** **Go** local Kubernetes-in-Docker wrapper (`cmd/`, `pkg/`, `proxy/`, `docgen/`, `docs/`, `scripts/`, `tests/`, `tools/`, `vendor/`, `version/`, `main.go`, `go.mod`, `go.sum`, `go.work`, `go.work.sum`, `Dockerfile`, `docker-bake.hcl`, `install.sh`, `deploy-aur.sh`, `mkdocs.yml`, `CLAUDE.md`, `CHANGELOG.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **k3d** (`k3d-io/k3d`, alias `rancher/k3d`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k3d-io/k3d` | SPDX `MIT` | release `v5.9.0` | stars `6,660` | pushed `2026-12-18` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `k3d` Go CLI (`cmd/`, `main.go`) spins up multi-node k3s clusters inside Docker containers. |
| **TUI** | None | Standard CLI flags and status output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `CLAUDE.md` contributor instructions inside the repository. |
| **Web** | None | Documentation via `mkdocs.yml` and `k3d.io`. |
| **Mobile** | None | Workstation/CI CLI tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,660` stars, `560` forks, and `249` open issues on `k3d-io/k3d` (`main` branch).
* **Verified redirect alias:** `rancher/k3d` redirects to `k3d-io/k3d`.
* **Verified release cadence:** `v5.9.0` (`2026-06-02`), preceded by `v5.9.0-rc.0` (`2025-10-01`) and `v5.8.3` (`2025-02-15`), with recent pushes on `2026-12-18`.
* **Go workspace layout:** Ships `go.work`, `go.work.sum`, `proxy/` companion module, and `vendor/`.

---

## Core Concepts and Technical Mechanisms

* **k3s-in-Docker orchestration (`cmd/`, `pkg/`, `main.go`):** Wraps CNCF k3s server and agent nodes inside lightweight Docker containers for fast local clusters.
* **Built-in load-balancer proxy (`proxy/`):** Routes external host traffic cleanly into multi-node k3d clusters through a separate Go module (`go.work`).
* **Multi-module workspace (`go.work`, `go.work.sum`):** Coordinates main CLI builds with the `proxy/` binary cleanly.
* **Vendored dependency tree (`vendor/`):** Pins Go dependencies locally inside the repository for deterministic offline builds.
* **Container & bake builds (`Dockerfile`, `docker-bake.hcl`):** Automates reproducible container images across architectures.
* **Generated CLI docs (`docgen/`, `docs/`, `mkdocs.yml`):** Publishes synchronized flag and command references automatically.
* **Packaging installers (`install.sh`, `deploy-aur.sh`, `scripts/`):** Supports curl-based installation and Arch Linux AUR publishing.
* **Integration test harness (`tests/`):** Validates cluster lifecycle, networking, and registry operations end to end.
* **Version & release ledger (`version/`, `CHANGELOG.md`):** Tracks `v5.x` releases and breaking changes transparently.
* **Agent guidance (`CLAUDE.md`):** Documents repository conventions for AI-assisted contributors.
* **Why Sharbh uses it as Interop:** Sharbh executes pure-Rust ADE tasks without requiring Docker or Kubernetes locally, and invokes **`MIT`** `k3d` strictly out-of-process when developers test Kubernetes manifests or operators in ephemeral dev clusters (`ADR-0008`).

```mermaid
flowchart LR
    Dev["Developer / CI (srx-sandbox)"] --> CLI["k3d CLI (cmd/ + pkg/, v5.9.0, MIT)"]
    CLI --> Docker["Docker Engine"]
    Docker --> Proxy["k3d Proxy Load Balancer (proxy/)"]
    Proxy --> Srv["k3s Server Container(s)"]
    Srv --> Agt["k3s Agent Container(s)"]
```

---

## Release Notes and Feature Evolution

* **`v5.9.0` (`2026-06-02`, pushed `2026-12-18`, `6,660` stars, `MIT`):** Latest minor release after `v5.9.0-rc.0` (`2025-10-01`) and `v5.8.3` (`2025-02-15`).
* **Moderate release tempo:** Roughly annual major/minor milestones paired with ongoing `2026-12-18` branch maintenance.
* **Stable backlog (`249` open issues, `560` forks):** Mature local-cluster utility widely embedded in CI pipelines.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `go.mod`, `go.work`, `docker-bake.hcl`, `mkdocs.yml`, `version/`, and `CHANGELOG.md`.
* **Security scope:** Never mount host Docker sockets inside autonomous coding agents; generate ephemeral kubeconfigs inside scoped temp directories with credentials protected by `srx-vault`.
* **Keybindings:** None; headless CLI wrapper.

---

## Developer Workflow Analysis

1. **Spin up disposable dev cluster:** Invoke `k3d` outside `srx-sandbox` (or inside dedicated CI runners) to boot a local multi-node k3s cluster.
2. **Test manifests and operators:** Validate Helm charts, CRDs, or `chaos-mesh` experiments locally before staging pushes.
3. **Teardown cleanly:** Delete disposable clusters right after verification to reclaim host RAM.
4. **Record receipts:** Log k3d image digest and test pass state in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,660` stars, `560` forks, and `249` open issues on `k3d-io/k3d` (`MIT`).
* **Cluster startup latency and RAM vs. `kind`/`minikube`:** `Unmeasured` inside the Sharbh benchmark harness.
* **Multi-node proxy overhead:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Privileged Docker requirement:** Running k3s-in-Docker requires privileged container flags and Docker daemon access, increasing host blast radius if exposed to untrusted agents.
* **Slower release cadence:** Gap between `v5.8.3` (`2025-02-15`) and `v5.9.0` (`2026-06-02`) leaves open issues (`249`) waiting longer than faster-moving peers.
* **Remote installer script (`install.sh`):** Piping curl to shell bypasses verifiable package checksum checks unless pinned.

---

## Architectural Trade-offs and Limitations

* **Fast k3s boot vs. Docker dependency:** Starts far faster than heavy VMs (`minikube`), yet requires a running Docker daemon on the host.
* **Built-in `proxy/` LB vs. extra module complexity:** Simplifies local ingress testing at the cost of maintaining `go.work` and custom load-balancer images.
* **External `Interop` vs. embedded Rust:** Sharbh avoids pulling Docker/Go dependencies into `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`MIT`** k3s-in-Docker CLI (`6,660` stars, `v5.9.0`). | Requires privileged Docker daemon access. |
| Built-in `proxy/` load balancer + `docgen/` + `vendor/`. | Slow minor release tempo (`249` open issues). |

| Opportunities | Threats |
| :--- | :--- |
| Fast ephemeral testbed for Kubernetes CI and chaos labs. | `kind`, `k0s`, and `vcluster` compete tightly for local K8s. |
| Redirect preservation (`rancher/k3d`) retains ecosystem links. | Docker Desktop licensing drives teams toward rootless peers. |

* **Strategic takeaway:** Keep `k3d` as a clean **`MIT`** **`Interop`** option for fast local k3s CI testing while protecting Sharbh core agents from privileged Docker sockets.

---

## Competitive Positioning and TCO

| Dimension | k3d (`v5.9.0`) | Minikube (`minikube`) | k0s (`v1.37.4+k0s.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** (docs `CC-BY-SA-4.0`) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (k3s in Docker) | Go (VM/Docker drivers) | Go (single binary) | Pure Rust (`srx-sandbox`) |
| Load balancer | Bundled `proxy/` | Addon tunnel | External / node | Local IPC only |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license cost; teams fund local Docker RAM/CPU and optional commercial Docker Desktop seats where applicable.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kubernetes developer:** Wants rapid disposable multi-node clusters inside CI or local workstations.
* **Platform engineer:** Wants built-in load-balancer routing (`proxy/`) and local registry support for testing Helm charts.
* **Security operator:** Needs ephemeral kubeconfigs isolated from production credentials and restricted Docker socket access.
* **Switching costs and lock-in:** Low — standard Kubernetes manifests and kubeconfigs move cleanly to `kind`, `k0s`, or `minikube`.

---

## STRIDE Threat Model

| Category | Risk in k3d (`v5.9.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered `install.sh` curl-pipe script | Pin verified binary checksums in `srx-verify` |
| **Tampering** | Untrusted k3s image tag pulled mutable | Pin immutable image digests in `srx-verify` |
| **Repudiation** | Unrecorded ephemeral cluster test runs | Archive test receipts inside `srx-verify` |
| **Information Disclosure** | Ephemeral kubeconfig mixed with prod config | Isolate kubeconfig paths; guard prod creds in `srx-vault` |
| **Denial of Service** | Forgotten dev clusters exhaust host RAM | Enforce automatic teardown timeouts via `srx-policy` |
| **Elevation of Privilege** | Privileged container escapes to Docker host | Run `k3d` outside `srx-sandbox` on isolated CI runners |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Prod kubeconfig overwritten accidentally | High | Low | Wrong cluster mutated | Context check | Always pass isolated temp kubeconfig path |
| Docker daemon unavailable | Medium | Medium | CI test fails to start | Pre-flight check | Fall back to `k0s` or dedicated CI runner |
| Port conflict on `proxy/` bind | Low | Medium | Cluster create aborts | Bind error | Allocate ephemeral host port |
| Stale `vendor/` dep carries CVE | Medium | Low | Local/CI tool exposure | `osv-scanner` | Upgrade to patched `k3d` tag |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes developers, Helm authors, and CI pipelines needing fast multi-node k3s clusters. |
| **Positioning & Messaging** | Markets "Little helper to run CNCF's k3s in Docker" (`k3d.io`). |
| **Distribution & Acquisition Channels** | Distributed via `k3d-io/k3d` (`6,660` stars), `rancher/k3d` redirect, `install.sh`, and AUR (`deploy-aur.sh`). |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Lightweight k3s speed drives rapid adoption inside local dev docs and CI templates. |
| **Ecosystem, Partnerships & Moats** | Strong k3s/Rancher heritage, `proxy/` LB module, and simple CLI UX. |
| **Retention, Expansion & Risks** | Low switching cost keeps users pragmatic between `k3d`, `kind`, and `vcluster`. |

### Sharbh Counter-GTM Playbook

* **Zero mandatory Docker dep:** Keep Sharbh local dev loops fast in pure Rust with zero required Kubernetes cluster.
* **Safe kubeconfig isolation:** Never mix ephemeral dev kubeconfigs with production credentials stored in `srx-vault`.
* **Receipt-backed cluster tests:** Track exact `k3d` and k3s image digests inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes k3d Effective Today

* Combines a compact **`MIT`** Go CLI (`6,660` stars, `v5.9.0`), built-in `proxy/` load balancer, `vendor/` offline builds, and fast CNCF k3s multi-node clusters.

### 2. How Sharbh Outperforms or Uses It

* **Optional CI/dev-cluster `Interop`:** Drives `k3d` strictly out-of-process for Kubernetes manifest testing while keeping `srxd` Docker-free (`ADR-0008`).
* **Credential hygiene:** Isolates dev kubeconfigs away from production tokens vaulted inside `srx-vault`.
* **Pinned provenance:** Records exact k3s/k3d image digests inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring privileged Docker daemon access inside coding-agent sandboxes.
* Piping unverified remote `install.sh` scripts instead of signed package artifacts.
* Slow minor release cycles allowing multi-quarter issue accumulation (`249` issues).

---

## Primary Sources

* [k3d-io/k3d Repository (MIT)](https://github.com/k3d-io/k3d)
* [k3d Official Site](https://k3d.io/)
* [k3d `v5.9.0` Release Notes](https://github.com/k3d-io/k3d/releases/tag/v5.9.0)
* [k3d `LICENSE` (MIT)](https://github.com/k3d-io/k3d/blob/main/LICENSE)

---

## Cross-References

* [k0s Dossier](../k0s/README.md)
* [Minikube Dossier](../minikube/README.md)
* [vcluster Dossier](../vcluster/README.md)
* [Containerlab Dossier](../containerlab/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
