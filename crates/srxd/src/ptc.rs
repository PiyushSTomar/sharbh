//! Daemon-owned disposable `srx-wasm` PTC worker supervisor, taint table, CAS spill, and audit (`FF-039`).

use crate::DaemonError;
use crate::sup::locate_sibling_or_path;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use srx_kernel::{
    AuditCategory, AuditOutboxEntry, IdempotencyKey, MicroUsd, OutboxSeq, PtcConfig, SecurityAxes,
    Sha256Digest, SwarmComputeReceiptInput, to_jcs,
};
use srx_mcp::scrub_mcp_json_value;
use srx_policy::{
    AgentPolicyGate, AgentToolPolicyInput, CedarPolicyEngine, LinearSecretMatcher, PolicyVerdict,
    redact_json_leaves_in_place,
};
use srx_proto::ptc::{
    CMD_PTC_WORKER_BATCH_REP, CMD_PTC_WORKER_BATCH_REQ, CMD_PTC_WORKER_CANCEL, CMD_PTC_WORKER_DONE,
    CMD_PTC_WORKER_START, PTC_BATCH_INLINE_CAP_BYTES, PtcBatchItemError, PtcCancelReq,
    PtcCasHandle, PtcDiagCode, PtcDiagnostic, PtcExecutionTrace, PtcOrigin, PtcRunRep, PtcRunReq,
    PtcScriptOutcome, PtcStatusRep, PtcStatusReq, PtcWorkerBatchRep, PtcWorkerBatchReq,
    PtcWorkerCallItem, PtcWorkerCallReply, PtcWorkerCancel, PtcWorkerDone, PtcWorkerStart,
};
use srx_proto::{
    AgentMode, ContentDigest, FrameFlags, INLINE_PAYLOAD_CAP, McpScopePolicy, ProtoVersion,
    RpcEnvelope, SessionId, SocketPlane, StreamSeqTracker, SurfaceKind, TrustRank, read_wire_frame,
    write_wire_frame,
};
use srx_sandbox::{
    ChildProcessHandle, JailPlan, scrub_child_env, spawn_confined_process, terminate_process_group,
};
use srx_store::AuditStore;
use srx_sys::workspace_ro::{
    DEFAULT_RO_MAX_GLOB_RESULTS, DEFAULT_RO_MAX_GREP_MATCHES, DEFAULT_RO_MAX_LIST_ENTRIES,
    DEFAULT_RO_MAX_READ_BYTES, HARD_MAX_RO_GLOB_RESULTS, HARD_MAX_RO_GREP_MATCHES,
    HARD_MAX_RO_LIST_ENTRIES, HARD_MAX_RO_READ_BYTES, glob_files_ro, grep_search_ro, list_dir_ro,
    read_file_ro,
};
use srx_sys::{ConfinedDir, OsClock, SystemClock};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::{Semaphore, watch};

const PTC_CANCEL_GRACE: Duration = Duration::from_millis(200);
const DEFAULT_READ_CAS_SPAN_MAX_BYTES: usize = 16 * 1024;
const HARD_MAX_READ_CAS_SPAN_BYTES: usize = 32 * 1024;

/// Authoritative per-`exec_id` slot entry kept strictly private inside `srxd`.
struct PtcSlotEntry {
    digest: ContentDigest,
    trust_rank: TrustRank,
    exec_id: u64,
    scrubbed_bytes: Vec<u8>,
}

struct ActivePtcRun {
    session_id: SessionId,
    cancel_tx: watch::Sender<bool>,
    cancel_reason: Arc<Mutex<Option<String>>>,
    vm_ops_used: Arc<AtomicU64>,
    host_calls_used: Arc<AtomicU32>,
    peak_heap_bytes: Arc<AtomicU64>,
}

struct ActiveRunGuard<'a> {
    runs: &'a Mutex<BTreeMap<u64, ActivePtcRun>>,
    exec_id: u64,
}

impl Drop for ActiveRunGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.runs.lock() {
            guard.remove(&self.exec_id);
        }
    }
}

/// Optional inputs bundling `srxd` execution context for [`PtcSupervisor::run_ptc`].
pub struct PtcRunCtx<'a, F> {
    pub workspace_root: &'a Path,
    pub state_dir: &'a Path,
    pub policy_engine: &'a RwLock<CedarPolicyEngine>,
    pub axes: SecurityAxes,
    pub agent_mode: AgentMode,
    pub mcp_scope: Option<&'a McpScopePolicy>,
    pub audit_db: &'a Arc<Mutex<AuditStore>>,
    pub mcp_caller: F,
}

/// Resident daemon supervisor spawning disposable OS-confined `srx-wasm` PTC workers.
pub struct PtcSupervisor {
    config: Mutex<PtcConfig>,
    worker_sem: Arc<Semaphore>,
    max_workers: u32,
    wasm_bin_override: Mutex<Option<PathBuf>>,
    active_runs: Mutex<BTreeMap<u64, ActivePtcRun>>,
}

impl PtcSupervisor {
    /// Creates a new supervisor enforcing `config.max_workers` concurrent PTC workers.
    pub fn new(config: PtcConfig) -> Self {
        let cap = config
            .max_workers
            .clamp(1, srx_kernel::HARD_MAX_PTC_WORKERS);
        Self {
            config: Mutex::new(config),
            worker_sem: Arc::new(Semaphore::new(cap as usize)),
            max_workers: cap,
            wasm_bin_override: Mutex::new(None),
            active_runs: Mutex::new(BTreeMap::new()),
        }
    }

    /// Overrides the `srx-wasm` binary path (used by integration tests).
    pub fn set_wasm_bin_override(&self, path: Option<PathBuf>) {
        if let Ok(mut guard) = self.wasm_bin_override.lock() {
            *guard = path;
        }
    }

