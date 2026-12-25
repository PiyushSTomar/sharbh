//! Local `SandboxProvider` facade and `srx doctor` probe runner.

use crate::broker::is_bidi_or_invisible_control;
use crate::{
    BlockExplainCard, DoctorReport, EgressEnforcement, FsMode, LatencyClass, SandboxCapabilities,
    SandboxError, SandboxHandle, SandboxProvider, SandboxSpec,
};
use srx_proto::{EgressTier, SandboxTier};
use srx_sandbox_sys::{
    ChildProcessHandle, HostSandboxProbe, JailPlan, probe_host_sandbox, spawn_confined_process,
    terminate_process_group,
};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

/// Minimum `Argon2id` memory cost in KiB (`64 MiB`).
pub const MIN_KDF_MEMORY_KIB: u32 = 65_536;

/// Maximum concurrent active sandbox child handles tracked by [`LocalSandboxProvider`].
pub const MAX_SANDBOX_HANDLES: usize = 256;

/// Local OS confinement provider backed by `srx-sandbox-sys`.
pub struct LocalSandboxProvider {
    probe: HostSandboxProbe,
    strict_airgap_required: bool,
    handles: Mutex<BTreeMap<String, ChildProcessHandle>>,
}

impl Default for LocalSandboxProvider {
    fn default() -> Self {
        Self::new(false)
    }
}

impl LocalSandboxProvider {
    /// Creates a provider using live host OS probes.
    pub fn new(strict_airgap_required: bool) -> Self {
        Self {
            probe: probe_host_sandbox(),
            strict_airgap_required,
            handles: Mutex::new(BTreeMap::new()),
        }
    }

    /// Creates a provider from an explicit probe snapshot (useful for fault-injection tests).
    pub fn from_probe(probe: HostSandboxProbe, strict_airgap_required: bool) -> Self {
        Self {
            probe,
            strict_airgap_required,
            handles: Mutex::new(BTreeMap::new()),
        }
    }

    /// Builds a three-line `BlockExplainCard` for sandbox or policy denials.
    pub fn explain_block(summary: &str, reason: &str, remediation: &str) -> BlockExplainCard {
        BlockExplainCard {
            summary: summary.to_owned(),
            reason: reason.to_owned(),
            remediation: remediation.to_owned(),
        }
    }

    /// Waits for a spawned child process and returns its exit code.
    pub fn wait_child(&self, handle: &SandboxHandle) -> Result<i32, SandboxError> {
        let mut child = {
            let mut guard = self
                .handles
                .lock()
                .map_err(|_| SandboxError::HelperSpawnFailed("handle map lock poisoned".into()))?;
            guard.remove(&handle.instance_id)
        };
        if let Some(ref mut proc_handle) = child {
            proc_handle
                .wait()
                .map_err(|e| SandboxError::HelperSpawnFailed(e.to_string()))
        } else {
            Err(SandboxError::HelperSpawnFailed(format!(
                "unknown sandbox handle: {}",
                handle.instance_id
            )))
        }
    }

