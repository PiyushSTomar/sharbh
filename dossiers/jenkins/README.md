# Jenkins

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [jenkinsci/jenkins](https://github.com/jenkinsci/jenkins) *(`www.jenkins.io`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE.txt`)
* **Language / Stack:** **Java** CI/CD automation server (`.github/`, `.idea/`, `.mvn/`, `bom/`, `cli/`, `core/`, `coverage/`, `docs/`, `src/`, `test/`, `war/`, `websocket/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jenkins** (`jenkinsci/jenkins`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jenkinsci/jenkins` | SPDX `MIT` | release `jenkins-2.596` | stars `26,865` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cli/` remote controller CLI (`jenkins-cli.jar`) over SSH/WebSocket/HTTP. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Self-hosted Java controller web application. |
| **IDE** | None | No official IDE extension in core repo. |
| **Web** | Full | Browser UI (`core/`, `war/`) with experimental Job UI enabled by default in `jenkins-2.596`. |
| **Mobile** | Partial | Improved experimental mobile web UI shipped in `jenkins-2.596` (`#27930`). |
| **Tablet** | Partial | Responsive browser interface. |
| **TV** | None | No built-in wallboard mode (requires third-party plugins). |

### Hidden Flags, Environment Variables, and Wrappers

* **Weekly release cadence (`2026-12`):** Publishes `jenkins-2.596` (`2026-12-22`), `jenkins-2.595` (`2026-12-15`), and LTS candidate `jenkins-2.592.1-rc` (`2026-12-09`).
* **Offline update-site kill switch (`jenkins-2.596`, `#28124`):** Adds a system property to disable all update-site refreshes for air-gapped controllers.
* **GitHub Advisories API:** Returns `[]` on `jenkinsci/jenkins`; Jenkins publishes security advisories on `jenkins.io/security/advisories`, not GitHub GHSAs.
* **WebSocket agent transport (`websocket/`):** Supports inbound WebSocket agents alongside legacy remoting ports.

---

## Core Concepts and Technical Mechanisms

* **Java controller core (`core/`, `war/`):** Coordinates job scheduling, credential storage, plugin classloaders, build queues, and XML state persistence inside a monolithic JVM controller.
* **Remote CLI & BOM (`cli/`, `bom/`):** Packages `jenkins-cli.jar` and a Maven Bill of Materials (`.mvn/`, `bom/`) for plugin authors.
* **WebSocket remoting (`websocket/`):** Routes agent build streams over HTTP/WebSocket tunnels instead of raw TCP JNLP ports.
* **Experimental Job UI default (`jenkins-2.596`, `#27447`):** Switches the default job view to the modernized experimental Job UI.
* **Mobile UI refresh (`jenkins-2.596`, `#27930`):** Improves layout usability on smaller mobile screens.
* **Descriptor lookup cache (`jenkins-2.596`, `#28133`):** Caches view page and help file lookups of descriptors to lower UI request overhead.
* **Disable update-site property (`jenkins-2.596`, `#28124`):** Provides a JVM system property shutting down all outbound update-site metadata refreshes.
* **Plugin ecosystem boundary:** Jenkins core carries an `MIT` license, yet thousands of external plugins introduce independent licenses, JVM code execution risks, and patch schedules.
* **Coverage & test harnesses (`coverage/`, `test/`, `src/`):** Tracks integration and regression tests inside Maven modules.
* **JVM controller vs. Rust ADE:** Jenkins requires heavy JVM memory, mutable `JENKINS_HOME` XML state, and external agent fleets, outside Sharbh's lightweight local daemon.
* **Why Sharbh uses it as Interop:** Sharbh triggers or inspects external Jenkins controllers over API/webhook boundaries and flags update-site, plugin, and `jenkins.io` advisory hygiene inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Dev["Sharbh Client / Git Webhook"] --> Ctrl["Jenkins 2.596 Controller (MIT)"]
    Ctrl --> UI["Job UI + Descriptor Cache"]
    Ctrl --> WS["websocket / Remoting Agents"]
    Ctrl --> Plugins["External Plugin Matrix"]
    Ctrl --> Srx["Sharbh srx-verify CI Audit"]
```

---

## Release Notes and Feature Evolution

* **`jenkins-2.596` (`2026-12-22`, pushed `2026-12-25`, `26,865` stars, `MIT`):** Enables experimental Job UI by default (`#27447`), improves experimental mobile UI (`#27930`), caches descriptor view/help file lookups (`#28133`), and adds a system property disabling all update-site refreshes (`#28124`).
* **Preceding releases:** `jenkins-2.595` (`2026-12-15`) and `jenkins-2.592.1-rc` (`2026-12-09`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `.mvn/`, `bom/`, `cli/`, `core/`, `coverage/`, `docs/`, `src/`, `test/`, `war/`, `websocket/`.
* **Configuration surface:** `JENKINS_HOME` XML files, JVM system properties (including `#28124` update-site disable flag), RBAC matrix plugins, and Groovy/JCasC config externally.
* **Keybindings:** Browser UI shortcuts inside `core/`.

---

## Developer Workflow Analysis

1. **Pin current LTS or `jenkins-2.596+`:** Check `jenkins.io/security/advisories` directly because GitHub Advisories API returns `[]`.
2. **Disable outbound update-site refreshes offline:** Apply `#28124`'s system property in air-gapped networks.
3. **Audit plugin licenses and CVEs separately:** Core `MIT` status does not cover third-party plugins.
4. **Trigger externally from Sharbh:** Keep JVM CI controllers out of `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `26,865` stars on `jenkinsci/jenkins` (`MIT`), latest weekly release `jenkins-2.596`.
* **Job dispatch latency and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `jenkinsci/jenkins` (all advisories publish exclusively on `jenkins.io/security/advisories`).
* **Plugin supply-chain risk:** Third-party plugins run unsandboxed inside the controller JVM, turning plugin bugs into full controller compromises.
* **User pain points:** Plugin dependency hell, mutable `JENKINS_HOME` XML backups, Groovy script maintenance, and heavy JVM resource usage compared with modern Git-native CI.

---

## Architectural Trade-offs and Limitations

* **Unmatched plugin flexibility vs. unsandboxed JVM monolith:** In-process Java plugins let Jenkins integrate with nearly any tool since 2004, yet create fragile upgrades and severe controller-level blast radius whenever a plugin carries a vulnerability.
* **External CI boundary:** Sharbh never embeds Jenkins; it targets existing enterprise controllers strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `MIT` core (`26,865` stars, `jenkins-2.596`) with weekly releases and WebSocket agents. | Heavy JVM monolith, mutable XML state, and unsandboxed in-process plugin risk. |
| Vast ecosystem reach plus `#28124` air-gap update-site disable flag. | Empty GitHub GHSA feed (`jenkins.io` only); high plugin maintenance burden. |

| Opportunities | Threats |
| :--- | :--- |
| Smooth `Interop` trigger target for legacy enterprise pipelines alongside Sharbh local runs. | Modern container-native CI (GitHub Actions, GitLab CI, Woodpecker, Tekton) erodes greenfield share. |
| Descriptor caching (`#28133`) and Job UI refresh (`#27447`) improve aging UX. | Plugin sprawl and security advisories accelerate migrations to YAML/DAG CI platforms. |

* **Strategic takeaway:** Model Jenkins strictly as an external `MIT` `Interop` CI target, enforcing external `jenkins.io` advisory checks and zero in-process plugin linkage inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Jenkins (`jenkins-2.596`) | Gitea (`v28.5.0`) | Tekton (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `MIT` (core only) | `MIT` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Java JVM monolith | Go single binary | Kubernetes CRDs | Pure Rust |
| Plugin isolation | Unsandboxed in-process JVM | External Actions runner | Container step pods | Sandboxed WASI / policy |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; enterprise teams spend heavily on plugin curation, JVM HA/backups, and Groovy pipeline upkeep.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise release engineer:** Wants legacy build jobs, custom hardware agents, and `MIT` self-hosted control behind firewalls.
* **Air-gapped platform operator:** Wants explicit update-site cutoff (`#28124`) and WebSocket agent routing (`websocket/`).
* **Security engineer:** Wants visibility into `jenkins.io/security/advisories` and strict isolation around third-party plugins.
* **Switching costs and lock-in:** Low license lock-in, very high workflow lock-in across hundreds of Groovy Jenkinsfiles and bespoke plugins; upgrade and CVE fatigue drives gradual churn toward Git-native CI or [Gitea](../gitea/README.md) Actions.

---

## STRIDE Threat Model

| Category | Risk in Jenkins (`jenkins-2.596`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen API tokens or agent secrets | Use scoped short-lived tokens externally |
| **Tampering** | Malicious plugin or Groovy script | Isolate external plugins; verify signatures |
| **Repudiation** | Mutable `JENKINS_HOME` XML edits | Drive config via signed GitOps externally |
| **Information Disclosure** | Exposed controller credentials | Never mirror Jenkins secrets into Sharbh |
| **Denial of Service** | Uncached descriptor thrash / build floods | Upgrade to `2.596+` (`#28133`); cap executors |
| **Elevation of Privilege** | Unsandboxed plugin RCE on controller | Never run untrusted plugins on controller JVM |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Plugin vulnerability grants controller RCE | Critical | Medium | Full CI secret exposure | `jenkins.io` advisory feed | Patch plugin; isolate builds; rotate secrets |
| Missed advisory (empty GHSA API) | High | Medium | Unpatched controller exposure | External advisory poll | Check `jenkins.io/security/advisories` weekly |
| Broken plugin upgrade matrix | Medium | High | Blocked CI queues | Staging controller canary | Roll back plugin `.hpi` + `JENKINS_HOME` |
| Unwanted outbound update-site call | Low | Medium | Air-gap policy breach | Egress firewall alert | Enable `#28124` disable property |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Large enterprises, regulated banks, and hardware teams running long-lived self-hosted CI estates. |
| **Positioning & Messaging** | Markets "the leading open source automation server" (`www.jenkins.io`, `jenkins-2.596`). |
| **Distribution & Acquisition Channels** | Distributed via `jenkinsci/jenkins` (`26,865` stars), `.war`/Docker/OS packages, and CloudBees ecosystem. |
| **Pricing, Packaging & Monetization** | Free `MIT` OSS (`$0`); commercial support/enterprise control planes sold by CloudBees (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Decades-deep enterprise footprint sustains maintenance contracts and plugin adoption. |
| **Ecosystem, Partnerships & Moats** | Massive plugin library, hardware-lab agent compatibility, and CDF/OSS neutrality. |
| **Retention, Expansion & Risks** | Deep Jenkinsfile lock-in retains fleets; modernization churn pulls greenfield jobs to Actions/Kubernetes CI. |

### Sharbh Counter-GTM Playbook

* **Zero unsandboxed in-process plugins:** Contrast Sharbh's fail-closed WASI/policy extensions against Jenkins's shared-JVM plugin risk (`srx-policy`, `ADR-0008`).
* **External advisory verification:** Never rely on an empty GitHub Advisories list; query `jenkins.io` bulletins in `srx-verify`.
* **Offline-first defaults:** Mirror `#28124` by disabling unsolicited outbound catalog refreshes by default.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Jenkins Effective Today

* Offers an `MIT`-licensed self-hosted automation server (`26,865` stars, `jenkins-2.596`) with WebSocket agents, descriptor caching (`#28133`), and air-gap update-site controls (`#28124`).

### 2. How Sharbh Outperforms or Uses It

* **External CI integration:** Dispatches or polls existing enterprise Jenkins pipelines externally without embedding Java or Groovy (`srx-verify`, `srx-policy`, `ADR-0008`).
* **Sandboxed local workflows:** Keeps Sharbh extensions isolated under pure-Rust policy boundaries rather than one shared controller heap.
* **Accurate advisory routing:** Explicitly flags that Jenkins CVEs live on `jenkins.io`, not GitHub GHSAs.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Executing third-party plugins unsandboxed inside the control-plane process.
* Persisting mutable core state across fragile XML file trees instead of typed schemas.
* Polling external update sites by default in restricted or air-gapped environments.

---

## Primary Sources

* [jenkinsci/jenkins Repository (MIT)](https://github.com/jenkinsci/jenkins)
* [Jenkins Official Site](https://www.jenkins.io)
* [Jenkins `2.596` Official Changelog](https://www.jenkins.io/changelog/2.596/)
* [Jenkins Security Advisories](https://www.jenkins.io/security/advisories/)
* [Jenkins `jenkins-2.596` GitHub Release](https://github.com/jenkinsci/jenkins/releases/tag/jenkins-2.596)

---

## Cross-References

* [Gitea Dossier](../gitea/README.md)
* [Tekton Dossier](../tekton/README.md)
* [Distribution Dossier](../distribution/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
