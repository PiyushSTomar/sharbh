#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use serde::de::DeserializeOwned;
use serde_json::json;
use srx_proto::ptc::{
    CMD_PTC_WORKER_BATCH_REP, CMD_PTC_WORKER_BATCH_REQ, CMD_PTC_WORKER_CANCEL,
    CMD_PTC_WORKER_CHECKPOINT, CMD_PTC_WORKER_DONE, CMD_PTC_WORKER_RESUME, CMD_PTC_WORKER_START,
    CMD_PTC_WORKER_SUSPEND, MAX_PTC_CAPABILITY_NAME_BYTES, MAX_PTC_DECLARED_CAPABILITIES,
    PTC_MAX_CHECKPOINT_BYTES, PTC_MAX_SCRIPT_BYTES, PtcDiagCode, PtcScriptOutcome,
    PtcWorkerBatchRep, PtcWorkerBatchReq, PtcWorkerCancel, PtcWorkerDone, PtcWorkerResumeStart,
    PtcWorkerStart, PtcWorkerSuspend,
};
use srx_proto::{
    FrameFlags, INLINE_PAYLOAD_CAP, MAX_FRAME_BYTES, ProtoVersion, RpcEnvelope, SessionId,
    SocketPlane, StreamSeqTracker, adopt_inherited_worker_fd, read_wire_frame, write_wire_frame,
};
use srx_wasm::{
    CodemodeToolHandler, DefaultCodemodePolicyGate, PtcEffectHost, PtcHostError, PtcRuntime,
    PtcVmRunner, SandboxedWasmHost, WasmError, asm_fixture,
};
use srx_wit::{
    CodemodePlan, CodemodeStep, CodemodeToolCall, ExtensionLimits, PluginManifest, PtcLimits,
    PtcOutcome, SHARBH_CORE_WIT, SigstorePin, WitCapability,
};
use std::fs::{self, File, OpenOptions};
use std::io::Read as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const MAX_WASM_PLUGIN_BYTES: u64 = 100 * 1024 * 1024;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0o400000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn is_unsafe_path_str(path: &str) -> bool {
    path.is_empty()
        || path.len() > 4_096
        || path.chars().any(|c| {
            c.is_control()
                || matches!(
                    c,
                    '\u{00AD}'
                        | '\u{061C}'
                        | '\u{200B}'..='\u{200F}'
                        | '\u{202A}'..='\u{202E}'
                        | '\u{2060}'..='\u{2069}'
                        | '\u{FEFF}'
                        | '\u{E0000}'..='\u{E007F}'
                )
        })
}

fn is_native_binary_header(header: &[u8; 8]) -> bool {
    let is_elf = header[0..4] == *b"\x7fELF";
    let is_macho = matches!(
        &header[0..4],
        [0xFE, 0xED, 0xFA, 0xCE]
            | [0xCE, 0xFA, 0xED, 0xFE]
            | [0xFE, 0xED, 0xFA, 0xCF]
            | [0xCF, 0xFA, 0xED, 0xFE]
            | [0xCA, 0xFE, 0xBA, 0xBE]
            | [0xBE, 0xBA, 0xFE, 0xCA]
    );
    let is_pe = header[0..2] == *b"MZ";
    is_elf || is_macho || is_pe
}

struct SelfTestToolHandler;

impl CodemodeToolHandler for SelfTestToolHandler {
    fn invoke_tool(&self, call: &CodemodeToolCall) -> Result<serde_json::Value, WasmError> {
        Ok(json!({ "tool": call.tool_name, "args": call.args_json }))
    }
}

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).into()
}

fn make_manifest(id: &str, wasm: &[u8], caps: Vec<WitCapability>) -> PluginManifest {
    let sha = sha256_bytes(wasm);
    PluginManifest {
        plugin_id: id.to_owned(),
        version: "1.0.0".to_owned(),
        wit_world: "sharbh:core/plugin@1.0.0".to_owned(),
        wasm_sha256: sha,
        declared_capabilities: caps,
        limits: ExtensionLimits::default(),
        sigstore_pin: SigstorePin {
            oidc_issuer: "https://token.actions.githubusercontent.com".to_owned(),
            subject: "repo:SharbhDev/plugins".to_owned(),
            repo_uri: "https://github.com/SharbhDev/plugins".to_owned(),
            expected_sha256: sha,
        },
        signer_public_key: [0u8; 32],
        signature: Vec::new(),
    }
}