    /// Runs non-destructive host diagnostics for `srx doctor`.
    pub fn doctor_report(&self) -> DoctorReport {
        let caps = self.probe_capabilities();
        let mut notes = self.probe.notes.clone();
        let wasm_bin = locate_srx_wasm_bin();
        let ptc_wasm_available = wasm_bin.is_some();
        let ptc_self_test_ok = wasm_bin.is_some_and(|bin| {
            std::process::Command::new(bin)
                .arg("--self-test")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        });
        let ptc_jail_plan_ok = self.probe.has_seatbelt
            || self.probe.landlock_abi.is_some()
            || self.probe.has_bwrap
            || self.probe.windows_job_objects;
        if !ptc_wasm_available {
            notes
                .push("srx-wasm binary not found; PTC execute_code degrades to ptc=off".to_owned());
        } else if !ptc_self_test_ok {
            notes.push("srx-wasm --self-test failed".to_owned());
        }
        DoctorReport {
            os: self.probe.os.clone(),
            arch: self.probe.arch.clone(),
            kernel_version: self.probe.kernel_version.clone(),
            backend_id: caps.backend_id,
            recommended_tier: caps.tier,
            egress_enforcement: caps.egress_enforcement,
            can_enforce_airgap_alone: caps.can_enforce_airgap_alone,
            same_uid_ptrace_isolated: caps.same_uid_ptrace_isolated,
            has_kvm: self.probe.has_kvm,
            landlock_abi: self.probe.landlock_abi,
            has_bwrap: self.probe.has_bwrap,
            has_seatbelt: self.probe.has_seatbelt,
            has_apple_container: self.probe.has_apple_container,
            windows_job_objects: self.probe.windows_job_objects,
            cedar_schema_valid: srx_policy::CedarPolicyEngine::new([0u8; 32]).is_ok(),
            kdf_min_memory_kib: MIN_KDF_MEMORY_KIB,
            ptc_wasm_available,
            ptc_self_test_ok,
            ptc_jail_plan_ok,
            notes,
        }
    }
}

