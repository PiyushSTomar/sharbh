//! Single-source execution limits and diagnostic helpers for `srx-ptc` (`design/ptc.md` §7).

use crate::WasmError;
use srx_policy::{LinearSecretMatcher, SecretMatcher};
pub use srx_proto::ptc::{
    HARD_MAX_PTC_BINDINGS, HARD_MAX_PTC_HEAP_BYTES, HARD_MAX_PTC_HOST_CALL_TIMEOUT_MS,
    HARD_MAX_PTC_HOST_CALLS, HARD_MAX_PTC_OUTPUT_BYTES, HARD_MAX_PTC_PARALLEL_FANOUT,
    HARD_MAX_PTC_TOTAL_WALL_TIMEOUT_MS, HARD_MAX_PTC_VM_CPU_TIMEOUT_MS, HARD_MAX_PTC_VM_OPS,
    MAX_PTC_CAPABILITY_NAME_BYTES, MAX_PTC_DECLARED_CAPABILITIES, PTC_BATCH_INLINE_CAP_BYTES,
    PTC_MAX_LOG_BYTES, PTC_MAX_SCRIPT_BYTES, PtcDiagCode, PtcDiagnostic, PtcLimitsError,
    PtcScriptLimits,
};

/// Maximum AST and JSON nesting depth enforced without Rust stack recursion.
pub const MAX_AST_DEPTH: usize = 64;

/// Maximum serialized bytecode footprint accepted by `srx-ptc` (`64 KiB`).
pub const MAX_BYTECODE_BYTES: usize = 64 * 1024;

/// Maximum guest closure call depth.
pub const MAX_CALL_DEPTH: usize = 32;

/// Maximum recoverable `try`/`catch` interceptions per script run.
pub const MAX_TRY_CATCHES: u32 = 2;

/// Cooperative cancellation poll cadence in executed opcodes.
pub const CANCEL_POLL_INTERVAL: u64 = 256;

/// Magic header identifying `srx-ptc` bytecode programs (`SRXPTC\x01\x00`).
pub const PTC_BYTECODE_MAGIC: [u8; 8] = *b"SRXPTC\x01\x00";

/// Validates and maps legacy `srx_wit::PtcLimits` onto canonical [`PtcScriptLimits`].
pub fn limits_from_legacy(legacy: &srx_wit::PtcLimits) -> Result<PtcScriptLimits, WasmError> {
    legacy
        .validate()
        .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
    let limits = PtcScriptLimits {
        max_vm_ops: legacy.max_instruction_steps,
        max_heap_bytes: legacy.max_heap_bytes,
        max_bindings: 512,
        vm_cpu_timeout_ms: legacy.wall_timeout_ms.min(HARD_MAX_PTC_VM_CPU_TIMEOUT_MS),
        per_host_call_timeout_ms: legacy
            .wall_timeout_ms
            .min(HARD_MAX_PTC_HOST_CALL_TIMEOUT_MS),
        total_wall_timeout_ms: legacy.wall_timeout_ms,
        max_host_calls: legacy.max_host_calls,
        max_parallel_fanout: 16,
        max_output_bytes: 4 * 1024,
    };
    limits
        .validate()
        .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
    Ok(limits)
}

/// Builds a secret-scrubbed [`PtcDiagnostic`] with empty call summaries.
pub fn scrubbed_diagnostic(
    code: PtcDiagCode,
    line: u32,
    col: u32,
    span_len: u32,
    message: impl Into<String>,
    fix_hint: impl Into<String>,
    retryable: bool,
) -> PtcDiagnostic {
    let matcher = LinearSecretMatcher::new();
    let (clean_msg, _) = matcher.redact(&message.into());
    let (clean_hint, _) = matcher.redact(&fix_hint.into());
    PtcDiagnostic {
        code,
        line,
        col,
        span_len,
        message: clean_msg,
        fix_hint: clean_hint,
        batch_errors: Vec::new(),
        completed_calls: Vec::new(),
        retryable,
    }
}
