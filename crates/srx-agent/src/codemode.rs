//! Binary `srx-proto::ptc` Programmatic Tool Calling client for `srx-agent`.
//!
//! Keeps zero `srx-wasm`, `wasmtime`, or `srx-wit` linkage inside `srx-agent`.

use crate::goal::digest_hex;
use crate::prompt::cached_secret_matcher;
use crate::{AgentError, BlobDigest, GrammarConstraint, MemoryCasStore};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use srx_policy::SecretMatcher;
use srx_proto::ptc::{
    HARD_MAX_PTC_OUTPUT_BYTES, McpSearchReq, PTC_MAX_LOG_BYTES, PTC_MAX_SCRIPT_BYTES, PtcCancelReq,
    PtcDiagCode, PtcDiagnostic, PtcResumeReq, PtcRunRep, PtcRunReq, PtcScriptOutcome, PtcStatusRep,
    PtcStatusReq, TurnRollbackHandle,
};
use srx_proto::{MAX_FRAME_BYTES, TrustRank};

/// Maximum binary `postcard` frame size accepted for `srx-agent <-> srxd` PTC RPCs.
pub const MAX_PTC_RPC_PAYLOAD_BYTES: usize = MAX_FRAME_BYTES;

/// Default inline `ToolOutputEnvelope` byte cap before `CAS` spill (`4 KiB`).
pub const DEFAULT_PTC_OUTPUT_BYTES: usize = 4 * 1024;

const fn is_bidi_or_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

fn check_clean_metadata(field: &str, value: &str) -> Result<(), AgentError> {
    if value
        .chars()
        .any(|c| c.is_control() || is_bidi_or_invisible(c))
    {
        return Err(AgentError::PolicyDenied {
            reason: format!("{field} contains control or invisible format character"),
        });
    }
    if cached_secret_matcher().redact(value).1 > 0 {
        return Err(AgentError::SecretBlocked);
    }
    Ok(())
}

/// Stateless validator, binary `postcard` encoder, and secret-scrubbing decoder for `srx-proto::ptc`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AgentCodemodeClient;

impl AgentCodemodeClient {
    /// Creates a new stateless PTC IPC client.
    pub const fn new() -> Self {
        Self
    }

    /// Validates `req` limits, UTF-8 script bounds, capabilities, and secret hygiene, then encodes
    /// a binary `postcard` payload for `CMD_PTC_RUN` (`0x0330`).
    pub fn encode_run_req(&self, req: &PtcRunReq) -> Result<Vec<u8>, AgentError> {
        req.validate().map_err(|reason| AgentError::PolicyDenied {
            reason: format!("invalid PtcRunReq: {reason}"),
        })?;
        if req.script_utf8.len() > PTC_MAX_SCRIPT_BYTES {
            return Err(AgentError::PolicyDenied {
                reason: format!("script_utf8 exceeds {PTC_MAX_SCRIPT_BYTES} bytes"),
            });
        }
        let script =
            std::str::from_utf8(&req.script_utf8).map_err(|_| AgentError::PolicyDenied {
                reason: "script_utf8 must be valid UTF-8".to_owned(),
            })?;
        if script.contains('\0') {
            return Err(AgentError::PolicyDenied {
                reason: "script_utf8 contains NUL byte".to_owned(),
            });
        }
        let matcher = cached_secret_matcher();
        if matcher.redact(script).1 > 0 {
            return Err(AgentError::SecretBlocked);
        }
        for cap in &req.declared_capabilities {
            check_clean_metadata("declared_capability", cap)?;
        }
        encode_postcard_bounded("PtcRunReq", req)
    }

    /// Validates and encodes a [`PtcResumeReq`] payload for `CMD_PTC_RESUME` (`0x0331`).
    pub fn encode_resume_req(&self, req: &PtcResumeReq) -> Result<Vec<u8>, AgentError> {
        req.validate().map_err(|reason| AgentError::PolicyDenied {
            reason: format!("invalid PtcResumeReq: {reason}"),
        })?;
        encode_postcard_bounded("PtcResumeReq", req)
    }

