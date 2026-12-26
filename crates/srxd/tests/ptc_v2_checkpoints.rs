#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `v0.2.0` PTC sequential mutations, LIFO rollback, AEAD suspend/resume,
//! restart persistence, drift guard (`PTC_E011_CHECKPOINT_DRIFT`), and CRL revocation purge.

use srx_kernel::{BreakerConfig, EgressTier, PtcConfig, SecurityAxes};
use srx_policy::CedarPolicyEngine;
use srx_proto::ptc::{PtcDiagCode, PtcResumeReq, PtcRunReq, PtcScriptLimits, PtcScriptOutcome};
use srx_proto::{AgentMode, SessionId, SurfaceKind};
use srx_store::{AuditStore, KernelStore};
use srxd::ptc::{PtcRunCtx, PtcSupervisor};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use uuid::Uuid;

fn no_mcp(_: &str, _: &str, _: &serde_json::Value) -> Result<serde_json::Value, String> {
    Err("unexpected mcp call".to_owned())
}

fn locate_srx_wasm_for_test() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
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

fn setup_dirs(tag: &str) -> Result<(PathBuf, PathBuf, PathBuf), Box<dyn std::error::Error>> {
    let base = std::env::temp_dir().join(format!("srxd-ptc-v2-{tag}-{}", Uuid::now_v7()));
    let ws = base.join("ws");
    let state = base.join("state");
    std::fs::create_dir_all(&ws)?;
    std::fs::create_dir_all(&state)?;
    // Seed a minimal .git/HEAD so drift tests work without spawning git.
    std::fs::create_dir_all(ws.join(".git"))?;
    std::fs::write(
        ws.join(".git/HEAD"),
        "1111111111111111111111111111111111111111\n",
    )?;
    Ok((base, ws, state))
}

fn mut_config() -> PtcConfig {
    PtcConfig {
        allow_mutations: true,
        ..PtcConfig::default()
    }
}

fn internet_axes() -> SecurityAxes {
    SecurityAxes {
        egress: EgressTier::InternetRelay,
        ..SecurityAxes::default()
    }
}

