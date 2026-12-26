//! Pure-Rust `#![forbid(unsafe_code)]` Programmatic Tool Calling (`srx-ptc`) engine (`FF-039`).

pub mod ast;
pub mod check;
pub mod checkpoint;
pub mod ir;
pub mod lex;
pub mod limits;
pub mod stdlib;
#[cfg(test)]
mod tests;
pub mod vm;

use crate::codemode::{
    CodemodePolicyChecker, CodemodeToolHandler, DefaultCodemodePolicyGate, PtcRuntime,
};
use crate::error::WasmError;
use crate::ptc::ast::parse_program;
use crate::ptc::check::check_program;
use crate::ptc::checkpoint::compute_script_sha256;
use crate::ptc::ir::{PtcEffectHost, PtcHostError, compile_checked, lower_codemode_plan};
use crate::ptc::limits::{PTC_MAX_SCRIPT_BYTES, PtcScriptLimits, limits_from_legacy};
use crate::ptc::vm::{
    execute_program, execute_program_with_checkpoint, resume_program_from_checkpoint,
};
use serde_json::Value;
use srx_policy::{LinearSecretMatcher, PolicyVerdict, redact_json_leaves_in_place};
use srx_proto::ptc::{
    PtcBatchItemError, PtcDiagCode, PtcDiagnostic, PtcScriptOutcome, PtcWorkerBatchRep,
    PtcWorkerBatchReq, PtcWorkerCallReply, PtcWorkerCheckpoint, PtcWorkerDone,
};
use srx_proto::{SessionId, TrustRank};
use srx_wit::{CodemodePlan, CodemodeToolCall, PtcLimits, PtcOutcome, WitCapability};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// Sole `v0.1.0` `0G` pure-Rust `srx-ptc` execution runner.
///
/// Replaces the legacy `CodemodeRunner` and eliminates the `0G` `Suspended` / resume path.
pub struct PtcVmRunner {
    handler: Arc<dyn CodemodeToolHandler>,
    policy: Arc<dyn CodemodePolicyChecker>,
    enabled: bool,
}

/// Outcome returned by `PtcVmRunner::run_script_v2` and `resume_script_v2`.
#[allow(clippy::large_enum_variant)]
pub enum PtcV2Step {
    Done(PtcWorkerDone),
    Suspended(PtcWorkerCheckpoint),
}

impl PtcVmRunner {
    /// Creates an enabled runner backed by `handler` and `policy`.
    pub fn new(
        handler: Arc<dyn CodemodeToolHandler>,
        policy: Arc<dyn CodemodePolicyChecker>,
    ) -> Self {
        Self {
            handler,
            policy,
            enabled: true,
        }
    }

    /// Creates a disabled runner that fails closed with [`WasmError::PtcDisabled`].
    pub fn disabled(handler: Arc<dyn CodemodeToolHandler>) -> Self {
        Self {
            handler,
            policy: Arc::new(DefaultCodemodePolicyGate),
            enabled: false,
        }
    }

