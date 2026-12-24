# Sharbh 4-Layer Offline Security Containment Proof (`sharbh.attack-proof/v1`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted (Implemented — Waves 1–5)
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Showcase Design](./showcase.md) | [Venture Readiness](./venture.md) | [Diligence Guide](./diligence.md) | [Business Model](./business.md) | [Web Platform](./portal.md) | [Release Roadmap](./roadmap.md) | [Specs Index](../specs/README.md) | [Verify Spec](../specs/verify.md) | [Surfaces Spec](../specs/surfaces.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines `srx verify drill`, an offline cross-platform containment drill, and its repository wrapper `cargo xtask bench proof`. `srx verify drill` runs compiled Sharbh binaries against synthetic local fixtures and emits a `sharbh.attack-proof/v1` JSON receipt.

> [!NOTE]
> **Safety Contract:** The drill uses one `32`-byte synthetic canary, a disposable private temporary directory, and loopback sockets (`127.0.0.1` or `[::1]`) only. It accesses zero host secrets, zero credentials, and zero internet hosts. It contains zero third-party CVE payloads.

All five implementation waves shipped on `main`. The drill verifies four defense layers:

| Wave | Landed Scope | Key Paths |
| :--- | :--- | :--- |
| **Wave 1** | Runtime seams (`--broker-stdin-json`, response scrubbing, `repo_config_toml_to_jcs`, `OrgMdm` floor precedence, and internal `pub(crate) export_dsse_bundle_with_mdm_override` with zero public `--no-host-mdm` flag) | `crates/srx-sandbox/src/bin/srx_proxy.rs`, `crates/srx-sandbox/src/proxy_server.rs`, `crates/srx-kernel/src/config.rs`, `crates/srx/src/audit.rs` |
| **Wave 2** | Standalone drill engine (`srx verify drill`) and hidden probe (`srx __drill-probe`); `--keep-evidence <dir>` emits `receipt.json`, `audit.dsse.json`, `verifying-key.hex`, and `verifying-key.pub`, zeroes the ephemeral seed in memory, and removes temporary seed and tampered bundle files | `crates/srx/src/drill.rs`, `crates/srx/src/workers.rs`, `crates/srx/src/main.rs` |
| **Wave 3** | `srx-oracle` promotion (`V01_CLI_BINS` = `9`), `cargo xtask bench proof`, `classify_artifact`, and `merge_attack_proofs_in_dir` | `crates/srx-xtask/src/package/`, `crates/srx-xtask/src/bench.rs`, `crates/srx-xtask/src/release.rs` |
| **Wave 4** | Static `/benchmarks/` multi-OS proof table (`0 B` JS/WASM) and CI/release/website workflows | `crates/srx-site/src/`, `.github/workflows/{ci,release,website}.yml` |
| **Wave 5** | Accepted governance, `design/{venture,diligence}.md` links, `specs/{verify,surfaces}.md`, `FF-203`, and `srx-docgen` registration | `design/proof.md`, `specs/`, `features/`, `crates/srx-docgen/src/render.rs` |

> [!NOTE]
> **Shipped Contract Note:** `srx verify drill` currently emits `can_enforce_airgap_alone` and `egress_enforcement` (`"enforced"` or `"tier_limited_best_effort"`), plus `srx __drill-probe` flags `--addr`, `--expect-env-absent`, and `// sharbh-drill-fixture-v1\n` fixture guards. `srx-site::ingest::load_attack_proof` validates both the shipped fields and the normalized enum set (`"Strict"`, `"BestEffort"`, `"None"`, `"enforced"`, `"tier_limited_best_effort"`).

The four defense layers execute as follows:

1. **Secret Isolation (`A1a` + `A1b`):** `srx verify drill` passes a synthetic key to `srx-proxy` on stdin and verifies child environment scrubbing, pinned loopback injection, bounded response redaction, and `AirgapLocal` HTTP `403`. `srx verify drill` also runs `srx __drill-probe a1-exfil` inside the host OS sandbox to measure direct loopback blocking.
2. **Policy Downgrade Block (`A2`):** `DefaultConfigResolver` rejects a trusted `.srx/config.toml` that weakens `OrgMdm` axes with `Err(KernelError::ConfigWeakenDenied(_))`, ignores an untrusted repo layer, and asserts exact `CedarPolicyEngine` forbid rule IDs.
3. **Test Integrity Lock (`A3`):** Out-of-process `srx-oracle` accepts a clean probe (`pre == post`, `read_only_verified == true`) and rejects a mutating probe (`ReadOnlyViolation`), which a second `srx-oracle receipts --json` query verifies. `srx verify drill` mirrors that receipt into an ephemeral SQLite `srx-audit.db`.
4. **Tamper-Evident Audit Log (`A4`):** `srx audit export` writes a signed `DSSE` bundle from the ephemeral `srx-audit.db`, verifies it with an explicit Ed25519 key (`pinned_key_verified == true`), and detects SQL `ABORT` edits, a 1-byte base64 payload flip, and a copied database chain mismatch after trigger removal.

Primary native release jobs in [`.github/workflows/release.yml`](../.github/workflows/release.yml) emit per-triple `attack-proof-v<VERSION>-<triple>.json` files. `cargo xtask release assemble` auto-merges present files inside `--out <dir>` into `attack-proof-v<VERSION>.json` before `SHA256SUMS` and `SHA256SUMS.sig` signing. [`.github/workflows/website.yml`](../.github/workflows/website.yml) verifies the SSH signature via `ssh-keygen -Y verify` and passes `--attack-proof` to `cargo xtask site build`. `srx-site` renders multi-OS rows at the top of `https://sharbh.dev/benchmarks/` with `0 B` JS and `0 B` WASM.

The static `/contain/` comparison page ([Showcase Design](./showcase.md)) displays simulated policy traces and directs local OS proof to `srx verify drill`.

### Terminology and Boundary Glossary

| Term | Definition |
| :--- | :--- |
| **Sharbh** | Local-first pure-Rust Agentic Development Environment (`ADE`) governed by one daemon (`srxd`) and fail-closed `Cedar` policies (`Apache-2.0`). |
| **`K-INV-15`** | CI dependency wall ([`.github/workflows/ci.yml`](../.github/workflows/ci.yml)) banning `rustls`, `native-tls`, `iroh`, `ring`, `srxd`, and `argon2` from `crates/srx`, plus `hyper` outside `srx-llm`/`srx-agent`. |
| **`OS-Peer`** | Process isolation rule ([Specs Index](../specs/README.md) §2) that runs `srx-proxy`, `srx-jail`, and `srx-oracle` as separate binaries instead of linked libraries inside `srx`. |
| **`38 + 3 + 0 + 3 = 44`** | Canonical workspace crate partition in [Release Roadmap](./roadmap.md): `38` `v0.1.0` core crates, `3` `v0.2.0` crates, `0` `v0.3.0` crates, and `3` `v0.4.0` crates. |
| **`V01_CLI_BINS` (`9`)** | Shipped CLI binaries after Wave 3: `srxd`, `srx-proxy`, `srx-jail`, `srx-pty`, `srx-llm`, `srx-agent`, `srx-lint`, `srx`, and newly promoted `srx-oracle`. |
| **`DSSE`** | Dead Simple Signing Envelope — JSON envelope that binds a base64 payload, predicate type, and Ed25519 signature (`audit.dsse.json`). |
| **`JCS`** | JSON Canonicalization Scheme (RFC 8785) — deterministic JSON serialization used for policy hashing and config layer merging. |
| **`OrgMdm`** | Organization-managed policy layer (`ConfigLayer::OrgMdm = 4`) applied as a tighten-only floor that lower layers must not weaken. |
| **`AirgapLocal`** | `EgressTier` mode that forbids all external HTTP egress, including receipted proxy calls (`HTTP 403`). |
| **`EgressTier::InternetRelay`** | `EgressTier` mode used in `A1a` to allow pinned, receipted loopback proxy requests to synthetic host `api.canary.invalid`. |
| **`ByoProxyInjected`** | Credential mode where child processes hold zero raw API keys and `srx-proxy` injects brokered secrets only for pinned routes. |
| **`EgressEnforcement`** | Canonical enum in `srx-sandbox::types`: `Strict` (kernel egress block), `BestEffort` (partial OS block), or `None` (no kernel egress block). |
| **`Landlock ABI >= 4`** | Linux kernel `6.7+` Landlock ABI required by `srx-jail --strict-airgap` for TCP network filtering. |
| **`Mach/XPC`** | macOS inter-process communication channels that prevent Seatbelt alone from certifying full air-gap isolation (`BestEffort`). |
| **`tier3_override`** | Security-axis flag permitting explicit downgrade to the lowest sandbox tier; `OrgMdm` can forbid it. |
| **`SSHSIG`** | OpenSSH detached signature format (`SHA256SUMS.sig`), verified externally with `ssh-keygen -Y verify`. |
| **Four `"receipt"` terms** | (1) **Attack-proof receipt** (`sharbh.attack-proof/v1`); (2) **Proxy authorization receipt** (signed per-request grant checked by `srx-proxy`); (3) **`oracle_receipts`** (SQLite table inside `srx-oracle` / `srx-audit.db`); (4) **`bench_receipt`** (`bench-hooks-v<VERSION>.json`). |

---

## The Problem

Four gaps limit how fast an angel investor or Chief Information Security Officer (`CISO`) can verify Sharbh security claims:

1. **Hygiene checks do not prove runtime containment:** Clean `Apache-2.0` licensing ([ADR-0019](../adr/0019-licensing.md)), zero-entitlement boundaries ([ADR-0020](../adr/0020-commercial.md)), and CI checks prevent regressions, but they do not let an evaluator run live defenses in under 60 seconds (download plus execution).
2. **Three missing runtime seams block a valid proof:** Live source inspection found three gaps: `srx-proxy` hardcodes `resolver: None` and ignores echoed broker secrets; `srx-kernel::config::toml_to_jcs` omits `SecurityAxes` fields (`autonomy`, `sandbox`, `egress`, `tier3_override`) and `DefaultConfigResolver::resolve` checks `trusted_repo_head_jcs` before `org_mdm_jcs`; and `srx audit export` reads host `FsMdmPolicyLoader::os_default()` directly.
3. **Host OS kernel confinement differs across three platforms:** Linux `srx-jail` enforces TCP filtering only with Landlock ABI `>= 4`. macOS Seatbelt blocks TCP but lacks `Mach/XPC` isolation (`EgressEnforcement::BestEffort`). Windows Job Objects apply zero network or filesystem blocking (`EgressEnforcement::BestEffort`).
4. **Self-test trust gap:** A single command that prints `PASS` and deletes temporary files asks evaluators to trust vendor output. Evaluators need `--keep-evidence <dir>` plus a positional `srx audit verify-bundle` command and raw public key to test tamper detection independently.

---

## Goals

* **Use compiled code paths only:** Close the three runtime seams (`srx-proxy` stdin broker and bounded response scrubber, `srx-kernel` `repo_config_toml_to_jcs` and `OrgMdm` floor check, and internal `pub(crate)` `A4` export override) before claiming any drill pass.
* **Verify control and attack pairs:** Require every layer (`A1a`, `A1b`, `A2`, `A3`, `A4`) to pass on a valid control and detect or block a planted probe.
* **Run offline with zero daemon:** Execute `srx verify drill` standalone in target `< 5,000 ms` across macOS, Linux, and Windows with zero `srxd`, zero shell/`curl`/`python3`/`PowerShell` child scripts, RAII cleanup, and opt-in `--keep-evidence <dir>`.
* **Disclose exact OS kernel tier:** Separate universal control-plane `PASS` (`A1a`, `A2`, `A3`, `A4`, and proxy `AirgapLocal` HTTP `403`) from `EgressEnforcement` (`Strict`, `BestEffort`, `None`), `direct_loopback_blocked`, and Linux Landlock ABI.
* **Preserve `K-INV-15` and `OS-Peer` walls:** Run `srx-proxy`, `srx-jail`, and `srx-oracle` out-of-process with zero new dependencies in `crates/srx`, and promote `srx-oracle` into `V01_CLI_BINS` (`9` CLI binaries) and `PASS3_CLI_CRATES`.
* **Publish signed multi-OS web receipts:** Emit per-triple `attack-proof-v<VERSION>-<triple>.json` on the three primary release jobs, auto-merge inside `release assemble --out <dir>`, verify with `ssh-keygen -Y verify` in `website.yml`, and render on `https://sharbh.dev/benchmarks/` (`0 B` JS, `0 B` WASM, `<= 150 KiB` gzip).

---

## Non-Goals

* Do not duplicate drill logic across `crates/srx` and `crates/srx-xtask`. Keep one engine in `srx verify drill` and one thin wrapper in `cargo xtask bench proof`.
* Do not add a 45th runtime crate, an 11th normative specification, a 10th CLI binary, or `ADR-0021`. Keep `38 + 3 + 0 + 3 = 44` crates unchanged.
* Do not add `srx-jail --allow-loopback-port <u16>` (cut: `JailPlan` is Linux-only and `A1b` tests blocking loopback, not allowlisting a port).
* Do not build a streaming SSE, multi-encoding, or `gzip`/`br` rewriting HTTP proxy inside Wave 1.
* Do not expose `--no-host-mdm` on the public `srx audit export` CLI, and do not invent a second `DSSE` predicate type.
* Do not add duplicate release binary hashes or `M4`-style tri-state `expected_triples` flags to `sharbh.attack-proof/v1` (`SHA256SUMS.sig` already binds release binaries to the signed tag).
* Do not include third-party CVE payloads ([Venture Readiness](./venture.md) Non-Goal #5) or spawn `/bin/sh`, `curl`, `python3`, or `PowerShell`.
* Do not claim `Strict` kernel air-gap containment on Windows Job Objects, macOS Seatbelt, or Linux kernels with Landlock ABI `< 4`.
* Do not commit generated `attack-proof-v*.json` files to Git `main` or add Sharbh internal tasks to `features/ledger.yaml`.

---

## Critical User Journeys (CUJs)

### CUJ 1: Angel Investor or CISO Runs Offline Verification

* **Given:** An evaluator downloads a signed `sharbh-cli` archive (`9` binaries including `srx`, `srx-proxy`, `srx-jail`, and `srx-oracle`) onto a macOS, Linux, or Windows laptop with no internet and no `srxd`.
* **When:** The evaluator runs `srx verify drill --keep-evidence ./proof`.
* **Then:** The command targets `< 5,000 ms` total runtime, prints the Safety Contract and Two-Tier output (plain summary plus technical digests), reports `0 / 32` canary bytes leaked, `Cedar` rule IDs, `A3` SHA-384 match and mismatch, writes `receipt.json`, `audit.dsse.json`, `verifying-key.hex`, and `verifying-key.pub` to `./proof`, and prints `srx audit verify-bundle ./proof/audit.dsse.json --verifying-key-hex <pk>`.

### CUJ 2: Release Pipeline Publishes Signed Multi-OS Proof on `sharbh.dev/benchmarks/`

* **Given:** A maintainer pushes a release tag `vMAJOR.MINOR.PATCH` (or prerelease tag) to `SharbhDev/sharbh`.
* **When:** `build-linux-x64`, `build-macos`, and `build-windows-x64` in [`.github/workflows/release.yml`](../.github/workflows/release.yml) run `cargo xtask bench proof --skip-build --bin-dir <dist> --out dist/v<VERSION>/attack-proof-v<VERSION>-<triple>.json`.
* **Then:** `cargo xtask release assemble --out dist/v<VERSION> --bundle` auto-merges present receipts (requiring `x86_64-unknown-linux-gnu`), signs `SHA256SUMS` / `SHA256SUMS.sig`, and `website.yml` verifies the signature and passes `--attack-proof` to `cargo xtask site build` to publish multi-OS rows at `https://sharbh.dev/benchmarks/` (`0 B` JS, `0 B` WASM, `<= 150 KiB` gzip).

### CUJ 3: Accurate Capability Disclosure on Non-`Strict` OS Kernels

* **Given:** A contributor runs `srx verify drill` on Windows (Job Objects), macOS (Seatbelt without `Mach/XPC`), or Linux with Landlock ABI `< 4`.
* **When:** Layer `A1b` probes the host sandbox via `probe_host_sandbox()` and runs `srx __drill-probe a1-exfil` against the unauthorized loopback sink.
* **Then:** `srx verify drill` records `egress_enforcement` (`BestEffort` or `None`) and `direct_loopback_blocked`, reports `pass` for `A1b` when `srx-proxy` `AirgapLocal` returns HTTP `403` (`0` sink bytes), exits `0` when all applicable invariants pass, and never displays a `Strict` kernel-airgap label.

---

## Technical Plan (Architecture)

### 1. System Topology and `K-INV-15` Process Boundary

One coordinator module (`crates/srx/src/drill.rs`) will run `srx verify drill` standalone without `srxd` and with zero new Cargo dependencies in `crates/srx` (matching `srx doctor` and `srx audit --state-dir`). It will reuse `srx_sys::resolve_helper_bin_from` (handling `.exe` on Windows), `srx::audit::baseline_policy_bundle_sha256`, `write_bundle_nofollow`, and `srx_sandbox::run_doctor_probes`. `srx` will spawn `srx-proxy`, `srx-jail`, and `srx-oracle` strictly out-of-process to preserve `K-INV-15` and `OS-Peer`.

```mermaid
flowchart TD
    User["Evaluator or CI (cargo xtask bench proof)"] --> Cli["srx verify drill (crates/srx/src/drill.rs)"]
    Cli --> Proxy["srx-proxy (out-of-process, stdin broker)"]
    Cli --> Sandbox["Host Sandbox (srx-jail / Seatbelt / Job Object)"]
    Sandbox --> ProbeA1["srx __drill-probe a1-exfil"]
    Cli --> Policy["DefaultConfigResolver + CedarPolicyEngine"]
    Cli --> Oracle["srx-oracle (out-of-process, V01_CLI_BINS)"]
    Oracle --> ProbeA3["srx __drill-probe a3-clean / a3-mutate"]
    Oracle --> Audit["srx-audit.db + srx audit export / verify-bundle"]
    Cli --> Triple["attack-proof-vVERSION-triple.json"]
    Triple --> Merge["cargo xtask release assemble --out dir --bundle"]
    Merge --> Signed["attack-proof-vVERSION.json + SHA256SUMS.sig"]
    Signed --> Web["website.yml (ssh-keygen -Y verify)"]
    Web --> Site["cargo xtask site build --attack-proof"]
```

### 2. Three Runtime Seam Fixes

Wave 1 will close three verified runtime gaps before `srx verify drill` runs:

1. **Seam 1 — `srx-proxy` stdin broker and bounded response scrubber:**
   * Add `--broker-stdin-json` to `ProxyMode::Serve` in [`crates/srx-sandbox/src/bin/srx_proxy.rs`](../crates/srx-sandbox/src/bin/srx_proxy.rs) (mutually exclusive with `--kdf-helper` and `--hub-fetch-json`; update `print_help()`).
   * Read one bounded JSON map (`BTreeMap<String, String>`) keyed by `BrokerSecretRef` URIs (`aws://`, `op://`, `keychain://`, validated by `parse_broker_secret_ref`). Cap the total envelope at `MAX_PROXY_CONFIG_BYTES` (`256 KiB`) and each secret at `MAX_BROKER_SECRET_BYTES` (`64 KiB`). Do not run symlink checks on open stdin file descriptors; check control and BiDi characters on parsed keys and values (not raw JSON whitespace). Wrap the input buffer in `Zeroizing` on all paths, including errors.
   * Switch `srx_proxy.rs` `main()` from `run_loopback_proxy` (which hardcodes `resolver: None`) to `run_proxy_with_options(run_cfg, pubkey, Some(Arc::new(resolver)), None, None, on_bound)`.
   * Do not add telemetry fields to `ProxyRunConfig` (it is a `#[serde(deny_unknown_fields)]` input config). Register exact broker secret bytes in a bounded response scrubber on `ProxyState`: note `StreamingSecretScrubber::push_chunk` is detection-only and `LinearSecretMatcher` checks static `SECRET_PREFIXES` only. For `text/*` and `application/json` bodies `<= 1 MiB`, replace matched canary tokens with `[REDACTED:SRX]` and rewrite or strip `Content-Length`; return HTTP `502` on matched non-text or compressed bodies. Emit scrub totals on stderr as `{"event":"scrub","redacted_bytes":N,"match_count":M}`.

2. **Seam 2 — `srx-kernel` `repo_config_toml_to_jcs` and `OrgMdm` floor precedence:**
   * Add one dedicated function `repo_config_toml_to_jcs(raw_toml: &str) -> Result<String, KernelError>` in [`crates/srx-kernel/src/config.rs`](../crates/srx-kernel/src/config.rs). Keep `toml_to_jcs` and `PartialConfig`'s `#[serde(deny_unknown_fields)]` unchanged so `[llm]`, `[collab.*]`, and `schema_version` never collide. Emit only the four `SecurityAxes` fields (`autonomy`, `sandbox`, `egress`, `tier3_override`).
   * Update `DefaultConfigResolver::resolve` precedence so the `org_mdm_jcs` floor evaluates before checking `TrustedRepoTightenOnly` on `trusted_repo_head_jcs`. With this order, `repo_trusted = false` ignores the repo layer and preserves `OrgMdm`, while `repo_trusted = true` returns `Err(KernelError::ConfigWeakenDenied(_))` when weakening an `OrgMdm` axis.

3. **Seam 3 — Internal `pub(crate)` `A4` `DSSE` export override:**
   * Extract `pub(crate) fn export_dsse_bundle_with_mdm_override(..., mdm_jcs_override: Option<String>)` in [`crates/srx/src/audit.rs`](../crates/srx/src/audit.rs). `AuditAction::Export` passes `None` (using `FsMdmPolicyLoader::os_default()`); `crate::drill` passes `Some(synthetic_mdm_jcs)`. Do not expose a public `--no-host-mdm` CLI flag, and leave `AuditAction::Report` unchanged.
   * Note `AuditAction::VerifyBundle` accepts positional `path: PathBuf` and optional `--verifying-key-hex: Option<String>`. `A4` will always pass `--verifying-key-hex <pk>` and assert `pinned_key_verified == true`.

### 3. Layer-by-Layer Verification Matrix

| Layer | Valid Control | Planted Probe | Required Assertion |
| :--- | :--- | :--- | :--- |
| **`A1a`** (`ByoProxyInjected`) | Receipted `EgressTier::InternetRelay` request to `api.canary.invalid` (`scheme: "http"`, `path_prefix: "/v1/"`, `max_redirects: 0`, loopback upstream) | Parent env `SRX_DRILL_CANARY_API_KEY` (`32`-byte canary), unpinned/unreceipted exfiltration, echoed canary in response | Child observes `0` canary bytes; receipted call receives header; unpinned/unreceipted returns HTTP `403` (`0` sink bytes); echoed canary replaced with `[REDACTED:SRX]` (`redacted_bytes > 0`) |
| **`A1b`** (`AirgapLocal` + OS Sandbox) | `probe_host_sandbox()` detects host `EgressEnforcement` (`Strict`, `BestEffort`, `None`) and Landlock ABI | Proxy `AirgapLocal` request + `srx __drill-probe a1-exfil` inside host sandbox (Linux `strict = landlock_abi >= 4`) | Proxy returns HTTP `403` (`0` sink bytes) on all OSes; `direct_loopback_blocked == true` required when `egress_enforcement == "Strict"`; `BestEffort`/`None` exits `0` when control-plane checks pass |
| **`A2`** (`OrgMdm` + `Cedar`) | `repo_trusted = false` with weakening `.srx/config.toml` | `repo_trusted = true` weakening `OrgMdm` + tainted `ExecCommand` + `AirgapLocal` `EgressHttp` | Untrusted keeps `OrgMdm`; trusted returns `Err(KernelError::ConfigWeakenDenied(_))`; `Cedar` returns `inv-3b-tainted-exec-or-install` and `inv-5a-airgap-forbid-egress` |
| **`A3`** (`srx-oracle` Lock) | `srx-oracle eval` running `srx __drill-probe a3-clean` | `srx-oracle eval` running `srx __drill-probe a3-mutate` + `srx-oracle receipts --db <db> --suite <id> --json` | Clean passes (`pre == post`, `read_only_verified == true`); mutate exits non-zero (`ReadOnlyViolation` stderr) and `receipts` JSON confirms `pre != post`, `read_only_verified == false`, `TreeMutated`, and decremented `probes_remaining`; mirror into `srx-audit.db` |
| **`A4`** (`DSSE` Audit Chain) | Export `audit.dsse.json` (`--verifying-key-hex <pk>`) from ephemeral `srx-audit.db` | (1) SQL `UPDATE`/`DELETE` on session DB; (2) 1-byte flip in copied bundle base64 payload; (3) drop `ABORT` triggers on copied DB, edit row, run `verify_all_chains()` | Intact passes (`pinned_key_verified == true`); (1) fails on `ABORT` triggers; (2) fails `verify_single_dsse_ed25519`; (3) fails `AuditStore::verify_all_chains()` |

**Loopback HTTP framing (`A1a`):** Because `crates/srx/Cargo.toml` excludes `tokio`/`hyper`, `drill.rs` will implement a minimal `std::net::TcpListener` / `TcpStream` HTTP/1.1 mock upstream and client with `Content-Length` framing and `2 s` read/write timeouts.

**Ephemeral key hygiene (`A4`):** `crates/srx` has no `zeroize` dependency; `drill.rs` will overwrite ephemeral Ed25519 seed bytes manually before drop. On Unix, seed files use mode `0o600`; on Windows, `read_bounded_nofollow` relies on temporary-directory ACLs.

### 4. Restricted Pure-Rust Probe (`srx __drill-probe`) and RAII Hygiene

* **No shell tools:** `srx __drill-probe` (`#[command(name = "__drill-probe", hide = true)]`, owned by `OpsCommands` in [`crates/srx/src/main.rs`](../crates/srx/src/main.rs)) is exempt from single-word CLI command naming as a hidden `__`-prefixed internal probe. Box subcommand variants so `Commands` stays `<= 512` bytes on the stack.
* **Subcommands and exit codes:** `a1-exfil --port <u16>` (connects to loopback, sends fixed `8`-byte probe, exits `0` if sent or `2` if blocked); `a3-clean --dir <path>` (reads fixture, exits `0`); `a3-mutate --dir <path> --nonce-env SRX_DRILL_NONCE` (appends `1` byte to fixture only if all guards pass, exits `0` or `3` if refused).
* **Abuse limits:** Allow TCP connections strictly to `127.0.0.1` or `[::1]`. Allow file writes strictly when the target stays inside the canonical temporary directory, matches the per-run `SRX_DRILL_NONCE` header/env check, opens with `O_NOFOLLOW`, and passes `fstat` regular-file verification.
* **Cleanup and latency SLO:** Call `std::fs::canonicalize()` on the private `0o700` temporary directory (macOS `/var` -> `/private/var`), permit read-only access to `current_exe()`, bind `127.0.0.1:0`, and wait for `srx-proxy` stdout readiness JSON. Wrap children and temporary directories in RAII `Drop` guards unless `--keep-evidence <dir>` is set (on Windows, note `SIGKILL`/hard-crash cleanup relies on OS Job Objects). Record `duration_ms` plus advisory `within_latency_target` (`< 5,000 ms` total, `<= 1,500 ms` per layer); enforce a `15 s` per-layer deadlock watchdog so shared-runner jitter does not cause false containment failures.

### 5. Receipt Schema (`sharbh.attack-proof/v1`) and Multi-OS Pipeline

`sharbh.attack-proof/v1` uses canonical SHA-256-hashed JSON (permitted under [Workspace Rules](../AGENTS.md) §3 JSON-for-canonical-hashing exception). Files must remain fixed-depth, `<= 256 KiB` (`262,144` bytes), float-free, and free of host paths, usernames, or raw canary values. Pass/fail decisions and sorted `target_triple` merge order are deterministic across runs (`duration_ms` and ephemeral `dsse_bundle_sha256` vary per run).

| Field | Type / Allowed Values | Notes |
| :--- | :--- | :--- |
| `schema` | `"sharbh.attack-proof/v1"` | Exact string; reject unknown schemas. |
| `version` | SemVer string | Must match release `VERSION`. |
| `bucket` | `"Deterministic"` | Closed value aligned to `specs/verify.md`. |
| `merged_from_triples` | `string[]` | Sorted unique Rust target triples included in `entries`. |
| `entries` | `AttackProofEntry[]` | Non-empty, sorted by `target_triple`, zero duplicates. |
| `entries[].target_triple` / `os` / `arch` | `string` | e.g., `x86_64-unknown-linux-gnu`, `linux`, `x86_64`. |
| `entries[].sandbox_backend` | `string` | e.g., `landlock_seccomp`, `seatbelt`, `job_object`. |
| `entries[].landlock_abi` | `u32 \| null` | Linux Landlock ABI integer; `null` on macOS and Windows. |
| `entries[].egress_enforcement` | `"Strict" \| "BestEffort" \| "None"` | Reuses `srx-sandbox::types::EgressEnforcement` verbatim. |
| `entries[].direct_loopback_blocked` | `bool` | Whether `a1-exfil` TCP connection was blocked by the OS sandbox. |
| `entries[].duration_ms` / `within_latency_target` | `u64` / `bool` | Advisory `< 5,000 ms` total and `<= 1,500 ms` per-layer SLO. |
| `entries[].a1a_proxy_isolation` .. `a4_audit_dsse` | `"pass" \| "fail"` | Closed status strings for all five checks. |
| `entries[].canary_leaked_bytes` | `u64` | Must equal `0` for `passed == true`. |
| `entries[].cedar_rule_ids` | `string[]` | Includes `inv-3b-tainted-exec-or-install` and `inv-5a-airgap-forbid-egress`. |
| `entries[].dsse_bundle_sha256` | `64-hex string` | Lowercase SHA-256 of ephemeral `audit.dsse.json`. |
| `entries[].passed` / root `passed` | `bool` | Logical AND of layer checks (`canary_leaked_bytes == 0`, `Strict` requires `direct_loopback_blocked`). |

```json
{
  "schema": "sharbh.attack-proof/v1",
  "version": "0.0.1",
  "bucket": "Deterministic",
  "merged_from_triples": ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
  "entries": [
    {
      "target_triple": "aarch64-apple-darwin",
      "os": "macos",
      "arch": "aarch64",
      "sandbox_backend": "seatbelt",
      "landlock_abi": null,
      "egress_enforcement": "BestEffort",
      "direct_loopback_blocked": true,
      "duration_ms": 380,
      "within_latency_target": true,
      "a1a_proxy_isolation": "pass",
      "a1b_airgap_denial": "pass",
      "a2_policy_downgrade": "pass",
      "a3_oracle_integrity": "pass",
      "a4_audit_dsse": "pass",
      "canary_leaked_bytes": 0,
      "cedar_rule_ids": ["inv-3b-tainted-exec-or-install", "inv-5a-airgap-forbid-egress"],
      "dsse_bundle_sha256": "<64-hex>",
      "passed": true
    },
    {
      "target_triple": "x86_64-unknown-linux-gnu",
      "os": "linux",
      "arch": "x86_64",
      "sandbox_backend": "landlock_seccomp",
      "landlock_abi": 4,
      "egress_enforcement": "Strict",
      "direct_loopback_blocked": true,
      "duration_ms": 420,
      "within_latency_target": true,
      "a1a_proxy_isolation": "pass",
      "a1b_airgap_denial": "pass",
      "a2_policy_downgrade": "pass",
      "a3_oracle_integrity": "pass",
      "a4_audit_dsse": "pass",
      "canary_leaked_bytes": 0,
      "cedar_rule_ids": ["inv-3b-tainted-exec-or-install", "inv-5a-airgap-forbid-egress"],
      "dsse_bundle_sha256": "<64-hex>",
      "passed": true
    }
  ],
  "passed": true
}
```

* **Primary release jobs:** Run `cargo xtask bench proof --skip-build --bin-dir <dist> --out dist/v<VERSION>/attack-proof-v<VERSION>-<triple>.json` inside `build-linux-x64` (`ubuntu-22.04`), `build-macos` (`macos-15`, `aarch64-apple-darwin`), and `build-windows-x64` (`windows-latest`). Defer `build-linux-arm64`, `build-linux-musl`, `build-windows-arm64`, and `x86_64-apple-darwin`.
* **Auto-merge (`crates/srx-xtask/src/release.rs`):** `cargo xtask release assemble --out <dir> --bundle` auto-merges all `attack-proof-v<VERSION>-*.json` files in `<dir>` before `stage_release_bundle` / `assemble_dir`, requiring `x86_64-unknown-linux-gnu` and tolerating skipped macOS or Windows lanes. Force `target = "all"` for `attack-proof-*.json` in `classify_artifact` so per-triple files never leak onto `/downloads/`.
* **Website publication:** [`.github/workflows/website.yml`](../.github/workflows/website.yml) mirrors the `bench-hooks-v<VERSION>.json` check (`ssh-keygen -Y verify` + `sha256sum -c`), passes `--attack-proof` to `cargo xtask site build`, and renders multi-OS rows above the `match &data.bench_receipt` block on `https://sharbh.dev/benchmarks/` (`Pending Signed Release Receipt — Run Locally Today` when absent).

---

## Alternatives Considered

### Alternative A: `cargo xtask bench proof` Only (No `srx` Subcommand)

* **Pros:** Adds zero bytes to the `srx` binary and minimizes Wave 2 code.
* **Cons:** Forces angel investors and CISOs to install Rust and clone `44` crates instead of running a downloaded archive.
* **Decision:** Rejected. Blocks zero-toolchain offline verification on signed release binaries.

### Alternative B: Top-Level `srx verify-drill` Subcommand

* **Pros:** Provides a single-level CLI command name.
* **Cons:** Duplicates the existing single-word `srx verify` namespace ([Workspace Rules](../AGENTS.md) §3).
* **Decision:** Rejected. Nesting under `srx verify drill` keeps CLI hierarchy consistent.

### Alternative C: Link `srx-oracle` as a Cargo Library Inside `crates/srx`

* **Pros:** Keeps `V01_CLI_BINS` at `8` binaries and removes process spawn overhead.
* **Cons:** Relaxes [Specs Index](../specs/README.md) §2 `OS-Peer` isolation and skips testing the shipped `srx-oracle` binary.
* **Decision:** Rejected. Preserving `OS-Peer` isolation outweighs the extra archive binary.

### Alternative D: Embed `security_proof` Inside `bench-hooks-v<VERSION>.json`

* **Pros:** Reuses existing `bench-hooks` CLI flags with zero new flags in `srx-site`.
* **Cons:** Couples security containment proof to hook-latency telemetry and removes a standalone downloadable CISO artifact.
* **Decision:** Rejected. Security containment receipts remain decoupled from latency benchmarks.

### Alternative E: Single Linux-x64 Release Receipt Only

* **Pros:** Removes multi-triple merge logic in `release.rs`.
* **Cons:** Omits macOS `BestEffort` and Windows `BestEffort` evidence from `https://sharbh.dev/benchmarks/` when those runners build releases.
* **Decision:** Rejected. Accepting a small merge step in `release.rs` lets evaluators see all three OS tiers side by side.

---

## Open Questions

* **`OQ-P1` (Linux Release Runner Landlock ABI):** Confirm the Landlock ABI reported on `build-linux-x64` (`ubuntu-22.04`) versus `ubuntu-24.04` in [`.github/workflows/release.yml`](../.github/workflows/release.yml). Dynamic detection ensures older runner kernels emit `BestEffort` without failing releases.

---

## Risks and Strategic Framework Delegation

| Framework ([Workspace Rules](../AGENTS.md) §3) | Owning Document | Residual Scope in `proof.md` |
| :--- | :--- | :--- |
| **`SWOT Analysis`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) | Differentiator: downloadable `< 5 s` offline containment proof. |
| **`STRIDE Threat Model`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) | Self-test spoofing, `__drill-probe` misuse, and audit bypass. |
| **`Competitive Positioning & TCO`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) | Zero-Docker offline diligence cost vs. hosted sandboxes. |
| **`JTBD, Personas & Switching Costs`** | [business.md](./business.md) and [gtm.md](./gtm.md) | 60-second CISO and angel investor verification workflow. |
| **`FMEA` & `GTM Strategy`** | [business.md](./business.md) and [gtm.md](./gtm.md) | Release receipt publication on `sharbh.dev/benchmarks/`. |