    /// Returns a snapshot of the active [`PtcConfig`].
    pub fn current_config(&self) -> PtcConfig {
        self.config
            .lock()
            .map(|g| g.clone())
            .unwrap_or_else(|_| PtcConfig {
                enabled: false,
                ..PtcConfig::default()
            })
    }

    /// Updates the runtime [`PtcConfig`] (tighten-only callers should resolve via `DefaultConfigResolver`).
    pub fn set_config(&self, cfg: PtcConfig) {
        if let Ok(mut guard) = self.config.lock() {
            *guard = cfg;
        }
    }

    /// Returns live worker utilization and resource meters for `CMD_PTC_STATUS` (`0x0333`).
    pub fn status(&self, req: PtcStatusReq) -> PtcStatusRep {
        let Ok(guard) = self.active_runs.lock() else {
            return PtcStatusRep {
                active_workers: 0,
                max_workers: self.max_workers,
                vm_ops_used: 0,
                host_calls_used: 0,
                peak_heap_bytes: 0,
            };
        };
        let active_workers = u32::try_from(guard.len()).unwrap_or(u32::MAX);
        let mut vm_ops_used = 0u64;
        let mut host_calls_used = 0u32;
        let mut peak_heap_bytes = 0u64;
        if let Some(target_id) = req.exec_id {
            if let Some(run) = guard.get(&target_id) {
                vm_ops_used = run.vm_ops_used.load(Ordering::Relaxed);
                host_calls_used = run.host_calls_used.load(Ordering::Relaxed);
                peak_heap_bytes = run.peak_heap_bytes.load(Ordering::Relaxed);
            }
        } else {
            for run in guard.values() {
                vm_ops_used = vm_ops_used.saturating_add(run.vm_ops_used.load(Ordering::Relaxed));
                host_calls_used =
                    host_calls_used.saturating_add(run.host_calls_used.load(Ordering::Relaxed));
                peak_heap_bytes = peak_heap_bytes.max(run.peak_heap_bytes.load(Ordering::Relaxed));
            }
        }
        PtcStatusRep {
            active_workers,
            max_workers: self.max_workers,
            vm_ops_used,
            host_calls_used,
            peak_heap_bytes,
        }
    }

    /// Signals cooperative cancellation to one active PTC worker matching `exec_id` and `session_id`.
    pub fn cancel_run(&self, req: PtcCancelReq, reason: &str) -> bool {
        let Ok(guard) = self.active_runs.lock() else {
            return false;
        };
        let Some(run) = guard.get(&req.exec_id) else {
            return false;
        };
        if run.session_id != req.session_id {
            return false;
        }
        if let Ok(mut r) = run.cancel_reason.lock() {
            *r = Some(reason.to_owned());
        }
        let _ = run.cancel_tx.send(true);
        true
    }

    /// Signals immediate cancellation to every active PTC worker (used on CRL revoke / shutdown).
    pub fn cancel_all(&self, reason: &str) -> usize {
        let Ok(guard) = self.active_runs.lock() else {
            return 0;
        };
        let mut count = 0usize;
        for run in guard.values() {
            if let Ok(mut r) = run.cancel_reason.lock() {
                *r = Some(reason.to_owned());
            }
            let _ = run.cancel_tx.send(true);
            count += 1;
        }
        count
    }

    fn resolve_wasm_bin(&self) -> Result<PathBuf, DaemonError> {
        if let Ok(guard) = self.wasm_bin_override.lock()
            && let Some(ref p) = *guard
        {
            return Ok(p.clone());
        }
        locate_sibling_or_path("srx-wasm")
            .ok_or_else(|| DaemonError::BadRequest("ptc=off: srx-wasm binary not found".to_owned()))
    }

