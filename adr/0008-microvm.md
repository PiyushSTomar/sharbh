# ADR-0008: Cross-Platform MicroVM Sandbox Interop

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** 2026-12-20
* **Scope:** Optional out-of-process `Tier1MicroVm` `SandboxProvider` using `microsoft/nvx` (`MIT`, `Interop`) on Windows WHP and Linux KVM.

## Context

Sharbh targets hardware-isolated `Tier1MicroVm` (`EgressEnforcement::Strict`) for untrusted repositories and `DarkFactory` workloads across macOS, Linux, and Windows. Linux uses `Firecracker` (`Apache-2.0`, `Interop`), and macOS 26+ Apple Silicon uses `apple/containerization` (`Apache-2.0`, `Interop`). Windows 10 and Windows 11 currently fall back to `Tier2OsSandbox` Job Objects and AppContainers (`EgressEnforcement::BestEffort`), which cannot enforce full kernel-boundary isolation alone.

The 22-source harvest surfaced `microsoft/nvx` (`MIT`, Rust, built on `OpenVMM`). It runs hardware microVMs on Windows Hypervisor Platform (`WHP`) and Linux (`KVM` and `MSHV`) with layered EROFS root filesystems and snapshot support.

## Decision

Sharbh approves `microsoft/nvx` as an optional out-of-process **`Interop`** backend behind the existing `SandboxProvider` trait inside `srx-sandbox`:

1. **Out-of-process execution only:** `srxd` and `srx-sandbox` never link `nvx` or `OpenVMM` crates directly. This keeps `srxd` under `50 MB` idle RSS and prevents alpha-stage dependency churn inside `Cargo.lock`.
2. **External guest kernel boundary:** `nvx` boots a Linux guest kernel and root filesystem image. Sharbh never bundles `GPL-2.0` Linux guest kernels or OS images inside `MIT` release archives. `srx doctor` discovers or verifies user-provisioned images by SHA-256 and offline `sigstore` manifest.
3. **CoW diff writeback barrier:** Under `Tier1MicroVm`, `srx-sandbox` applies `FsMode::IsolatedCopyWithDiffWriteback`. Guest edits stay inside the VM upper layer until sanitized diff extraction and `VerifyLane::Lane0` checks pass.
4. **Windows AppContainer fallback stays explicit:** Hosts without `WHP` enabled keep `Tier2OsSandbox` (`EgressEnforcement::BestEffort`) and never downgrade silently from requested `Strict` airgap.
5. **Zero new workspace crates:** Integration lives inside existing `srx-sandbox` with zero changes to the `44`-crate roadmap.

## Consequences

### Positive

* Closes the Windows `Tier1MicroVm` `Strict` isolation gap without requiring Docker Desktop or WSL2 daemon setup.
* Preserves `MIT` clean-room licensing inside Sharbh core crates while isolating `GPL-2.0` guest kernels outside release archives.
* Reuses existing `SandboxProvider` trait, `EgressEnforcement` reporting, and `srx doctor` probing across all three OS families.

### Trade-offs and Mitigations

* **`nvx` is early-stage (`0.1.0-alpha`):** Pin tested CLI versions and run conformance tests (`V-25`, `V-29`) behind an opt-in backend flag.
* **No macOS support in `nvx`:** macOS 26+ continues to use `apple/containerization` (`Interop`); older macOS versions keep `Seatbelt` (`BestEffort`) with clear `srx doctor` warnings.
* **Guest image download friction:** Keep default local startup at `Tier2OsSandbox` (`PairXp`), requesting external `nvx` image provisioning only when users enable `Tier1MicroVm` on Windows.

## First-Party Library and Fork Path

If `nvx` stalls or breaks CLI stability, Sharbh invokes `Firecracker` (Linux), `apple/containerization` (macOS 26+), or optional `microsandbox` (`Apache-2.0`, `Interop`). Sharbh may evaluate a feature-gated `--features nvx-vmm` helper binary after `OpenVMM` stabilizes semver and passes `cargo-deny`.

## Future Enhancements

* Add snapshot-warm microVM pools for sub-`250 ms` Windows and Linux `VerifyLane::Lane1` task launch.
* Verify guest kernel, initrd, and EROFS layers against one unified `sigstore` manifest alongside optional `libghostty-vt` and `libonnxruntime` archives.
* Expose host-to-guest VSOCK RPC framing matching `srx-proto` with `Cedar`-enforced mount policies.

## Alternatives Rejected

* **Link `OpenVMM` inside `srxd`:** Breaks the `<50 MB` idle RSS ceiling and imports a large alpha dependency graph.
* **Bundle Linux guest kernels in Sharbh installers:** Violates `AGENTS.md` clean-room `MIT` distribution rules (`GPL-2.0` guest kernel).
* **Require Docker Desktop on Windows:** Violates Sharbh's zero-Docker local-first design rule.
* **Use Windows Filtering Platform (`WFP`) kernel drivers:** Requires admin privileges and breaks unprivileged startup.

## Exit Trigger

Revisit crate-level `Foundation` linkage if `microsoft/nvx` reaches stable `1.0`, passes `cargo-deny`, adds macOS `HVF` parity, and cuts cold-boot overhead below `200 ms`. Remove `nvx` `Interop` if upstream archives or fails security audits.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Decision |
| :--- | :--- | :--- | :--- |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker proves lightweight hardware-isolated microVMs boot fast with minimal memory overhead. |
| [`2512.01295`](https://arxiv.org/abs/2512.01295) | `adopt` | [security](../research/security.md) | Systems security foundations place untrusted workloads inside hardware-enforced boundaries. |

## Cross-References

* [ADR Index](./README.md)
* [Security Research Brief](../research/security.md)
* [`nvx` Dossier](../dossiers/nvx/README.md)
* [`microsandbox` Dossier](../dossiers/microsandbox/README.md)
* [Sandbox Normative Specification](../specs/sandbox.md)
* [Firecracker Dossier](../dossiers/firecracker/README.md)
* [Apple Containerization Dossier](../dossiers/apple-containerization/README.md)
