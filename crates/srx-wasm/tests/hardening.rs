#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security hardening tests for `srx-wasm` parser, interpreter, Codemode, and plugin host.

use ed25519_dalek::SigningKey;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use srx_policy::PolicyVerdict;
use srx_proto::SessionId;
use srx_wasm::codemode::MAX_CODEMODE_SCRIPT_BYTES;
use srx_wasm::module::{MAX_WASM_BLOCK_DEPTH, MAX_WASM_MODULE_BYTES};
use srx_wasm::runtime::MAX_I32_ARGS;
use srx_wasm::{
    CodemodePolicyChecker, CodemodeToolHandler, DefaultCodemodePolicyGate, ExtensionCall,
    ExtensionRuntime, NullHostDispatcher, ParsedWasmModule, PtcRuntime, PtcVmRunner,
    SandboxedWasmHost, WASM_MAGIC, WasmError, asm_fixture,
};
use srx_wit::{
    CodemodePlan, CodemodeStep, CodemodeToolCall, ExtensionLimits, PluginManifest, PtcLimits,
    PtcOutcome, SigstorePin, WitCapability, sign_plugin_manifest,
};
use std::sync::Arc;

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn push_leb_u32(out: &mut Vec<u8>, mut val: u32) {
    loop {
        let mut b = (val & 0x7f) as u8;
        val >>= 7;
        if val != 0 {
            b |= 0x80;
        }
        out.push(b);
        if val == 0 {
            break;
        }
    }
}

