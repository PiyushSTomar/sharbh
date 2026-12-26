//! Hardened `K8sJobTarget` manifest generator and pre-dispatch guard (`FF-114`, `CMP-14`).

use crate::cache::{CachePartitionKey, TenantId};
use crate::fsm::ClusterOfflineFsm;
use crate::spiffe::SpiffePinRegistry;
use crate::types::HoldReason;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use srx_proto::{PlatformTag, TrustRank};

/// Hard maximum `activeDeadlineSeconds` allowed on any cluster job (`1 h`).
pub const MAX_JOB_DEADLINE_SECONDS: u32 = 3_600;
/// Allowed Kubernetes `runtimeClassName` values for WASI plugin burst execution (`FF-172`).
pub const ALLOWED_WASI_RUNTIME_CLASSES: &[&str] = &["wasmtime", "wasmcloud", "spin"];
/// Hard maximum fuel budget permitted for one remote WASI plugin burst job.
pub const MAX_WASI_BURST_FUEL_BUDGET: u64 = 100_000_000;
/// Hard maximum linear memory permitted for one remote WASI plugin burst job (`128 MiB`).
pub const MAX_WASI_BURST_MEMORY_BYTES: u64 = 128 * 1024 * 1024;

/// Input specification validated by [`K8sJobTarget::prepare_wasi_plugin_burst`] (`FF-172`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WasiPluginBurstSpec {
    pub job: K8sJobSpec,
    pub plugin_id: String,
    pub wit_world: String,
    pub max_fuel_budget: u64,
    pub max_linear_memory_bytes: u64,
}

/// Input specification validated by [`K8sJobTarget::prepare_dispatch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct K8sJobSpec {
    pub job_name: String,
    pub namespace: String,
    /// Must carry a pinned `@sha256:<64-hex>` digest (mutable tags rejected).
    pub image: String,
    pub runtime_class: String,
    pub active_deadline_seconds: u32,
    pub tenant: TenantId,
    pub trust_rank: TrustRank,
    pub cache_key: String,
    pub platform: PlatformTag,
    pub requires_macos_xcode: bool,
    pub peer_spiffe_id: String,
    pub peer_svid_digest: [u8; 32],
    pub cpu_limit: String,
    pub memory_limit: String,
}

/// Hardened Kubernetes Job + default-deny `NetworkPolicy` + `ResourceQuota` output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardenedK8sManifest {
    pub job_json: Value,
    pub network_policy_json: Value,
    pub resource_quota_json: Value,
    pub cache_namespace: String,
}

fn validate_dns_label(label: &str, name: &str) -> Result<(), HoldReason> {
    if label.is_empty()
        || label.len() > 63
        || label.starts_with('-')
        || label.ends_with('-')
        || !label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid DNS label for {name}: '{label}'"
        )));
    }
    Ok(())
}

const MAX_IMAGE_BYTES: usize = 512;
const MAX_IMAGE_REPO_BYTES: usize = 256;
const MAX_QUANTITY_BYTES: usize = 32;
const VALID_QUANTITY_SUFFIXES: &[&str] = &[
    "", "m", "k", "M", "G", "T", "P", "E", "Ki", "Mi", "Gi", "Ti", "Pi", "Ei",
];

fn validate_registry_host(authority: &str) -> bool {
    let host = match authority.split_once(':') {
        Some((h, port_str)) => {
            if port_str.is_empty()
                || port_str.starts_with('0')
                || port_str.contains(':')
                || !port_str.bytes().all(|b| b.is_ascii_digit())
            {
                return false;
            }
            let Ok(port) = port_str.parse::<u16>() else {
                return false;
            };
            if port == 0 {
                return false;
            }
            h
        }
        None => authority,
    };
    if host.is_empty()
        || host.len() > 253
        || host.starts_with('.')
        || host.ends_with('.')
        || host.starts_with('-')
        || host.ends_with('-')
        || host.contains("..")
        || !host
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
    {
        return false;
    }
    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        return !ip.is_unspecified();
    }
    let labels: Vec<&str> = host.split('.').collect();
    if labels
        .last()
        .is_some_and(|tld| !tld.is_empty() && tld.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    labels.iter().all(|label| {
        (1..=63).contains(&label.len()) && !label.starts_with('-') && !label.ends_with('-')
    })
}

