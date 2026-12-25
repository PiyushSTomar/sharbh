# Sharbh Trika Enterprise Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** Proposed (Pre-Revenue; Remediated After Stages 5–9 Review)
* **Standard:** ASD-STE100 Issue 9
* **References:** [Business Model](./business.md) | [Dedicated Platforms](./platforms.md) | [Release Roadmap](./roadmap.md) | [Venture Readiness](./venture.md) | [GTM Strategy](./gtm.md) | [ADR-0008](../adr/0008-microvm.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Shulni Business Model](https://github.com/SharbhDev/shulni/blob/main/design/business.md) | [Prangri Business Model](https://github.com/SharbhDev/prangri/blob/main/design/business.md) | [Prangri ADR-0003](https://github.com/SharbhDev/prangri/blob/main/adr/0003-shulni-exclusive.md) | [TRADEMARKS.md](../TRADEMARKS.md)

> [!NOTE]
> All ARR, pricing, ACV, margin, cost, and headcount figures represent a **Target Model — Pre-Revenue Hypothesis**. Sharbh, Shulni, and Prangri claim zero revenue and zero customers during pre-ADE `0.0.1`.

---

## Overview

The **Sharbh Trika** groups three open-source projects: **Sharbh** (local-first Rust Agent Development Environment (`ADE`) that isolates code agents from secrets), **Shulni** (`.sn` systems language and compiler for memory-safe C11 leaf modules, with `crates/sn-base` under `Apache-2.0 WITH LLVM-exception`), and **Prangri** (Shulni-exclusive UI toolkit for Single-Board Computers (`SBCs`) and Human-Machine Interfaces (`HMIs`)).

This document defines a staged 5-horizon enterprise architecture (`H1` to `H5`) from `$0` to `$200M` annual recurring revenue (`ARR`) across two operating regimes:

* **Regime 1 (Bootstrapped, `H1–H2`, `$0` to `$20M` ARR):** Revenue and founder funds cover operating cost (`1–20` staff, matching [business.md](./business.md)). Self-hosted customer deployment only.
* **Regime 2 (Optional Scale-Up, `H3–H5`, `$20M` to `$200M` ARR):** Starts only after an explicit capital review at `>$15M` ARR, `>120%` net revenue retention (`NRR`), and `<12` month payback.

All three open-source cores stay `Apache-2.0` (`sn-base` adds `WITH LLVM-exception`) with zero entitlement code ([ADR-0019](../adr/0019-licensing.md), [ADR-0020](../adr/0020-commercial.md)). External material states the boundary clearly: **"Apache-2.0 Developer Runtime + Commercial Enterprise Control Plane and Curated Security Feeds."** Paid software lives in the planned private repository `SharbhDev/sharbh-enterprise` (created only after Pilot `#1` signs a Letter of Intent (`LOI`)), under a commercial Enterprise EULA.

**R&D focus vs. target revenue mix:** Under [venture.md](./venture.md), Act-1 (`Sharbh` Track A) receives `90%` of R&D focus and budget, while Act-2 Labs (`Shulni` and `Prangri`) receive `10%`. On target `$200M` ARR revenue mix, **`Sharbh Enterprise Suite`** carries `$185M–$190M` (`92%–95%`), and Act-2 regulated add-ons carry `$10M–$15M` (`<= 8%`) after proof gates pass.

### Key Terms and Milestone Gates

| Term | Meaning |
| :--- | :--- |
| `Act-1` / `Act-2` | `Act-1` is the primary Rust `Sharbh` ADE. `Act-2` is gated `Sharbh Labs` R&D (`Shulni` and `Prangri`). |
| `M0–M4` | Proof milestones in [venture.md](./venture.md): `M0` discovery, `M1` proofs, `M2` `v0.1.0` GA, `M3` Act-1 pilots, `M4` Act-2 model/hardware gate. |
| `G0`, `G2`, `G5`, `G8` | `Shulni` compiler gates. `G2` tests whether constrained Rust matches `Shulni` on `7B–14B` local models (`N >= 3`, `30–50` tasks). |
| `G13`, `G14`, `P-12` | `Prangri` gates: `G14-HW-PI-ZERO` (`512 MiB` Pi Zero 2 W, `<= 32 MiB` idle `VmRSS`) and `P-12` desktop `gpui` Hard Fail guard. |
| `Checkpoint 0C` | Headless CLI/TUI, sandbox, `Cedar`, and guest-agent wrapper checkpoint in [roadmap.md](./roadmap.md). |
| `V-INV-21` | `in-toto` Dead Simple Signing Envelope (`DSSE`) verification receipt bundle (`srx audit export`). |
| `OQ-S3` / `OQ-B2` | Open blockers: Juniper `srx` trademark & `sarvex@ethara.ai` IP waiver (`SECURITY.md`, `venture.md`); FIPS provider choice (`business.md`). |
| `Sharbh Gateway` | Separate optional `Apache-2.0` inference router (`SharbhDev/gateway`) in [platforms.md](./platforms.md); outside Enterprise SKUs. |

### Document Ownership Matrix

| Document | Single-Source Scope |
| :--- | :--- |
| `design/enterprise.md` (this doc) | `H1–H5` horizons, Regime 2 economics (`$20M–$200M`), 3-axis SKU taxonomy, custody matrix, and `SEAM-01`. |
| [business.md](./business.md) | **Regime 1** (`$0–$20M` bootstrapped) unit economics, entity setup, legal/escrow checklists, and `H1` pilot terms. |
| [platforms.md](./platforms.md) | Public/opt-in Six-Origin matrix, `Sharbh Hub` (`SharbhDev/hub`), and `Sharbh Gateway` ([ADR-0014](../adr/0014-platforms.md)). |
| [adr/0020-commercial.md](../adr/0020-commercial.md) | Zero-entitlement CI gate, one-way private repository wall, and Act-2 stop-loss gates. |
| `adr/0023-enterprise.md` (deferred) | Future `H4` / `#26+` decision record (skips existing [ADR-0021](../adr/0021-morph.md) and [ADR-0022](../adr/0022-mesh.md)). |
| [shulni/design/business.md](https://github.com/SharbhDev/shulni/blob/main/design/business.md) | `Shulni` zero-royalty compiler posture and `sn-base` `LLVM-exception` scope. |
| [prangri/design/business.md](https://github.com/SharbhDev/prangri/blob/main/design/business.md) | `Prangri` zero-royalty toolkit posture and `G14` / `G14 + M4` gates. |

### Buyer-Facing Value Translation Table

| Internal Term | Plain Buyer Outcome |
| :--- | :--- |
| `srx-control` (CI mode) | Stateless CI validator that checks organization agent rules before release without new VPC servers. |
| `srx-control serve` | Self-hosted policy server that connects corporate identity (`OIDC`/`SCIM`) to agent rules. |
| `srx-fleet-agent` / `srx-relay bridge` | Optional host transport process that delivers signed policy reloads and `<5s` freeze commands. |
| `srx-oracle-pool` | Isolated Customer-VPC test pool that blocks code agents from acceptance tests. |
| `2-of-3` quorum / `1-of-3` freeze | Dual hardware approval for policy changes plus single-key emergency stop for incidents. |
| Inline FinOps breaker | Spend and retry limit in `srx-llm` or `srx-gateway` that stops runaway loops before dispatch. |
| `DEP-VPC` / `DEP-AIRGAP` | Pre-configured Customer-VPC appliance or offline transfer media (zero vendor custody). |
| `DEP-CLOUD` / `SRX-SOV` | Optional `H4` metadata-only single-tenant cloud, or Sovereign Air-Gap edition for `SCIF` enclaves. |
| `20`-gate HMI pack | Signed automated report for `WCAG 2.1` contrast, `CVD` safety, non-occlusion, and Web `CSP`. |

---

## The Problem

Static notarization, triaged Vulnerability Exploitability eXchange (`VEX`), and CI validation (`Phase 1`, mapped to `H1`) plateau around `$15M–$30M` ARR (`Target Model Estimate`). Six bottlenecks block a `$200M` ARR enterprise business:

1. **MDM latency and single-key governance:** Mobile Device Management (`MDM`) check-ins take `15` minutes to `24+` hours. Large fleets (`1,000+` developers) need `<5s` revocation and `2-of-3` policy approval.
2. **Low ACV and AI seat compression:** Baseline `Regime 1` pricing (`$150–$200/dev/yr`, `$48k–$68k` blended annual contract value (`ACV`)) requires `2,200–3,125` regulated logos to reach `$150M` ARR. Pure seat pricing loses expansion when parallel agents raise output per engineer.
3. **Custody and margin traps:** Vendor-hosted cloud compute adds `$3k–$8k/mo` raw cloud COGS per tenant (`Target Model Estimate`) and triggers Data Processing Agreements (`DPAs`), HIPAA Business Associate Agreements (`BAAs`), and `$1.5M–$6M+` `FedRAMP` audits (`Target Model Estimate`). Passive dashboards and `WORM` storage lose to Datadog, Grafana, and S3 Object-Lock. Pre-scale `24x7` support (`$1.8M–$3.0M/yr` estimate for `9–12` FTEs) and Forward-Deployed Software Engineer (`FDSE`) consulting (`20%–45%` gross margin estimate) cut margins.
4. **Open-source free-riding and seat leakage:** Public `Apache-2.0` seams allow hyperscalers to recompile `srxd` and allow open-source control-plane wrappers (analogous to `Headscale` around Tailscale). Without a clear non-blocking seat-count contract, large buyers under-report seats or delay purchase orders (`POs`).
5. **Act-2 market ceiling and lifecycle gaps:** Public benchmarks for standalone safety compilers (`Ferrocene`, `AdaCore`, `IAR`) report `Undisclosed` revenue, and `Qt` earns material embedded revenue from `LGPL` dual-licensing and per-device royalties banned in `Prangri`. `Shulni` carries high `G2` risk, `Prangri` depends on `Shulni` ([Prangri ADR-0003](https://github.com/SharbhDev/prangri/blob/main/adr/0003-shulni-exclusive.md)), and `6–18` month `LTS` windows fall short of `5–15` year embedded lifecycles.
6. **Pre-`v1.0.0` runtime seam limits:** `srxd` reads `srx-advisory.db` into RAM with a `16 MiB` cap (`crates/srxd/src/lib.rs:146,177-195`). `deny.toml:78-81` and `crates/srx-verify/src/sbom.rs:29-32,73-78` ban FIPS TLS modules. `srx-audit.db` is already frozen at Checkpoint `0A` (`7` `STRICT` tables, `roadmap.md` §5.1), and active cryptographic `BLAKE3` digests require FIPS-profile separation.

---

## Goals

* **Separate two operating regimes:** Keep [business.md](./business.md) scoped to `Regime 1` (`H1–H2`, `$0–$20M` bootstrapped) and own `Regime 2` (`H3–H5`, `$20M–$200M`) economics here. Lock Year-1 conversion price for `H1` Design Partners to their pilot terms.
* **Preserve zero-entitlement cores:** Keep `44` workspace crates, `16` excluded standalone crates (including `srx-xtask`), `Shulni`, `Prangri`, and `SharbhDev/hub` free of license checks, expiry timers, and default telemetry.
* **Hit sustainable `$200M` unit economics:** Target `$185M–$190M` ARR from `Sharbh` and `$10M–$15M` (`<= 8%`) from Act-2 suites. Move `H4–H5` steady-state ACV to `$250k–$350k` (`60%` seats / `40%` enclaves, oracle lanes, modules) at `75%–85%` target gross margin.
* **Use two primary order-form meters:** Charge by **Governed Active Developers** (soft-cap annual true-up inside `srx-control`; zero `srxd` lockout) and **Isolated Security Enclaves**. Keep `ADD-ORACLE` runner lanes as an explicit optional module.
* **Enforce self-funding `H3–H5` launch gates:** Unlock `DEP-CLOUD` only at `>= 15–20` cells (`$250k+` ACV each) or a shared SRE pool. Unlock `24x7` P1 SLA (`+20%` uplift, `$50k` floor) only at `>= $30M` ARR or `>= $2M` committed uplift pool. Target `$400k–$500k` ARR/FTE (`350–500` staff) at `H5`.
* **Default to zero custody:** Deploy pre-configured Customer-VPC appliances (`DEP-VPC`) in `H1–H3`. Gate metadata-only `DEP-CLOUD` at `H4` on a disjoint registrable domain outside `sharbh.dev`.
* **Reuse existing `Apache-2.0` blocks:** Reuse `SharbhDev/hub`, `srx-policy::hub`, `srx-sandbox::hub_download`, `srx-oracle`, `ADR-0008`, `srx-cluster`, `srx-relay bridge`, `SharbhDev/gateway`, and `srx-llm` `spend_reservations`. Keep `<50 MB` `srxd` free of FinOps logic.
* **Complete minimal public seams:** All `9/9` CI-gated public seams are landed in pure Rust and verified by `cargo xtask enterprise readiness --skip-drill --json`: `SEAM-01`, `SEAM-03`, `SEAM-04`, `SpendLeaseV1`, `PricingRateCardV1`, `PolicyImport` (`srx policy import`), `ServeFinOps` (`srx-llm serve` FinOps envelopes), `Gate4-Repro` (`cargo xtask release verify-repro`), and `H1-Overlay-SMT` (`verify_org_mdm_v2_overlay_formal`).
* **Preserve Act-2 proof gates:** Gate `Shulni` `SN-*` SKUs on `M4` (`G0`, `G2`, `G14`) and `G5`/`G8` for safety tiers. Preserve [ADR-0020](../adr/0020-commercial.md) gates for `Prangri`: `srx-sbc` LTS requires `G14`; Regulated HMI requires `G14 + M4`.

---

## Non-Goals

* Do not add license checks, expiry warnings, phone-home telemetry, or lockouts inside `Apache-2.0` crates.
* Do not charge Bring Your Own Key (`BYOK`) token markups, local inference fees, or per-device embedded royalties.
* Do not build standalone Application Performance Monitoring (`APM`), FinOps Business Intelligence (`BI`), `WORM` storage backends, or custom `OCI` registries.
* Do not run `DEP-CLOUD` or vendor-hosted multi-tenant oracle pools during `H1–H3`.
* Do not ingest customer source code, bearer keys, or prompts into `DEP-CLOUD` cells at any horizon.
* Do not offer in-house `FDSE` consulting SOWs or pre-`$30M` ARR `24x7` P1 SLAs.
* Do not pursue `DO-178C` aviation certification.
* Do not call cloud marketplace runtime metering APIs (`MeterUsage`, `RegisterUsage`).

---

## Critical User Journeys (CUJs)

### CUJ 1: CISO Enforces Quorum Policy and Fleet Freeze (`H2`, `DEP-VPC`)

* **Given:** A `1,200`-developer bank deploys `srx-control serve` inside its AWS VPC and connects Okta (`OIDC`/`SCIM`). Endpoints run `rustls`-free `srxd` beside the host transport service (`srx-relay bridge` or optional root/`SYSTEM` `srx-fleet-agent`).
* **When:** Security prepares an `OrgMdm` policy update, and a responder later flags a compromised Model Context Protocol (`MCP`) server.
* **Then:**
  * Independent hardware keys sign `2-of-3` policy updates (`srx-control` holds zero quorum key). `srxd` verifies the full threshold chain on every reload and persists the signed overlay across restarts.
  * The responder signs a `1-of-3` tighten-only `EmergencyFreeze` targeting the `MCP` digest. Connected transport services deliver it in `<5s`. Freeze precedence stays sticky until a `2-of-3` thaw.
  * Offline laptops check a dual-anchor lease (signed wall-clock `not_after_ns`, monotonic `policy_epoch`, and `max_wall_ns` high-water mark). Local edits stay on `AuditWarning`; external `MCP` and `ByoProxyInjected` calls switch to `DowngradeToReadOnly`. Audit writes never stop.

### CUJ 2: VP of Engineering Controls `BYOK` Spend and Exports ROI (`H2`, `DEP-VPC`)

* **Given:** Teams run parallel agents with Anthropic/OpenAI `BYOK` keys through `srx-llm` or self-hosted `Sharbh Gateway`. The company uses Datadog for dashboards.
* **When:** A retry loop approaches the team daily spend cap.
* **Then:**
  * `srx-control` issues short-lived per-agent **spend leases** from the team cap (built on `srx-llm` `spend_reservations`). Enforcement runs locally in milliseconds with zero hot-path RPC and no `N`-agent burst race.
  * Customers apply signed override rate cards over `srx-pricing.yaml` (`0%` token markup). On cap trip, `srx-llm` fails closed unless policy enables a provisioned `ResourceLeaseBroker` local model slot (never silent downgrade on verification turns).
  * In `H2`, `srx-control` exports `OTLP`/`FOCUS` team/repo/model aggregates from synced receipts (`srx-telemetry` crate lands in `v0.4.0`). Role-based access control (`RBAC`) restricts `Principal`-level forensic views to Auditors.

### CUJ 3: Compliance Officer Audits Evidence and Blind Oracle Runs (`H3`, `DEP-VPC`)

* **Given:** The enterprise flushes signed `DSSE` receipts plus write-time partitioned manifest shards into its own S3 Object-Lock, GCS, Azure Blob Immutability, or MinIO bucket. `srx-oracle-pool` runs two-stage Firecracker workers on Linux `/dev/kvm` nodes in the VPC (`K8sJobTarget` via `srx-cluster`).
* **When:** An `ISO 42001` or `EU AI Act` auditor checks a merged production release.
* **Then:**
  * The stateless Auditor Portal reads manifest shards (optional `DuckDB` `Interop`) without scanning raw buckets and links `Pseudonymized Principal -> Policy Epoch -> MCP Digest -> Oracle Verdict -> Commit OID`.
  * Stage 2 runs Stage 1 artifacts with zero network, sanitized output, and capped retries/holdout rotation. It exports `OSCAL`/`DSSE` packs for Vanta or Drata while GDPR Art. 17 deletes only the off-WORM pseudonym map.

### CUJ 4: Global Platform Lead Operates Metadata-Only Dedicated Cloud (`H4`, `DEP-CLOUD`)

* **Given:** A Global-2000 buyer (`$350k/yr` ACV) selects `DEP-CLOUD` on a disjoint registrable domain outside `sharbh.dev` (`__Host-` cookies, per-tenant WebAuthn `rpId`). Code, prompts, keys, and oracle pools stay in the customer VPC.
* **When:** Customer `EKM` (`AWS XKS`, `GCP EKM`, or `Azure Managed HSM`) drops past the `60s` KMS cache TTL, and the team later runs an annual exit drill.
* **Then:**
  * `EKM`-gated metadata writes trip a WAL circuit-breaker and fail closed. A decoupled TLS-only relay continues `<5s` signed policy/freeze broadcasts with a bounded audit spool.
  * The `Export-to-Self-Hosted` drill migrates policy history, `policy_epoch`, and mTLS CA trust into a `DEP-VPC` appliance without split-brain.

### CUJ 5: Embedded Safety and HMI Lead Deploys Zero-Royalty Packs (`H3–H5`, Post-`M4`/`G14`)

* **Given:** `Shulni` (`M4`: `G0`, `G2`, `G14`, plus `G5`/`G8` for safety tier) and `Prangri` (`G14-HW-PI-ZERO`, plus `M4` for Regulated HMI) hold `Measured` passes. A vendor ships Linux kiosks using `srx-sbc` and `.sn` leaf modules.
* **When:** Engineering updates a firmware leaf and rolls out a UI change.
* **Then:**
  * Offline CI consumes HSM-signed `srx-sn` archives (`3–5+` year `LTS` plus optional extended-support/escrow coverage for `5–15` year lifecycles) and `DSSE` contract/stack-bound proofs.
  * At `H4`, `Prangri` deploys a signed Layer-1 `A/B` UI slot swap checked against an OS-UI ABI matrix with post-boot health-ACK watchdog rollback (OS updates stay in `RAUC`/`Mender` `Interop`). Zero per-unit royalties apply.

---

## Technical Plan (Architecture)

### 1. System Topology and One-Way Boundary

Planned private repository `SharbhDev/sharbh-enterprise` consumes versioned `Apache-2.0` crates one-way with `NOTICE` attribution and distinct package names (`sharbh-enterprise-*`). `srxd` stays `rustls`-free and runs local zero-entitlement logic. Outbound mTLS runs in a host transport process (`srx-relay bridge` or optional `srx-fleet-agent`). Under `DEP-CLOUD`, the tenant cell **replaces** in-VPC `srx-control serve` (not hybrid sync).

```mermaid
flowchart LR
    subgraph Vendor["Sharbh Release Pipeline (One-Way Outbound)"]
        HSM["HSM Signer and OS Notarization"]
        Intel["srx-advisory.db + srx-pricing.yaml"]
        HSM --> Bundle["Signed .tar.zst + SBOM + SLSA"]
        Intel --> Bundle
    end

    subgraph Customer["Customer VPC or Air-Gap Enclave (Default: Zero Custody)"]
        Mirror["srx-mirror + SharbhDev/hub (OCI 1.1)"]
        Ctrl["srx-control (H1 CI / H2 HA serve)"]
        IdP["Customer IdP (OIDC / SCIM)"]
        Trans["Host Transport (srx-relay bridge / srx-fleet-agent)"]
        Srxd["srxd (rustls-free, Zero Entitlement)"]
        Llm["srx-llm / Sharbh Gateway (Spend Leases)"]
        Oracle["H3 srx-oracle-pool (srx-cluster + KVM)"]
        Sink["Customer Datadog / Object-Lock WORM"]
        Portal["H3 Stateless Auditor Portal (DuckDB)"]

        Mirror --> Ctrl
        IdP --> Ctrl
        Ctrl -->|"2-of-3 OrgMdm / 1-of-3 Freeze"| Trans
        Trans -->|"Signed Overlay Reload / Freeze"| Srxd
        Ctrl -->|"Spend Leases + srx-pricing.yaml"| Llm
        Srxd --> Llm
        Llm -->|"Receipt Metadata + Seat Counts"| Trans
        Trans -->|"Sync + CMD_DIAG_BUNDLE (opt-in)"| Ctrl
        Ctrl -->|"OTLP / FOCUS / Manifest Shards"| Sink
        Llm -->|"Stage 1 Artifact / Stage 2 Verdict"| Oracle
        Sink --> Portal
    end

    subgraph Cloud["H4 Opt-In (Replaces In-VPC Ctrl): Disjoint Domain"]
        Cell["DEP-CLOUD (Metadata + CMK/EKM)"]
        Relay["Decoupled TLS Freeze Relay"]
    end

    Bundle --> Mirror
    Trans -.->|"H4 Only (PrivateLink, Replaces Ctrl)"| Cell
    Relay -.->|"Freeze Survives EKM Outage"| Trans
```

### 2. Commercial Components and `Apache-2.0` Reuse

| Component | Horizon | Reuse Base | Key Contract |
| :--- | :---: | :--- | :--- |
| `srx-control` (CI mode) | `H1` | `srx-verify::cedar_smt` (`verify_org_mdm_v2_overlay_formal`) | Stateless `cvc5` checks (timeout/RAM capped) in customer CI via `srx org verify --kind reload --check-smt`; offline org key signs `OrgMdm`. |
| `srx-mirror` | `H1–H2` | `SharbhDev/hub`, `srx-policy::hub`, `hub_download` | Notarized `.tar.zst`, `srx-advisory.db` (weekly `H1` + Top-`15–25` `MCP` `Cedar`/digest packs; daily `H2+`), `srx-pricing.yaml`, `OCI` 1.1 mirrors. |
| `ADD-CATALOG` & `SRX-TEAM` edge | `H2–H3` | Pure-Rust build CI + external MoR | `H2`: `<= 15` permissive pure-Rust/`WASI` weekly rebuilds (`>= 2` FTEs, no 3P IP indemnity) + disjoint-domain MoR pull tokens. `H3`: `50–100+` daily `WASI 0.3` factory (`6–10` FTEs). |
| `srx-control serve` (HA) | `H2` | Pure Rust (`hyper 1.x`, `rustls`, `ring`) + Postgres HA | `OIDC`/`SCIM` to `Cedar`, push fan-out with backoff, mTLS PKI rotation, soft-cap seat true-up. |
| Transport sidecar | `H2` | Evaluate `srx-relay bridge` before new `srx-fleet-agent` | Root/`SYSTEM` mode (user mode = `BestEffort`); `srxd` verifies multi-sig frames directly. |
| FinOps & Metering | `H2` | `srx-llm` `spend_reservations` + `SharbhDev/gateway` | Per-agent spend leases, `srx audit roi` 3-bucket receipt, wired/VPC `srx-mesh` admission, `X-Srx-Route-Attestation` in `ext_jcs`. |
| `srx-oracle-pool` | `H3` | `srx-oracle`, [ADR-0008](../adr/0008-microvm.md), `srx-cluster` | Linux `/dev/kvm` Firecracker 2-stage (`macOS`/`Windows` = `BestEffort`); retry caps & holdout rotation. |
| Auditor Portal | `H3` | `DuckDB` (`Interop`) | Stateless queries over write-time WORM manifest shards (`S3`/`GCS`/Azure/MinIO); GDPR pseudonym map. |
| Switchboard IaC | `H4` | Isolated tenant VPC templates | Disjoint registrable domain, PrivateLink, `CMK`/`EKM` (`<= 60s` TTL) + decoupled TLS freeze relay. |
| Act-2 Packagers | `H3–H5` | `srx-sn`, `srx-sbc`, `20`-gate verifier | `3–5+` year `LTS` + extended escrow option; Layer-1 `A/B` UI OTA + `RAUC`/`Mender` `Interop`. |

### 3. Pre-`v1.0.0` Seam Scope (Minimal)

The public workspace keeps `44` crates plus `16` excluded standalone crates (including `srx-xtask`). Existing seams stay ungated: `check_zero_entitlement_boundary` (`crates/srx-xtask/src/validate.rs`, scanning workspace crates plus checked-out submodules `shulni`, `prangri`, `gateway`, `hub`, and `catalog`), `CMD_AUDIT_EXPORT` (`0x0076`), `CMD_DIAG_BUNDLE` (`0x0077`, strictly manual opt-in), `DaemonStatus` digests (`crates/srxd/src/lib.rs:212-235`), frozen `7`-table `srx-audit.db` (`crates/srx-store/src/ddl.rs:1155-1354`), `FsMdmPolicyLoader` (`crates/srx-kernel/src/mdm.rs:10-494`), and default `EgressTier::AirgapLocal = 0`. Note: `srxd` has no `srx-advisory.db` reader beyond `probe_advisory_db_sha256` today.

* **`SEAM-01` (Landed — Pre-`v1.0.0` Phase B):** Removed `16 MiB` heap `std::fs::read` cap in `crates/srxd/src/lib.rs` and `crates/srx/src/audit.rs` (`MAX_ADVISORY_DB_BYTES = 512 MiB`). Both use `O_NOFOLLOW` streaming `SHA-256` (`srx_policy::sha256_hex_lower_reader`) with atomic CAS import into read-only mode `0o400` blobs (`advisory-cas/<sha256>.db`). Verified with Unix E2E, CLI parity, and cross-platform RPC swap tests.
* **`SEAM-02` (`OQ-B2` Deferred — Not a Pre-`v1.0.0` Edit):** `BLAKE3` is a **cryptographic, non-FIPS** hash used in active code (`ddl.rs:1144`, `daemon_rpc.rs:2273-2280`, `llm.rs:33`, `ADR-0015`, `adr/0022-mesh.md:27`, and `ADR-0010` 48-byte QR XOF). Under `ADD-FIPS` (funded anchor PO), align to an [ADR-0010](../adr/0010-pqc.md) FIPS 180-4/202 digest allowlist (`SHA-256`, `SHA-384`, `SHA-512`, `SHA3-256`, `SHAKE256`), choose `aws-lc-rs/fips` vs. OS-native FIPS (`OQ-B2`), and exempt separately attested `ADD-FIPS` builds from byte-identical diff against the default `ring`/`libcrux` tag (see [verify.md](../specs/verify.md) §3.4 Gate 4).
* **`SEAM-03` (Landed — Stages 1–5 + `srx policy import`):** Stage 1 implements wire opcodes and strict DTOs (`0x00B3..=0x00B6` in `crates/srx-proto/src/daemon_rpc.rs`) plus `srx-policy::quorum` (`2-of-3` forbid-only overlay, `1-of-3` freeze selector cap, `2-of-3`/`3-of-3` rotation, and dual-anchor offline lease checks). Stage 2 implements non-rewindable `KERNEL_V8_USER_VERSION = 8` `org_policy_state` (`crates/srx-store/src/ddl.rs` and `kernel_db.rs`) plus `srxd` RPC dispatch rejecting `SocketPlane::Worker` (`crates/srxd/src/lib.rs`, verified in `enterprise_e2e.rs` and `org_policy_v8.rs`). `srx policy import` verifies and imports signed `OrgMdm` v2 quorum bundles (`--bundle --roots`, offline or `--via-daemon`) and signed `OrgMdm` v1 policies while preserving sticky freeze state. See [proto.md](../specs/proto.md) §3.3.2, [kernel.md](../specs/kernel.md) §3.2.5, and [sandbox.md](../specs/sandbox.md) §3.3.1.
* **`SEAM-04` (Landed — Code & Specs):** Implemented `srx_proto::TraceContext` (`EXT_TAG_TRACE_CTX` <-> W3C `traceparent`), `srx_kernel::FinOpsExtV1` (`"srx_finops_v1"` namespace with `65_536`-byte fail-closed cap), `srx-store` `normalize_ext_jcs` validation (`audit_db.rs`), and live `srx-llm serve` receipt emission (`"srx_finops_v1"` + `"finops"` local offload metrics, with startup verification of `--org-roots`, `--pricing-card`, `--spend-lease`, and `--cost-center`). CLI consumers `srx audit roi` (`--cost-center`) and `srx audit verify-bundle` (`audit-roi/v1`) live in `crates/srx/src/audit.rs`. See [kernel.md](../specs/kernel.md) §3.2.5 and [proto.md](../specs/proto.md) §3.3.2.
* **`SpendLeaseV1` (`CUJ 2`, Landed — Code & Specs):** Implemented `#![no_std]` `srx_proto::SpendLeaseV1` (`SPEND_LEASE_V1_SCHEMA_VER = 1`), Ed25519 verification in `srx_policy::quorum` (`sharbh-spend-lease-v1\n`, `7 d` max TTL, `60 s` clock-skew window), `KernelStore` release/target-sum/expiry helpers on `spend_reservations` (zero schema bump), local anti-burst enforcement in `srx_llm::SpendLeaseLedger` and `LlmRouter` (no `ModelIntent::Verify` downgrade; `<50 MiB` `srxd` stays FinOps-free), and offline `srx org sign-lease` / `verify --kind lease`.
* **`PricingRateCardV1` (`CUJ 2`, Landed — Code & Specs):** Implemented `#![no_std]` `srx_proto::PricingRateCardV1` and `ModelPriceOverride`, Ed25519 verification in `srx_policy::quorum` (`sharbh-pricing-rate-card-v1\n`, `90 d` max TTL, `zero_byok_markup = true`, `<= 256` overrides, 64-hex `pricing_rev` digest), zero-dependency `srx_llm::OverrideModelCatalog`, offline `srx org sign-pricing` / `verify --kind pricing`, and runtime consumption in `srx audit roi`, `srx audit verify-bundle`, and `srx-llm catalog` (`--pricing-card` + `--pricing-roots`).

### 4. Deployment, Custody, and Origin Isolation Matrix

| Topology | Data Leaving Customer Infra | Key Custody & Continuity | Compliance / Accreditation | Earliest Horizon |
| :--- | :--- | :--- | :--- | :---: |
| `DEP-VPC` (Default) | None (opt-in allowlist `CMD_DIAG_BUNDLE` only) | Customer KMS + Object-Lock | Customer enclave ATO delta review (no vendor SaaS ATO) | `H1` |
| `DEP-AIRGAP` | None (physical `.srx-depot/` media) | Offline HSM + `TUF`/`DSSE` epochs | Customer `SCIF` delta review; annual PO seat attestation | `H1` |
| `DEP-CLOUD` (Opt-in) | Metadata only (sanitized allowlist; zero code/keys/prompts) | Single-tenant VPC, PrivateLink, `CMK`/`EKM` (`<= 60s` TTL) + decoupled TLS freeze relay | `>= 15–20` cells or shared SRE pool; `DPA`/`BAA` | `H4` |

`DEP-CLOUD` hosts and the `H2` `SRX-TEAM` MoR checkout / CI pull-token mirror use a **disjoint registrable commercial domain outside `sharbh.dev`** (name TBD at `H2`/`H4`), `__Host-` cookies, and per-tenant WebAuthn `rpId` pinning — eliminating RFC 6265 same-site overlap with the six origins in [platforms.md](./platforms.md) §2. Sharbh builds zero custom `OCI` registry software.

### 5. Orthogonal 3-Axis SKU Taxonomy and 2-Meter Order Form

Limit every enterprise order form to **two primary meters**:

1. **Governed Active Developers:** Unique human principals in `OIDC`/`SCIM` or `90`-day `DSSE` receipts (shared CI runners and local subagents consume zero seats; `DEP-AIRGAP` uses annual PO reconciliation). Soft-cap true-up runs inside `srx-control` only.
2. **Isolated Security Enclaves (`H1–H2`) -> Verified Autonomous Capacity (`H3+`):** Logical regulated trust boundaries mapped to dedicated `OrgMdm` roots and idempotent audit sinks (`H1–H2`), expanding in `H3` to include optional `ADD-ORACLE` Firecracker lanes and `srx-control`-orchestrated fleet slots. DIY `Apache-2.0` local and CI agents remain `$0`.

| Axis | Code | Scope |
| :--- | :--- | :--- |
| **Axis A — Edition** | `SRX-OSS` | Free `Apache-2.0` (`sn-base`: `WITH LLVM-exception`) forever. |
| **Axis A — Edition** | `SRX-PILOT` | `90`-day fixed pilot (`$15k–$50k`, `100%` Yr-1 credit, Yr-1 conversion price locked). |
| **Axis A — Edition** | `SRX-TEAM` | `H2`-gated self-serve (`$499/mo` or `$399/mo` annual, `<= 20` `90`-day committers, `1` enclave, async only; disjoint MoR origin). |
| **Axis A — Edition** | `SRX-ENT` | Enterprise Suite (`H2`: `$75k–$180k` ACV; `H4–H5`: `$250k–$350k` ACV at `60%` seats / `40%` autonomous capacity & modules). |
| **Axis A — Edition** | `SRX-SOV` | Sovereign Air-Gap (`$100k+` base, offline media; `H1` air-gap uses `SRX-PILOT` until `H3`). |
| **Axis B — Topology** | `DEP-VPC` \| `DEP-AIRGAP` \| `DEP-CLOUD` | Customer-VPC default \| Offline media \| `H4` metadata-only cloud (`$250k+` floor). |
| **Axis C — Track A Modules** | `ADD-SEC` \| `ADD-CATALOG` \| `ADD-VAULT` \| `ADD-ORACLE` \| `ADD-FIPS` \| `ADD-OPS` | Daily intel \| Hardened `MCP`/`WASI` rebuilds (`H2` `<= 15` permissive weekly -> `H3` `50–100+` daily `WASI 0.3`, `+$15k–$50k/yr`) \| Crosswalks + Auditor Portal \| Blind-holdout runner lanes \| CMVP FIPS (`OQ-B2`) \| `+20%` `24x7` P1 (`>= $30M` ARR or `>= $2M` uplift) & TAM (`1/$3–5M` ARR). |
| **Axis C — Act-2 Modules** | `SN-LTS` \| `SN-QUAL` \| `PN-SBC` \| `PN-HMI` | `Shulni` LTS (`M4`) \| Safety tier (`G2`+`G5`+`G8`) \| `Prangri` SBC LTS (`G14`) \| Regulated HMI (`G14`+`M4`). Zero royalties. |

### 6. Staged 5-Horizon (`H1–H5`) Gating Table

Track A (`Sharbh`) and Act-2 (`Shulni`/`Prangri`) gates sit in separate columns per `K-INV-15` independence.

| Horizon | ARR & Staff | Track A Enterprise Gate | Act-2 Labs Gate (`<= 8%` ARR) | Unlocked Capabilities | Deferred / Blocked |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **H1: Zero-Infra Wedge** *(Regime 1)* | `$0 -> $1M` (`1–3` eng; post-pilot subs reach `$1M`) | `M0–M1`, `Checkpoint 0C`, `OQ-S3` closed, COI/escrow, `SEAM-01` | None (`M4` running in parallel; `0` paid SKUs) | CI `srx-control`, `srx-mirror` (weekly `srx-advisory.db` + Top-`15–25` `MCP` `Cedar`/digest packs), open `V-INV-21` PR receipt (`srx verify pr-receipt`), notarized `.tar.zst`, `SOC 2` CLI, `1` `6m` `LTS`, PO `#1–#25`, `DEP-AIRGAP` (`SRX-PILOT`) | `SRX-TEAM`, `ADD-CATALOG` rebuilds, `srx-control serve`, FinOps claims, `ADD-ORACLE`, `ADD-FIPS`, `24x7` P1, `DEP-CLOUD`, MSSP/insurance |
| **H2: Fleet Control** *(Regime 1)* | `$1M -> $20M` (`6–20` staff; `$75k–$180k` ACV) | `M2` (`v0.1.0`), `M3`, `v0.2.0`, `SOC 2 Type II`, AWS -> Azure POs, `SEAM-03`/`04` `specs/`, `ADEMark` cost-delta receipt | None (`0` paid SKUs until `M4` `Measured`) | HA `srx-control serve` (`DEP-VPC`), `OIDC`/`SCIM`, `<5s` freeze, `SRX-TEAM` (`>= 3` conversions, `>= 3–6` staff), `ADD-CATALOG v1` (`>= $2M`, `>= 2` FTEs, `<= 15` permissive), spend leases + `srx audit roi` + wired/VPC `srx-mesh`, Vanta/Drata CI uploads, daily `ADD-SEC`, soft-cap `#26+`, `1` `6m` `LTS` pre-`v1.0.0` | `DEP-CLOUD`, `24x7` P1, `ADD-ORACLE`, `ADD-CATALOG v2`, `ADD-FIPS`, `SRX-SOV`, MSSP, cyber-insurance, Act-2 |
| **H3: Autonomous Scale** *(Regime 2)* | `$20M -> $100M` (`30–180` staff; `$200k–$350k` ACV) | Capital review (`>$15M`, `>120%` NRR), `v0.4.0` (`srx-telemetry`) + `v1.0.0`, `ISO 27001`, GCP PO, Certified SIs/MSSPs (`>= $3M–$5M` ARR, `20%–30%` margin) | `M4` (`G0`/`G2`/`G14`) `Measured`; `G14-HW-PI-ZERO` | `srx-oracle-pool` + Verified Autonomous Capacity, `ADD-CATALOG v2` (`6–10` FTEs, `50–100+` daily `WASI 0.3`), OpenSSF/CNCF `V-INV-21` submission, Auditor Portal, `ADD-FIPS` (`OQ-B2`), `SRX-SOV`, `2` `12–18m` `LTS`, `24x7` P1 (`>= $30M` or `>= $2M` pool), TAMs; non-certified `SN-LTS` / `PN-SBC` / `PN-HMI` (`3–5+` yr `LTS`) | `DEP-CLOUD`, vendor oracle compute, TÜV cert, `Prangri` `A/B` OTA, cyber-insurance underwriting |
| **H4: Dedicated Plane** *(Regime 2)* | `$100M -> $150M` (`180–350` staff) | `>= 15–20` `DEP-CLOUD` cells (`$250k+`) or shared SRE pool; `EKM` + exit drills | `Shulni v1.0`; `Prangri` `A/B` ABI/health-ACK harness | `DEP-CLOUD` (disjoint domain, `CMK`/`EKM`, decoupled freeze relay), multi-enclave forensics, `Prangri` Layer-1 `A/B` UI OTA (`RAUC`/`Mender`), `99.95%` SLA; cyber-insurance underwriting exploration (`>= 500–1,000` governed orgs) | Vendor code/sandbox compute, royalties, `BYOK` markups |
| **H5: Critical Trika** *(Regime 2)* | `$150M -> $200M+` (`350–500` staff; `$400k–$500k`/FTE) | Optional `FedRAMP` Mod/High (if ROI proven); regional sovereign partners | `G5`/`G8` + `$1M+` target co-funded assessor (`OQ-E2`); attested `100k+` `Prangri` devices | Accredited `SN-QUAL` kit (target `10k+` RTM tests, `5`-yr errata + escrow option); unified Trika `DSSE` provenance; Sovereign `DEP-CLOUD` | Permanent ban: `BYOK` markups, device royalties, OSS entitlement code, `DO-178C` |

**Quantitative Stop-Loss Triggers (Retained from [business.md](./business.md) §5 and [venture.md](./venture.md)):**
1. Fewer than `2` paid pilots (`>= $15k`) within `6` months of `Checkpoint 0C` pauses commercial server work.
2. Average pilot renewal below `$15k/yr` pivots away from enterprise SLA sales.
3. Pilot support exceeding `6` hrs/week pauses Pilot `#4` until scope tightens or floor price rises.
4. Two missed `M4` cycles archive `Shulni` publicly (`OQ-E1` governs `Prangri`).

*(Operational upgrades: `H1` -> `H2` migrates `OrgMdm` and `policy_epoch` monotonically into `srx-control serve`. `H2` -> `H4` -> `H2` transfers tenant policy history and re-points mTLS CA trust atomically via `Export-to-Self-Hosted`.)*

---

## Strategic Frameworks

### SWOT Analysis

| Quadrant | Assessment |
| :--- | :--- |
| **Strengths** | Zero-custody `DEP-VPC` default (`85%+` target GM); zero `BYOK` markup; `Apache-2.0` runtime; existing `hub`, `gateway`, `oracle`, `relay`, and `0x0076`/`0x0077` seams. |
| **Weaknesses** | Pre-revenue `0.0.1`; solo maintainer; `M4` runner awaits physical `srx-m4` hardware (`crates/srx-xtask/src/sn.rs`, `.github/workflows/m4-track-b.yml`); `G14-HW-PI-ZERO` stays `harness_ready` (physical Pi Zero 2 W pending); `OQ-S3` and `OQ-B2` open. |
| **Opportunities** | `1,000+`-seat demand for agent governance, `ISO 42001` / `EU AI Act` proofs, and AWS/Azure/GCP committed-spend Private Offers. |
| **Threats** | Hyperscaler forks of `srxd`; open-source control-plane wrappers; Datadog/Grafana bundling agent dashboards; `12–18` month regulated procurement; `G2` stop-loss. |

### Competitive Positioning and TCO

Target Model figures compare against publicly disclosed tiers; unverified rival revenues are `Undisclosed` (`P-06`).

| Platform | Pricing Shape | Custody / Air-Gap | Token Markup | Expansion Axis | Exit Path |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Sharbh Enterprise** (`H4–H5` target) | `$480–$900/dev/yr` (`60%` seats / `40%` enclaves & modules; `$250k–$350k` ACV) | `DEP-VPC`/`DEP-AIRGAP` default; `H4` metadata-only `DEP-CLOUD` | `0%` | Enclaves + optional `ADD-ORACLE` + modules | `Apache-2.0` `srxd` + `Export-to-Self-Hosted` |
| **GitLab Ultimate / Dedicated** | `Undisclosed` custom Dedicated (Ultimate tier published separately) | Self-managed or single-tenant AWS | Credit add-ons | Seats + credits | Proprietary EE |
| **GitHub Enterprise + GHAS** | Published per-seat / per-committer tiers | Cloud-first; limited air-gap | Copilot fees | Active committers | Closed platform |
| **Grafana Enterprise** | Cloud min / custom self-managed (`Undisclosed` enterprise quotes) | Self-managed or SaaS | N/A | Telemetry ingest | `AGPLv3` core |
| **Ferrocene / Qt** | Qualified toolchain / `LGPL` dual-license + commercial per-device royalties (`Undisclosed` revenues) | Offline toolchains | N/A | Qualified targets / device units | Open `rustc` / `LGPL` audit |

### Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Commercial Wedge | Switching Cost Reducer |
| :--- | :--- | :--- | :--- |
| **CISO (`H1–H4`)** | Enforce `<5s` freeze, `2-of-3` quorum, and FIPS compliance. | `srx-control serve` + `ADD-SEC` | Wraps existing agents; zero source custody. |
| **VP Engineering (`H2–H3`)** | Scale parallel agents with capped `BYOK` spend. | Spend leases + `ADD-ORACLE` | Exports to Datadog/Grafana; `0%` markup. |
| **Compliance Officer (`H2–H4`)** | Prove lineage for `SOC 2`, `ISO 42001`, `EU AI Act`. | Auditor Portal over customer WORM | `OSCAL`/`DSSE` for Vanta or Drata. |
| **Embedded / Safety Lead (`H3–H5`)** | Certify `.sn` leaves and ship zero-royalty kiosks. | `SN-QUAL` + `PN-HMI` packs | `3–5+` yr `LTS` + escrow; `RAUC`/`Mender`. |

### Go-to-Market (GTM) Strategy

| Horizon | Primary Channel | Buyer Motion | Commercial Milestone |
| :--- | :--- | :--- | :--- |
| **`H1`** | Direct ACH/wire PO | `90`-day `SRX-PILOT` (max `3` concurrent, `<= 4` hrs/wk) | `3–5` Design Partners; Yr-1 price lock |
| **`H2`** | AWS then Azure Private Offers (contract only) | Bottom-up `Apache-2.0` -> CISO fleet control | `25+` orgs, `SOC 2 Type II`, `$20M` ARR |
| **`H3`** | GCP Private Offer + Certified SI Partners | Verification pools + compliance portal + Act-2 previews | `>120%` NRR, `$30M+` `24x7` P1 gate |
| **`H4–H5`** | Regional sovereign partners | `DEP-CLOUD` (`15–20+` cells) + accredited `SN-QUAL` | `$150M–$200M+` ARR (`350–500` staff) |

### TRIZ Contradiction Resolutions

| # | Contradiction | Pattern | Resolution |
| :--- | :--- | :--- | :--- |
| 1 | `Apache-2.0` purity vs. seat integrity | Inversion + Asymmetry | Soft-cap true-up and `2-of-3` provenance in `srx-control`; daily `srx-advisory.db`. |
| 2 | Zero `BYOK` markup/royalties vs. `>120%` NRR | Segmentation | Two meters (Developers + Enclaves) plus `ADD-ORACLE` and `3–5+` yr Act-2 `LTS`. |
| 3 | `AirgapLocal` vs. `<5s` freeze & `DEP-CLOUD` | Separation in Space | `rustls`-free `srxd` + host transport; metadata-only `DEP-CLOUD` + decoupled freeze relay. |
| 4 | High-touch assurance vs. `75%–85%` GM | Self-Service | Automated `CMD_DIAG_BUNDLE` triage, `1`-to-`N` CI packs, `+20%` `24x7` uplift, SIs. |
| 5 | Observability value vs. Datadog/Grafana | Extraction | Emit `OTLP`/`FOCUS`/`OSCAL`; monetize spend leases, ROI, and WORM manifest joins. |

---

## Risks & Limits

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue fork or fake control plane impersonates Sharbh. | [TRADEMARKS.md](../TRADEMARKS.md), `sharbh-enterprise-*` labels, pinned `TUF`/`DSSE` roots. |
| **Tampering** | Poisoned `srx-advisory.db` or forged `2-of-3` update. | Atomic CAS import (`SEAM-01`), independent hardware quorum keys, [ADR-0010](../adr/0010-pqc.md) FIPS digests. |
| **Repudiation** | Disputed policy change or oracle pass. | Hardware `2-of-3` signatures, immutable `7`-table `srx-audit.db`, customer Object-Lock. |
| **Information Disclosure** | `DEP-CLOUD`, `CMD_DIAG_BUNDLE`, `V-INV-21` PR receipts, or `Principal` PII leaks data. | Metadata-only `DEP-CLOUD`, disjoint domain, allowlist `0x0077` & `V-INV-21` PR receipts, RBAC + pseudonymized IDs. |
| **Denial of Service** | Compromised `1-of-3` key or `EKM` outage freezes fleet. | `1-of-3` selector cap, `2-of-3` global kill/thaw, decoupled TLS freeze relay, `cvc5` timeout caps. |
| **Elevation of Privilege** | Expired `SRX-TEAM` token/PO or user-space sidecar kill disables controls. | Zero entitlement code in `srxd`; revoked MoR tokens stop only future mirror pulls; root/`SYSTEM` transport (`BestEffort` otherwise). |

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection Gate | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| `srxd` hits `16 MiB` `srx-advisory.db` cap | High | High | `>32 MiB` fixture test | Ship `SEAM-01` before `v1.0.0`. |
| `DEP-CLOUD` launches below break-even | Critical | Medium | `<15–20` cells gate | Keep `DEP-VPC` default; share SRE pool first. |
| `24x7` P1 or `FDSE` erodes margins | High | High | `<$30M` ARR / `<$2M` pool | Automated `0x0077` triage + Certified SIs. |
| Reboot resets offline lease clock | High | Medium | Dual-anchor soak test (`SEAM-03`) | `not_after_ns` + `policy_epoch` + `max_wall_ns`; segmented defaults. |
| `SEAM-04` `ext_jcs` exceeds `64 KiB` | Medium | Low | `ext_jcs` bound test | Enforce `v1` FinOps JSON cap; reject overflow cleanly. |
| `Shulni` fails `G2` at `M4` | High | Medium | `M4` runner (`sn.rs`, `m4-track-b.yml`) | Archive `Shulni` publicly (`OQ-E1` governs `Prangri`). |
| `ADD-CATALOG` license / CVE churn | High | High | SPDX allowlist + `>= 2` FTEs (`H2`) | Data-only packs in `H1`; `<= 15` permissive weekly in `H2`; no 3P IP indemnity. |
| `SRX-TEAM` margin / cannibalization | High | Medium | `>0.5 hrs/mo/org` or `>5%/mo` churn | Gate to `H2`; `$499/mo` (`$399/mo` annual) floor + `20`-principal CI soft-warn. |

### Scalability Limits

* **Control-plane tenant cells (`DEP-CLOUD`):** Initial target `50` single-tenant cells per Switchboard region with automated ringed upgrades (`>= 12–15` dedicated SREs only once `>= 15–20` cells or shared pool fund them).
* **Fleet push fan-out (`srx-control serve`):** PostgreSQL HA backing store (RPO `<= 1 min`, RTO `<= 15 min`), regional pub/sub relay fan-out, and jittered exponential reconnect backoff for `1,200–100,000+` concurrent mTLS streams.
* **Oracle concurrency (`srx-oracle-pool`):** Bounded by customer `/dev/kvm` node quota (`K8sJobTarget`), per-job wall-clock timeouts, and per-PR holdout retry caps.
* **Signature and receipt bounds:** `compute_receipts.ext_jcs` caps at `64 KiB` (`audit_db.rs:28`); `TUF` offline root rotates annually or on key compromise.

---

## Alternatives Considered

These alternatives failed technical, custody, or unit-economics constraints for the staged enterprise plan.

### Alternative A: Ship a 20-Product Enterprise Suite at `v0.0.1`
* **Pros:** Broad sales catalog upfront. **Cons:** Rebuilds `7` commodity categories (`APM`, `GRC`, `BI`, `WORM`, `OCI`, `IAM`, OS `OTA`).
* **Reason for Rejection:** Violates YAGNI and pre-`v0.1.0` solo-maintainer capacity.

### Alternative B: Weight Act-2 `Shulni` and `Prangri` at `$40M–$50M` ARR
* **Pros:** Balances revenue across three repos. **Cons:** Exceeds realistic standalone compiler/royalty-free toolkit benchmarks, splits GTM across three personas, and ties `20%–25%` of revenue to `G2` risk.
* **Reason for Rejection:** Re-weighted to `$10M–$15M` (`<= 8%` target revenue mix) post-`M4`/`G14`.

### Alternative C: Vendor-Hosted Dedicated Cloud and Sandbox Pools in `H1–H3`
* **Pros:** Lower buyer setup effort. **Cons:** Breaks zero-custody moat, adds `$3k–$8k/mo` tenant COGS estimate, triggers `DPA`/`BAA`/`FedRAMP`, and adds microVM escape liability.
* **Reason for Rejection:** Replaced by `DEP-VPC` through `H3` and metadata-only `DEP-CLOUD` at `H4`.

### Alternative D: Standalone Observability, FinOps `BI`, and `WORM` Backends
* **Pros:** Captures telemetry ingest revenue. **Cons:** Competes with Datadog, Grafana, Splunk, Vanta, and S3 Object-Lock.
* **Reason for Rejection:** Export `OTLP`/`OCSF`/`FOCUS`/`OSCAL`/`DSSE` to customer tools; monetize spend leases and manifest-indexed forensics.

### Alternative E: In-House `FDSE` Consulting and Pre-`$30M` `24x7` P1 SLA
* **Pros:** Immediate `24x7` sales badge. **Cons:** `20%–45%` services GM estimate, `$1.8M–$3.0M/yr` `24x7` FTE floor estimate, and unfulfillable `1`-hour air-gap resolution SLAs.
* **Reason for Rejection:** Automated `CMD_DIAG_BUNDLE` triage, gated `+20%` `24x7` uplift, and Certified SIs.

### Alternative F: Permanently Cap Enterprise at `Phase 1` (`$15M–$30M` Estimate)
* **Pros:** Minimal ops overhead (`1–18` staff). **Cons:** Misses `<5s` revocation, `2-of-3` quorum, spend leases, and blind-holdout pools needed by `1,000+`-seat buyers.
* **Reason for Rejection:** `Regime 1` preserves leanness to `$20M`; `Regime 2` unlocks `H3–H5` behind explicit gates.

### Alternative G: Usage-Metered Cloud Marketplace Billing (`MeterUsage`/`RegisterUsage`)
* **Pros:** Automated consumption billing. **Cons:** Breaks `AirgapLocal` and fails `check_zero_entitlement_boundary`.
* **Reason for Rejection:** Use contract-only AWS/Azure/GCP Private Offers.

### Alternative H: Stateless GitOps Operator vs. PostgreSQL HA `srx-control serve`
* **Pros:** Zero database ops (`H1`). **Cons:** Cannot deliver `<5s` push revocation, `OIDC`/`SCIM` sync, or spend leases at `H2+`.
* **Reason for Rejection:** Keep stateless GitOps/CI in `H1`; adopt HA `srx-control serve` at `H2`.

### Alternative I: Per-Minute Oracle Metering vs. Concurrent Lanes / `ADD-ORACLE`
* **Pros:** Tracks raw compute seconds. **Cons:** Adds unpredictable FinOps bills and conflicts with simple order forms.
* **Reason for Rejection:** Price `ADD-ORACLE` by concurrent runner-lane bands.

### Alternative J: Static mTLS vs. `SPIFFE`/`SVID` Workload Identity
* **Pros:** Simpler setup for small fleets. **Cons:** Manual rotation breaks at `10,000+` endpoints; `srx-cluster` already carries `SpiffePinRegistry`.
* **Reason for Rejection:** Reuse `SPIFFE`/`SVID` where available; keep short-lived mTLS certs with automated rotation as fallback.

### Alternative K: `aws-lc-rs/fips` vs. OS-Native FIPS Providers (`OQ-B2`)
* **Pros:** Single cross-OS crate vs. platform-native CMVP modules. **Cons:** Deferred until funded anchor PO specifies target OS certification.
* **Reason for Rejection:** Open under `OQ-B2`.

---

## Non-Functional Requirements

* **Zero Entitlement Code:** All `44` workspace crates, `16` excluded standalone crates (including `srx-xtask`), and checked-out submodules (`shulni`, `prangri`, `gateway`, `hub`, `catalog`) pass `check_zero_entitlement_boundary` (`crates/srx-xtask/src/validate.rs`).
* **Zero Custody and Key Isolation:** `DEP-VPC` and `DEP-AIRGAP` transmit zero source, keys, prompts, or telemetry. `DEP-CLOUD` stores sanitized metadata only on a disjoint registrable domain with `CMK`/`EKM` (`<= 60s` TTL) and a decoupled TLS freeze relay.
* **Resource Bounds:** `srxd` stays under `50 MB` idle RSS via streaming `SHA-256` (`SEAM-01`). Connected transport services deliver `1-of-3` freezes in `<5s`. `srx-llm` enforces spend leases before dispatch.
* **Cryptographic Agility:** `ADD-FIPS` targets [ADR-0010](../adr/0010-pqc.md) FIPS 180-4/202 digests (`OQ-B2`); `BLAKE3` stays cryptographic non-FIPS. Separately attested `ADD-FIPS` binaries are exempt from default-tag byte diff.
* **Diagnostic Safety and Privacy:** Manual opt-in `CMD_DIAG_BUNDLE` (`0x0077`) emits allowlisted counters, enum codes, version flags, and digests only. Analytics default to team/repo/model aggregates; RBAC guards `Principal` forensics.
* **No Lockouts and Exit Path:** Expired POs never halt `srxd` or audit writes. `DEP-CLOUD` tests `Export-to-Self-Hosted` cutover with epoch and mTLS CA migration.
* **SLA Bounds:** `H1–H2`: `8x5`/`12x5` response-only. `H3`: `24x7` P1 (`>= $30M` ARR or `>= $2M` uplift). `H4` `DEP-CLOUD`: `99.95%` availability. Air-gap SLA clocks start on valid `CMD_DIAG_BUNDLE` receipt and cover response plus patch cadence, never resolution time.

---

## Open Questions

* **`OQ-E1` (`Prangri` fallback if `Shulni` fails `G2`):** Decide whether `Prangri` archives alongside `Shulni` ([Prangri ADR-0003](https://github.com/SharbhDev/prangri/blob/main/adr/0003-shulni-exclusive.md)) or amends that ADR for a pure-Rust SBC fallback (checking `P-11`/`K-INV-15`).
* **`OQ-E2` (Primary `H5` safety standard and embedded `LTS`):** Select `ISO 26262 ASIL-D` or `IEC 61508 SIL-4` (target co-funded anchor) and confirm `3–5+` year `LTS` plus optional extended-support/escrow terms for `5–15` year hardware.
* **`OQ-E3` (Pre-`H1` legal blockers):** Track Juniper `srx` Class 9/42 trademark clearance (`OQ-S3` in [ADR-0019](../adr/0019-licensing.md)) and offline `sarvex@ethara.ai` IP waiver (`OQ-S3(b)` in `SECURITY.md` / [venture.md](./venture.md)) before Pilot `#1` indemnity.
* **`OQ-E4` (List-price calibration):** Calibrate `SRX-ENT` seats, Enclaves, and `ADD-ORACLE` lane bands across Design Partners `#1–#10`.
* **`OQ-B2` (FIPS 140-3 provider):** Compare `aws-lc-rs/fips` against OS-native FIPS providers once an anchor PO funds `ADD-FIPS`.

---

## Detailed Implementation Plan

Base directory for relative paths below: `design/` (run all edits in dedicated Git worktrees under `~/Knowledge/worktrees/sharbh-<slug>`). This plan excludes implementation code.

### 1. Documentation and ADR Alignment (Phase A)

1. **`./enterprise.md` (Modify — verify landed copy)**
   * **Scope:** Canonical `H1–H5` enterprise specification (`Regime 2` economics).
   * **Action:** Confirm this remediated draft passes `docs check`, `research check`, and `validate`.
2. **`./README.md` (Verify Only — already landed at line `18`)**
   * **Scope:** Technical design index.
   * **Action:** Keep existing `[enterprise.md](./enterprise.md)` table entry synchronized.
3. **`./business.md` (Modify — Regime 1 alignment)**
   * **Scope:** `Overview` (`line 30`), `Goals`, `Alternative C` (`line 415`), `line 464`, and `line 294`.
   * **Action:** Keep `business.md` scoped to `Regime 1` (`$0–$20M` bootstrapped) and link `Regime 2` to `./enterprise.md`. Update `11` excluded first-party crates at `line 464` to `12` (`Cargo.toml:48-68`). Keep `Prangri` `srx-sbc` LTS at `G14` (`line 294`) and Regulated HMI at `G14 + M4` (`line 295`).
4. **`../adr/0020-commercial.md` (Modify)**
   * **Scope:** Accepted commercial boundary ADR (`line 17` and `Decision #1`).
   * **Action:** Link `design/enterprise.md` for `Regime 2` future scope. Keep `check_zero_entitlement_boundary` unchanged. Update `11` excluded crates to `12`.
5. **`../adr/0023-enterprise.md` (Deferred — do not create in Phase A)**
   * **Scope:** Future ADR (skips existing [ADR-0021](../adr/0021-morph.md) and [ADR-0022](../adr/0022-mesh.md)).
   * **Action:** Create only when `H4` `DEP-CLOUD` or `#26+` offline attestation reaches its gate.
6. **`./platforms.md` (Modify)**
   * **Scope:** §2 Six-Origin matrix and misrouted Gateway pricing link (`platforms.md:197` to `gtm.md:86` to `business.md:34`).
   * **Action:** Note that `H4` `DEP-CLOUD` sits on a disjoint registrable domain outside `sharbh.dev`. Point `platforms.md:197` straight to `business.md` for Gateway pricing.
7. **`./gtm.md` and `./roadmap.md` (Modify — separate housekeeping PR)**
   * **Scope:** `gtm.md:113-121` and `roadmap.md:18, 139`.
   * **Action:** Align `gtm.md` crate release tags (`srx-collab` `0H`; `srx-web`/`srx-voice` `0I`; `srx-design`/`srx-bots`/`srx-dream` `v0.2.0`; `srx-computer`/`srx-cluster`/`srx-telemetry` `v0.4.0`). Update `roadmap.md:139` from `8` to `9` CLI binaries (`package/mod.rs:42-52`). Add `srx-font` and `srx-pitch` to `roadmap.md:18` (matching `TOOL_CRATES` in `dispatch.rs:7-17`) plus the `3` non-tool crates (`12` total).
8. **`../adr/0019-licensing.md`, `../adr/README.md`, and `../principles/language.md` (Modify — separate housekeeping PR)**
   * **Scope:** `adr/0019-licensing.md:9,13,25,30,36,39`, `adr/README.md:33`, `principles/language.md:47,53`.
   * **Action:** Update `ADR-0019` to `5` submodules (`.gitmodules`, `validate.rs:672-678`) and `12` excluded crates (adding `srx-pitch`). Run `cargo xtask docs sync` for `adr/README.md:33`. Replace stale `MIT` text in `principles/language.md:47,53` with `Apache-2.0` (`sn-base`: `WITH LLVM-exception`).
9. **`shulni/design/business.md` (Modify — sibling repo)**
   * **Scope:** Cross-link to `https://github.com/SharbhDev/sharbh/blob/main/design/enterprise.md`.
   * **Action:** Trim duplicated global SKU rows. Note `90/10` R&D budget versus `<= 8%` target `$200M` revenue mix. Record `3–5+` year `LTS` and link `OQ-E2`.
10. **`prangri/design/business.md` (Modify — sibling repo)**
    * **Scope:** Cross-link to `https://github.com/SharbhDev/sharbh/blob/main/design/enterprise.md`.
    * **Action:** Trim duplicated global SKU rows. Note `H4` Layer-1 `A/B` UI slot swap (`RAUC`/`Mender` `Interop`), `3–5+` year `LTS`, and link `OQ-E1`.

### 2. Minimal Pre-`v1.0.0` Seam & Gate Work (Phase B)

11. **`../crates/srxd/src/lib.rs`, `../crates/srx-policy/src/`, and `../crates/srx/src/audit.rs` (Done — `SEAM-01`)**
    * **Scope:** `MAX_ADVISORY_DB_BYTES` (`512 MiB`), `probe_advisory_db_sha256`, and `import_advisory_db_atomic`.
    * **Action:** Landed streaming `SHA-256` (`sha256_hex_lower_reader`) with `O_NOFOLLOW` regular-file checks and atomic read-only CAS import (`advisory-cas/<sha256>.db`).
12. **`../crates/srxd/tests/enterprise_e2e.rs` and `../crates/srx/tests/enterprise_cli.rs` (Done — `SEAM-01` E2E)**
    * **Scope:** Unix UDS E2E tests, CLI parity test, and cross-platform RPC dispatch test.
    * **Action:** Landed `>32 MiB` synthetic `srx-advisory.db` streaming test, symlink/FIFO rejection, live digest-swap test, and cross-platform `DaemonRuntime::handle_rpc` test (Linux, macOS, Windows).
13. **`../deny.toml` and `../crates/srx-verify/src/sbom.rs` (Verify Only — `SEAM-02` deferred to `OQ-B2`)**
    * **Scope:** `deny.toml:78-81` (`openssl-sys`, `native-tls`, `aws-lc-rs`, `aws-lc-sys`), `deny.toml:106-110` (`[sources]`, `allow-git = []`), `sbom.rs:29-32,73-78`.
    * **Action:** Keep existing bans in place. Note `sbom.rs` checks SPDX, components, and symbols (not hash algorithms). Create `deny-fips.toml` inside `SharbhDev/sharbh-enterprise` only after `OQ-B2` closes.
14. **`../crates/srx-xtask/src/validate.rs` and `../crates/srx-xtask/src/repro.rs` (Done — Gate 4 Diff Tool)**
    * **Scope:** `check_zero_entitlement_boundary` (`validate.rs:793-821`) and `cargo xtask release verify-repro` (`repro.rs`).
    * **Action:** Keep `deny.toml:106-110` for source allowlists. Implemented pure-Rust cross-OS signature-strip diffing (`ELF`, `Mach-O` 64-bit LE, `PE32+`) matching [verify.md](../specs/verify.md) §3.4 Gate 4 with unit tests and symlink/trailing-byte rejection.
15. **`../crates/srx-xtask/src/sn.rs`, `../crates/srx-xtask/src/enterprise.rs`, and `../prangri/.srx/gates.yaml` (Tooling Landed — External Gates Pending)**
    * **Scope:** `check_bench_model_prereq` (`sn.rs`), `cargo xtask enterprise <pilot|gates|fips-audit|readiness>` (`enterprise.rs`), and `G14-HW-PI-ZERO` (`harness_ready`).
    * **Action:** `sn probe` dispatches `bench sram` and `bench g0` when hardware tools exist. `sn bench` invokes `sn-xtask g2` with a `7,200 s` default timeout and JSON export. `.github/workflows/m4-track-b.yml` captures `m4-*.json` receipts alongside `enterprise gates --json`. `enterprise.rs` audits Pilot `#1` kit/seams, `M4`/`G14` gate ledgers (`--strict`), and `OQ-B2` `BLAKE3`/FIPS surfaces plus `deny.toml` bans. Keep external gates honest until Pilot `#1` LOI, `M4`/`G14` physical runs, and the `OQ-B2` anchor PO close.

*(Note: All `9/9` public `Apache-2.0` enterprise seams — `SEAM-01`, `SEAM-03`, `SEAM-04`, `SpendLeaseV1`, `PricingRateCardV1`, `PolicyImport`, `ServeFinOps`, `Gate4-Repro`, and `H1-Overlay-SMT` — are implemented in code and specs in [proto.md](../specs/proto.md) §3.3.2, [kernel.md](../specs/kernel.md) §3.2.5, [sandbox.md](../specs/sandbox.md) §3.3.1, and [verify.md](../specs/verify.md) §3.4 Gate 4.)*

### 3. Planned Private Repository (`SharbhDev/sharbh-enterprise`, Created After Pilot `#1` LOI)

List planned modules (one-way import from public `Apache-2.0` crates only):

* **`H1`:** `srx-control` (stateless CI validator), `srx-mirror` (HSM `.tar.zst`, weekly `srx-advisory.db`, `SOC 2` CLI), automated `CMD_DIAG_BUNDLE` triage.
* **`H2`:** `srx-control serve` (Customer-VPC Postgres HA, `OIDC`/`SCIM` to `Cedar`, soft-cap true-up), transport adapter (`srx-relay bridge` or `srx-fleet-agent`), spend-lease controller + `srx-pricing.yaml`, daily `ADD-SEC`.
* **`H3`:** `srx-oracle-pool` (`srx-cluster` + `/dev/kvm`), stateless Auditor Portal (`DuckDB` + WORM shards), `ADD-FIPS` (`OQ-B2`), non-certified Act-2 packagers.
* **`H4`:** Switchboard IaC (disjoint-domain `DEP-CLOUD`, `CMK`/`EKM`, decoupled TLS freeze relay, `Export-to-Self-Hosted`), multi-enclave forensics, `Prangri` Layer-1 `A/B` UI OTA.
* **`H5`:** Accredited `SN-QUAL` kit (target `10k+` RTM tests, `5`-year errata + escrow option, co-funded anchor).

### Verification Plan

* **Phase A (Immediate):**
  * Run `cargo xtask docs check`, `cargo xtask research check`, and `cargo xtask validate`.
  * Inside `shulni` and `prangri`, run `cargo xtask docs check` and `cargo xtask gates check`.
* **Phase B (All `9/9` Public Seams):**
  * Run `cargo xtask enterprise readiness --skip-drill --json` (checks `9/9` seams, zero-entitlement boundaries, Act-2 ledgers, and `OQ-B2` `deny.toml` bans; CI runs this gate on `ubuntu-latest`).
  * Run `cargo test -p srx --test enterprise_cli && cargo test -p srxd --test enterprise_e2e && cargo test -p srx-llm --test pricing_cli` (verifies `21/21`, `15/15`, and `2/2` tests, `>32 MiB` streaming `SHA-256`, `<50 MB` idle RSS, symlink/FIFO rejection, and atomic digest swap).
  * Run `cargo deny check` on the public workspace.
* **Gated Horizon Drills:**
  * `H4`: Automated `EKM` outage (`t > 60s` decoupled freeze relay stays active) and `Export-to-Self-Hosted` cutover drill.
  * `H4` (`Prangri`): Physical power-cut rollback test across `>= 3` SBC boards after OS-UI ABI check and post-boot health-ACK.
  * `H5` (`Shulni`): External assessor audit of the `sn-qual-suite` RTM package.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Architecture |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar authorization underpins `2-of-3` quorum `OrgMdm` policy bundles and `cvc5` checks. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation anchors the Sharbh zero-custody containment model. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds `V-INV-21` `DSSE` proof bundles and reproducible release provenance. |
| [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `adopt` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults ground tighten-only `OrgMdm` precedence and zero-lockout safety. |
| [`2606.04990v6`](https://arxiv.org/abs/2606.04990v6) | `validate` | [security](../research/security.md) | Agent trace provenance surveys validate causal lineage graphs in the Auditor Portal. |
| [`2603.02277v3`](https://arxiv.org/abs/2603.02277v3) | `threat` | [security](../research/security.md) | Container sandbox escape risks motivate Linux `/dev/kvm` Firecracker isolation in `srx-oracle-pool`. |
| [`2612.24445v2`](https://arxiv.org/abs/2612.24445v2) | `threat` | [security](../research/security.md) | Worm propagation without an off switch motivates `<5s` `1-of-3` `EmergencyFreeze` delivery. |

<!-- Provenance: Remediated after 5-stage EGM review (Stages 5-9) with all 6 author escalations resolved plus 3-way adversarial commercial upgrade audit (2026-12-24) -->