fn locate_srx_wasm_bin() -> Option<std::path::PathBuf> {
    let exe_name = if cfg!(windows) {
        "srx-wasm.exe"
    } else {
        "srx-wasm"
    };
    if let Ok(cur) = std::env::current_exe()
        && let Some(dir) = cur.parent()
    {
        let sibling = dir.join(exe_name);
        if sibling.is_file() {
            return Some(sibling);
        }
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(exe_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

impl SandboxProvider for LocalSandboxProvider {
    fn probe_capabilities(&self) -> SandboxCapabilities {
        let (backend_id, tier, egress_enforcement, fs_mode, max_latency_class) =
            if self.probe.has_kvm {
                (
                    "linux-kvm-tier1".to_owned(),
                    SandboxTier::Tier1MicroVm,
                    EgressEnforcement::Strict,
                    FsMode::IsolatedCopyWithDiffWriteback,
                    LatencyClass::MicroVmBoot,
                )
            } else if self.probe.has_apple_container {
                (
                    "macos-containerization".to_owned(),
                    SandboxTier::Tier1MicroVm,
                    EgressEnforcement::Strict,
                    FsMode::IsolatedCopyWithDiffWriteback,
                    LatencyClass::MicroVmBoot,
                )
            } else if self.probe.landlock_abi.is_some_and(|v| v >= 4) || self.probe.has_bwrap {
                (
                    "linux-landlock-seccomp".to_owned(),
                    SandboxTier::Tier2OsSandbox,
                    EgressEnforcement::Strict,
                    FsMode::ImmutableRootRwWorktree,
                    LatencyClass::TenToHundredMs,
                )
            } else if self.probe.landlock_abi.is_some() {
                (
                    "linux-landlock-legacy".to_owned(),
                    SandboxTier::Tier2OsSandbox,
                    EgressEnforcement::BestEffort,
                    FsMode::ImmutableRootRwWorktree,
                    LatencyClass::TenToHundredMs,
                )
            } else if self.probe.has_seatbelt {
                (
                    "macos-seatbelt".to_owned(),
                    SandboxTier::Tier2OsSandbox,
                    EgressEnforcement::BestEffort,
                    FsMode::ImmutableRootRwWorktree,
                    LatencyClass::TenToHundredMs,
                )
            } else if self.probe.windows_job_objects {
                (
                    "windows-job-object".to_owned(),
                    SandboxTier::Tier2OsSandbox,
                    EgressEnforcement::BestEffort,
                    FsMode::ImmutableRootRwWorktree,
                    LatencyClass::TenToHundredMs,
                )
            } else {
                (
                    "worktree-only".to_owned(),
                    SandboxTier::Tier3WorktreeOnly,
                    EgressEnforcement::None,
                    FsMode::WorktreeOnly,
                    LatencyClass::SubMillisecond,
                )
            };

        SandboxCapabilities {
            backend_id,
            tier,
            target_os_arch: format!("{}-{}", self.probe.os, self.probe.arch),
            supports_suspend_resume: false,
            egress_enforcement,
            fs_mode,
            max_latency_class,
            can_enforce_airgap_alone: self.probe.can_enforce_airgap_alone,
            same_uid_ptrace_isolated: self.probe.same_uid_ptrace_isolated,
        }
    }

    fn spawn(&self, spec: &SandboxSpec) -> Result<SandboxHandle, SandboxError> {
        if spec.command.is_empty() || spec.command[0].is_empty() {
            return Err(SandboxError::PolicyDenied(
                "sandbox command must be non-empty".to_owned(),
            ));
        }
        if spec.worktree_root.is_empty()
            || spec.worktree_root.chars().any(is_bidi_or_invisible_control)
        {
            return Err(SandboxError::PolicyDenied(
                "invalid sandbox worktree_root path".to_owned(),
            ));
        }
        for mount in &spec.read_only_mounts {
            if mount.is_empty() || mount.chars().any(is_bidi_or_invisible_control) {
                return Err(SandboxError::PolicyDenied(
                    "invalid sandbox read_only_mount path".to_owned(),
                ));
            }
        }
        let allow_loopback_port = match spec.proxy_listen_addr.as_deref() {
            Some(raw) => {
                let addr =
                    raw.parse::<std::net::SocketAddr>()
                        .map_err(|_| SandboxError::SsrfBlocked {
                            target_ip: raw.to_owned(),
                            rule: "proxy_listen_must_be_loopback".to_owned(),
                        })?;
                if !addr.ip().is_loopback() || addr.port() == 0 {
                    return Err(SandboxError::SsrfBlocked {
                        target_ip: raw.to_owned(),
                        rule: "proxy_listen_must_be_loopback".to_owned(),
                    });
                }
                Some(addr.port())
            }
            None => None,
        };
        {
            let guard = self
                .handles
                .lock()
                .map_err(|_| SandboxError::HelperSpawnFailed("handle map lock poisoned".into()))?;
            if guard.len() >= MAX_SANDBOX_HANDLES {
                return Err(SandboxError::PolicyDenied(format!(
                    "sandbox handle cap ({MAX_SANDBOX_HANDLES}) reached"
                )));
            }
        }

        let caps = self.probe_capabilities();
        if spec.requested_tier == SandboxTier::Tier1MicroVm {
            return Err(SandboxError::PlatformMismatch {
                required: "Tier1MicroVm".to_owned(),
                actual: "local-process".to_owned(),
            });
        }
        if spec.egress_tier == EgressTier::AirgapLocal
            && self.strict_airgap_required
            && !caps.can_enforce_airgap_alone
        {
            return Err(SandboxError::InsufficientAirgap {
                backend: caps.backend_id,
                reason: "Host backend cannot enforce strict AirgapLocal alone.".to_owned(),
            });
        }
        if spec.requested_tier == SandboxTier::Tier2OsSandbox
            && self.probe.os == "macos"
            && !self.probe.has_seatbelt
            && !self.probe.has_apple_container
        {
            return Err(SandboxError::SeatbeltUnavailable);
        }

        let mut ro_mounts = spec.read_only_mounts.clone();
        let plan_dir = Path::new(&spec.worktree_root)
            .join("plan")
            .to_string_lossy()
            .into_owned();
        if !ro_mounts.contains(&plan_dir) {
            ro_mounts.push(plan_dir);
        }

        let plan = JailPlan {
            worktree_root: spec.worktree_root.clone(),
            read_only_mounts: ro_mounts,
            writable_dirs: spec.writable_dirs.clone(),
            command: spec.command.clone(),
            clean_env: spec.clean_env.clone(),
            deny_network: spec.egress_tier == EgressTier::AirgapLocal,
            allow_loopback_port,
            allow_loopback_bind: false,
            allow_network_bind: false,
            allow_network_inbound: false,
            allow_udp: false,
            allow_unix_socket_dir: spec.allow_unix_socket_dir.clone(),
            allow_metal: false,
            metal_cache_dir: None,
            restrict_socket_umask: false,
            stdio_piped: false,
            use_seatbelt_if_available: spec.requested_tier != SandboxTier::Tier3WorktreeOnly,
            inherit_handles: spec.inherit_handles.clone(),
        };

        let child = spawn_confined_process(&plan)
            .map_err(|e| SandboxError::HelperSpawnFailed(e.to_string()))?;
        let instance_id = format!("sbx-{}", child.pid);
        let has_os_sandbox = self.probe.landlock_abi.is_some()
            || self.probe.has_bwrap
            || self.probe.has_seatbelt
            || self.probe.windows_job_objects;
        // `spawn_confined_process` never launches a microVM; cap reported `tier_used` fail-closed.
        let downgraded_from_tier1 = caps.tier == SandboxTier::Tier1MicroVm;
        let actual_tier = if spec.requested_tier == SandboxTier::Tier3WorktreeOnly {
            SandboxTier::Tier3WorktreeOnly
        } else if downgraded_from_tier1 {
            if has_os_sandbox {
                SandboxTier::Tier2OsSandbox
            } else {
                SandboxTier::Tier3WorktreeOnly
            }
        } else {
            caps.tier
        };
        let residual_risk_note = if actual_tier == SandboxTier::Tier3WorktreeOnly
            || caps.egress_enforcement != EgressEnforcement::Strict
            || downgraded_from_tier1
        {
            let suffix = if downgraded_from_tier1 {
                "; microvm_backend=unavailable"
            } else {
                ""
            };
            Some(format!(
                "egress_enforcement={:?}; same_uid_ptrace_isolated={}{suffix}",
                caps.egress_enforcement, caps.same_uid_ptrace_isolated
            ))
        } else {
            None
        };

        let mut guard = self
            .handles
            .lock()
            .map_err(|_| SandboxError::HelperSpawnFailed("handle map lock poisoned".into()))?;
        guard.insert(instance_id.clone(), child);

        Ok(SandboxHandle {
            instance_id,
            tier_used: actual_tier,
            residual_risk_note,
        })
    }

    fn suspend(&self, _handle: &SandboxHandle) -> Result<(), SandboxError> {
        Err(SandboxError::PlatformMismatch {
            required: "Tier1MicroVm".to_owned(),
            actual: "local-process".to_owned(),
        })
    }

    fn resume(&self, _handle: &SandboxHandle) -> Result<(), SandboxError> {
        Err(SandboxError::PlatformMismatch {
            required: "Tier1MicroVm".to_owned(),
            actual: "local-process".to_owned(),
        })
    }

    fn terminate_tree(&self, handle: &SandboxHandle) -> Result<(), SandboxError> {
        self.terminate_tree_with_grace(handle, Duration::from_millis(200))
    }
}

impl LocalSandboxProvider {
    /// Terminates a spawned process tree with an explicit `SIGTERM` grace duration.
    pub fn terminate_tree_with_grace(
        &self,
        handle: &SandboxHandle,
        grace: Duration,
    ) -> Result<(), SandboxError> {
        let mut child = {
            let mut guard = self
                .handles
                .lock()
                .map_err(|_| SandboxError::HelperSpawnFailed("handle map lock poisoned".into()))?;
            guard.remove(&handle.instance_id)
        };
        if let Some(ref mut proc_handle) = child {
            terminate_process_group(proc_handle, grace)
                .map_err(|e| SandboxError::HelperSpawnFailed(e.to_string()))?;
        }
        Ok(())
    }
}

/// Convenience helper for `srx doctor` and `srxd`.
pub fn run_doctor_probes() -> DoctorReport {
    LocalSandboxProvider::default().doctor_report()
}
