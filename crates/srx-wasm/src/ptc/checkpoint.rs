//! Bounded `postcard` VM checkpoint serialization for `v0.2.0` PTC suspend/resume.

use crate::ptc::lex::Span;
use crate::ptc::limits::{MAX_CALL_DEPTH, MAX_TRY_CATCHES, PtcScriptLimits};
use crate::ptc::stdlib::{FuelMeter, HeapMeter, TaggedVal};
use crate::ptc::vm::{CallFrame, IterState, LoopFrame, ScopeVar, TryFrame};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::TrustRank;
use srx_proto::ptc::{PTC_MAX_CHECKPOINT_BYTES, PtcCallSummary, PtcOrigin, PtcWorkerBatchReq};
use std::collections::BTreeMap;

/// Frozen wire schema version for [`PtcVmCheckpoint`].
pub const PTC_VM_CHECKPOINT_SCHEMA_VERSION: u32 = 1;

/// Continuation describing where a suspended batch reply lands upon VM resume.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum PendingContinuation {
    /// Single `await tools.call(...)` result pushed onto the VM operand stack.
    PushSingle { span: Span, tool_names: Vec<String> },
    /// `await Promise.all(...)` array result pushed onto the VM operand stack.
    PushArray { span: Span, tool_names: Vec<String> },
}

impl PendingContinuation {
    /// Returns the source span associated with the suspended yield instruction.
    pub const fn span(&self) -> Span {
        match self {
            Self::PushSingle { span, .. } | Self::PushArray { span, .. } => *span,
        }
    }

    /// Consumes the continuation into `(is_array, span, tool_names)`.
    pub fn into_parts(self) -> (bool, Span, Vec<String>) {
        match self {
            Self::PushSingle { span, tool_names } => (false, span, tool_names),
            Self::PushArray { span, tool_names } => (true, span, tool_names),
        }
    }
}

/// Complete deterministic snapshot of a suspended `srx-ptc` VM instance.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PtcVmCheckpoint {
    pub schema_version: u32,
    pub script_sha256: [u8; 32],
    pub pending_call_hash: [u8; 32],
    pub ip: usize,
    pub stack: Vec<TaggedVal>,
    pub(crate) scopes: Vec<BTreeMap<u32, ScopeVar>>,
    pub plan_slots: BTreeMap<u32, TaggedVal>,
    pub(crate) frames: Vec<CallFrame>,
    pub(crate) loops: Vec<LoopFrame>,
    pub(crate) iters: Vec<IterState>,
    pub(crate) tries: Vec<TryFrame>,
    pub pc_taint: Vec<(PtcOrigin, TrustRank)>,
    pub control_latch: (PtcOrigin, TrustRank),
    pub heap: HeapMeter,
    pub fuel: FuelMeter,
    pub active_bindings: usize,
    pub host_calls_used: u32,
    pub batch_id: u32,
    pub try_catches_used: u32,
    pub global_min_trust: TrustRank,
    pub completed_calls: Vec<PtcCallSummary>,
    pub log_buf: Vec<u8>,
    pub redacted_hits: u32,
    pub pending: PendingContinuation,
}