fn validate_repo_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg != "."
        && seg != ".."
        && !seg.starts_with('.')
        && !seg.ends_with('.')
        && !seg.starts_with('-')
        && !seg.ends_with('-')
        && !seg.starts_with('_')
        && !seg.ends_with('_')
        && !seg.contains(':')
        && seg.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
        })
}

fn validate_pinned_image(image: &str) -> Result<(), HoldReason> {
    if image.len() > MAX_IMAGE_BYTES
        || image
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '?' | '#' | '\\'))
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid image string: '{image}'"
        )));
    }
    let Some((repo, digest)) = image.split_once("@sha256:") else {
        return Err(HoldReason::InvalidJobSpec(format!(
            "image must be pinned with @sha256:<64-hex>: '{image}'"
        )));
    };
    if repo.is_empty()
        || repo.len() > MAX_IMAGE_REPO_BYTES
        || repo.contains('@')
        || repo.starts_with('/')
        || repo.ends_with('/')
        || repo.starts_with(':')
        || repo.ends_with(':')
        || repo.contains("::")
        || repo.contains("//")
        || repo.contains("..")
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid image repository in '{image}'"
        )));
    }
    let segments: Vec<&str> = repo.split('/').collect();
    let has_registry = segments.len() > 1
        && (segments[0].contains('.') || segments[0].contains(':') || segments[0] == "localhost");
    let path_segments = if has_registry {
        if !validate_registry_host(segments[0]) {
            return Err(HoldReason::InvalidJobSpec(format!(
                "invalid image registry host in '{image}'"
            )));
        }
        &segments[1..]
    } else {
        segments.as_slice()
    };
    if path_segments.is_empty() || !path_segments.iter().all(|seg| validate_repo_segment(seg)) {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid image repository path in '{image}'"
        )));
    }
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        || digest.bytes().all(|b| b == b'0')
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid sha256 image digest in '{image}'"
        )));
    }
    Ok(())
}

fn validate_k8s_quantity(raw: &str, name: &str) -> Result<(), HoldReason> {
    if raw.is_empty()
        || raw.len() > MAX_QUANTITY_BYTES
        || raw.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid K8s quantity for {name}: '{raw}'"
        )));
    }
    let num_end = raw
        .bytes()
        .take_while(|b| b.is_ascii_digit() || *b == b'.')
        .count();
    let num = &raw[..num_end];
    let suffix = &raw[num_end..];
    let (int_part, frac_opt) = match num.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (num, None),
    };
    if num.is_empty()
        || num == "."
        || num.starts_with('.')
        || num.ends_with('.')
        || num.bytes().filter(|b| *b == b'.').count() > 1
        || int_part.is_empty()
        || int_part.len() > 12
        || (int_part.len() > 1 && int_part.starts_with('0'))
        || frac_opt.is_some_and(|f| f.len() > 6)
        || !num.bytes().any(|b| matches!(b, b'1'..=b'9'))
        || !VALID_QUANTITY_SUFFIXES.contains(&suffix)
    {
        return Err(HoldReason::InvalidJobSpec(format!(
            "invalid K8s quantity for {name}: '{raw}'"
        )));
    }
    Ok(())
}

/// Hardened single-target Kubernetes scheduler (`specs/compute.md` §5.1).
#[derive(Debug, Clone)]
pub struct K8sJobTarget {
    spiffe_pins: SpiffePinRegistry,
}

impl K8sJobTarget {
    pub fn new(spiffe_pins: SpiffePinRegistry) -> Self {
        Self { spiffe_pins }
    }

