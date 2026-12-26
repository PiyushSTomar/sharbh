# Salt (Salt Project)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [saltstack/salt](https://github.com/saltstack/salt) *(`docs.saltproject.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Python** event-driven configuration management and remote execution engine (`salt/`, `conf/`, `templates/`, `pkg/`, `rfcs/`, `cicd/`, `tests/`, `tools/`, `doc/`, `requirements/`, `pyproject.toml`, `noxfile.py`, `pytest.ini`, `.bandit`, `SECURITY.md`, `NOTICE`, `POLICY.rst`, `CHANGELOG.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Salt** (`saltstack/salt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `saltstack/salt` | SPDX `Apache-2.0` | release `v3008.7` | stars `15,814` | pushed `2026-12-21` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `salt`, `salt-call`, `salt-master`, `salt-minion`, and `salt-ssh` drive fleet configuration and remote execution. |
| **TUI** | None | CLI output formatters and event streams only. |
| **Desktop GUI** | None | No bundled desktop UI inside the OSS repo. |
| **IDE** | None | No editor plugin inside the repository. |
| **Web** | None | REST API (`salt-api`) only; enterprise web consoles ship separately. |
| **Mobile** | None | Server/fleet automation engine only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `15,814` stars, `5,643` forks, and `421` open issues on `saltstack/salt` (`master` branch).
* **Multi-branch LTS cadence:** Active `v3008.7` (`2026-12-21`), alongside LTS security lines `v3007.18` (`2026-12-01`) and `v3006.31` (`2026-12-01`).
* **Security & Python tooling:** Root tracks `.bandit`, `SECURITY.md`, `POLICY.rst`, `pyproject.toml`, `noxfile.py`, `pytest.ini`, and `requirements/`.
* **Design RFCs & CI:** Houses `rfcs/`, `cicd/`, `pkg/`, `conf/`, `templates/`, and `agents/`.

---

## Core Concepts and Technical Mechanisms

* **Master-minion event bus (`salt/`):** Executes declarative states and ad-hoc commands concurrently across thousands of managed Linux, macOS, and Windows hosts.
* **Agentless SSH option (`salt-ssh`):** Extends Salt execution to hosts without installing persistent minion daemons.
* **Config & template engine (`conf/`, `templates/`):** Separates fleet configuration defaults and reusable state/pillar rendering templates cleanly.
* **Packaging & distribution (`pkg/`, `cicd/`):** Produces cross-platform onedir packages across major OS distributions reproducibly.
* **Formal RFC process (`rfcs/`):** Records architectural changes and deprecation policies transparently across `5,643` forks.
* **Security scanning & policies (`.bandit`, `SECURITY.md`, `POLICY.rst`, `NOTICE`):** Enforces Python static security checks and clear disclosure rules.
* **Modern Python test harness (`pyproject.toml`, `noxfile.py`, `pytest.ini`, `requirements/`):** Coordinates isolated CI test matrices across supported release tracks.
* **Triple-branch LTS maintenance (`v3008.7`, `v3007.18`, `v3006.31`):** Delivers synchronized security and regression patches across enterprise deployments.
* **Documentation & changelog (`doc/`, `CHANGELOG.md`, `CONTRIBUTING.rst`, `SUPPORT.rst`):** Maintains extensive operator reference manuals.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer loops pure Rust with zero Python daemons, and interacts with **`Apache-2.0`** `Salt` strictly out-of-process for existing fleet automation estates (`ADR-0008`).

```mermaid
flowchart LR
    Op["Operator (srx-policy)"] --> Master["salt-master Event Bus (salt/, v3008.7, Apache-2.0)"]
    Master --> M1["salt-minion Fleet (Linux / Windows)"]
    Master --> SSH["Agentless salt-ssh Targets"]
    Master --> Cfg["conf/ + templates/ (States / Pillars)"]
    Sharbh["Sharbh / srx-vault"] --> Master
```

---

## Release Notes and Feature Evolution