    /// Runs one disposable OS-confined `srx-wasm --worker-ptc --worker-fd <fd>` execution.
    pub async fn run_ptc<F>(
        &self,
        req: PtcRunReq,
        ctx: PtcRunCtx<'_, F>,
    ) -> Result<PtcRunRep, DaemonError>
    where
        F: Fn(&str, &str, &serde_json::Value) -> Result<serde_json::Value, String> + Send + Sync,
    {
        req.validate().map_err(DaemonError::BadRequest)?;
        let cfg = self.current_config();
        if !cfg.enabled {
            return Err(DaemonError::BadRequest(
                "ptc=off: ptc.enabled is false".to_owned(),
            ));
        }
        let wasm_bin = self.resolve_wasm_bin()?;
        let limits = cfg.limits.clamp(&req.limits);
        let wall_limit = Duration::from_millis(limits.total_wall_timeout_ms);
        let started = Instant::now();
        let deadline = started + wall_limit;

        let script_sha256 = sha256_digest(&req.script_utf8);
        let _permit = tokio::time::timeout_at(
            tokio::time::Instant::from_std(deadline),
            Arc::clone(&self.worker_sem).acquire_owned(),
        )
        .await
        .map_err(|_| DaemonError::BadRequest("ptc worker queue timeout".to_owned()))?
        .map_err(|_| DaemonError::Io("ptc semaphore closed".to_owned()))?;

        let (cancel_tx, mut cancel_rx) = watch::channel(false);
        let cancel_reason: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let vm_ops_used = Arc::new(AtomicU64::new(0));
        let host_calls_used = Arc::new(AtomicU32::new(0));
        let peak_heap_bytes = Arc::new(AtomicU64::new(0));

        {
            let mut guard = self
                .active_runs
                .lock()
                .map_err(|_| DaemonError::Io("active_runs lock poisoned".to_owned()))?;
            if guard.contains_key(&req.exec_id) {
                return Err(DaemonError::BadRequest(format!(
                    "duplicate active ptc exec_id {}",
                    req.exec_id
                )));
            }
            guard.insert(
                req.exec_id,
                ActivePtcRun {
                    session_id: req.session_id,
                    cancel_tx,
                    cancel_reason: Arc::clone(&cancel_reason),
                    vm_ops_used: Arc::clone(&vm_ops_used),
                    host_calls_used: Arc::clone(&host_calls_used),
                    peak_heap_bytes: Arc::clone(&peak_heap_bytes),
                },
            );
        }
        let _guard = ActiveRunGuard {
            runs: &self.active_runs,
            exec_id: req.exec_id,
        };

        let (mut child, reader_file, mut writer_file) =
            spawn_ptc_worker(&wasm_bin, ctx.workspace_root)?;

        // Direct CMD_PTC_WORKER_START handshake (no ClientHello).
        let start_msg = PtcWorkerStart {
            exec_id: req.exec_id,
            script_utf8: req.script_utf8.clone(),
            is_codemode_plan_json: req.is_codemode_plan_json,
            limits,
            allowed_tool_names: req.declared_capabilities.clone(),
        };
        let mut send_seq = 0u64;
        if let Err(err) =
            write_ptc_frame(&mut writer_file, send_seq, CMD_PTC_WORKER_START, &start_msg)
        {
            let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
            return Err(err);
        }
        send_seq = send_seq.saturating_add(1);

        let mut recv_seq = StreamSeqTracker::new();
        let mut reader_slot = Some(reader_file);
        let mut slot_table: BTreeMap<u32, PtcSlotEntry> = BTreeMap::new();
        let mut next_slot_id = 1u32;
        let mut total_redacted_hits = 0u32;
        let mut min_taint_out = TrustRank::OperatorSigned;
        let mut last_rule_id: Option<String> = None;

        let cas_dir = ctx.state_dir.join("cas");
        let done_result: PtcWorkerDone = loop {
            let mut reader = match reader_slot.take() {
                Some(r) => r,
                None => {
                    let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
                    return Err(DaemonError::Io("ptc reader pipe missing".to_owned()));
                }
            };
            let seq_copy = recv_seq;
            let mut read_task = tokio::task::spawn_blocking(move || {
                let mut seq = seq_copy;
                let res = read_wire_frame(&mut reader, false, &mut seq);
                (reader, seq, res)
            });

            let frame_res = tokio::select! {
                joined = &mut read_task => {
                    match joined {
                        Ok((r, next_seq, res)) => {
                            reader_slot = Some(r);
                            recv_seq = next_seq;
                            res
                        }
                        Err(e) => {
                            let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
                            return Err(DaemonError::Io(format!("ptc read task panicked: {e}")));
                        }
                    }
                }
                _ = cancel_rx.changed() => {
                    let reason = cancel_reason
                        .lock()
                        .ok()
                        .and_then(|g| g.clone())
                        .unwrap_or_else(|| "cancelled".to_owned());
                    let _ = send_cancel_and_kill(
                        &mut writer_file,
                        &mut send_seq,
                        req.exec_id,
                        &reason,
                        &mut child,
                    );
                    break PtcWorkerDone {
                        exec_id: req.exec_id,
                        outcome: PtcScriptOutcome::Cancelled { reason },
                        log_utf8: Vec::new(),
                        vm_ops_used: vm_ops_used.load(Ordering::Relaxed),
                        peak_heap_bytes: peak_heap_bytes.load(Ordering::Relaxed),
                        completed_calls: Vec::new(),
                    };
                }
                _ = tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)) => {
                    let reason = "total_wall_timeout".to_owned();
                    let _ = send_cancel_and_kill(
                        &mut writer_file,
                        &mut send_seq,
                        req.exec_id,
                        &reason,
                        &mut child,
                    );
                    break PtcWorkerDone {
                        exec_id: req.exec_id,
                        outcome: PtcScriptOutcome::BudgetExceeded { kind: reason },
                        log_utf8: Vec::new(),
                        vm_ops_used: vm_ops_used.load(Ordering::Relaxed),
                        peak_heap_bytes: peak_heap_bytes.load(Ordering::Relaxed),
                        completed_calls: Vec::new(),
                    };
                }
            };

            let (hdr, env) = match frame_res {
                Ok(pair) => pair,
                Err(e) => {
                    let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
                    return Err(DaemonError::Io(format!(
                        "ptc worker frame read failed: {e}"
                    )));
                }
            };
            if hdr.plane != SocketPlane::Worker
                || hdr.flags.contains(FrameFlags::WORKER_LARGE_INLINE)
                || hdr.payload_len as usize > INLINE_PAYLOAD_CAP
            {
                let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
                return Err(DaemonError::BadRequest(
                    "invalid PTC worker frame header".to_owned(),
                ));
            }

