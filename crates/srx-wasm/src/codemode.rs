//! Sandboxed Codemode traits and fail-closed `0G` policy gate (`PtcRuntime`, `FF-039`).
//!
//! Execution runs strictly through [`crate::ptc::PtcVmRunner`]; the legacy `CodemodeRunner`
//! and `0G` `Suspended` / checkpoint-resume path are removed per `design/ptc.md`.

use crate::error::WasmError;
use srx_policy::{LinearSecretMatcher, PolicyVerdict, is_ptc_readonly_tool, redact_json_value};
use srx_proto::SessionId;
use srx_proto::ptc::PTC_MAX_SCRIPT_BYTES;
use srx_wit::{CodemodeToolCall, PtcLimits, PtcOutcome};

/// Ephemeral PTC runtime trait (`specs/sandbox.md` §2.5).
pub trait PtcRuntime: Send + Sync {
    fn run_script(
        &self,
        session_id: SessionId,
        script: &str,
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError>;
    fn resume_checkpoint(
        &self,
        session_id: SessionId,
        checkpoint_bytes: &[u8],
        host_reply_json: &[u8],
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError>;
}

/// Host tool execution callback invoked by [`crate::ptc::PtcVmRunner`] after policy checks pass.
pub trait CodemodeToolHandler: Send + Sync {
    fn invoke_tool(&self, call: &CodemodeToolCall) -> Result<serde_json::Value, WasmError>;
}

/// Policy gate evaluated before every Codemode step executes.
pub trait CodemodePolicyChecker: Send + Sync {
    fn check_step(&self, session_id: SessionId, call: &CodemodeToolCall) -> PolicyVerdict;
}

/// Maximum accepted Codemode script UTF-8 byte length (`64 KiB`, single-source `0A`).
pub const MAX_CODEMODE_SCRIPT_BYTES: usize = PTC_MAX_SCRIPT_BYTES;
const MAX_CODEMODE_TOOL_NAME_BYTES: usize = 128;

/// Fail-closed default gate enforcing identifier hygiene, recursive secret scrubbing,
/// and the `v0.1.0` `0G` read-only tool allowlist.
#[derive(Debug, Default)]
pub struct DefaultCodemodePolicyGate;

impl CodemodePolicyChecker for DefaultCodemodePolicyGate {
    fn check_step(&self, _session_id: SessionId, call: &CodemodeToolCall) -> PolicyVerdict {
        if call.tool_name.trim().is_empty()
            || call.tool_name.len() > MAX_CODEMODE_TOOL_NAME_BYTES
            || call
                .tool_name
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
            || call
                .step_id
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
            || call
                .call_id
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return PolicyVerdict::Forbid {
                rule_id: "codemode-invalid-tool-name".to_owned(),
            };
        }
        let (_, hits) = redact_json_value(&LinearSecretMatcher::new(), &call.args_json);
        if hits > 0 {
            return PolicyVerdict::Forbid {
                rule_id: "codemode-secret-in-args".to_owned(),
            };
        }
        if !is_ptc_readonly_tool(&call.tool_name) {
            return PolicyVerdict::Forbid {
                rule_id: "ptc-mutation-forbidden".to_owned(),
            };
        }
        PolicyVerdict::Permit
    }
}