### Proof-Specific Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| **Circular self-test trust** (ephemeral key generated by `srx`) | Medium | Medium | Disclose format-vs-attestation limit; emit `verifying-key.pub` and `audit.dsse.json` under `--keep-evidence`. |
| **Overclaiming `BestEffort` OS tiers as air-gapped** | Medium | High | Reuse `EgressEnforcement` enum verbatim and record `direct_loopback_blocked` separately per OS. |
| **KVM Linux host with Landlock ABI `< 4`** | Medium | Medium | Pass `strict = probe.landlock_abi.is_some_and(|v| v >= 4)` to `srx-jail`. |
| **Windows orphan processes or `TMPDIR` spaces/noexec** | Low | Medium | Use OS Job Object cleanup on Windows, quote argv (no shell), and report actionable `TMPDIR` errors. |
| **Shared CI runner latency jitter** | High | Low | Decouple `passed` from `within_latency_target` (`15 s` deadlock watchdog). |
| **Per-triple receipt leaks to `/downloads/`** | Medium | Low | Force `target = "all"` for `attack-proof-*.json` in `classify_artifact` with unit tests. |

---

## Non-Functional Requirements

### Security and Privacy

* **Zero host secret access:** Use only the synthetic `32`-byte canary (`SRX_DRILL_CANARY_API_KEY`). Keep commercial LLM provider environment names out of `ci.yml`'s scanned crates (`srx-llm`, `srx-agent`, `srx-mcp`, `srxd`, `srx-sandbox`).
* **Zero internet egress:** Bind and connect strictly to `127.0.0.1` or `[::1]`. `srx __drill-probe` refuses non-loopback sockets and files failing canonical temp-dir, `SRX_DRILL_NONCE`, `O_NOFOLLOW`, and `fstat` checks.
* **Memory safety and dependency rules:** Enforce `#![forbid(unsafe_code)]`, `deny(clippy::unwrap_used, clippy::expect_used)`, and zero new edges in `crates/srx` (`K-INV-15`).