    /// Validates offline FSM, platform compatibility, exact SPIFFE identity, image pin,
    /// and tenant cache partition before emitting a hardened Kubernetes Job manifest.
    pub fn prepare_dispatch(
        &self,
        fsm: &mut ClusterOfflineFsm,
        network_up: bool,
        user_opt_in: bool,
        spec: &K8sJobSpec,
    ) -> Result<HardenedK8sManifest, (i32, HoldReason)> {
        fsm.request_remote_burst(network_up, user_opt_in)?;

        // Enforce strict Linux amd64/arm64 allowlist for K8s pods (`CMP-14`).
        let is_linux = spec.platform.os.eq_ignore_ascii_case("linux");
        let is_supported_arch = matches!(spec.platform.arch.as_str(), "amd64" | "arm64");
        if spec.requires_macos_xcode || !is_linux || !is_supported_arch {
            return Err((
                75,
                HoldReason::PlatformUnavailable(format!(
                    "unsupported K8s pod platform '{}/{}' (requires linux/amd64 or linux/arm64)",
                    spec.platform.os, spec.platform.arch
                )),
            ));
        }

        // Exact SPIFFE ID pinning MUST pass BEFORE any job manifest is dispatched.
        let verified_spiffe = self
            .spiffe_pins
            .verify_exact(&spec.peer_spiffe_id, &spec.peer_svid_digest)
            .map_err(|r| (75, r))?;

        validate_dns_label(&spec.job_name, "job_name").map_err(|r| (75, r))?;
        validate_dns_label(&spec.namespace, "namespace").map_err(|r| (75, r))?;
        if matches!(
            spec.namespace.as_str(),
            "kube-system" | "kube-public" | "kube-node-lease"
        ) {
            return Err((
                75,
                HoldReason::InvalidJobSpec(format!(
                    "disallowed system namespace '{}'",
                    spec.namespace
                )),
            ));
        }
        validate_pinned_image(&spec.image).map_err(|r| (75, r))?;
        validate_dns_label(&spec.runtime_class, "runtime_class").map_err(|r| (75, r))?;
        validate_k8s_quantity(&spec.cpu_limit, "cpu_limit").map_err(|r| (75, r))?;
        validate_k8s_quantity(&spec.memory_limit, "memory_limit").map_err(|r| (75, r))?;
        if spec.active_deadline_seconds == 0
            || spec.active_deadline_seconds > MAX_JOB_DEADLINE_SECONDS
        {
            return Err((
                75,
                HoldReason::InvalidJobSpec(format!(
                    "active_deadline_seconds must be within 1..={MAX_JOB_DEADLINE_SECONDS}"
                )),
            ));
        }

        let _ = TenantId::parse(spec.tenant.as_str()).map_err(|r| (75, r))?;
        let netpol_name = format!("{}-default-deny", spec.job_name);
        validate_dns_label(&netpol_name, "network_policy_name").map_err(|r| (75, r))?;
        let quota_name = format!("{}-quota", spec.tenant.as_str());
        validate_dns_label(&quota_name, "resource_quota_name").map_err(|r| (75, r))?;

        let partition =
            CachePartitionKey::new(spec.tenant.clone(), spec.trust_rank, &spec.cache_key)
                .map_err(|r| (75, r))?;
        let cache_namespace = partition.namespace_path();

        let job_json = json!({
            "apiVersion": "batch/v1",
            "kind": "Job",
            "metadata": {
                "name": spec.job_name,
                "namespace": spec.namespace,
                "labels": {
                    "sharbh.dev/tenant": spec.tenant.as_str(),
                    "sharbh.dev/trust-rank": (spec.trust_rank as u8).to_string(),
                    "pod-security.kubernetes.io/enforce": "restricted",
                },
                "annotations": {
                    "sharbh.dev/spiffe-id": verified_spiffe.as_str(),
                    "sharbh.dev/cache-namespace": cache_namespace,
                }
            },
            "spec": {
                "activeDeadlineSeconds": spec.active_deadline_seconds,
                "backoffLimit": 0,
                "template": {
                    "metadata": {
                        "labels": {
                            "app": spec.job_name,
                            "sharbh.dev/tenant": spec.tenant.as_str(),
                        }
                    },
                    "spec": {
                        "restartPolicy": "Never",
                        "automountServiceAccountToken": false,
                        "enableServiceLinks": false,
                        "hostNetwork": false,
                        "hostPID": false,
                        "hostIPC": false,
                        "runtimeClassName": spec.runtime_class,
                        "securityContext": {
                            "runAsNonRoot": true,
                            "seccompProfile": { "type": "RuntimeDefault" }
                        },
                        "containers": [{
                            "name": "worker",
                            "image": spec.image,
                            "securityContext": {
                                "allowPrivilegeEscalation": false,
                                "readOnlyRootFilesystem": true,
                                "capabilities": { "drop": ["ALL"] }
                            },
                            "resources": {
                                "limits": {
                                    "cpu": spec.cpu_limit,
                                    "memory": spec.memory_limit,
                                }
                            },
                            "env": [
                                { "name": "SRX_CACHE_NAMESPACE", "value": cache_namespace }
                            ]
                        }]
                    }
                }
            }
        });

        let network_policy_json = json!({
            "apiVersion": "networking.k8s.io/v1",
            "kind": "NetworkPolicy",
            "metadata": {
                "name": format!("{}-default-deny", spec.job_name),
                "namespace": spec.namespace,
            },
            "spec": {
                "podSelector": { "matchLabels": { "app": spec.job_name } },
                "policyTypes": ["Ingress", "Egress"],
                "ingress": [],
                "egress": []
            }
        });

        let resource_quota_json = json!({
            "apiVersion": "v1",
            "kind": "ResourceQuota",
            "metadata": {
                "name": format!("{}-quota", spec.tenant.as_str()),
                "namespace": spec.namespace,
            },
            "spec": {
                "hard": {
                    "limits.cpu": spec.cpu_limit,
                    "limits.memory": spec.memory_limit,
                    "pods": "1"
                }
            }
        });

        Ok(HardenedK8sManifest {
            job_json,
            network_policy_json,
            resource_quota_json,
            cache_namespace,
        })
    }