    /// Executes one `ptc-js/v1` script or lowered `CodemodePlan` JSON against `host`.
    #[allow(clippy::too_many_arguments)]
    pub fn run_script_0g(
        exec_id: u64,
        script: &str,
        is_codemode_plan_json: bool,
        limits: &PtcScriptLimits,
        allowed_tool_names: Option<&[String]>,
        host: &mut dyn PtcEffectHost,
        cancel: Arc<AtomicBool>,
        cancel_reason: Option<Arc<Mutex<Option<String>>>>,
    ) -> PtcWorkerDone {
        if let Err(err) = limits.validate() {
            return PtcWorkerDone {
                exec_id,
                outcome: PtcScriptOutcome::Failed {
                    diagnostic: limits::scrubbed_diagnostic(
                        PtcDiagCode::E008BudgetExceeded,
                        1,
                        1,
                        0,
                        err.to_string(),
                        "Supply valid PtcScriptLimits within HARD_MAX_PTC_* ceilings.",
                        false,
                    ),
                },
                log_utf8: Vec::new(),
                vm_ops_used: 0,
                peak_heap_bytes: 0,
                completed_calls: Vec::new(),
            };
        }
        if script.len() > PTC_MAX_SCRIPT_BYTES {
            return PtcWorkerDone {
                exec_id,
                outcome: PtcScriptOutcome::BudgetExceeded {
                    kind: "script_bytes".to_owned(),
                },
                log_utf8: Vec::new(),
                vm_ops_used: 0,
                peak_heap_bytes: 0,
                completed_calls: Vec::new(),
            };
        }

        let compiled = if is_codemode_plan_json {
            match serde_json::from_str::<CodemodePlan>(script) {
                Ok(plan) => lower_codemode_plan(&plan),
                Err(e) => Err(limits::scrubbed_diagnostic(
                    PtcDiagCode::E001UnsupportedSyntax,
                    1,
                    1,
                    0,
                    format!("invalid CodemodePlan JSON: {e}"),
                    "Supply a valid CodemodePlan JSON object.",
                    false,
                )),
            }
        } else {
            parse_program(script)
                .and_then(|prog| {
                    check_program(prog, allowed_tool_names, limits.max_parallel_fanout)
                })
                .and_then(|checked| compile_checked(&checked))
        };

        let program = match compiled {
            Ok(p) => p,
            Err(diagnostic) => {
                let outcome = if matches!(
                    diagnostic.code,
                    PtcDiagCode::E004MutationForbidden
                        | PtcDiagCode::E005MixedPromiseAll
                        | PtcDiagCode::E006UndeclaredCapability
                        | PtcDiagCode::E009PolicyBlocked
                        | PtcDiagCode::E010TaintViolation
                ) {
                    PtcScriptOutcome::PolicyBlocked { diagnostic }
                } else if diagnostic.code == PtcDiagCode::E008BudgetExceeded {
                    PtcScriptOutcome::BudgetExceeded {
                        kind: "bytecode_bytes".to_owned(),
                    }
                } else {
                    PtcScriptOutcome::Failed { diagnostic }
                };
                return PtcWorkerDone {
                    exec_id,
                    outcome,
                    log_utf8: Vec::new(),
                    vm_ops_used: 0,
                    peak_heap_bytes: 0,
                    completed_calls: Vec::new(),
                };
            }
        };

        let res = execute_program(exec_id, &program, limits, host, cancel, cancel_reason);
        PtcWorkerDone {
            exec_id,
            outcome: res.outcome,
            log_utf8: res.log_utf8,
            vm_ops_used: res.vm_ops_used,
            peak_heap_bytes: res.peak_heap_bytes,
            completed_calls: res.completed_calls,
        }
    }

    /// Runs a `v0.2.0` script that may suspend into a [`PtcWorkerCheckpoint`].
    #[allow(clippy::too_many_arguments)]
    pub fn run_script_v2(
        exec_id: u64,
        script: &str,
        is_codemode_plan_json: bool,
        limits: &PtcScriptLimits,
        allowed_tool_names: Option<&[String]>,
        host: &mut dyn PtcEffectHost,
        cancel: Arc<AtomicBool>,
        cancel_reason: Option<Arc<Mutex<Option<String>>>>,
    ) -> PtcV2Step {
        let program = match compile_or_done(
            exec_id,
            script,
            is_codemode_plan_json,
            limits,
            allowed_tool_names,
        ) {
            Ok(p) => p,
            Err(done) => return PtcV2Step::Done(*done),
        };
        let sha = compute_script_sha256(script.as_bytes());
        let out = execute_program_with_checkpoint(
            exec_id,
            &program,
            sha,
            limits,
            host,
            cancel,
            cancel_reason,
        );
        map_exec_output(exec_id, out)
    }