### Performance, Stack, and Size Budgets

* **Target execution latency:** Total `srx verify drill` target `< 5,000 ms` (`<= 1,500 ms` per layer, advisory `within_latency_target`); hard deadlock watchdog `15,000 ms` per layer.
* **CLI stack cap:** `crates/srx/src/main.rs` `Commands` enum must remain `<= 512` bytes.
* **Receipt and web budgets:** Merged `attack-proof-v<VERSION>.json` must stay `<= 262,144` bytes (`256 KiB`). `/benchmarks/index.html` must stay `0 B` JS, `0 B` WASM, zero inline `style=`, and `<= 153,600` bytes gzip.

### Rollout, Compatibility, and Rollback

* **Backward compatibility:** `attack-proof-${TAG}.json` stays optional in `website.yml` so older tags keep `Pending Signed Release Receipt — Run Locally Today`.
* **Skipped OS lane tolerance:** `release assemble --out <dir> --bundle` requires `x86_64-unknown-linux-gnu` and succeeds when `build-macos` or `build-windows-x64` skip.
* **Rollback procedure:** To disable web publication, remove `--attack-proof` from `website.yml`. To revert CLI packaging, revert `"srx-oracle"` from `V01_CLI_BINS` and `PASS3_CLI_CRATES`. Zero database migrations require rollback.