    /// Validates and renders a hardened `wasmtime`/`wasmcloud`/`spin` WASI plugin burst job (`FF-172`).
    pub fn prepare_wasi_plugin_burst(
        &self,
        fsm: &mut ClusterOfflineFsm,
        network_up: bool,
        user_opt_in: bool,
        spec: &WasiPluginBurstSpec,
    ) -> Result<HardenedK8sManifest, (i32, HoldReason)> {
        if !ALLOWED_WASI_RUNTIME_CLASSES.contains(&spec.job.runtime_class.as_str()) {
            return Err((
                75,
                HoldReason::InvalidJobSpec(format!(
                    "unsupported WASI runtime_class '{}' (expected one of {:?})",
                    spec.job.runtime_class, ALLOWED_WASI_RUNTIME_CLASSES
                )),
            ));
        }
        if spec.job.image.to_ascii_lowercase().contains(".cwasm") {
            return Err((
                75,
                HoldReason::InvalidJobSpec(
                    "WASI burst jobs must reference portable artifacts, never .cwasm".to_owned(),
                ),
            ));
        }
        let pid = spec.plugin_id.as_str();
        let pid_valid = pid.len() <= 128
            && !pid.to_ascii_lowercase().contains(".cwasm")
            && pid.split_once('/').is_some_and(|(ns, name)| {
                !ns.is_empty()
                    && !name.is_empty()
                    && !name.contains('/')
                    && [ns, name].into_iter().all(|seg| {
                        (1..=63).contains(&seg.len())
                            && seg != "."
                            && seg != ".."
                            && seg.bytes().all(|b| {
                                b.is_ascii_lowercase()
                                    || b.is_ascii_digit()
                                    || matches!(b, b'-' | b'_')
                            })
                            && seg
                                .bytes()
                                .next()
                                .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                            && seg
                                .bytes()
                                .next_back()
                                .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                    })
            });
        if !pid_valid {
            return Err((
                75,
                HoldReason::InvalidJobSpec(format!("invalid plugin_id '{pid}'")),
            ));
        }
        let world = spec.wit_world.as_str();
        let world_name = world.strip_prefix("sharbh:core/").and_then(|s| {
            s.strip_suffix("@1.0.0")
                .or_else(|| s.strip_suffix("@2.0.0"))
        });
        let world_valid = world.len() <= 128
            && world_name.is_some_and(|wn| {
                (1..=64).contains(&wn.len())
                    && !wn.contains("--")
                    && wn.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
                    && wn
                        .bytes()
                        .next_back()
                        .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                    && wn
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            });
        if !world_valid {
            return Err((
                75,
                HoldReason::InvalidJobSpec(format!("invalid sharbh:core wit_world '{world}'")),
            ));
        }
        if spec.max_fuel_budget == 0 || spec.max_fuel_budget > MAX_WASI_BURST_FUEL_BUDGET {
            return Err((
                75,
                HoldReason::InvalidJobSpec(format!(
                    "max_fuel_budget must be within 1..={MAX_WASI_BURST_FUEL_BUDGET}"
                )),
            ));
        }
        if !(65_536..=MAX_WASI_BURST_MEMORY_BYTES).contains(&spec.max_linear_memory_bytes)
            || !spec.max_linear_memory_bytes.is_multiple_of(65_536)
        {
            return Err((
                75,
                HoldReason::InvalidJobSpec(format!(
                    "max_linear_memory_bytes must be 65536-aligned within 65536..={MAX_WASI_BURST_MEMORY_BYTES}"
                )),
            ));
        }

        let mut manifest = self.prepare_dispatch(fsm, network_up, user_opt_in, &spec.job)?;
        if let Some(annotations) = manifest.job_json["metadata"]["annotations"].as_object_mut() {
            annotations.insert("sharbh.dev/plugin-id".to_owned(), json!(spec.plugin_id));
            annotations.insert("sharbh.dev/wit-world".to_owned(), json!(spec.wit_world));
            annotations.insert(
                "sharbh.dev/wasi-fuel-budget".to_owned(),
                json!(spec.max_fuel_budget.to_string()),
            );
            annotations.insert(
                "sharbh.dev/wasi-max-memory-bytes".to_owned(),
                json!(spec.max_linear_memory_bytes.to_string()),
            );
        }
        Ok(manifest)
    }
}

