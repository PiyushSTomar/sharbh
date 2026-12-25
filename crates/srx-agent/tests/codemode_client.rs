#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx_agent::AgentCodemodeClient` (`srx-proto::ptc` binary IPC,
//! `ToolOutputEnvelope` CAS spill, `LoopThrashGuard` fallback, `search_tools`, `workspace_ro`,
//! and zero `srx-wasm`/`wasmtime`/`srx-wit` linkage).

use async_trait::async_trait;
use serde_json::json;
use srx_agent::{
    AccountHandle, AgentCodemodeClient, AgentError, AgentLoopConfig, AgentLoopRunner,
    BuiltinWorkspaceTools, CancelToken, LlmError, LlmRequest, LlmTransport, LlmUsage,
    LoopThrashGuard, LoopThrashSnapshot, MAX_PTC_SYNTAX_STREAK, MAX_ZONE0_TOOLS_TOKENS, McpBridge,
    McpScopePolicy, MemoryCasStore, PromptAssembler, PtcDispatcher, StreamChunk,
    ToolOutputEnvelope, ToolResult, ToolStub, approx_tokens, build_ptc_output_envelope,
    sha256_blob, zone0_tools_json,
};
use srx_policy::{AgentMode, AutonomyMode, EgressTier, SandboxTier};
use srx_proto::ptc::{
    HARD_MAX_PTC_HOST_CALLS, HARD_MAX_PTC_TOTAL_WALL_TIMEOUT_MS, HARD_MAX_PTC_VM_OPS, McpSearchReq,
    PTC_MAX_LOG_BYTES, PtcCancelReq, PtcDiagCode, PtcDiagnostic, PtcExecutionTrace, PtcRunRep,
    PtcRunReq, PtcScriptLimits, PtcScriptOutcome, PtcStatusRep, PtcStatusReq,
};
use srx_proto::{ContentDigest, SessionId, TrustRank};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-agent-ptc3b-{label}-{nanos}-{seq}"));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir temp failed: {e}"));
    dir
}

fn sample_trace(exec_id: u64, rank_out: TrustRank) -> PtcExecutionTrace {
    PtcExecutionTrace {
        exec_id,
        script_sha256: ContentDigest([0x11u8; 32]),
        vm_ops_used: 12,
        host_calls_used: 1,
        peak_heap_bytes: 1024,
        wall_ms: 3,
        taint_rank_in: TrustRank::OperatorSigned,
        taint_rank_out: rank_out,
        rule_id: None,
        redacted_hits: 0,
        completed_calls: Vec::new(),
        rolled_back_paths: Vec::new(),
        rollback_handle: None,
    }
}

#[test]
fn encodes_valid_run_req_rejects_secrets_and_decodes_scrubbed_rep()
-> Result<(), Box<dyn std::error::Error>> {
    let client = AgentCodemodeClient::new();
    let sid = SessionId([0x07u8; 16]);

    let req = PtcRunReq {
        exec_id: 1,
        session_id: sid,
        script_utf8: br#"return await tools.read_file({ path: "Cargo.toml" });"#.to_vec(),
        is_codemode_plan_json: false,
        limits: PtcScriptLimits::default(),
        declared_capabilities: vec!["read_file".to_owned()],
    };
    let encoded = client.encode_run_req(&req)?;
    assert!(!encoded.is_empty());

    // Out-of-range limits fail closed via single-source srx-proto validation.
    let mut bad_lim = req.clone();
    bad_lim.limits.max_vm_ops = HARD_MAX_PTC_VM_OPS + 1;
    assert!(client.encode_run_req(&bad_lim).is_err());

    let mut bad_wall = req.clone();
    bad_wall.limits.total_wall_timeout_ms = HARD_MAX_PTC_TOTAL_WALL_TIMEOUT_MS + 1;
    assert!(client.encode_run_req(&bad_wall).is_err());

    let mut bad_calls = req.clone();
    bad_calls.limits.max_host_calls = HARD_MAX_PTC_HOST_CALLS + 1;
    assert!(client.encode_run_req(&bad_calls).is_err());

    // Plaintext secret in script fails closed.
    let fake_gh = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let mut secret_req = req;
    secret_req.script_utf8 = format!(r#"const t = "{fake_gh}"; return t;"#).into_bytes();
    assert!(matches!(
        client.encode_run_req(&secret_req),
        Err(AgentError::SecretBlocked)
    ));

    // Decoded reply scrubs JSON output, diagnostic fields, and caps log_utf8 at 4 KiB.
    let huge_log = format!("{fake_gh}{}", "x".repeat(PTC_MAX_LOG_BYTES + 2048));
    let rep = PtcRunRep {
        outcome: PtcScriptOutcome::Completed {
            output_json: format!(r#"{{"secret":"{fake_gh}","ok":true}}"#).into_bytes(),
        },
        log_utf8: huge_log.into_bytes(),
        trace: sample_trace(1, TrustRank::RepoUnverified),
    };
    let wire = postcard::to_stdvec(&rep)?;
    let decoded = client.decode_run_rep(&wire)?;
    assert!(decoded.log_utf8.len() <= PTC_MAX_LOG_BYTES);
    let log_str = String::from_utf8(decoded.log_utf8)?;
    assert!(!log_str.contains(&fake_gh));
    assert!(log_str.contains("[REDACTED:SRX]"));
    match decoded.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            let text = String::from_utf8(output_json)?;
            assert!(!text.contains(&fake_gh));
            assert!(text.contains("[REDACTED:SRX]"));
        }
        other => panic!("unexpected outcome: {other:?}"),
    }

    // McpSearchReq validation and encoding.
    let search_req = McpSearchReq {
        session_id: sid,
        query: "issue".to_owned(),
        max_results: 10,
    };
    assert!(!client.encode_mcp_search_req(&search_req)?.is_empty());
    Ok(())
}

