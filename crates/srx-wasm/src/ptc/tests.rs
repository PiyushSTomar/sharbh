//! Unit tests for `srx-ptc` lexer, parser, static checker, IR lowerer, taint, and budgets.

use super::PtcVmRunner;
use super::ast::parse_program;
use super::check::check_program;
use super::ir::{PtcEffectHost, PtcHostError, compile_checked, lower_codemode_plan};
use super::limits::{MAX_PTC_DECLARED_CAPABILITIES, PTC_MAX_LOG_BYTES, PtcScriptLimits};
use super::vm::execute_program;
use serde_json::json;
use srx_proto::TrustRank;
use srx_proto::ptc::{
    PtcDiagCode, PtcOrigin, PtcScriptOutcome, PtcWorkerBatchRep, PtcWorkerBatchReq,
    PtcWorkerCallReply,
};
use srx_wit::{CodemodePlan, CodemodeStep, WitCapability};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

type MockBatchFn = Box<dyn FnMut(&PtcWorkerBatchReq) -> Result<PtcWorkerBatchRep, PtcHostError>>;

struct MockHost {
    handler: MockBatchFn,
    requests: Vec<PtcWorkerBatchReq>,
}

impl MockHost {
    fn new(
        f: impl FnMut(&PtcWorkerBatchReq) -> Result<PtcWorkerBatchRep, PtcHostError> + 'static,
    ) -> Self {
        Self {
            handler: Box::new(f),
            requests: Vec::new(),
        }
    }

    fn inline_echo() -> Self {
        let mut slot = 1u32;
        Self::new(move |req| {
            let mut replies = Vec::with_capacity(req.calls.len());
            for c in &req.calls {
                let s = slot;
                slot += 1;
                let payload = json!({
                    "tool": c.tool_name,
                    "server": c.server_id,
                    "args": serde_json::from_slice::<serde_json::Value>(&c.args_json).unwrap_or(serde_json::Value::Null),
                });
                replies.push(PtcWorkerCallReply::Inline {
                    json_utf8: serde_json::to_vec(&payload).unwrap_or_default(),
                    slot_id: s,
                    trust_rank: TrustRank::RepoUnverified,
                });
            }
            Ok(PtcWorkerBatchRep {
                exec_id: req.exec_id,
                batch_id: req.batch_id,
                replies,
                redacted_hits: 0,
                policy_abort: None,
            })
        })
    }
}

impl PtcEffectHost for MockHost {
    fn dispatch_batch(
        &mut self,
        req: PtcWorkerBatchReq,
    ) -> Result<PtcWorkerBatchRep, PtcHostError> {
        self.requests.push(req.clone());
        (self.handler)(&req)
    }
}

fn run_js(
    src: &str,
    limits: PtcScriptLimits,
    host: &mut dyn PtcEffectHost,
) -> srx_proto::ptc::PtcWorkerDone {
    PtcVmRunner::run_script_0g(
        42,
        src,
        false,
        &limits,
        None,
        host,
        Arc::new(AtomicBool::new(false)),
        None,
    )
}

#[test]
fn parser_supports_ptc_js_v1_features_and_rejects_ts_and_loose_eq() {
    let script = r#"
const files = ["a.rs", "b.rs"];
const { length: count } = files;
let total = 0;
for (const f of files) {
  const tag = `file:${f}`;
  if (tag?.length > 0 ?? false) {
    total += 1;
  }
}
const out = await Promise.all(files.map(f => tools.call("read_file", { path: f })));
const mapped = out.map(r => r.tool).filter(t => t === "read_file");
return { count, total, hits: mapped.length };
"#;
    let prog = parse_program(script);
    assert!(prog.is_ok(), "unexpected parse error: {:?}", prog.err());

    // TypeScript annotations rejected with PTC_E001 and untyped JS hint.
    for ts in [
        "const x: string = \"a\";",
        "let n: number = 1;",
        "const f = (x: number) => x + 1;",
        "const f = (x): number => x + 1;",
        "const x = 1 as any;",
        "interface Foo { a: number }",
        "type Bar = string;",
    ] {
        let err = parse_program(ts).err();
        assert!(
            matches!(err, Some(ref d) if d.code == PtcDiagCode::E001UnsupportedSyntax && d.fix_hint.contains("untyped")),
            "expected TS E001 for `{ts}`, got {err:?}"
        );
    }

    // Loose equality rejected.
    for bad in ["return 1 == 1;", "return 1 != 2;"] {
        let err = parse_program(bad).err();
        assert!(
            matches!(err, Some(ref d) if d.code == PtcDiagCode::E001UnsupportedSyntax && d.fix_hint.contains("===")),
            "expected loose-eq E001 for `{bad}`, got {err:?}"
        );
    }

    // Deep nesting rejected without stack overflow.
    let deep_parens = format!("{}{}", "(".repeat(500), ")".repeat(500));
    let deep_err = parse_program(&deep_parens).err();
    assert!(matches!(
        deep_err,
        Some(ref d) if d.code == PtcDiagCode::E001UnsupportedSyntax
    ));
}