#[cfg(test)]
mod wasi_burst_tests {
    use super::*;
    use crate::spiffe::SpiffeId;

    fn sample_target() -> (K8sJobTarget, ClusterOfflineFsm, String, [u8; 32]) {
        let mut pins = SpiffePinRegistry::new();
        let svid = [0x55u8; 32];
        let id = "spiffe://sharbh.dev/ns/plugins/sa/wasi-worker".to_owned();
        let parsed = SpiffeId::parse(&id).unwrap_or_else(|e| panic!("spiffe parse: {e}"));
        pins.pin(parsed, svid)
            .unwrap_or_else(|e| panic!("spiffe pin: {e}"));
        let fsm = ClusterOfflineFsm::new();
        (K8sJobTarget::new(pins), fsm, id, svid)
    }

    fn sample_burst(runtime_class: &str, spiffe_id: String, svid: [u8; 32]) -> WasiPluginBurstSpec {
        let digest = "ab".repeat(32);
        WasiPluginBurstSpec {
            job: K8sJobSpec {
                job_name: "wasi-lint-job".to_owned(),
                namespace: "sharbh-plugins".to_owned(),
                image: format!("ghcr.io/sharbhdev/plugins/lint@sha256:{digest}"),
                runtime_class: runtime_class.to_owned(),
                active_deadline_seconds: 120,
                tenant: TenantId::parse("tenant-a").unwrap_or_else(|e| panic!("tenant: {e}")),
                trust_rank: TrustRank::VerifiedArtifact,
                cache_key: "lint-v1".to_owned(),
                platform: PlatformTag {
                    os: "linux".to_owned(),
                    arch: "amd64".to_owned(),
                },
                requires_macos_xcode: false,
                peer_spiffe_id: spiffe_id,
                peer_svid_digest: svid,
                cpu_limit: "500m".to_owned(),
                memory_limit: "128Mi".to_owned(),
            },
            plugin_id: "acme/lint".to_owned(),
            wit_world: "sharbh:core/tool-provider@2.0.0".to_owned(),
            max_fuel_budget: 1_000_000,
            max_linear_memory_bytes: 16 * 1024 * 1024,
        }
    }

