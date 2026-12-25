#![forbid(unsafe_code)]

//! Pure-Rust CLI for the compute and inference mesh (`design/mesh.md`).
//!
//! Keeps `srx` completely free of `iroh`, `iroh-blobs`, and `rustls`.

use crate::client::{rpc_call, rpc_call_empty};
use crate::default_state_dir;
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::rpc_kind::{
    CMD_MESH_DIAG, CMD_MESH_DISABLE, CMD_MESH_ENABLE, CMD_MESH_EVICT, CMD_MESH_EXPLAIN,
    CMD_MESH_LIST_PEERS, CMD_MESH_PAUSE, CMD_MESH_STATUS,
};
use srx_proto::{DonorProfile, HoldReason, MeshHopTrailer, MeshTrustTier, SocketPlane};
use std::path::PathBuf;

/// Maximum pause duration accepted by `srx mesh pause --for` (`24 h`).
pub const MAX_PAUSE_DURATION_SECS: u64 = 86_400;

/// Subcommands under `srx mesh` (`design/mesh.md`).
#[derive(Debug, Subcommand)]
pub enum MeshCommand {
    /// Print zero-config defaults and onboarding instructions for compute mesh.
    Setup {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Enable compute mesh on the resident daemon (blocked under AirgapLocal).
    Enable {
        #[arg(long)]
        enable_tensor: bool,
        #[arg(long)]
        tensor_sock: Option<PathBuf>,
        #[arg(long)]
        spec_sock: Option<PathBuf>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Disable compute mesh and stop any active `srx-mesh` worker (`0 MiB` RSS).
    Disable {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// List paired mesh peers and their trust capabilities.
    Peers {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Show live compute mesh status, relay bytes today, and active leases.
    Status {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Pause donor participation for a bounded duration (e.g. `2h`, `30m`, `90s`).
    Pause {
        #[arg(long = "for")]
        duration: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Evict active guest leases and trigger the `60 s` donor cooldown.
    Evict {
        #[arg(long)]
        peer: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Explain routing hops, timings, and any hold reason for `job_id`.
    Explain {
        job_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Export redacted diagnostics for `trace_id` without altering `DiagBundleV1`.
    Diag {
        trace_id: String,
        #[arg(long)]
        allow_relay_bulk: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// JSON view emitted by `srx mesh status --json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeshStatusView {
    pub enabled: bool,
    pub donor_profile: DonorProfile,
    pub paused_until_ns: Option<i64>,
    pub relay_utc_day: String,
    pub relay_bytes_today: u64,
    pub active_leases: usize,
    pub paired_peers: usize,
}

/// JSON view emitted by `srx mesh explain <job_id> --json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeshExplainView {
    pub job_id: String,
    pub trace_id: String,
    pub hops: Vec<MeshHopTrailer>,
    pub hold_reason: Option<HoldReason>,
}

/// Parses a bounded pause duration such as `90s`, `30m`, or `2h` (`1..=86_400 s`).
pub fn parse_pause_duration_secs(raw: &str) -> Result<u64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("pause duration must not be empty".to_owned());
    }
    let (digits, mult) = if let Some(s) = trimmed.strip_suffix('h') {
        (s, 3_600u64)
    } else if let Some(s) = trimmed.strip_suffix('m') {
        (s, 60u64)
    } else if let Some(s) = trimmed.strip_suffix('s') {
        (s, 1u64)
    } else {
        (trimmed, 1u64)
    };
    let n: u64 = digits
        .parse()
        .map_err(|_| format!("invalid pause duration '{trimmed}'"))?;
    let secs = n
        .checked_mul(mult)
        .ok_or_else(|| format!("pause duration overflow '{trimmed}'"))?;
    if secs == 0 || secs > MAX_PAUSE_DURATION_SECS {
        return Err(format!(
            "pause duration must be 1..={MAX_PAUSE_DURATION_SECS} seconds (got {secs}s)"
        ));
    }
    Ok(secs)
}

/// Validates `--trust personal|team` and `--capabilities compute,infer` flags for `srx pair create`.
pub fn parse_pair_mesh_flags(
    trust: Option<&str>,
    capabilities: Option<&str>,
) -> Result<Option<(MeshTrustTier, bool, bool)>, String> {
    if trust.is_none() && capabilities.is_none() {
        return Ok(None);
    }
    let tier = match trust.unwrap_or("personal") {
        "personal" => MeshTrustTier::PersonalFleet,
        "team" => MeshTrustTier::TeamPeer,
        other => {
            return Err(format!(
                "invalid --trust value '{other}': expected 'personal' or 'team'"
            ));
        }
    };
    let mut allow_compute = false;
    let mut allow_infer = false;
    match capabilities {
        Some(raw) => {
            for part in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                match part {
                    "compute" => allow_compute = true,
                    "infer" => allow_infer = true,
                    other => {
                        return Err(format!(
                            "invalid --capabilities token '{other}': expected 'compute' or 'infer'"
                        ));
                    }
                }
            }
            if !allow_compute && !allow_infer {
                return Err(
                    "--capabilities must include at least one of 'compute' or 'infer'".to_owned(),
                );
            }
        }
        None => {
            allow_infer = true;
            allow_compute = tier == MeshTrustTier::PersonalFleet;
        }
    }
    Ok(Some((tier, allow_compute, allow_infer)))
}

fn emit_json_or_text<T: Serialize>(value: &T, json: bool, text: &str) -> Result<(), String> {
    if json {
        let out = serde_json::to_string_pretty(value)
            .map_err(|e| format!("encode mesh json output: {e}"))?;
        println!("{out}");
    } else {
        println!("{text}");
    }
    Ok(())
}

/// Dispatches `srx mesh <subcommand>` cleanly against the resident `srxd` daemon.
pub fn cmd_mesh(cmd: MeshCommand) -> Result<(), String> {
    match cmd {
        MeshCommand::Setup { state_dir: _, json } => {
            let val = serde_json::json!({
                "enabled_by_default": false,
                "idle_rss_disabled_mib": 0,
                "edit_predict_warm_ttft_ms": 250,
                "private_scope_default": "local-only",
                "relay_transfer_cap_mib": 16,
                "relay_daily_cap_mib": 256,
                "pair_example": "srx pair create --trust personal --capabilities compute,infer",
                "enable_example": "srx mesh enable",
            });
            emit_json_or_text(
                &val,
                json,
                "Compute mesh setup (default off, 0 MiB idle RSS, <= 250 ms warm EditPredict TTFT):\n  private_scope: local-only\n  relay caps:    16 MiB/transfer, 256 MiB/UTC day\n  next:          srx pair create --trust personal --capabilities compute,infer\n  then:          srx mesh enable",
            )
        }
        MeshCommand::Enable {
            enable_tensor,
            tensor_sock,
            spec_sock,
            state_dir,
            json,
        } => {
            if tensor_sock.is_some() && !enable_tensor {
                return Err("--tensor-sock requires --enable-tensor".to_owned());
            }
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: serde_json::Value = if enable_tensor || spec_sock.is_some() {
                let payload = serde_json::json!({
                    "enable_tensor": enable_tensor,
                    "tensor_sock": tensor_sock.as_ref().map(|p| p.to_string_lossy().into_owned()),
                    "spec_sock": spec_sock.as_ref().map(|p| p.to_string_lossy().into_owned()),
                });
                rpc_call(&dir, SocketPlane::Client, CMD_MESH_ENABLE, &payload)?
            } else {
                rpc_call_empty(&dir, SocketPlane::Client, CMD_MESH_ENABLE)?
            };
            let text = match spec_sock {
                Some(ref p) => format!("compute mesh enabled (spec_sock={})", p.display()),
                None => "compute mesh enabled".to_owned(),
            };
            emit_json_or_text(&resp, json, &text)
        }
        MeshCommand::Disable { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: serde_json::Value =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_MESH_DISABLE)?;
            emit_json_or_text(&resp, json, "compute mesh disabled (0 MiB idle RSS)")
        }
        MeshCommand::Peers { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: serde_json::Value =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_MESH_LIST_PEERS)?;
            let count = resp
                .get("peers")
                .and_then(|v| v.as_array())
                .map_or(0, Vec::len);
            let mut lines = vec![format!("mesh peers={count}")];
            if let Some(peers) = resp.get("peers").and_then(|v| v.as_array()) {
                for peer in peers {
                    let short = peer
                        .get("peer_short_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown");
                    let tier = peer.get("trust_tier").and_then(|v| v.as_u64()).unwrap_or(0);
                    let online = peer
                        .get("online")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    lines.push(format!("{short} tier={tier} online={online}"));
                }
            }
            emit_json_or_text(&resp, json, &lines.join("\n"))
        }
        MeshCommand::Status { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let view: MeshStatusView = rpc_call_empty(&dir, SocketPlane::Client, CMD_MESH_STATUS)?;
            emit_json_or_text(
                &view,
                json,
                &format!(
                    "mesh enabled={} profile={:?} peers={} active_leases={} relay_bytes_today={}",
                    view.enabled,
                    view.donor_profile,
                    view.paired_peers,
                    view.active_leases,
                    view.relay_bytes_today
                ),
            )
        }
        MeshCommand::Pause {
            duration,
            state_dir,
            json,
        } => {
            let duration_secs = parse_pause_duration_secs(&duration)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: serde_json::Value = rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_MESH_PAUSE,
                &serde_json::json!({ "duration_secs": duration_secs }),
            )?;
            emit_json_or_text(&resp, json, &format!("donor paused for {duration_secs}s"))
        }
        MeshCommand::Evict {
            peer,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: serde_json::Value = rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_MESH_EVICT,
                &serde_json::json!({ "peer": peer }),
            )?;
            emit_json_or_text(&resp, json, "evicted guest leases (60s cooldown active)")
        }
        MeshCommand::Explain {
            job_id,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let view: MeshExplainView = rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_MESH_EXPLAIN,
                &serde_json::json!({ "job_id": job_id }),
            )?;
            emit_json_or_text(
                &view,
                json,
                &format!(
                    "job={} hops={} hold={:?}",
                    view.job_id,
                    view.hops.len(),
                    view.hold_reason
                ),
            )
        }
        MeshCommand::Diag {
            trace_id,
            allow_relay_bulk,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let raw: serde_json::Value = rpc_call(
                &dir,
                SocketPlane::Client,
                CMD_MESH_DIAG,
                &serde_json::json!({ "trace_id": trace_id, "allow_relay_bulk": allow_relay_bulk }),
            )?;
            let serialized =
                serde_json::to_string(&raw).map_err(|e| format!("encode mesh diag: {e}"))?;
            let (redacted_str, _) = LinearSecretMatcher::new().redact(&serialized);
            let redacted: serde_json::Value = serde_json::from_str(&redacted_str).unwrap_or(raw);
            emit_json_or_text(
                &redacted,
                json,
                &format!("mesh diag trace={trace_id} (redacted)"),
            )
        }
    }
}