            match env.kind {
                CMD_PTC_WORKER_BATCH_REQ => {
                    let batch_req: PtcWorkerBatchReq = decode_exact_postcard(&env.body_bytes)?;
                    if batch_req.exec_id != req.exec_id {
                        let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
                        return Err(DaemonError::BadRequest(
                            "ptc batch exec_id mismatch".to_owned(),
                        ));
                    }
                    if let Err(err) = batch_req.validate() {
                        let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
                        return Err(DaemonError::BadRequest(err));
                    }
                    let call_timeout = Duration::from_millis(limits.per_host_call_timeout_ms);
                    let batch_rep = self.handle_batch_req(
                        &req,
                        batch_req,
                        &ctx,
                        &mut slot_table,
                        &mut next_slot_id,
                        &cas_dir,
                        call_timeout,
                        &mut cancel_rx,
                    );
                    total_redacted_hits =
                        total_redacted_hits.saturating_add(batch_rep.redacted_hits);
                    if let Some(ref diag) = batch_rep.policy_abort {
                        last_rule_id = diag
                            .batch_errors
                            .first()
                            .map(|e| e.rule_id.clone())
                            .or_else(|| Some(diag.message.clone()));
                    }
                    for r in &batch_rep.replies {
                        match r {
                            PtcWorkerCallReply::Inline { trust_rank, .. }
                            | PtcWorkerCallReply::Spilled { trust_rank, .. } => {
                                if *trust_rank < min_taint_out {
                                    min_taint_out = *trust_rank;
                                }
                            }
                            PtcWorkerCallReply::ToolError { .. } => {}
                        }
                    }
                    let calls_delta = u32::try_from(batch_rep.replies.len()).unwrap_or(0);
                    host_calls_used.fetch_add(calls_delta, Ordering::Relaxed);
                    write_ptc_frame(
                        &mut writer_file,
                        send_seq,
                        CMD_PTC_WORKER_BATCH_REP,
                        &batch_rep,
                    )?;
                    send_seq = send_seq.saturating_add(1);
                }
                CMD_PTC_WORKER_DONE => {
                    let done: PtcWorkerDone = decode_exact_postcard(&env.body_bytes)?;
                    if done.exec_id != req.exec_id {
                        let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
                        return Err(DaemonError::BadRequest(
                            "ptc done exec_id mismatch".to_owned(),
                        ));
                    }
                    vm_ops_used.store(done.vm_ops_used, Ordering::Relaxed);
                    peak_heap_bytes.store(done.peak_heap_bytes, Ordering::Relaxed);
                    let _ = child.wait();
                    break done;
                }
                other => {
                    let _ = terminate_process_group(&mut child, PTC_CANCEL_GRACE);
                    return Err(DaemonError::BadRequest(format!(
                        "unexpected opcode 0x{other:04x} from srx-wasm worker"
                    )));
                }
            }
        };

        // Always clear authoritative slot table before returning.
        slot_table.clear();

        let wall_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let outcome_kind = match &done_result.outcome {
            PtcScriptOutcome::Completed { .. } => "completed",
            PtcScriptOutcome::Failed { .. } => "failed",
            PtcScriptOutcome::PolicyBlocked { diagnostic } => {
                if last_rule_id.is_none() {
                    last_rule_id = diagnostic
                        .batch_errors
                        .first()
                        .map(|e| e.rule_id.clone())
                        .or_else(|| Some(diagnostic.message.clone()));
                }
                "policy_blocked"
            }
            PtcScriptOutcome::BudgetExceeded { .. } => "budget_exceeded",
            PtcScriptOutcome::Cancelled { .. } => "cancelled",
            PtcScriptOutcome::Suspended { .. } => "suspended",
        };
        let trace = PtcExecutionTrace {
            exec_id: req.exec_id,
            script_sha256,
            vm_ops_used: done_result.vm_ops_used,
            host_calls_used: u32::try_from(done_result.completed_calls.len()).unwrap_or(u32::MAX),
            peak_heap_bytes: done_result.peak_heap_bytes,
            wall_ms,
            taint_rank_in: TrustRank::OperatorSigned,
            taint_rank_out: min_taint_out,
            rule_id: last_rule_id,
            redacted_hits: total_redacted_hits,
            completed_calls: done_result.completed_calls,
            rolled_back_paths: Vec::new(),
            rollback_handle: None,
        };

        record_ptc_audit(ctx.audit_db, &trace, outcome_kind, &req.session_id);

        Ok(PtcRunRep {
            outcome: done_result.outcome,
            log_utf8: done_result.log_utf8,
            trace,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_batch_req<F>(
        &self,
        run_req: &PtcRunReq,
        batch_req: PtcWorkerBatchReq,
        ctx: &PtcRunCtx<'_, F>,
        slot_table: &mut BTreeMap<u32, PtcSlotEntry>,
        next_slot_id: &mut u32,
        cas_dir: &Path,
        _call_timeout: Duration,
        cancel_rx: &mut watch::Receiver<bool>,
    ) -> PtcWorkerBatchRep
    where
        F: Fn(&str, &str, &serde_json::Value) -> Result<serde_json::Value, String> + Send + Sync,
    {
        let mut batch_errors = Vec::new();
        let mut parsed_args = Vec::with_capacity(batch_req.calls.len());

        // Preflight ALL N <= 16 items via AgentPolicyGate before dispatching any tool call.
        {
            let Ok(engine) = ctx.policy_engine.read() else {
                return abort_rep(
                    batch_req.exec_id,
                    batch_req.batch_id,
                    PtcDiagCode::E009PolicyBlocked,
                    "policy engine lock poisoned",
                );
            };
            let gate = AgentPolicyGate::new(&*engine);

            for (idx, item) in batch_req.calls.iter().enumerate() {
                let idx_u32 = u32::try_from(idx).unwrap_or(u32::MAX);
                let args_val: serde_json::Value = match serde_json::from_slice(&item.args_json) {
                    Ok(v) => v,
                    Err(e) => {
                        batch_errors.push(PtcBatchItemError {
                            index: idx_u32,
                            tool_name: item.tool_name.clone(),
                            code: PtcDiagCode::E001UnsupportedSyntax,
                            rule_id: format!("invalid-args-json: {e}"),
                        });
                        continue;
                    }
                };
                let (tainted, source_trust, expected_digest, multi_origin) =
                    match resolve_origin(item.origin, run_req.exec_id, slot_table) {
                        Ok(tuple) => tuple,
                        Err(rule_id) => {
                            batch_errors.push(PtcBatchItemError {
                                index: idx_u32,
                                tool_name: item.tool_name.clone(),
                                code: PtcDiagCode::E010TaintViolation,
                                rule_id: rule_id.to_owned(),
                            });
                            continue;
                        }
                    };
                let pinned_match = match (&item.server_id, ctx.mcp_scope) {
                    (Some(srv), Some(scope)) => {
                        scope.allows_plan_readonly_tool(srv, &item.tool_name)
                    }
                    _ => false,
                };
                let resource_path = args_val
                    .get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or(".")
                    .to_owned();
                let input = AgentToolPolicyInput {
                    session_id: run_req.session_id,
                    principal_id: "srx-ptc".to_owned(),
                    autonomy_mode: ctx.axes.autonomy,
                    sandbox_tier: ctx.axes.sandbox,
                    egress_tier: ctx.axes.egress,
                    agent_mode: ctx.agent_mode,
                    surface_kind: SurfaceKind::Cli,
                    tool_name: item.tool_name.clone(),
                    server_id: item.server_id.clone(),
                    resource_path,
                    pinned_allowlist_match: pinned_match,
                    tainted_by_untrusted_read: tainted,
                    source_trust_rank: source_trust,
                    expected_source_digest: expected_digest,
                    declassification: None,
                    ptc_readonly_only: true,
                    multi_origin_taint: multi_origin,
                    human_approved: false,
                    action_risk_override: None,
                };
                let now_ns = SystemClock.now_ns();
                let decision = match gate.evaluate_tool(&input, now_ns) {
                    Ok(d) => d,
                    Err(e) => {
                        batch_errors.push(PtcBatchItemError {
                            index: idx_u32,
                            tool_name: item.tool_name.clone(),
                            code: PtcDiagCode::E009PolicyBlocked,
                            rule_id: format!("policy-eval-error: {e}"),
                        });
                        continue;
                    }
                };
                match decision.verdict {
                    PolicyVerdict::Permit => parsed_args.push(args_val),
                    PolicyVerdict::Forbid { rule_id } => {
                        let code = if rule_id == "ptc-mutation-forbidden" {
                            PtcDiagCode::E004MutationForbidden
                        } else if rule_id == "ptc-multi-origin-taint" {
                            PtcDiagCode::E010TaintViolation
                        } else {
                            PtcDiagCode::E009PolicyBlocked
                        };
                        batch_errors.push(PtcBatchItemError {
                            index: idx_u32,
                            tool_name: item.tool_name.clone(),
                            code,
                            rule_id,
                        });
                    }
                    PolicyVerdict::RequireApproval { .. } => {
                        batch_errors.push(PtcBatchItemError {
                            index: idx_u32,
                            tool_name: item.tool_name.clone(),
                            code: PtcDiagCode::E004MutationForbidden,
                            rule_id: "ptc-mutation-forbidden".to_owned(),
                        });
                    }
                    PolicyVerdict::RequireDeclassification { rule_id, .. } => {
                        batch_errors.push(PtcBatchItemError {
                            index: idx_u32,
                            tool_name: item.tool_name.clone(),
                            code: PtcDiagCode::E010TaintViolation,
                            rule_id,
                        });
                    }
                }
            }
        }

        if !batch_errors.is_empty() {
            let primary = &batch_errors[0];
            let matcher = LinearSecretMatcher::new();
            let (msg, _) = srx_policy::SecretMatcher::redact(&matcher, &primary.rule_id);
            let diag = PtcDiagnostic {
                code: primary.code,
                line: 1,
                col: 1,
                span_len: 0,
                message: msg,
                fix_hint:
                    "Remove blocked, mutating, or multi-origin tainted calls from execute_code."
                        .to_owned(),
                batch_errors,
                completed_calls: Vec::new(),
                retryable: false,
            };
            return PtcWorkerBatchRep {
                exec_id: batch_req.exec_id,
                batch_id: batch_req.batch_id,
                replies: Vec::new(),
                redacted_hits: 0,
                policy_abort: Some(diag),
            };
        }

        let matcher = LinearSecretMatcher::new();
        let mut pending: Vec<PendingReply> = Vec::with_capacity(batch_req.calls.len());
        let mut total_hits = 0u32;

        for (item, args_val) in batch_req.calls.iter().zip(parsed_args) {
            if *cancel_rx.borrow() {
                pending.push(PendingReply::Error {
                    message: "cancelled".to_owned(),
                    retryable: false,
                });
                continue;
            }
            let exec_res = execute_readonly_item(
                item,
                &args_val,
                run_req.exec_id,
                ctx.workspace_root,
                slot_table,
                &ctx.mcp_caller,
            );
            match exec_res {
                Ok((mut val, trust_rank)) => {
                    let h1 = redact_json_leaves_in_place(&matcher, &mut val);
                    let (scrubbed_val, h2) = scrub_mcp_json_value(&val);
                    total_hits = total_hits.saturating_add(h1).saturating_add(h2);
                    let json_utf8 = match serde_json::to_vec(&scrubbed_val) {
                        Ok(b) => b,
                        Err(e) => {
                            pending.push(PendingReply::Error {
                                message: format!("serialize reply failed: {e}"),
                                retryable: false,
                            });
                            continue;
                        }
                    };
                    let digest = sha256_digest(&json_utf8);
                    let slot_id = *next_slot_id;
                    *next_slot_id = next_slot_id.saturating_add(1);
                    slot_table.insert(
                        slot_id,
                        PtcSlotEntry {
                            digest,
                            trust_rank,
                            exec_id: run_req.exec_id,
                            scrubbed_bytes: json_utf8.clone(),
                        },
                    );
                    pending.push(PendingReply::Ok {
                        slot_id,
                        digest,
                        trust_rank,
                        json_utf8,
                        spilled: false,
                    });
                }
                Err((message, retryable)) => {
                    pending.push(PendingReply::Error { message, retryable });
                }
            }
        }

        // Enforce <= 48 KiB aggregate inline payload cap by spilling largest replies first.
        loop {
            let total_inline: usize = pending
                .iter()
                .map(|p| match p {
                    PendingReply::Ok {
                        spilled: false,
                        json_utf8,
                        ..
                    } => json_utf8.len(),
                    _ => 0,
                })
                .sum();
            if total_inline <= PTC_BATCH_INLINE_CAP_BYTES {
                break;
            }
            let largest_idx = pending
                .iter()
                .enumerate()
                .filter_map(|(i, p)| match p {
                    PendingReply::Ok {
                        spilled: false,
                        json_utf8,
                        ..
                    } => Some((i, json_utf8.len())),
                    _ => None,
                })
                .max_by_key(|&(_, len)| len)
                .map(|(i, _)| i);
            let Some(idx) = largest_idx else {
                break;
            };
            if let PendingReply::Ok {
                digest,
                json_utf8,
                spilled,
                ..
            } = &mut pending[idx]
            {
                let _ = write_cas_blob(cas_dir, digest, json_utf8);
                *spilled = true;
            }
        }

        let replies = pending
            .into_iter()
            .map(|p| match p {
                PendingReply::Ok {
                    slot_id,
                    trust_rank,
                    json_utf8,
                    spilled: false,
                    ..
                } => PtcWorkerCallReply::Inline {
                    json_utf8,
                    slot_id,
                    trust_rank,
                },
                PendingReply::Ok {
                    slot_id,
                    trust_rank,
                    json_utf8,
                    spilled: true,
                    ..
                } => PtcWorkerCallReply::Spilled {
                    handle: PtcCasHandle {
                        slot_id,
                        byte_len: json_utf8.len() as u64,
                    },
                    trust_rank,
                },
                PendingReply::Error { message, retryable } => {
                    PtcWorkerCallReply::ToolError { message, retryable }
                }
            })
            .collect();

        PtcWorkerBatchRep {
            exec_id: batch_req.exec_id,
            batch_id: batch_req.batch_id,
            replies,
            redacted_hits: total_hits,
            policy_abort: None,
        }
    }
}

enum PendingReply {
    Ok {
        slot_id: u32,
        digest: ContentDigest,
        trust_rank: TrustRank,
        json_utf8: Vec<u8>,
        spilled: bool,
    },
    Error {
        message: String,
        retryable: bool,
    },
}

fn resolve_origin(
    origin: PtcOrigin,
    exec_id: u64,
    slot_table: &BTreeMap<u32, PtcSlotEntry>,
) -> Result<(bool, TrustRank, Option<ContentDigest>, bool), &'static str> {
    match origin {
        PtcOrigin::Clean => Ok((false, TrustRank::OperatorSigned, None, false)),
        PtcOrigin::Single(slot_id) => {
            let Some(entry) = slot_table.get(&slot_id) else {
                return Err("ptc-invalid-slot-handle");
            };
            if entry.exec_id != exec_id {
                return Err("ptc-invalid-slot-handle");
            }
            let tainted = entry.trust_rank <= TrustRank::RepoUnverified;
            Ok((tainted, entry.trust_rank, Some(entry.digest), false))
        }
        PtcOrigin::Multi => Ok((true, TrustRank::UntrustedExternal, None, true)),
    }
}

