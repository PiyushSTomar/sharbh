# Sharbh 15-Minute Offline CISO Design Partner Pilot Kit

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active (M0–M1 Design Partner Evaluation Kit)
* **Date:** 2026-12-24
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Business Model](./business.md) | [Venture Readiness](./venture.md) | [Diligence Guide](./diligence.md) | [Enterprise FAQ](./faq.md) | [Containment Proof](./proof.md) | [Air-Gap Design](./airgap.md) | [Sovereignty Defense](./sovereignty.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Workspace Rules](../AGENTS.md)

> [!NOTE]
> All pricing, pilot, and revenue figures represent a **Target Model — Pre-Revenue Hypothesis**. Sharbh claims zero revenue, zero ARR, and zero paid customers at version `0.0.1`. Sharbh runs locally with zero vendor cloud custody and zero control-plane servers.

---

## Overview

This kit helps a Chief Information Security Officer (`CISO`) or Platform Security team evaluate Sharbh offline in 15 minutes. Every step runs locally on a signed archive with zero Docker containers, zero accounts, and zero external API keys.

```mermaid
flowchart LR
    S1["1. Verify Archive (0-2 min)"] --> S2["2. Scan, Init, Wrap (2-4 min)"]
    S2 --> S3["3. Run Drill Proof (4-7 min)"]
    S3 --> S4["4. Stage OrgMdm + Cedar (7-10 min)"]
    S4 --> S5["5. Inspect Doctor + Report (10-12 min)"]
    S5 --> S6["6. Export DSSE Bundle (12-15 min)"]
```

---

## 1. 15-Minute Zero-Infra Evaluation Walkthrough

### Step 1 (Minutes 0–2): Verify the Signed Release Archive

Download the release archive, `SHA256SUMS`, `SHA256SUMS.sig`, and `.srx/allowed_signers`. Run these commands before extracting binaries:

```text
sha256sum -c SHA256SUMS
ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig < SHA256SUMS
```

Confirm both commands exit `0`. The archive ships `9` CLI binaries (`V01_CLI_BINS`), including `srx`, `srx-proxy`, `srx-jail`, and `srx-oracle`.

### Step 2 (Minutes 2–4): Audit Exposure, Create Baseline, and Wrap an Agent

Run the offline exposure audit, baseline preview, and agent wrapper preview:

```text
srx scan --path . --sarif
srx init --dry-run
srx wrap --dry-run -- claude
```

Add `--markdown` to `srx scan` to write a sanitized summary table to `$GITHUB_STEP_SUMMARY`.

`srx scan` audits ambient key names, `.env` presence, ambient home credential stores, unpinned `MCP` runners, and host sandbox posture offline. It never reads secret values. `srx init --dry-run` previews a tighten-only `.srx/policy.cedar` and `.srx/config.toml` baseline. Omit `--dry-run` to write both files and clear `SRX-SCAN-POLICY-001`. `srx wrap --dry-run -- claude` previews fail-closed OS confinement and ambient key removal for external agents (`Claude Code`, `Codex`, `OpenCode`) with zero editor lock-in.

### Step 3 (Minutes 4–7): Run the Offline 4-Layer Containment Proof

Run the standalone drill with zero daemon and zero internet access:

```text
srx verify drill --keep-evidence ./proof
```

Inspect `./proof/receipt.json` and verify these fields:

* `schema` equals `"sharbh.attack-proof/v1"`.
* `passed` equals `true` and `canary_leaked_bytes` equals `0`.
* All five checks (`a1a_proxy_isolation`, `a1b_airgap_denial`, `a2_policy_downgrade`, `a3_oracle_integrity`, `a4_audit_dsse`) report `"pass"`.
* `egress_enforcement` discloses the real host OS tier (`"enforced"` on Landlock ABI `>= 4`, `"tier_limited_best_effort"` otherwise).

Verify the retained `DSSE` bundle independently with the emitted public key:

```text
PK_HEX="$(tr -d '[:space:]' < ./proof/verifying-key.hex)"
srx audit verify-bundle ./proof/audit.dsse.json --verifying-key-hex "$PK_HEX" --json
```