#[tokio::test]
async fn sequential_mutations_complete_with_rollback_handle_and_undo()
-> Result<(), Box<dyn std::error::Error>> {
    let Some(wasm_bin) = locate_srx_wasm_for_test() else {
        eprintln!("SKIP: srx-wasm binary not found next to test binary");
        return Ok(());
    };
    let (base, ws, state) = setup_dirs("undo")?;
    std::fs::write(ws.join("existing.txt"), "hello world")?;

    let policy = RwLock::new(CedarPolicyEngine::new([0x11u8; 32])?);
    let kdb = Arc::new(Mutex::new(KernelStore::open(&state.join("srx-kernel.db"))?));
    let audit = Arc::new(Mutex::new(AuditStore::open_in_memory(
        BreakerConfig::default(),
    )?));
    let sup = PtcSupervisor::new(mut_config());
    sup.set_wasm_bin_override(Some(wasm_bin));

    let script = r#"
const a = await tools.call("edit_file", { path: "existing.txt", target: "world", replacement: "sharbh" });
const b = await tools.call("write_file", { path: "created.txt", content: "new file" });
return { a: a.ok, b: b.ok };
"#;
    let rep = sup
        .run_ptc(
            PtcRunReq {
                exec_id: 101,
                session_id: SessionId([0xA1; 16]),
                script_utf8: script.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["edit_file".to_owned(), "write_file".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: SecurityAxes::default(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb),
                audit_db: &audit,
                mcp_caller: no_mcp,
            },
        )
        .await?;
    assert!(matches!(rep.outcome, PtcScriptOutcome::Completed { .. }));
    assert_eq!(
        std::fs::read_to_string(ws.join("existing.txt"))?,
        "hello sharbh"
    );
    assert_eq!(std::fs::read_to_string(ws.join("created.txt"))?, "new file");

    let handle = rep
        .trace
        .rollback_handle
        .ok_or("expected TurnRollbackHandle on completed mutating run")?;
    let rolled = sup.apply_turn_rollback(&ws, &state, Some(&kdb), &handle)?;
    assert_eq!(
        rolled,
        vec!["created.txt".to_owned(), "existing.txt".to_owned()]
    );
    assert_eq!(
        std::fs::read_to_string(ws.join("existing.txt"))?,
        "hello world"
    );
    assert!(!ws.join("created.txt").exists());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[tokio::test]
async fn auto_lifo_rollback_on_failure_and_mixed_promise_all_denied()
-> Result<(), Box<dyn std::error::Error>> {
    let Some(wasm_bin) = locate_srx_wasm_for_test() else {
        eprintln!("SKIP: srx-wasm binary not found next to test binary");
        return Ok(());
    };
    let (base, ws, state) = setup_dirs("lifo")?;
    std::fs::write(ws.join("existing.txt"), "original")?;

    let policy = RwLock::new(CedarPolicyEngine::new([0x12u8; 32])?);
    let kdb = Arc::new(Mutex::new(KernelStore::open(&state.join("srx-kernel.db"))?));
    let audit = Arc::new(Mutex::new(AuditStore::open_in_memory(
        BreakerConfig::default(),
    )?));
    let sup = PtcSupervisor::new(mut_config());
    sup.set_wasm_bin_override(Some(wasm_bin));

    // Step 1 mutates existing.txt, step 2 creates temp.txt, step 3 fails trying to edit missing file.
    let fail_script = r#"
await tools.call("edit_file", { path: "existing.txt", target: "original", replacement: "dirty" });
await tools.call("write_file", { path: "temp.txt", content: "temp" });
await tools.call("edit_file", { path: "missing.txt", target: "x", replacement: "y" });
return true;
"#;
    let rep = sup
        .run_ptc(
            PtcRunReq {
                exec_id: 102,
                session_id: SessionId([0xA2; 16]),
                script_utf8: fail_script.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["edit_file".to_owned(), "write_file".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: SecurityAxes::default(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb),
                audit_db: &audit,
                mcp_caller: no_mcp,
            },
        )
        .await?;
    assert!(matches!(rep.outcome, PtcScriptOutcome::Failed { .. }));
    assert_eq!(
        rep.trace.rolled_back_paths,
        vec!["temp.txt".to_owned(), "existing.txt".to_owned()]
    );
    assert_eq!(
        std::fs::read_to_string(ws.join("existing.txt"))?,
        "original"
    );
    assert!(!ws.join("temp.txt").exists());

    // Promise.all with a write must fail closed with PTC_E005_MIXED_PROMISE_ALL even when allow_mutations = true.
    let mixed_script = r#"
return await Promise.all([
  tools.call("read_file", { path: "existing.txt" }),
  tools.call("write_file", { path: "bad.txt", content: "nope" })
]);
"#;
    let mixed_rep = sup
        .run_ptc(
            PtcRunReq {
                exec_id: 103,
                session_id: SessionId([0xA2; 16]),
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
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb),
                audit_db: &audit,
                mcp_caller: no_mcp,
            },
        )
        .await?;
    assert!(matches!(
        mixed_rep.outcome,
        PtcScriptOutcome::PolicyBlocked { ref diagnostic }
            if diagnostic.code == PtcDiagCode::E005MixedPromiseAll
    ));
    assert!(!ws.join("bad.txt").exists());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[tokio::test]
async fn suspend_survives_restart_resume_replay_deny_drift_and_crl_revoke()
-> Result<(), Box<dyn std::error::Error>> {
    let Some(wasm_bin) = locate_srx_wasm_for_test() else {
        eprintln!("SKIP: srx-wasm binary not found next to test binary");
        return Ok(());
    };
    let (base, ws, state) = setup_dirs("resume")?;
    std::fs::write(ws.join("note.txt"), "before")?;

    let policy = RwLock::new(CedarPolicyEngine::new([0x13u8; 32])?);
    let db_path = state.join("srx-kernel.db");
    let audit = Arc::new(Mutex::new(AuditStore::open_in_memory(
        BreakerConfig::default(),
    )?));
    let sid = SessionId([0xB1; 16]);
    let script = r#"
await tools.call("edit_file", { path: "note.txt", target: "before", replacement: "after" });
const res = await tools.call("ops__deploy", { path: "note.txt", env: "prod" });
return { deployed: res.deployed, path: res.path };
"#;
    let fake_mcp = |srv: &str, tool: &str, args: &serde_json::Value| {
        if srv == "ops" && tool == "deploy" {
            Ok(serde_json::json!({ "deployed": true, "path": args["path"] }))
        } else {
            Err(format!("unexpected mcp {srv}:{tool}"))
        }
    };

    // 1. Run until ExternalMutation suspends.
    let (ckpt_id, nonce) = {
        let kdb = Arc::new(Mutex::new(KernelStore::open(&db_path)?));
        let sup = PtcSupervisor::new(mut_config());
        sup.set_wasm_bin_override(Some(wasm_bin.clone()));
        let rep = sup
            .run_ptc(
                PtcRunReq {
                    exec_id: 201,
                    session_id: sid,
                    script_utf8: script.as_bytes().to_vec(),
                    is_codemode_plan_json: false,
                    limits: PtcScriptLimits::default(),
                    declared_capabilities: vec!["edit_file".to_owned(), "ops__deploy".to_owned()],
                },
                PtcRunCtx {
                    workspace_root: &ws,
                    state_dir: &state,
                    policy_engine: &policy,
                    axes: internet_axes(),
                    agent_mode: AgentMode::Build,
                    surface_kind: SurfaceKind::DesktopGui,
                    mcp_scope: None,
                    kernel_db: Some(&kdb),
                    audit_db: &audit,
                    mcp_caller: fake_mcp,
                },
            )
            .await?;
        match rep.outcome {
            PtcScriptOutcome::Suspended {
                checkpoint_id,
                approval_nonce,
                non_reversible,
                ..
            } => {
                assert!(non_reversible);
                (checkpoint_id, approval_nonce)
            }
            other => return Err(format!("expected Suspended, got {other:?}").into()),
        }
    };
    assert_eq!(std::fs::read_to_string(ws.join("note.txt"))?, "after");

    // 2. Simulate daemon restart (new KernelStore + new PtcSupervisor reloading ptc-seal.key).
    let kdb2 = Arc::new(Mutex::new(KernelStore::open(&db_path)?));
    let sup2 = PtcSupervisor::new(mut_config());
    sup2.set_wasm_bin_override(Some(wasm_bin.clone()));
    let resume_req = PtcResumeReq {
        checkpoint_id: ckpt_id,
        session_id: sid,
        approval_nonce: nonce,
        approved: true,
        approval_receipt: None,
        declassification: None,
    };
    let resumed = sup2
        .resume_ptc(
            resume_req.clone(),
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: internet_axes(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb2),
                audit_db: &audit,
                mcp_caller: fake_mcp,
            },
        )
        .await?;
    match resumed.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            let v: serde_json::Value = serde_json::from_slice(&output_json)?;
            assert_eq!(v["deployed"], true);
            assert_eq!(v["path"], "note.txt");
        }
        other => return Err(format!("expected Completed after resume, got {other:?}").into()),
    }

    // 3. Replaying the same PtcResumeReq must fail closed.
    let replay_err = sup2
        .resume_ptc(
            resume_req,
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: internet_axes(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb2),
                audit_db: &audit,
                mcp_caller: fake_mcp,
            },
        )
        .await;
    assert!(replay_err.is_err());

    // 4. Deny on resume rolls back local edit in LIFO order.
    std::fs::write(ws.join("note.txt"), "before")?;
    let susp_deny = sup2
        .run_ptc(
            PtcRunReq {
                exec_id: 202,
                session_id: sid,
                script_utf8: script.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["edit_file".to_owned(), "ops__deploy".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: internet_axes(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb2),
                audit_db: &audit,
                mcp_caller: fake_mcp,
            },
        )
        .await?;
    let (ckpt_d, nonce_d) = match susp_deny.outcome {
        PtcScriptOutcome::Suspended {
            checkpoint_id,
            approval_nonce,
            ..
        } => (checkpoint_id, approval_nonce),
        other => return Err(format!("expected Suspended for deny, got {other:?}").into()),
    };
    let denied = sup2
        .resume_ptc(
            PtcResumeReq {
                checkpoint_id: ckpt_d,
                session_id: sid,
                approval_nonce: nonce_d,
                approved: false,
                approval_receipt: None,
                declassification: None,
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: internet_axes(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb2),
                audit_db: &audit,
                mcp_caller: fake_mcp,
            },
        )
        .await?;
    assert!(matches!(
        denied.outcome,
        PtcScriptOutcome::PolicyBlocked { .. }
    ));
    assert_eq!(denied.trace.rolled_back_paths, vec!["note.txt".to_owned()]);
    assert_eq!(std::fs::read_to_string(ws.join("note.txt"))?, "before");

    // 5. Drift guard returns PTC_E011_CHECKPOINT_DRIFT without clobbering external edit.
    let susp_drift = sup2
        .run_ptc(
            PtcRunReq {
                exec_id: 203,
                session_id: sid,
                script_utf8: script.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["edit_file".to_owned(), "ops__deploy".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: internet_axes(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb2),
                audit_db: &audit,
                mcp_caller: fake_mcp,
            },
        )
        .await?;
    let (ckpt_dr, nonce_dr) = match susp_drift.outcome {
        PtcScriptOutcome::Suspended {
            checkpoint_id,
            approval_nonce,
            ..
        } => (checkpoint_id, approval_nonce),
        other => return Err(format!("expected Suspended for drift, got {other:?}").into()),
    };
    std::fs::write(ws.join("note.txt"), "external-user-edit")?;
    let drifted = sup2
        .resume_ptc(
            PtcResumeReq {
                checkpoint_id: ckpt_dr,
                session_id: sid,
                approval_nonce: nonce_dr,
                approved: true,
                approval_receipt: None,
                declassification: None,
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: internet_axes(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb2),
                audit_db: &audit,
                mcp_caller: fake_mcp,
            },
        )
        .await?;
    assert!(matches!(
        drifted.outcome,
        PtcScriptOutcome::Failed { ref diagnostic }
            if diagnostic.code == PtcDiagCode::E011CheckpointDrift
    ));
    assert_eq!(
        std::fs::read_to_string(ws.join("note.txt"))?,
        "external-user-edit"
    );

    // 6. Global CRL revocation invalidates suspended checkpoint.
    std::fs::write(ws.join("note.txt"), "before")?;
    let susp_crl = sup2
        .run_ptc(
            PtcRunReq {
                exec_id: 204,
                session_id: sid,
                script_utf8: script.as_bytes().to_vec(),
                is_codemode_plan_json: false,
                limits: PtcScriptLimits::default(),
                declared_capabilities: vec!["edit_file".to_owned(), "ops__deploy".to_owned()],
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: internet_axes(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb2),
                audit_db: &audit,
                mcp_caller: fake_mcp,
            },
        )
        .await?;
    let (ckpt_crl, nonce_crl) = match susp_crl.outcome {
        PtcScriptOutcome::Suspended {
            checkpoint_id,
            approval_nonce,
            ..
        } => (checkpoint_id, approval_nonce),
        other => return Err(format!("expected Suspended for crl, got {other:?}").into()),
    };
    {
        let guard = kdb2.lock().map_err(|_| "kernel_db lock poisoned")?;
        let revoked = guard.expire_all_ptc_checkpoints(i64::MAX / 2)?;
        assert_eq!(revoked.len(), 1);
    }
    let crl_err = sup2
        .resume_ptc(
            PtcResumeReq {
                checkpoint_id: ckpt_crl,
                session_id: sid,
                approval_nonce: nonce_crl,
                approved: true,
                approval_receipt: None,
                declassification: None,
            },
            PtcRunCtx {
                workspace_root: &ws,
                state_dir: &state,
                policy_engine: &policy,
                axes: internet_axes(),
                agent_mode: AgentMode::Build,
                surface_kind: SurfaceKind::DesktopGui,
                mcp_scope: None,
                kernel_db: Some(&kdb2),
                audit_db: &audit,
                mcp_caller: fake_mcp,
            },
        )
        .await;
    assert!(crl_err.is_err());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}