fn push_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    push_leb_u32(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

fn build_manifest(id: &str, wasm: &[u8]) -> PluginManifest {
    let digest = sha256(wasm);
    PluginManifest {
        plugin_id: id.to_owned(),
        version: "1.0.0".to_owned(),
        wit_world: "sharbh:core/plugin@1.0.0".to_owned(),
        wasm_sha256: digest,
        declared_capabilities: vec![],
        limits: ExtensionLimits::default(),
        sigstore_pin: SigstorePin {
            oidc_issuer: "https://token.actions.githubusercontent.com".to_owned(),
            subject: "repo:SharbhDev/plugins".to_owned(),
            repo_uri: "https://github.com/SharbhDev/plugins".to_owned(),
            expected_sha256: digest,
        },
        signer_public_key: [0u8; 32],
        signature: Vec::new(),
    }
}

#[test]
fn wasm_parser_rejects_locals_bomb_duplicates_oob_and_bad_limits()
-> Result<(), Box<dyn std::error::Error>> {
    // 1. 5-byte 0xFFFF_FFFF locals OOM bomb in code section.
    let mut locals_bomb = WASM_MAGIC.to_vec();
    push_section(&mut locals_bomb, 1, &[1, 0x60, 0, 0]);
    push_section(&mut locals_bomb, 3, &[1, 0]);
    let mut body = vec![1]; // 1 local group
    push_leb_u32(&mut body, u32::MAX);
    body.push(0x7f); // i32
    body.push(0x0b); // end
    let mut code = vec![1];
    push_leb_u32(&mut code, body.len() as u32);
    code.extend_from_slice(&body);
    push_section(&mut locals_bomb, 10, &code);
    assert!(matches!(
        ParsedWasmModule::parse(&locals_bomb),
        Err(WasmError::InvalidModule(_))
    ));

    // 2. Duplicate memory section rejected.
    let mut dup_mem = WASM_MAGIC.to_vec();
    push_section(&mut dup_mem, 5, &[1, 0x00, 1]);
    push_section(&mut dup_mem, 5, &[1, 0x00, 1]);
    assert!(matches!(
        ParsedWasmModule::parse(&dup_mem),
        Err(WasmError::InvalidModule(_))
    ));

    // 3. Limits max < min rejected.
    let mut bad_limits = WASM_MAGIC.to_vec();
    push_section(&mut bad_limits, 5, &[1, 0x01, 4, 2]);
    assert!(matches!(
        ParsedWasmModule::parse(&bad_limits),
        Err(WasmError::InvalidModule(_))
    ));

    // 4. Duplicate export names rejected.
    let mut dup_exp = WASM_MAGIC.to_vec();
    push_section(&mut dup_exp, 1, &[1, 0x60, 0, 0]);
    push_section(&mut dup_exp, 3, &[1, 0]);
    push_section(&mut dup_exp, 7, &[2, 1, b'f', 0x00, 0, 1, b'f', 0x00, 0]);
    push_section(&mut dup_exp, 10, &[1, 2, 0, 0x0b]);
    assert!(matches!(
        ParsedWasmModule::parse(&dup_exp),
        Err(WasmError::InvalidModule(_))
    ));

    // 5. Out-of-bounds function type index and export function index rejected.
    let mut oob_type = WASM_MAGIC.to_vec();
    push_section(&mut oob_type, 1, &[1, 0x60, 0, 0]);
    push_section(&mut oob_type, 3, &[1, 5]);
    push_section(&mut oob_type, 10, &[1, 2, 0, 0x0b]);
    assert!(matches!(
        ParsedWasmModule::parse(&oob_type),
        Err(WasmError::InvalidModule(_))
    ));

    let mut oob_exp = WASM_MAGIC.to_vec();
    push_section(&mut oob_exp, 1, &[1, 0x60, 0, 0]);
    push_section(&mut oob_exp, 3, &[1, 0]);
    push_section(&mut oob_exp, 7, &[1, 1, b'f', 0x00, 9]);
    push_section(&mut oob_exp, 10, &[1, 2, 0, 0x0b]);
    assert!(matches!(
        ParsedWasmModule::parse(&oob_exp),
        Err(WasmError::InvalidModule(_))
    ));

    // 6. Oversized module rejected.
    let mut huge = WASM_MAGIC.to_vec();
    huge.resize(MAX_WASM_MODULE_BYTES + 1, 0);
    assert!(matches!(
        ParsedWasmModule::parse(&huge),
        Err(WasmError::InvalidModule(_))
    ));

    // 7. Nested `if` deeper than MAX_WASM_BLOCK_DEPTH traps cleanly.
    let mut deep_if = WASM_MAGIC.to_vec();
    push_section(&mut deep_if, 1, &[1, 0x60, 0, 0]);
    push_section(&mut deep_if, 3, &[1, 0]);
    push_section(&mut deep_if, 7, &[1, 1, b'd', 0x00, 0]);
    let depth = MAX_WASM_BLOCK_DEPTH + 4;
    let mut dbody = vec![0]; // 0 locals
    for _ in 0..depth {
        dbody.extend_from_slice(&[0x41, 1, 0x04, 0x40]); // i32.const 1; if void
    }
    dbody.extend(std::iter::repeat_n(0x0b, depth));
    dbody.push(0x0b);
    let mut dcode = vec![1];
    push_leb_u32(&mut dcode, dbody.len() as u32);
    dcode.extend_from_slice(&dbody);
    push_section(&mut deep_if, 10, &dcode);
    let parsed_deep = ParsedWasmModule::parse(&deep_if)?;
    let mut null = NullHostDispatcher;
    assert!(matches!(
        parsed_deep.execute_export("d", &[], &ExtensionLimits::default(), &mut null),
        Err(WasmError::GuestTrap(_))
    ));

    // 8. Stack underflow on missing argument traps cleanly.
    let add = ParsedWasmModule::parse(&asm_fixture::add_module())?;
    assert!(matches!(
        add.execute_export("add", &[1], &ExtensionLimits::default(), &mut null),
        Err(WasmError::GuestTrap(_))
    ));

    // 9. Direct execute_export rejects invalid ExtensionLimits.
    let bad_limits = ExtensionLimits {
        fuel_budget: srx_wit::HARD_MAX_FUEL_BUDGET + 1,
        ..ExtensionLimits::default()
    };
    assert!(matches!(
        add.execute_export("add", &[1, 2], &bad_limits, &mut null),
        Err(WasmError::InvalidModule(_))
    ));

    // 10. Negative i32.const inside skipped `if` branch succeeds cleanly.
    let mut neg_skip = WASM_MAGIC.to_vec();
    push_section(&mut neg_skip, 1, &[1, 0x60, 0, 1, 0x7f]);
    push_section(&mut neg_skip, 3, &[1, 0]);
    push_section(&mut neg_skip, 7, &[1, 1, b'n', 0x00, 0]);
    // i32.const 0; if void; i32.const -1 (0x7f); drop; end; i32.const 7; end
    let nbody = [
        0, 0x41, 0, 0x04, 0x40, 0x41, 0x7f, 0x1a, 0x0b, 0x41, 7, 0x0b,
    ];
    let mut ncode = vec![1];
    push_leb_u32(&mut ncode, nbody.len() as u32);
    ncode.extend_from_slice(&nbody);
    push_section(&mut neg_skip, 10, &ncode);
    let parsed_neg = ParsedWasmModule::parse(&neg_skip)?;
    let res = parsed_neg.execute_export("n", &[], &ExtensionLimits::default(), &mut null)?;
    assert_eq!(res.values, vec![7]);
    Ok(())
}

struct EchoToolHandler;

impl CodemodeToolHandler for EchoToolHandler {
    fn invoke_tool(&self, call: &CodemodeToolCall) -> Result<Value, WasmError> {
        if call.tool_name == "big" {
            return Ok(json!({ "blob": "x".repeat(512) }));
        }
        Ok(json!({ "ok": true }))
    }
}

struct RequireFirstStepGate;

impl CodemodePolicyChecker for RequireFirstStepGate {
    fn check_step(&self, session_id: SessionId, call: &CodemodeToolCall) -> PolicyVerdict {
        if call.tool_name == "gated" {
            return PolicyVerdict::RequireApproval {
                advice_reason: "needs review".to_owned(),
            };
        }
        DefaultCodemodePolicyGate.check_step(session_id, call)
    }
}

#[test]
fn codemode_rejects_resume_mutations_secret_keys_bombs_and_oversized_inputs()
-> Result<(), Box<dyn std::error::Error>> {
    let runner = PtcVmRunner::new(Arc::new(EchoToolHandler), Arc::new(RequireFirstStepGate));
    let sid = SessionId([0x42u8; 16]);
    let cap_gated = WitCapability::ToolInvoke {
        tool_name: "gated".to_owned(),
    };
    let cap_echo = WitCapability::ToolInvoke {
        tool_name: "echo".to_owned(),
    };
    let plan = CodemodePlan {
        plan_id: "p1".to_owned(),
        declared_capabilities: vec![cap_gated.clone(), cap_echo.clone()],
        steps: vec![
            CodemodeStep {
                step_id: "s1".to_owned(),
                capability: cap_gated,
                tool_name: "gated".to_owned(),
                args_json: json!({}),
                bind_output_as: None,
                requires_approval: false,
            },
            CodemodeStep {
                step_id: "s2".to_owned(),
                capability: cap_echo,
                tool_name: "echo".to_owned(),
                args_json: json!({}),
                bind_output_as: None,
                requires_approval: false,
            },
        ],
    };

    // In 0G, RequireApproval fails closed with PolicyBlocked (never Suspended).
    let blocked = runner.run_script(sid, &serde_json::to_string(&plan)?, &PtcLimits::default())?;
    assert!(matches!(
        blocked,
        PtcOutcome::PolicyBlocked { ref reason } if reason == "ptc-mutation-forbidden"
    ));

    // resume_checkpoint fails closed for any input.
    assert!(matches!(
        runner.resume_checkpoint(sid, b"{}", b"{}", &PtcLimits::default()),
        Err(WasmError::PolicyDenied(_))
    ));

    // DefaultCodemodePolicyGate fails closed on non-read-only tools (`write_file`, `echo`).
    for mutating in ["write_file", "echo", "run_command"] {
        let mut_call = CodemodeToolCall {
            call_id: "c1".to_owned(),
            step_id: "s1".to_owned(),
            capability: WitCapability::ToolInvoke {
                tool_name: mutating.to_owned(),
            },
            tool_name: mutating.to_owned(),
            args_json: json!({}),
        };
        assert!(matches!(
            DefaultCodemodePolicyGate.check_step(sid, &mut_call),
            PolicyVerdict::Forbid { ref rule_id } if rule_id == "ptc-mutation-forbidden"
        ));
    }

    // Secret hidden inside a JSON object key is rejected by DefaultCodemodePolicyGate.
    let fake_gh = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let mut key_map = serde_json::Map::new();
    key_map.insert(fake_gh, json!("val"));
    let secret_key_call = CodemodeToolCall {
        call_id: "c1".to_owned(),
        step_id: "s1".to_owned(),
        capability: WitCapability::ToolInvoke {
            tool_name: "read_file".to_owned(),
        },
        tool_name: "read_file".to_owned(),
        args_json: Value::Object(key_map),
    };
    assert!(matches!(
        DefaultCodemodePolicyGate.check_step(sid, &secret_key_call),
        PolicyVerdict::Forbid { ref rule_id } if rule_id == "codemode-secret-in-args"
    ));

    // Control char in tool_name blocked by DefaultCodemodePolicyGate.
    let ctrl_call = CodemodeToolCall {
        call_id: "c1".to_owned(),
        step_id: "s1".to_owned(),
        capability: WitCapability::ToolInvoke {
            tool_name: "bad\ntool".to_owned(),
        },
        tool_name: "bad\ntool".to_owned(),
        args_json: json!({}),
    };
    assert!(matches!(
        DefaultCodemodePolicyGate.check_step(sid, &ctrl_call),
        PolicyVerdict::Forbid { .. }
    ));

    // Oversized script rejected.
    let oversized_script = "a".repeat(MAX_CODEMODE_SCRIPT_BYTES + 1);
    assert!(matches!(
        runner.run_script(sid, &oversized_script, &PtcLimits::default()),
        Err(WasmError::MemoryLimitExceeded)
    ));

    // Deeply nested JSON substitution fails closed cleanly.
    let mut nested = json!("leaf");
    for _ in 0..40 {
        nested = json!([nested]);
    }
    let cap_big = WitCapability::ToolInvoke {
        tool_name: "big".to_owned(),
    };
    let deep_plan = CodemodePlan {
        plan_id: "deep".to_owned(),
        declared_capabilities: vec![cap_big.clone()],
        steps: vec![CodemodeStep {
            step_id: "s1".to_owned(),
            capability: cap_big,
            tool_name: "big".to_owned(),
            args_json: nested,
            bind_output_as: None,
            requires_approval: false,
        }],
    };
    assert!(matches!(
        runner.run_script(
            sid,
            &serde_json::to_string(&deep_plan)?,
            &PtcLimits::default()
        ),
        Err(WasmError::MemoryLimitExceeded) | Err(WasmError::GuestTrap(_))
    ));
    Ok(())
}

#[test]
fn runtime_host_rejects_bad_signatures_ids_exports_and_payloads()
-> Result<(), Box<dyn std::error::Error>> {
    let sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let wasm = asm_fixture::add_module();
    let host = SandboxedWasmHost::new(vec![pk]);

    // Traversal plugin_id rejected.
    let mut bad_id = build_manifest("../evil", &wasm);
    sign_plugin_manifest(&mut bad_id, &sk)?;
    assert!(matches!(
        host.register_manifest(bad_id),
        Err(WasmError::InvalidModule(_))
    ));

    // 1-byte signature and all-zero 64-byte signature rejected.
    let mut short_sig = build_manifest("short-sig", &wasm);
    short_sig.signer_public_key = pk;
    short_sig.signature = vec![1u8];
    assert!(matches!(
        host.register_manifest(short_sig),
        Err(WasmError::SignatureVerificationFailed(_))
    ));

    let mut zero_sig = build_manifest("zero-sig", &wasm);
    zero_sig.signer_public_key = pk;
    zero_sig.signature = vec![0u8; 64];
    assert!(matches!(
        host.register_manifest(zero_sig),
        Err(WasmError::SignatureVerificationFailed(_))
    ));

    // All-zero signer_public_key rejected.
    let mut zero_key = build_manifest("zero-key", &wasm);
    zero_key.signer_public_key = [0u8; 32];
    zero_key.signature = vec![1u8; 64];
    assert!(matches!(
        host.register_manifest(zero_key),
        Err(WasmError::SignatureVerificationFailed(_))
    ));

    // Valid load, then hostile invoke checks.
    let mut ok_manifest = build_manifest("ok-plugin", &wasm);
    sign_plugin_manifest(&mut ok_manifest, &sk)?;
    host.verify_and_load_manifest_and_wasm(&ok_manifest, &wasm)?;

    // Bidi export_name rejected.
    assert!(matches!(
        host.invoke(&ExtensionCall {
            extension_id: "ok-plugin".to_owned(),
            cas_digest: ok_manifest.wasm_sha256,
            export_name: "add\u{202E}".to_owned(),
            payload: Vec::new(),
            limits: ExtensionLimits::default(),
            pin: ok_manifest.sigstore_pin.clone(),
        }),
        Err(WasmError::InvalidModule(_))
    ));

    // All-zero cas_digest rejected.
    let mut zero_pin = ok_manifest.sigstore_pin.clone();
    zero_pin.expected_sha256 = [0u8; 32];
    assert!(
        host.invoke(&ExtensionCall {
            extension_id: "ok-plugin".to_owned(),
            cas_digest: [0u8; 32],
            export_name: "add".to_owned(),
            payload: Vec::new(),
            limits: ExtensionLimits::default(),
            pin: zero_pin,
        })
        .is_err()
    );

    // Malformed non-JSON/non-4-byte payload rejected.
    assert!(matches!(
        host.invoke(&ExtensionCall {
            extension_id: "ok-plugin".to_owned(),
            cas_digest: ok_manifest.wasm_sha256,
            export_name: "add".to_owned(),
            payload: b"abc".to_vec(),
            limits: ExtensionLimits::default(),
            pin: ok_manifest.sigstore_pin.clone(),
        }),
        Err(WasmError::InvalidModule(_))
    ));

    // Too many i32 args rejected (both JSON and raw LE).
    let too_many_json = serde_json::to_vec(&vec![1i32; MAX_I32_ARGS + 1])?;
    assert!(matches!(
        host.invoke(&ExtensionCall {
            extension_id: "ok-plugin".to_owned(),
            cas_digest: ok_manifest.wasm_sha256,
            export_name: "add".to_owned(),
            payload: too_many_json,
            limits: ExtensionLimits::default(),
            pin: ok_manifest.sigstore_pin.clone(),
        }),
        Err(WasmError::InvalidModule(_))
    ));

    let too_many_raw = vec![0u8; (MAX_I32_ARGS + 1) * 4];
    assert!(matches!(
        host.invoke(&ExtensionCall {
            extension_id: "ok-plugin".to_owned(),
            cas_digest: ok_manifest.wasm_sha256,
            export_name: "add".to_owned(),
            payload: too_many_raw,
            limits: ExtensionLimits::default(),
            pin: ok_manifest.sigstore_pin,
        }),
        Err(WasmError::InvalidModule(_))
    ));

    Ok(())
}

#[test]
fn deep_wasm_section_smuggling_billion_laughs_and_cli_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    use std::process::Command;

    // 1. Trailing bytes inside Type section rejected.
    let mut trailing_sec = WASM_MAGIC.to_vec();
    push_section(&mut trailing_sec, 1, &[1, 0x60, 0, 0, 0x00]);
    assert!(matches!(
        ParsedWasmModule::parse(&trailing_sec),
        Err(WasmError::InvalidModule(_))
    ));

    // 2. BiDi/ZWSP character in export name rejected.
    let mut bidi_exp = WASM_MAGIC.to_vec();
    push_section(&mut bidi_exp, 1, &[1, 0x60, 0, 0]);
    push_section(&mut bidi_exp, 3, &[1, 0]);
    let bad_name = "f\u{200B}n";
    let mut exp = vec![1, bad_name.len() as u8];
    exp.extend_from_slice(bad_name.as_bytes());
    exp.extend_from_slice(&[0x00, 0]);
    push_section(&mut bidi_exp, 7, &exp);
    push_section(&mut bidi_exp, 10, &[1, 2, 0, 0x0b]);
    assert!(matches!(
        ParsedWasmModule::parse(&bidi_exp),
        Err(WasmError::InvalidModule(_))
    ));

    // 3. Invalid param valtype byte rejected.
    let mut bad_valtype = WASM_MAGIC.to_vec();
    push_section(&mut bad_valtype, 1, &[1, 0x60, 1, 0x00, 0]);
    assert!(matches!(
        ParsedWasmModule::parse(&bad_valtype),
        Err(WasmError::InvalidModule(_))
    ));

    // 4. Invalid table elem_type rejected.
    let mut bad_tbl = WASM_MAGIC.to_vec();
    push_section(&mut bad_tbl, 4, &[1, 0x01, 0x00, 1]);
    assert!(matches!(
        ParsedWasmModule::parse(&bad_tbl),
        Err(WasmError::InvalidModule(_))
    ));

    // 5. Non-zero memory index in memory.size rejected at execution time.
    let mut bad_mem_idx = WASM_MAGIC.to_vec();
    push_section(&mut bad_mem_idx, 1, &[1, 0x60, 0, 1, 0x7f]);
    push_section(&mut bad_mem_idx, 3, &[1, 0]);
    push_section(&mut bad_mem_idx, 5, &[1, 0x00, 1]);
    push_section(&mut bad_mem_idx, 7, &[1, 1, b'm', 0x00, 0]);
    push_section(&mut bad_mem_idx, 10, &[1, 4, 0, 0x3f, 0x01, 0x0b]);
    let parsed_bad_mem = ParsedWasmModule::parse(&bad_mem_idx)?;
    let mut null = NullHostDispatcher;
    assert!(matches!(
        parsed_bad_mem.execute_export("m", &[], &ExtensionLimits::default(), &mut null),
        Err(WasmError::InvalidModule(_))
    ));

    // 6. Extra arguments rejected by execute_export.
    let add = ParsedWasmModule::parse(&asm_fixture::add_module())?;
    assert!(matches!(
        add.execute_export("add", &[1, 2, 3], &ExtensionLimits::default(), &mut null),
        Err(WasmError::GuestTrap(_))
    ));

    // 7. Direct verify_and_load_manifest_and_wasm rejects traversal/ZWSP plugin_id, invoke rejects ZWSP export.
    let sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let wasm = asm_fixture::add_module();
    let host = SandboxedWasmHost::new(vec![pk]);
    for bad_id in ["../evil", "plug\u{200B}in", " padded "] {
        let mut m = build_manifest(bad_id, &wasm);
        sign_plugin_manifest(&mut m, &sk)?;
        assert!(matches!(
            host.verify_and_load_manifest_and_wasm(&m, &wasm),
            Err(WasmError::InvalidModule(_))
        ));
    }
    let mut ok = build_manifest("clean-plugin", &wasm);
    sign_plugin_manifest(&mut ok, &sk)?;
    host.verify_and_load_manifest_and_wasm(&ok, &wasm)?;
    assert!(matches!(
        host.invoke(&ExtensionCall {
            extension_id: "clean-plugin".to_owned(),
            cas_digest: ok.wasm_sha256,
            export_name: "a\u{200B}dd".to_owned(),
            payload: Vec::new(),
            limits: ExtensionLimits::default(),
            pin: ok.sigstore_pin,
        }),
        Err(WasmError::InvalidModule(_))
    ));

    // 8. Codemode blocks billion-laughs $prev fan-out and ZWSP/BiDi tool_name/step_id.
    struct PermitBigForFanoutTest;
    impl CodemodePolicyChecker for PermitBigForFanoutTest {
        fn check_step(&self, session_id: SessionId, call: &CodemodeToolCall) -> PolicyVerdict {
            if call.tool_name == "big" {
                return PolicyVerdict::Permit;
            }
            DefaultCodemodePolicyGate.check_step(session_id, call)
        }
    }
    let runner = PtcVmRunner::new(Arc::new(EchoToolHandler), Arc::new(PermitBigForFanoutTest));
    let sid = SessionId([0x99u8; 16]);
    let cap_big = WitCapability::ToolInvoke {
        tool_name: "big".to_owned(),
    };
    let fanout_plan = CodemodePlan {
        plan_id: "boom".to_owned(),
        declared_capabilities: vec![cap_big.clone()],
        steps: vec![
            CodemodeStep {
                step_id: "s1".to_owned(),
                capability: cap_big.clone(),
                tool_name: "big".to_owned(),
                args_json: json!({}),
                bind_output_as: None,
                requires_approval: false,
            },
            CodemodeStep {
                step_id: "s2".to_owned(),
                capability: cap_big,
                tool_name: "big".to_owned(),
                args_json: json!(vec!["$prev"; 16]),
                bind_output_as: None,
                requires_approval: false,
            },
        ],
    };
    let tight = PtcLimits {
        max_heap_bytes: 2_048,
        ..PtcLimits::default()
    };
    assert!(matches!(
        runner.run_script(sid, &serde_json::to_string(&fanout_plan)?, &tight),
        Err(WasmError::MemoryLimitExceeded) | Ok(PtcOutcome::BudgetExceeded { .. })
    ));

    let zwsp_call = CodemodeToolCall {
        call_id: "c1".to_owned(),
        step_id: "s\u{200B}1".to_owned(),
        capability: WitCapability::ToolInvoke {
            tool_name: "echo".to_owned(),
        },
        tool_name: "echo".to_owned(),
        args_json: json!({}),
    };
    assert!(matches!(
        DefaultCodemodePolicyGate.check_step(sid, &zwsp_call),
        PolicyVerdict::Forbid { .. }
    ));
    let zwsp_tool = CodemodeToolCall {
        step_id: "s1".to_owned(),
        tool_name: "ec\u{202E}ho".to_owned(),
        ..zwsp_call
    };
    assert!(matches!(
        DefaultCodemodePolicyGate.check_step(sid, &zwsp_tool),
        PolicyVerdict::Forbid { .. }
    ));

    // 9. srx-wasm CLI rejects trailing extra arguments.
    let out = Command::new(env!("CARGO_BIN_EXE_srx-wasm"))
        .args(["--self-test", "--extra"])
        .output()?;
    assert!(!out.status.success());
    Ok(())
}