    /// Encodes a [`PtcCancelReq`] payload for `CMD_PTC_CANCEL` (`0x0332`).
    pub fn encode_cancel_req(&self, req: &PtcCancelReq) -> Result<Vec<u8>, AgentError> {
        encode_postcard_bounded("PtcCancelReq", req)
    }

    /// Encodes a [`PtcStatusReq`] payload for `CMD_PTC_STATUS` (`0x0333`).
    pub fn encode_status_req(&self, req: &PtcStatusReq) -> Result<Vec<u8>, AgentError> {
        encode_postcard_bounded("PtcStatusReq", req)
    }

    /// Validates and encodes an [`McpSearchReq`] payload for `CMD_MCP_SEARCH` (`0x0339`).
    pub fn encode_mcp_search_req(&self, req: &McpSearchReq) -> Result<Vec<u8>, AgentError> {
        req.validate().map_err(|reason| AgentError::PolicyDenied {
            reason: format!("invalid McpSearchReq: {reason}"),
        })?;
        check_clean_metadata("query", &req.query)?;
        encode_postcard_bounded("McpSearchReq", req)
    }

    /// Decodes a bounded binary `postcard` [`PtcRunRep`], rejects non-UTF-8 completed output,
    /// and scrubs secrets across output, diagnostics, and `log_utf8` (capping `log_utf8` to `4 KiB`).
    pub fn decode_run_rep(&self, raw: &[u8]) -> Result<PtcRunRep, AgentError> {
        if raw.len() > MAX_PTC_RPC_PAYLOAD_BYTES {
            return Err(AgentError::TransportFailed {
                detail: format!(
                    "PtcRunRep frame {} exceeds {MAX_PTC_RPC_PAYLOAD_BYTES} bytes",
                    raw.len()
                ),
            });
        }
        let (mut rep, rest): (PtcRunRep, &[u8]) =
            postcard::take_from_bytes(raw).map_err(|e| AgentError::TransportFailed {
                detail: format!("decode PtcRunRep failed: {e}"),
            })?;
        if !rest.is_empty() {
            return Err(AgentError::TransportFailed {
                detail: "trailing bytes in PtcRunRep payload".to_owned(),
            });
        }
        if let PtcScriptOutcome::Completed { ref output_json } = rep.outcome
            && std::str::from_utf8(output_json).is_err()
        {
            return Err(AgentError::PolicyDenied {
                reason: "completed output_json must be valid UTF-8".to_owned(),
            });
        }
        scrub_ptc_run_rep(&mut rep);
        Ok(rep)
    }
}

fn encode_postcard_bounded<T: Serialize>(label: &str, msg: &T) -> Result<Vec<u8>, AgentError> {
    let encoded = postcard::to_stdvec(msg).map_err(|e| AgentError::TransportFailed {
        detail: format!("encode {label} failed: {e}"),
    })?;
    if encoded.len() > MAX_PTC_RPC_PAYLOAD_BYTES {
        return Err(AgentError::TransportFailed {
            detail: format!(
                "{label} payload {} exceeds {MAX_PTC_RPC_PAYLOAD_BYTES} bytes",
                encoded.len()
            ),
        });
    }
    Ok(encoded)
}