#[test]
fn output_envelope_spills_large_payload_and_trace_to_cas() -> Result<(), Box<dyn std::error::Error>>
{
    let cas = MemoryCasStore::new();
    let big_output = serde_json::json!({ "data": "a".repeat(6 * 1024) }).to_string();
    let rep = PtcRunRep {
        outcome: PtcScriptOutcome::Completed {
            output_json: big_output.clone().into_bytes(),
        },
        log_utf8: b"hello".to_vec(),
        trace: sample_trace(42, TrustRank::ToolOutput),
    };
    let env: ToolOutputEnvelope = build_ptc_output_envelope(&rep, 4 * 1024, &cas, false)?;
    assert!(env.ok);
    assert!(env.truncated);
    assert!(env.inline_json.len() <= 4 * 1024);
    assert!(env.inline_json.contains("read_cas_span"));
    let out_digest = env
        .output_cas_digest
        .unwrap_or_else(|| panic!("expected output cas spill"));
    let trace_digest = env
        .trace_cas_digest
        .unwrap_or_else(|| panic!("expected trace cas spill"));
    assert_eq!(
        cas.read_span_sync(out_digest, 0, big_output.len() as u32)?,
        big_output.as_bytes()
    );
    assert!(!cas.read_span_sync(trace_digest, 0, 1024)?.is_empty());
    Ok(())
}

#[test]
fn loop_thrash_guard_tracks_ptc_syntax_streak_and_legacy_snapshot()
-> Result<(), Box<dyn std::error::Error>> {
    let mut guard = LoopThrashGuard::new();
    assert!(!guard.ptc_fallback_active());
    assert!(!guard.record_ptc_syntax_error(PtcDiagCode::E004MutationForbidden));
    assert!(!guard.record_ptc_syntax_error(PtcDiagCode::E001UnsupportedSyntax));
    assert!(!guard.ptc_fallback_active());
    assert!(guard.record_ptc_syntax_error(PtcDiagCode::E003UnknownTool));
    assert!(guard.ptc_fallback_active());
    assert_eq!(
        guard.snapshot().ptc_syntax_error_streak,
        MAX_PTC_SYNTAX_STREAK
    );

    // Legacy snapshots missing `ptc_syntax_error_streak` default cleanly to 0.
    let legacy: LoopThrashSnapshot = serde_json::from_str(
        r#"{"last_error_hash":null,"identical_error_count":1,"edit_revert_cycles":0}"#,
    )?;
    assert_eq!(legacy.ptc_syntax_error_streak, 0);
    let restored = LoopThrashGuard::from_snapshot(guard.snapshot());
    assert!(restored.ptc_fallback_active());

    guard.reset_ptc_syntax_streak();
    assert!(!guard.ptc_fallback_active());
    Ok(())
}