fn run_self_test() -> Result<(), String> {
    let seed = [0x31u8; 32];
    let sk_bytes = sha256_bytes(&seed);
    let _ = sk_bytes;
    // Generate deterministic manifest signature using inline SHA-256 Ed25519 key is tested
    // inside `crates/srx-wasm/tests/wasm_host.rs`; here verify unsigned rejection, fuel/memory
    // bounds, and Codemode chaining without pulling `ed25519-dalek` into binary runtime deps.
    let add_wasm = asm_fixture::add_module();
    let unsigned = make_manifest("unsigned-plugin", &add_wasm, vec![]);
    let host = SandboxedWasmHost::new(Vec::new());
    if host
        .verify_and_load_manifest_and_wasm(&unsigned, &add_wasm)
        .is_ok()
    {
        return Err("expected unsigned plugin to be rejected".to_owned());
    }

    let spin_module = srx_wasm::ParsedWasmModule::parse(&asm_fixture::infinite_loop_module())
        .map_err(|e| e.to_string())?;
    let mut null = srx_wasm::NullHostDispatcher;
    let spin_limits = ExtensionLimits {
        fuel_budget: 25,
        ..ExtensionLimits::default()
    };
    match spin_module.execute_export("spin", &[], &spin_limits, &mut null) {
        Err(WasmError::FuelExhausted) => {}
        other => return Err(format!("expected FuelExhausted, got {other:?}")),
    }

    let mem_module = srx_wasm::ParsedWasmModule::parse(&asm_fixture::memory_grow_module(1))
        .map_err(|e| e.to_string())?;
    let mem_limits = ExtensionLimits {
        max_linear_memory_bytes: 65_536,
        ..ExtensionLimits::default()
    };
    match mem_module.execute_export("grow", &[2], &mem_limits, &mut null) {
        Err(WasmError::MemoryLimitExceeded) => {}
        other => return Err(format!("expected MemoryLimitExceeded, got {other:?}")),
    }

    let cap = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };
    let plan = CodemodePlan {
        plan_id: "selftest".to_owned(),
        declared_capabilities: vec![cap.clone()],
        steps: vec![
            CodemodeStep {
                step_id: "s1".to_owned(),
                capability: cap.clone(),
                tool_name: "read_file".to_owned(),
                args_json: json!({ "path": "a.rs" }),
                bind_output_as: None,
                requires_approval: false,
            },
            CodemodeStep {
                step_id: "s2".to_owned(),
                capability: cap,
                tool_name: "read_file".to_owned(),
                args_json: json!({ "prev": "$prev" }),
                bind_output_as: None,
                requires_approval: false,
            },
        ],
    };
    let runner = PtcVmRunner::new(
        Arc::new(SelfTestToolHandler),
        Arc::new(DefaultCodemodePolicyGate),
    );
    let script = serde_json::to_string(&plan).map_err(|e| e.to_string())?;
    match runner.run_script(SessionId([1u8; 16]), &script, &PtcLimits::default()) {
        Ok(PtcOutcome::Completed { steps_used: 2, .. }) => {}
        other => return Err(format!("expected Completed(2), got {other:?}")),
    }

    let js_script = r#"
const res = await tools.call("read_file", { path: "lib.rs" });
return { tool: res.tool, len: res.tool.length };
"#;
    match runner.run_script(SessionId([1u8; 16]), js_script, &PtcLimits::default()) {
        Ok(PtcOutcome::Completed {
            output_json,
            steps_used: 1,
        }) => {
            let v: serde_json::Value =
                serde_json::from_slice(&output_json).map_err(|e| e.to_string())?;
            if v["tool"] != "read_file" || v["len"] != 9 {
                return Err(format!("unexpected ptc-js/v1 self-test output: {v}"));
            }
        }
        other => return Err(format!("expected ptc-js/v1 Completed(1), got {other:?}")),
    }

    #[cfg(feature = "aot-wasmtime")]
    {
        let host = srx_wasm::WasmtimeAotHost::new().map_err(|e| e.to_string())?;
        let add_res = host
            .execute_i32_export(&add_wasm, "add", &[20, 22], &ExtensionLimits::default())
            .map_err(|e| e.to_string())?;
        if add_res.values != vec![42] || add_res.fuel_used == 0 {
            return Err(format!("unexpected wasmtime add result: {add_res:?}"));
        }
        let spin_aot_limits = ExtensionLimits {
            fuel_budget: 200,
            ..ExtensionLimits::default()
        };
        if host.execute_i32_export(
            &asm_fixture::infinite_loop_module(),
            "spin",
            &[],
            &spin_aot_limits,
        ) != Err(WasmError::FuelExhausted)
        {
            return Err("expected wasmtime FuelExhausted on spin".to_owned());
        }
        let grow_res = host
            .execute_i32_export(
                &asm_fixture::memory_grow_module(1),
                "grow",
                &[4],
                &mem_limits,
            )
            .map_err(|e| e.to_string())?;
        if grow_res.values != vec![-1] {
            return Err(format!(
                "expected wasmtime memory.grow -1, got {grow_res:?}"
            ));
        }
        if host
            .compile_portable_wasm_to_cwasm_bytes(b"\x7fELF\x02\x01\x01\x00")
            .is_ok()
        {
            return Err("expected wasmtime to reject native ELF header".to_owned());
        }
    }

    Ok(())
}