    /// Resumes a `v0.2.0` script from a checkpoint and resolved batch reply.
    #[allow(clippy::too_many_arguments)]
    pub fn resume_script_v2(
        exec_id: u64,
        script: &str,
        is_codemode_plan_json: bool,
        limits: &PtcScriptLimits,
        allowed_tool_names: Option<&[String]>,
        checkpoint_bytes: &[u8],
        resolved_batch_rep: PtcWorkerBatchRep,
        host: &mut dyn PtcEffectHost,
        cancel: Arc<AtomicBool>,
        cancel_reason: Option<Arc<Mutex<Option<String>>>>,
    ) -> PtcV2Step {
        let program = match compile_or_done(
            exec_id,
            script,
            is_codemode_plan_json,
            limits,
            allowed_tool_names,
        ) {
            Ok(p) => p,
            Err(done) => return PtcV2Step::Done(*done),
        };
        let sha = compute_script_sha256(script.as_bytes());
        let out = resume_program_from_checkpoint(
            exec_id,
            &program,
            sha,
            limits,
            checkpoint_bytes,
            resolved_batch_rep,
            host,
            cancel,
            cancel_reason,
        );
        map_exec_output(exec_id, out)
    }
}

fn compile_or_done(
    exec_id: u64,
    script: &str,
    is_codemode_plan_json: bool,
    limits: &PtcScriptLimits,
    allowed_tool_names: Option<&[String]>,
) -> Result<crate::ptc::ir::CompiledProgram, Box<PtcWorkerDone>> {
    if let Err(err) = limits.validate() {
        return Err(Box::new(PtcWorkerDone {
            exec_id,
            outcome: PtcScriptOutcome::Failed {
                diagnostic: limits::scrubbed_diagnostic(
                    PtcDiagCode::E008BudgetExceeded,
                    1,
                    1,
                    0,
                    err.to_string(),
                    "Supply valid PtcScriptLimits within HARD_MAX_PTC_* ceilings.",
                    false,
                ),
            },
            log_utf8: Vec::new(),
            vm_ops_used: 0,
            peak_heap_bytes: 0,
            completed_calls: Vec::new(),
        }));
    }
    if script.len() > PTC_MAX_SCRIPT_BYTES {
        return Err(Box::new(PtcWorkerDone {
            exec_id,
            outcome: PtcScriptOutcome::BudgetExceeded {
                kind: "script_bytes".to_owned(),
            },
            log_utf8: Vec::new(),
            vm_ops_used: 0,
            peak_heap_bytes: 0,
            completed_calls: Vec::new(),
        }));
    }
    let compiled = if is_codemode_plan_json {
        match serde_json::from_str::<CodemodePlan>(script) {
            Ok(plan) => lower_codemode_plan(&plan),
            Err(e) => Err(limits::scrubbed_diagnostic(
                PtcDiagCode::E001UnsupportedSyntax,
                1,
                1,
                0,
                format!("invalid CodemodePlan JSON: {e}"),
                "Supply a valid CodemodePlan JSON object.",
                false,
            )),
        }
    } else {
        parse_program(script)
            .and_then(|prog| check_program(prog, allowed_tool_names, limits.max_parallel_fanout))
            .and_then(|checked| compile_checked(&checked))
    };
    compiled.map_err(|diagnostic| {
        let outcome = if matches!(
            diagnostic.code,
            PtcDiagCode::E004MutationForbidden
                | PtcDiagCode::E005MixedPromiseAll
                | PtcDiagCode::E006UndeclaredCapability
                | PtcDiagCode::E009PolicyBlocked
                | PtcDiagCode::E010TaintViolation
        ) {
            PtcScriptOutcome::PolicyBlocked { diagnostic }
        } else if diagnostic.code == PtcDiagCode::E008BudgetExceeded {
            PtcScriptOutcome::BudgetExceeded {
                kind: "bytecode_bytes".to_owned(),
            }
        } else {
            PtcScriptOutcome::Failed { diagnostic }
        };
        Box::new(PtcWorkerDone {
            exec_id,
            outcome,
            log_utf8: Vec::new(),
            vm_ops_used: 0,
            peak_heap_bytes: 0,
            completed_calls: Vec::new(),
        })
    })
}