fn execute_readonly_item<F>(
    item: &PtcWorkerCallItem,
    args: &serde_json::Value,
    exec_id: u64,
    workspace_root: &Path,
    slot_table: &BTreeMap<u32, PtcSlotEntry>,
    mcp_caller: &F,
) -> Result<(serde_json::Value, TrustRank), (String, bool)>
where
    F: Fn(&str, &str, &serde_json::Value) -> Result<serde_json::Value, String>,
{
    if let Some(ref srv) = item.server_id {
        return mcp_caller(srv, &item.tool_name, args)
            .map(|val| (val, TrustRank::UntrustedExternal))
            .map_err(|e| (e, true));
    }

    match item.tool_name.as_str() {
        "read_file" => {
            let path = args
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ("read_file requires string 'path'".to_owned(), false))?;
            let start_line = args
                .get("start_line")
                .and_then(|v| v.as_u64())
                .and_then(|v| usize::try_from(v).ok());
            let end_line = args
                .get("end_line")
                .and_then(|v| v.as_u64())
                .and_then(|v| usize::try_from(v).ok());
            let max_bytes = args
                .get("max_bytes")
                .and_then(|v| v.as_u64())
                .unwrap_or(DEFAULT_RO_MAX_READ_BYTES)
                .clamp(1, HARD_MAX_RO_READ_BYTES);
            let root = ConfinedDir::open(workspace_root).map_err(|e| (e.to_string(), false))?;
            let out = read_file_ro(&root, path, start_line, end_line, max_bytes)
                .map_err(|e| (e.to_string(), false))?;
            Ok((
                serde_json::json!({
                    "path": path,
                    "content": out.content,
                    "total_lines": out.total_lines,
                    "start_line": out.start_line,
                    "end_line": out.end_line,
                    "truncated": out.truncated,
                }),
                TrustRank::RepoUnverified,
            ))
        }
        "list_dir" => {
            let path = args.get("path").and_then(|v| v.as_str());
            let max_entries = args
                .get("max_entries")
                .and_then(|v| v.as_u64())
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(DEFAULT_RO_MAX_LIST_ENTRIES)
                .clamp(1, HARD_MAX_RO_LIST_ENTRIES);
            let root = ConfinedDir::open(workspace_root).map_err(|e| (e.to_string(), false))?;
            let entries =
                list_dir_ro(&root, path, max_entries).map_err(|e| (e.to_string(), false))?;
            Ok((
                serde_json::json!({ "entries": entries }),
                TrustRank::RepoUnverified,
            ))
        }
        "glob_files" => {
            let pattern = args
                .get("pattern")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ("glob_files requires string 'pattern'".to_owned(), false))?;
            let max_results = args
                .get("max_results")
                .and_then(|v| v.as_u64())
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(DEFAULT_RO_MAX_GLOB_RESULTS)
                .clamp(1, HARD_MAX_RO_GLOB_RESULTS);
            let root = ConfinedDir::open(workspace_root).map_err(|e| (e.to_string(), false))?;
            let files =
                glob_files_ro(&root, pattern, max_results).map_err(|e| (e.to_string(), false))?;
            Ok((
                serde_json::json!({ "files": files }),
                TrustRank::RepoUnverified,
            ))
        }
        "grep_search" | "grep_files" => {
            let query = args
                .get("query")
                .and_then(|v| v.as_str())
                .ok_or_else(|| ("grep_search requires string 'query'".to_owned(), false))?;
            let path = args.get("path").and_then(|v| v.as_str());
            let max_matches = args
                .get("max_matches")
                .and_then(|v| v.as_u64())
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(DEFAULT_RO_MAX_GREP_MATCHES)
                .clamp(1, HARD_MAX_RO_GREP_MATCHES);
            let root = ConfinedDir::open(workspace_root).map_err(|e| (e.to_string(), false))?;
            let matches = grep_search_ro(&root, query, path, max_matches, HARD_MAX_RO_READ_BYTES)
                .map_err(|e| (e.to_string(), false))?;
            let rows: Vec<serde_json::Value> = matches
                .into_iter()
                .map(|m| {
                    serde_json::json!({
                        "path": m.rel_path,
                        "line_no": m.line_no,
                        "line": m.line,
                    })
                })
                .collect();
            Ok((
                serde_json::json!({ "matches": rows }),
                TrustRank::RepoUnverified,
            ))
        }
        "read_cas_span" => {
            let slot_id = args
                .get("slot_id")
                .and_then(|v| v.as_u64())
                .and_then(|v| u32::try_from(v).ok())
                .ok_or_else(|| ("read_cas_span requires u32 'slot_id'".to_owned(), false))?;
            let entry = slot_table
                .get(&slot_id)
                .ok_or_else(|| ("unknown or expired slot_id".to_owned(), false))?;
            if entry.exec_id != exec_id {
                return Err(("cross-exec slot_id rejected".to_owned(), false));
            }
            let total = entry.scrubbed_bytes.len();
            let offset = args
                .get("offset")
                .and_then(|v| v.as_u64())
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(0)
                .min(total);
            let max_bytes = args
                .get("max_bytes")
                .and_then(|v| v.as_u64())
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(DEFAULT_READ_CAS_SPAN_MAX_BYTES)
                .clamp(1, HARD_MAX_READ_CAS_SPAN_BYTES);
            let end = offset.saturating_add(max_bytes).min(total);
            let slice_str =
                String::from_utf8_lossy(&entry.scrubbed_bytes[offset..end]).into_owned();
            Ok((
                serde_json::json!({
                    "slot_id": slot_id,
                    "offset": offset,
                    "total_bytes": total,
                    "data": slice_str,
                    "eof": end >= total,
                }),
                entry.trust_rank,
            ))
        }
        other => Err((
            format!("tool '{other}' is not supported inside read-only 0G PTC"),
            false,
        )),
    }
}