/// Scrubs secrets recursively in place and truncates `log_utf8` to `PTC_MAX_LOG_BYTES`.
pub(crate) fn scrub_ptc_run_rep(rep: &mut PtcRunRep) {
    let matcher = cached_secret_matcher();
    let mut extra_hits = 0u32;

    let scrub_diag = |diag: &mut PtcDiagnostic, hits: &mut u32| {
        let (msg, h1) = matcher.redact(&diag.message);
        diag.message = msg;
        *hits = hits.saturating_add(h1);
        let (hint, h2) = matcher.redact(&diag.fix_hint);
        diag.fix_hint = hint;
        *hits = hits.saturating_add(h2);
        for item in &mut diag.batch_errors {
            let (tool, ht) = matcher.redact(&item.tool_name);
            item.tool_name = tool;
            *hits = hits.saturating_add(ht);
            let (rule, hr) = matcher.redact(&item.rule_id);
            item.rule_id = rule;
            *hits = hits.saturating_add(hr);
        }
        for call in &mut diag.completed_calls {
            let (tool, ht) = matcher.redact(&call.tool_name);
            call.tool_name = tool;
            *hits = hits.saturating_add(ht);
        }
    };

    match &mut rep.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            if let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(output_json) {
                let (clean, h) = srx_policy::redact_json_value(matcher, &parsed);
                extra_hits = extra_hits.saturating_add(h);
                if let Ok(bytes) = serde_json::to_vec(&clean) {
                    *output_json = bytes;
                }
            } else {
                let lossy = String::from_utf8_lossy(output_json);
                let (clean, h) = matcher.redact(&lossy);
                extra_hits = extra_hits.saturating_add(h);
                *output_json = clean.into_bytes();
            }
        }
        PtcScriptOutcome::Failed { diagnostic }
        | PtcScriptOutcome::PolicyBlocked { diagnostic } => {
            scrub_diag(diagnostic, &mut extra_hits);
        }
        PtcScriptOutcome::BudgetExceeded { kind } => {
            let (clean, h) = matcher.redact(kind);
            *kind = clean;
            extra_hits = extra_hits.saturating_add(h);
        }
        PtcScriptOutcome::Cancelled { reason } => {
            let (clean, h) = matcher.redact(reason);
            *reason = clean;
            extra_hits = extra_hits.saturating_add(h);
        }
        PtcScriptOutcome::Suspended {
            tool_name,
            server_id,
            resource_path,
            reason,
            ..
        } => {
            let (clean_tool, ht) = matcher.redact(tool_name);
            *tool_name = clean_tool;
            extra_hits = extra_hits.saturating_add(ht);
            if let Some(srv) = server_id {
                let (clean_srv, hs) = matcher.redact(srv);
                *srv = clean_srv;
                extra_hits = extra_hits.saturating_add(hs);
            }
            let (clean_path, hp) = matcher.redact(resource_path);
            *resource_path = clean_path;
            extra_hits = extra_hits.saturating_add(hp);
            let (clean_reason, hr) = matcher.redact(reason);
            *reason = clean_reason;
            extra_hits = extra_hits.saturating_add(hr);
        }
    }

    let raw_log = String::from_utf8_lossy(&rep.log_utf8);
    let (clean_log, log_hits) = matcher.redact(&raw_log);
    extra_hits = extra_hits.saturating_add(log_hits);
    rep.log_utf8 = truncate_utf8(&clean_log, PTC_MAX_LOG_BYTES)
        .as_bytes()
        .to_vec();

    if let Some(ref mut rule_id) = rep.trace.rule_id {
        let (clean, h) = matcher.redact(rule_id);
        *rule_id = clean;
        extra_hits = extra_hits.saturating_add(h);
    }
    for call in &mut rep.trace.completed_calls {
        let (tool, h) = matcher.redact(&call.tool_name);
        call.tool_name = tool;
        extra_hits = extra_hits.saturating_add(h);
    }
    for path in &mut rep.trace.rolled_back_paths {
        let (clean, h) = matcher.redact(path);
        *path = clean;
        extra_hits = extra_hits.saturating_add(h);
    }
    if let Some(ref mut handle) = rep.trace.rollback_handle {
        for entry in &mut handle.entries {
            let (clean, h) = matcher.redact(&entry.rel_path);
            entry.rel_path = clean;
            extra_hits = extra_hits.saturating_add(h);
        }
    }
    rep.trace.redacted_hits = rep.trace.redacted_hits.saturating_add(extra_hits);
}

fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Async dispatch boundary separating `srx-agent` from `srxd`'s confined `srx-wasm` supervisor.
#[async_trait]
pub trait PtcDispatcher: Send + Sync + 'static {
    /// Executes one validated [`PtcRunReq`] inside `srxd`.
    async fn run_ptc(&self, req: PtcRunReq) -> Result<PtcRunRep, AgentError>;
    /// Requests cancellation of an active PTC run (`CMD_PTC_CANCEL`).
    async fn cancel_ptc(&self, req: PtcCancelReq) -> Result<bool, AgentError>;
    /// Queries active worker status and resource meters (`CMD_PTC_STATUS`).
    async fn status_ptc(&self, req: PtcStatusReq) -> Result<PtcStatusRep, AgentError>;
    /// Resumes a suspended `v0.2.0` PTC checkpoint (`CMD_PTC_RESUME`).
    async fn resume_ptc(&self, _req: PtcResumeReq) -> Result<PtcRunRep, AgentError> {
        Err(AgentError::TransportFailed {
            detail: "CMD_PTC_RESUME unsupported by dispatcher".to_owned(),
        })
    }
}

#[async_trait]
impl PtcDispatcher for crate::ipc::AgentIpcClient {
    async fn run_ptc(&self, req: PtcRunReq) -> Result<PtcRunRep, AgentError> {
        self.ptc_run(&req).await
    }

    async fn cancel_ptc(&self, req: PtcCancelReq) -> Result<bool, AgentError> {
        self.ptc_cancel(&req).await
    }

    async fn status_ptc(&self, req: PtcStatusReq) -> Result<PtcStatusRep, AgentError> {
        self.ptc_status(&req).await
    }

    async fn resume_ptc(&self, req: PtcResumeReq) -> Result<PtcRunRep, AgentError> {
        self.ptc_resume(&req).await
    }
}

/// Returns a syntax-only [`GrammarConstraint::Ebnf`] for local `ptc-js/v1` models without
/// introducing an `srx-llm` dependency edge inside `srx-agent`.
#[must_use]
pub fn ptc_local_grammar_constraint(grammar_lark: Option<&str>) -> GrammarConstraint {
    match grammar_lark.map(str::trim).filter(|g| !g.is_empty()) {
        Some(g) => GrammarConstraint::Ebnf(g.to_owned()),
        None => GrammarConstraint::None,
    }
}

/// Virtualized outer output returned by `execute_code` with `CAS` spill handles (`design/ptc.md` §6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolOutputEnvelope {
    pub tool: String,
    pub ok: bool,
    pub fallback_direct_tools: bool,
    pub inline_json: String,
    pub truncated: bool,
    pub output_cas_digest: Option<BlobDigest>,
    pub output_byte_len: u64,
    pub trace_cas_digest: Option<BlobDigest>,
    pub log_buf: String,
    pub taint_rank: TrustRank,
    pub diagnostic: Option<PtcDiagnostic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollback_handle: Option<TurnRollbackHandle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rolled_back_paths: Vec<String>,
}

