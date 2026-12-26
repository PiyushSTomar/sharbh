//! Pure-Rust Windows AppContainer and WFP default-deny egress policy builder and validator.

use crate::{JailPlan, SandboxSysError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAX_APPCONTAINER_NAME_BYTES: usize = 64;
const MAX_WFP_PATH_BYTES: usize = 4_096;
const MAX_WFP_PATHS: usize = 128;
const MAX_WFP_RULES: usize = 256;
const MAX_WFP_REASON_BYTES: usize = 256;

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

const REQUIRED_FALLBACK_LAYERS: &[WfpLayer] = &[
    WfpLayer::AleAuthConnectV4,
    WfpLayer::AleAuthConnectV6,
    WfpLayer::AleAuthRecvAcceptV4,
    WfpLayer::AleAuthRecvAcceptV6,
];

/// AppContainer network capability token assigned to a confined Windows child process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AppContainerCapability {
    InternetClient,
    PrivateNetworkClientServer,
    InternetClientServer,
}

/// Windows Filtering Platform (WFP) ALE layer targeted by one egress filter rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WfpLayer {
    AleAuthConnectV4,
    AleAuthConnectV6,
    AleAuthRecvAcceptV4,
    AleAuthRecvAcceptV6,
    AleAuthBindRedirectV4,
    AleAuthBindRedirectV6,
}

/// WFP filter disposition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WfpAction {
    Permit,
    Block,
}

/// Transport protocol matched by one WFP rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WfpProtocol {
    Tcp,
    Udp,
    Any,
}

/// Address scope matched by one WFP rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WfpAddrScope {
    Any,
    LoopbackOnly,
    LoopbackPort(u16),
    NonLoopback,
}

/// One deterministic WFP egress filter rule evaluated by descending `weight`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WfpFilterRule {
    pub layer: WfpLayer,
    pub action: WfpAction,
    pub protocol: WfpProtocol,
    pub scope: WfpAddrScope,
    pub weight: u16,
    pub reason: String,
}

/// Input parameters for Windows AppContainer and WFP egress policy generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowsEgressConfig {
    pub appcontainer_name: String,
    pub worktree_root: String,
    pub read_only_mounts: Vec<String>,
    pub writable_dirs: Vec<String>,
    pub deny_network: bool,
    pub allow_loopback_port: Option<u16>,
    pub allow_loopback_bind: bool,
    pub allow_network_bind: bool,
    pub allow_network_inbound: bool,
    pub allow_udp: bool,
}

/// Validated Windows AppContainer and WFP default-deny egress policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowsEgressPolicy {
    pub appcontainer_name: String,
    pub capabilities: Vec<AppContainerCapability>,
    pub allow_loopback_exemption: bool,
    pub read_only_paths: Vec<String>,
    pub writable_paths: Vec<String>,
    pub rules: Vec<WfpFilterRule>,
}

fn validate_appcontainer_name(name: &str) -> Result<(), SandboxSysError> {
    if name.is_empty()
        || name.len() > MAX_APPCONTAINER_NAME_BYTES
        || name.starts_with('.')
        || name.starts_with('-')
        || name.contains("..")
        || !name
            .bytes()
            .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
    {
        return Err(SandboxSysError::JailFailed(
            "invalid AppContainer profile name".to_owned(),
        ));
    }
    Ok(())
}

fn is_windows_reserved_device_name(seg: &str) -> bool {
    let base = seg.split('.').next().unwrap_or(seg).trim();
    WINDOWS_RESERVED_NAMES.contains(&base.to_ascii_lowercase().as_str())
}

fn validate_windows_acl_path(raw: &str, label: &str) -> Result<String, SandboxSysError> {
    if raw.is_empty()
        || raw.len() > MAX_WFP_PATH_BYTES
        || raw.trim() != raw
        || raw.starts_with("\\\\")
        || raw.starts_with("//")
        || raw
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
        || raw.contains(['*', '?'])
    {
        return Err(SandboxSysError::JailFailed(format!(
            "invalid Windows ACL {label} path"
        )));
    }
    let bytes = raw.as_bytes();
    let has_drive_prefix = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    let rest = if has_drive_prefix { &raw[3..] } else { raw };
    if rest.contains(':') {
        return Err(SandboxSysError::JailFailed(format!(
            "invalid Windows ACL {label} path"
        )));
    }
    for seg in rest.split(['/', '\\']) {
        if seg.is_empty() {
            continue;
        }
        if seg == ".."
            || seg.starts_with(' ')
            || seg.ends_with(' ')
            || seg.ends_with('.')
            || is_windows_reserved_device_name(seg)
        {
            return Err(SandboxSysError::JailFailed(format!(
                "invalid Windows ACL {label} path"
            )));
        }
    }
    Ok(raw.to_owned())
}