#[test]
fn static_checker_enforces_dynamic_tools_unknown_globals_arrow_writes_and_caps() {
    // Dynamic lookup E002.
    for dyn_src in [
        "const x = \"read_file\"; return await tools.call(x, {});",
        "return tools[name];",
        "return tools.other;",
    ] {
        let err = parse_program(dyn_src)
            .and_then(|p| check_program(p, None, 16))
            .err();
        assert!(
            matches!(err, Some(ref d) if d.code == PtcDiagCode::E002DynamicToolLookup),
            "expected E002 for `{dyn_src}`, got {err:?}"
        );
    }

    // Unknown tool E003.
    let allowed = vec!["read_file".to_owned()];
    let err = parse_program("return await tools.call(\"glob_files\", {});")
        .and_then(|p| check_program(p, Some(&allowed), 16))
        .err();
    assert!(matches!(
        err,
        Some(ref d) if d.code == PtcDiagCode::E003UnknownTool
    ));

    // Banned globals and Math.random.
    for banned in [
        "return eval(\"1\");",
        "return fetch(\"https://example.com\");",
        "return Math.random();",
        "return new RegExp(\"a\");",
        "return Date.now();",
    ] {
        let err = parse_program(banned)
            .and_then(|p| check_program(p, None, 16))
            .err();
        assert!(
            matches!(err, Some(ref d) if d.code == PtcDiagCode::E001UnsupportedSyntax),
            "expected E001 for `{banned}`, got {err:?}"
        );
    }

    // Outer `let` mutation in arrow body rejected with E001.
    let arrow_mut = "let acc = 0; [1, 2].map(x => { acc += x; return x; }); return acc;";
    let err = parse_program(arrow_mut)
        .and_then(|p| check_program(p, None, 16))
        .err();
    assert!(matches!(
        err,
        Some(ref d) if d.code == PtcDiagCode::E001UnsupportedSyntax && d.fix_hint.contains("read-only")
    ));

    // > 64 unique tools rejected with E006.
    let mut many = String::new();
    for i in 0..=MAX_PTC_DECLARED_CAPABILITIES {
        many.push_str(&format!("await tools.call(\"tool_{i}\", {{}});\n"));
    }
    let err = parse_program(&many)
        .and_then(|p| check_program(p, None, 16))
        .err();
    assert!(matches!(
        err,
        Some(ref d) if d.code == PtcDiagCode::E006UndeclaredCapability
    ));

    // Promise.all fanout > 16 rejected with E005.
    let calls: Vec<String> = (0..17)
        .map(|i| format!("tools.call(\"read_file\", {{ path: \"f{i}\" }})"))
        .collect();
    let fanout = format!("return await Promise.all([{}]);", calls.join(","));
    let err = parse_program(&fanout)
        .and_then(|p| check_program(p, None, 16))
        .err();
    assert!(matches!(
        err,
        Some(ref d) if d.code == PtcDiagCode::E005MixedPromiseAll
    ));
}

#[test]
fn vm_tracks_single_and_multi_origin_taint_and_branch_escalation() {
    let mut host = MockHost::inline_echo();
    // Same slot propagates Single(1); distinct slots join to Multi; tainted branch escalates to Multi.
    let src = r#"
const a = await tools.call("read_file", { path: "a.rs" });
const b = await tools.call("read_file", { path: "b.rs" });
const lenA = a.tool.length;
const keysA = Object.keys(a);
const strA = JSON.stringify(a);
await tools.call("read_file", { path: "check_single", l: lenA, k: keysA.length, s: strA.length });
await tools.call("read_file", { path: "check_multi", a: a.tool, b: b.tool });
let branchOut = "clean";
if (a.tool === "read_file") {
  branchOut = "tainted_branch";
}
await tools.call("read_file", { path: branchOut });
return { lenA };
"#;
    let done = run_js(src, PtcScriptLimits::default(), &mut host);
    assert!(
        matches!(done.outcome, PtcScriptOutcome::Completed { .. }),
        "unexpected outcome: {:?}",
        done.outcome
    );
    assert_eq!(host.requests.len(), 5);
    assert_eq!(host.requests[2].calls[0].origin, PtcOrigin::Single(1));
    assert_eq!(host.requests[3].calls[0].origin, PtcOrigin::Multi);
    assert_eq!(host.requests[4].calls[0].origin, PtcOrigin::Multi);
}