/// Wraps a scrubbed [`PtcRunRep`] inside a bounded [`ToolOutputEnvelope`], spilling full output
/// (when above `max_output_bytes`) and [`PtcExecutionTrace`] into `cas`.
pub fn build_ptc_output_envelope(
    rep: &PtcRunRep,
    max_output_bytes: usize,
    cas: &MemoryCasStore,
    fallback_direct_tools: bool,
) -> Result<ToolOutputEnvelope, AgentError> {
    let mut scrubbed = rep.clone();
    scrub_ptc_run_rep(&mut scrubbed);

    let cap = max_output_bytes.clamp(1, HARD_MAX_PTC_OUTPUT_BYTES as usize);
    let trace_json = serde_json::to_vec(&scrubbed.trace).map_err(|e| AgentError::GoalHalted {
        reason: format!("serialize PtcExecutionTrace failed: {e}"),
    })?;
    let trace_cas_digest = Some(cas.put_sync(&trace_json)?);
    let log_buf = truncate_utf8(
        &String::from_utf8_lossy(&scrubbed.log_utf8),
        PTC_MAX_LOG_BYTES,
    )
    .to_owned();
    let rollback_handle = scrubbed.trace.rollback_handle.clone();
    let rolled_back_paths = scrubbed.trace.rolled_back_paths.clone();

    match scrubbed.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            let full_text = String::from_utf8_lossy(&output_json);
            let output_byte_len = output_json.len() as u64;
            if output_json.len() <= cap {
                Ok(ToolOutputEnvelope {
                    tool: "execute_code".to_owned(),
                    ok: true,
                    inline_json: full_text.into_owned(),
                    truncated: false,
                    output_cas_digest: None,
                    output_byte_len,
                    trace_cas_digest,
                    log_buf,
                    taint_rank: scrubbed.trace.taint_rank_out,
                    diagnostic: None,
                    fallback_direct_tools: false,
                    rollback_handle,
                    rolled_back_paths,
                })
            } else {
                let digest = cas.put_sync(&output_json)?;
                let short = &digest_hex(&digest.0.0)[..16];
                let preview = truncate_utf8(&full_text, cap);
                let marker = format!(
                    "\n[truncated; full output in cas={short} bytes={output_byte_len}; inspect with read_cas_span]"
                );
                let inline_json = if marker.len() >= cap {
                    truncate_utf8(&marker, cap).to_owned()
                } else {
                    let head_budget = cap - marker.len();
                    format!("{}{marker}", truncate_utf8(preview, head_budget))
                };
                Ok(ToolOutputEnvelope {
                    tool: "execute_code".to_owned(),
                    ok: true,
                    inline_json,
                    truncated: true,
                    output_cas_digest: Some(digest),
                    output_byte_len,
                    trace_cas_digest,
                    log_buf,
                    taint_rank: scrubbed.trace.taint_rank_out,
                    diagnostic: None,
                    fallback_direct_tools: false,
                    rollback_handle,
                    rolled_back_paths,
                })
            }
        }
        PtcScriptOutcome::Failed { diagnostic }
        | PtcScriptOutcome::PolicyBlocked { diagnostic } => {
            let msg = format!("{}: {}", diagnostic.code.as_str(), diagnostic.message);
            Ok(ToolOutputEnvelope {
                tool: "execute_code".to_owned(),
                ok: false,
                inline_json: truncate_utf8(&msg, cap).to_owned(),
                truncated: msg.len() > cap,
                output_cas_digest: None,
                output_byte_len: msg.len() as u64,
                trace_cas_digest,
                log_buf,
                taint_rank: scrubbed.trace.taint_rank_out,
                diagnostic: Some(diagnostic),
                fallback_direct_tools,
                rollback_handle,
                rolled_back_paths,
            })
        }
        PtcScriptOutcome::BudgetExceeded { kind } => {
            let msg = format!("{}: {kind}", PtcDiagCode::E008BudgetExceeded.as_str());
            Ok(ToolOutputEnvelope {
                tool: "execute_code".to_owned(),
                ok: false,
                inline_json: truncate_utf8(&msg, cap).to_owned(),
                truncated: msg.len() > cap,
                output_cas_digest: None,
                output_byte_len: msg.len() as u64,
                trace_cas_digest,
                log_buf,
                taint_rank: scrubbed.trace.taint_rank_out,
                diagnostic: None,
                fallback_direct_tools: false,
                rollback_handle,
                rolled_back_paths,
            })
        }
        PtcScriptOutcome::Cancelled { reason } => {
            let msg = format!("cancelled: {reason}");
            Ok(ToolOutputEnvelope {
                tool: "execute_code".to_owned(),
                ok: false,
                inline_json: truncate_utf8(&msg, cap).to_owned(),
                truncated: msg.len() > cap,
                output_cas_digest: None,
                output_byte_len: msg.len() as u64,
                trace_cas_digest,
                log_buf,
                taint_rank: scrubbed.trace.taint_rank_out,
                diagnostic: None,
                fallback_direct_tools: false,
                rollback_handle,
                rolled_back_paths,
            })
        }
        PtcScriptOutcome::Suspended {
            tool_name, reason, ..
        } => {
            let msg = format!("suspended awaiting approval for {tool_name}: {reason}");
            Ok(ToolOutputEnvelope {
                tool: "execute_code".to_owned(),
                ok: false,
                inline_json: truncate_utf8(&msg, cap).to_owned(),
                truncated: msg.len() > cap,
                output_cas_digest: None,
                output_byte_len: msg.len() as u64,
                trace_cas_digest,
                log_buf,
                taint_rank: scrubbed.trace.taint_rank_out,
                diagnostic: None,
                fallback_direct_tools: false,
                rollback_handle,
                rolled_back_paths,
            })
        }
    }
}