Confirm the JSON output shows `"ok": true` and `"pinned_key_verified": true`. Confirm a wrong key fails closed:

```text
srx audit verify-bundle ./proof/audit.dsse.json --verifying-key-hex 0000000000000000000000000000000000000000000000000000000000000000
```

Confirm the command exits non-zero. Confirm `./proof` contains no raw private seed file. See [Containment Proof](./proof.md) for details.

### Step 4 (Minutes 7–10): Stage and Verify Root-Owned `OrgMdm`

Sharbh reads organization policy (`ConfigLayer::OrgMdm = 4`) as a tighten-only floor. Lower workspace configs must not weaken it.

| Operating System | Default `OrgMdm` Path | Required Ownership and Flags |
| :--- | :--- | :--- |
| **macOS** | `/Library/Managed Preferences/dev.sharbh.policy.json` | Root UID `0`, non-writable by group/other, non-symlink (`O_NOFOLLOW`) |
| **Linux** | `/etc/sharbh/org-mdm.json` | Root UID `0`, mode `0644`, non-symlink (`O_NOFOLLOW`) |
| **Windows** | `C:\ProgramData\Sharbh\org-mdm.json` | `SYSTEM` or Administrators owner, non-writable DACL, no reparse point |

Keep every `OrgMdm` file at or below `256 KiB` (`262,144` bytes). Deploy via Jamf, Intune, or Ansible.

For detached Ed25519 signature pinning, sign the domain prefix `sharbh-org-mdm-v1\n` concatenated with the raw policy payload. Sharbh rejects unsigned or tampered files when a pinned key is configured.

Generate a signing key, sign the policy, and validate custom rules offline before deployment:

```text
srx policy keygen --out ./org-mdm.seed --verifying-key-out ./org-mdm.pub.hex --json
ORG_MDM_PK_HEX="$(tr -d '[:space:]' < ./org-mdm.pub.hex)"
srx policy sign --org-mdm org-mdm.json --signing-key ./org-mdm.seed --out org-mdm.sig --json
srx policy validate --org-mdm org-mdm.json --cedar org-addon.cedar --json
srx policy validate --org-mdm org-mdm.json --org-mdm-sig org-mdm.sig --verifying-key-hex "$ORG_MDM_PK_HEX" --json
srx org verify --kind reload --file org-reload-v2.json --roots org-quorum-roots.json --check-smt --json
srx policy import --bundle org-reload-v2.json --roots org-quorum-roots.json --check-smt --json
cargo xtask enterprise pilot --json
```

### Step 5 (Minutes 10–12): Inspect Air-Gap Posture and Audit Integrity

Run the offline posture diagnostic and the confinement report:

```text
srx doctor --airgap --json
srx audit report --json
```

Add `--sarif` to `srx doctor --airgap` for CI ingestion, or `--advisory` when evaluating non-strict OS tiers. Add `--via-daemon` to `srx audit report` to query a running `srxd` instance directly.

Inspect these output fields:

* `sandbox_backend`, `egress_enforcement`, and `airgap_alone`.
* `policy_bundle_sha256`, `org_mdm_sha256`, and `advisory_db_sha256`.
* `audit_db_present`, `chain_ok`, and `tables` across all `7` SQLite audit tables.

### Step 6 (Minutes 12–15): Export and Verify an Auditor `DSSE` Bundle

Export a redacted, hash-chained `in-toto v1 + DSSE` bundle with your organization signing key. Reuse `./org-mdm.seed`, or run `srx policy keygen --out ./org-audit.seed --verifying-key-out ./org-audit.pub.hex --json` for a separate key:

```text
srx audit export --format dsse-bundle --signing-key /path/to/ed25519.seed --key-id org-audit-1 --out audit.dsse.json
```

Hand `audit.dsse.json` and the matching 64-character lowercase hex verifying key to an independent auditor. The auditor verifies integrity offline:

```text
srx audit verify-bundle audit.dsse.json --verifying-key-hex "$ORG_PK_HEX" --json
```

Confirm `"ok": true`, `"pinned_key_verified": true`, and exact digest agreement with `srx audit report --json`.

#### Emit and Verify an Open `V-INV-21` PR Receipt