fn map_exec_output(exec_id: u64, out: crate::ptc::vm::VmExecOutput) -> PtcV2Step {
    if let Some((checkpoint_bytes, pending_call_hash)) = out.checkpoint {
        PtcV2Step::Suspended(PtcWorkerCheckpoint {
            exec_id,
            checkpoint_bytes,
            pending_call_hash,
            log_utf8: out.result.log_utf8,
            vm_ops_used: out.result.vm_ops_used,
            peak_heap_bytes: out.result.peak_heap_bytes,
            completed_calls: out.result.completed_calls,
        })
    } else {
        PtcV2Step::Done(PtcWorkerDone {
            exec_id,
            outcome: out.result.outcome,
            log_utf8: out.result.log_utf8,
            vm_ops_used: out.result.vm_ops_used,
            peak_heap_bytes: out.result.peak_heap_bytes,
            completed_calls: out.result.completed_calls,
        })
    }
}

struct InProcessHost {
    session_id: SessionId,
    handler: Arc<dyn CodemodeToolHandler>,
    policy: Arc<dyn CodemodePolicyChecker>,
    next_slot_id: u32,
}

impl PtcEffectHost for InProcessHost {
    fn dispatch_batch(
        &mut self,
        req: PtcWorkerBatchReq,
    ) -> Result<PtcWorkerBatchRep, PtcHostError> {
        let mut batch_errors = Vec::new();
        let mut decoded_calls = Vec::with_capacity(req.calls.len());

        // Preflight policy checks across every item before dispatching any tool call.
        for (idx, item) in req.calls.iter().enumerate() {
            let args_json: Value = serde_json::from_slice(&item.args_json)
                .map_err(|e| PtcHostError::Protocol(format!("invalid args JSON: {e}")))?;
            let full_name = match &item.server_id {
                Some(srv) => format!("{srv}__{}", item.tool_name),
                None => item.tool_name.clone(),
            };
            let step_id = format!("b{}i{idx}", req.batch_id);
            let call = CodemodeToolCall {
                call_id: format!("exec{}:{step_id}", req.exec_id),
                step_id,
                capability: WitCapability::ToolInvoke {
                    tool_name: full_name.clone(),
                },
                tool_name: full_name.clone(),
                args_json,
            };
            match self.policy.check_step(self.session_id, &call) {
                PolicyVerdict::Permit => decoded_calls.push(call),
                PolicyVerdict::Forbid { rule_id } => {
                    let code = if rule_id == "ptc-mutation-forbidden" {
                        PtcDiagCode::E004MutationForbidden
                    } else {
                        PtcDiagCode::E009PolicyBlocked
                    };
                    batch_errors.push(PtcBatchItemError {
                        index: u32::try_from(idx).unwrap_or(u32::MAX),
                        tool_name: full_name,
                        code,
                        rule_id,
                    });
                }
                PolicyVerdict::RequireApproval { .. } => {
                    batch_errors.push(PtcBatchItemError {
                        index: u32::try_from(idx).unwrap_or(u32::MAX),
                        tool_name: full_name,
                        code: PtcDiagCode::E004MutationForbidden,
                        rule_id: "ptc-mutation-forbidden".to_owned(),
                    });
                }
                PolicyVerdict::RequireDeclassification { rule_id, .. } => {
                    batch_errors.push(PtcBatchItemError {
                        index: u32::try_from(idx).unwrap_or(u32::MAX),
                        tool_name: full_name,
                        code: PtcDiagCode::E010TaintViolation,
                        rule_id,
                    });
                }
            }
        }

        if !batch_errors.is_empty() {
            let primary = &batch_errors[0];
            let mut diag = limits::scrubbed_diagnostic(
                primary.code,
                1,
                1,
                0,
                primary.rule_id.clone(),
                "Remove blocked or mutating calls from execute_code.",
                false,
            );
            diag.batch_errors = batch_errors;
            return Ok(PtcWorkerBatchRep {
                exec_id: req.exec_id,
                batch_id: req.batch_id,
                replies: Vec::new(),
                redacted_hits: 0,
                policy_abort: Some(diag),
            });
        }

        let mut replies = Vec::with_capacity(decoded_calls.len());
        let mut total_hits = 0u32;
        for call in decoded_calls {
            match self.handler.invoke_tool(&call) {
                Ok(mut val) => {
                    let hits = redact_json_leaves_in_place(&LinearSecretMatcher::new(), &mut val);
                    total_hits = total_hits.saturating_add(hits);
                    let json_utf8 = serde_json::to_vec(&val)
                        .map_err(|e| PtcHostError::Protocol(format!("serialize reply: {e}")))?;
                    let slot_id = self.next_slot_id;
                    self.next_slot_id = self.next_slot_id.saturating_add(1);
                    replies.push(PtcWorkerCallReply::Inline {
                        json_utf8,
                        slot_id,
                        trust_rank: TrustRank::ToolOutput,
                    });
                }
                Err(WasmError::GuestTrap(msg)) => {
                    replies.push(PtcWorkerCallReply::ToolError {
                        message: msg,
                        retryable: true,
                    });
                }
                Err(other) => {
                    replies.push(PtcWorkerCallReply::ToolError {
                        message: other.to_string(),
                        retryable: false,
                    });
                }
            }
        }

        Ok(PtcWorkerBatchRep {
            exec_id: req.exec_id,
            batch_id: req.batch_id,
            replies,
            redacted_hits: total_hits,
            policy_abort: None,
        })
    }
}