/// Computes canonical SHA-256 digest of UTF-8 script bytes.
pub fn compute_script_sha256(script: &[u8]) -> [u8; 32] {
    let out = Sha256::digest(script);
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

/// Computes canonical SHA-256 digest of one serialized [`PtcWorkerBatchReq`].
pub fn compute_pending_call_hash(req: &PtcWorkerBatchReq) -> Result<[u8; 32], String> {
    let bytes = postcard::to_allocvec(req).map_err(|e| format!("encode pending batch: {e}"))?;
    let out = Sha256::digest(&bytes);
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    Ok(arr)
}

/// Encodes a [`PtcVmCheckpoint`] with `postcard`, enforcing `<= PTC_MAX_CHECKPOINT_BYTES`.
pub fn encode_checkpoint(ckpt: &PtcVmCheckpoint) -> Result<Vec<u8>, String> {
    let bytes = postcard::to_allocvec(ckpt).map_err(|e| format!("encode checkpoint: {e}"))?;
    if bytes.len() > PTC_MAX_CHECKPOINT_BYTES {
        return Err(format!(
            "checkpoint size {} exceeds PTC_MAX_CHECKPOINT_BYTES ({PTC_MAX_CHECKPOINT_BYTES})",
            bytes.len()
        ));
    }
    Ok(bytes)
}

/// Decodes and strictly validates a [`PtcVmCheckpoint`] against script hash, IR bounds, and limits.
pub fn decode_and_validate_checkpoint(
    bytes: &[u8],
    expected_script_sha256: [u8; 32],
    limits: &PtcScriptLimits,
    ops_len: usize,
) -> Result<PtcVmCheckpoint, String> {
    if bytes.is_empty() || bytes.len() > PTC_MAX_CHECKPOINT_BYTES {
        return Err(format!(
            "checkpoint byte length {} out of bounds (1..={PTC_MAX_CHECKPOINT_BYTES})",
            bytes.len()
        ));
    }
    let (ckpt, rest): (PtcVmCheckpoint, &[u8]) = postcard::take_from_bytes(bytes)
        .map_err(|e| format!("malformed VM checkpoint postcard: {e}"))?;
    if !rest.is_empty() {
        return Err("trailing bytes in VM checkpoint payload".to_owned());
    }
    if ckpt.schema_version != PTC_VM_CHECKPOINT_SCHEMA_VERSION {
        return Err(format!(
            "unsupported VM checkpoint schema_version {}",
            ckpt.schema_version
        ));
    }
    if ckpt.script_sha256 != expected_script_sha256 {
        return Err("VM checkpoint script_sha256 mismatch".to_owned());
    }
    if ckpt.ip > ops_len {
        return Err(format!(
            "VM checkpoint ip {} exceeds program length {ops_len}",
            ckpt.ip
        ));
    }
    if ckpt.frames.len() > MAX_CALL_DEPTH {
        return Err("VM checkpoint call depth exceeds MAX_CALL_DEPTH".to_owned());
    }
    if ckpt.try_catches_used > MAX_TRY_CATCHES {
        return Err("VM checkpoint try_catches_used exceeds MAX_TRY_CATCHES".to_owned());
    }
    if ckpt.active_bindings > limits.max_bindings as usize {
        return Err("VM checkpoint active_bindings exceeds limits.max_bindings".to_owned());
    }
    if ckpt.heap.used > limits.max_heap_bytes || ckpt.heap.peak > limits.max_heap_bytes {
        return Err("VM checkpoint heap exceeds limits.max_heap_bytes".to_owned());
    }
    if ckpt.fuel.used > limits.max_vm_ops {
        return Err("VM checkpoint fuel exceeds limits.max_vm_ops".to_owned());
    }
    if ckpt.host_calls_used > limits.max_host_calls {
        return Err("VM checkpoint host_calls_used exceeds limits.max_host_calls".to_owned());
    }
    Ok(ckpt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ptc::ast::parse_program;
    use crate::ptc::check::check_program;
    use crate::ptc::ir::{PtcEffectHost, PtcHostError, compile_checked};
    use crate::ptc::vm::{execute_program_with_checkpoint, resume_program_from_checkpoint};
    use srx_proto::ptc::{PtcScriptOutcome, PtcWorkerBatchRep, PtcWorkerCallReply};
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    struct SuspendOnceHost {
        suspend_at_batch: u32,
        suspended_req: Option<PtcWorkerBatchReq>,
    }

    impl PtcEffectHost for SuspendOnceHost {
        fn dispatch_batch(
            &mut self,
            req: PtcWorkerBatchReq,
        ) -> Result<PtcWorkerBatchRep, PtcHostError> {
            if req.batch_id == self.suspend_at_batch {
                self.suspended_req = Some(req);
                return Err(PtcHostError::SuspendRequested);
            }
            let replies = req
                .calls
                .iter()
                .enumerate()
                .map(|(i, c)| PtcWorkerCallReply::Inline {
                    json_utf8: format!(r#"{{"tool":"{}","idx":{i}}}"#, c.tool_name).into_bytes(),
                    slot_id: req.batch_id * 10 + (i as u32) + 1,
                    trust_rank: TrustRank::OperatorSigned,
                })
                .collect();
            Ok(PtcWorkerBatchRep {
                exec_id: req.exec_id,
                batch_id: req.batch_id,
                replies,
                redacted_hits: 0,
                policy_abort: None,
            })
        }
    }

    #[test]
    fn checkpoint_roundtrip_validation_and_chained_resume_equivalence() {
        let script = r#"
const a = await tools.call("read_file", { path: "a.txt" });
const b = await tools.call("write_file", { path: "b.txt", content: a.tool });
const c = await tools.call("write_file", { path: "c.txt", content: b.tool });
return { first: a.tool, second: b.tool, third: c.tool };
"#;
        let limits = PtcScriptLimits::default();
        let script_sha = compute_script_sha256(script.as_bytes());
        let checked = parse_program(script)
            .and_then(|p| check_program(p, None, limits.max_parallel_fanout))
            .unwrap_or_else(|e| panic!("check: {e:?}"));
        let program = compile_checked(&checked).unwrap_or_else(|e| panic!("compile: {e:?}"));

        // First suspend at batch 2 (first write_file).
        let mut h1 = SuspendOnceHost {
            suspend_at_batch: 2,
            suspended_req: None,
        };
        let out1 = execute_program_with_checkpoint(
            99,
            &program,
            script_sha,
            &limits,
            &mut h1,
            Arc::new(AtomicBool::new(false)),
            None,
        );
        let (ckpt1, hash1) = out1
            .checkpoint
            .unwrap_or_else(|| panic!("expected first checkpoint"));
        let req1 = h1
            .suspended_req
            .unwrap_or_else(|| panic!("expected suspended req 1"));
        assert_eq!(
            hash1,
            compute_pending_call_hash(&req1).unwrap_or_else(|e| panic!("hash1: {e}"))
        );

        // Reject wrong script SHA-256 and trailing bytes.
        assert!(
            decode_and_validate_checkpoint(&ckpt1, [0xAA; 32], &limits, program.code.len())
                .is_err()
        );
        let mut trailing = ckpt1.clone();
        trailing.push(0);
        assert!(
            decode_and_validate_checkpoint(&trailing, script_sha, &limits, program.code.len())
                .is_err()
        );

        // Reject tightened limits violating checkpoint meters.
        let tiny_limits = PtcScriptLimits {
            max_vm_ops: 1,
            ..limits
        };
        assert!(
            decode_and_validate_checkpoint(&ckpt1, script_sha, &tiny_limits, program.code.len())
                .is_err()
        );

        // Resume batch 2, then suspend again at batch 3 (chained re-suspend).
        let rep1 = PtcWorkerBatchRep {
            exec_id: 99,
            batch_id: req1.batch_id,
            replies: vec![PtcWorkerCallReply::Inline {
                json_utf8: br#"{"tool":"write_file","idx":0}"#.to_vec(),
                slot_id: 21,
                trust_rank: TrustRank::OperatorSigned,
            }],
            redacted_hits: 0,
            policy_abort: None,
        };
        let mut h2 = SuspendOnceHost {
            suspend_at_batch: 3,
            suspended_req: None,
        };
        let out2 = resume_program_from_checkpoint(
            99,
            &program,
            script_sha,
            &limits,
            &ckpt1,
            rep1,
            &mut h2,
            Arc::new(AtomicBool::new(false)),
            None,
        );
        let (ckpt2, _hash2) = out2
            .checkpoint
            .unwrap_or_else(|| panic!("expected second checkpoint"));
        let req2 = h2
            .suspended_req
            .unwrap_or_else(|| panic!("expected suspended req 2"));

        // Final resume completes identically to straight-line execution.
        let rep2 = PtcWorkerBatchRep {
            exec_id: 99,
            batch_id: req2.batch_id,
            replies: vec![PtcWorkerCallReply::Inline {
                json_utf8: br#"{"tool":"write_file","idx":0}"#.to_vec(),
                slot_id: 31,
                trust_rank: TrustRank::OperatorSigned,
            }],
            redacted_hits: 0,
            policy_abort: None,
        };
        let mut h3 = SuspendOnceHost {
            suspend_at_batch: 999,
            suspended_req: None,
        };
        let out3 = resume_program_from_checkpoint(
            99,
            &program,
            script_sha,
            &limits,
            &ckpt2,
            rep2,
            &mut h3,
            Arc::new(AtomicBool::new(false)),
            None,
        );
        assert!(out3.checkpoint.is_none());
        match out3.result.outcome {
            PtcScriptOutcome::Completed { output_json } => {
                let v: serde_json::Value = serde_json::from_slice(&output_json)
                    .unwrap_or_else(|e| panic!("parse output: {e}"));
                assert_eq!(v["first"], "read_file");
                assert_eq!(v["second"], "write_file");
                assert_eq!(v["third"], "write_file");
            }
            other => panic!("expected Completed, got {other:?}"),
        }
    }
}
