# zot

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [project-zot/zot](https://github.com/project-zot/zot) *(`zotregistry.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`, module `zotregistry.dev/zot/v2` in `go.mod`) OCI-native container image registry (`.github/`, `.zap/`, `build/`, `cmd/`, `demos/`, `docs/`, `errors/`, `examples/`, `pkg/`, `scripts/`, `swagger/`, `test/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **zot** (`project-zot/zot`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `project-zot/zot` | SPDX `Apache-2.0` | release `v2.1.24` | stars `3,261` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `zot` server binary and `zli` client tooling (`cmd/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless OCI registry daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Optional web UI and GraphQL/Swagger API extensions (`pkg/`, `swagger/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Six `2026-12-08` security advisories:** Published two days after `v2.1.24` (`2026-12-06`), covering quota bypasses (`maxRepoBytes`, `storage.maxRepos`), a GraphQL repo-existence oracle, an OIDC API-key forwarding bug, and cluster address disclosure.
* **OCI-native strictness:** Targets the OCI Distribution Specification directly without Docker legacy schema assumptions.
* **Embedded Trivy scanning (`go.mod`):** Bundles `github.com/aquasecurity/trivy v0.77.0` and `trivy-db` directly into the Go module graph.
* **Multi-cloud storage backends (`go.mod`):** Pulls AWS S3 (`aws-sdk-go-v2 v1.49.1`), Azure Blob (`azblob v1.8.4`), and Google Cloud Storage (`storage v1.71.1`).

---

## Core Concepts and Technical Mechanisms

* **Single-binary OCI registry (`cmd/`, `pkg/`):** Implements OCI distribution, storage deduplication, garbage collection, search, and signature validation in one Go service.
* **Module toolchain (`go.mod`):** Declares `zotregistry.dev/zot/v2` on `go 1.27.0` with `99designs/gqlgen v0.17.98` and `bmatcuk/doublestar/v4 v4.10.7`.
* **Integrated vulnerability scanning (`go.mod`):** Imports `aquasecurity/trivy v0.77.0` for CVE indexing exposed via GraphQL resolvers.
* **Cloud object-store adapters (`pkg/`):** Supports `aws-sdk-go-v2 v1.49.1`, `Azure/azure-sdk-for-go/sdk/storage/azblob v1.8.4`, and `cloud.google.com/go/storage v1.71.1`.
* **Signature quota bypass (`GHSA-9wp9-cgc5-p4pp`, `2026-12-08`):** Medium advisory reports `maxRepoBytes` excludes cosign and notation signature layers, letting them persist past GC.
* **Forged descriptor quota bypass (`GHSA-hw9m-whvj-35rc`, `2026-12-08`):** Medium advisory allows bypassing `maxRepoBytes` via forged manifest descriptor sizes, digest pushes, and referrers manifests.
* **Repo-count quota bypass (`GHSA-r2qx-j2v3-rpcx`, `2026-12-08`):** Medium advisory bypasses `storage.maxRepos` by creating repositories through blob uploads instead of manifest pushes.
* **GraphQL authorization gap (`GHSA-g9wm-7xj5-4vj9`, `2026-12-08`):** Medium advisory reveals `ImageListWithCVEFixed` lacks repository authorization checks, exposing a private-repository existence oracle.
* **OIDC token-exchange leak (`GHSA-3mv5-2rrr-prqj`, `2026-12-08`):** Low advisory warns the OIDC proxy can forward a Zot-local API key to the upstream token endpoint.
* **Scale-out address leak (`GHSA-365g-3vrg-j68q`, `2026-12-08`):** Low advisory returns raw client errors containing cluster member addresses in HTTP `500` bodies.
* **Why Sharbh uses it as Interop:** Sharbh stores zero container registries inside `srxd`; it consumes external OCI registries over HTTPS and audits quota, auth, and GraphQL exposure inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Client["OCI Push / Pull Client"] --> Zot["zot v2.1.24 (Apache-2.0)"]
    Zot --> Store["Local / S3 / Azure / GCS Storage"]
    Zot --> Trivy["Trivy v0.77.0 + gqlgen v0.17.98"]
    Zot --> Auth["OIDC Token Exchange Proxy"]
    Zot --> Srx["Sharbh srx-verify Registry Audit"]
```

---

## Release Notes and Feature Evolution

* **`v2.1.24` (`2026-12-06`, pushed `2026-12-24`, `3,261` stars, `Apache-2.0`):** Sets image source annotation to the zot repo (`#4653`), fixes storage catalog last-name lookup, and stabilizes event/scheduler tests (`#4660`, `#4661`).
* **Preceding releases:** `v2.1.23` (`2026-11-02`) and `v2.1.22` (`2026-10-06`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `zotregistry.dev/zot/v2`, `go 1.27.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `build/`, `cmd/`, `demos/`, `docs/`, `errors/`, `examples/`, `pkg/`, `scripts/`, `swagger/`, `test/`.
* **Configuration surface:** JSON config specifying `storage.maxRepos`, `maxRepoBytes`, GC intervals, cloud storage backends, OIDC token exchange, and extension toggles (`search`, `lint`, `mgmt`, `ui`).
* **Keybindings:** Headless registry API and optional browser UI.

---

## Developer Workflow Analysis

1. **Patch past `v2.1.24` for `2026-12-08` advisories:** Track fixes covering `maxRepoBytes`, `storage.maxRepos`, and `ImageListWithCVEFixed`.
2. **Disable unauthenticated GraphQL search:** Prevent private-repository existence oracle probing (`GHSA-g9wm-7xj5-4vj9`).
3. **Restrict OIDC token-exchange channels:** Prevent Zot-local API key forwarding (`GHSA-3mv5-2rrr-prqj`).
4. **Consume OCI artifacts externally:** Keep registry servers out of Sharbh's local `Apache-2.0` `srxd` process (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,261` stars on `project-zot/zot` (`Apache-2.0`), latest release `v2.1.24`.
* **Push/pull throughput and registry RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-9wp9-cgc5-p4pp` (Medium, `2026-12-08`):** `maxRepoBytes` bypassed by cosign/notation signature manifests persisting past GC.
* **`GHSA-hw9m-whvj-35rc` (Medium, `2026-12-08`):** `maxRepoBytes` bypassed via forged manifest descriptor sizes, digest pushes, and referrers manifests.
* **`GHSA-r2qx-j2v3-rpcx` (Medium, `2026-12-08`):** `storage.maxRepos` bypassed via blob upload repo creation.
* **`GHSA-g9wm-7xj5-4vj9` (Medium, `2026-12-08`):** `ImageListWithCVEFixed` GraphQL resolver lacks repo-auth check (existence oracle).
* **`GHSA-3mv5-2rrr-prqj` (Low, `2026-12-08`):** OIDC token-exchange proxy can forward local API keys upstream.
* **`GHSA-365g-3vrg-j68q` (Low, `2026-12-08`):** Scale-out proxy leaks cluster member address in `500` error bodies.
* **User pain points:** Six simultaneous `2026-12-08` advisories, quota accounting edge cases for signatures/referrers, and smaller community footprint than [Distribution](../distribution/README.md).

---

## Architectural Trade-offs and Limitations

* **All-in-one OCI registry vs. quota/auth complexity:** Bundling Trivy, GraphQL search, OIDC proxying, and cloud storage adapters simplifies deployment, yet widened the authz and quota-accounting surface flagged on `2026-12-08`.
* **External registry boundary:** Sharbh treats `zot` strictly as an external `Interop` OCI target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` OCI-native registry (`3,261` stars, `v2.1.24`) with embedded Trivy `v0.77.0` and multi-cloud storage. | Six `2026-12-08` advisories across quota accounting, GraphQL authz, OIDC forwarding, and error leaks. |
| Single-binary Go `1.27.0` deployment with GraphQL/Swagger APIs and optional UI. | Smaller adoption base than [Distribution](../distribution/README.md) (`10,748` stars). |

| Opportunities | Threats |
| :--- | :--- |
| Strong lightweight alternative to heavy registries for air-gapped OCI artifact storage. | [Distribution](../distribution/README.md) and Harbor dominate enterprise/default registry fleets. |
| Direct OCI Distribution Spec alignment fits Sharbh external artifact pulls cleanly. | Quota-bypass bugs erode multi-tenant hosting confidence until fixed. |

* **Strategic takeaway:** Keep `zot` as a permissive `Apache-2.0` `Interop` OCI registry target while enforcing quota, GraphQL authz, and OIDC checks in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | zot (`v2.1.24`) | Distribution (`v3.1.5`) | Harbor (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Single-binary OCI + Trivy | Minimal reference registry | Full enterprise registry suite | Pure-Rust ADE daemon |
| Toolchain | Go (`go 1.27.0`) | Go (`go 1.26.0`) | Go + multi-service | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for object storage, egress, and CVE patch monitoring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants a single-binary `Apache-2.0` OCI registry with built-in Trivy scanning and zero legacy Docker baggage.
* **Security engineer:** Wants accurate `maxRepoBytes` enforcement across signature layers and zero GraphQL existence oracles (`GHSA-g9wm-7xj5-4vj9`).
* **Air-gapped team:** Wants self-contained local OCI storage backed by disk or S3-compatible stores.
* **Switching costs and lock-in:** Low for standard OCI push/pull workflows, moderate for GraphQL search integrations and JSON policy configs; quota bugs trigger evaluation of [Distribution](../distribution/README.md) or managed registries.

---

## STRIDE Threat Model

| Category | Risk in zot (`v2.1.24`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | OIDC proxy forwards local API key | Strip local auth headers before upstream calls |
| **Tampering** | Forged manifest descriptor sizes | Verify actual blob digests and byte counts |
| **Repudiation** | Unlogged GraphQL queries | Audit registry access logs externally |
| **Information Disclosure** | `ImageListWithCVEFixed` oracle / `500` leak | Require authz on every resolver; scrub errors |
| **Denial of Service** | `maxRepoBytes` / `maxRepos` bypass | Enforce backing bucket quotas and GC monitoring |
| **Elevation of Privilege** | Unscoped extension API access | Disable unused extensions and isolate tenants |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Quota bypass via signatures/referrers | Medium | Medium | Storage exhaustion | Cloud bucket usage alert | Upgrade past `v2.1.24`; cap storage externally |
| GraphQL private-repo oracle | Medium | Medium | Repo name disclosure | Query audit | Lock resolver authz or disable GraphQL |
| OIDC local API key leak | Low | Low | Credential disclosure upstream | Proxy trace audit | Strip local keys on token exchange |
| Cluster member address leak (`500`) | Low | Medium | Internal topology exposure | Response-body scan | Scrub upstream errors behind reverse proxy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native teams, CNCF adopters, and air-gapped shops seeking a lightweight OCI-native registry. |
| **Positioning & Messaging** | Markets "a vendor-neutral OCI-native container image registry" (`zotregistry.dev`, `v2.1.24`). |
| **Distribution & Acquisition Channels** | Distributed via `project-zot/zot` (`3,261` stars), CNCF Sandbox, OCI images, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise backing via cloud and telecom contributors (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developer adoption of single-binary OCI registries replaces multi-service stacks in edge/CI labs. |
| **Ecosystem, Partnerships & Moats** | CNCF neutrality, built-in Trivy scanning, cosign/notation compatibility, and GraphQL query UX. |
| **Retention, Expansion & Risks** | Multi-cloud adapter configs retain users; `2026-12-08` quota/authz wave tests multi-tenant trust. |

### Sharbh Counter-GTM Playbook

* **Verify real byte counts:** Mirror `GHSA-hw9m-whvj-35rc` by metering actual stored bytes rather than trusting caller-declared descriptors (`srx-policy`, `ADR-0008`).
* **Authorize every resolver:** Enforce per-resource checks on every search or index query (`GHSA-g9wm-7xj5-4vj9`, `srx-verify`).
* **Strip local credentials on egress:** Never forward local tokens through outbound token-exchange proxies (`GHSA-3mv5-2rrr-prqj`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes zot Effective Today

* Packs strict OCI Distribution compliance, Trivy `v0.77.0` scanning, GraphQL search, and multi-cloud storage into one `Apache-2.0` Go binary (`3,261` stars, `v2.1.24`).

### 2. How Sharbh Outperforms or Uses It

* **External OCI target:** Audits external `zot` quotas, GraphQL exposure, and patch levels inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Strict fail-closed accounting:** Measures physical bytes and checks authorization on every list/search path.
* **No embedded registry:** Keeps Sharbh focused on the pure-Rust `Apache-2.0` ADE core.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Excluding signature/referrer layers from quota accounting (`GHSA-9wp9-cgc5-p4pp`).
* Exposing private resource existence through unguarded GraphQL resolvers (`GHSA-g9wm-7xj5-4vj9`).
* Returning internal cluster addresses inside HTTP `500` error bodies (`GHSA-365g-3vrg-j68q`).

---

## Primary Sources

* [project-zot/zot Repository (Apache-2.0)](https://github.com/project-zot/zot)
* [zot Official Site](https://zotregistry.dev)
* [zot `v2.1.24` Release Notes](https://github.com/project-zot/zot/releases/tag/v2.1.24)
* [GHSA-9wp9-cgc5-p4pp (`maxRepoBytes` Signature Bypass)](https://github.com/project-zot/zot/security/advisories/GHSA-9wp9-cgc5-p4pp)
* [GHSA-hw9m-whvj-35rc (`maxRepoBytes` Descriptor Forgery)](https://github.com/project-zot/zot/security/advisories/GHSA-hw9m-whvj-35rc)
* [GHSA-r2qx-j2v3-rpcx (`storage.maxRepos` Blob Upload Bypass)](https://github.com/project-zot/zot/security/advisories/GHSA-r2qx-j2v3-rpcx)
* [GHSA-g9wm-7xj5-4vj9 (`ImageListWithCVEFixed` Oracle)](https://github.com/project-zot/zot/security/advisories/GHSA-g9wm-7xj5-4vj9)
* [GHSA-3mv5-2rrr-prqj (OIDC Local API Key Leak)](https://github.com/project-zot/zot/security/advisories/GHSA-3mv5-2rrr-prqj)
* [GHSA-365g-3vrg-j68q (Scale-out `500` Address Leak)](https://github.com/project-zot/zot/security/advisories/GHSA-365g-3vrg-j68q)

---

## Cross-References

* [Distribution Dossier](../distribution/README.md)
* [containerd Dossier](../containerd/README.md)
* [CRI-O Dossier](../cri-o/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
