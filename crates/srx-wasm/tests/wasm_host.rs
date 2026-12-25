#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx-wasm` signed plugin hosting, CAS FD verification,
//! capability enforcement, fuel/memory ceilings, Codemode chaining, and `--self-test`.

use ed25519_dalek::SigningKey;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use srx_policy::PolicyVerdict;
use srx_proto::SessionId;
use srx_wasm::{
    CodemodePolicyChecker, CodemodeToolHandler, DefaultCodemodePolicyGate, ExtensionCall,
    ExtensionRuntime, NullHostDispatcher, ParsedWasmModule, PtcRuntime, PtcVmRunner,
    SandboxedWasmHost, WasmError, asm_fixture,
};
use srx_wit::{
    CodemodePlan, CodemodeStep, CodemodeToolCall, ExtensionLimits, PluginManifest, PtcLimits,
    PtcOutcome, SigstorePin, WitCapability, sign_plugin_manifest,
};
use std::sync::{Arc, Mutex};

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn build_manifest(
    id: &str,
    wasm: &[u8],
    caps: Vec<WitCapability>,
    limits: ExtensionLimits,
) -> PluginManifest {
    let digest = sha256(wasm);
    PluginManifest {
        plugin_id: id.to_owned(),
        version: "1.0.0".to_owned(),
        wit_world: "sharbh:core/plugin@1.0.0".to_owned(),
        wasm_sha256: digest,
        declared_capabilities: caps,
        limits,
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
fn signed_plugin_loads_invokes_and_unloads() -> Result<(), Box<dyn std::error::Error>> {
    let sk = SigningKey::from_bytes(&[0x11u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let wasm = asm_fixture::add_module();
    let mut manifest = build_manifest("adder", &wasm, vec![], ExtensionLimits::default());
    sign_plugin_manifest(&mut manifest, &sk)?;

    let host = SandboxedWasmHost::new(vec![pk]);
    let loaded_id = host.verify_and_load_manifest_and_wasm(&manifest, &wasm)?;
    assert_eq!(loaded_id, "adder");
    assert!(host.is_loaded("adder"));

    let resp = host.invoke(&ExtensionCall {
        extension_id: "adder".to_owned(),
        cas_digest: manifest.wasm_sha256,
        export_name: "add".to_owned(),
        payload: serde_json::to_vec(&vec![19i32, 23i32])?,
        limits: ExtensionLimits::default(),
        pin: manifest.sigstore_pin.clone(),
    })?;
    let val: Value = serde_json::from_slice(&resp)?;
    assert_eq!(val["values"], json!([42]));
    assert!(val["fuel_used"].as_u64().unwrap_or(0) > 0);

    host.unload("adder")?;
    assert!(!host.is_loaded("adder"));
    assert!(matches!(
        host.unload("adder"),
        Err(WasmError::PluginNotFound(_))
    ));
    Ok(())
}

#[cfg(unix)]
#[test]
fn verify_and_load_cas_reads_immutable_fd_and_checks_digest()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::Write;
    let sk = SigningKey::from_bytes(&[0x22u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let wasm = asm_fixture::add_module();
    let mut manifest = build_manifest("cas-adder", &wasm, vec![], ExtensionLimits::default());
    sign_plugin_manifest(&mut manifest, &sk)?;

    let dir = std::env::temp_dir().join(format!("srx-wasm-cas-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("plugin.wasm");
    {
        let mut f = std::fs::File::create(&path)?;
        f.write_all(&wasm)?;
    }

    let host = SandboxedWasmHost::new(vec![pk]);
    host.register_manifest(manifest.clone())?;

    // Wrong pin digest fails closed.
    let mut bad_pin = manifest.sigstore_pin.clone();
    bad_pin.expected_sha256 = [0xffu8; 32];
    let fd_bad = std::fs::File::open(&path)?.into();
    assert_eq!(
        host.verify_and_load_cas(fd_bad, &bad_pin),
        Err(WasmError::CasDigestMismatch)
    );

    // Valid CAS FD loads cleanly.
    let fd_ok = std::fs::File::open(&path)?.into();
    let id = host.verify_and_load_cas(fd_ok, &manifest.sigstore_pin)?;
    assert_eq!(id, "cas-adder");

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn rejects_unsigned_untrusted_tampered_and_undeclared_imports()
-> Result<(), Box<dyn std::error::Error>> {
    let sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let add_wasm = asm_fixture::add_module();
    let host = SandboxedWasmHost::new(vec![pk]);

    // Unsigned manifest.
    let unsigned = build_manifest("u", &add_wasm, vec![], ExtensionLimits::default());
    assert!(matches!(
        host.verify_and_load_manifest_and_wasm(&unsigned, &add_wasm),
        Err(WasmError::SignatureVerificationFailed(_))
    ));

    // Untrusted signer.
    let rogue_sk = SigningKey::from_bytes(&[0x44u8; 32]);
    let mut rogue = build_manifest("r", &add_wasm, vec![], ExtensionLimits::default());
    sign_plugin_manifest(&mut rogue, &rogue_sk)?;
    assert!(matches!(
        host.verify_and_load_manifest_and_wasm(&rogue, &add_wasm),
        Err(WasmError::SignatureVerificationFailed(_))
    ));

    // Undeclared host capability (`put-blob` imported without `BlobWrite`).
    let imp_wasm = asm_fixture::import_blob_write_module();
    let mut missing_cap = build_manifest(
        "needs-write",
        &imp_wasm,
        vec![WitCapability::BlobRead],
        ExtensionLimits::default(),
    );
    sign_plugin_manifest(&mut missing_cap, &sk)?;
    assert!(matches!(
        host.verify_and_load_manifest_and_wasm(&missing_cap, &imp_wasm),
        Err(WasmError::UndeclaredCapability(_))
    ));
    assert!(!host.is_loaded("needs-write"));

    // Oversized table rejected before instantiation.
    let tbl_wasm = asm_fixture::oversized_table_module(2_048);
    let mut tbl_manifest = build_manifest(
        "big-table",
        &tbl_wasm,
        vec![],
        ExtensionLimits {
            max_table_elements: 16,
            ..ExtensionLimits::default()
        },
    );
    sign_plugin_manifest(&mut tbl_manifest, &sk)?;
    assert_eq!(
        host.verify_and_load_manifest_and_wasm(&tbl_manifest, &tbl_wasm),
        Err(WasmError::MemoryLimitExceeded)
    );
    Ok(())
}

#[test]
fn halts_cleanly_on_fuel_exhaustion_and_memory_ceiling() -> Result<(), Box<dyn std::error::Error>> {
    let mut null = NullHostDispatcher;

    let spin = ParsedWasmModule::parse(&asm_fixture::infinite_loop_module())?;
    let fuel_limits = ExtensionLimits {
        fuel_budget: 50,
        ..ExtensionLimits::default()
    };
    assert_eq!(
        spin.execute_export("spin", &[], &fuel_limits, &mut null),
        Err(WasmError::FuelExhausted)
    );

    let grow = ParsedWasmModule::parse(&asm_fixture::memory_grow_module(1))?;
    let mem_limits = ExtensionLimits {
        max_linear_memory_bytes: 2 * 65_536,
        ..ExtensionLimits::default()
    };
    assert_eq!(
        grow.execute_export("grow", &[4], &mem_limits, &mut null),
        Err(WasmError::MemoryLimitExceeded)
    );
    // Valid growth within ceiling succeeds.
    let ok = grow.execute_export("grow", &[1], &mem_limits, &mut null)?;
    assert_eq!(ok.values, vec![1]);
    assert_eq!(ok.memory_pages, 2);
    Ok(())
}

struct RecordingToolHandler {
    calls: Mutex<Vec<CodemodeToolCall>>,
}

impl CodemodeToolHandler for RecordingToolHandler {
    fn invoke_tool(&self, call: &CodemodeToolCall) -> Result<Value, WasmError> {
        if let Ok(mut guard) = self.calls.lock() {
            guard.push(call.clone());
        }
        match call.tool_name.as_str() {
            "read_file" => Ok(json!({ "content": "fn main() {}" })),
            "analyze" => Ok(json!({ "summary": "ok", "input": call.args_json })),
            "format_out" => Ok(json!({ "done": true, "from_step1": call.args_json["step1"] })),
            _ => Ok(json!({ "ok": true })),
        }
    }
}

struct ApproveWriteGate;

impl CodemodePolicyChecker for ApproveWriteGate {
    fn check_step(&self, session_id: SessionId, call: &CodemodeToolCall) -> PolicyVerdict {
        if call.tool_name == "write_file" {
            return PolicyVerdict::RequireApproval {
                advice_reason: "needs human approval".to_owned(),
            };
        }
        if call.tool_name == "declassify_tool" {
            return PolicyVerdict::RequireDeclassification {
                rule_id: "declass-untrusted-read".to_owned(),
                taint_origin: "slot:1".to_owned(),
                source_digest: [0xAA; 32],
                destination_scope: "external".to_owned(),
            };
        }
        if matches!(
            call.tool_name.as_str(),
            "read_file" | "analyze" | "format_out"
        ) {
            let (_, hits) = srx_policy::redact_json_value(
                &srx_policy::LinearSecretMatcher::new(),
                &call.args_json,
            );
            if hits > 0 {
                return PolicyVerdict::Forbid {
                    rule_id: "codemode-secret-in-args".to_owned(),
                };
            }
            return PolicyVerdict::Permit;
        }
        DefaultCodemodePolicyGate.check_step(session_id, call)
    }
}

#[test]
fn codemode_chains_steps_blocks_mutations_declass_and_caps_budgets()
-> Result<(), Box<dyn std::error::Error>> {
    let handler = Arc::new(RecordingToolHandler {
        calls: Mutex::new(Vec::new()),
    });
    let runner = PtcVmRunner::new(handler, Arc::new(ApproveWriteGate));
    let sid = SessionId([0x55u8; 16]);

    // 3-step chain substituting $prev and $steps.<id>.
    let c_read = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };
    let c_analyze = WitCapability::ToolInvoke {
        tool_name: "analyze".to_owned(),
    };
    let c_fmt = WitCapability::ToolInvoke {
        tool_name: "format_out".to_owned(),
    };
    let plan = CodemodePlan {
        plan_id: "chain".to_owned(),
        declared_capabilities: vec![c_read.clone(), c_analyze.clone(), c_fmt.clone()],
        steps: vec![
            CodemodeStep {
                step_id: "s1".to_owned(),
                capability: c_read,
                tool_name: "read_file".to_owned(),
                args_json: json!({ "path": "src/main.rs" }),
                bind_output_as: Some("source".to_owned()),
                requires_approval: false,
            },
            CodemodeStep {
                step_id: "s2".to_owned(),
                capability: c_analyze,
                tool_name: "analyze".to_owned(),
                args_json: json!({ "prev": "$prev" }),
                bind_output_as: None,
                requires_approval: false,
            },
            CodemodeStep {
                step_id: "s3".to_owned(),
                capability: c_fmt,
                tool_name: "format_out".to_owned(),
                args_json: json!({ "step1": "$steps.source" }),
                bind_output_as: None,
                requires_approval: false,
            },
        ],
    };
    let out = runner.run_script(sid, &serde_json::to_string(&plan)?, &PtcLimits::default())?;
    match out {
        PtcOutcome::Completed {
            output_json,
            steps_used,
        } => {
            assert_eq!(steps_used, 3);
            let v: Value = serde_json::from_slice(&output_json)?;
            assert_eq!(v["done"], json!(true));
            assert_eq!(v["from_step1"]["content"], json!("fn main() {}"));
        }
        other => return Err(format!("expected Completed, got {other:?}").into()),
    }

    // RequireApproval is PolicyBlocked (read-only 0G; no Suspended backdoor).
    let c_write = WitCapability::ToolInvoke {
        tool_name: "write_file".to_owned(),
    };
    let c_done = WitCapability::ToolInvoke {
        tool_name: "format_out".to_owned(),
    };
    let gated_plan = CodemodePlan {
        plan_id: "gated".to_owned(),
        declared_capabilities: vec![c_write.clone(), c_done.clone()],
        steps: vec![
            CodemodeStep {
                step_id: "w".to_owned(),
                capability: c_write,
                tool_name: "write_file".to_owned(),
                args_json: json!({ "path": "a.rs" }),
                bind_output_as: Some("wr".to_owned()),
                requires_approval: false,
            },
            CodemodeStep {
                step_id: "done".to_owned(),
                capability: c_done,
                tool_name: "format_out".to_owned(),
                args_json: json!({ "step1": "$steps.wr" }),
                bind_output_as: None,
                requires_approval: false,
            },
        ],
    };
    let blocked_write = runner.run_script(
        sid,
        &serde_json::to_string(&gated_plan)?,
        &PtcLimits::default(),
    )?;
    assert!(matches!(
        blocked_write,
        PtcOutcome::PolicyBlocked { ref reason } if reason == "ptc-mutation-forbidden"
    ));

    // step.requires_approval = true fails closed in 0G.
    let c_ra = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };
    let ra_plan = CodemodePlan {
        plan_id: "ra".to_owned(),
        declared_capabilities: vec![c_ra.clone()],
        steps: vec![CodemodeStep {
            step_id: "s1".to_owned(),
            capability: c_ra,
            tool_name: "read_file".to_owned(),
            args_json: json!({ "path": "a.rs" }),
            bind_output_as: None,
            requires_approval: true,
        }],
    };
    assert!(matches!(
        runner.run_script(
            sid,
            &serde_json::to_string(&ra_plan)?,
            &PtcLimits::default()
        )?,
        PtcOutcome::PolicyBlocked { .. }
    ));

    // resume_checkpoint always fails closed in 0G.
    assert!(matches!(
        runner.resume_checkpoint(sid, b"{}", br#"{"written":true}"#, &PtcLimits::default()),
        Err(WasmError::PolicyDenied(_))
    ));

    // RequireDeclassification preserves rule_id.
    let c_decl = WitCapability::ToolInvoke {
        tool_name: "declassify_tool".to_owned(),
    };
    let decl_plan = CodemodePlan {
        plan_id: "decl".to_owned(),
        declared_capabilities: vec![c_decl.clone()],
        steps: vec![CodemodeStep {
            step_id: "d".to_owned(),
            capability: c_decl,
            tool_name: "declassify_tool".to_owned(),
            args_json: json!({}),
            bind_output_as: None,
            requires_approval: false,
        }],
    };
    assert!(matches!(
        runner.run_script(sid, &serde_json::to_string(&decl_plan)?, &PtcLimits::default())?,
        PtcOutcome::PolicyBlocked { ref reason } if reason == "declass-untrusted-read"
    ));

    // Undefined $steps.missing fails closed with PTC_E007_UNDEFINED_BINDING.
    let c_rf = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };
    let undef_plan = CodemodePlan {
        plan_id: "undef".to_owned(),
        declared_capabilities: vec![c_rf.clone()],
        steps: vec![CodemodeStep {
            step_id: "u".to_owned(),
            capability: c_rf,
            tool_name: "read_file".to_owned(),
            args_json: json!({ "path": "$steps.missing" }),
            bind_output_as: None,
            requires_approval: false,
        }],
    };
    let undef_err = runner.run_script(
        sid,
        &serde_json::to_string(&undef_plan)?,
        &PtcLimits::default(),
    );
    assert!(matches!(
        undef_err,
        Err(WasmError::GuestTrap(ref msg)) if msg.contains("PTC_E007_UNDEFINED_BINDING")
    ));

    // Secret in args is PolicyBlocked.
    let fake_gh = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let c_echo = WitCapability::ToolInvoke {
        tool_name: "analyze".to_owned(),
    };
    let secret_plan = CodemodePlan {
        plan_id: "sec".to_owned(),
        declared_capabilities: vec![c_echo.clone()],
        steps: vec![CodemodeStep {
            step_id: "s".to_owned(),
            capability: c_echo,
            tool_name: "analyze".to_owned(),
            args_json: json!({ "token": fake_gh }),
            bind_output_as: None,
            requires_approval: false,
        }],
    };
    let blocked = runner.run_script(
        sid,
        &serde_json::to_string(&secret_plan)?,
        &PtcLimits::default(),
    )?;
    assert!(matches!(blocked, PtcOutcome::PolicyBlocked { .. }));

    // BudgetExceeded on max_host_calls = 1.
    let tight = PtcLimits {
        max_host_calls: 1,
        ..PtcLimits::default()
    };
    let budget = runner.run_script(sid, &serde_json::to_string(&plan)?, &tight)?;
    assert!(matches!(
        budget,
        PtcOutcome::BudgetExceeded { ref kind } if kind == "host_calls"
    ));
    Ok(())
}

#[test]
fn binary_self_test_exits_zero() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx-wasm");
    let out = std::process::Command::new(bin)
        .arg("--self-test")
        .output()?;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Invalid worker FDs (stdio fd 0 or bad fd 999) fail closed with exit code 2.
    for bad_fd in ["0", "999", "not-a-fd"] {
        let bad = std::process::Command::new(bin)
            .args(["--worker-ptc", "--worker-fd", bad_fd])
            .output()?;
        assert_eq!(
            bad.status.code(),
            Some(2),
            "expected exit 2 for --worker-fd {bad_fd}, got {:?} ({})",
            bad.status.code(),
            String::from_utf8_lossy(&bad.stderr)
        );
    }
    Ok(())
}

#[test]
fn wasm_host_rejects_mismatched_invoke_pin_bad_export_and_caps_args()
-> Result<(), Box<dyn std::error::Error>> {
    let sk = SigningKey::from_bytes(&[0x55u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let wasm = asm_fixture::add_module();
    let mut manifest = build_manifest("pin-check", &wasm, vec![], ExtensionLimits::default());
    sign_plugin_manifest(&mut manifest, &sk)?;

    let host = SandboxedWasmHost::new(vec![pk]);
    host.verify_and_load_manifest_and_wasm(&manifest, &wasm)?;

    // Mismatched SigstorePin (even with matching expected_sha256) fails closed.
    let mut forged_pin = manifest.sigstore_pin.clone();
    forged_pin.subject = "repo:evil/spoof".to_owned();
    assert!(matches!(
        host.invoke(&ExtensionCall {
            extension_id: "pin-check".to_owned(),
            cas_digest: manifest.wasm_sha256,
            export_name: "add".to_owned(),
            payload: serde_json::to_vec(&vec![1i32, 2i32])?,
            limits: ExtensionLimits::default(),
            pin: forged_pin,
        }),
        Err(WasmError::SignatureVerificationFailed(_))
    ));

    // Empty or control-char export names fail closed.
    for bad_export in ["", "add\n"] {
        assert!(matches!(
            host.invoke(&ExtensionCall {
                extension_id: "pin-check".to_owned(),
                cas_digest: manifest.wasm_sha256,
                export_name: bad_export.to_owned(),
                payload: Vec::new(),
                limits: ExtensionLimits::default(),
                pin: manifest.sigstore_pin.clone(),
            }),
            Err(WasmError::InvalidModule(_))
        ));
    }
    Ok(())
}

#[test]
fn hardening_blocks_unbounded_limits_zero_sigstore_pin_and_untrusted_register()
-> Result<(), Box<dyn std::error::Error>> {
    let trusted_sk = SigningKey::from_bytes(&[0x66u8; 32]);
    let untrusted_sk = SigningKey::from_bytes(&[0x77u8; 32]);
    let trusted_pk = trusted_sk.verifying_key().to_bytes();
    let wasm = asm_fixture::add_module();
    let host = SandboxedWasmHost::new(vec![trusted_pk]);

    // Upper-bound ExtensionLimits enforcement.
    let bad_fuel = ExtensionLimits {
        fuel_budget: srx_wit::HARD_MAX_FUEL_BUDGET + 1,
        ..ExtensionLimits::default()
    };
    assert!(bad_fuel.validate().is_err());

    let bad_timeout = ExtensionLimits {
        wall_timeout_ms: srx_wit::HARD_MAX_WALL_TIMEOUT_MS + 1,
        ..ExtensionLimits::default()
    };
    assert!(bad_timeout.validate().is_err());

    let bad_table = ExtensionLimits {
        max_table_elements: srx_wit::HARD_MAX_TABLE_ELEMENTS + 1,
        ..ExtensionLimits::default()
    };
    assert!(bad_table.validate().is_err());

    // All-zero SigstorePin digest and whitespace pin fields fail closed.
    let mut zero_manifest = build_manifest("zero-pin", &wasm, vec![], ExtensionLimits::default());
    zero_manifest.sigstore_pin.expected_sha256 = [0u8; 32];
    sign_plugin_manifest(&mut zero_manifest, &trusted_sk)?;
    assert!(host.register_manifest(zero_manifest).is_err());

    let mut ws_manifest = build_manifest("ws-pin", &wasm, vec![], ExtensionLimits::default());
    ws_manifest.sigstore_pin.subject = "repo:bad subject".to_owned();
    sign_plugin_manifest(&mut ws_manifest, &trusted_sk)?;
    assert!(host.register_manifest(ws_manifest).is_err());

    // Untrusted and unsigned manifests cannot consume pending_manifests slots.
    let mut untrusted = build_manifest("untrusted", &wasm, vec![], ExtensionLimits::default());
    sign_plugin_manifest(&mut untrusted, &untrusted_sk)?;
    assert!(matches!(
        host.register_manifest(untrusted),
        Err(WasmError::SignatureVerificationFailed(_))
    ));

    let unsigned = build_manifest("unsigned", &wasm, vec![], ExtensionLimits::default());
    assert!(matches!(
        host.register_manifest(unsigned),
        Err(WasmError::SignatureVerificationFailed(_))
    ));
    Ok(())
}

#[test]
fn srx_wasm_cli_check_plugin_accepts_portable_and_rejects_native_and_symlink()
-> Result<(), Box<dyn std::error::Error>> {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-wasm");
    let dir = std::env::temp_dir().join(format!("srx-wasm-check-plugin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;

    let add_wasm = asm_fixture::add_module();
    let wasm_path = dir.join("add.wasm");
    std::fs::write(&wasm_path, &add_wasm)?;

    let ok_out = Command::new(bin)
        .args(["--check-plugin", wasm_path.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(
        ok_out.status.success(),
        "expected valid portable wasm to pass: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&ok_out.stdout)?;
    assert_eq!(parsed["valid"], true);
    assert_eq!(parsed["import_count"], 0);
    assert_eq!(parsed["size_bytes"], add_wasm.len());
    assert_eq!(parsed["aot_verified"], cfg!(feature = "aot-wasmtime"));

    let elf_path = dir.join("native.cwasm");
    std::fs::write(&elf_path, b"\x7fELF\x02\x01\x01\x00")?;
    let elf_out = Command::new(bin)
        .args(["--check-plugin", elf_path.to_str().unwrap_or("")])
        .output()?;
    assert!(!elf_out.status.success());
    let elf_err = String::from_utf8_lossy(&elf_out.stderr).to_ascii_lowercase();
    assert!(
        elf_err.contains("precompiled") || elf_err.contains("rejected"),
        "unexpected stderr for ELF: {elf_err}"
    );

    #[cfg(unix)]
    {
        let link_path = dir.join("link.wasm");
        std::os::unix::fs::symlink(&wasm_path, &link_path)?;
        let link_out = Command::new(bin)
            .args(["--check-plugin", link_path.to_str().unwrap_or("")])
            .output()?;
        assert!(!link_out.status.success());
        let link_err = String::from_utf8_lossy(&link_out.stderr).to_ascii_lowercase();
        assert!(
            link_err.contains("symlink"),
            "unexpected stderr for symlink: {link_err}"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