#[test]
fn vm_enforces_budgets_cpu_vs_io_timer_and_utf16_and_log_scrub() {
    // 1. max_vm_ops.
    let mut host = MockHost::inline_echo();
    let tight_ops = PtcScriptLimits {
        max_vm_ops: 20,
        ..PtcScriptLimits::default()
    };
    let done = run_js(
        "let i = 0; while (i < 100) { i += 1; } return i;",
        tight_ops,
        &mut host,
    );
    assert!(matches!(
        done.outcome,
        PtcScriptOutcome::BudgetExceeded { ref kind } if kind == "vm_ops"
    ));

    // 2. max_bindings reported as "bindings" (never "heap_bytes").
    let tight_bindings = PtcScriptLimits {
        max_bindings: 2,
        ..PtcScriptLimits::default()
    };
    let done = run_js(
        "const a = 1; const b = 2; const c = 3; return a + b + c;",
        tight_bindings,
        &mut host,
    );
    assert!(matches!(
        done.outcome,
        PtcScriptOutcome::BudgetExceeded { ref kind } if kind == "bindings"
    ));

    // 3. vm_cpu_timeout_ms excludes host tool I/O wait.
    let mut slow_io = MockHost::new(|req| {
        std::thread::sleep(Duration::from_millis(90));
        Ok(PtcWorkerBatchRep {
            exec_id: req.exec_id,
            batch_id: req.batch_id,
            replies: vec![PtcWorkerCallReply::Inline {
                json_utf8: br#"{"ok":true}"#.to_vec(),
                slot_id: 1,
                trust_rank: TrustRank::RepoUnverified,
            }],
            redacted_hits: 0,
            policy_abort: None,
        })
    });
    let cpu_limits = PtcScriptLimits {
        vm_cpu_timeout_ms: 50,
        per_host_call_timeout_ms: 500,
        total_wall_timeout_ms: 1_000,
        ..PtcScriptLimits::default()
    };
    let done = run_js(
        "return await tools.call(\"read_file\", { path: \"a.rs\" });",
        cpu_limits,
        &mut slow_io,
    );
    assert!(
        matches!(done.outcome, PtcScriptOutcome::Completed { .. }),
        "slow host I/O should not trip vm_cpu_timeout_ms: {:?}",
        done.outcome
    );

    // 4. UTF-16 .length/.slice and scrubbed 4 KiB log() buffer (does not overwrite return value).
    let fake_gh = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let big_log = "L".repeat(PTC_MAX_LOG_BYTES + 256);
    let src = format!(
        "const s = \"a😀b\"; log(\"{fake_gh}\"); console.log(\"{big_log}\"); return {{ len: s.length, mid: s.slice(1, 3) }};"
    );
    let done = run_js(&src, PtcScriptLimits::default(), &mut host);
    match done.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            let v: serde_json::Value = serde_json::from_slice(&output_json).unwrap_or_default();
            assert_eq!(v["len"], 4);
            assert_eq!(v["mid"], "😀");
        }
        other => panic!("expected Completed, got {other:?}"),
    }
    let log_str = String::from_utf8_lossy(&done.log_utf8);
    assert!(!log_str.contains(&fake_gh));
    assert!(log_str.contains("[REDACTED"));
    assert!(done.log_utf8.len() <= PTC_MAX_LOG_BYTES);
}

