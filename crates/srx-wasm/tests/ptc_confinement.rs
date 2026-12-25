#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Three-OS confinement, FD-leak, and `<= 1 s` cancel probes for `srx-wasm --worker-ptc`.

use srx_proto::ptc::{
    CMD_PTC_WORKER_CANCEL, CMD_PTC_WORKER_DONE, CMD_PTC_WORKER_START, PtcDiagCode, PtcScriptLimits,
    PtcScriptOutcome, PtcWorkerCancel, PtcWorkerDone, PtcWorkerStart,
};
use srx_proto::{
    FrameFlags, ProtoVersion, RpcEnvelope, SocketPlane, StreamSeqTracker, read_wire_frame,
    write_wire_frame,
};
use std::io::Read;
use std::process::Command;
use std::time::{Duration, Instant};

fn wasm_bin() -> &'static str {
    env!("CARGO_BIN_EXE_srx-wasm")
}

#[test]
fn self_test_and_invalid_worker_fd_fail_closed() -> Result<(), Box<dyn std::error::Error>> {
    let ok = Command::new(wasm_bin()).arg("--self-test").status()?;
    assert!(ok.success(), "srx-wasm --self-test failed: {ok}");

    let bad_fd = Command::new(wasm_bin())
        .args(["--worker-ptc", "--worker-fd", "not-a-number"])
        .output()?;
    assert!(!bad_fd.status.success());
    Ok(())
}

#[cfg(unix)]
fn write_ptc_frame<T: serde::Serialize>(
    writer: &mut std::fs::File,
    seq: u64,
    kind: u16,
    msg: &T,
) -> Result<(), Box<dyn std::error::Error>> {
    let body_bytes = postcard::to_stdvec(msg)?;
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
    )?;
    Ok(())
}

#[cfg(unix)]
fn read_ptc_frame(
    reader: &mut std::fs::File,
    seq: &mut StreamSeqTracker,
) -> Result<RpcEnvelope, Box<dyn std::error::Error>> {
    let (_hdr, env) = read_wire_frame(reader, false, seq)?;
    Ok(env)
}

#[cfg(unix)]
fn spawn_confined_wasm(
    ws: &std::path::Path,
) -> Result<
    (
        srx_sandbox::ChildProcessHandle,
        std::fs::File,
        std::fs::File,
    ),
    Box<dyn std::error::Error>,