* **`v3008.7` (`2026-12-21`, pushed `2026-12-21`, `15,814` stars, `Apache-2.0`):** Active triple-branch patch cadence beside `v3007.18` (`2026-12-01`) and `v3006.31` (`2026-12-01`).
* **Massive legacy & enterprise footprint:** `5,643` forks reflect deep datacenter, telecom, and bare-metal fleet adoption.
* **Active backlog triage (`421` open issues):** Tight focus relative to historic repo scale.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `conf/`, `templates/`, `requirements/`, `pyproject.toml`, `noxfile.py`, `.bandit`, and `POLICY.rst`.
* **Security scope:** Never expose `salt-master` ports (`4505`/`4506`) or `salt-api` directly to the public internet; keep pillar secrets, minion keys, and API tokens strictly inside `srx-vault`.
* **Keybindings:** None; headless fleet automation CLI and daemon.

---

## Developer Workflow Analysis

1. **Test states in isolated VMs:** Run `salt-call --local` dry-runs (`test=True`) inside staging before targeting live fleets.
2. **Vault pillar secrets:** Keep sensitive credentials encrypted and out of plain Git YAML via `srx-vault`.
3. **Verify patch level:** Confirm masters and minions match current `v3008.7` / `v3007.18` / `v3006.31` security releases.
4. **Archive run receipts:** Record executed state Git SHAs and return codes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `15,814` stars, `5,643` forks, and `421` open issues on `saltstack/salt` (`Apache-2.0`).
* **Event-bus fanout latency across 1,000 minions:** `Unmeasured` inside the Sharbh benchmark harness.
* **`salt-master` / `salt-minion` idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **High-value remote-execution surface:** `salt-master` holds root-equivalent remote-execution authority across entire server fleets; exposed master/API ports are historically prime attacker targets.
* **Python runtime & dependency sprawl:** Maintaining large Python dependency matrices across OS versions demands disciplined patch tracking (`v3008.7`/`v3007.18`/`v3006.31`).
* **Operational complexity:** Managing PKI minion key acceptance, pillars, and event reactors demands stricter ops rigor than immutable image or GitOps workflows.

---

## Architectural Trade-offs and Limitations

* **Fast event-driven remote execution vs. immutable infra:** Unmatched for live heterogeneous bare-metal/VM fleets, yet mutable state drifts more easily than immutable images (`Talos`, `Nix`).
* **Persistent minion bus vs. agentless SSH:** Daemon-backed minions scale faster than SSH loops while widening per-host attack surface.
* **External Python fleet tool vs. pure-Rust ADE:** Sharbh avoids Python runtime daemons inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive **`Apache-2.0`** fleet reach (`15,814` stars, `5,643` forks). | High-value root-equivalent `salt-master` attack surface. |
| Triple-branch LTS (`v3008.7`, `v3007.18`, `v3006.31`), `salt-ssh`, `rfcs/`. | Heavy Python dependency tree; mutable config drift risk. |

| Opportunities | Threats |
| :--- | :--- |
| Bridges legacy bare-metal estates into automated verification loops. | Immutable OS (`Talos`) and K8s GitOps replace mutable config mgmt. |
| `.bandit` and `onedir` packaging improve enterprise patch hygiene. | Broadcom/enterprise ownership shifts concern some open-source teams. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Salt` strictly as an isolated fleet **`Interop`** target behind VPN/firewall ACLs, vaulted pillar secrets, and `srx-policy` dry-run checks.

---

## Competitive Positioning and TCO

| Dimension | Salt (`v3008.7`) | Incus (`v7.8.0`) | KubeVela (`v1.12.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Python (master/minion) | Go (containers/VMs) | Go (K8s OAM) | Pure Rust (`srxd`) |
| Target fleet | Bare-metal / VM servers | Linux system VMs | Kubernetes clusters | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund HA master infra, patch cadence, and secret-management overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants fast concurrent state convergence and remote execution across huge heterogeneous bare-metal/VM fleets.
* **SRE / operator:** Wants event-driven remediation and synchronized LTS security tracks (`v3008.7`, `v3007.18`, `v3006.31`).
* **Security engineer:** Needs strict network isolation around `salt-master`, vaulted pillar keys, and mandatory `test=True` dry-runs.
* **Switching costs and lock-in:** High — large Salt state/pillar/reactor trees require major rewrite when moving to Ansible, Terraform, or immutable Kubernetes images.

