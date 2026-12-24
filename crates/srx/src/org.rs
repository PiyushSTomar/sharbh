//! Operator CLI commands for `SEAM-03` quorum policy, sticky freeze, and `SEAM-01` advisory CAS import.

use clap::Subcommand;
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use srx_policy::{OrgLeaseState, evaluate_org_lease};
use srx_proto::{
    EmergencyFreezeFrameV1, OrgFreezeClearReq, OrgFreezeStatusResp, OrgMdmEnvelopeV2,
    OrgQuorumRotateReq,
};
use srx_store::{KernelStore, OrgPolicyStateRow};
use srx_sys::{ConfinedDir, NativeFs};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// Maximum accepted JSON envelope file size for `srx org` RPC commands (`512 KiB`).
const MAX_ORG_ENVELOPE_BYTES: u64 = 512 * 1024;
/// Maximum accepted advisory database size for streaming CAS import (`512 MiB`).
const MAX_ADVISORY_DB_BYTES: u64 = 512 * 1024 * 1024;
/// Streaming copy chunk size (`64 KiB`).
const STREAM_CHUNK_BYTES: usize = 64 * 1024;
/// Default clock-skew budget for lease evaluation (`60 s`).
const LEASE_SKEW_BUDGET_NS: i64 = 60_000_000_000;

