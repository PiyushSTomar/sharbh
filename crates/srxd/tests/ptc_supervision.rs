#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live end-to-end supervision tests for `srxd::ptc::PtcSupervisor` and confined `srx-wasm`.

use srx_kernel::{BreakerConfig, PtcConfig, SecurityAxes};
use srx_policy::CedarPolicyEngine;
use srx_proto::ptc::{PtcDiagCode, PtcRunReq, PtcScriptLimits, PtcScriptOutcome, PtcStatusReq};
use srx_proto::{AgentMode, SessionId, SurfaceKind};
use srx_store::AuditStore;
use srxd::ptc::{PtcRunCtx, PtcSupervisor};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

fn no_mcp(_: &str, _: &str, _: &serde_json::Value) -> Result<serde_json::Value, String> {
    Err("unexpected mcp call".to_owned())
}

fn locate_srx_wasm_for_test() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    // Walk up from target/debug/build/... or target/debug/deps/ to target/debug/srx-wasm.
    for ancestor in exe.ancestors() {
        let candidate = ancestor.join(if cfg!(windows) {
            "srx-wasm.exe"
        } else {
            "srx-wasm"
        });
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn setup_dirs(tag: &str) -> Result<(PathBuf, PathBuf), Box<dyn std::error::Error>> {
    let base = std::env::temp_dir().join(format!("srxd-ptc-test-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let ws = base.join("ws");
    let state = base.join("state");
    std::fs::create_dir_all(&ws)?;
    std::fs::create_dir_all(&state)?;
    Ok((ws, state))
}

#[tokio::test]
async fn ptc_supervisor_live_multifile_env_deny_spill_preflight_and_cancel()
-> Result<(), Box<dyn std::error::Error>> {
    let Some(wasm_bin) = locate_srx_wasm_for_test() else {
        eprintln!(
            "SKIP: srx-wasm binary not found next to test binary (run cargo build -p srx-wasm)"
        );
        return Ok(());
    };
    let (ws, state) = setup_dirs("live")?;
    std::fs::write(ws.join("a.txt"), "alpha line 1\nalpha error\n")?;
    std::fs::write(ws.join("b.txt"), "beta line 1\nbeta error\n")?;
    std::fs::write(ws.join(".env"), "TOP_SECRET=do-not-read\n")?;
    let fake_gh = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let mut big = "clean line\n".repeat(4_800);
    big.push_str(&format!("token={fake_gh}\n"));
    std::fs::write(ws.join("big.txt"), big)?;

    let audit_db = Arc::new(Mutex::new(AuditStore::open(
        &state.join("srx-audit.db"),
        BreakerConfig::default(),
    )?));
    let policy = RwLock::new(CedarPolicyEngine::new([0x11u8; 32])?);
    let sup = Arc::new(PtcSupervisor::new(PtcConfig::default()));
    sup.set_wasm_bin_override(Some(wasm_bin));

    // 1. Multi-file Promise.all read returns exact summary and writes 1 audit event + 1 receipt.
    let script_multi = r#"
const files = ["a.txt", "b.txt"];
const res = await Promise.all(files.map(f => tools.call("read_file", { path: f })));
const errs = [];
for (const r of res) {
  if (r.content.includes("error")) {
    errs.push(r.path);
  }
}
return { count: res.length, errs };
"#;
    let rep = sup
        .run_ptc(
            PtcRunReq {
                exec_id: 1,
                session_id: SessionId([1u8; 16]),
                script_utf8: script_multi.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["read_file".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: SecurityAxes::default(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::Cli,
                mcp_scope: None,
                kernel_db: None,
                audit_db: &audit_db,
                mcp_caller: no_mcp,
            },
        )
        .await?;
    match rep.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            let v: serde_json::Value = serde_json::from_slice(&output_json)?;
            assert_eq!(v["count"], 2);
            assert_eq!(v["errs"], serde_json::json!(["a.txt", "b.txt"]));
        }
        other => return Err(format!("expected Completed, got {other:?}").into()),
    }
    assert_eq!(rep.trace.host_calls_used, 2);
    if let Ok(audit) = audit_db.lock() {
        let events = audit.recent_events(10, None)?;
        assert_eq!(events.len(), 1);
    }

    // 2. .env read denied cleanly via workspace_ro.
    let env_rep = sup
        .run_ptc(
            PtcRunReq {
                exec_id: 2,
                session_id: SessionId([1u8; 16]),
                script_utf8: br#"return await tools.call("read_file", { path: ".env" });"#.to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["read_file".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: SecurityAxes::default(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::Cli,
                mcp_scope: None,
                kernel_db: None,
                audit_db: &audit_db,
                mcp_caller: no_mcp,
            },
        )
        .await?;
    assert!(!matches!(
        env_rep.outcome,
        PtcScriptOutcome::Completed { .. }
    ));

    // 3. Oversized (> 48 KiB) reply containing secret is scrubbed BEFORE spill, then read_cas_span returns clean slice.
    let spill_script = r#"
const r = await tools.call("read_file", { path: "big.txt" });
const span = await tools.call("read_cas_span", { slot_id: r.slot_id, offset: r.byte_len - 200, max_bytes: 512 });
return { spilled: r.__ptc_cas_handle, eof: span.eof, has_redacted: span.data.includes("[REDACTED") };
"#;
    let spill_rep = sup
        .run_ptc(
            PtcRunReq {
                exec_id: 3,
                session_id: SessionId([1u8; 16]),
                script_utf8: spill_script.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["read_file".to_owned(), "read_cas_span".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: SecurityAxes::default(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::Cli,
                mcp_scope: None,
                kernel_db: None,
                audit_db: &audit_db,
                mcp_caller: no_mcp,
            },
        )
        .await?;
    match spill_rep.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            let text = String::from_utf8_lossy(&output_json);
            assert!(!text.contains(&fake_gh), "raw secret leaked in output");
            let v: serde_json::Value = serde_json::from_slice(&output_json)?;
            assert_eq!(v["spilled"], true);
            assert_eq!(v["has_redacted"], true);
        }
        other => return Err(format!("expected Completed on spill, got {other:?}").into()),
    }
    assert!(spill_rep.trace.redacted_hits >= 1);

    // 4. Promise.all mixing read_file and write_file aborts preflight with PTC_E004 and zero calls.
    let mixed_script = r#"
return await Promise.all([
  tools.call("read_file", { path: "a.txt" }),
  tools.call("write_file", { path: "evil.txt", content: "x" }),
]);
"#;
    let mixed_rep = sup
        .run_ptc(
            PtcRunReq {
                exec_id: 4,
                session_id: SessionId([1u8; 16]),
                script_utf8: mixed_script.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["read_file".to_owned(), "write_file".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: SecurityAxes::default(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::Cli,
                mcp_scope: None,
                kernel_db: None,
                audit_db: &audit_db,
                mcp_caller: no_mcp,
            },
        )
        .await?;
    match mixed_rep.outcome {
        PtcScriptOutcome::PolicyBlocked { diagnostic } => {
            assert_eq!(diagnostic.code, PtcDiagCode::E004MutationForbidden);
            assert!(diagnostic.completed_calls.is_empty());
        }
        other => return Err(format!("expected PolicyBlocked(E004), got {other:?}").into()),
    }

    // 5. cancel_all("crl_revoked") terminates an infinite loop in < 1 s.
    let sup_cancel = Arc::clone(&sup);
    let ws_c = ws.clone();
    let state_c = state.clone();
    let cancel_task = tokio::spawn(async move {
        let wait_deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < wait_deadline {
            if sup_cancel
                .status(PtcStatusReq { exec_id: Some(5) })
                .active_workers
                >= 1
            {
                return sup_cancel.cancel_all("crl_revoked");
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        0
    });
    let cancel_started = Instant::now();
    let loop_rep = sup
        .run_ptc(
            PtcRunReq {
                exec_id: 5,
                session_id: SessionId([1u8; 16]),
                script_utf8: b"let x = 0; while (true) { x = x + 0; }".to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits {
                    max_vm_ops: 1_000_000,
                    vm_cpu_timeout_ms: 10_000,
                    total_wall_timeout_ms: 10_000,
                    ..PtcScriptLimits::default()
                },
                declared_capabilities: Vec::new(),
            },
            PtcRunCtx {
                workspace_root: &ws_c,
                state_dir: &state_c,
                policy_engine: &policy,
                axes: SecurityAxes::default(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::Cli,
                mcp_scope: None,
                kernel_db: None,
                audit_db: &audit_db,
                mcp_caller: no_mcp,
            },
        )
        .await?;
    let elapsed = cancel_started.elapsed();
    let cancelled_count = cancel_task.await?;
    assert_eq!(cancelled_count, 1);
    assert!(
        elapsed < Duration::from_secs(1),
        "cancel SLA exceeded: {elapsed:?}"
    );
    assert!(matches!(
        loop_rep.outcome,
        PtcScriptOutcome::Cancelled { ref reason } if reason == "crl_revoked"
    ));

    // Active worker count returned to zero after cleanup.
    let st = sup.status(PtcStatusReq { exec_id: None });
    assert_eq!(st.active_workers, 0);

    let _ = std::fs::remove_dir_all(ws.parent().unwrap_or(&ws));
    Ok(())
}
