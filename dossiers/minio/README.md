# MinIO

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [minio/minio](https://github.com/minio/minio) *(`github.com/minio/minio`, archived)*
* **Access & License:** Strong network copyleft, **`AGPL-3.0`** (`LICENSE`, **archived read-only**)
* **Language / Stack:** **Go** (`go 1.24.0`, `toolchain go1.24.8`) S3-compatible object store (`.github/`, `buildscripts/`, `cmd/`, `dockerscripts/`, `docs/`, `helm-releases/`, `helm/`, `internal/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MinIO** (`minio/minio`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `minio/minio` | SPDX `AGPL-3.0` | release `RELEASE.2025-10-15T17-29-55Z` | stars `61,268` | pushed `2026-04-24` | status `ARCHIVED` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `minio` Go server binary (`cmd/`) — repository is now **archived read-only**. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless object-store daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Embedded web console removed/restricted in late OSS lines before archival. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Archived repository status:** GitHub marks `minio/minio` as `archived: true` (last pushed `2026-04-24`; final release `RELEASE.2025-10-15T17-29-55Z`).
* **Aging Go toolchain:** Final release pins `go 1.24.0` and `toolchain go1.24.8` (no further upstream security updates on GitHub).
* **Seven post-release `2026` CVEs:** Four High and three Medium advisories were published March–April `2026` after the final `2025-10-15` release tag.
* **No official homepage:** GitHub metadata `homepage` field is blank.

---

## Core Concepts and Technical Mechanisms

* **S3-compatible object store (`cmd/`, `internal/`):** Implemented erasure-coded, multi-pool S3 API storage in Go under `AGPL-3.0`.
* **Stale Go `1.24.8` runtime (`go.mod`):** Frozen on `go 1.24.0` / `toolchain go1.24.8`, missing `2026` Go toolchain security fixes.
* **Final patched advisory (`CVE-2025-62506` / `GHSA-jjjj-jwhf-8rgr`):** `RELEASE.2025-10-15T17-29-55Z` fixed High STS/service-account session policy bypass.
* **Unpatched unsigned-trailer write (`CVE-2026-41145` / `GHSA-hv4r-mvr4-25vw`):** High-severity `2026-04-14` advisory allowing unauthenticated object write via query-string credential signature bypass.
* **Unpatched Snowball write (`CVE-2026-40344` / `GHSA-9c4q-hq6p-c237`):** High-severity `2026-04-11` advisory allowing unauthenticated object write from missing signature verification in Snowball auto-extract.
* **Unpatched S3 Select DoS (`CVE-2026-39414` / `GHSA-h749-fxx7-pwpg`):** High-severity `2026-04-07` advisory for unbounded memory allocation in S3 Select CSV parsing.
* **Unpatched SSE metadata injection (`CVE-2026-34204` / `GHSA-3rh2-v3gr-35p9`):** High-severity `2026-03-27` advisory on replication headers.
* **Unpatched `ReadMultiple` traversal (`CVE-2026-42600` / `GHSA-xh8f-g2qw-gcm7`):** Medium-severity `2026-04-25` path traversal via `msgpack` body in Storage-REST endpoint.
* **Unpatched LDAP and OIDC flaws (`2026-03`):** Covers `CVE-2026-33419` (LDAP user enumeration / missing rate limit) and `CVE-2026-33322` (OIDC JWT algorithm confusion).
* **Dual disqualification:** Both **`AGPL-3.0` strong network copyleft** and **archived unmaintained status** with active High CVEs bar any Sharbh adoption.
* **Why Sharbh disqualifies it:** Sharbh excludes MinIO completely (`ADR-0008`), routing self-hosted object-storage `Interop` to actively maintained `Apache-2.0` stacks such as [Rook](../rook/README.md) (Ceph RGW S3) and cloud-standard S3 APIs.

```mermaid
flowchart LR
    Old["MinIO (AGPL-3.0 + Archived + 7 Unpatched 2026 CVEs)"] --> Block["Disqualified in Sharbh"]
    Srx["Sharbh S3 Clients / Velero / Thanos"] --> Alt["Rook Ceph RGW or Maintained S3 APIs (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`RELEASE.2025-10-15T17-29-55Z` (`2025-10-16`, last pushed `2026-04-24`, `61,268` stars, `8,461` forks, `AGPL-3.0`, `archived`):** Final GitHub release; fixed `GHSA-jjjj-jwhf-8rgr` (`CVE-2025-62506`), bumped Go toolchain to `1.24.8`, fixed StartTLS LDAP handshake (`#21582`), and checked sub-policies (`#21642`).
* **Post-release archival:** Repository archived read-only; no OSS tag patches the seven March–April `2026` CVEs.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/minio/minio`, `go 1.24.0` (`toolchain go1.24.8`), `aead.dev/mtls v0.2.1`, `tinylib/msgp`, `LICENSE` (`AGPL-3.0`).
* **Repository layout:** `.github/`, `buildscripts/`, `cmd/`, `dockerscripts/`, `docs/`, `helm-releases/`, `helm/`, `internal/`.
* **Configuration surface:** Env vars and flags only (historical reference; do not deploy archived OSS builds).
* **Keybindings:** None (headless server).

---

## Developer Workflow Analysis

1. **Block archived MinIO OSS builds:** Reject `RELEASE.2025-10-15T17-29-55Z` in CI and deployment reviews due to seven unpatched `2026` CVEs (`ADR-0008`).
2. **Ban `AGPL-3.0` linkage:** Zero MinIO source code, schemas, or Helm charts enter Sharbh.
3. **Migrate to maintained `Apache-2.0` S3 backends:** Use [Rook](../rook/README.md) (Ceph RGW) or managed S3-compatible services for [Velero](../velero/README.md) and TSDB buckets.
4. **Enforce strict S3 signature checks:** Learn from `CVE-2026-41145` and `CVE-2026-40344` by never skipping signature verification on streaming or archive uploads.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `61,268` stars and `8,461` forks on `minio/minio` (`AGPL-3.0`, archived read-only).
* **Throughput and memory footprint:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-hv4r-mvr4-25vw` / `CVE-2026-41145` (High, `2026-04-14`, unpatched on OSS):** Unauthenticated object write via query-string credential signature bypass in unsigned-trailer uploads.
* **`GHSA-9c4q-hq6p-c237` / `CVE-2026-40344` (High, `2026-04-11`, unpatched on OSS):** Unauthenticated object write via missing signature verification in Snowball auto-extract.
* **`GHSA-h749-fxx7-pwpg` / `CVE-2026-39414` (High, `2026-04-07`, unpatched on OSS):** DoS via unbounded memory allocation in S3 Select CSV parsing.
* **`GHSA-3rh2-v3gr-35p9` / `CVE-2026-34204` (High, `2026-03-27`, unpatched on OSS):** SSE metadata injection via replication headers.
* **`GHSA-xh8f-g2qw-gcm7` / `CVE-2026-42600` (Medium, `2026-04-25`, unpatched on OSS):** Path traversal via `msgpack` body in `ReadMultiple` Storage-REST endpoint.
* **`GHSA-jv87-32hw-hh99` / `CVE-2026-33419` (Medium, `2026-03-20`, unpatched on OSS):** LDAP login brute-force via user enumeration and missing rate limit.
* **`GHSA-5cx5-wh4m-82fh` / `CVE-2026-33322` (Medium, `2026-03-19`, unpatched on OSS):** JWT algorithm confusion in OIDC authentication.
* **`GHSA-jjjj-jwhf-8rgr` / `CVE-2025-62506` (High, fixed in final tag):** STS/service-account session policy bypass.
* **User pain points:** Sudden OSS archival, seven unpatched `2026` CVEs, stale Go `1.24.8` toolchain, and `AGPL-3.0` licensing friction.

---

## Architectural Trade-offs and Limitations

* **Historical single-binary convenience vs. dead OSS maintenance:** MinIO once offered easy local S3 testing, yet archival plus unpatched High authentication bypasses make OSS deployment unsafe.
* **Hard disqualification:** Sharbh excludes MinIO on license, maintenance, and security grounds simultaneously.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive historical adoption (`61,268` stars, `8,461` forks) that popularized self-hosted S3-compatible APIs. | **Archived read-only** (`2026-04-24`) with **`AGPL-3.0` copyleft** and **seven unpatched `2026` CVEs** (four High). |
| Clean S3 API compatibility baseline shaped ecosystem backup/TSDB expectations. | Frozen on Go `1.24.8` with no future upstream OSS security patches. |

| Opportunities | Threats |
| :--- | :--- |
| Migrations create demand for maintained `Apache-2.0` S3 alternatives like [Rook](../rook/README.md) Ceph RGW. | Active CVEs (`CVE-2026-41145`, `CVE-2026-40344`) expose unmigrated legacy MinIO deployments directly. |
| Sharbh can flag legacy `minio/minio` image refs during manifest review in `srx-verify`. | Enterprises face urgent migration cost off `61K`-star legacy clusters. |

* **Strategic takeaway:** Flag `minio/minio` as strictly `Disqualified` (`AGPL-3.0` + archived + unpatched High CVEs) and guide teams to maintained `Apache-2.0` S3 backends.

---

## Competitive Positioning and TCO

| Dimension | MinIO OSS (`archived`) | Rook Ceph RGW (`v1.21.5`) | Sharbh Policy (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `AGPL-3.0` (`Disqualified`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Status | **Archived read-only** | Actively maintained | Active |
| Unpatched `2026` CVEs | `7` (4 High, 3 Med) | Active patching | Fail-closed policy gates |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Unsafe unpatched | Supported | Fail-closed local-first default |
| Pricing / cost | `$0` OSS (high breach risk) | `$0` OSS | `$0` core |

* **Operational TCO:** Unpatched unauth-write CVEs and archival make MinIO OSS TCO unacceptably high despite `$0` download price.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants actively patched `Apache-2.0` S3 object storage for backups, logs, and TSDB blocks.
* **Security engineer:** Wants to find and retire archived `minio/minio` containers carrying `CVE-2026-41145` and `CVE-2026-40344`.
* **Compliance team:** Blocks both `AGPL-3.0` copyleft and unmaintained software.
* **Switching costs and lock-in:** Low at the S3 wire-protocol level (clients switch endpoints cleanly), though data-migration friction grows with bucket terabytes; archival and unpatched CVEs trigger urgent churn toward maintained backends.

---

## STRIDE Threat Model

| Category | Risk in MinIO (`archived`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | OIDC JWT alg confusion (`CVE-2026-33322`) | Ban archived MinIO images in `srx-verify` |
| **Tampering** | Unauth object writes (`CVE-2026-41145`, `CVE-2026-40344`) | Block MinIO OSS completely |
| **Repudiation** | Unpatched STS/audit bypass history | Use maintained `Apache-2.0` S3 targets |
| **Information Disclosure** | `ReadMultiple` traversal (`CVE-2026-42600`) | Migrate data to patched S3 stores |
| **Denial of Service** | S3 Select CSV OOM (`CVE-2026-39414`) | Disable/retire legacy MinIO clusters |
| **Elevation of Privilege** | SSE injection & session policy bypasses | Flag `minio/minio` refs in policy gates |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauth object write (`CVE-2026-41145`) | Critical | High | Bucket poisoning/overwrite | Image/version audit | Retire MinIO; migrate to Rook/S3 |
| Snowball unauth write (`CVE-2026-40344`) | Critical | High | Arbitrary object write | Advisory scan | Block endpoint; migrate backend |
| `ReadMultiple` path traversal (`CVE-2026-42600`) | High | Medium | Host/storage file read | Policy check | Replace archived server |
| `AGPL-3.0` license violation | High | Low | Legal exposure | `cargo xtask` check | Ban code/template reuse |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Historical target was self-hosted cloud-native teams needing S3-compatible object storage. |
| **Positioning & Messaging** | Marketed as "high-performance, S3 compatible object store, open sourced under GNU AGPLv3 license" (`archived`). |
| **Distribution & Acquisition Channels** | Historically `minio/minio` (`61,268` stars); repository is now archived read-only on GitHub. |
| **Pricing, Packaging & Monetization** | OSS repo archived; commercial MinIO enterprise pricing/ARR reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Historical bottom-up single-binary pull ended with OSS archival and migration pressure. |
| **Ecosystem, Partnerships & Moats** | Massive legacy install base (`61,268` stars) created strong S3 API inertia, now eroding rapidly. |
| **Retention, Expansion & Risks** | Archival plus seven unpatched `2026` CVEs trigger industry-wide churn to maintained alternatives. |

### Sharbh Counter-GTM Playbook

* **Active-maintenance safety positioning:** Warn teams away from archived `minio/minio` inside `srx-verify` reviews (`ADR-0008`).
* **Standard S3 migration path:** Route Sharbh-compatible backup/TSDB workflows to `Apache-2.0` [Rook](../rook/README.md) Ceph RGW or maintained cloud S3 APIs.
* **Clean-room boundary:** Zero MinIO code, Helm charts, or `AGPL-3.0` components enter Sharbh.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes MinIO Effective Today

* Historically set the bar for self-hosted S3-compatible developer UX (`61,268` stars), though the OSS repo is now **archived read-only**.

### 2. How Sharbh Outperforms or Uses It

* **Flagging archived risk:** `srx-verify` flags legacy `minio/minio` references carrying seven unpatched `2026` CVEs (`srx-policy`, `srxd`, `ADR-0008`).
* **License-clean alternatives:** Routes self-hosted object storage to maintained `Apache-2.0` [Rook](../rook/README.md).
* **Strict signature hygiene:** Never copies MinIO's skipped-signature upload paths (`CVE-2026-41145`, `CVE-2026-40344`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on an **archived read-only** server with seven unpatched `2026` High/Medium CVEs.
* Using `AGPL-3.0` strong network copyleft inside permissive tooling.
* Skipping cryptographic signature verification on streaming or archive uploads (`CVE-2026-41145`, `CVE-2026-40344`).

---

## Primary Sources

* [minio/minio Repository (AGPL-3.0, Archived)](https://github.com/minio/minio)
* [MinIO Final Release `RELEASE.2025-10-15T17-29-55Z`](https://github.com/minio/minio/releases/tag/RELEASE.2025-10-15T17-29-55Z)
* [GHSA-hv4r-mvr4-25vw (`CVE-2026-41145`)](https://github.com/minio/minio/security/advisories/GHSA-hv4r-mvr4-25vw)
* [GHSA-9c4q-hq6p-c237 (`CVE-2026-40344`)](https://github.com/minio/minio/security/advisories/GHSA-9c4q-hq6p-c237)
* [GHSA-h749-fxx7-pwpg (`CVE-2026-39414`)](https://github.com/minio/minio/security/advisories/GHSA-h749-fxx7-pwpg)
* [GHSA-3rh2-v3gr-35p9 (`CVE-2026-34204`)](https://github.com/minio/minio/security/advisories/GHSA-3rh2-v3gr-35p9)
* [GHSA-xh8f-g2qw-gcm7 (`CVE-2026-42600`)](https://github.com/minio/minio/security/advisories/GHSA-xh8f-g2qw-gcm7)
* [GHSA-jv87-32hw-hh99 (`CVE-2026-33419`)](https://github.com/minio/minio/security/advisories/GHSA-jv87-32hw-hh99)
* [GHSA-5cx5-wh4m-82fh (`CVE-2026-33322`)](https://github.com/minio/minio/security/advisories/GHSA-5cx5-wh4m-82fh)
* [GHSA-jjjj-jwhf-8rgr (`CVE-2025-62506`)](https://github.com/minio/minio/security/advisories/GHSA-jjjj-jwhf-8rgr)

---

## Cross-References

* [Rook Dossier](../rook/README.md)
* [Longhorn Dossier](../longhorn/README.md)
* [Velero Dossier](../velero/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