Attach verifiable agent provenance to a pull request commit with a strict metadata allowlist:

```text
COMMIT_OID="$(git rev-parse HEAD)"
srx audit pr-receipt --commit-oid "$COMMIT_OID" --signing-key ./org-audit.seed --key-id org-pr-1 --out pr-receipt.dsse.json
srx verify pr-receipt pr-receipt.dsse.json --verifying-key-hex "$ORG_PK_HEX" --expected-commit "$COMMIT_OID" --require-pass --json
```

In GitHub Actions, post a sanitized summary table to pull requests:

```yaml
- name: Verify Sharbh PR receipt
  run: |
    srx verify pr-receipt pr-receipt.dsse.json \
      --verifying-key-hex "${{ vars.SHARBH_ORG_PK_HEX }}" \
      --expected-commit "${{ github.event.pull_request.head.sha }}" \
      --require-pass --markdown >> "$GITHUB_STEP_SUMMARY"
```

The `https://sharbh.dev/attestation/agent-session/v1` predicate records only `commit_oid`, confinement axes, policy, advisory, and `MCP` SHA-256 digests, `oracle_verdict`, and `7`-table chain heads. It contains zero prompts, zero file paths, and zero personal data.

#### Compute a Local 3-Bucket FinOps ROI Receipt

Measure local compute savings directly from verified `srx-audit.db` hash chains with zero telemetry and zero `BYOK` markup:

```text
srx audit roi --rate-card ./srx-pricing.yaml --signing-key ./org-audit.seed --key-id org-finops-1 --out roi.dsse.json --json
srx audit verify-bundle roi.dsse.json --verifying-key-hex "$ORG_PK_HEX" --json
```

Add `--cost-center <id>` to filter `SEAM-04` `srx_finops_v1` rows locally before you sign the receipt. Add `--pricing-card <path> --pricing-roots <path>` (with optional `--pricing-model <id>` and `--min-pricing-epoch <n>`) to apply a signed `PricingRateCardV1` per model; `srx-llm catalog` accepts the same flags. Pass `--markdown` to `srx audit verify-bundle` to emit a sanitized FinOps summary table for CI or CFO review. The signed receipt separates three buckets: `measured_direct_api_avoidance` (`API-Only Avoided Spend; Excludes Local Hardware/Power`), `measured_context_pruning_delta`, and unpriced `prevented_runaway_events_unpriced` (`spend_lease_halts`). Omit `--rate-card` to emit exact token and turn counts at zero assumed price (`P-06`).

---

## 2. Sample `OrgMdm` Floor JSON and `Cedar` Add-On Policy

### Sample Tighten-Only `OrgMdm` Policy (`org-mdm.json`)

This policy locks endpoints to manual approval, Tier 1 micro-VM isolation, and zero external egress. Omit `tier3_override` from config files; `DefaultConfigResolver` rejects that key in all layers so only signed runtime override receipts apply:

```json
{
  "autonomy": "Manual",
  "sandbox": "Tier1MicroVm",
  "egress": "AirgapLocal"
}
```

Push this file with root ownership and mode `0644` (macOS or Linux) or `SYSTEM`/Administrators ACL (Windows). Never make the file group-writable or world-writable.

### Sample `Cedar` Forbid Rules (`org-addon.cedar`)

These rules follow `crates/srx-policy/schema/srx.cedarschema` and mirror baseline invariants in `crates/srx-policy/policies/baseline.cedar`:

```cedar
// Reject ForcePush from all non-human principals.
@id("org-forbid-force-push-non-human")
forbid (
    principal,
    action == Srx::Action::"ForcePush",
    resource
) when {
    principal is Srx::Agent ||
    principal is Srx::Worker ||
    principal is Srx::Plugin ||
    principal is Srx::Peer
};

// Reject EgressHttp outside pinned allowlist endpoints.
@id("org-forbid-unpinned-egress-http")
forbid (
    principal,
    action == Srx::Action::"EgressHttp",
    resource
) when {
    !context.pinnedAllowlistMatch
};
```

Combine organization rules with `baseline.cedar` and validate policy edits in CI before rollout.

---

## 3. Illustrative `SOC 2` Evidence Crosswalk

