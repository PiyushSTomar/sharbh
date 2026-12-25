# Lightdash

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [lightdash/lightdash](https://github.com/lightdash/lightdash) *(`lightdash.com`)*
* **Access & License:** Split open-core: **`MIT`** outside `ee/`; **`Lightdash Source Available License`** (`packages/backend/src/ee/LICENSE`; GitHub API returns `NOASSERTION`)
* **Language / Stack:** **TypeScript** agentic BI platform (`packages/`, `packages/backend/src/ee/LICENSE`, `docker/`, `examples/`, `sandboxes/`, `scripts/`, `skills/`, `static/`, `flake.nix`, `turbo.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `release-safety.json`, `CODING_STANDARDS.md`, `SECURITY.md`, `LICENSE`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Lightdash** (`lightdash/lightdash`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lightdash/lightdash` | SPDX `NOASSERTION` | release `3.554.0` | stars `6,308` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Lightdash CLI for project preview, compile, deploy, and download commands. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Multi-container web BI platform. |
| **IDE** | Partial | Ships `skills/`, `CODING_STANDARDS.md`, and `sandboxes/` for developer/agent workflows. |
| **Web** | Full | React/TypeScript dashboards, semantic explorer, data apps, and AI analytics UI (`packages/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | Partial | Responsive browser dashboard viewing. |
| **TV** | Partial | Browser dashboard sharing works for display screens. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,308` stars, `819` forks, and `1,084` open issues on `lightdash/lightdash`.
* **License split trap:** Root `LICENSE` returns `NOASSERTION` on GitHub API because `packages/backend/src/ee/LICENSE` enforces the **Lightdash Source Available License** (paid Enterprise Subscription required for production, and modifications assigned back to Telescope Technology Limited).
* **Release-safety manifests:** Root ships `release-safety.json`, `release-safety-index.json`, `release-safety.declarations.json`, `release-safety.overrides.json`, and `release-safety.retired-config.json`.
* **Rapid version numbering:** Releases use `3.554.0` (`2026-12-22`), `3.553.9` (`2026-12-09`), and `3.553.8` (`2026-12-09`).

---

## Core Concepts and Technical Mechanisms

* **Split open-core repository (`LICENSE`, `packages/backend/src/ee/LICENSE`):** Mixes `MIT` community code with proprietary-gated `ee/` code inside one monorepo, blocking Sharbh linkage.
* **BI monorepo (`packages/`, `turbo.json`, `pnpm-workspace.yaml`):** Orchestrates backend API, CLI, frontend dashboards, and semantic dbt-driven models.
* **CLI download traversal (`GHSA-gh7h-7hm2-x9q5`, `2026-12-22`):** Medium advisory disclosed CLI download could write or delete files outside the target folder.
* **Warehouse catalog validation (`GHSA-wj85-7fg6-8q8m`, `2026-12-22`):** Medium advisory disclosed incomplete catalog-name validation while building project catalogs.
* **Data-app route bypass (`GHSA-xw89-rpp9-8xr5`, `2026-12-22`):** Low advisory disclosed data apps reaching API routes outside the allowlist with the viewer session.
* **Markdown raw HTML preview (`GHSA-4638-557h-5mv4`, `2026-12-22`):** Medium advisory disclosed Markdown previews failing to restrict raw HTML consistently.
* **Unsigned dbt Cloud webhooks (`GHSA-m3qf-9qjp-gwf2`, `2026-12-22`):** Low advisory disclosed webhooks processed without signature verification when no secret was configured.
* **Sandboxes & skills (`sandboxes/`, `skills/`):** Packages AI/agent helpers and isolated preview tooling.
* **Release-safety controls (`release-safety.json`, `release-safety.overrides.json`):** Tracks rollout flags and retired config checks across frequent `3.x` builds.
* **Nix & container packaging (`flake.nix`, `docker/`, `docker-compose.yml`, `dockerfile`):** Supports reproducible dev shells and self-hosted stacks.
* **Why Sharbh marks it Disqualified:** Source-available terms inside `packages/backend/src/ee/LICENSE` violate Sharbh's clean-room `Apache-2.0` boundary; Sharbh routes permissive BI workloads to `Apache Superset` (`Apache-2.0`), `Redash` (`BSD-2-Clause`), or `Evidence` (`MIT`) (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Lightdash 3.554.0 (MIT + ee/ SA)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (ee/ Source-Available)"]
    Gate --> Alt1["Apache Superset (Apache-2.0)"]
    Gate --> Alt2["Redash (BSD-2-Clause)"]
    Gate --> Alt3["Evidence (MIT)"]
```

---

## Release Notes and Feature Evolution

* **`3.554.0` (`2026-12-22`, pushed `2026-12-25`, `6,308` stars, `MIT / Source-Available`):** Security release addressing five advisories across CLI file writes, warehouse catalog names, data-app routing, Markdown HTML, and webhooks.
* **Preceding tags:** `3.553.9` (`2026-12-09`) and `3.553.8` (`2026-12-09`) confirm a high-frequency continuous release cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace files:** `turbo.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `flake.nix`, `docker-compose.yml`, and `ecosystem.config.js`.
* **Safety metadata:** `release-safety.json`, `release-safety-index.json`, and `release-safety.retired-config.json`.
* **Trust scope:** Exclude `packages/backend/src/ee/` and any Lightdash runtime linkage from Sharbh distributions.
* **Keybindings:** Browser dashboard navigation only.

---

## Developer Workflow Analysis

1. **Inspect split license:** Confirm `packages/backend/src/ee/LICENSE` triggers source-available exclusion (`Disqualified`).
2. **Route permissive BI:** Select `Apache Superset` (`Apache-2.0`), `Redash` (`BSD-2-Clause`), or `Evidence` (`MIT`) for project dashboards.
3. **Avoid unsafe webhook defaults:** Never accept unsigned webhook payloads in Sharbh integrations (`GHSA-m3qf-9qjp-gwf2`, `srx-policy`).
4. **Confine CLI downloads:** Run external download CLIs inside `srx-sandbox` root mounts so bugs like `GHSA-gh7h-7hm2-x9q5` cannot touch host files (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,308` stars, `819` forks, and `1,084` open issues on `lightdash/lightdash` (`MIT / Source-Available`).
* **Query latency and stack RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-gh7h-7hm2-x9q5` (Medium, `2026-12-22`, no CVE):** CLI download command could write or delete files outside the chosen folder.
* **`GHSA-wj85-7fg6-8q8m` (Medium, `2026-12-22`, no CVE):** Warehouse catalog names were not fully validated when building project catalogs.
* **`GHSA-xw89-rpp9-8xr5` (Low, `2026-12-22`, no CVE):** Data apps could reach API routes outside the allowlist with viewer session.
* **`GHSA-4638-557h-5mv4` (Medium, `2026-12-22`, no CVE):** Some Markdown previews did not limit raw HTML before display.
* **`GHSA-m3qf-9qjp-gwf2` (Low, `2026-12-22`, no CVE):** dbt Cloud webhooks processed without signature when secret was unset.
* **User pain points:** Split `MIT` vs. source-available `ee/LICENSE` compliance ambiguity, `1,084` open issues, and five concurrent security advisories on `2026-12-22`.

---

## Architectural Trade-offs and Limitations

* **Tight dbt/agentic BI workflow vs. source-available `ee/` & auth risk:** Integrated semantic BI and data apps appeal to dbt shops, yet mixed `ee/` licensing and five `2026-12-22` advisories raise legal and security friction.
* **Hard disqualification:** Sharbh excludes Lightdash strictly from code, prompt, schema, and runtime linkage.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Strong dbt-native and agentic BI UX (`6,308` stars, `3.554.0`). | Split `packages/backend/src/ee/LICENSE` blocks clean `Apache-2.0` integration. |
| Active shipping speed with `release-safety.json` controls and `skills/`. | Five `2026-12-22` advisories and `1,084` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Validates developer demand for code-defined agentic BI dashboards. | Pure permissive alternatives (`Apache Superset`, `Redash`, `Evidence`) avoid `ee/` license risk. |
| Cloud hosting monetizes teams wanting zero self-hosted maintenance. | Unsigned webhooks and CLI traversal bugs invite security-review rejection. |

* **Strategic takeaway:** Keep Lightdash **`Disqualified`** due to `packages/backend/src/ee/LICENSE`, routing BI workloads to `Apache Superset` (`Apache-2.0`), `Redash` (`BSD-2-Clause`), or `Evidence` (`MIT`).

---

## Competitive Positioning and TCO

| Dimension | Lightdash (`3.554.0`) | Apache Superset (`6.1.0`) | Evidence (`3.0.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `MIT` + source-available `ee/` | `Apache-2.0` | `MIT` | Clean-room `Apache-2.0` core |
| Primary focus | Agentic dbt-first BI | Enterprise SQL Lab & BI | BI as code (SQL + MD) | Multi-surface Rust ADE |
| Runtime | TypeScript | Python + TypeScript | TypeScript + SQL | Pure Rust |
| Pricing / cost | `$0` CE / paid `ee/` | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** CE builds cost `$0` to run, but enterprise features require paid Telescope Technology Limited subscriptions plus multi-container hosting and legal review of `ee/`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Analytics engineer:** Wants dbt metrics compiled directly into self-serve BI dashboards.
* **Data developer:** Wants CLI workflows for previewing and deploying BI-as-code projects.
* **Security operator:** Wants signed webhooks, sanitized Markdown previews, and clean permissive licensing.
* **Switching costs and lock-in:** Moderate for saved dashboards, data apps, and `ee/` RBAC configs; dbt models remain portable.

---

## STRIDE Threat Model

| Category | Risk in Lightdash (`3.554.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unsigned dbt Cloud webhooks (`GHSA-m3qf-9qjp-gwf2`) | Fail closed when webhook secret is absent |
| **Tampering** | CLI download escapes target folder (`GHSA-gh7h-7hm2-x9q5`) | Confine file writes strictly inside `srx-sandbox` |
| **Repudiation** | Unaudited data-app route access | Log external API access in `srx-telemetry` |
| **Information Disclosure** | Warehouse catalog validation flaw (`GHSA-wj85-7fg6-8q8m`) | Use permissive BI + strict input validation |
| **Denial of Service** | Unbounded BI queries or license audit blocks | Enforce query timeouts and `Apache-2.0` allowlist |
| **Elevation of Privilege** | Data-app allowlist bypass (`GHSA-xw89-rpp9-8xr5`) + raw HTML (`4638`) | Disqualified; sanitize Markdown in Sharbh UI |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Source-available `ee/` license violation | High | Low | Legal/compliance breach | License audit gate | Exclude repo; route to `Superset`/`Evidence` |
| CLI download write/delete outside folder | High | Medium | Host filesystem loss | Version check (`< 3.554.0`) | Confine CLI tools in `srx-sandbox` |
| Raw HTML XSS in Markdown previews | Medium | Medium | Viewer session compromise | Rendering policy test | Sanitize HTML strictly before render |
| Unsigned webhook acceptance | Medium | High | Spoofed project rebuilds | Config check | Reject webhooks without configured HMAC secret |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Modern data teams built on `dbt` wanting self-serve and agentic BI dashboards. |
| **Positioning & Messaging** | Markets "Agentic BI. Analytics at the speed of code" (`lightdash.com`). |
| **Distribution & Acquisition Channels** | Distributed via `lightdash/lightdash` (`6,308` stars), Docker, npm CLI, and Lightdash Cloud. |
| **Pricing, Packaging & Monetization** | Split `MIT` core (`$0`) + source-available `ee/` / Cloud tiers (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | dbt-integrated open-core adoption converts teams into Enterprise `ee/` subscriptions. |
| **Ecosystem, Partnerships & Moats** | Deep dbt semantic integration and rapid `3.x` feature velocity. |
| **Retention, Expansion & Risks** | Embedded dashboards retain orgs; `Apache Superset` and `Evidence` win permissive-only buyers. |

### Sharbh Counter-GTM Playbook

* **Zero source-available `ee/` traps:** Sharbh ships a single clean-room `Apache-2.0` core without hidden proprietary subdirectories.
* **Fail-closed webhooks & Markdown:** Require explicit webhook secrets and strict HTML sanitization across every surface (`ADR-0008`).
* **Confined CLI output:** Never let download CLIs escape their declared workspace root (`srx-sandbox`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Lightdash Effective Today

* Connects `dbt` models directly to fast self-serve dashboards, CLI previews, and agentic BI UX (`6,308` stars, `3.554.0`).

### 2. How Sharbh Outperforms or Uses It

* **Hard license exclusion:** Marks Lightdash **`Disqualified`** due to `packages/backend/src/ee/LICENSE` with zero code, prompt, or runtime linkage (`ADR-0008`).
* **Permissive BI routing:** Points users to `Apache Superset` (`Apache-2.0`), `Redash` (`BSD-2-Clause`), or `Evidence` (`MIT`).
* **Safe-by-default UX:** Keeps Sharbh Markdown rendering sanitized, webhooks signed, and CLI writes sandboxed (`srx-sandbox`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing `MIT` files with a source-available `ee/LICENSE` requiring paid production rights and modification assignment.
* Processing webhooks silently without signatures when secrets are unset (`GHSA-m3qf-9qjp-gwf2`).
* Allowing CLI download commands or embedded data apps to escape target paths or route allowlists (`GHSA-gh7h-7hm2-x9q5`, `GHSA-xw89-rpp9-8xr5`).

---

## Primary Sources

* [lightdash/lightdash Repository (MIT / Source-Available)](https://github.com/lightdash/lightdash)
* [Lightdash Official Site](https://lightdash.com)
* [Lightdash `3.554.0` Release Notes](https://github.com/lightdash/lightdash/releases/tag/3.554.0)
* [Lightdash `packages/backend/src/ee/LICENSE`](https://github.com/lightdash/lightdash/blob/main/packages/backend/src/ee/LICENSE)
* [GHSA-gh7h-7hm2-x9q5 (CLI Download Path Traversal)](https://github.com/lightdash/lightdash/security/advisories/GHSA-gh7h-7hm2-x9q5)
* [GHSA-wj85-7fg6-8q8m (Catalog Name Validation)](https://github.com/lightdash/lightdash/security/advisories/GHSA-wj85-7fg6-8q8m)
* [GHSA-xw89-rpp9-8xr5 (Data App Route Allowlist Bypass)](https://github.com/lightdash/lightdash/security/advisories/GHSA-xw89-rpp9-8xr5)
* [GHSA-4638-557h-5mv4 (Markdown Preview Raw HTML)](https://github.com/lightdash/lightdash/security/advisories/GHSA-4638-557h-5mv4)
* [GHSA-m3qf-9qjp-gwf2 (Unsigned dbt Cloud Webhooks)](https://github.com/lightdash/lightdash/security/advisories/GHSA-m3qf-9qjp-gwf2)

---

## Cross-References

* [Cube Dossier](../cube/README.md)
* [Evidence Dossier](../evidence/README.md)
* [Apache Superset Dossier](../superset/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