---

## STRIDE Threat Model

| Category | Risk in Salt (`v3008.7`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue minion impersonates fleet node | Enforce manual/verified key acceptance + `srx-vault` |
| **Tampering** | Poisoned state file runs on entire fleet | Require Git-reviewed states + `test=True` gate |
| **Repudiation** | Unlogged ad-hoc remote shell exec | Record command & state receipts in `srx-verify` |
| **Information Disclosure** | Exposed `salt-api` or pillar leaks secrets | Restrict ports behind VPN; vault keys in `srx-vault` |
| **Denial of Service** | Unbounded parallel run overwhelms nodes | Batch fleet rollouts via `srx-policy` limits |
| **Elevation of Privilege** | Compromised `salt-master` yields fleet root | Keep agents strictly off `salt-master` admin APIs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `salt-master` exposed to public internet | Critical | Low | Full fleet root compromise | Port/perimeter scan | Isolate behind VPN, audit keys, patch immediately |
| Unreviewed state mutates prod fleet | Critical | Low | Widespread outage | Mandatory `test=True` | Revert Git state and apply staged batch rollback |
| Unpatched Python CVE on old branch | High | Medium | Master/minion exposure | `POLICY.rst` + tracker | Upgrade to latest `v3008.7`/`v3007.18`/`v3006.31` |
| Pillar secret committed plaintext | High | Medium | Credential leak | Secret scanner | Rotate key and move into `srx-vault` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Large enterprises, telcos, hosting providers, and datacenter teams automating bare-metal/VM fleets. |
| **Positioning & Messaging** | Markets automation for infrastructure and applications at scale (`docs.saltproject.io`). |
| **Distribution & Acquisition Channels** | Distributed via `saltstack/salt` (`15,814` stars), `onedir` OS packages, and Salt Project docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise automation extensions sold commercially separately. |
| **Sales Motion & Adoption Loop** | Fast concurrent event bus replaces slow SSH loops across large server estates. |
| **Ecosystem, Partnerships & Moats** | Deep `15,814`-star legacy footprint, `5,643` forks, and triple-branch LTS support. |
| **Retention, Expansion & Risks** | State/pillar gravity retains fleets; immutable OS and K8s GitOps erode greenfield adoption. |

### Sharbh Counter-GTM Playbook

* **Zero local Python daemons:** Keep Sharbh purely Rust and agentless on developer laptops.
* **Vaulted fleet keys:** Store `salt-api` tokens and pillar secrets strictly inside `srx-vault`.
* **Dry-run policy gates:** Require `test=True` diff review via `srx-policy` and log receipts in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Salt Effective Today

* Offers a battle-tested **`Apache-2.0`** fleet automation engine (`15,814` stars, `5,643` forks, `v3008.7`) with triple-branch LTS patching (`v3008.7`, `v3007.18`, `v3006.31`), `salt-ssh`, `rfcs/`, and `.bandit`.

### 2. How Sharbh Outperforms or Uses It

* **External fleet `Interop`:** Keeps `srxd` Python-free while allowing dry-run-gated interaction with legacy Salt estates (`ADR-0008`).
* **Vaulted & scoped safety:** Isolates API creds/pillar keys inside `srx-vault` and forbids unreviewed remote-exec via `srx-policy`.
* **Receipt-backed audits:** Tracks executed state Git SHAs inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing root-equivalent remote-execution buses to internet-reachable ports.
* Relying on large mutable Python dependency trees across developer machines.
* Allowing unlogged ad-hoc shell fanouts across entire server fleets.

---

## Primary Sources

* [saltstack/salt Repository (Apache-2.0)](https://github.com/saltstack/salt)
* [Salt Project Install Docs](https://docs.saltproject.io/salt/install-guide/en/latest/)
* [Salt `v3008.7` Release Notes](https://github.com/saltstack/salt/releases/tag/v3008.7)
* [Salt `LICENSE` (Apache-2.0)](https://github.com/saltstack/salt/blob/master/LICENSE)

---

## Cross-References

* [Packer Dossier](../packer/README.md)
* [Vagrant Dossier](../vagrant/README.md)
* [Rancher Dossier](../rancher/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
