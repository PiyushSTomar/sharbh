# P-02: Capability Confinement and Fail-Closed Isolation

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 1 — Hard Boundary
* **Scope:** Single-hop `Cedar` gate, zero ambient secrets, scoped proxy, SSRF guard, tighten-only `ConfigLayer`, and honest OS disclosure.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Sandbox Spec](../specs/sandbox.md) | [ADR-0010 Track A PQC](../adr/0010-pqc.md) | [Security Feature Spec](../features/security.md)

---

## 1. Normative Rule

Every untrusted program, tool call, or agent action starts with zero ambient authority and fails closed on missing policy or unreachable verifiers. Authority flows only through explicit, scoped, auditable capabilities checked at one trust boundary.

* **Three control axes:** Govern every session across `AutonomyMode`, `SandboxTier`, and `EgressTier`, compiled into one `Cedar` policy gate (`AgentPolicyGate`).
* **Zero ambient secrets:** Never pass long-lived API keys, SSH sockets, or plaintext credential files into child environments. Inject credentials strictly at the host reverse proxy (`ScopedReverseProxy` default; opt-in local-CA mode) over pinned `(scheme, host, path_prefix)` allowlists with IPv4/IPv6 SSRF and redirect guards.
* **Tighten-only precedence:** Order `ConfigLayer` as `BuiltIn (0) < UserGlobal (1) < TrustedRepoHead (2) < Cli (3) < OrgMdm (4)`. `TrustedRepoHead` (committed Git `HEAD` only after trust) and `OrgMdm` (explicit root-owned MDM only) tighten limits strictly and never weaken `Cedar` invariants or enable hidden telemetry.
* **Honest enforcement disclosure:** Report OS confinement limits (`EgressEnforcement::{Strict, BestEffort, None}`) and external CLI limits (`ByoExecutionTier::ByoProxyInjected` badged `ToolGate: OsSandboxOnly`) explicitly. Never downgrade silently.
* **Two-phase build isolation:** Confine package hooks and build scripts to zero-net, zero-secret sandboxes; fetch pinned dependencies first via `DeclassificationReceipt`, then verify offline.
* **Actionable denials:** Every block reports the denied capability, `TrustRank` (data-origin taint lattice), `ActionRisk`, provenance layer, and one-step scoped remediation.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-policy`, `srx-kernel`, `srx-sandbox`, `srx-sandbox-sys`, `srxd`, `srx-mcp`, `srx-computer`, and `srx-proto`.
* **IPC and peer creds:** Separate `client` and `admin` sockets from anonymous `socketpair` worker planes. Deliver capability tokens via inherited FDs only. Combine OS peer credentials with ephemeral tokens and daemon-to-shim `HMAC-SHA256` reconnect secrets.
* **Current bindings:** `Cedar` (`cedar-policy`) in `srx-policy` with zero `OPA` or in-process `Z3` ([ADR-0007](../adr/0007-sandbox.md)); optional Windows WHP and Linux KVM `Tier1MicroVm` via out-of-process `microsoft/nvx` `Interop` ([ADR-0008](../adr/0008-microvm.md)); custom `rustls::crypto::CryptoProvider` (`ring` + `libcrux-ml-kem` `X25519MLKEM768`, `tls12` disabled on PQC-enforcing `srx-proxy`, `V1 -> V2` `TOFU` anti-downgrade, `PqcKem`/`PqcSign`/`Entropy` `Cedar` actions, and `SN-INV-01` typed-secret opacity per [ADR-0010](../adr/0010-pqc.md)).
* **Normative anchors:** [specs/sandbox.md](../specs/sandbox.md), [specs/proto.md](../specs/proto.md), `K-INV-12` shared `SecretMatcher`, and `features/security.md`.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| OS confinement, SSRF, and `srx-proxy` tests | Live | `crates/srx-sandbox-sys/tests/sandbox_sys.rs`, `crates/srx-sandbox/tests/sandbox.rs` (`DEF-003` closed) |
| `Cedar` policy invariants and taint tests | Live | `crates/srx-policy/` unit tests and `crates/srx-kernel/tests/kernel.rs` |
| Formal `Cedar` `cvc5` policy proofs | Live | `crates/srx-verify/tests/cedar_smt.rs`, `crates/srx-policy/tests/policy.rs` (`DEF-004` closed) |
| `OrgMdm` root-owned `O_NOFOLLOW` loader | Live | `crates/srx-kernel/tests/mdm.rs` (`FsMdmPolicyLoader`, `DefaultConfigResolver::with_mdm_loader`, `FF-011`) |
| Deterministic USTAR/PAX tar safe extractor (`FF-010`) and opt-in signed `ocpatch-v1` updater (`FF-078`) | Live | `crates/srx-sys/tests/sys.rs` and `crates/srx-sandbox/tests/updater.rs` |
| Bounded NDJSON stdio MCP `2025-03-26` transport and pinned `StdioMcpClient` | Live | `crates/srx-mcp/tests/stdio_transport.rs` |
| `aws://`, `op://`, and `keychain://` broker refs, origin-pinned forges, and airgap updater block (`FF-012`, `FF-037`, `FF-083`–`086`) | Live | `crates/srx-sandbox/tests/sandbox.rs`, `crates/srx-agent/tests/forges_trackers.rs` |
| Hybrid PQC C-ABI, `X25519MLKEM768` TLS, `G17.1` KAT, `G17.3` non-LTO disassembly, `G17.5` `TOFU`, and `G17.7` scrubber | Live | `crates/srx-pqc-sys/tests/{pqc_abi,pqc_tls}.rs`, `cargo xtask pqc kat` / `verify-archive`, `crates/srx-proto/tests/proto.rs`, `crates/srx-relay/tests/relay.rs`, `crates/srx-sandbox/tests/sandbox.rs` |
| Hybrid PQC release manifest (`id-MLDSA65-Ed25519-SHA512`/`SLH-DSA`), `G17.2`/`G17.4` evaluators, `srx-verify pqc` CLI, and `G17.6` `SN-INV-01` negative compile tests | Live | `crates/srx-verify/tests/pqc.rs`, `srx-verify pqc`, `srx-verify --self-test`, and `shulni/crates/srx-sn/tests/conformance.rs` ([adr/0010-pqc.md](../adr/0010-pqc.md)) |
| Default-off computer control, destructive-chord guard, and signed emulator manifests (`FF-108`, `FF-109`, `VER-SURF-54`) | Live | `crates/srx-computer/tests/computer.rs` and `srx-computer --self-test` in `.github/workflows/ci.yml` |
| Hardware `dudect`/`ctgrind` traces and `RP2350` silicon `1 h` soak (`G17.2`, `G17.4`) | Planned (`v0.2.0+`) | `srx-pqc-sys` and hardware runner ([adr/0010-pqc.md](../adr/0010-pqc.md)) |