    #[test]
    fn wasi_plugin_burst_emits_hardened_manifest_for_allowed_runtimes() {
        let (target, mut fsm, spiffe_id, svid) = sample_target();
        for rt in ["wasmtime", "wasmcloud", "spin"] {
            let spec = sample_burst(rt, spiffe_id.clone(), svid);
            let manifest = target
                .prepare_wasi_plugin_burst(&mut fsm, true, true, &spec)
                .unwrap_or_else(|e| panic!("burst failed for {rt}: {e:?}"));
            let ann = &manifest.job_json["metadata"]["annotations"];
            assert_eq!(ann["sharbh.dev/plugin-id"], "acme/lint");
            assert_eq!(
                ann["sharbh.dev/wit-world"],
                "sharbh:core/tool-provider@2.0.0"
            );
            assert_eq!(ann["sharbh.dev/wasi-fuel-budget"], "1000000");
            assert_eq!(ann["sharbh.dev/wasi-max-memory-bytes"], "16777216");
        }
    }

    #[test]
    fn wasi_plugin_burst_rejects_bad_runtime_world_cwasm_budgets_and_offline_fsm() {
        let (target, mut fsm, spiffe_id, svid) = sample_target();

        let bad_rt = sample_burst("runc", spiffe_id.clone(), svid);
        assert!(
            target
                .prepare_wasi_plugin_burst(&mut fsm, true, true, &bad_rt)
                .is_err()
        );

        let mut bad_world = sample_burst("wasmtime", spiffe_id.clone(), svid);
        bad_world.wit_world = "evil:host/shell@9.0.0".to_owned();
        assert!(
            target
                .prepare_wasi_plugin_burst(&mut fsm, true, true, &bad_world)
                .is_err()
        );

        let mut bad_cwasm = sample_burst("wasmtime", spiffe_id.clone(), svid);
        bad_cwasm.job.image = format!("ghcr.io/sharbhdev/lint.cwasm@sha256:{}", "ab".repeat(32));
        assert!(
            target
                .prepare_wasi_plugin_burst(&mut fsm, true, true, &bad_cwasm)
                .is_err()
        );

        let mut bad_fuel = sample_burst("wasmtime", spiffe_id.clone(), svid);
        bad_fuel.max_fuel_budget = MAX_WASI_BURST_FUEL_BUDGET + 1;
        assert!(
            target
                .prepare_wasi_plugin_burst(&mut fsm, true, true, &bad_fuel)
                .is_err()
        );

        let mut bad_mem = sample_burst("wasmtime", spiffe_id.clone(), svid);
        bad_mem.max_linear_memory_bytes = MAX_WASI_BURST_MEMORY_BYTES + 1;
        assert!(
            target
                .prepare_wasi_plugin_burst(&mut fsm, true, true, &bad_mem)
                .is_err()
        );

        let valid = sample_burst("wasmcloud", spiffe_id, svid);
        assert!(
            target
                .prepare_wasi_plugin_burst(&mut fsm, false, true, &valid)
                .is_err()
        );
    }
}