#[test]
fn zone0_tools_and_workspace_ro_denies_sensitive_paths() -> Result<(), Box<dyn std::error::Error>> {
    let assembler = PromptAssembler::new();
    assert_eq!(assembler.frozen_tools().len(), 9);
    assert!(approx_tokens(&zone0_tools_json()) <= MAX_ZONE0_TOOLS_TOKENS);

    let dir = temp_dir("ro");
    fs::write(dir.join(".env"), "TOKEN=topsecret\n")?;
    fs::create_dir_all(dir.join(".git"))?;
    fs::write(dir.join(".git/config"), "[core]\n")?;
    fs::write(dir.join("ok.rs"), "pub fn hi() {}\n")?;

    let mut tools = BuiltinWorkspaceTools::new(&dir)?;
    let (ok_file, text) = tools.execute(1, "read_file", &json!({ "path": "ok.rs" }));
    assert!(ok_file);
    assert!(text.contains("pub fn hi()"));

    let (ok_env, env_msg) = tools.execute(1, "read_file", &json!({ "path": ".env" }));
    assert!(!ok_env);
    assert!(env_msg.contains("denied") || env_msg.contains("sensitive"));

    let (ok_git, _) = tools.execute(1, "read_file", &json!({ "path": ".git/config" }));
    assert!(!ok_git);

    let (ok_grep, grep_out) = tools.execute(1, "grep_search", &json!({ "pattern": "hi" }));
    assert!(ok_grep);
    assert!(grep_out.contains("ok.rs"));
    assert!(!grep_out.contains("topsecret"));

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

struct MockMcpBridge;

#[async_trait]
impl McpBridge for MockMcpBridge {
    async fn list_tool_stubs(&self, _server_id: &str) -> Result<Vec<ToolStub>, AgentError> {
        Ok(Vec::new())
    }

    async fn mcp_search(
        &self,
        _scope: &McpScopePolicy,
        query: &str,
        _limit: usize,
        _policy_applied: bool,
    ) -> Result<Vec<ToolStub>, AgentError> {
        if query.contains("issue") {
            Ok(vec![
                ToolStub {
                    name: "list_issues".to_owned(),
                    summary_stub: "declare function list_issues(args: { repo: string }): Issue[]; // [read-only]".to_owned(),
                    schema_digest: sha256_blob(b"list_issues"),
                },
                ToolStub {
                    name: "delete_issue".to_owned(),
                    summary_stub: "declare function delete_issue(args: { id: string }): void; // [mutating]".to_owned(),
                    schema_digest: sha256_blob(b"delete_issue"),
                },
            ])
        } else {
            Ok(Vec::new())
        }
    }

    async fn list_prompts(
        &self,
        _scope: &McpScopePolicy,
        _server_id: &str,
        _policy_applied: bool,
    ) -> Result<Vec<ToolStub>, AgentError> {
        Ok(Vec::new())
    }

    async fn read_resource(
        &self,
        _scope: &McpScopePolicy,
        _server_id: &str,
        _uri: &str,
        _policy_applied: bool,
    ) -> Result<ToolResult, AgentError> {
        Err(AgentError::PolicyDenied {
            reason: "unused".to_owned(),
        })
    }

    async fn call_tool(
        &self,
        _server_id: &str,
        _tool_name: &str,
        _args_json: &str,
        _policy_applied: bool,
    ) -> Result<ToolResult, AgentError> {
        Err(AgentError::PolicyDenied {
            reason: "unused".to_owned(),
        })
    }
}

struct SequencePtcDispatcher {
    replies: Mutex<Vec<PtcRunRep>>,
}

#[async_trait]
impl PtcDispatcher for SequencePtcDispatcher {
    async fn run_ptc(&self, _req: PtcRunReq) -> Result<PtcRunRep, AgentError> {
        let mut guard = self.replies.lock().map_err(|_| AgentError::GoalHalted {
            reason: "poisoned".to_owned(),
        })?;
        if guard.is_empty() {
            return Err(AgentError::GoalHalted {
                reason: "no mock reply".to_owned(),
            });
        }
        Ok(guard.remove(0))
    }

    async fn cancel_ptc(&self, _req: PtcCancelReq) -> Result<bool, AgentError> {
        Ok(true)
    }

    async fn status_ptc(&self, _req: PtcStatusReq) -> Result<PtcStatusRep, AgentError> {
        Ok(PtcStatusRep {
            active_workers: 0,
            max_workers: 4,
            vm_ops_used: 0,
            host_calls_used: 0,
            peak_heap_bytes: 0,
        })
    }
}

struct ScriptedTransport {
    turns: Mutex<Vec<String>>,
    seen_tools_json: Arc<Mutex<Vec<Option<String>>>>,
}

#[async_trait]
impl LlmTransport for ScriptedTransport {
    async fn complete(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError> {
        Err(LlmError::TransportFailed {
            detail: "unused".to_owned(),
        })
    }

    async fn stream(
        &self,
        _account: &AccountHandle,
        req: LlmRequest,
        _cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError> {
        if let Ok(mut seen) = self.seen_tools_json.lock() {
            seen.push(req.tools_json.clone());
        }
        let text = self
            .turns
            .lock()
            .ok()
            .and_then(|mut v| {
                if v.is_empty() {
                    None
                } else {
                    Some(v.remove(0))
                }
            })
            .unwrap_or_else(|| "done".to_owned());
        let zero_usage = LlmUsage {
            input_tokens: 0,
            cached_input_tokens: 0,
            cache_creation_input_tokens: 0,
            output_tokens: 0,
            cache_miss_reason: None,
            estimated_usd_micros: 0,
        };
        Ok((
            vec![
                StreamChunk {
                    seq: 0,
                    text_delta: text,
                    done: false,
                    usage: None,
                },
                StreamChunk {
                    seq: 1,
                    text_delta: String::new(),
                    done: true,
                    usage: Some(zero_usage.clone()),
                },
            ],
            zero_usage,
        ))
    }

    async fn soft_unload(&self, _timeout_ms: u64) -> Result<(), LlmError> {
        Ok(())
    }
}

#[tokio::test]
async fn runner_wires_search_tools_execute_code_and_tools_json_in_plan_mode()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("runner");
    let seen_tools = Arc::new(Mutex::new(Vec::new()));
    let transport = ScriptedTransport {
        turns: Mutex::new(vec![
            r#"{"tool_calls":[{"id":"c1","name":"search_tools","arguments":{"query":"issue"}}]}"#
                .to_owned(),
            r#"{"tool_calls":[{"id":"c2","name":"execute_code","arguments":{"source":"const x: string = 'a'; return x;"}}]}"#
                .to_owned(),
            r#"{"tool_calls":[{"id":"c3","name":"execute_code","arguments":{"source":"const y: string = 'b'; return y;"}}]}"#
                .to_owned(),
            r#"{"tool_calls":[{"id":"c4","name":"execute_code","arguments":{"source":"return 1;"}}]}"#
                .to_owned(),
            "finished".to_owned(),
        ]),
        seen_tools_json: Arc::clone(&seen_tools),
    };
    let syntax_err = PtcRunRep {
        outcome: PtcScriptOutcome::Failed {
            diagnostic: PtcDiagnostic {
                code: PtcDiagCode::E001UnsupportedSyntax,
                line: 1,
                col: 1,
                span_len: 1,
                message: "type annotation rejected".to_owned(),
                fix_hint: "remove : string".to_owned(),
                batch_errors: Vec::new(),
                completed_calls: Vec::new(),
                retryable: false,
            },
        },
        log_utf8: Vec::new(),
        trace: sample_trace(10, TrustRank::RepoUnverified),
    };
    let dispatcher = Arc::new(SequencePtcDispatcher {
        replies: Mutex::new(vec![syntax_err.clone(), syntax_err]),
    });

    let cfg = AgentLoopConfig {
        workspace_root: dir.clone(),
        model_id: "test".to_owned(),
        max_turns: 8,
        max_output_tokens: 256,
        session_id: SessionId([0x3Bu8; 16]),
        account: AccountHandle("local".to_owned()),
        autonomy: AutonomyMode::PairXp,
        sandbox: SandboxTier::Tier2OsSandbox,
        egress: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Plan,
        system_prompt: "You are Sharbh.".to_owned(),
    };
    let mut runner = AgentLoopRunner::new(transport, cfg)?
        .with_mcp_bridge(
            Arc::new(MockMcpBridge),
            McpScopePolicy {
                session_id: SessionId([0x3Bu8; 16]),
                mode: "plan".to_owned(),
                allowed_servers: vec!["github".to_owned()],
                config_layer: srx_proto::ConfigLayer::BuiltIn,
                plan_readonly_allowlist: vec![("github".to_owned(), "list_issues".to_owned())],
            },
        )
        .with_ptc_dispatcher(dispatcher);

    let outcome = runner
        .run_prompt("discover and run", CancelToken::new(), |_| {})
        .await?;
    assert_eq!(outcome.final_text, "finished");

    let seen = seen_tools
        .lock()
        .unwrap_or_else(|e| panic!("lock seen: {e}"));
    assert!(seen[0].is_some());
    assert!(approx_tokens(seen[0].as_deref().unwrap_or("")) <= MAX_ZONE0_TOOLS_TOKENS);

    let events_text = serde_json::to_string(&outcome.events)?;
    assert!(events_text.contains("list_issues"));
    assert!(!events_text.contains("delete_issue"));
    assert!(events_text.contains("fallback_direct_tools"));
    assert!(events_text.contains("paused after 2 consecutive"));
    let transcript_text = serde_json::to_string(runner.transcript())?;
    assert!(transcript_text.contains(r#"\"fallback_direct_tools\":true"#));

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn cli_check_json_reports_live_ptc_fields() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx-agent");
    let out = std::process::Command::new(bin)
        .args(["check", "--json"])
        .output()?;
    assert!(out.status.success());
    let val: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(val["status"], "ok");
    assert!(val["ptc"].is_boolean());
    assert!(val["ptc_enabled"].is_boolean());
    assert!(val["ptc_worker_found"].is_boolean());
    Ok(())
}