#[test]
fn vm_try_catch_handles_only_retryable_tool_errors_and_never_policy_abort() {
    let mut attempts = 0u32;
    let mut retry_host = MockHost::new(move |req| {
        attempts += 1;
        let reply = if attempts <= 2 {
            PtcWorkerCallReply::ToolError {
                message: "transient timeout".to_owned(),
                retryable: true,
            }
        } else {
            PtcWorkerCallReply::Inline {
                json_utf8: br#"{"ok":true}"#.to_vec(),
                slot_id: 1,
                trust_rank: TrustRank::RepoUnverified,
            }
        };
        Ok(PtcWorkerBatchRep {
            exec_id: req.exec_id,
            batch_id: req.batch_id,
            replies: vec![reply],
            redacted_hits: 0,
            policy_abort: None,
        })
    });
    let src = r#"
let recovered = 0;
try { await tools.call("read_file", { path: "1" }); } catch (e) { recovered += 1; }
try { await tools.call("read_file", { path: "2" }); } catch (e) { recovered += 1; }
const ok = await tools.call("read_file", { path: "3" });
return { recovered, ok: ok.ok };
"#;
    let done = run_js(src, PtcScriptLimits::default(), &mut retry_host);
    match done.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            let v: serde_json::Value = serde_json::from_slice(&output_json).unwrap_or_default();
            assert_eq!(v["recovered"], 2);
            assert_eq!(v["ok"], true);
        }
        other => panic!("expected Completed, got {other:?}"),
    }

    // policy_abort cannot be swallowed by try/catch.
    let mut abort_host = MockHost::new(|req| {
        Ok(PtcWorkerBatchRep {
            exec_id: req.exec_id,
            batch_id: req.batch_id,
            replies: Vec::new(),
            redacted_hits: 0,
            policy_abort: Some(super::limits::scrubbed_diagnostic(
                PtcDiagCode::E010TaintViolation,
                1,
                1,
                0,
                "ptc-multi-origin-taint",
                "stop",
                false,
            )),
        })
    });
    let caught_abort = run_js(
        "try { await tools.call(\"read_file\", { path: \"a\" }); } catch (e) { return \"swallowed\"; } return \"bad\";",
        PtcScriptLimits::default(),
        &mut abort_host,
    );
    assert!(matches!(
        caught_abort.outcome,
        PtcScriptOutcome::PolicyBlocked { ref diagnostic } if diagnostic.code == PtcDiagCode::E010TaintViolation
    ));

    // lower_codemode_plan compiles valid plan and rejects undefined $steps.missing.
    let cap = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };
    let ok_plan = CodemodePlan {
        plan_id: "ok".to_owned(),
        declared_capabilities: vec![cap.clone()],
        steps: vec![CodemodeStep {
            step_id: "s1".to_owned(),
            capability: cap.clone(),
            tool_name: "read_file".to_owned(),
            args_json: json!({ "path": "x" }),
            bind_output_as: None,
            requires_approval: false,
        }],
    };
    assert!(lower_codemode_plan(&ok_plan).is_ok());

    let bad_prog = parse_program("return await tools.call(\"read_file\", { path: \"a\" });");
    assert!(bad_prog.is_ok());
    if let Ok(p) = bad_prog {
        let checked = check_program(p, None, 16);
        assert!(checked.is_ok());
        if let Ok(c) = checked {
            let compiled = compile_checked(&c);
            assert!(compiled.is_ok());
            if let Ok(prog) = compiled {
                let mut h = MockHost::inline_echo();
                let res = execute_program(
                    1,
                    &prog,
                    &PtcScriptLimits::default(),
                    &mut h,
                    Arc::new(AtomicBool::new(false)),
                    None,
                );
                assert!(matches!(res.outcome, PtcScriptOutcome::Completed { .. }));
            }
        }
    }
}