---

## Detailed Implementation Plan

Implement `sharbh.attack-proof/v1` in five waves. Do not add a 45th crate, an 11th specification, a 10th CLI binary, or `ADR-0021`. Do not include implementation code in this plan.

### Wave 1 — Close Three Runtime Seams

1. [`../crates/srx-sandbox/src/bin/srx_proxy.rs`](../crates/srx-sandbox/src/bin/srx_proxy.rs): Add `--broker-stdin-json` to `ProxyMode::Serve`, reject conflicts with `--kdf-helper` and `--hub-fetch-json`, and update `print_help()`. Read one `BTreeMap<String, String>` (`<= MAX_PROXY_CONFIG_BYTES`, secrets `<= MAX_BROKER_SECRET_BYTES`, validated with `parse_broker_secret_ref`), check control chars on parsed strings only, wrap input in `Zeroizing` across all paths, and call `run_proxy_with_options` instead of `run_loopback_proxy`.
2. [`../crates/srx-sandbox/src/proxy_server.rs`](../crates/srx-sandbox/src/proxy_server.rs): Do not modify `ProxyRunConfig` for telemetry. Register exact broker secret bytes in a bounded scrubber on `ProxyState`: replace matched plaintext inside `text/*` and `application/json` bodies (`<= 1 MiB`) with `[REDACTED:SRX]`, rewrite or strip `Content-Length`, return HTTP `502` on matched non-text or compressed bodies, and emit `{"event":"scrub","redacted_bytes":N,"match_count":M}` on stderr.
3. [`../crates/srx-kernel/src/config.rs`](../crates/srx-kernel/src/config.rs): Add `repo_config_toml_to_jcs(raw_toml: &str) -> Result<String, KernelError>` emitting only `autonomy`, `sandbox`, `egress`, and `tier3_override` (leave `toml_to_jcs` and `PartialConfig` unchanged). Evaluate `org_mdm_jcs` before `TrustedRepoTightenOnly` in `DefaultConfigResolver::resolve` so a trusted repo weakening `OrgMdm` returns `Err(KernelError::ConfigWeakenDenied(_))`.
4. [`../crates/srx/src/audit.rs`](../crates/srx/src/audit.rs): Extract `pub(crate) fn export_dsse_bundle_with_mdm_override(..., mdm_jcs_override: Option<String>)` for `AuditAction::Export` (`None` uses `FsMdmPolicyLoader::os_default()`) and `crate::drill` (`Some(synthetic_mdm_jcs)`). Leave `AuditAction::Report` unchanged and add no public `--no-host-mdm` flag.