/// Subcommands under `srx org`.
#[derive(Debug, Subcommand)]
pub enum OrgAction {
    /// Submit a signed 2-of-3 OrgMdm v2 overlay to srxd over admin.sock.
    Reload {
        /// Path to a JSON file that holds OrgMdmEnvelopeV2.
        #[arg(long)]
        file: PathBuf,
        /// Optional srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Submit a signed 1-of-3 emergency freeze frame to srxd over admin.sock.
    Freeze {
        /// Path to a JSON file that holds EmergencyFreezeFrameV1.
        #[arg(long)]
        file: PathBuf,
        /// Optional srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Submit a signed 2-of-3 freeze-clear request to srxd over admin.sock.
    Thaw {
        /// Path to a JSON file that holds OrgFreezeClearReq.
        #[arg(long)]
        file: PathBuf,
        /// Optional srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Submit a signed quorum rotation request to srxd over admin.sock.
    Rotate {
        /// Path to a JSON file that holds OrgQuorumRotateReq.
        #[arg(long)]
        file: PathBuf,
        /// Optional srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Read persisted org policy and lease status from srx-kernel.db.
    Status {
        /// Filter output to one organization scope.
        #[arg(long)]
        org_scope: Option<String>,
        /// Optional srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Stream an advisory database into advisory-cas and swap srx-advisory.db atomically.
    AdvisoryImport {
        /// Path to the source srx-advisory.db file.
        #[arg(long)]
        file: PathBuf,
        /// Optional srxd state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Serialize)]
struct OrgStatusEntry {
    org_scope: String,
    signer_set_epoch: u64,
    policy_epoch: u64,
    not_after_ns: i64,
    max_wall_ns: u64,
    elapsed_wall_ns: u64,
    remaining_wall_ns: u64,
    freeze_active: bool,
    freeze_epoch: u64,
    updated_ns: i64,
    grace_mode: String,
}

#[derive(Debug, Serialize)]
struct OrgStatusReport {
    states: Vec<OrgStatusEntry>,
}

#[derive(Debug, Serialize)]
struct AdvisoryImportReport {
    cas_path: String,
    active_path: String,
    sha256: String,
    bytes: u64,
}

fn is_bidi_or_control(c: char) -> bool {
    c == '\0'
        || c.is_control()
        || matches!(
            c,
            '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
}

fn validate_path_clean(path: &Path, label: &str) -> Result<(), String> {
    if path.as_os_str().is_empty() || path.to_string_lossy().chars().any(is_bidi_or_control) {
        return Err(format!(
            "{label} '{}' is empty or contains control/BiDi characters",
            path.display()
        ));
    }
    Ok(())
}

fn resolve_state_dir(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    let dir = explicit.unwrap_or_else(crate::default_state_dir);
    validate_path_clean(&dir, "state_dir")?;
    if dir
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(format!(
            "state_dir '{}' must not contain '..'",
            dir.display()
        ));
    }
    match fs::symlink_metadata(&dir) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_dir() => Err(format!(
            "state_dir '{}' must be a regular non-symlink directory",
            dir.display()
        )),
        Ok(_) => Ok(dir),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(dir),
        Err(e) => Err(format!("cannot stat state_dir '{}': {e}", dir.display())),
    }
}

fn open_regular_nofollow(
    path: &Path,
    label: &str,
    max_bytes: u64,
) -> Result<(fs::File, u64), String> {
    validate_path_clean(path, label)?;
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("cannot stat {label} '{}': {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!(
            "{label} '{}' must be a regular non-symlink file",
            path.display()
        ));
    }
    if meta.len() > max_bytes {
        return Err(format!(
            "{label} '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = path.file_name().and_then(|n| n.to_str()).ok_or_else(|| {
        format!(
            "{label} '{}' must have a valid UTF-8 file name",
            path.display()
        )
    })?;
    let confined = ConfinedDir::open(parent)
        .map_err(|e| format!("cannot open parent of {label} '{}': {e}", path.display()))?;
    let file = NativeFs
        .open_read_nofollow_under(&confined, file_name)
        .map_err(|e| format!("cannot open {label} '{}': {e}", path.display()))?;
    Ok((file, meta.len()))
}

fn read_envelope_json<T: DeserializeOwned>(path: &Path, label: &str) -> Result<T, String> {
    let (file, _) = open_regular_nofollow(path, label, MAX_ORG_ENVELOPE_BYTES)?;
    let mut raw = Vec::new();
    file.take(MAX_ORG_ENVELOPE_BYTES + 1)
        .read_to_end(&mut raw)
        .map_err(|e| format!("cannot read {label} '{}': {e}", path.display()))?;
    if raw.len() as u64 > MAX_ORG_ENVELOPE_BYTES {
        return Err(format!(
            "{label} '{}' exceeds {MAX_ORG_ENVELOPE_BYTES} byte limit",
            path.display()
        ));
    }
    serde_json::from_slice(&raw)
        .map_err(|e| format!("invalid {label} JSON in '{}': {e}", path.display()))
}

fn now_wall_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn print_rpc_status(resp: &OrgFreezeStatusResp, json: bool) -> Result<(), String> {
    if json {
        let out = serde_json::to_string_pretty(resp)
            .map_err(|e| format!("serialize status JSON: {e}"))?;
        println!("{out}");
    } else {
        println!(
            "frozen={} policy_epoch={} signer_set_epoch={} grace_mode={}",
            resp.frozen, resp.active_policy_epoch, resp.signer_set_epoch, resp.grace_mode
        );
    }
    Ok(())
}

#[cfg(unix)]
fn send_admin_org_rpc<Req: Serialize>(
    state_dir: &Path,
    kind: u16,
    req: &Req,
) -> Result<OrgFreezeStatusResp, String> {
    crate::client::rpc_call_structured(state_dir, srx_proto::SocketPlane::Admin, kind, req)
        .map_err(|e| format!("org admin RPC {kind:#06x} failed: {e}"))
}

#[cfg(not(unix))]
fn send_admin_org_rpc<Req: Serialize>(
    _state_dir: &Path,
    _kind: u16,
    _req: &Req,
) -> Result<OrgFreezeStatusResp, String> {
    Err("srx org admin RPC commands require Unix domain sockets (admin.sock)".to_owned())
}

fn row_to_status_entry(row: &OrgPolicyStateRow, now_ns: i64) -> OrgStatusEntry {
    let grace = evaluate_org_lease(
        &OrgLeaseState {
            not_after_ns: row.not_after_ns,
            max_wall_ns: row.max_wall_ns,
            elapsed_wall_ns: row.elapsed_wall_ns,
            freeze_active: row.freeze_active,
        },
        now_ns,
        row.updated_ns,
        LEASE_SKEW_BUDGET_NS,
    );
    OrgStatusEntry {
        org_scope: row.org_scope.clone(),
        signer_set_epoch: row.signer_set_epoch,
        policy_epoch: row.policy_epoch,
        not_after_ns: row.not_after_ns,
        max_wall_ns: row.max_wall_ns,
        elapsed_wall_ns: row.elapsed_wall_ns,
        remaining_wall_ns: row.max_wall_ns.saturating_sub(row.elapsed_wall_ns),
        freeze_active: row.freeze_active,
        freeze_epoch: row.freeze_epoch,
        updated_ns: row.updated_ns,
        grace_mode: grace.as_str().to_owned(),
    }
}

fn cmd_org_status(org_scope: Option<String>, state_dir: &Path, json: bool) -> Result<(), String> {
    let db_path = state_dir.join("srx-kernel.db");
    let rows = match fs::symlink_metadata(&db_path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("cannot stat '{}': {e}", db_path.display())),
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
            return Err(format!(
                "kernel DB '{}' must be a regular non-symlink file",
                db_path.display()
            ));
        }
        Ok(_) => {
            let store = KernelStore::open(&db_path)
                .map_err(|e| format!("open '{}': {e}", db_path.display()))?;
            match org_scope {
                Some(scope) => store
                    .get_org_policy_state(&scope)
                    .map_err(|e| format!("read org_policy_state: {e}"))?
                    .into_iter()
                    .collect(),
                None => store
                    .list_org_policy_states()
                    .map_err(|e| format!("list org_policy_state: {e}"))?,
            }
        }
    };

    let now_ns = now_wall_ns();
    let report = OrgStatusReport {
        states: rows
            .iter()
            .map(|r| row_to_status_entry(r, now_ns))
            .collect(),
    };
    if json {
        let out = serde_json::to_string_pretty(&report)
            .map_err(|e| format!("serialize status report: {e}"))?;
        println!("{out}");
    } else if report.states.is_empty() {
        println!("no org_policy_state entries");
    } else {
        for entry in &report.states {
            println!(
                "org_scope={} frozen={} policy_epoch={} signer_set_epoch={} grace_mode={}",
                entry.org_scope,
                entry.freeze_active,
                entry.policy_epoch,
                entry.signer_set_epoch,
                entry.grace_mode
            );
        }
    }
    Ok(())
}

fn cmd_advisory_import(src: &Path, state_dir: &Path, json: bool) -> Result<(), String> {
    let (mut src_file, _) = open_regular_nofollow(src, "advisory file", MAX_ADVISORY_DB_BYTES)?;

    fs::create_dir_all(state_dir)
        .map_err(|e| format!("cannot create state_dir '{}': {e}", state_dir.display()))?;
    let cas_dir = state_dir.join("advisory-cas");
    fs::create_dir_all(&cas_dir)
        .map_err(|e| format!("cannot create advisory-cas '{}': {e}", cas_dir.display()))?;

    let active_path = state_dir.join("srx-advisory.db");
    match fs::symlink_metadata(&active_path) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
            return Err(format!(
                "active advisory path '{}' must not be a symlink or non-file",
                active_path.display()
            ));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot stat '{}': {e}", active_path.display())),
    }

    let nonce = Uuid::now_v7();
    let cas_tmp = cas_dir.join(format!(".tmp-{nonce}"));
    let stream_res = (|| -> Result<(String, u64), String> {
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&cas_tmp)
            .map_err(|e| format!("create temp CAS file '{}': {e}", cas_tmp.display()))?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; STREAM_CHUNK_BYTES];
        let mut total = 0u64;
        loop {
            let n = src_file
                .read(&mut buf)
                .map_err(|e| format!("read advisory source: {e}"))?;
            if n == 0 {
                break;
            }
            total = total.saturating_add(n as u64);
            if total > MAX_ADVISORY_DB_BYTES {
                return Err(format!(
                    "advisory file exceeds {MAX_ADVISORY_DB_BYTES} byte limit"
                ));
            }
            hasher.update(&buf[..n]);
            out.write_all(&buf[..n])
                .map_err(|e| format!("write temp CAS file: {e}"))?;
        }
        out.sync_all()
            .map_err(|e| format!("sync temp CAS file: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = fs::Permissions::from_mode(0o400);
            out.set_permissions(perms)
                .map_err(|e| format!("chmod temp CAS file: {e}"))?;
        }
        Ok((hex_lower(&hasher.finalize()), total))
    })();

    let (sha256, bytes) = match stream_res {
        Ok(pair) => pair,
        Err(err) => {
            let _ = fs::remove_file(&cas_tmp);
            return Err(err);
        }
    };

    let cas_path = cas_dir.join(format!("{sha256}.db"));
    if cas_path.exists() {
        let _ = fs::remove_file(&cas_tmp);
    } else if let Err(e) = fs::rename(&cas_tmp, &cas_path) {
        let _ = fs::remove_file(&cas_tmp);
        return Err(format!("commit CAS file '{}': {e}", cas_path.display()));
    }

    // Stage an atomic copy in state_dir so rename replaces srx-advisory.db in one step.
    let active_tmp = state_dir.join(format!(".srx-advisory.{nonce}.tmp"));
    let swap_res = (|| -> Result<(), String> {
        let mut reader = fs::File::open(&cas_path).map_err(|e| format!("reopen CAS file: {e}"))?;
        let mut writer = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&active_tmp)
            .map_err(|e| format!("create active temp file: {e}"))?;
        let mut buf = vec![0u8; STREAM_CHUNK_BYTES];
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| format!("read CAS file: {e}"))?;
            if n == 0 {
                break;
            }
            writer
                .write_all(&buf[..n])
                .map_err(|e| format!("write active temp file: {e}"))?;
        }
        writer
            .sync_all()
            .map_err(|e| format!("sync active temp file: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = fs::Permissions::from_mode(0o400);
            writer
                .set_permissions(perms)
                .map_err(|e| format!("chmod active temp file: {e}"))?;
        }
        drop(writer);
        fs::rename(&active_tmp, &active_path)
            .map_err(|e| format!("swap active advisory DB: {e}"))?;
        Ok(())
    })();
    if let Err(err) = swap_res {
        let _ = fs::remove_file(&active_tmp);
        return Err(err);
    }

    let report = AdvisoryImportReport {
        cas_path: cas_path.display().to_string(),
        active_path: active_path.display().to_string(),
        sha256,
        bytes,
    };
    if json {
        let out = serde_json::to_string_pretty(&report)
            .map_err(|e| format!("serialize advisory import report: {e}"))?;
        println!("{out}");
    } else {
        println!(
            "imported {} bytes sha256={} cas={}",
            report.bytes, report.sha256, report.cas_path
        );
    }
    Ok(())
}

