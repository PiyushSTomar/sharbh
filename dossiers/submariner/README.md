# Submariner

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [submariner-io/submariner](https://github.com/submariner-io/submariner) *(`submariner.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF cross-cluster Kubernetes networking (`pkg/`, `deploy/`, `package/`, `scripts/`, `test/`, `tools/`, `main.go`, `go.mod`, `go.sum`, `.grype.yaml`, `.lichen.yaml`, `.shipyard.e2e.yml`, `.shipyard.e2e.ovn.yml`, `staticcheck.conf`, `GOVERNANCE.md`, `ADOPTERS.md`, `.agents/`, `CLAUDE.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Submariner** (`submariner-io/submariner`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `submariner-io/submariner` | SPDX `Apache-2.0` | release `v0.25.0` | stars `2,718` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Operator/gateway binaries (`main.go`, `deploy/`); companion `subctl` UX drives cluster joins and diagnostics. |
| **TUI** | None | Headless Kubernetes network daemonset and controller. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.agents/` and `CLAUDE.md` contributor guidance. |
| **Web** | None | Documentation hosted at `submariner.io`; no bundled web UI. |
| **Mobile** | None | Multi-cluster Kubernetes networking only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,718` stars, `220` forks, and `17` open issues on `submariner-io/submariner` (`devel` branch).
* **Verified release cadence:** `v0.25.0` (`2026-11-02`), pre-releases `v0.26.0-rc1` (`2026-12-16`) and `v0.26.0-rc0` (`2026-12-16`), and patch `v0.23.5` (`2026-12-01`), pushed `2026-12-26`.
* **Security & license scanners:** Root enforces `.grype.yaml`, `.lichen.yaml`, `staticcheck.conf`, `.golangci.yml`, and `sonar-project.properties`.
* **E2E test rigs:** Ships `.shipyard.e2e.yml` and `.shipyard.e2e.ovn.yml` for cross-CNI verification.

---

## Core Concepts and Technical Mechanisms

* **Cross-cluster L3 tunnel fabric (`pkg/`, `main.go`):** Interconnects Pods and Services across distinct Kubernetes clusters over encrypted gateway tunnels.
* **Deployment manifests (`deploy/`, `package/`):** Packages gateway daemonsets, route agents, and container builds cleanly for CNI environments.
* **Vulnerability & license gates (`.grype.yaml`, `.lichen.yaml`):** Scans dependencies automatically for CVEs and license allowlist compliance in CI.
* **Static analysis discipline (`staticcheck.conf`, `.golangci.yml`, `sonar-project.properties`):** Keeps code quality remarkably crisp (`17` open issues).
* **Multi-CNI E2E harnesses (`.shipyard.e2e.yml`, `.shipyard.e2e.ovn.yml`):** Tests overlay networking across both standard and OVN-Kubernetes topologies.
* **Contributor utilities (`tools/`, `scripts/`, `test/`):** Automates release verification, linting, and multi-cluster test orchestration.
* **Documentation & markdown hygiene (`.markdownlint.yml`, `.markdownlinkcheck.json`, `.yamllint.yml`):** Enforces zero broken links and clean YAML schemas.
* **CNCF open governance (`GOVERNANCE.md`, `ADOPTERS.md`, `CODEOWNERS`):** Documents multi-party maintainership under **`Apache-2.0`**.
* **Agent config metadata (`.agents/`, `CLAUDE.md`):** Guides AI-assisted contributor workflows directly inside `devel`.
* **Why Sharbh uses it as Interop:** Sharbh uses `iroh` / pure-Rust transports for ADE peer connectivity, and interacts with **`Apache-2.0`** `Submariner` strictly out-of-process for multi-cluster Kubernetes network fabrics (`ADR-0008`).

```mermaid
flowchart LR
    C1["Cluster A Gateway (v0.25.0, Apache-2.0)"] --> Tun["Encrypted Cross-Cluster Tunnel (pkg/)"]
    Tun --> C2["Cluster B Gateway"]
    C1 --> OVN["CNI / OVN Integration (.shipyard.e2e.ovn.yml)"]
    Sharbh["Sharbh / srx-policy (Read-Only Interop)"] --> C1
```

---

## Release Notes and Feature Evolution

* **`v0.25.0` (`2026-11-02`, pushed `2026-12-26`, `2,718` stars, `Apache-2.0`):** Active multi-branch support spanning `v0.25.0`, `v0.23.5` (`2026-12-01`), and `v0.26.0-rc1` (`2026-12-16`).
* **Ultra-low open backlog (`17` open issues):** Highlights tight engineering discipline across `220` forks.
* **Automated license & CVE gates (`.lichen.yaml`, `.grype.yaml`):** Mirrors Sharbh's own strict supply-chain governance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `deploy/`, `.grype.yaml`, `.lichen.yaml`, `.shipyard.e2e.yml`, `.shipyard.e2e.ovn.yml`, and `go.mod`.
* **Security scope:** Store tunnel pre-shared keys (PSKs) and broker kubeconfigs strictly inside `srx-vault`; require explicit network-policy review before connecting clusters from distinct trust zones.
* **Keybindings:** None; headless Kubernetes network operator.

---

## Developer Workflow Analysis

1. **Validate CIDR non-overlap:** Confirm cluster Pod/Service CIDRs avoid collisions (or plan Globalnet) before joining clusters.
2. **Vault tunnel PSKs:** Store broker tokens and encryption PSKs exclusively inside `srx-vault`.
3. **Verify cross-CNI tests:** Review `.shipyard.e2e.yml` / `.shipyard.e2e.ovn.yml` results matching target cluster CNIs.
4. **Archive join receipts:** Log `v0.25.x` versions and gateway health checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,718` stars, `220` forks, and `17` open issues on `submariner-io/submariner` (`Apache-2.0`).
* **Cross-cluster tunnel throughput and MTU overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Gateway failover convergence time:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `.grype.yaml`, and NVD for current CVEs (no CVEs invented).
* **Flat trust-boundary risk:** Interconnecting clusters directly expands lateral-movement blast radius unless paired with strict Kubernetes `NetworkPolicy` segmentation.
* **Privileged gateway pods:** Route agents and encrypted tunnels require host networking and kernel `NET_ADMIN` privileges on gateway nodes.
* **Pre-1.0 version cadence (`v0.25.x` / `v0.26-rc`):** Requires synchronized upgrades across broker and joined clusters.

---

## Architectural Trade-offs and Limitations

* **Direct L3 cross-cluster fabric vs. L7 service mesh:** Lower overhead and simpler service discovery than full mTLS meshes, yet lacks per-request HTTP policy controls on its own.
* **Pre-1.0 agility vs. upgrade coordination:** Active `v0.25`/`v0.26-rc` evolution requires disciplined version pinning across clusters.
* **External `Interop` vs. embedded Rust:** Sharbh uses pure-Rust networking internally and never embeds Kubernetes CNI agents (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** CNCF fabric (`2,718` stars, `17` issues, `v0.25.0`). | Pre-1.0 cadence; privileged gateway node requirements. |
| Exemplary `.grype.yaml`, `.lichen.yaml`, OVN E2E, `.agents/`. | Connecting clusters expands lateral blast radius without ACLs. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs naturally with `Karmada` for full multi-cloud clusters. | `Cilium` ClusterMesh offers eBPF-native cross-cluster networking. |
| `.lichen.yaml` and `.grype.yaml` align with enterprise compliance. | Overlapping CIDRs complicate brownfield cluster onboarding. |

* **Strategic takeaway:** Pair **`Apache-2.0`** `Submariner` with `Karmada` strictly as external multi-cluster **`Interop`** while enforcing network segmentation and vaulted PSKs in `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | Submariner (`v0.25.0`) | Karmada (`v1.19.2`) | Headscale (`v0.29.9`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`BSD-3-Clause`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s gateway/CNI) | Go (federation API) | Go (mesh control) | Pure Rust (`iroh`) |
| Primary focus | K8s cross-cluster L3 | Multi-cluster scheduling | Host overlay mesh | Local/peer ADE transport |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund gateway node bandwidth, HA nodes, and egress fees.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Network engineer:** Wants transparent Pod-to-Service connectivity across multi-cloud Kubernetes clusters.
* **Platform operator:** Wants CNI-friendly OVN/Calico-compatible tunneling with automated `.grype.yaml`/`.lichen.yaml` checks.
* **Security engineer:** Needs encrypted cross-cluster tunnels, vaulted PSKs, and strict `NetworkPolicy` isolation.
* **Switching costs and lock-in:** Low-to-medium — standard Kubernetes Services stay portable; replacing gateways with `Cilium` ClusterMesh requires planned cutover.

---

## STRIDE Threat Model

| Category | Risk in Submariner (`v0.25.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Leaked tunnel PSK impersonates gateway | Store PSKs and broker tokens strictly in `srx-vault` |
| **Tampering** | Altered route config diverts pod traffic | Require Git-reviewed manifests checked by `srx-policy` |
| **Repudiation** | Unrecorded cross-cluster link changes | Archive version & join receipts in `srx-verify` |
| **Information Disclosure** | Unsegmented mesh exposes dev pods to prod | Enforce strict `NetworkPolicy` boundaries |
| **Denial of Service** | MTU blackhole drops large cross-cluster packets | Validate `.shipyard.e2e.yml` MTU probes pre-cutover |
| **Elevation of Privilege** | Privileged gateway pod abused by agent | Keep agents completely outside gateway node groups |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Overlapping Pod CIDR breaks routing | High | Medium | Cross-cluster outage | Pre-join check | Enable Globalnet or renumber CIDRs |
| Gateway node fails without HA | High | Low | Tunnel disconnected | Gateway health alert | Deploy active/passive HA gateways |
| PSK leaked via GitOps repo | Critical | Low | Tunnel interception | Secret scanner | Rotate PSK immediately via `srx-vault` |
| Pre-1.0 skew between broker and spoke | Medium | Medium | Sync error | Version matrix check | Upgrade spoke cleanly to `v0.25.x` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | OpenShift, multi-cloud Kubernetes, and telco network teams connecting clusters across clouds/regions. |
| **Positioning & Messaging** | Markets "Networking component for interconnecting Pods and Services across Kubernetes clusters" (`submariner.io`). |
| **Distribution & Acquisition Channels** | Distributed via `submariner-io/submariner` (`2,718` stars), Helm/operators, and Red Hat ecosystem. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Pairs seamlessly with multi-cluster orchestrators (`Karmada`, `Rancher`, OpenShift ACM). |
| **Ecosystem, Partnerships & Moats** | CNCF status, tiny `17`-issue backlog, `.lichen.yaml`/`.grype.yaml`, and OVN-Kubernetes maturity. |
| **Retention, Expansion & Risks** | Production cross-cluster routes retain users; `Cilium` ClusterMesh competes strongly on eBPF. |

### Sharbh Counter-GTM Playbook

* **Peer-first Rust transport:** Use pure-Rust `iroh` inside Sharbh rather than imposing Kubernetes gateway daemons.
* **Vaulted tunnel keys:** Store PSKs and broker kubeconfigs strictly inside `srx-vault`.
* **Zero flat-network blindspots:** Require explicit `NetworkPolicy` review and `srx-verify` receipts on interconnected clusters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Submariner Effective Today

* Delivers a tightly maintained **`Apache-2.0`** CNCF multi-cluster network fabric (`2,718` stars, `17` issues, `v0.25.0`) backed by `.grype.yaml`, `.lichen.yaml`, and multi-CNI E2E suites.

### 2. How Sharbh Outperforms or Uses It

* **External Kubernetes `Interop`:** Keeps `srxd` free of Go/CNI tunnel stacks while auditing topology safely (`ADR-0008`).
* **Vaulted tunnel hygiene:** Isolates PSKs and broker tokens exclusively inside `srx-vault`.
* **Policy & receipt rigor:** Logs joined cluster versions inside `srx-verify` and blocks agent edits to privileged gateway specs via `srx-policy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring `NET_ADMIN` host-network pods for everyday peer connectivity.
* Interconnecting multi-trust clusters without strict ACL segmentation.
* Storing tunnel PSKs outside hardware/OS vaults.

---

## Primary Sources

* [submariner-io/submariner Repository (Apache-2.0)](https://github.com/submariner-io/submariner)
* [Submariner Official Site](https://submariner.io)
* [Submariner `v0.25.0` Release Notes](https://github.com/submariner-io/submariner/releases/tag/v0.25.0)
* [Submariner `LICENSE` (Apache-2.0)](https://github.com/submariner-io/submariner/blob/devel/LICENSE)

---

## Cross-References

* [Karmada Dossier](../karmada/README.md)
* [Cilium Dossier](../cilium/README.md)
* [Headscale Dossier](../headscale/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