fn push_unique_path(target: &mut Vec<String>, path: String) {
    if !target.contains(&path) {
        target.push(path);
    }
}

fn push_rule(
    rules: &mut Vec<WfpFilterRule>,
    layer: WfpLayer,
    action: WfpAction,
    protocol: WfpProtocol,
    scope: WfpAddrScope,
    weight: u16,
    reason: &str,
) {
    rules.push(WfpFilterRule {
        layer,
        action,
        protocol,
        scope,
        weight,
        reason: reason.to_owned(),
    });
}

/// Builds and validates a default-deny Windows AppContainer and WFP egress policy.
pub fn build_windows_egress_policy(
    cfg: &WindowsEgressConfig,
) -> Result<WindowsEgressPolicy, SandboxSysError> {
    validate_appcontainer_name(&cfg.appcontainer_name)?;
    let worktree = validate_windows_acl_path(&cfg.worktree_root, "worktree_root")?;
    if cfg.read_only_mounts.len() > MAX_WFP_PATHS {
        return Err(SandboxSysError::JailFailed(format!(
            "read_only_mounts count {} exceeds {MAX_WFP_PATHS}",
            cfg.read_only_mounts.len()
        )));
    }
    if cfg.writable_dirs.len() > MAX_WFP_PATHS {
        return Err(SandboxSysError::JailFailed(format!(
            "writable_dirs count {} exceeds {MAX_WFP_PATHS}",
            cfg.writable_dirs.len()
        )));
    }
    if cfg.allow_loopback_port == Some(0) {
        return Err(SandboxSysError::JailFailed(
            "allow_loopback_port must be >= 1".to_owned(),
        ));
    }

    let mut read_only_paths = Vec::with_capacity(cfg.read_only_mounts.len() + 1);
    for ro in &cfg.read_only_mounts {
        push_unique_path(
            &mut read_only_paths,
            validate_windows_acl_path(ro, "read_only_mount")?,
        );
    }
    let mut writable_paths = Vec::with_capacity(cfg.writable_dirs.len().max(1));
    if cfg.writable_dirs.is_empty() {
        writable_paths.push(worktree);
    } else {
        push_unique_path(&mut read_only_paths, worktree);
        for rw in &cfg.writable_dirs {
            push_unique_path(
                &mut writable_paths,
                validate_windows_acl_path(rw, "writable_dir")?,
            );
        }
    }

    let mut rules = Vec::new();
    for &layer in REQUIRED_FALLBACK_LAYERS {
        push_rule(
            &mut rules,
            layer,
            WfpAction::Block,
            WfpProtocol::Any,
            WfpAddrScope::Any,
            100,
            "default-deny fallback",
        );
    }

    let mut capabilities = Vec::new();
    let allow_loopback_exemption = cfg.allow_loopback_port.is_some() || cfg.allow_loopback_bind;

    if cfg.deny_network {
        if let Some(port) = cfg.allow_loopback_port {
            for layer in [WfpLayer::AleAuthConnectV4, WfpLayer::AleAuthConnectV6] {
                push_rule(
                    &mut rules,
                    layer,
                    WfpAction::Permit,
                    WfpProtocol::Tcp,
                    WfpAddrScope::LoopbackPort(port),
                    200,
                    "allow pinned loopback proxy port",
                );
            }
        }
        if cfg.allow_loopback_bind {
            for layer in [
                WfpLayer::AleAuthBindRedirectV4,
                WfpLayer::AleAuthBindRedirectV6,
                WfpLayer::AleAuthRecvAcceptV4,
                WfpLayer::AleAuthRecvAcceptV6,
            ] {
                push_rule(
                    &mut rules,
                    layer,
                    WfpAction::Permit,
                    WfpProtocol::Tcp,
                    WfpAddrScope::LoopbackOnly,
                    200,
                    "allow loopback bind and accept",
                );
            }
        }
    } else {
        capabilities.push(AppContainerCapability::InternetClient);
        if cfg.allow_network_bind || cfg.allow_network_inbound {
            capabilities.push(AppContainerCapability::PrivateNetworkClientServer);
        }
        if cfg.allow_network_inbound {
            capabilities.push(AppContainerCapability::InternetClientServer);
        }

        for layer in [WfpLayer::AleAuthConnectV4, WfpLayer::AleAuthConnectV6] {
            push_rule(
                &mut rules,
                layer,
                WfpAction::Permit,
                WfpProtocol::Tcp,
                WfpAddrScope::NonLoopback,
                200,
                "allow outbound TCP",
            );
            if cfg.allow_udp {
                push_rule(
                    &mut rules,
                    layer,
                    WfpAction::Permit,
                    WfpProtocol::Udp,
                    WfpAddrScope::NonLoopback,
                    200,
                    "allow outbound UDP",
                );
            } else {
                push_rule(
                    &mut rules,
                    layer,
                    WfpAction::Block,
                    WfpProtocol::Udp,
                    WfpAddrScope::Any,
                    250,
                    "deny UDP on TCP-only profile",
                );
            }
            push_rule(
                &mut rules,
                layer,
                WfpAction::Block,
                WfpProtocol::Any,
                WfpAddrScope::LoopbackOnly,
                250,
                "block host loopback SSRF",
            );
            if let Some(port) = cfg.allow_loopback_port {
                push_rule(
                    &mut rules,
                    layer,
                    WfpAction::Permit,
                    WfpProtocol::Tcp,
                    WfpAddrScope::LoopbackPort(port),
                    300,
                    "allow pinned loopback proxy port",
                );
            }
        }

        if cfg.allow_network_bind {
            for layer in [
                WfpLayer::AleAuthBindRedirectV4,
                WfpLayer::AleAuthBindRedirectV6,
            ] {
                push_rule(
                    &mut rules,
                    layer,
                    WfpAction::Permit,
                    WfpProtocol::Tcp,
                    WfpAddrScope::NonLoopback,
                    200,
                    "allow TCP bind",
                );
                if cfg.allow_udp {
                    push_rule(
                        &mut rules,
                        layer,
                        WfpAction::Permit,
                        WfpProtocol::Udp,
                        WfpAddrScope::NonLoopback,
                        200,
                        "allow UDP bind",
                    );
                }
            }
        }
        if cfg.allow_network_inbound {
            for layer in [WfpLayer::AleAuthRecvAcceptV4, WfpLayer::AleAuthRecvAcceptV6] {
                push_rule(
                    &mut rules,
                    layer,
                    WfpAction::Permit,
                    WfpProtocol::Tcp,
                    WfpAddrScope::NonLoopback,
                    200,
                    "allow inbound TCP",
                );
                if cfg.allow_udp {
                    push_rule(
                        &mut rules,
                        layer,
                        WfpAction::Permit,
                        WfpProtocol::Udp,
                        WfpAddrScope::NonLoopback,
                        200,
                        "allow inbound UDP",
                    );
                }
            }
        }
        if cfg.allow_loopback_bind {
            for layer in [
                WfpLayer::AleAuthBindRedirectV4,
                WfpLayer::AleAuthBindRedirectV6,
                WfpLayer::AleAuthRecvAcceptV4,
                WfpLayer::AleAuthRecvAcceptV6,
            ] {
                push_rule(
                    &mut rules,
                    layer,
                    WfpAction::Permit,
                    WfpProtocol::Tcp,
                    WfpAddrScope::LoopbackOnly,
                    300,
                    "allow loopback bind and accept",
                );
            }
        }
    }

    let policy = WindowsEgressPolicy {
        appcontainer_name: cfg.appcontainer_name.clone(),
        capabilities,
        allow_loopback_exemption,
        read_only_paths,
        writable_paths,
        rules,
    };
    validate_windows_egress_policy(&policy)?;
    Ok(policy)
}

