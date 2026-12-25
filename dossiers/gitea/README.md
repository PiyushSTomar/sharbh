# Gitea

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [go-gitea/gitea](https://github.com/go-gitea/gitea) *(`gitea.com`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27`, toolchain `go1.27.5` in `go.mod`) self-hosted Git forge (`.devcontainer/`, `.github/`, `assets/`, `build/`, `cmd/`, `contrib/`, `custom/`, `docker/`, `docs/`, `modelmigration/`, `models/`, `modules/`, `options/`, `public/`, `routers/`, `services/`, `snap/`, `templates/`, `tests/`, `tools/`, `web_src/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Gitea** (`go-gitea/gitea`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `go-gitea/gitea` | SPDX `MIT` | release `v28.5.0` | stars `59,838` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `gitea` server, admin, dump, doctor, and migration commands (`cmd/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Self-hosted server binary; no first-party desktop client. |
| **IDE** | None | No official IDE extension in core repo. |
| **Web** | Full | Built-in web forge UI (`web_src/`, `templates/`, `public/`) covering Git repos, PRs, Issues, Packages, and Actions. |
| **Mobile** | None | No official mobile app inside core repo. |
| **Tablet** | Partial | Responsive web interface. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **OpenPGP v6 commit verification (`v28.5.0`, `#40631`):** Adds support for verifying OpenPGP v6 commit signatures alongside SSH signing fixes (`#40655`).
* **Non-collaborator SSH trust bug (`#40655`):** Fixes signatures from non-collaborators displaying as trusted in commit views before `v28.5.0`.
* **Fast release cadence (`2026-11` to `2026-12`):** Published `v28.3.0` (`2026-11-01`), `v28.4.0` (`2026-11-15`), and `v28.5.0` (`2026-12-17`).
* **Push-mirror hook RCE (`CVE-2026-72504`):** Advisory published `2026-12-18`, one day after `v28.5.0`, warns about LFS hook overwrite RCE via push mirrors.

---

## Core Concepts and Technical Mechanisms

* **Monolithic Go Git forge (`cmd/`, `routers/`, `services/`, `models/`):** Combines Git HTTP/SSH serving, pull requests, issues, package registries, and CI Actions in one `MIT` Go binary.
* **Key Go dependencies (`go.mod`):** Uses `connectrpc.com/connect/v2 v2.2.0`, `ProtonMail/go-crypto v1.5.2`, `blevesearch/bleve/v2 v2.6.4`, `42wim/sshsig`, and `gitea.dev/actionslib v1.8.0`.
* **Web frontend (`web_src/`, `templates/`, `public/`):** Ships bundled web assets for repository browsing, code review, Actions logs, and admin configuration.
* **OpenPGP v6 & SSH trust (`v28.5.0`):** Verifies OpenPGP v6 signatures (`#40631`) and fixes non-collaborator SSH signatures wrongly appearing trusted (`#40655`).
* **Performance and dependency updates (`v28.5.0`):** Replaces `blakesmith/ar` (`#40401`), removes a full table scan in commit status summaries (`#40451`), and fixes LFS rendering (`#40676`).
* **Push-mirror LFS hook overwrite RCE (`CVE-2026-72504`):** High advisory (`GHSA-8g5w-8wjf-8gmg`, `2026-12-18`) enables remote code execution via push-mirror LFS hook overwrite.
* **Password hash leak (`CVE-2026-123006`):** High advisory (`GHSA-frjx-8pcw-8c9q`, `2026-11-15`) leaks password hashes through `/repo/search`.
* **Auto-init symlink RCE (`CVE-2026-125423`):** High advisory (`GHSA-6m4f-m9vc-7946`, `2026-11-15`) chains repository auto-init push race with `README.md` symlink traversal for RCE.
* **Cross-branch cache poisoning (`GHSA-7c33-wq58-g35r`):** High advisory (`2026-11-13`) allows Actions runner cache poisoning across branches.
* **Low-severity auth and timeline bugs (`CVE-2026-154316`, `CVE-2026-127958`):** Cover Actions tokens creating undeletable packages (`2026-12-18`) and pending review leaks on timelines (`2026-11-15`).
* **Why Sharbh uses it as Interop:** Sharbh keeps Git hosting external over standard HTTPS/SSH/API contracts and verifies forge signature status, token scopes, and advisory floors inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Dev["Sharbh Client (Git / HTTPS / SSH)"] --> Gitea["Gitea v28.5.0 (MIT Go Forge)"]
    Gitea --> Store["SQL Models + Bleve v2 + Git Repos"]
    Gitea --> Actions["gitea.dev/actionslib v1.8.0"]
    Gitea --> Sig["OpenPGP v6 and SSH Sig Verification"]
    Gitea --> Srx["Sharbh srx-verify Forge Audit"]
```

---

## Release Notes and Feature Evolution

* **`v28.5.0` (`2026-12-17`, pushed `2026-12-25`, `59,838` stars, `MIT`):** Verifies OpenPGP v6 commit signatures (`#40631`), fixes non-collaborator SSH signatures shown trusted (`#40655`), replaces `blakesmith/ar` (`#40401`), avoids full table scan in commit status summary (`#40451`), and fixes LFS render (`#40676`).
* **Preceding releases:** `v28.4.0` (`2026-11-15`) and `v28.3.0` (`2026-11-01`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `code.gitea.io/gitea`, `go 1.27`, toolchain `go1.27.5`, `LICENSE` (`MIT`).
* **Repository layout:** `assets/`, `cmd/`, `custom/`, `docker/`, `modelmigration/`, `models/`, `modules/`, `options/`, `routers/`, `services/`, `web_src/`.
* **Configuration surface:** INI config (`custom/conf/app.ini`), SQL database driver, Bleve v2 search indexer, SSH/HTTP Git endpoints, and Actions runner tokens.
* **Keybindings:** Browser UI shortcuts inside `web_src/`.

---

## Developer Workflow Analysis

1. **Pin `v28.5.0+` (watch post-`2026-12-18` patches):** Remediate `CVE-2026-123006`, `CVE-2026-125423`, `#40655`, and track `CVE-2026-72504`.
2. **Restrict push mirrors and auto-init rights:** Reduce exposure to hook overwrite (`CVE-2026-72504`) and symlink races (`CVE-2026-125423`).
3. **Isolate Actions caches per branch:** Mitigate cross-branch runner poisoning (`GHSA-7c33-wq58-g35r`).
4. **Verify signatures locally in Sharbh:** Trust cryptographic Git verification inside `srx-verify`, not external forge badges (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `59,838` stars on `go-gitea/gitea` (`MIT`), latest release `v28.5.0`.
* **Request latency, clone throughput, and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-72504` / `GHSA-8g5w-8wjf-8gmg` (High, `2026-12-18`):** Push-mirror LFS hook overwrite enables remote code execution.
* **`CVE-2026-123006` / `GHSA-frjx-8pcw-8c9q` (High, `2026-11-15`):** Password hashes leaked via `/repo/search`.
* **`CVE-2026-125423` / `GHSA-6m4f-m9vc-7946` (High, `2026-11-15`):** Repository auto-init push race plus `README.md` symlink RCE.
* **`GHSA-7c33-wq58-g35r` (High, `2026-11-13`):** Cross-branch Actions runner cache poisoning.
* **`CVE-2026-154316` / `GHSA-gfhp-wgxf-h9cv` (Low, `2026-12-18`):** Actions token can create undeletable packages.
* **`CVE-2026-127958` / `GHSA-859w-9wv7-c5x9` (Low, `2026-11-15`):** Pending reviews leaked in timeline views.
* **User pain points:** High-severity advisory cadence (`4` High advisories in `5` weeks), Actions cache trust boundaries, and SSH collaborator trust regressions (`#40655`).

---

## Architectural Trade-offs and Limitations

* **All-in-one single binary vs. blast radius:** Bundling Git server, hooks, search, packages, and CI runner coordination in one Go binary simplifies self-hosting, yet flaws in `/repo/search`, hooks, or symlinks affect the whole forge instance.
* **External forge boundary:** Sharbh does not rebuild a full self-hosted Git forge; it interoperates over standard Git/API contracts.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Popular `MIT` Go forge (`59,838` stars, `v28.5.0`) with OpenPGP v6, Bleve v2, and Actions support. | Four High advisories in `2026-11` to `2026-12` (LFS hook RCE, hash leak, symlink RCE, cache poison). |
| Simple single-binary self-hosting with broad database and Docker packaging. | Single-monolith blast radius; non-collaborator SSH trust bug required `#40655` fix. |

| Opportunities | Threats |
| :--- | :--- |
| Clean Git/PR target for air-gapped teams pairing Sharbh with self-hosted repos. | GitHub/GitLab SaaS and community forks compete strongly on governance and security SLAs. |
| `v28.5.0` OpenPGP v6 verification matches Sharbh SSH/PGP signing standards. | Recurring hook/symlink RCE bugs erode enterprise self-hosted confidence. |

* **Strategic takeaway:** Model Gitea as an external `MIT` `Interop` Git forge, relying on local cryptographic signature checks and strict mirror/Actions policy gates in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Gitea (`v28.5.0`) | Forgejo (`Interop`) | GitLab CE (`Disqualified`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `MIT` | Copyleft split (verify upstream) | `MIT` core / proprietary EE | Clean-room `Apache-2.0` core |
| Role | Self-hosted Git forge | Self-hosted Git forge | Full DevSecOps suite | Pure-Rust ADE daemon |
| CI runner model | `actionslib v1.8.0` | Actions-compatible | Built-in Runner | Local/refinery task DAG |
| Pricing / cost | `$0` OSS | `$0` OSS | Free CE / paid EE | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for VM hosting, backups, TLS, and rapid patch operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Self-hosted platform engineer:** Wants a lightweight `MIT` Git forge with PRs, Packages, and Actions on minimal hardware.
* **Air-gapped developer team:** Wants local repository hosting, OpenPGP v6 signing (`v28.5.0`), and full data residency.
* **Security engineer:** Wants remediation for `/repo/search` hash leaks (`CVE-2026-123006`) and cross-branch cache poisoning (`GHSA-7c33-wq58-g35r`).
* **Switching costs and lock-in:** Low for bare Git history, moderate for Issues, PR metadata, Package registries, and Actions workflows; rapid RCE advisories can push teams toward managed hosts or hardened forks.

---

## STRIDE Threat Model

| Category | Risk in Gitea (`v28.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Non-collaborator SSH shown trusted (`#40655`) | Verify Git signatures locally in `srx-verify` |
| **Tampering** | Cross-branch Actions cache poison | Isolate CI caches per branch and trust tier |
| **Repudiation** | Pending review leaks (`CVE-2026-127958`) | Enforce signed commits and immutable logs |
| **Information Disclosure** | Hash leak in `/repo/search` (`CVE-2026-123006`) | Upgrade past `v28.4.0`; restrict search scopes |
| **Denial of Service** | Status summary full table scan (`#40451`) | Upgrade to `v28.5.0+` |
| **Elevation of Privilege** | LFS hook / symlink RCE (`CVE-2026-72504`) | Disable untrusted push mirrors and auto-init |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Push-mirror LFS hook RCE (`CVE-2026-72504`) | High | Low | Full forge host compromise | Mirror config audit | Restrict mirrors; apply upstream patch |
| Password hash leak (`CVE-2026-123006`) | High | Medium | Account credential exposure | Version scan | Patch past `v28.4.0`; rotate credentials |
| Symlink auto-init RCE (`CVE-2026-125423`) | High | Low | Forge host execution | Repo init policy | Patch past `v28.4.0`; audit hooks |
| Actions cache poison (`GHSA-7c33-wq58-g35r`) | High | Medium | Cross-branch artifact tamper | Branch cache audit | Scope cache keys by protected branch |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SMBs, homelabbers, enterprises, and air-gapped teams self-hosting lightweight Git + CI. |
| **Positioning & Messaging** | Markets "a painless self-hosted all-in-one software development service" (`gitea.com`, `v28.5.0`). |
| **Distribution & Acquisition Channels** | Distributed via `go-gitea/gitea` (`59,838` stars), Docker, Snap, and single-binary downloads. |
| **Pricing, Packaging & Monetization** | Free `MIT` OSS (`$0`); Gitea Cloud and Enterprise offerings monetize hosted/support tiers (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Bottom-up single-binary installs convert teams into Gitea Cloud or Enterprise support contracts. |
| **Ecosystem, Partnerships & Moats** | Massive `59,838`-star community, low footprint, and GitHub Actions-compatible workflows (`actionslib`). |
| **Retention, Expansion & Risks** | Issues/PR/Actions state retains teams; `2026` High advisory wave pressures trust and patch velocity. |

### Sharbh Counter-GTM Playbook

* **Local-first Git verification:** Always run cryptographic SSH and OpenPGP checks locally inside Sharbh rather than trusting forge UI badges (`#40655`, `srx-verify`).
* **Zero untrusted hook writes:** Never let mirror sync or file auto-init mutate executable Git hooks (`CVE-2026-72504`, `srx-policy`, `ADR-0008`).
* **Neutral forge contract:** Support Gitea, GitHub, and bare Git remotes equally through `Apache-2.0` Rust traits.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Gitea Effective Today

* Packs Git hosting, PRs, Packages, Bleve v2 search, OpenPGP v6 verification, and Actions into one `MIT` Go binary (`59,838` stars, `v28.5.0`).

### 2. How Sharbh Outperforms or Uses It

* **External forge audit:** Checks external Gitea versions, push-mirror settings, and local commit signatures inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Branch-isolated CI state:** Enforces strict cache and artifact isolation across agent worktrees (`GHSA-7c33-wq58-g35r`).
* **No embedded forge server:** Keeps Sharbh focused on the multi-surface pure-Rust ADE under `Apache-2.0`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Displaying non-collaborator cryptographic signatures as trusted (`#40655`).
* Allowing API search endpoints to serialize password hash fields (`CVE-2026-123006`).
* Sharing mutable CI caches or executable hook paths across untrusted inputs (`GHSA-7c33-wq58-g35r`, `CVE-2026-72504`).

---

## Primary Sources

* [go-gitea/gitea Repository (MIT)](https://github.com/go-gitea/gitea)
* [Gitea Official Site](https://gitea.com)
* [Gitea `v28.5.0` Release Notes](https://github.com/go-gitea/gitea/releases/tag/v28.5.0)
* [GHSA-8g5w-8wjf-8gmg (`CVE-2026-72504` Push-Mirror LFS Hook RCE)](https://github.com/go-gitea/gitea/security/advisories/GHSA-8g5w-8wjf-8gmg)
* [GHSA-frjx-8pcw-8c9q (`CVE-2026-123006` Password Hash Leak)](https://github.com/go-gitea/gitea/security/advisories/GHSA-frjx-8pcw-8c9q)
* [GHSA-6m4f-m9vc-7946 (`CVE-2026-125423` Auto-Init Symlink RCE)](https://github.com/go-gitea/gitea/security/advisories/GHSA-6m4f-m9vc-7946)
* [GHSA-7c33-wq58-g35r (Cross-Branch Cache Poisoning)](https://github.com/go-gitea/gitea/security/advisories/GHSA-7c33-wq58-g35r)
* [GHSA-gfhp-wgxf-h9cv (`CVE-2026-154316` Undeletable Packages)](https://github.com/go-gitea/gitea/security/advisories/GHSA-gfhp-wgxf-h9cv)
* [GHSA-859w-9wv7-c5x9 (`CVE-2026-127958` Pending Reviews Leak)](https://github.com/go-gitea/gitea/security/advisories/GHSA-859w-9wv7-c5x9)

---

## Cross-References

* [Rancher Dossier](../rancher/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [Headscale Dossier](../headscale/README.md)
* [frp Dossier](../frp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