fn read_portable_wasm_nofollow(path: &Path) -> Result<Vec<u8>, String> {
    if is_unsafe_path_str(&path.to_string_lossy()) {
        return Err("unsafe or empty wasm plugin path rejected".to_owned());
    }
    let meta =
        fs::symlink_metadata(path).map_err(|e| format!("cannot stat '{}': {e}", path.display()))?;
    if meta.file_type().is_symlink() {
        return Err(format!("symlink rejected: '{}'", path.display()));
    }
    if !meta.file_type().is_file() {
        return Err(format!("non-regular file rejected: '{}'", path.display()));
    }
    if meta.len() > MAX_WASM_PLUGIN_BYTES {
        return Err(format!(
            "wasm plugin exceeds max size ({} bytes)",
            MAX_WASM_PLUGIN_BYTES
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let mut file = opts
        .open(path)
        .map_err(|e| format!("cannot open '{}': {e}", path.display()))?;
    let opened_meta = file
        .metadata()
        .map_err(|e| format!("cannot stat opened '{}': {e}", path.display()))?;
    if !opened_meta.file_type().is_file() {
        return Err(format!("non-regular file rejected: '{}'", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if (meta.dev(), meta.ino()) != (opened_meta.dev(), opened_meta.ino()) {
            return Err(format!(
                "file changed between stat and open: '{}'",
                path.display()
            ));
        }
    }
    if opened_meta.len() > MAX_WASM_PLUGIN_BYTES {
        return Err(format!(
            "wasm plugin exceeds max size ({} bytes)",
            MAX_WASM_PLUGIN_BYTES
        ));
    }
    let mut header = [0u8; 8];
    let mut read_hdr = 0usize;
    while read_hdr < header.len() {
        match file.read(&mut header[read_hdr..]) {
            Ok(0) => {
                return Err(
                    "wasm plugin is too short to be a valid portable WebAssembly binary".to_owned(),
                );
            }
            Ok(n) => read_hdr += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("cannot read '{}': {e}", path.display())),
        }
    }
    if is_native_binary_header(&header) {
        return Err(format!(
            "precompiled native or .cwasm binary rejected: '{}'",
            path.display()
        ));
    }
    let initial_cap = usize::try_from(opened_meta.len())
        .unwrap_or(0)
        .min(1024 * 1024)
        .max(header.len());
    let mut bytes = Vec::with_capacity(initial_cap);
    bytes.extend_from_slice(&header);
    file.take(MAX_WASM_PLUGIN_BYTES.saturating_sub(7))
        .read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
    if bytes.len() as u64 > MAX_WASM_PLUGIN_BYTES {
        return Err(format!(
            "wasm plugin exceeds max size ({} bytes)",
            MAX_WASM_PLUGIN_BYTES
        ));
    }
    Ok(bytes)
}

fn sha256_hex_lower(bytes: &[u8]) -> String {
    let digest = sha256_bytes(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn run_check_plugin(path: &str, json_output: bool) -> Result<(), String> {
    let bytes = read_portable_wasm_nofollow(Path::new(path))?;
    let parsed = srx_wasm::ParsedWasmModule::parse(&bytes).map_err(|e| e.to_string())?;
    #[cfg(feature = "aot-wasmtime")]
    let aot_verified = {
        let host = srx_wasm::WasmtimeAotHost::new().map_err(|e| e.to_string())?;
        let _ = host
            .compile_portable_wasm_to_cwasm_bytes(&bytes)
            .map_err(|e| e.to_string())?;
        true
    };
    #[cfg(not(feature = "aot-wasmtime"))]
    let aot_verified = false;

    let sha256 = sha256_hex_lower(&bytes);
    let imports: Vec<String> = parsed
        .imports()
        .iter()
        .map(|i| format!("{}::{}", i.module, i.name))
        .collect();
    if json_output {
        let payload = json!({
            "valid": true,
            "path": path,
            "size_bytes": bytes.len(),
            "sha256": sha256,
            "import_count": imports.len(),
            "imports": imports,
            "aot_verified": aot_verified,
        });
        let rendered = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
        println!("{rendered}");
    } else {
        println!(
            "OK: portable wasm valid size={} sha256={sha256} imports={} aot_verified={aot_verified}",
            bytes.len(),
            imports.len()
        );
    }
    Ok(())
}

fn decode_exact_postcard<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let (msg, rest): (T, &[u8]) =
        postcard::take_from_bytes(bytes).map_err(|e| format!("postcard decode error: {e}"))?;
    if !rest.is_empty() {
        return Err("trailing bytes in worker frame payload".to_owned());
    }
    Ok(msg)
}

fn validate_worker_hdr(
    hdr: &srx_proto::FrameHeader,
    expected_kind: u16,
    actual_kind: u16,
) -> Result<(), String> {
    if hdr.plane != SocketPlane::Worker {
        return Err(format!("unexpected frame plane: {:?}", hdr.plane));
    }
    let allow_large = expected_kind == CMD_PTC_WORKER_RESUME;
    if allow_large {
        if hdr.payload_len as usize > MAX_FRAME_BYTES {
            return Err(format!(
                "worker resume frame payload {} exceeds MAX_FRAME_BYTES ({MAX_FRAME_BYTES})",
                hdr.payload_len
            ));
        }
    } else {
        if hdr.flags.contains(FrameFlags::WORKER_LARGE_INLINE) {
            return Err("WORKER_LARGE_INLINE is forbidden on PTC worker pipe".to_owned());
        }
        if hdr.payload_len as usize > INLINE_PAYLOAD_CAP {
            return Err(format!(
                "worker frame payload {} exceeds INLINE_PAYLOAD_CAP ({INLINE_PAYLOAD_CAP})",
                hdr.payload_len
            ));
        }
    }
    if actual_kind != expected_kind {
        return Err(format!(
            "unexpected opcode 0x{actual_kind:04x}, expected 0x{expected_kind:04x}"
        ));
    }
    Ok(())
}

const PTC_REPLY_CHANNEL_CAP: usize = 4;
const MAX_PTC_CANCEL_REASON_BYTES: usize = 256;

fn is_control_or_bidi(ch: char) -> bool {
    ch.is_ascii_control()
        || matches!(
            ch,
            '\u{200E}'
                | '\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

fn sanitize_cancel_reason(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if is_control_or_bidi(ch) {
            continue;
        }
        if out.len() + ch.len_utf8() > MAX_PTC_CANCEL_REASON_BYTES {
            break;
        }
        out.push(ch);
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        "cancelled".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn validate_ptc_worker_start(start: &PtcWorkerStart) -> Result<(), String> {
    start.limits.validate().map_err(|e| e.to_string())?;
    if start.script_utf8.is_empty() {
        return Err("PTC script_utf8 is empty".to_owned());
    }
    if start.script_utf8.len() > PTC_MAX_SCRIPT_BYTES {
        return Err("PTC script_utf8 exceeds PTC_MAX_SCRIPT_BYTES".to_owned());
    }
    if start.allowed_tool_names.len() > MAX_PTC_DECLARED_CAPABILITIES {
        return Err(format!(
            "allowed_tool_names count {} exceeds MAX_PTC_DECLARED_CAPABILITIES ({MAX_PTC_DECLARED_CAPABILITIES})",
            start.allowed_tool_names.len()
        ));
    }
    for name in &start.allowed_tool_names {
        if name.is_empty()
            || name.len() > MAX_PTC_CAPABILITY_NAME_BYTES
            || name
                .chars()
                .any(|c| c.is_whitespace() || is_control_or_bidi(c))
        {
            return Err("invalid capability name in allowed_tool_names".to_owned());
        }
    }
    Ok(())
}

enum WorkerReply {
    Batch(PtcWorkerBatchRep),
    Suspend,
    Err(String),
}

struct PipeEffectHost {
    writer: File,
    send_seq: u64,
    replies: Receiver<WorkerReply>,
    cancel: Arc<AtomicBool>,
    cancel_reason: Arc<Mutex<Option<String>>>,
    per_call_timeout: Duration,
}

impl PtcEffectHost for PipeEffectHost {
    fn dispatch_batch(
        &mut self,
        req: PtcWorkerBatchReq,
    ) -> Result<PtcWorkerBatchRep, PtcHostError> {
        let body_bytes =
            postcard::to_allocvec(&req).map_err(|e| PtcHostError::Protocol(e.to_string()))?;
        if body_bytes.len() > INLINE_PAYLOAD_CAP {
            return Err(PtcHostError::Protocol(
                "batch request exceeds INLINE_PAYLOAD_CAP".to_owned(),
            ));
        }
        let env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_PTC_WORKER_BATCH_REQ,
            body_bytes,
            ext_bytes: Vec::new(),
        };
        let seq = self.send_seq;
        self.send_seq = self.send_seq.saturating_add(1);
        write_wire_frame(
            &mut self.writer,
            SocketPlane::Worker,
            FrameFlags::empty(),
            seq,
            &env,
            false,
        )
        .map_err(|e| PtcHostError::Transport(e.to_string()))?;

        let deadline = Instant::now() + self.per_call_timeout;
        loop {
            if self.cancel.load(Ordering::Acquire) {
                let reason = self
                    .cancel_reason
                    .lock()
                    .ok()
                    .and_then(|g| g.clone())
                    .unwrap_or_else(|| "cancelled".to_owned());
                return Err(PtcHostError::Cancelled(reason));
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(PtcHostError::Transport(
                    "per_host_call_timeout exceeded waiting for srxd".to_owned(),
                ));
            }
            let wait = remaining.min(Duration::from_millis(20));
            match self.replies.recv_timeout(wait) {
                Ok(WorkerReply::Batch(rep)) => {
                    if rep.exec_id != req.exec_id || rep.batch_id != req.batch_id {
                        return Err(PtcHostError::Protocol(
                            "batch reply exec_id/batch_id mismatch".to_owned(),
                        ));
                    }
                    return Ok(rep);
                }
                Ok(WorkerReply::Suspend) => return Err(PtcHostError::SuspendRequested),
                Ok(WorkerReply::Err(err)) => return Err(PtcHostError::Protocol(err)),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    if self.cancel.load(Ordering::Acquire) {
                        let reason = self
                            .cancel_reason
                            .lock()
                            .ok()
                            .and_then(|g| g.clone())
                            .unwrap_or_else(|| "cancelled".to_owned());
                        return Err(PtcHostError::Cancelled(reason));
                    }
                    return Err(PtcHostError::Transport(
                        "srxd worker pipe disconnected".to_owned(),
                    ));
                }
            }
        }
    }
}

fn encode_done_within_cap(mut done: PtcWorkerDone) -> Result<Vec<u8>, String> {
    let mut body = postcard::to_allocvec(&done).map_err(|e| e.to_string())?;
    if body.len() <= INLINE_PAYLOAD_CAP {
        return Ok(body);
    }
    // Trim auxiliary log buffer first, then call summaries, while preserving terminal outcome.
    done.log_utf8.clear();
    body = postcard::to_allocvec(&done).map_err(|e| e.to_string())?;
    if body.len() <= INLINE_PAYLOAD_CAP {
        return Ok(body);
    }
    done.completed_calls.clear();
    body = postcard::to_allocvec(&done).map_err(|e| e.to_string())?;
    if body.len() <= INLINE_PAYLOAD_CAP {
        return Ok(body);
    }
    Err("CMD_PTC_WORKER_DONE exceeds INLINE_PAYLOAD_CAP".to_owned())
}

fn exit_code_for_outcome(outcome: &PtcScriptOutcome) -> i32 {
    match outcome {
        PtcScriptOutcome::Completed { .. }
        | PtcScriptOutcome::Cancelled { .. }
        | PtcScriptOutcome::Suspended { .. } => 0,
        PtcScriptOutcome::BudgetExceeded { .. } => 4,
        PtcScriptOutcome::PolicyBlocked { .. } => 3,
        PtcScriptOutcome::Failed { diagnostic } => match diagnostic.code {
            PtcDiagCode::E004MutationForbidden
            | PtcDiagCode::E005MixedPromiseAll
            | PtcDiagCode::E006UndeclaredCapability
            | PtcDiagCode::E009PolicyBlocked
            | PtcDiagCode::E010TaintViolation => 3,
            PtcDiagCode::E008BudgetExceeded => 4,
            _ => 0,
        },
    }
}

fn run_worker_ptc(fd_str: &str, is_resume: bool) -> Result<i32, String> {
    let raw_fd = fd_str
        .parse::<u64>()
        .map_err(|e| format!("invalid --worker-fd '{fd_str}': {e}"))?;
    let owned = adopt_inherited_worker_fd(raw_fd).map_err(|e| e.to_string())?;
    let mut reader = File::from(owned);
    let writer = reader
        .try_clone()
        .map_err(|e| format!("clone worker IPC handle: {e}"))?;

    let mut recv_seq = StreamSeqTracker::new();
    let (hdr, env) = read_wire_frame(&mut reader, false, &mut recv_seq)
        .map_err(|e| format!("read PTC worker start frame failed: {e}"))?;

    let (start, resume_payload) = if is_resume {
        validate_worker_hdr(&hdr, CMD_PTC_WORKER_RESUME, env.kind)?;
        let resume_start: PtcWorkerResumeStart = decode_exact_postcard(&env.body_bytes)?;
        if resume_start.checkpoint_bytes.is_empty()
            || resume_start.checkpoint_bytes.len() > PTC_MAX_CHECKPOINT_BYTES
        {
            return Err("resume checkpoint_bytes length out of bounds".to_owned());
        }
        let start = PtcWorkerStart {
            exec_id: resume_start.exec_id,
            script_utf8: resume_start.script_utf8,
            is_codemode_plan_json: resume_start.is_codemode_plan_json,
            limits: resume_start.limits,
            allowed_tool_names: resume_start.allowed_tool_names,
        };
        (
            start,
            Some((
                resume_start.checkpoint_bytes,
                resume_start.resolved_batch_rep,
            )),
        )
    } else {
        validate_worker_hdr(&hdr, CMD_PTC_WORKER_START, env.kind)?;
        let start: PtcWorkerStart = decode_exact_postcard(&env.body_bytes)?;
        (start, None)
    };
    validate_ptc_worker_start(&start)?;
    let script_str = std::str::from_utf8(&start.script_utf8)
        .map_err(|e| format!("script_utf8 is not valid UTF-8: {e}"))?
        .to_owned();

    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_reason: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let (rep_tx, rep_rx) = mpsc::sync_channel(PTC_REPLY_CHANNEL_CAP);

    let reader_cancel = Arc::clone(&cancel);
    let reader_reason = Arc::clone(&cancel_reason);
    let expected_exec_id = start.exec_id;
    let _reader_thread = thread::spawn(move || {
        loop {
            let (hdr, env) = match read_wire_frame(&mut reader, false, &mut recv_seq) {
                Ok(frame) => frame,
                Err(e) => {
                    let _ =
                        rep_tx.try_send(WorkerReply::Err(format!("worker pipe read error: {e}")));
                    if let Ok(mut g) = reader_reason.lock()
                        && g.is_none()
                    {
                        *g = Some("worker pipe read error".to_owned());
                    }
                    reader_cancel.store(true, Ordering::Release);
                    break;
                }
            };
            if hdr.plane != SocketPlane::Worker
                || hdr.flags.contains(FrameFlags::WORKER_LARGE_INLINE)
                || hdr.payload_len as usize > INLINE_PAYLOAD_CAP
            {
                let _ = rep_tx.try_send(WorkerReply::Err(
                    "invalid worker frame header from srxd".to_owned(),
                ));
                reader_cancel.store(true, Ordering::Release);
                break;
            }
            match env.kind {
                CMD_PTC_WORKER_BATCH_REP => {
                    match decode_exact_postcard::<PtcWorkerBatchRep>(&env.body_bytes) {
                        Ok(rep) => {
                            if rep_tx.try_send(WorkerReply::Batch(rep)).is_err() {
                                if let Ok(mut g) = reader_reason.lock()
                                    && g.is_none()
                                {
                                    *g = Some("reply queue overflow or closed".to_owned());
                                }
                                reader_cancel.store(true, Ordering::Release);
                                break;
                            }
                        }
                        Err(e) => {
                            let _ = rep_tx.try_send(WorkerReply::Err(e));
                            reader_cancel.store(true, Ordering::Release);
                            break;
                        }
                    }
                }
                CMD_PTC_WORKER_SUSPEND => {
                    match decode_exact_postcard::<PtcWorkerSuspend>(&env.body_bytes) {
                        Ok(s) if s.exec_id == expected_exec_id => {
                            let _ = rep_tx.try_send(WorkerReply::Suspend);
                        }
                        Ok(_) => {
                            let _ = rep_tx.try_send(WorkerReply::Err(
                                "CMD_PTC_WORKER_SUSPEND exec_id mismatch".to_owned(),
                            ));
                            reader_cancel.store(true, Ordering::Release);
                        }
                        Err(e) => {
                            let _ = rep_tx.try_send(WorkerReply::Err(e));
                            reader_cancel.store(true, Ordering::Release);
                        }
                    }
                    break;
                }
                CMD_PTC_WORKER_CANCEL => {
                    match decode_exact_postcard::<PtcWorkerCancel>(&env.body_bytes) {
                        Ok(c) if c.exec_id == expected_exec_id => {
                            if let Ok(mut g) = reader_reason.lock() {
                                *g = Some(sanitize_cancel_reason(&c.reason));
                            }
                            reader_cancel.store(true, Ordering::Release);
                        }
                        Ok(_) => {
                            let _ = rep_tx.try_send(WorkerReply::Err(
                                "CMD_PTC_WORKER_CANCEL exec_id mismatch".to_owned(),
                            ));
                            if let Ok(mut g) = reader_reason.lock() {
                                *g = Some("protocol error: cancel exec_id mismatch".to_owned());
                            }
                            reader_cancel.store(true, Ordering::Release);
                        }
                        Err(e) => {
                            let _ = rep_tx.try_send(WorkerReply::Err(e));
                            if let Ok(mut g) = reader_reason.lock() {
                                *g = Some("protocol error: malformed cancel frame".to_owned());
                            }
                            reader_cancel.store(true, Ordering::Release);
                        }
                    }
                    break;
                }
                other => {
                    let _ = rep_tx.try_send(WorkerReply::Err(format!(
                        "unexpected worker opcode 0x{other:04x}"
                    )));
                    reader_cancel.store(true, Ordering::Release);
                    break;
                }
            }
        }
    });

    let per_call_timeout = Duration::from_millis(start.limits.per_host_call_timeout_ms);
    let mut host = PipeEffectHost {
        writer,
        send_seq: 0,
        replies: rep_rx,
        cancel: Arc::clone(&cancel),
        cancel_reason: Arc::clone(&cancel_reason),
        per_call_timeout,
    };

    let allowed = if start.allowed_tool_names.is_empty() {
        None
    } else {
        Some(start.allowed_tool_names.as_slice())
    };
    let result = match resume_payload {
        Some((ckpt_bytes, resolved_rep)) => PtcVmRunner::resume_script_v2(
            start.exec_id,
            &script_str,
            start.is_codemode_plan_json,
            &start.limits,
            allowed,
            &ckpt_bytes,
            resolved_rep,
            &mut host,
            cancel,
            Some(cancel_reason),
        ),
        None => PtcVmRunner::run_script_v2(
            start.exec_id,
            &script_str,
            start.is_codemode_plan_json,
            &start.limits,
            allowed,
            &mut host,
            cancel,
            Some(cancel_reason),
        ),
    };
    match result {
        srx_wasm::ptc::PtcV2Step::Done(done) => {
            let exit_code = exit_code_for_outcome(&done.outcome);
            let body_bytes = encode_done_within_cap(done)?;
            let env = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: CMD_PTC_WORKER_DONE,
                body_bytes,
                ext_bytes: Vec::new(),
            };
            write_wire_frame(
                &mut host.writer,
                SocketPlane::Worker,
                FrameFlags::empty(),
                host.send_seq,
                &env,
                false,
            )
            .map_err(|e| format!("write CMD_PTC_WORKER_DONE failed: {e}"))?;
            Ok(exit_code)
        }
        srx_wasm::ptc::PtcV2Step::Suspended(ckpt) => {
            let body_bytes = postcard::to_allocvec(&ckpt).map_err(|e| e.to_string())?;
            if body_bytes.len() > MAX_FRAME_BYTES {
                return Err("CMD_PTC_WORKER_CHECKPOINT exceeds MAX_FRAME_BYTES".to_owned());
            }
            let flags = if body_bytes.len() > INLINE_PAYLOAD_CAP {
                FrameFlags::WORKER_LARGE_INLINE
            } else {
                FrameFlags::empty()
            };
            let env = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: CMD_PTC_WORKER_CHECKPOINT,
                body_bytes,
                ext_bytes: Vec::new(),
            };
            write_wire_frame(
                &mut host.writer,
                SocketPlane::Worker,
                flags,
                host.send_seq,
                &env,
                false,
            )
            .map_err(|e| format!("write CMD_PTC_WORKER_CHECKPOINT failed: {e}"))?;
            Ok(0)
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match arg_refs.as_slice() {
        ["--self-test"] => match run_self_test() {
            Ok(()) => println!("OK: srx-wasm self-test passed"),
            Err(err) => {
                eprintln!("ERROR: {err}");
                std::process::exit(1);
            }
        },
        ["--ptc-demo-json"] => match run_self_test() {
            Ok(()) => {
                let out = json!({
                    "schema": "sharbh.proof-lab/v1",
                    "lab": "ptc",
                    "status": "LocalLive",
                    "engine": "srx-wasm",
                    "provenance": "Local Engine · Lab Fixture",
                    "wit_version": "sharbh:core@1.0.0",
                    "self_test_ok": true,
                    "passed": true,
                });
                println!("{out}");
            }
            Err(err) => {
                let out = json!({
                    "schema": "sharbh.proof-lab/v1",
                    "lab": "ptc",
                    "status": "Blocked_MissingPrereq",
                    "engine": "srx-wasm",
                    "provenance": "Local Engine · Self-Test Failed",
                    "wit_version": "sharbh:core@1.0.0",
                    "self_test_ok": false,
                    "reason": err,
                    "passed": false,
                });
                println!("{out}");
                std::process::exit(1);
            }
        },
        ["--wit"] => {
            print!("{SHARBH_CORE_WIT}");
        }
        ["--wit-v2"] => {
            print!("{}", srx_wit::SHARBH_CORE_V2_WIT);
        }
        ["--check-plugin", path] => {
            if let Err(err) = run_check_plugin(path, false) {
                eprintln!("ERROR: {err}");
                std::process::exit(1);
            }
        }
        ["--check-plugin", path, "--json"] | ["--json", "--check-plugin", path] => {
            if let Err(err) = run_check_plugin(path, true) {
                eprintln!("ERROR: {err}");
                std::process::exit(1);
            }
        }
        ["--worker-ptc", "--worker-fd", fd] | ["--worker-fd", fd, "--worker-ptc"] => {
            match run_worker_ptc(fd, false) {
                Ok(code) => std::process::exit(code),
                Err(err) => {
                    eprintln!("ERROR: {err}");
                    std::process::exit(2);
                }
            }
        }
        ["--worker-ptc", "--resume", "--worker-fd", fd]
        | ["--worker-ptc", "--worker-fd", fd, "--resume"]
        | ["--worker-fd", fd, "--worker-ptc", "--resume"] => match run_worker_ptc(fd, true) {
            Ok(code) => std::process::exit(code),
            Err(err) => {
                eprintln!("ERROR: {err}");
                std::process::exit(2);
            }
        },
        _ => {
            eprintln!(
                "Usage: srx-wasm <--self-test|--wit|--wit-v2|--check-plugin <path> [--json]|--worker-ptc [--resume] --worker-fd <fd>>"
            );
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{asm_fixture, read_portable_wasm_nofollow};
    use std::fs;
    use std::path::Path;

    #[test]
    fn read_portable_wasm_hardening_checks() -> Result<(), Box<dyn std::error::Error>> {
        let base =
            std::env::temp_dir().join(format!("srx-wasm-main-harden-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base)?;

        // Valid portable WASM module succeeds.
        let valid = base.join("add.wasm");
        let add_bytes = asm_fixture::add_module();
        fs::write(&valid, &add_bytes)?;
        assert_eq!(read_portable_wasm_nofollow(&valid)?, add_bytes);

        // Unsafe paths rejected.
        for bad in [
            "",
            "/tmp/a\nb.wasm",
            "/tmp/a\u{202E}b.wasm",
            "/tmp/a\u{E0061}b.wasm",
        ] {
            assert!(read_portable_wasm_nofollow(Path::new(bad)).is_err());
        }

        // Disguised native binaries fail fast with precompiled/rejected message.
        for (name, hdr) in [
            ("elf.wasm", b"\x7fELF\x02\x01\x01\x00".as_slice()),
            (
                "macho64.wasm",
                b"\xCF\xFA\xED\xFE\x00\x00\x00\x00".as_slice(),
            ),
            ("fat.wasm", b"\xBE\xBA\xFE\xCA\x00\x00\x00\x00".as_slice()),
            ("pe.wasm", b"MZ\x90\x00\x03\x00\x00\x00".as_slice()),
        ] {
            let p = base.join(name);
            fs::write(&p, hdr)?;
            let err = read_portable_wasm_nofollow(&p).err().unwrap_or_default();
            assert!(
                err.contains("precompiled") && err.contains("rejected"),
                "{name}: {err}"
            );
        }

        // Short file and directory rejected.
        let short = base.join("short.wasm");
        fs::write(&short, b"\x00asm")?;
        assert!(read_portable_wasm_nofollow(&short).is_err());
        assert!(read_portable_wasm_nofollow(&base).is_err());

        #[cfg(unix)]
        {
            let link = base.join("link.wasm");
            std::os::unix::fs::symlink(&valid, &link)?;
            let err = read_portable_wasm_nofollow(&link).err().unwrap_or_default();
            assert!(err.contains("symlink"), "unexpected symlink err: {err}");
        }

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn ptc_worker_start_and_cancel_reason_hardening() {
        use super::{
            MAX_PTC_CANCEL_REASON_BYTES, MAX_PTC_CAPABILITY_NAME_BYTES,
            MAX_PTC_DECLARED_CAPABILITIES, PTC_MAX_SCRIPT_BYTES, PtcWorkerStart,
            sanitize_cancel_reason, validate_ptc_worker_start,
        };
        use srx_proto::ptc::PtcScriptLimits;

        let valid = PtcWorkerStart {
            exec_id: 42,
            script_utf8: b"return 1;".to_vec(),
            is_codemode_plan_json: false,
            limits: PtcScriptLimits::default(),
            allowed_tool_names: vec!["fs.read".to_owned(), "git_status".to_owned()],
        };
        assert!(validate_ptc_worker_start(&valid).is_ok());

        let empty_script = PtcWorkerStart {
            script_utf8: Vec::new(),
            ..valid.clone()
        };
        assert!(validate_ptc_worker_start(&empty_script).is_err());

        let huge_script = PtcWorkerStart {
            script_utf8: vec![b'a'; PTC_MAX_SCRIPT_BYTES + 1],
            ..valid.clone()
        };
        assert!(validate_ptc_worker_start(&huge_script).is_err());

        let too_many_caps = PtcWorkerStart {
            allowed_tool_names: (0..=MAX_PTC_DECLARED_CAPABILITIES)
                .map(|i| format!("t{i}"))
                .collect(),
            ..valid.clone()
        };
        assert!(validate_ptc_worker_start(&too_many_caps).is_err());

        for bad_cap in [
            "".to_owned(),
            "a".repeat(MAX_PTC_CAPABILITY_NAME_BYTES + 1),
            "bad cap".to_owned(),
            "bad\ncap".to_owned(),
            "bad\u{202E}cap".to_owned(),
            "bad\u{E0061}cap".to_owned(),
        ] {
            let s = PtcWorkerStart {
                allowed_tool_names: vec![bad_cap],
                ..valid.clone()
            };
            assert!(validate_ptc_worker_start(&s).is_err());
        }

        let cleaned = sanitize_cancel_reason("  stop\n\u{202E}\u{E0061}now  ");
        assert_eq!(cleaned, "stopnow");
        assert_eq!(
            sanitize_cancel_reason(" \t\r\n\u{202E}\u{FEFF} "),
            "cancelled"
        );
        let long_raw = "é".repeat(MAX_PTC_CANCEL_REASON_BYTES);
        let truncated = sanitize_cancel_reason(&long_raw);
        assert!(truncated.len() <= MAX_PTC_CANCEL_REASON_BYTES);
        assert!(!truncated.is_empty());
    }
}