/// Builds a validated Windows AppContainer and WFP egress policy from a [`JailPlan`].
pub fn build_windows_egress_policy_from_plan(
    plan: &JailPlan,
    appcontainer_name: &str,
) -> Result<WindowsEgressPolicy, SandboxSysError> {
    let cfg = WindowsEgressConfig {
        appcontainer_name: appcontainer_name.to_owned(),
        worktree_root: plan.worktree_root.clone(),
        read_only_mounts: plan.read_only_mounts.clone(),
        writable_dirs: plan.writable_dirs.clone(),
        deny_network: plan.deny_network,
        allow_loopback_port: plan.allow_loopback_port,
        allow_loopback_bind: plan.allow_loopback_bind,
        allow_network_bind: plan.allow_network_bind,
        allow_network_inbound: plan.allow_network_inbound,
        allow_udp: plan.allow_udp,
    };
    build_windows_egress_policy(&cfg)
}

/// Verifies fail-closed invariants on a [`WindowsEgressPolicy`].
pub fn validate_windows_egress_policy(policy: &WindowsEgressPolicy) -> Result<(), SandboxSysError> {
    validate_appcontainer_name(&policy.appcontainer_name)?;
    if policy.read_only_paths.len() > MAX_WFP_PATHS + 1 {
        return Err(SandboxSysError::JailFailed(
            "read_only_paths exceeds maximum count".to_owned(),
        ));
    }
    if policy.writable_paths.len() > MAX_WFP_PATHS {
        return Err(SandboxSysError::JailFailed(
            "writable_paths exceeds maximum count".to_owned(),
        ));
    }
    if policy.rules.len() > MAX_WFP_RULES {
        return Err(SandboxSysError::JailFailed(
            "WFP rule count exceeds maximum".to_owned(),
        ));
    }
    for path in &policy.read_only_paths {
        validate_windows_acl_path(path, "read_only_path")?;
    }
    for path in &policy.writable_paths {
        validate_windows_acl_path(path, "writable_path")?;
    }

    for &layer in REQUIRED_FALLBACK_LAYERS {
        let has_fallback = policy.rules.iter().any(|r| {
            r.layer == layer
                && r.action == WfpAction::Block
                && r.protocol == WfpProtocol::Any
                && r.scope == WfpAddrScope::Any
        });
        if !has_fallback {
            return Err(SandboxSysError::JailFailed(format!(
                "missing default-deny fallback block rule for layer {layer:?}"
            )));
        }
    }

    let mut seen: BTreeMap<(WfpLayer, WfpProtocol, WfpAddrScope, u16), WfpAction> = BTreeMap::new();
    for rule in &policy.rules {
        if rule.weight == 0 {
            return Err(SandboxSysError::JailFailed(
                "WFP rule weight must be >= 1".to_owned(),
            ));
        }
        if rule.reason.is_empty()
            || rule.reason.len() > MAX_WFP_REASON_BYTES
            || rule
                .reason
                .chars()
                .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
        {
            return Err(SandboxSysError::JailFailed(
                "invalid WFP rule reason".to_owned(),
            ));
        }
        if rule.scope == WfpAddrScope::LoopbackPort(0) {
            return Err(SandboxSysError::JailFailed(
                "WFP rule must not target loopback port 0".to_owned(),
            ));
        }
        let key = (rule.layer, rule.protocol, rule.scope, rule.weight);
        if let Some(prev) = seen.insert(key, rule.action)
            && prev != rule.action
        {
            return Err(SandboxSysError::JailFailed(format!(
                "conflicting WFP rule actions on {key:?}"
            )));
        }
        if rule.action == WfpAction::Permit {
            if rule.scope == WfpAddrScope::Any {
                return Err(SandboxSysError::JailFailed(
                    "WFP Permit rule must not use WfpAddrScope::Any".to_owned(),
                ));
            }
            if matches!(
                rule.scope,
                WfpAddrScope::LoopbackOnly | WfpAddrScope::LoopbackPort(_)
            ) && !policy.allow_loopback_exemption
            {
                return Err(SandboxSysError::JailFailed(
                    "loopback permit rule requires allow_loopback_exemption".to_owned(),
                ));
            }
            if rule.scope == WfpAddrScope::NonLoopback {
                if !policy
                    .capabilities
                    .contains(&AppContainerCapability::InternetClient)
                {
                    return Err(SandboxSysError::JailFailed(
                        "non-loopback permit rule requires InternetClient capability".to_owned(),
                    ));
                }
                if matches!(
                    rule.layer,
                    WfpLayer::AleAuthBindRedirectV4 | WfpLayer::AleAuthBindRedirectV6
                ) && !policy
                    .capabilities
                    .contains(&AppContainerCapability::PrivateNetworkClientServer)
                {
                    return Err(SandboxSysError::JailFailed(
                        "non-loopback bind permit rule requires PrivateNetworkClientServer capability"
                            .to_owned(),
                    ));
                }
                if matches!(
                    rule.layer,
                    WfpLayer::AleAuthRecvAcceptV4 | WfpLayer::AleAuthRecvAcceptV6
                ) && !policy
                    .capabilities
                    .contains(&AppContainerCapability::InternetClientServer)
                {
                    return Err(SandboxSysError::JailFailed(
                        "non-loopback inbound permit rule requires InternetClientServer capability"
                            .to_owned(),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Renders a deterministic plain-text audit summary for a [`WindowsEgressPolicy`].
pub fn render_wfp_audit_summary(policy: &WindowsEgressPolicy) -> String {
    let mut lines = Vec::with_capacity(policy.rules.len() + 6);
    lines.push(format!("appcontainer={}", policy.appcontainer_name));
    let caps: Vec<String> = policy
        .capabilities
        .iter()
        .map(|c| format!("{c:?}"))
        .collect();
    lines.push(format!("capabilities={}", caps.join(",")));
    lines.push(format!(
        "loopback_exemption={}",
        policy.allow_loopback_exemption
    ));
    lines.push(format!(
        "read_only_paths={}",
        policy.read_only_paths.join(",")
    ));
    lines.push(format!(
        "writable_paths={}",
        policy.writable_paths.join(",")
    ));
    for rule in &policy.rules {
        lines.push(format!(
            "rule layer={:?} action={:?} protocol={:?} scope={:?} weight={} reason={}",
            rule.layer, rule.action, rule.protocol, rule.scope, rule.weight, rule.reason
        ));
    }
    lines.join("\n")
}