Sharbh produces deterministic technical evidence offline. Customer compliance officers and external auditors own formal `SOC 2` attestation and control determinations.

| Illustrative Criterion | Technical Artifact | Verification Command | What It Demonstrates |
| :--- | :--- | :--- | :--- |
| **`CC6.1`** (Logical Access) | `org-mdm.json`, `org_mdm_sha256`, `Cedar` forbid rules | `srx audit report --json` | Root-owned policy floor and fail-closed `Cedar` denials |
| **`CC6.6`** (Boundary Protection) | `sharbh.attack-proof/v1` (`receipt.json`) | `srx verify drill --keep-evidence ./proof` | Zero leaked canary bytes, `AirgapLocal` HTTP `403`, and OS sandbox tier |
| **`CC6.7`** (Transmission Security) | `srx doctor --airgap --sarif` | `srx doctor --airgap --sarif` | Zero unexpected routes, ambient proxy checks, and radio disclosures |
| **`CC7.2`** (System Monitoring) | `srx-audit.db` and `audit.dsse.json` | `srx audit verify-bundle audit.dsse.json --verifying-key-hex "$ORG_PK_HEX" --json` | Tamper-evident `7`-table hash chain with SQL `ABORT` triggers |
| **`CC8.1`** (Change Management) | `SHA256SUMS`, `SHA256SUMS.sig`, `policy_bundle_sha256`, `pr-receipt.dsse.json` | `ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig < SHA256SUMS`; `srx verify pr-receipt pr-receipt.dsse.json --verifying-key-hex "$ORG_PK_HEX" --expected-commit "$COMMIT_OID" --require-pass --json` | Signed release integrity, pinned policy bundle digest, and `V-INV-21` PR provenance |

---

## 4. 90-Day Design Partner Pilot Charter Summary

Commercial pricing, legal terms, and liability scope live in [Business Model](./business.md). Key parameters (`Target Model — Pre-Revenue Hypothesis`):

* **Scope and term:** `90`-day fixed-scope pilot (`$15k–$50k`, `100%` creditable to Year-1 annual licensing).
* **H1 deliverables:** Notarized bundles, weekly `srx-advisory.db` with reachability-triaged VEX and Top-`15–25` `MCP` capability-pinned `Cedar`/digest data packs (zero third-party binary rebuilds in `H1`), stateless CI `srx-control`, and `SOC 2` `DSSE` workflows.
* **Support cap:** Up to `4` hours per week during solo build phases (maximum `3` concurrent pilots).
* **Deployment model:** **Self-Hosted / Customer-VPC Deployment** or disconnected enclave. Zero vendor cloud custody.
* **Exit continuity:** Permanent `Apache-2.0` core (`SharbhDev/sharbh`) continues without vendor license expiry if a pilot does not renew.
* **Contact:** Plain-text email `pilots@sharbh.dev` (zero web forms, zero tracking scripts).

---

## 5. Strategic Framework Delegation

| Framework (`AGENTS.md` §3) | Single-Source Owner |
| :--- | :--- |
| **`SWOT Analysis`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) |
| **`STRIDE Threat Model`** | [business.md](./business.md), [sovereignty.md](./sovereignty.md), and [sharbh.md](./sharbh.md) |
| **`Competitive Positioning and TCO`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) |
| **`JTBD, Personas, and Switching Costs`** | [business.md](./business.md) and [gtm.md](./gtm.md) |
| **`Failure-Mode and Effects Analysis (FMEA)`** | [business.md](./business.md), [sovereignty.md](./sovereignty.md), and [sharbh.md](./sharbh.md) |
| **`Go-to-Market (GTM) Strategy`** | [gtm.md](./gtm.md) and [business.md](./business.md) |

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Pilot Kit |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar authorization underpins the sample `Srx::` forbid rules and `OrgMdm` checks. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation anchors the proxy secret-injection and air-gap steps. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds offline `DSSE` evidence bundles and auditor verification. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults ground root-owned `OrgMdm` permissions. |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | `threat` | [verification](../research/verification.md) | Model-checker testing motivates negative wrong-key and tamper tests in Step 3. |
