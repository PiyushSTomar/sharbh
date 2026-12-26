# Containerlab

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [srl-labs/containerlab](https://github.com/srl-labs/containerlab) *(`containerlab.dev`)*
* **Access & License:** Open-source permissive, **`BSD-3-Clause`** (`LICENSE` verified verbatim, Copyright 2021 Nokia)
* **Language / Stack:** **Go** container-based networking lab orchestrator (`cmd/`, `core/`, `nodes/`, `links/`, `runtime/`, `labruntime/`, `netconf/`, `netem/`, `mgmt/`, `capture/`, `cert/`, `virt/`, `schemas/`, `lab-examples/`, `tests/`, `docs/`, `main.go`, `go.mod`, `go.sum`, `flake.nix`, `flake.lock`, `get.sh`, `goreleaser.dockerfile`, `mkdocs.yml`, `pyproject.toml`, `uv.lock`, `AGENTS.md`, `.cursor/`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Containerlab** (`srl-labs/containerlab`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `srl-labs/containerlab` | SPDX `BSD-3-Clause` | release `v0.83.0` | stars `3,036` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `containerlab` (`cmd/`, `main.go`) deploys declarative multi-node network topologies over container runtimes. |
| **TUI** | None | CLI topology lifecycle and packet-capture helper output. |
| **Desktop GUI** | None | No bundled desktop app. |
| **IDE** | Partial | Ships `.devcontainer/`, `.cursor/`, and `AGENTS.md` contributor metadata. |
| **Web** | None | Docs built via `mkdocs.yml` at `containerlab.dev`. |
| **Mobile** | None | Linux networking lab CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,036` stars, `545` forks, and `32` open issues on `srl-labs/containerlab` (`main` branch).
* **Verified release cadence:** `v0.83.0` (`2026-11-07`), preceded by `v0.82.0` (`2026-10-23`) and `v0.81.1` (`2026-10-15`), pushed `2026-12-24`.
* **Rich networking modules:** Dedicated packages for `netconf/`, `netem/`, `capture/`, `cert/`, `links/`, `nodes/`, and `virt/`.
* **Reproducible build & schema checks:** Root tracks `schemas/`, `flake.nix`, `flake.lock`, `goreleaser.dockerfile`, `pyproject.toml`, and `uv.lock`.

---

## Core Concepts and Technical Mechanisms

* **Declarative lab engine (`core/`, `cmd/`, `main.go`):** Orchestrates multi-vendor containerized router and host topologies from version-controlled YAML definitions.
* **Plug-in node & link abstractions (`nodes/`, `links/`):** Separates network OS adapters from veth-pair point-to-point wiring cleanly.
* **Runtime abstraction layer (`runtime/`, `labruntime/`):** Decouples lab scheduling across container backends uniformly.
* **Network impairment & telemetry (`netem/`, `capture/`):** Injects latency/packet loss and captures live traffic directly from lab interfaces.
* **Management & certificate automation (`mgmt/`, `cert/`, `netconf/`):** Automates lab management bridges, TLS CA issuance, and NETCONF interactions.
* **VM-node bridging (`virt/`):** Extends container topologies cleanly to virtualized network appliances where needed.
* **Topology validation (`schemas/`, `lab-examples/`):** Provides formal schemas and runnable reference labs for reproducible verification.
* **Nix & Go release tooling (`flake.nix`, `flake.lock`, `goreleaser.dockerfile`, `.golangci.yml`):** Keeps builds deterministic and linted across contributors.
* **Docs & Python tooling (`docs/`, `mkdocs.yml`, `pyproject.toml`, `uv.lock`):** Powers documentation macros and verification helpers.
* **Agent config metadata (`AGENTS.md`, `.cursor/`, `.devcontainer/`):** Guides AI-assisted contributor workflows cleanly inside the repo.
* **Why Sharbh uses it as Interop:** Sharbh keeps core ADE crates lightweight and network-agnostic; it invokes **`BSD-3-Clause`** `containerlab` strictly out-of-process inside isolated CI labs when engineers validate routing, BGP, or fault-injection topologies (`ADR-0008`).

```mermaid
flowchart LR
    Eng["Network Engineer (srx-policy)"] --> CLI["containerlab CLI (cmd/ + core/, v0.83.0, BSD-3-Clause)"]
    CLI --> Sch["schemas/ Topology Validation"]
    CLI --> Nodes["nodes/ + virt/ (Routers / Hosts)"]
    CLI --> Links["links/ (veth) + netem/ (Impairment)"]
    CLI --> Ops["mgmt/ + cert/ + netconf/ + capture/"]
```

---

## Release Notes and Feature Evolution

* **`v0.83.0` (`2026-11-07`, pushed `2026-12-24`, `3,036` stars, `BSD-3-Clause`):** Active bi-weekly/monthly minor cadence with remarkably low `32` open issues.
* **`v0.82.0` (`2026-10-23`) and `v0.81.1` (`2026-10-15`):** Steady feature polish across `nodes/`, `netem/`, `virt/`, and `schemas/`.
* **High contributor ratio:** `545` forks relative to `3,036` stars shows strong network-engineering community adoption.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `schemas/`, `lab-examples/`, `flake.nix`, `flake.lock`, `go.mod`, `pyproject.toml`, and `uv.lock`.
* **Security scope:** Never grant lab `NET_ADMIN`/capture capabilities directly to everyday coding agents; isolate packet captures and generated lab CA keys inside dedicated CI hosts and `srx-vault`.
* **Keybindings:** None; headless CLI lab orchestrator.

---

## Developer Workflow Analysis

1. **Validate topology schema:** Check declarative lab files against `schemas/` before deployment.
2. **Deploy isolated network lab:** Execute `containerlab` on a dedicated Linux lab runner outside `srx-sandbox`.
3. **Inject faults & capture packets:** Use `netem/` and `capture/` to test retry logic, TLS handshakes, or partition recovery.
4. **Destroy lab cleanly:** Tear down veth links and containers, recording topology hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,036` stars, `545` forks, and `32` open issues on `srl-labs/containerlab` (`BSD-3-Clause`).
* **Topology boot time for 10+ router nodes:** `Unmeasured` inside the Sharbh benchmark harness.
* **`netem/` packet-impairment overhead:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Root/network-admin privilege requirement:** Creating veth pairs, `netem/` rules, and `capture/` taps requires elevated Linux networking capabilities (`CAP_NET_ADMIN` / root).
* **Generated lab certs (`cert/`):** Ephemeral CA keys must stay strictly scoped to lab topologies and never mingle with production PKI.
* **Linux-centric host model:** Requires Linux network namespaces; macOS/Windows users run labs inside remote or VM Linux hosts.

---

## Architectural Trade-offs and Limitations

* **Containerized speed vs. full ASIC fidelity:** Boots multi-node topologies in seconds relative to legacy heavy VMs, though hardware-offload features stay emulated.
* **Rich built-in `netem`/`capture`/`cert` vs. elevated privileges:** Streamlines testing at the cost of root/`CAP_NET_ADMIN` lab runner posture.
* **External Go CLI vs. embedded Rust:** Sharbh keeps core ADE binaries privilege-free by treating `containerlab` strictly as **`Interop`**.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`BSD-3-Clause`** Go tool (`3,036` stars, `32` issues, `v0.83.0`). | Requires elevated Linux `CAP_NET_ADMIN`/root privileges. |
| Complete lab toolkit (`nodes/`, `links/`, `netem/`, `capture/`, `cert/`). | Linux-only network namespace dependency. |

| Opportunities | Threats |
| :--- | :--- |
| Excellent CI substrate for testing distributed-system resilience. | Specialized vendor network OS images require separate licenses. |
| Clean `schemas/` and `flake.nix` enable deterministic lab CI. | Misconfigured `mgmt/` bridges can leak lab traffic onto LANs. |

* **Strategic takeaway:** Keep **`BSD-3-Clause`** `containerlab` as an isolated CI **`Interop`** harness for network-fault and topology testing while keeping Sharbh workstations unprivileged.

---

## Competitive Positioning and TCO

| Dimension | Containerlab (`v0.83.0`) | k3d (`v5.9.0`) | Chaos Mesh (`v2.8.10`) | Sharbh Core (`srx-sandbox`) |
| --- | --- | --- | --- | --- |
| Primary license | **`BSD-3-Clause`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go | Go | Go | Pure Rust (OS primitives) |
| Primary domain | L2/L3 network labs | Local k3s clusters | K8s chaos engineering | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`BSD-3-Clause`** license cost; commercial network OS container images carry separate vendor licensing.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Network engineer:** Wants version-controlled multi-vendor routing topologies built from declarative YAML and `schemas/`.
* **SRE / developer:** Wants repeatable `netem/` latency/loss labs to verify distributed protocol retries before production.
* **Security operator:** Needs isolated lab bridges, scoped ephemeral `cert/` CAs, and zero root exposure on developer laptops.
* **Switching costs and lock-in:** Low — declarative topology definitions, **`BSD-3-Clause`** code, and standard container images keep exit friction low.

---

## STRIDE Threat Model

| Category | Risk in Containerlab (`v0.83.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Reused lab CA certs trusted externally | Keep lab CAs isolated from `srx-vault` prod roots |
| **Tampering** | Mutable third-party router image tags | Pin immutable digests inside `srx-verify` |
| **Repudiation** | Unrecorded packet-capture sessions | Log capture metadata and lab hash in `srx-verify` |
| **Information Disclosure** | `capture/` pcap dumps leak lab secrets | Restrict lab runner egress via `srx-policy` |
| **Denial of Service** | `netem/` rule applied to wrong host iface | Run solely on disposable isolated Linux CI runners |
| **Elevation of Privilege** | `CAP_NET_ADMIN` exposed to coding agent | Keep `containerlab` completely outside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `netem/` misapplied on host bridge | High | Low | Host network disruption | CI runner isolation | Destroy ephemeral runner VM |
| Vendor NOS image license missing | Low | Medium | Node fails to pull | Pull error | Substitute open-source routing container |
| Orphaned veth pairs block rerun | Low | Medium | Topology create fails | Link collision | Execute lab destroy cleanup step |
| `get.sh` curl installer blocked offline | Low | Medium | Provisioning stall | Network error | Pin release archive or `flake.nix` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | NetDevOps teams, telecom labs, SREs, and researchers building reproducible container network topologies. |
| **Positioning & Messaging** | Markets "container-based networking labs" (`containerlab.dev`) with fast YAML-as-code workflows. |
| **Distribution & Acquisition Channels** | Distributed via `srl-labs/containerlab` (`3,036` stars), `flake.nix`, `get.sh`, and `goreleaser.dockerfile`. |
| **Pricing, Packaging & Monetization** | Free **`BSD-3-Clause`** OSS (`$0`); users bring their own vendor router images when required. |
| **Sales Motion & Adoption Loop** | Low `32`-issue backlog and rich `lab-examples/` pull network teams away from brittle legacy VM labs. |
| **Ecosystem, Partnerships & Moats** | Nokia/SR Linux origin, `netem/`+`capture/`+`netconf/` integration, and broad community `nodes/` adapters. |
| **Retention, Expansion & Risks** | Deep NetDevOps workflow fit retains adopters; proprietary router image licensing remains external friction. |

### Sharbh Counter-GTM Playbook

* **Unprivileged workstation ADE:** Keep Sharbh laptops privilege-free and delegate `CAP_NET_ADMIN` network labs to isolated CI runners.
* **Vaulted PKI separation:** Block lab CA certs from contaminating production trust stores inside `srx-vault`.
* **Schema-locked CI receipts:** Validate topologies against `schemas/` and archive digests inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Containerlab Effective Today

* Ships a focused, active **`BSD-3-Clause`** Go lab tool (`3,036` stars, `545` forks, `32` issues, `v0.83.0`) combining `nodes/`, `links/`, `netem/`, `capture/`, `cert/`, `netconf/`, `virt/`, and `schemas/`.

### 2. How Sharbh Outperforms or Uses It

* **Isolated network-test `Interop`:** Drives `containerlab` solely inside disposable Linux CI runners for transport/network fault testing (`ADR-0008`).
* **Zero host privilege leakage:** Keeps `CAP_NET_ADMIN` and packet-capture taps completely outside `srx-sandbox`.
* **Strict PKI & receipt separation:** Protects production roots in `srx-vault` and tracks topology digests inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring `CAP_NET_ADMIN`/root privileges on developer workstations.
* Mixing ephemeral lab CA generation with production credential stores.
* Bundling curl-pipe bootstrap scripts (`get.sh`) instead of signed deterministic packages.

---

## Primary Sources

* [srl-labs/containerlab Repository (BSD-3-Clause)](https://github.com/srl-labs/containerlab)
* [Containerlab Official Site](https://containerlab.dev)
* [Containerlab `v0.83.0` Release Notes](https://github.com/srl-labs/containerlab/releases/tag/v0.83.0)
* [Containerlab `LICENSE` (BSD-3-Clause)](https://github.com/srl-labs/containerlab/blob/main/LICENSE)

---

## Cross-References

* [k3d Dossier](../k3d/README.md)
* [Chaos Mesh Dossier](../chaos-mesh/README.md)
* [Incus Dossier](../incus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