fn spawn_ptc_worker(
    wasm_bin: &Path,
    workspace_root: &Path,
) -> Result<(ChildProcessHandle, File, File), DaemonError> {
    #[cfg(unix)]
    {
        use std::os::fd::{AsRawFd, OwnedFd};
        use std::os::unix::net::UnixStream;
        let (parent_stream, child_stream) =
            UnixStream::pair().map_err(|e| DaemonError::Io(format!("socketpair failed: {e}")))?;
        let child_fd = child_stream.as_raw_fd() as u64;
        let wasm_str = wasm_bin
            .to_str()
            .ok_or_else(|| DaemonError::BadRequest("srx-wasm path must be UTF-8".to_owned()))?
            .to_owned();
        let ws_str = workspace_root
            .to_str()
            .ok_or_else(|| DaemonError::BadRequest("workspace_root must be UTF-8".to_owned()))?
            .to_owned();
        let plan = JailPlan {
            worktree_root: ws_str,
            read_only_mounts: Vec::new(),
            writable_dirs: Vec::new(),
            command: vec![
                wasm_str,
                "--worker-ptc".to_owned(),
                "--worker-fd".to_owned(),
                child_fd.to_string(),
            ],
            clean_env: scrub_child_env(&BTreeMap::new()),
            deny_network: true,
            allow_loopback_port: None,
            allow_loopback_bind: false,
            allow_network_bind: false,
            allow_network_inbound: false,
            allow_udp: false,
            allow_unix_socket_dir: None,
            allow_metal: false,
            metal_cache_dir: None,
            restrict_socket_umask: true,
            stdio_piped: false,
            use_seatbelt_if_available: true,
            inherit_handles: vec![child_fd],
        };
        let handle = spawn_confined_process(&plan)
            .map_err(|e| DaemonError::Io(format!("spawn srx-wasm PTC worker failed: {e}")))?;
        drop(child_stream);
        let owned: OwnedFd = parent_stream.into();
        let reader = File::from(owned);
        let writer = reader
            .try_clone()
            .map_err(|e| DaemonError::Io(format!("clone ptc parent stream failed: {e}")))?;
        Ok((handle, reader, writer))
    }
    #[cfg(not(unix))]
    {
        let _ = (wasm_bin, workspace_root);
        Err(DaemonError::Io(
            "PTC anonymous handle spawning requires Unix in Phase 3A".to_owned(),
        ))
    }
}