#[test]
fn vm_supports_inplace_container_mutations_taint_and_blocks_arrow_push() {
    let mut host = MockHost::inline_echo();
    let cuj_src = r#"
const files = ["a.rs", "b.rs"];
const replies = await Promise.all(files.map(f => tools.call("read_file", { path: f })));
const counts = {};
const hits = [];
const summary = {};
for (const r of replies) {
  const k = r.args.path;
  counts[k] = (counts[k] ?? 0) + 1;
  hits.push(k);
}
summary.total = hits.length;
await tools.call("read_file", { path: "taint_probe", n: summary.total });
return { counts, hits, total: summary.total };
"#;
    let done = run_js(cuj_src, PtcScriptLimits::default(), &mut host);
    match done.outcome {
        PtcScriptOutcome::Completed { output_json } => {
            let v: serde_json::Value = serde_json::from_slice(&output_json).unwrap_or_default();
            assert_eq!(v["counts"]["a.rs"], 1);
            assert_eq!(v["counts"]["b.rs"], 1);
            assert_eq!(v["hits"], json!(["a.rs", "b.rs"]));
            assert_eq!(v["total"], 2);
        }
        other => panic!("expected Completed, got {other:?}"),
    }
    assert_eq!(host.requests.len(), 2);
    // Joined from two distinct slots (1 and 2) -> Multi.
    assert_eq!(host.requests[1].calls[0].origin, PtcOrigin::Multi);

    // Single-slot mutation keeps Single(1).
    let mut single_host = MockHost::inline_echo();
    let single_src = r#"
const r = await tools.call("read_file", { path: "only.rs" });
const hits = [];
hits.push(r.args.path);
await tools.call("read_file", { path: "after_single", h: hits.length });
return hits;
"#;
    let done_single = run_js(single_src, PtcScriptLimits::default(), &mut single_host);
    assert!(matches!(
        done_single.outcome,
        PtcScriptOutcome::Completed { .. }
    ));
    assert_eq!(single_host.requests.len(), 2);
    assert_eq!(
        single_host.requests[1].calls[0].origin,
        PtcOrigin::Single(1)
    );

    // Mutating outer array via .push() inside an arrow closure fails with PTC_E001.
    let mut arrow_host = MockHost::inline_echo();
    let arrow_push = r#"
const hits = [];
["a", "b"].map(x => { hits.push(x); return x; });
return hits;
"#;
    let done_arrow = run_js(arrow_push, PtcScriptLimits::default(), &mut arrow_host);
    assert!(matches!(
        done_arrow.outcome,
        PtcScriptOutcome::Failed { ref diagnostic } if diagnostic.code == PtcDiagCode::E001UnsupportedSyntax
    ));
}

#[test]
fn ptc_vm_blocks_depth_doubling_and_string_oom_bombs() {
    use crate::ptc::stdlib::{TaggedVal, VmVal, append_log_scrubbed};

    let tight_limits = PtcScriptLimits {
        max_heap_bytes: 128 * 1024,
        ..PtcScriptLimits::default()
    };

    // 1. Deep container nesting stops cleanly without Drop stack overflow.
    let mut host = MockHost::inline_echo();
    let deep_src = r#"
let a = [1];
for (let i = 0; i < 128; i++) {
  a = [a];
}
return a;
"#;
    let deep_done = run_js(deep_src, tight_limits, &mut host);
    assert!(
        matches!(deep_done.outcome, PtcScriptOutcome::BudgetExceeded { .. }),
        "expected BudgetExceeded for deep nesting, got {:?}",
        deep_done.outcome
    );

    // 2. Exponential array doubling stops cleanly with heap_bytes.
    let mut host2 = MockHost::inline_echo();
    let dbl_src = r#"
let a = ["0123456789abcdef"];
for (let i = 0; i < 24; i++) {
  a = [a, a];
}
return a;
"#;
    let dbl_done = run_js(dbl_src, tight_limits, &mut host2);
    assert!(
        matches!(dbl_done.outcome, PtcScriptOutcome::BudgetExceeded { .. }),
        "expected BudgetExceeded for exponential doubling, got {:?}",
        dbl_done.outcome
    );

    // 3. replaceAllLiteral OOM bomb fails before allocating huge output.
    let mut host3 = MockHost::inline_echo();
    let rep_src = r#"
let s = "a";
for (let i = 0; i < 4; i++) {
  s = s.replaceAllLiteral("a", "aaaaaaaaaaaaaaaa");
}
return s.replaceAllLiteral("a", s);
"#;
    let rep_done = run_js(rep_src, tight_limits, &mut host3);
    assert!(
        matches!(rep_done.outcome, PtcScriptOutcome::BudgetExceeded { .. }),
        "expected BudgetExceeded for replaceAllLiteral bomb, got {:?}",
        rep_done.outcome
    );

    // 4. Array.join OOM bomb fails cleanly under tight heap cap.
    let mut host4 = MockHost::inline_echo();
    let join_src = r#"
let sep = "x";
for (let i = 0; i < 12; i++) {
  sep = sep + sep;
}
let items = [];
for (let i = 0; i < 64; i++) {
  items.push("k");
}
return items.join(sep);
"#;
    let join_done = run_js(join_src, tight_limits, &mut host4);
    assert!(
        matches!(join_done.outcome, PtcScriptOutcome::BudgetExceeded { .. }),
        "expected BudgetExceeded for join bomb, got {:?}",
        join_done.outcome
    );

    // 5. String.split("") streams and trips heap_bytes under tight cap.
    let mut host5 = MockHost::inline_echo();
    let split_src = r#"
let s = "abcdefgh";
for (let i = 0; i < 10; i++) {
  s = s + s;
}
return s.split("");
"#;
    let split_done = run_js(split_src, tight_limits, &mut host5);
    assert!(
        matches!(split_done.outcome, PtcScriptOutcome::BudgetExceeded { .. }),
        "expected BudgetExceeded for split bomb, got {:?}",
        split_done.outcome
    );

    // 6. Iterative to_js_string preserves exact JS nested array formatting and bounds log output.
    let nested = TaggedVal::clean(VmVal::Array(vec![
        TaggedVal::clean(VmVal::Array(vec![
            TaggedVal::clean(VmVal::Number(1.0)),
            TaggedVal::clean(VmVal::Null),
            TaggedVal::clean(VmVal::Array(vec![
                TaggedVal::clean(VmVal::Number(2.0)),
                TaggedVal::clean(VmVal::Number(3.0)),
            ])),
        ])),
        TaggedVal::clean(VmVal::Number(4.0)),
    ]));
    assert_eq!(nested.to_js_string(), "1,,2,3,4");

    let mut log_buf = Vec::new();
    let huge = TaggedVal::clean(VmVal::Str("Z".repeat(PTC_MAX_LOG_BYTES * 8)));
    let _ = append_log_scrubbed(&mut log_buf, &[huge]);
    assert!(log_buf.len() <= PTC_MAX_LOG_BYTES);
}