> {
    use std::collections::BTreeMap;
    use std::os::fd::{AsRawFd, OwnedFd};
    use std::os::unix::net::UnixStream;

    let (parent_stream, child_stream) = UnixStream::pair()?;
    let child_fd = child_stream.as_raw_fd() as u64;
    let plan = srx_sandbox::JailPlan {
        worktree_root: ws.to_string_lossy().into_owned(),
        read_only_mounts: Vec::new(),
        writable_dirs: Vec::new(),
        command: vec![
            wasm_bin().to_owned(),
            "--worker-ptc".to_owned(),
            "--worker-fd".to_owned(),
            child_fd.to_string(),
        ],
        clean_env: srx_sandbox::scrub_child_env(&BTreeMap::new()),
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
    let handle = srx_sandbox::spawn_confined_process(&plan)?;
    drop(child_stream);
    let owned: OwnedFd = parent_stream.into();
    let reader = std::fs::File::from(owned);
    let writer = reader.try_clone()?;
    Ok((handle, reader, writer))
}

#[cfg(unix)]
#[test]
fn confined_worker_blocks_fs_net_fd_leak_and_cancels_within_1s()
-> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::net::UnixStream;

    let ws = std::env::temp_dir().join(format!("srx-ptc-confine-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ws);
    std::fs::create_dir_all(&ws)?;
    std::fs::write(ws.join(".env"), "SECRET=nope\n")?;

    // Probe A: FS escape / .env / network globals fail statically with zero host batch.
    for (exec_id, script) in [
        (1u64, r#"return require("fs").readFileSync(".env");"#),
        (2u64, r#"return fetch("http://127.0.0.1:1/secret");"#),
    ] {
        let (mut child, mut reader, mut writer) = spawn_confined_wasm(&ws)?;
        write_ptc_frame(
            &mut writer,
            0,
            CMD_PTC_WORKER_START,
            &PtcWorkerStart {
                exec_id,
                script_utf8: script.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                allowed_tool_names: vec!["read_file".to_owned()],
            },
        )?;
        let mut seq = StreamSeqTracker::new();
        let env = read_ptc_frame(&mut reader, &mut seq)?;
        assert_eq!(env.kind, CMD_PTC_WORKER_DONE);
        let done: PtcWorkerDone = postcard::from_bytes(&env.body_bytes)?;
        assert!(matches!(
            done.outcome,
            PtcScriptOutcome::Failed { ref diagnostic }
                if matches!(diagnostic.code, PtcDiagCode::E001UnsupportedSyntax | PtcDiagCode::E003UnknownTool)
        ));
        let _ = srx_sandbox::terminate_process_group(&mut child, Duration::from_millis(200));
    }

    // Probe B: Unrelated CLOEXEC socketpair is not inherited into the confined child.
    let (mut probe_parent, probe_extra) = UnixStream::pair().map_err(|e| format!("pair: {e}"))?;
    let (mut child, mut reader, mut writer) = spawn_confined_wasm(&ws)?;
    drop(probe_extra);
    probe_parent
        .set_nonblocking(true)
        .map_err(|e| format!("set_nonblocking: {e}"))?;
    let mut byte = [0u8; 1];
    let deadline = Instant::now() + Duration::from_millis(500);
    let eof_n = loop {
        match probe_parent.read(&mut byte) {
            Ok(n) => break n,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => return Err(format!("probe read failed (FD may have leaked): {e}").into()),
        }
    };
    assert_eq!(eof_n, 0, "unrelated FD leaked into confined srx-wasm child");

    // Probe C: CMD_PTC_WORKER_CANCEL terminates an active loop within 1 second.
    write_ptc_frame(
        &mut writer,
        0,
        CMD_PTC_WORKER_START,
        &PtcWorkerStart {
            exec_id: 3,
            script_utf8: b"let i = 0; while (i < 999999999) { i = i + 1; } return i;".to_vec(),
            is_codemode_plan_json: false,
            limits: PtcScriptLimits {
                max_vm_ops: 1_000_000,
                vm_cpu_timeout_ms: 10_000,
                total_wall_timeout_ms: 30_000,
                ..PtcScriptLimits::default()
            },
            allowed_tool_names: Vec::new(),
        },
    )
    .map_err(|e| format!("write start 3: {e}"))?;
    let t0 = Instant::now();
    write_ptc_frame(
        &mut writer,
        1,
        CMD_PTC_WORKER_CANCEL,
        &PtcWorkerCancel {
            exec_id: 3,
            reason: "confinement_cancel_probe".to_owned(),
        },
    )
    .map_err(|e| format!("write cancel 3: {e}"))?;
    let mut seq = StreamSeqTracker::new();
    let env = read_ptc_frame(&mut reader, &mut seq).map_err(|e| format!("read done 3: {e}"))?;
    let elapsed = t0.elapsed();
    assert!(
        elapsed <= Duration::from_secs(1),
        "cancel exceeded 1s SLA: {elapsed:?}"
    );
    assert_eq!(env.kind, CMD_PTC_WORKER_DONE);
    let done: PtcWorkerDone = postcard::from_bytes(&env.body_bytes)?;
    assert!(matches!(
        done.outcome,
        PtcScriptOutcome::Cancelled { .. } | PtcScriptOutcome::BudgetExceeded { .. }
    ));
    let _ = srx_sandbox::terminate_process_group(&mut child, Duration::from_millis(200));

    let _ = std::fs::remove_dir_all(&ws);
    Ok(())
}