fn send_cancel_and_kill(
    writer: &mut File,
    send_seq: &mut u64,
    exec_id: u64,
    reason: &str,
    child: &mut ChildProcessHandle,
) -> Result<(), DaemonError> {
    let cancel_msg = PtcWorkerCancel {
        exec_id,
        reason: reason.to_owned(),
    };
    let _ = write_ptc_frame(writer, *send_seq, CMD_PTC_WORKER_CANCEL, &cancel_msg);
    *send_seq = send_seq.saturating_add(1);
    let _ = terminate_process_group(child, PTC_CANCEL_GRACE);
    Ok(())
}

fn write_ptc_frame<T: serde::Serialize>(
    writer: &mut File,
    seq: u64,
    kind: u16,
    msg: &T,
) -> Result<(), DaemonError> {
    let body_bytes = postcard::to_allocvec(msg).map_err(|e| DaemonError::Io(e.to_string()))?;
    if body_bytes.len() > INLINE_PAYLOAD_CAP {
        return Err(DaemonError::BadRequest(format!(
            "ptc frame 0x{kind:04x} payload {} exceeds INLINE_PAYLOAD_CAP ({INLINE_PAYLOAD_CAP})",
            body_bytes.len()
        )));
    }
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind,
        body_bytes,
        ext_bytes: Vec::new(),
    };
    write_wire_frame(
        writer,
        SocketPlane::Worker,
        FrameFlags::empty(),
        seq,
        &env,
        false,
    )
    .map_err(|e| DaemonError::Io(e.to_string()))
}