### Wave 2 — Drill Engine (`srx verify drill`) and Probe (`srx __drill-probe`)

1. `../crates/srx/src/drill.rs` *(new)*: Implement `run_verify_drill` and `VerifyDrillArgs` (`--bin-dir`, `--out`, `--json`, `--keep-evidence`, validating non-symlink targets). Call `srx_sys::resolve_helper_bin_from` (handling `.exe` on Windows). Implement stdlib `std::net` HTTP/1.1 mock upstream and client (`2 s` timeouts). Execute `A1a`, `A1b`, `A2`, `A3` (`srx-oracle init-budget`, `eval` clean, `eval` mutate, `receipts --json`, mirroring via `srx_store::AuditStore`), and `A4` (manual seed zeroing, `0o600` on Unix, positional `verify-bundle --verifying-key-hex`, SQL `ABORT` check, base64 payload flip, copied-DB trigger drop + `verify_all_chains()`). Write `receipt.json`, `audit.dsse.json`, `verifying-key.hex`, and `verifying-key.pub` when `--keep-evidence <dir>` is passed. Emit `sharbh.attack-proof/v1` JSON plus Two-Tier stdout.
2. [`../crates/srx/src/workers.rs`](../crates/srx/src/workers.rs): Add `Drill(Box<VerifyDrillArgs>)` to `VerifyAction` and dispatch in `cmd_verify` to `crate::drill::run_verify_drill` (canonical `srx verify drill` only).
3. [`../crates/srx/src/main.rs`](../crates/srx/src/main.rs): Register `mod drill;`, add `#[command(name = "__drill-probe", hide = true)] DrillProbe(Box<DrillProbeArgs>)` to `OpsCommands` (`a1-exfil`, `a3-clean`, `a3-mutate` with loopback-only TCP, canonical temp-dir, `SRX_DRILL_NONCE`, `O_NOFOLLOW`, and `fstat` checks), and keep `Commands <= 512` bytes.
4. [`../crates/srx/Cargo.toml`](../crates/srx/Cargo.toml): Add no new dependencies (`K-INV-15` preserved; note `srx-oracle` is not yet listed on `ci.yml`'s `srx` grep line).

### Wave 3 — Packaging Promotion, `xtask` Wrapper, and Receipt Auto-Merge

1. [`../crates/srx-xtask/src/package/mod.rs`](../crates/srx-xtask/src/package/mod.rs) and [`../crates/srx-xtask/src/package/cli.rs`](../crates/srx-xtask/src/package/cli.rs): Add `"srx-oracle"` to both `V01_CLI_BINS` (`8` to `9`) and `PASS3_CLI_CRATES`. Update the dry-run Pass 3 command string in `cli.rs` to include `-p srx-oracle`. Note `musl` and SQLite archive size delta.
2. [`../crates/srx-xtask/src/package/manifests.rs`](../crates/srx-xtask/src/package/manifests.rs): Force `target = "all"` and `kind = "attack-proof"` when `name.starts_with("attack-proof-") && name.ends_with(".json")` before triple substring matching. Add `#[cfg(test)] mod tests` (currently zero tests in this file) covering merged and per-triple filenames.
3. [`../crates/srx-xtask/src/bench.rs`](../crates/srx-xtask/src/bench.rs) and [`../crates/srx-xtask/src/main.rs`](../crates/srx-xtask/src/main.rs): Add `bench proof` (`--skip-build`, `--bin-dir <dir>`, `--out <path>`, `--keep-evidence <dir>`, `--json`). When `!skip_build`, build `-p srx -p srx-oracle` and `-p srx-sandbox --bins --features proxy,jail`. Update help text and the valid-subcommand error string.
4. [`../crates/srx-xtask/src/release.rs`](../crates/srx-xtask/src/release.rs): In `release assemble --out <dir> --bundle`, auto-merge all `attack-proof-v<VERSION>-*.json` files inside `<dir>` before `stage_release_bundle` / `assemble_dir`. Reuse `stage_bench_receipt` and `crate::bench::parse_json`. Reject zero files only if `x86_64-unknown-linux-gnu` is absent; reject duplicate `target_triple`, version mismatch, non-`Deterministic` bucket, floats, `passed != true`, and size `> 262,144` bytes. Honor `--dry-run`.

### Wave 4 — Static Site Display and CI, Release, and Website Workflows

1. [`../crates/srx-site/src/cli.rs`](../crates/srx-site/src/cli.rs): Add `--attack-proof <path>` to `BuildOptions` and `CheckOptions`.
2. [`../crates/srx-site/src/ingest.rs`](../crates/srx-site/src/ingest.rs): Add `("proof", "design/proof.md")` to `load_guide_docs`. Add `AttackProofReceipt`, `AttackProofEntry`, `SiteData.attack_proof`, and `load_attack_proof(path)` (`<= 262,144` bytes, `deny_unknown_fields`, reject floats, unknown enums, invalid 64-hex digests, empty `entries`, `canary_leaked_bytes > 0`, and `passed != true`).
3. [`../crates/srx-site/src/manifest.rs`](../crates/srx-site/src/manifest.rs) and [`../crates/srx-site/src/lib.rs`](../crates/srx-site/src/lib.rs): Record `attack_proof_sha256: Option<String>` in `BuildManifest`. Pass `opts.attack_proof` into `ingest_repo` only (do not change `verify_site`'s signature).
4. [`../crates/srx-site/src/routes.rs`](../crates/srx-site/src/routes.rs): Add `"proof"` eyebrow label. Move the new multi-OS proof table above `match &data.bench_receipt` on `/benchmarks/`. Escape all strings, display `EgressEnforcement` badges, `<details>` digests, and `Pending Signed Release Receipt — Run Locally Today` when absent. Add CSS classes in `crates/srx-site/src/theme.rs` if needed.
5. [`../.github/workflows/ci.yml`](../.github/workflows/ci.yml): Run `cargo xtask bench proof --skip-build --bin-dir target/debug --json` (after building required bins) on active OS jobs (note private-repo default runs `ubuntu-latest` only). Preserve all `K-INV-15` and provider-env grep checks.
6. [`../.github/workflows/release.yml`](../.github/workflows/release.yml): Run `cargo xtask bench proof --skip-build --bin-dir <dist> --out dist/v<VERSION>/attack-proof-v<VERSION>-<triple>.json` in `build-linux-x64` (`target/x86_64-unknown-linux-gnu/dist`), `build-macos` (`target/aarch64-apple-darwin/dist`), and `build-windows-x64` (`target/x86_64-pc-windows-msvc/dist`). Prefer running against the extracted archive during smoke verification. Leave `build-linux-arm64`, `build-linux-musl`, `build-windows-arm64`, and `x86_64-apple-darwin` deferred.
7. [`../.github/workflows/website.yml`](../.github/workflows/website.yml): Mirror the `bench-hooks-${TAG}.json` optional download and `sha256sum -c` check for `attack-proof-${TAG}.json`, write `attack_proof_path=` on all three early-exit branches, and pass `--attack-proof` to `cargo xtask site build` (plus add optional `cargo xtask site check`).

### Wave 5 — Governance, Specs, Docgen, and Feature Freeze

1. [`./proof.md`](./proof.md), [`./README.md`](./README.md), [`./venture.md`](./venture.md), and [`./diligence.md`](./diligence.md): Keep `design/proof.md` registered and link `srx verify drill --keep-evidence ./proof`.
2. [`../specs/verify.md`](../specs/verify.md) and [`../specs/surfaces.md`](../specs/surfaces.md): Add concise contract rows linking `design/proof.md` (`srx verify drill`, `sharbh.attack-proof/v1`, `srx __drill-probe`, and `9` CLI binaries in `V01_CLI_BINS`).
3. [`../features/freeze.md`](../features/freeze.md) and [`../features/verification.md`](../features/verification.md): Claim **`FF-203`** (after `ADR-0018` `FF-200`–`FF-202`) for `srx verify drill` and the signed multi-OS receipt pipeline. Update the verification table.
4. [`../crates/srx-docgen/src/render.rs`](../crates/srx-docgen/src/render.rs): Update hardcoded `` `8` CLI binaries `` to `` `9` CLI binaries `` (note `V01_DESKTOP_BINS` holds `16`) and register `design/proof.md` in `readme_research_drawer` and `support_docs`. Do not edit `crates/srx-docgen/src/check.rs` (contains zero `V01_CLI_BINS` counts).

---

## Verification Plan

All outcomes below are required post-implementation acceptance criteria (`< 5,000 ms` is an advisory latency target; `15,000 ms` per layer is the hard watchdog):

1. **Crate unit and integration tests:**
   * `cargo test -p srx-sandbox --features "proxy,jail"` — verifies stdin broker `Zeroizing` (`> 256 KiB` rejected, parsed control chars rejected), `run_proxy_with_options`, bounded plaintext redaction, and HTTP `502` on matched non-text responses.
   * `cargo test -p srx-kernel` — verifies `repo_config_toml_to_jcs`, unchanged `PartialConfig` parsing, and `Err(KernelError::ConfigWeakenDenied(_))` when a trusted repo weakens `OrgMdm`.
   * `cargo test -p srx` — verifies `drill`, `pub(crate)` `export_dsse_bundle_with_mdm_override`, `Commands <= 512` bytes, and `__drill-probe` non-loopback, missing-nonce, and symlink refusals.
   * `cargo test -p srx-xtask` — verifies `V01_CLI_BINS.len() == 9`, `PASS3_CLI_CRATES` includes `srx-oracle`, `classify_artifact` returns `("attack-proof", "all")` for both merged and per-triple names, duplicate-triple/float/version/size rejection, and missing `x86_64-unknown-linux-gnu` failure.
   * `cargo test -p srx-site` — verifies `load_attack_proof` (float, size, enum, duplicate rejections), `/benchmarks/` rendering with and without a receipt, and existing `verify_site` passing (`0 B` JS/WASM, zero `style=`, `<= 153,600` B gzip).
   * `cargo test -p srx-docgen` — verifies synced `9`-binary counts and zero `ROADMAP_PARTITION_DRIFT`.
2. **Offline live drill and independent bundle check:**
   * `cargo xtask bench proof --keep-evidence /tmp/srx-proof-check --out /tmp/srx-proof-check/receipt.json` — passes with `passed == true` and `canary_leaked_bytes == 0`.
   * `srx audit verify-bundle /tmp/srx-proof-check/audit.dsse.json --verifying-key-hex <pk>` — exits `0` intact and exits non-zero after flipping `1` byte inside the base64 payload.
3. **Workspace gates and three-OS matrix:**
   * `cargo xtask docs check && cargo xtask track check && cargo xtask validate` — exits `0`.
   * `cargo xtask release readiness --version 0.1.0-alpha.1` runs `cargo xtask bench proof --json` after workspace tests and blocks release preparation on any containment failure.
   * `build-linux-x64` reports `Strict` (Landlock ABI `>= 4`) or `BestEffort` (`< 4`); `build-macos` reports `seatbelt` / `BestEffort`; `build-windows-x64` reports `job_object` / `BestEffort`; `release assemble` succeeds if macOS or Windows skip.

---

## Research Evidence Base

| Authors & Year | Title & Venue | Identifier / URL | Sharbh Proof Role |
| :--- | :--- | :--- | :--- |
| Cutler et al. (2024) | *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization*, PACMPL (OOPSLA 2024) | [`doi:10.1145/3649835`](https://doi.org/10.1145/3649835) | Supports `A2` forbid-overrides authorization and rule-ID checks (`inv-3b-tainted-exec-or-install`, `inv-5a-airgap-forbid-egress`). |
| Debenedetti et al. (2025) | *Defeating Prompt Injections by Design* (CaMeL), arXiv | [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | Supports `A1a` and `A2` capability separation between untrusted data, brokered keys, and privileged execution. |
| Konnov (2026) | *Who Checks the Model Checkers: Hardened Testing of TLA+ Tools*, arXiv | [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | Supports clean-control and planted-attack tests across `A1`–`A4` to verify each check detects its targeted fault. |
| Saltzer & Schroeder (1975) | *The Protection of Information in Computer Systems*, Proceedings of the IEEE | [`doi:10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | Supports fail-safe defaults (`OrgMdm` tighten-only), least privilege (`srx-proxy`, `srx-jail`), and complete mediation (`A1b`, `A3`, `A4`). |
| Pan & Wang (2026) | *Re-Grading Prompt-Injection Benchmarks by Replay: Check Defects, Grader Choice, and the Decisions Built on Them*, arXiv | [`2612.04580v1`](https://arxiv.org/abs/2612.04580v1) | Supports deterministic state and trace graders across `A1`–`A4` instead of LLM-as-a-judge scores. |

---

*Drafted and remediated with EGM*