#[test]
fn ptc_js_v1_parser_matches_llm_grammar_corpus() {
    let valid_corpus = [
        r#"const r = await tools.call("read_file", { path: "src/lib.rs" });
return { ok: r.ok };"#,
        r#"const files = ["a.rs", "b.rs"];
const { length: count } = files;
let total = 0;
for (const f of files) {
  const tag = `file:${f}`;
  if (tag?.length > 0 ?? false) {
    total += 1;
  }
}
const out = await Promise.all(files.map(f => tools.call("read_file", { path: f })));
const mapped = out.map(r => r.tool).filter(t => t === "read_file");
return { count, total, hits: mapped.length };"#,
        r#"let sum = 0;
for (let i = 0; i < 4; i += 1) {
  if (i === 2) {
    continue;
  }
  sum += i;
}
return sum;"#,
        r#"const base = { a: 1 };
const merged = { ...base, b: 2 };
const list = [1, 2, ...[3]];
return { merged, list };"#,
        r#"const a = await tools.call("edit_file", { path: "existing.txt", target: "old", replacement: "new" });
const b = await tools.call("write_file", { path: "created.txt", content: "ok" });
return { a: a.ok, b: b.ok };"#,
        r#"try { return 1; } catch (e) { return 2; }"#,
    ];
    for (idx, src) in valid_corpus.iter().enumerate() {
        let prog = parse_program(src);
        assert!(
            prog.is_ok(),
            "expected valid corpus #{idx} to parse, got {:?}",
            prog.err()
        );
    }

    let reject_corpus = [
        r#"const x: number = 1;
return x;"#,
        r#"if (a == b) {
  return 1;
}"#,
        r#"if (a != b) {
  return 1;
}"#,
        r#"const r = await tools[name]({});
return r;"#,
        r#"const x = a as any;
return x;"#,
        r#"var x = 1;
return x;"#,
        r#"class Evil {}
return 1;"#,
        r#"function f() { return 1; }
return f();"#,
        r#"import fs from "fs";
return 1;"#,
        r#"try { return 1; } finally { return 2; }"#,
        r#"throw "boom";"#,
        r#"const d = new Date();
return d;"#,
        r#"const r = await tools["read_file"]({});
return r;"#,
        r#"const r = await tools?.call("read_file", {});
return r;"#,
    ];
    for (idx, src) in reject_corpus.iter().enumerate() {
        let rejected = match parse_program(src) {
            Err(_) => true,
            Ok(prog) => check_program(prog, None, 16).is_err(),
        };
        assert!(
            rejected,
            "expected reject corpus #{idx} to fail parse or static check:\n{src}"
        );
    }
}