/// Dispatches `srx org` subcommands.
pub fn cmd_org(action: OrgAction) -> Result<(), String> {
    match action {
        OrgAction::Reload {
            file,
            state_dir,
            json,
        } => {
            let dir = resolve_state_dir(state_dir)?;
            let req: OrgMdmEnvelopeV2 = read_envelope_json(&file, "OrgMdmEnvelopeV2")?;
            let resp = send_admin_org_rpc(&dir, srx_proto::CMD_ORG_MDM_RELOAD, &req)?;
            print_rpc_status(&resp, json)
        }
        OrgAction::Freeze {
            file,
            state_dir,
            json,
        } => {
            let dir = resolve_state_dir(state_dir)?;
            let req: EmergencyFreezeFrameV1 = read_envelope_json(&file, "EmergencyFreezeFrameV1")?;
            let resp = send_admin_org_rpc(&dir, srx_proto::CMD_ORG_FREEZE, &req)?;
            print_rpc_status(&resp, json)
        }
        OrgAction::Thaw {
            file,
            state_dir,
            json,
        } => {
            let dir = resolve_state_dir(state_dir)?;
            let req: OrgFreezeClearReq = read_envelope_json(&file, "OrgFreezeClearReq")?;
            let resp = send_admin_org_rpc(&dir, srx_proto::CMD_ORG_FREEZE_CLEAR, &req)?;
            print_rpc_status(&resp, json)
        }
        OrgAction::Rotate {
            file,
            state_dir,
            json,
        } => {
            let dir = resolve_state_dir(state_dir)?;
            let req: OrgQuorumRotateReq = read_envelope_json(&file, "OrgQuorumRotateReq")?;
            let resp = send_admin_org_rpc(&dir, srx_proto::CMD_ORG_QUORUM_ROTATE, &req)?;
            print_rpc_status(&resp, json)
        }
        OrgAction::Status {
            org_scope,
            state_dir,
            json,
        } => {
            let dir = resolve_state_dir(state_dir)?;
            cmd_org_status(org_scope, &dir, json)
        }
        OrgAction::AdvisoryImport {
            file,
            state_dir,
            json,
        } => {
            let dir = resolve_state_dir(state_dir)?;
            cmd_advisory_import(&file, &dir, json)
        }
    }
}