fn map_diag_to_error(diag: PtcDiagnostic) -> WasmError {
    match diag.code {
        PtcDiagCode::E006UndeclaredCapability => WasmError::UndeclaredCapability(diag.message),
        PtcDiagCode::E008BudgetExceeded => WasmError::MemoryLimitExceeded,
        _ => WasmError::GuestTrap(format!("{}: {}", diag.code.as_str(), diag.message)),
    }
}

impl PtcRuntime for PtcVmRunner {
    fn run_script(
        &self,
        session_id: SessionId,
        script: &str,
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError> {
        if !self.enabled {
            return Err(WasmError::PtcDisabled);
        }
        let vm_limits = limits_from_legacy(limits)?;
        if script.len() > PTC_MAX_SCRIPT_BYTES || (script.len() as u64) > vm_limits.max_heap_bytes {
            return Err(WasmError::MemoryLimitExceeded);
        }

        // Auto-detect CodemodePlan JSON when script starts with '{'.
        let is_plan = script.trim_start().starts_with('{')
            && serde_json::from_str::<CodemodePlan>(script).is_ok();

        let mut host = InProcessHost {
            session_id,
            handler: Arc::clone(&self.handler),
            policy: Arc::clone(&self.policy),
            next_slot_id: 1,
        };
        let done = Self::run_script_0g(
            1,
            script,
            is_plan,
            &vm_limits,
            None,
            &mut host,
            Arc::new(AtomicBool::new(false)),
            None,
        );

        match done.outcome {
            PtcScriptOutcome::Completed { output_json } => Ok(PtcOutcome::Completed {
                output_json,
                steps_used: done.completed_calls.len() as u64,
            }),
            PtcScriptOutcome::PolicyBlocked { diagnostic } => {
                let reason = diagnostic
                    .batch_errors
                    .first()
                    .map_or(diagnostic.message, |e| e.rule_id.clone());
                Ok(PtcOutcome::PolicyBlocked { reason })
            }
            PtcScriptOutcome::BudgetExceeded { kind } => Ok(PtcOutcome::BudgetExceeded { kind }),
            PtcScriptOutcome::Cancelled { reason } => Err(WasmError::GuestTrap(reason)),
            PtcScriptOutcome::Failed { diagnostic } => Err(map_diag_to_error(diagnostic)),
            PtcScriptOutcome::Suspended { tool_name, .. } => Err(WasmError::PolicyDenied(format!(
                "PTC checkpoint suspend for {tool_name} is disabled until Phase 2"
            ))),
        }
    }

    fn resume_checkpoint(
        &self,
        _session_id: SessionId,
        _checkpoint_bytes: &[u8],
        _host_reply_json: &[u8],
        _limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError> {
        Err(WasmError::PolicyDenied(
            "PTC checkpoint resume is disabled in v0.1.0 0G".to_owned(),
        ))
    }
}