fn decode_exact_postcard<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, DaemonError> {
    let (msg, rest): (T, &[u8]) = postcard::take_from_bytes(bytes)
        .map_err(|e| DaemonError::BadRequest(format!("ptc postcard decode error: {e}")))?;
    if !rest.is_empty() {
        return Err(DaemonError::BadRequest(
            "trailing bytes in PTC postcard payload".to_owned(),
        ));
    }
    Ok(msg)
}

fn abort_rep(exec_id: u64, batch_id: u32, code: PtcDiagCode, msg: &str) -> PtcWorkerBatchRep {
    PtcWorkerBatchRep {
        exec_id,
        batch_id,
        replies: Vec::new(),
        redacted_hits: 0,
        policy_abort: Some(PtcDiagnostic {
            code,
            line: 1,
            col: 1,
            span_len: 0,
            message: msg.to_owned(),
            fix_hint: "Retry after resolving policy error.".to_owned(),
            batch_errors: Vec::new(),
            completed_calls: Vec::new(),
            retryable: false,
        }),
    }
}

fn sha256_digest(bytes: &[u8]) -> ContentDigest {
    let out = Sha256::digest(bytes);
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    ContentDigest(arr)
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn write_cas_blob(cas_dir: &Path, digest: &ContentDigest, bytes: &[u8]) -> Result<(), DaemonError> {
    std::fs::create_dir_all(cas_dir).map_err(|e| DaemonError::Io(e.to_string()))?;
    let path = cas_dir.join(format!("ptc-{}.blob", hex_lower(&digest.0)));
    if path.exists() {
        return Ok(());
    }
    let tmp = cas_dir.join(format!(".ptc-{}.tmp", uuid::Uuid::now_v7()));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(&tmp)
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    file.write_all(bytes)
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    file.sync_all()
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        DaemonError::Io(e.to_string())
    })
}

fn record_ptc_audit(
    audit_db: &Arc<Mutex<AuditStore>>,
    trace: &PtcExecutionTrace,
    outcome_kind: &str,
    session_id: &SessionId,
) {
    let Ok(audit) = audit_db.lock() else {
        return;
    };
    let now_ns = SystemClock.now_ns();
    let payload_jcs = to_jcs(&serde_json::json!({
        "event": "ptc_run",
        "exec_id": trace.exec_id,
        "session_id": hex_lower(&session_id.0),
        "outcome": outcome_kind,
        "host_calls_used": trace.host_calls_used,
        "redacted_hits": trace.redacted_hits,
    }))
    .unwrap_or_else(|_| "{}".to_owned());
    let ext_jcs = to_jcs(&serde_json::json!({
        "script_sha256": hex_lower(&trace.script_sha256.0),
        "vm_ops_used": trace.vm_ops_used,
        "host_calls_used": trace.host_calls_used,
        "peak_heap_bytes": trace.peak_heap_bytes,
        "wall_ms": trace.wall_ms,
        "taint_rank_in": format!("{:?}", trace.taint_rank_in),
        "taint_rank_out": format!("{:?}", trace.taint_rank_out),
        "outcome_kind": outcome_kind,
        "rule_id": trace.rule_id,
        "redacted_hits": trace.redacted_hits,
    }))
    .unwrap_or_else(|_| "{}".to_owned());

    let entry = AuditOutboxEntry {
        outbox_seq: OutboxSeq(0),
        event_id: uuid::Uuid::now_v7(),
        category: AuditCategory::WorkerHealth,
        actor: "srxd:ptc".to_owned(),
        payload_jcs,
        created_ns: now_ns,
    };
    let _ = audit.append_event_with_ext(&entry, &ext_jcs);

    let receipt_id = uuid::Uuid::now_v7();
    let idemp = *receipt_id.as_bytes();
    let _ = audit.record_compute_receipt(&SwarmComputeReceiptInput {
        receipt_id,
        idempotency_key: IdempotencyKey(idemp),
        leg_id: format!("ptc_{}", trace.exec_id),
        request_digest: Sha256Digest(trace.script_sha256.0),
        change_id: srx_kernel::ChangeId(idemp),
        class: "ptc".to_owned(),
        target_id: "srx-wasm".to_owned(),
        target_kind: "local_worker".to_owned(),
        platform_os: std::env::consts::OS.to_owned(),
        platform_arch: std::env::consts::ARCH.to_owned(),
        input_digest: Sha256Digest(trace.script_sha256.0),
        output_digest: Some(Sha256Digest(trace.script_sha256.0)),
        exit_code: Some(if outcome_kind == "completed" { 0 } else { 1 }),
        availability_hold: false,
        duration_ms: trace.wall_ms,
        llm_ms: 0,
        remote_compute_ms: 0,
        queue_ms: 0,
        human_wait_ms: 0,
        local_tool_ms: trace.wall_ms,
        cost_micro_usd: MicroUsd(0),
        ext_jcs,
        created_ns: now_ns,
    });
}