#[cfg(test)]
mod ptc_v2_tests {
    use super::*;
    use srx_proto::{ContentDigest, SessionId};

    #[test]
    fn encode_resume_req_validates_and_local_grammar_helper_trims() {
        let client = AgentCodemodeClient::new();
        let valid = PtcResumeReq {
            checkpoint_id: [0x11; 16],
            session_id: SessionId([0x22; 16]),
            approval_nonce: [0x33; 32],
            approved: true,
            approval_receipt: None,
            declassification: None,
        };
        let bytes = client
            .encode_resume_req(&valid)
            .unwrap_or_else(|e| panic!("encode valid resume failed: {e}"));
        let decoded: PtcResumeReq =
            postcard::from_bytes(&bytes).unwrap_or_else(|e| panic!("decode failed: {e}"));
        assert_eq!(decoded, valid);

        let invalid = PtcResumeReq {
            checkpoint_id: [0u8; 16],
            ..valid
        };
        assert!(client.encode_resume_req(&invalid).is_err());

        assert_eq!(ptc_local_grammar_constraint(None), GrammarConstraint::None);
        assert_eq!(
            ptc_local_grammar_constraint(Some("   ")),
            GrammarConstraint::None
        );
        assert_eq!(
            ptc_local_grammar_constraint(Some("start: \"ok\"")),
            GrammarConstraint::Ebnf("start: \"ok\"".to_owned())
        );

        let _ = ContentDigest([0u8; 32]);
    }

    #[test]
    fn build_ptc_output_envelope_redacts_rollback_paths_and_persisted_trace() {
        let secret = "ghp_1234567890abcdef1234567890abcdef1234";
        let sid = SessionId([0x44; 16]);
        let rep = PtcRunRep {
            outcome: PtcScriptOutcome::Completed {
                output_json: br#"{"ok":true}"#.to_vec(),
            },
            log_utf8: Vec::new(),
            trace: srx_proto::ptc::PtcExecutionTrace {
                exec_id: 9,
                script_sha256: ContentDigest([0xAA; 32]),
                vm_ops_used: 1,
                host_calls_used: 1,
                peak_heap_bytes: 64,
                wall_ms: 2,
                taint_rank_in: TrustRank::VerifiedArtifact,
                taint_rank_out: TrustRank::UntrustedExternal,
                rule_id: None,
                redacted_hits: 0,
                completed_calls: Vec::new(),
                rolled_back_paths: vec![format!("tmp/{secret}.rs")],
                rollback_handle: Some(TurnRollbackHandle {
                    exec_id: 9,
                    session_id: sid,
                    entries: vec![srx_proto::ptc::PtcPreimageEntry {
                        rel_path: format!("src/{secret}.rs"),
                        pre_digest: None,
                        post_digest: None,
                    }],
                }),
            },
        };
        let cas = MemoryCasStore::default();
        let env = build_ptc_output_envelope(&rep, 1024, &cas, false)
            .unwrap_or_else(|e| panic!("build envelope failed: {e}"));
        assert!(!env.rolled_back_paths[0].contains(secret));
        let handle = env
            .rollback_handle
            .as_ref()
            .unwrap_or_else(|| panic!("expected rollback handle"));
        assert!(!handle.entries[0].rel_path.contains(secret));

        let trace_digest = env
            .trace_cas_digest
            .unwrap_or_else(|| panic!("expected trace CAS digest"));
        let trace_bytes = cas
            .read_span_sync(trace_digest, 0, cas.total_bytes() as u32)
            .unwrap_or_else(|e| panic!("read trace from CAS failed: {e}"));
        let trace_str = String::from_utf8_lossy(&trace_bytes);
        assert!(!trace_str.contains(secret));
        let persisted: srx_proto::ptc::PtcExecutionTrace = serde_json::from_slice(&trace_bytes)
            .unwrap_or_else(|e| panic!("parse persisted trace failed: {e}"));
        assert!(persisted.redacted_hits >= 2);
    }
}
