#![deny(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Audited OS confinement, capability probe, and `pre_exec` leaf crate for `srx-sandbox`.

mod env;
mod memory;
#[cfg(feature = "pqc-compsig")]
pub mod pqc;
mod probe;
mod process;
#[cfg(feature = "proximity-os")]
pub mod proximity;
mod sbpl;
mod wfp;

pub use env::{is_blocked_env_key, scrub_child_env};
pub use memory::{
    MappedWeightFile, apply_nocache_hint, available_memory_bytes, current_euid,
    flush_and_drop_page_cache, listener_pid_for_port, proc_pidpath, total_memory_bytes,
};
pub use probe::{
    HostRadioProbe, HostSandboxProbe, has_active_network_route_or_iface, probe_host_radio_advisory,
    probe_host_sandbox,
};
#[cfg(target_os = "linux")]
pub use probe::{has_active_non_loopback_iface, has_default_ipv4_route, has_default_ipv6_route};
#[cfg(all(target_os = "linux", feature = "jail"))]
pub use process::apply_linux_jail_in_current_process;
pub use process::{
    ChildProcessHandle, JailPlan, spawn_confined_process, terminate_process_group,
    validate_windows_batch_args,
};
pub use sbpl::{SbplConfig, generate_sbpl_profile};
pub use wfp::{
    AppContainerCapability, WfpAction, WfpAddrScope, WfpFilterRule, WfpLayer, WfpProtocol,
    WindowsEgressConfig, WindowsEgressPolicy, build_windows_egress_policy,
    build_windows_egress_policy_from_plan, render_wfp_audit_summary,
    validate_windows_egress_policy,
};

/// Returns `true` for Unicode BiDi overrides and invisible format/separator/tag characters.
pub(crate) const fn is_bidi_or_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{061C}'
            | '\u{200E}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{00AD}'
            | '\u{034F}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200D}'
            | '\u{2028}'..='\u{2029}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

/// Error returned by `srx-sandbox-sys` confinement primitives.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SandboxSysError {
    #[error("sandbox command list is empty")]
    EmptyCommand,
    #[error("unsafe Windows batch argument rejected: {0}")]
    UnsafeBatchArgument(String),
    #[error("confined process spawn failed: {0}")]
    SpawnFailed(String),
    #[error("Linux jail setup failed: {0}")]
    JailFailed(String),
    #[error("platform capability unavailable: {0}")]
    Unsupported(String),
}
