#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use srx_proto::ptc::{PtcScriptLimits, PtcWorkerBatchRep, PtcWorkerBatchReq, PtcWorkerCallReply};
use srx_wasm::ptc::PtcVmRunner;
use srx_wasm::ptc::ir::{PtcEffectHost, PtcHostError};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

const MAX_INPUT_BYTES: usize = 4_096;

struct NoopHost;

impl PtcEffectHost for NoopHost {
    fn dispatch_batch(
        &mut self,
        req: PtcWorkerBatchReq,
    ) -> Result<PtcWorkerBatchRep, PtcHostError> {
        let replies = req
            .calls
            .iter()
            .map(|_| PtcWorkerCallReply::ToolError {
                message: "fuzz_noop".to_owned(),
                retryable: false,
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

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }
    let Ok(src) = std::str::from_utf8(data) else {
        return;
    };
    let limits = PtcScriptLimits {
        max_vm_ops: 2_000,
        max_heap_bytes: 128 * 1024,
        max_bindings: 64,
        vm_cpu_timeout_ms: 200,
        per_host_call_timeout_ms: 200,
        total_wall_timeout_ms: 500,
        max_host_calls: 4,
        max_parallel_fanout: 4,
        max_output_bytes: 4096,
    };
    let mut host = NoopHost;
    let _ = PtcVmRunner::run_script_0g(
        0,
        src,
        false,
        &limits,
        None,
        &mut host,
        Arc::new(AtomicBool::new(false)),
        None,
    );
    let _ = PtcVmRunner::run_script_0g(
        0,
        src,
        true,
        &limits,
        None,
        &mut host,
        Arc::new(AtomicBool::new(false)),
        None,
    );
});
