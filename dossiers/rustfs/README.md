# RustFS

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [rustfs/rustfs](https://github.com/rustfs/rustfs) *(`rustfs.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Rust** workspace (`crates/*`, `rustfs/`) S3-compatible high-performance object storage (`.agents/`, `.arbitre-test/`, `.cargo/`, `.claude/`, `.config/`, `.docker/`, `.gemini/`, `.github/`, `.vscode/`, `bootstrap/`, `contracts/`, `crates/`, `deploy/`, `docs/`, `fuzz/`, `helm/`, `hotpath/`, `nix/`, `protocol/`, `rustfs/`, `scripts/`, `testdata/`, `tools/`, `vendor/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **RustFS** (`rustfs/rustfs`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rustfs/rustfs` | SPDX `Apache-2.0` | release `1.1.0` | stars `37,516` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `rustfs` Rust server binary (`rustfs/`), `crates/connect` enrollment/diagnostics agent, and Helm deployment (`helm/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless object-storage server. |
| **IDE** | Partial | Repository includes `.agents/`, `.claude/`, `.gemini/`, and `.vscode/` metadata. |
| **Web** | Full | Embedded web console assets packaged via `crates/console-assets` (`rust-embed`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict erasure-set validation (`1.1.0`):** `1.1.0` refuses to start when storage pools use different erasure set widths (for example, `4` drives in one pool and `6` in another).
* **Optional RDMA crates (`Cargo.toml`):** Ships `crates/cuobject` (NVIDIA cuObject) and `crates/nixl` (NIXL/UCX) S3-over-RDMA server crates.
* **Agentic metadata dirs:** Repository tracks `.agents/`, `.claude/`, and `.gemini/` directories alongside `fuzz/` and `hotpath/`.
* **Post-release `2026-12-21` advisories:** Eight advisories (two High, six Medium) landed three days after `1.1.0`; track patched releases closely.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust S3-compatible object store (`rustfs/`, `crates/ecstore`):** Targets direct migration and coexistence with [MinIO](../minio/README.md) (`AGPL-3.0`, archived) and Ceph RGW under `Apache-2.0`.
* **Modular crate workspace (`Cargo.toml`):** Organizes `crates/audit`, `crates/cgroup-resources`, `crates/checksums`, `crates/config`, `crates/connect`, `crates/credentials`, `crates/crypto`, `crates/data-usage`, `crates/ecstore`, and `crates/filemeta`.
* **Optional GPU/RDMA acceleration:** Adds `crates/cuobject` (`cuobject-sys`) and `crates/nixl` for optional S3-over-RDMA staging.
* **`s3s` decoupling and gateway adapters (`1.1.0`):** Lands `s3s` decoupling (`#9276`), IAM `CredentialProvider`/`PolicySource` (`#9284`), host/request-id adapters (`#9289`), and refusal auditing (`#9298`).
* **Syscall and SIMD performance work (`1.1.0`):** Cuts syscalls in PUT, DELETE, and multipart copy (`#9247`, `#9264`) and adds SIMD checksum equivalence tests (`#9217`).
* **IAM deny-override flaw (`GHSA-5w3q-7xwp-p66h`, `2026-12-21`):** High-severity advisory reports explicit IAM denies could be overridden by S3 bucket policy grants.
* **Swift bulk write flaw (`GHSA-j5h3-x9gm-6wg3`, `2026-12-21`):** High-severity advisory reports Swift bulk operations did not consistently enforce container write access.
* **Quota, tier, and legal-hold flaws (`2026-12-21`):** Medium advisories cover staged multipart uploads exceeding quota (`GHSA-f2x7-m8gh-p9q7`), storage tier bucket names redirecting outbound requests (`GHSA-552w-rwrw-7vcg`), and incomplete legal-hold updates clearing existing holds (`GHSA-273p-cwvc-x8f8`).
* **Policy-variable and credential flaws (`2026-12-21`):** Medium advisories cover policy variables widening resource matches (`GHSA-8j3r-vh3g-cf53`), table credentials persisting across identity changes (`GHSA-6q2w-qq72-9qxc`), and delete recovery stalling (`GHSA-q3g5-fj37-x2h4`).
* **Measured `1.1.0` release notes trade-offs:** Release body documents 4-node throughput regressions vs. `1.0.7` (`-2.23%` 4 KiB GET, `-6.61%` 4 MiB GET, peak RAM `185.72 MiB -> 307.93 MiB`) and 16-node bulk-delete timeouts.
* **Why Sharbh uses it as Interop:** Sharbh uses RustFS strictly as an optional external `Apache-2.0` S3-compatible storage target (strong successor to archived `AGPL-3.0` [MinIO](../minio/README.md)) without embedding multi-node erasure daemons inside `srxd` (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    S3["S3 Clients / Velero / Thanos"] --> RFS["RustFS 1.1.0 (Rust, Apache-2.0)"]
    RFS --> EC["crates/ecstore Pools (Matching Set Width)"]
    RFS --> Srx["Sharbh srx-verify Advisory and IAM Audit"]
```

---

## Release Notes and Feature Evolution

* **`1.1.0` (`2026-12-18`, pushed `2026-12-24`, `37,516` stars, `1,774` forks, `Apache-2.0`):** Enforces matching erasure-set widths across pools at startup, lands `s3s` decoupling (`#9276`), IAM gateway adapters (`#9284`, `#9289`, `#9298`), syscall cuts (`#9247`, `#9264`), SIMD checksum tests (`#9217`), and discloses `1.0.7 -> 1.1.0` throughput/memory deltas plus 16-node bulk-delete timeout investigation.
* **Manifest integrity:** Release notes publish manifest SHA-256 (`2cd7b4fd9513ea42401bb0f4ec3ce2413c74bf0e755c104408feff64b02b4d75`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `rustfs` + modular `crates/*` (`ecstore`, `audit`, `crypto`, `credentials`, `cgroup-resources`, `console-assets`, `connect`, optional `cuobject`/`nixl`), `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.agents/`, `.cargo/`, `.claude/`, `.gemini/`, `bootstrap/`, `contracts/`, `crates/`, `deploy/`, `docs/`, `fuzz/`, `helm/`, `hotpath/`, `nix/`, `protocol/`, `rustfs/`, `scripts/`, `testdata/`, `tools/`, `vendor/`.
* **Configuration surface:** Server env vars, Helm chart (`helm/`), pool erasure layouts, IAM policies, and `crates/connect` enrollment config.
* **Keybindings:** Browser console only; CLI has none.

---

## Developer Workflow Analysis

1. **Check pool erasure widths before upgrading to `1.1.0`:** Confirm every pool uses the same drive count per erasure set or startup fails cleanly.
2. **Track post-`1.1.0` security fixes:** Monitor upstream patches for the `2026-12-21` advisory wave (`GHSA-5w3q-7xwp-p66h`, `GHSA-j5h3-x9gm-6wg3`).
3. **Avoid mixing bucket grants with IAM denies until patched:** Audit S3 bucket policies and disable unused Swift endpoints (`GHSA-j5h3-x9gm-6wg3`).
4. **Consume via S3 API in Sharbh:** Keep local ADE workflows independent of multi-node object stores (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `37,516` stars and `1,774` forks on `rustfs/rustfs` (`Apache-2.0`), release `1.1.0`.
* **Upstream `1.1.0` vs. `1.0.7` 4-node/16-drive dedicated-CPU notes:** 4 KiB GET `-2.23%`, 4 KiB STAT `-2.14%`, 4 MiB GET `-6.61%`, 4 MiB Range `+2.19%`; separate 8-round peak memory rose from `185.72 MiB` to `307.93 MiB`.
* **16-node/256-drive shared-CPU bulk-delete note:** 4 of 6 `1,000`-key deletes exceeded `10s`; dedicated-CPU runs took `3.73s` (off), `3.24s` (enabled), and `2.87s` (suspended).
* **Sharbh harness metrics:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-5w3q-7xwp-p66h` (High, `2026-12-21`):** Explicit IAM denies could be overridden by S3 bucket policy grants.
* **`GHSA-j5h3-x9gm-6wg3` (High, `2026-12-21`):** Swift bulk operations did not consistently enforce container write access.
* **`GHSA-f2x7-m8gh-p9q7` (Medium, `2026-12-21`):** Staged multipart uploads could exceed bucket quota limits.
* **`GHSA-552w-rwrw-7vcg` (Medium, `2026-12-21`):** Storage tier bucket names could change outbound request destinations.
* **`GHSA-273p-cwvc-x8f8` (Medium, `2026-12-21`):** Incomplete legal-hold update could clear an existing hold.
* **`GHSA-8j3r-vh3g-cf53` (Medium, `2026-12-21`):** Policy variables could widen resource matches.
* **`GHSA-6q2w-qq72-9qxc` (Medium, `2026-12-21`):** Table credentials issued during identity change could remain valid.
* **`GHSA-q3g5-fj37-x2h4` (Medium, `2026-12-21`):** Delete recovery could stall on unrelated child objects.
* **User pain points:** Early `1.1.x` S3 edge-case compatibility gaps (ACL `InvalidDigest` connection close, HTTP/2), peak memory rise (`185.72 -> 307.93 MiB`), and dense `2026-12-21` advisory wave.

---

## Architectural Trade-offs and Limitations

* **Pure-Rust `Apache-2.0` MinIO successor vs. young-engine hardening:** RustFS fills the huge void left by archived `AGPL-3.0` [MinIO](../minio/README.md) with transparent benchmarks and `Apache-2.0`, yet its `1.1.x` line still works through IAM policy, S3 compatibility, and memory regressions.
* **External storage target:** Sharbh never embeds object-storage servers inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Rapidly growing pure-Rust `Apache-2.0` S3 object store (`37,516` stars, `1,774` forks) with transparent release benchmarking and manifest SHA-256. | Eight `2026-12-21` advisories (including IAM deny override `GHSA-5w3q-7xwp-p66h` and Swift write bypass `GHSA-j5h3-x9gm-6wg3`). |
| Built for direct MinIO/Ceph migration with optional `cuobject`/`nixl` RDMA crates and `fuzz/` harness. | Peak memory rose `185.72 -> 307.93 MiB` in `1.1.0`, plus known S3 ACL/HTTP/2 and bulk-delete edge cases. |

| Opportunities | Threats |
| :--- | :--- |
| Captures urgent migrations off archived `AGPL-3.0` [MinIO](../minio/README.md) (`61,268` stars). | [Rook](../rook/README.md) (`Apache-2.0`) Ceph RGW carries deeper multi-year production maturity. |
| Pure-Rust codebase aligns culturally with Sharbh's `Apache-2.0` ecosystem. | Early IAM/security flaws test enterprise trust unless patched briskly. |

* **Strategic takeaway:** Treat RustFS as a promising external `Apache-2.0` `Interop` S3 backend for non-critical/dev buckets now, tracking post-`2026-12-21` patches closely before production WORM/IAM roles.

---

## Competitive Positioning and TCO

| Dimension | RustFS (`1.1.0`) | MinIO OSS (`archived`) | Rook Ceph RGW (`v1.21.5`) | Sharbh Local State (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `AGPL-3.0` (`Disqualified`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Status | Active (`1.1.0`) | **Archived read-only** | Active | Active |
| Focus | Pure-Rust S3 store | Legacy S3 store | Ceph block/file/S3 | Embedded SQLite/DuckDB |
| Pricing / cost | `$0` OSS | `$0` OSS (unsafe) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `185.72–307.93 MiB` peak (test) | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Unsafe unpatched | Supported | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost with far lower complexity than Ceph/Rook; factor in rapid `1.1.x` patching cadence.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants an actively maintained `Apache-2.0` pure-Rust replacement for archived `AGPL-3.0` MinIO.
* **AI infrastructure team:** Wants high-throughput S3 (plus optional RDMA via `cuobject`/`nixl`) for datasets and checkpoints.
* **SRE operator:** Wants transparent regression notes, strict startup pool validation, and fast bulk deletes.
* **Switching costs and lock-in:** Low at the S3 API layer (compatible clients swap endpoints cleanly), while bulk data migration friction scales with terabytes; churn triggers include IAM bugs or S3 compatibility edge cases.

---

## STRIDE Threat Model

| Category | Risk in RustFS (`1.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Stale table creds across identity change (`GHSA-6q2w-qq72-9qxc`) | Track post-`2026-12-21` patches; rotate creds |
| **Tampering** | Legal hold cleared / Swift bulk write (`GHSA-273p-cwvc-x8f8`, `GHSA-j5h3-x9gm-6wg3`) | Disable Swift; test holds before WORM use |
| **Repudiation** | Missing refusal logs | Enable `crates/audit` refusal logging |
| **Information Disclosure** | Policy variables widen match (`GHSA-8j3r-vh3g-cf53`) | Avoid wildcard policy variables; scope buckets |
| **Denial of Service** | Multipart quota bypass / bulk-delete timeouts | Monitor quotas and reconcile `DeleteObjects` |
| **Elevation of Privilege** | IAM deny overridden by bucket policy (`GHSA-5w3q-7xwp-p66h`) | Patch before mixing explicit denies with grants |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| IAM deny overridden (`GHSA-5w3q-7xwp-p66h`) | High | Medium | Unauthorized S3 access | Policy audit + advisory | Apply patch; tighten bucket policies |
| Mismatched erasure pool widths (`1.1.0`) | Medium | Medium | Startup refusal | Pre-upgrade pool check | Stay on `1.0.7` or unify widths |
| Storage tier SSRF redirect (`GHSA-552w-rwrw-7vcg`) | High | Low | Outbound request diversion | Tier config lint | Pin patched version; allowlist egress |
| 16-node bulk-delete timeout | Medium | Medium | Partial cleanup after restart | Client error audit | Check per-entry results and retry |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native, AI/ML, and former MinIO teams seeking a pure-Rust `Apache-2.0` S3-compatible object store. |
| **Positioning & Messaging** | Markets "open-source, S3-compatible high-performance object storage... supporting migration and coexistence with MinIO and Ceph" (`rustfs.com`). |
| **Distribution & Acquisition Channels** | Distributed via `rustfs/rustfs` (`37,516` stars), GitHub releases with SHA-256 manifests, Helm, Nix, and Docker. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial support/ARR reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Replacement pull: teams fleeing archived `AGPL-3.0` MinIO adopt RustFS rapidly for S3 compatibility and Rust speed. |
| **Ecosystem, Partnerships & Moats** | Explosive `37,516`-star momentum, `Apache-2.0` freedom, optional NVIDIA `cuobject`/RDMA crates, and MinIO migration guides. |
| **Retention, Expansion & Risks** | Data gravity builds quickly; `2026-12-21` advisory wave and `1.1.0` memory deltas require disciplined stabilization. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat RustFS as an external `Apache-2.0` `Interop` S3 backend alongside [Rook](../rook/README.md) Ceph RGW.
* **Zero-lock-in land-and-expand path:** Keep Sharbh local state embedded in SQLite/DuckDB while letting teams target RustFS buckets for snapshots and artifacts.
* **Boundary messaging:** Track `2026-12-21` advisory fixes, validate pool widths before `1.1.0`, and keep server daemons outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes RustFS Effective Today

* Offers a breakout pure-Rust `Apache-2.0` S3 alternative (`37,516` stars, `1.1.0`) to archived `AGPL-3.0` [MinIO](../minio/README.md) with honest benchmark disclosure.

### 2. How Sharbh Outperforms or Uses It

* **Fail-closed IAM posture:** Sharbh's `srx-policy` (`Cedar`) guarantees explicit denies always win — never inheriting `GHSA-5w3q-7xwp-p66h` (`ADR-0008`).
* **External S3 `Interop`:** Uses RustFS only as an external bucket store for [Velero](../velero/README.md) or artifacts without bloating `srxd`.
* **Advisory-aware reviews:** Flags `1.1.0` IAM, Swift, and quota advisories during deployment checks (`srx-verify`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting resource-policy grants override explicit identity denies (`GHSA-5w3q-7xwp-p66h`).
* Allowing staged multipart uploads to bypass quota checks (`GHSA-f2x7-m8gh-p9q7`).
* Letting incomplete updates silently clear existing security holds (`GHSA-273p-cwvc-x8f8`).

---

## Primary Sources

* [rustfs/rustfs Repository (Apache-2.0)](https://github.com/rustfs/rustfs)
* [RustFS Official Download Page](https://rustfs.com/download/)
* [RustFS `1.1.0` Release Notes](https://github.com/rustfs/rustfs/releases/tag/1.1.0)
* [GHSA-5w3q-7xwp-p66h (IAM Deny Override)](https://github.com/rustfs/rustfs/security/advisories/GHSA-5w3q-7xwp-p66h)
* [GHSA-j5h3-x9gm-6wg3 (Swift Bulk Write Access)](https://github.com/rustfs/rustfs/security/advisories/GHSA-j5h3-x9gm-6wg3)
* [GHSA-f2x7-m8gh-p9q7 (Multipart Quota Exceed)](https://github.com/rustfs/rustfs/security/advisories/GHSA-f2x7-m8gh-p9q7)
* [GHSA-552w-rwrw-7vcg (Storage Tier Redirect)](https://github.com/rustfs/rustfs/security/advisories/GHSA-552w-rwrw-7vcg)
* [GHSA-273p-cwvc-x8f8 (Legal Hold Clear)](https://github.com/rustfs/rustfs/security/advisories/GHSA-273p-cwvc-x8f8)
* [GHSA-8j3r-vh3g-cf53 (Policy Variable Widening)](https://github.com/rustfs/rustfs/security/advisories/GHSA-8j3r-vh3g-cf53)
* [GHSA-6q2w-qq72-9qxc (Table Credential Persistence)](https://github.com/rustfs/rustfs/security/advisories/GHSA-6q2w-qq72-9qxc)
* [GHSA-q3g5-fj37-x2h4 (Delete Recovery Stall)](https://github.com/rustfs/rustfs/security/advisories/GHSA-q3g5-fj37-x2h4)

---

## Cross-References

* [MinIO Dossier](../minio/README.md)
* [Rook Dossier](../rook/README.md)
* [Velero Dossier](../velero/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