## 4. Refused Anti-Patterns

* Default `Full access` execution, `--yolo`, or `--dangerously-skip-permissions` flags ([features/freeze.md](../features/freeze.md) Section 12).
* Plaintext SQLite credential tables, `0600` secret files in child paths, or ambient `*_API_KEY` env inheritance.
* Unsandboxed stdio MCP servers, auto-trusted repo hooks, or blind `CONNECT` tunnels bypassing cert-pinning failures.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Cloud-LLM users run one explicit `srx auth login` step. Same-UID `Tier3WorktreeOnly` processes still carry OS `ptrace` residual risk, logged openly in `srx-audit.db`.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-02` sits in Rank 1. Collisions with `P-01` use out-of-process `Interop` (`ADR-0008`). Collisions with `P-14` (macOS/Windows `BestEffort` first run) disclose `BestEffort` instead of blocking safe local work or hiding gaps. Collisions with `P-04` use two-phase fetch-then-offline verification.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-02` |
| :--- | :--- | :--- | :--- |
| [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/PROC.1975.9939) | Proc. IEEE 1975 | [security](../research/security.md) | Saltzer and Schroeder define fail-safe defaults, least privilege, and complete mediation. |
| [`10.1145/365230.365252`](https://doi.org/10.1145/365230.365252) | CACM 1966 | [security](../research/security.md) | Dennis and Van Horn introduce capability-based authority over ambient identity. |
| [`10.1145/54289.871709`](https://doi.org/10.1145/54289.871709) | SIGOPS OSR 1988 | [security](../research/security.md) | Hardy defines the Confused Deputy flaw that motivates proxy injection and scoped handles. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | OOPSLA 2024 | [security](../research/security.md) | `Cedar` delivers fast, analyzable authorization policies with formal verification hooks. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | arXiv 2025 | [security](../research/security.md) | `CaMeL` separates untrusted data from privileged control flow against prompt injection. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | arXiv 2026 | [security](../research/security.md) | Capability-scoped harness confirms authority cannot rely on prompt strings alone. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | ACM VEE 2020 | [security](../research/security.md) | Firecracker proves lightweight microVM isolation works for short-lived workloads. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`10.1145/362375.362389`](https://doi.org/10.1145/362375.362389) | CACM 1973 | [security](../research/security.md) | Lampson proves perfect confinement faces covert channels; Sharbh logs `BestEffort` and same-UID `ptrace` limits openly instead of claiming unbreakable isolation. |
| [`2606.04425v2`](https://arxiv.org/abs/2606.04425v2) | arXiv 2026 | [security](../research/security.md) | Cross-session stored prompt injections persist in memory; Sharbh tags stored inputs with `TrustRank` and re-checks taint at every sink. |
| [`2603.12277v6`](https://arxiv.org/abs/2603.12277v6) | arXiv 2026 | [security](../research/security.md) | Role confusion defeats prompt-only separation; Sharbh enforces policy strictly outside model decoding. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [specs/sandbox.md](../specs/sandbox.md) · [adr/0007-sandbox.md](../adr/0007-sandbox.md) · [adr/0008-microvm.md](../adr/0008-microvm.md) · [adr/0010-pqc.md](../adr/0010-pqc.md) · [features/security.md](../features/security.md)
