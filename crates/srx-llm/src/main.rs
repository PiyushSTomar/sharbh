#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-llm` CLI binary for catalog inspection, loopback probes, and supervised `serve` worker.

use srx_llm::{
    AccountHandle, BlobDigest, CacheRetention, CancelToken, EngineKind, FallbackLadder,
    GrammarConstraint, HyperLocalClient, LlmRequest, LlmTransport, LocalEndpointProbe,
    ModelCatalog, ModelIntent, OverrideModelCatalog, SpendLeaseLedger, StaticModelCatalog,
};
use srx_policy::{
    OrgQuorumTrustRoot, validate_org_quorum_trust_root, verify_pricing_rate_card_v1,
    verify_spend_lease_v1,
};
use srx_proto::{
    ContentDigest, EgressTier, IdempotencyKey, LlmStatusResponse, PricingRateCardV1, SessionId,
    SpendLeaseV1,
};
#[cfg(unix)]
use srx_proto::{LlmEngineMode, StandardProfile};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_help() {
    println!("srx-llm - Airgap-safe LLM router");
    println!();
    println!("USAGE:");
    println!(
        "  srx-llm catalog [--pricing-card <path> --pricing-roots <path> [--min-pricing-epoch <n>]] [--json]"
    );
    println!("  srx-llm probe [--json]");
    println!(
        "  srx-llm route [--intent <quick|standard|deep|verify|local-private|edit-predict>] [--egress <airgap|lan|internet>] [--author-family <family>] [--json]"
    );
    println!(
        "  srx-llm chat --host 127.0.0.1 --port <p> --model <m> --prompt <text> [--engine <llama-server|ollama|mlx-lm|lm-studio|vllm>] [--stream] [--json]"
    );
    println!("  srx-llm status [--worker-sock <path>] [--json]");
    println!(
        "  srx-llm fit <path> [--ctx <tokens>] [--budget-mib <mib>] [--bandwidth-gbs <gbs>] [--device <dev>] [--kv-quant <f16|q8_0|q4_0>] [--calibration-file <path>] [--json]"
    );
    println!(
        "  srx-llm recommend [--use-case <coding|edit-predict|general|reasoning>] [--ctx <tokens>] [--budget-mib <mib>] [--bandwidth-gbs <gbs>] [--kv-quant <f16|q8_0|q4_0>] [--idle] [--limit <n>] [--json]"
    );
    println!(
        "  srx-llm serve --worker-sock <path> --weight-cache-quota-gib <n> --engine <interop|local-infer> --standard-profile <local-only|hybrid> --egress-tier <airgap-local|lan-vpn-mesh|internet-relay> [--kv-quant <f16|q8_0|q4_0>] [--org-roots <path>] [--pricing-card <path> [--min-pricing-epoch <n>]] [--spend-lease <path>] [--cost-center <id>]"
    );
    println!(
        "  srx-llm serve-stage --gguf <path> --stage-index <n> --stage-count <n> --start-layer <n> --end-layer <n> --tensor-sock <path> [--group-size <n>] [--device <cpu|metal>] [--max-ctx <n>] [--kv-quant <f16|q8_0|q4_0>] [--ring]"
    );
    println!(
        "  srx-llm pipe-run --gguf <path> --stage-spec <start:end:sock>... (--tokens <t0,t1,...> | --prompt <text>) [--steps <n>] [--group-size <n>] [--device <cpu|metal>] [--max-ctx <n>] [--kv-quant <f16|q8_0|q4_0>] [--grammar <json-object|json-schema:<json>|lark:<rules>>] [--ring] [--ignore-eos] [--verify-full] [--json]"
    );
    println!("  srx-llm grammar-trace [--json]");
    println!(
        "  srx-llm pipe-plan --gguf <path> --node <name>:<budget_mib>[:<device>]... [--ctx <tokens>] [--kv-quant <f16|q8_0|q4_0>] [--group-size <n>] [--linear] [--egress <airgap-local|lan-vpn-mesh|internet-relay>] [--trust <personal-fleet|team-peer>] [--donor-profile <off|opportunistic|dedicated>] [--wireless] [--rtt-us <us>] [--bandwidth-mbps <mbps>] [--sock-dir <dir>] [--state-dir <dir>] [--json]"
    );
    println!(
        "  srx-llm serve-verify --gguf <path> --spec-sock <path> [--device <cpu|metal>] [--max-ctx <n>] [--kv-quant <f16|q8_0|q4_0>]"
    );
    println!(
        "  srx-llm spec-run --draft-gguf <path> --spec-sock <path>... (--tokens <t0,t1,...> | --prompt <text>) [--steps <n>] [--draft-len <n>] [--greedy] [--verify-gguf <path>] [--device <cpu|metal>] [--max-ctx <n>] [--kv-quant <f16|q8_0|q4_0>] [--ignore-eos] [--json]"
    );
    println!(
        "  srx-llm spec-plan --draft-gguf <path> --target-gguf <path> --verifier <name>[:<device>]... [--draft-device <cpu|metal>] [--ctx <tokens>] [--kv-quant <f16|q8_0|q4_0>] [--egress <airgap-local|lan-vpn-mesh|internet-relay>] [--rtt-ms <ms>] [--draft-tps <n>] [--target-local-tps <n>] [--verifier-batch-ms <ms>] [--draft-len <n>] [--acceptance-bps <bps>] [--max-rtt-ms <ms>] [--stochastic] [--sock-dir <dir>] [--state-dir <dir>] [--json]"
    );
    println!(
        "  srx-llm bench-pipe --model <path> [--worker-bin <path>] [--kv-quant <f16|q8_0|q4_0>]"
    );
    println!("  srx-llm --help");
    println!("  srx-llm --version");
}

fn parse_intent(raw: &str) -> Option<ModelIntent> {
    match raw.to_ascii_lowercase().as_str() {
        "quick" => Some(ModelIntent::Quick),
        "standard" => Some(ModelIntent::Standard),
        "deep" => Some(ModelIntent::Deep),
        "verify" => Some(ModelIntent::Verify),
        "local-private" | "local_private" | "local" => Some(ModelIntent::LocalPrivate),
        "edit-predict" | "edit_predict" => Some(ModelIntent::EditPredict),
        _ => None,
    }
}

fn parse_egress(raw: &str) -> Option<EgressTier> {
    match raw.to_ascii_lowercase().as_str() {
        "airgap" | "airgap-local" | "airgap_local" => Some(EgressTier::AirgapLocal),
        "lan" | "lan-only" | "lan_only" | "lan-vpn-mesh" | "lan_vpn_mesh" => {
            Some(EgressTier::LanVpnMesh)
        }
        "internet" | "public" | "internet-relay" | "internet_relay" => {
            Some(EgressTier::InternetRelay)
        }
        _ => None,
    }
}

#[cfg(unix)]
fn parse_engine_mode(raw: &str) -> Option<LlmEngineMode> {
    match raw.to_ascii_lowercase().as_str() {
        "interop" => Some(LlmEngineMode::Interop),
        "local-infer" | "local_infer" => Some(LlmEngineMode::LocalInfer),
        _ => None,
    }
}

#[cfg(unix)]
fn parse_standard_profile(raw: &str) -> Option<StandardProfile> {
    match raw.to_ascii_lowercase().as_str() {
        "local-only" | "local_only" => Some(StandardProfile::LocalOnly),
        "hybrid" => Some(StandardProfile::Hybrid),
        _ => None,
    }
}

fn parse_flag_val<'a>(args: &'a [String], flag: &str) -> Result<Option<&'a str>, String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            let Some(val) = args.get(i + 1) else {
                return Err(format!("missing value for {flag}"));
            };
            return Ok(Some(val.as_str()));
        }
        if let Some(val) = args[i].strip_prefix(&format!("{flag}=")) {
            return Ok(Some(val));
        }
        i += 1;
    }
    Ok(None)
}

#[cfg(unix)]
fn default_worker_sock() -> PathBuf {
    let state_dir = if let Some(xdg) = env::var_os("XDG_STATE_HOME").filter(|v| !v.is_empty()) {
        PathBuf::from(xdg).join("srx/daemon")
    } else if let Some(home) = env::var_os("HOME").filter(|v| !v.is_empty()) {
        PathBuf::from(home).join(".local/state/srx/daemon")
    } else {
        env::temp_dir().join("srx-daemon")
    };
    state_dir.join("worker.sock")
}

const fn is_unsafe_cli_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

fn reject_cli_control(raw: &str, flag: &str) -> Result<(), String> {
    if raw.chars().any(|c| c.is_control() || is_unsafe_cli_char(c)) {
        return Err(format!("control or bidi character rejected in {flag}"));
    }
    Ok(())
}

async fn run_chat(args: &[String]) -> Result<(), String> {
    let host = parse_flag_val(args, "--host")?.unwrap_or("127.0.0.1");
    reject_cli_control(host, "--host")?;
    let port_raw =
        parse_flag_val(args, "--port")?.ok_or_else(|| "missing required --port".to_owned())?;
    let port: u16 = port_raw
        .parse()
        .map_err(|_| format!("invalid --port '{port_raw}'"))?;
    let model = parse_flag_val(args, "--model")?
        .ok_or_else(|| "missing required --model".to_owned())?
        .to_owned();
    reject_cli_control(&model, "--model")?;
    let prompt = parse_flag_val(args, "--prompt")?
        .ok_or_else(|| "missing required --prompt".to_owned())?
        .to_owned();
    let engine_raw = parse_flag_val(args, "--engine")?.unwrap_or("llama-server");
    reject_cli_control(engine_raw, "--engine")?;
    let kind = EngineKind::parse_slug(engine_raw)
        .ok_or_else(|| format!("unknown --engine '{engine_raw}'"))?;
    let do_stream = args.iter().any(|a| a == "--stream");
    let as_json = args.iter().any(|a| a == "--json");

    let norm_host = if host.eq_ignore_ascii_case("localhost") {
        "127.0.0.1"
    } else {
        host
    };
    let base_url = if norm_host.contains(':') && !norm_host.starts_with('[') {
        format!("http://[{norm_host}]:{port}")
    } else {
        format!("http://{norm_host}:{port}")
    };
    let client = HyperLocalClient::new(base_url, kind, None, Some(model.clone()), None, 0)
        .map_err(|e| e.to_string())?;
    let messages_json = serde_json::json!([{ "role": "user", "content": prompt }]).to_string();
    let req = LlmRequest {
        session: SessionId([0u8; 16]),
        idempotency_key: IdempotencyKey([0u8; 16]),
        prefix_hash: BlobDigest(ContentDigest::compute(prompt.as_bytes())),
        model_id: model,
        intent: ModelIntent::Quick,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 1024,
        messages_json,
        declassification_receipt_b64: None,
        upstream_host: None,
        upstream_scheme: None,
        upstream_path: None,
        wire_protocol: None,
        trace_ctx: None,
    };
    let acct = AccountHandle("local".to_owned());

    if do_stream {
        let mut rx = client
            .stream(&acct, req, CancelToken::new())
            .await
            .map_err(|e| e.to_string())?;
        let mut full = String::new();
        let mut usage = None;
        while let Some(item) = rx.recv().await {
            let chunk = item.map_err(|e| e.to_string())?;
            if !as_json && !chunk.text_delta.is_empty() {
                print!("{}", chunk.text_delta);
            }
            if full.len().saturating_add(chunk.text_delta.len())
                > srx_llm::MAX_HTTP_RESPONSE_BYTES as usize
            {
                return Err("stream output exceeded 16 MiB cap".to_owned());
            }
            full.push_str(&chunk.text_delta);
            if chunk.usage.is_some() {
                usage = chunk.usage;
            }
        }
        if as_json {
            println!("{}", serde_json::json!({ "text": full, "usage": usage }));
        } else {
            println!();
        }
    } else {
        let (text, usage) = client
            .complete(&acct, req)
            .await
            .map_err(|e| e.to_string())?;
        if as_json {
            println!("{}", serde_json::json!({ "text": text, "usage": usage }));
        } else {
            println!("{text}");
        }
    }
    Ok(())
}

async fn run_status(args: &[String], as_json: bool) -> ExitCode {
    let local_infer = cfg!(feature = "local-infer");
    let local_infer_str = if local_infer { "on" } else { "off" };
    if !as_json {
        println!("srx-llm mode=interop local_infer={local_infer_str}");
        return ExitCode::SUCCESS;
    }

    #[cfg(unix)]
    {
        let sock = parse_flag_val(args, "--worker-sock")
            .ok()
            .flatten()
            .map(PathBuf::from)
            .unwrap_or_else(default_worker_sock);
        if sock.exists()
            && let Ok((client, _rx)) = srx_llm::SrxdWorkerClient::connect(&sock).await
            && let Ok(status) = client
                .call_json::<_, LlmStatusResponse>(
                    srx_proto::rpc_kind::CMD_LLM_STATUS,
                    &serde_json::json!({}),
                )
                .await
            && let Ok(json) = serde_json::to_string(&status)
        {
            println!("{json}");
            return ExitCode::SUCCESS;
        }
    }
    let _ = args;

    let offline = LlmStatusResponse {
        mode: "interop".to_owned(),
        local_infer,
        active_engine: None,
        resident_model_sha256: None,
        pressure_level: None,
        active_grants: 0,
        active_device: None,
        kv_backend: None,
        kv_quant: None,
        kv_cache_bytes: None,
    };
    println!(
        "{}",
        serde_json::to_string(&offline).unwrap_or_else(|_| "{}".to_owned())
    );
    ExitCode::SUCCESS
}

fn run_fit(args: &[String], as_json: bool) -> Result<(), String> {
    let mut path: Option<PathBuf> = None;
    let mut ctx_tokens: u32 = 8_192;
    let mut budget_mib_opt: Option<u32> = None;
    let mut bandwidth_gbs_opt: Option<f64> = None;
    let mut device: Option<String> = None;
    let mut calibration_file: Option<PathBuf> = None;
    let mut record_mode = false;
    let mut peak_rss_mib: Option<u32> = None;
    let mut decode_tps: Option<f64> = None;
    let mut ttft_ms: Option<f64> = None;
    let mut kv_quant = srx_llm::fit::KvQuantMode::F16;
    let mut kv_quant_explicit = false;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--json" => {
                i += 1;
            }
            "--record" => {
                record_mode = true;
                i += 1;
            }
            "--ctx" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --ctx".to_owned())?;
                ctx_tokens = raw
                    .parse::<u32>()
                    .map_err(|_| format!("invalid --ctx '{raw}'"))?;
                i += 2;
            }
            "--budget-mib" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --budget-mib".to_owned())?;
                budget_mib_opt = Some(
                    raw.parse::<u32>()
                        .map_err(|_| format!("invalid --budget-mib '{raw}'"))?,
                );
                i += 2;
            }
            "--bandwidth-gbs" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --bandwidth-gbs".to_owned())?;
                bandwidth_gbs_opt = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("invalid --bandwidth-gbs '{raw}'"))?,
                );
                i += 2;
            }
            "--device" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --device".to_owned())?;
                device = Some(raw.to_ascii_lowercase());
                i += 2;
            }
            "--calibration-file" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --calibration-file".to_owned())?;
                calibration_file = Some(PathBuf::from(raw));
                i += 2;
            }
            "--kv-quant" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --kv-quant".to_owned())?;
                kv_quant = srx_llm::fit::KvQuantMode::parse(raw).map_err(|e| e.to_string())?;
                kv_quant_explicit = true;
                i += 2;
            }
            "--peak-rss-mib" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --peak-rss-mib".to_owned())?;
                peak_rss_mib = Some(
                    raw.parse::<u32>()
                        .map_err(|_| format!("invalid --peak-rss-mib '{raw}'"))?,
                );
                i += 2;
            }
            "--decode-tps" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --decode-tps".to_owned())?;
                decode_tps = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("invalid --decode-tps '{raw}'"))?,
                );
                i += 2;
            }
            "--ttft-ms" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --ttft-ms".to_owned())?;
                ttft_ms = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("invalid --ttft-ms '{raw}'"))?,
                );
                i += 2;
            }
            other => {
                if let Some(v) = other.strip_prefix("--ctx=") {
                    ctx_tokens = v
                        .parse::<u32>()
                        .map_err(|_| format!("invalid --ctx '{v}'"))?;
                } else if let Some(v) = other.strip_prefix("--budget-mib=") {
                    budget_mib_opt = Some(
                        v.parse::<u32>()
                            .map_err(|_| format!("invalid --budget-mib '{v}'"))?,
                    );
                } else if let Some(v) = other.strip_prefix("--bandwidth-gbs=") {
                    bandwidth_gbs_opt = Some(
                        v.parse::<f64>()
                            .map_err(|_| format!("invalid --bandwidth-gbs '{v}'"))?,
                    );
                } else if let Some(v) = other.strip_prefix("--device=") {
                    device = Some(v.to_ascii_lowercase());
                } else if let Some(v) = other.strip_prefix("--calibration-file=") {
                    calibration_file = Some(PathBuf::from(v));
                } else if let Some(v) = other.strip_prefix("--kv-quant=") {
                    kv_quant = srx_llm::fit::KvQuantMode::parse(v).map_err(|e| e.to_string())?;
                    kv_quant_explicit = true;
                } else if let Some(v) = other.strip_prefix("--peak-rss-mib=") {
                    peak_rss_mib = Some(
                        v.parse::<u32>()
                            .map_err(|_| format!("invalid --peak-rss-mib '{v}'"))?,
                    );
                } else if let Some(v) = other.strip_prefix("--decode-tps=") {
                    decode_tps = Some(
                        v.parse::<f64>()
                            .map_err(|_| format!("invalid --decode-tps '{v}'"))?,
                    );
                } else if let Some(v) = other.strip_prefix("--ttft-ms=") {
                    ttft_ms = Some(
                        v.parse::<f64>()
                            .map_err(|_| format!("invalid --ttft-ms '{v}'"))?,
                    );
                } else if other.starts_with('-') {
                    return Err(format!("unknown flag '{other}'"));
                } else if path.is_none() {
                    path = Some(PathBuf::from(other));
                } else {
                    return Err(format!("unexpected positional argument '{other}'"));
                }
                i += 1;
            }
        }
    }
    let model_path = path.ok_or_else(|| "missing required GGUF <path>".to_owned())?;
    if ctx_tokens == 0 {
        return Err("--ctx must be greater than zero".to_owned());
    }
    if let Some(bw) = bandwidth_gbs_opt
        && (!bw.is_finite() || bw <= 0.0)
    {
        return Err("--bandwidth-gbs must be finite and greater than zero".to_owned());
    }
    if let Some(tps) = decode_tps
        && (!tps.is_finite() || tps <= 0.0)
    {
        return Err("--decode-tps must be finite and greater than zero".to_owned());
    }
    if let Some(ttft) = ttft_ms
        && (!ttft.is_finite() || ttft < 0.0)
    {
        return Err("--ttft-ms must be finite and non-negative".to_owned());
    }
    if let Some(ref dev) = device {
        reject_cli_control(dev, "--device")?;
    }
    if record_mode {
        let rss = peak_rss_mib
            .ok_or_else(|| "missing required --peak-rss-mib for --record".to_owned())?;
        let cal_path = calibration_file
            .or_else(srx_llm::fit::default_calibration_path)
            .ok_or_else(|| {
                "cannot resolve default calibration path; pass --calibration-file".to_owned()
            })?;
        let dev = device.as_deref().unwrap_or("cpu");
        let rec = srx_llm::fit::record_calibration_with_kv_quant(
            &cal_path,
            &model_path,
            dev,
            ctx_tokens,
            rss,
            decode_tps,
            ttft_ms,
            kv_quant_explicit.then_some(kv_quant.as_str()),
        )
        .map_err(|e| e.to_string())?;
        if as_json {
            let s = serde_json::to_string_pretty(&rec).map_err(|e| e.to_string())?;
            println!("{s}");
        } else {
            let kvq_suffix = rec
                .kv_quant
                .as_deref()
                .map_or_else(String::new, |q| format!(" kv_quant={q}"));
            println!(
                "recorded key={} device={} ctx={} peak_rss_mib={}{} path={}",
                rec.model_key,
                rec.device,
                rec.ctx_tokens,
                rec.observed_peak_rss_mib,
                kvq_suffix,
                cal_path.display()
            );
        }
        return Ok(());
    }

    let (budget_mib, bandwidth_gbs) = match (budget_mib_opt, bandwidth_gbs_opt) {
        (Some(b), Some(bw)) => (b, bw),
        (b_opt, bw_opt) => {
            let hw = srx_llm::fit::detect_hardware();
            (
                b_opt.unwrap_or(hw.active_build_budget_mib),
                bw_opt.unwrap_or(hw.bandwidth_gb_s),
            )
        }
    };

    let loaded_store = if let Some(ref cp) = calibration_file {
        Some(srx_llm::fit::CalibrationStore::load(cp).map_err(|e| e.to_string())?)
    } else {
        srx_llm::fit::default_calibration_path()
            .and_then(|cp| srx_llm::fit::CalibrationStore::load(&cp).ok())
    };
    let est = srx_llm::fit::predict_fit_calibrated_with_kv_quant(
        &model_path,
        ctx_tokens,
        budget_mib,
        bandwidth_gbs,
        device.as_deref(),
        kv_quant,
        loaded_store.as_ref(),
    )
    .map_err(|e| e.to_string())?;
    if as_json {
        let s = serde_json::to_string_pretty(&est).map_err(|e| e.to_string())?;
        println!("{s}");
    } else {
        let rec = est
            .recommended_max_ctx
            .map_or_else(|| "none".to_owned(), |v| v.to_string());
        let tps = est
            .estimated_tok_per_s
            .map_or_else(|| "n/a".to_owned(), |v| format!("{v:.2}"));
        let mut line = format!(
            "arch={} quant={} weights_mib={} kv_cache_mib={} overhead_mib={} total_mib={} budget_mib={} verdict={:?} recommended_max_ctx={rec} header_kv={} est_tps={tps}",
            est.architecture,
            est.quant_label,
            est.weights_mib,
            est.kv_cache_mib,
            est.overhead_mib,
            est.total_mib,
            est.budget_mib,
            est.verdict,
            est.used_header_kv_formula
        );
        if let Some(cal_rss) = est.calibrated_rss_mib {
            line.push_str(&format!(" cal_rss_mib={cal_rss}"));
        }
        if let Some(ref cal_dev) = est.calibrated_device {
            line.push_str(&format!(" cal_device={cal_dev}"));
        }
        if let Some(ref kvq) = est.kv_quant {
            line.push_str(&format!(" kv_quant={kvq}"));
        }
        println!("{line}");
    }
    Ok(())
}

fn run_recommend(args: &[String], as_json: bool) -> Result<(), String> {
    let mut use_case = srx_llm::fit::UseCase::Coding;
    let mut ctx_override: Option<u32> = None;
    let mut budget_override: Option<u32> = None;
    let mut bandwidth_override: Option<f64> = None;
    let mut idle = false;
    let mut limit: usize = 5;
    let mut kv_quant = srx_llm::fit::KvQuantMode::F16;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--json" => {
                i += 1;
            }
            "--idle" => {
                idle = true;
                i += 1;
            }
            "--use-case" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --use-case".to_owned())?;
                use_case = srx_llm::fit::UseCase::parse(raw).map_err(|e| e.to_string())?;
                i += 2;
            }
            "--ctx" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --ctx".to_owned())?;
                ctx_override = Some(
                    raw.parse::<u32>()
                        .map_err(|_| format!("invalid --ctx '{raw}'"))?,
                );
                i += 2;
            }
            "--budget-mib" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --budget-mib".to_owned())?;
                budget_override = Some(
                    raw.parse::<u32>()
                        .map_err(|_| format!("invalid --budget-mib '{raw}'"))?,
                );
                i += 2;
            }
            "--bandwidth-gbs" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --bandwidth-gbs".to_owned())?;
                bandwidth_override = Some(
                    raw.parse::<f64>()
                        .map_err(|_| format!("invalid --bandwidth-gbs '{raw}'"))?,
                );
                i += 2;
            }
            "--limit" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --limit".to_owned())?;
                limit = raw
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --limit '{raw}'"))?;
                i += 2;
            }
            "--kv-quant" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --kv-quant".to_owned())?;
                kv_quant = srx_llm::fit::KvQuantMode::parse(raw).map_err(|e| e.to_string())?;
                i += 2;
            }
            other => {
                if let Some(v) = other.strip_prefix("--use-case=") {
                    use_case = srx_llm::fit::UseCase::parse(v).map_err(|e| e.to_string())?;
                } else if let Some(v) = other.strip_prefix("--ctx=") {
                    ctx_override = Some(
                        v.parse::<u32>()
                            .map_err(|_| format!("invalid --ctx '{v}'"))?,
                    );
                } else if let Some(v) = other.strip_prefix("--budget-mib=") {
                    budget_override = Some(
                        v.parse::<u32>()
                            .map_err(|_| format!("invalid --budget-mib '{v}'"))?,
                    );
                } else if let Some(v) = other.strip_prefix("--bandwidth-gbs=") {
                    bandwidth_override = Some(
                        v.parse::<f64>()
                            .map_err(|_| format!("invalid --bandwidth-gbs '{v}'"))?,
                    );
                } else if let Some(v) = other.strip_prefix("--limit=") {
                    limit = v
                        .parse::<usize>()
                        .map_err(|_| format!("invalid --limit '{v}'"))?;
                } else if let Some(v) = other.strip_prefix("--kv-quant=") {
                    kv_quant = srx_llm::fit::KvQuantMode::parse(v).map_err(|e| e.to_string())?;
                } else {
                    return Err(format!("unknown flag '{other}'"));
                }
                i += 1;
            }
        }
    }

    if ctx_override == Some(0) {
        return Err("--ctx must be greater than zero".to_owned());
    }
    if let Some(bw) = bandwidth_override
        && (!bw.is_finite() || bw <= 0.0)
    {
        return Err("--bandwidth-gbs must be finite and greater than zero".to_owned());
    }
    let mut hw = srx_llm::fit::detect_hardware();
    if let Some(bw) = bandwidth_override {
        hw.bandwidth_gb_s = bw;
    }
    let ctx_tokens = ctx_override.unwrap_or_else(|| use_case.default_ctx());
    let budget_mib = budget_override.unwrap_or(if idle {
        hw.idle_budget_mib
    } else {
        hw.active_build_budget_mib
    });
    let recs = srx_llm::fit::recommend_models_with_kv_quant(
        &hw,
        use_case,
        ctx_tokens,
        budget_override,
        idle,
        limit,
        kv_quant,
    );
    if as_json {
        let payload = serde_json::json!({
            "hardware": hw,
            "use_case": use_case.as_str(),
            "budget_mib": budget_mib,
            "ctx_tokens": ctx_tokens,
            "kv_quant": kv_quant.as_str(),
            "recommendations": recs,
        });
        let s = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
        println!("{s}");
    } else {
        let kvq_suffix = if kv_quant != srx_llm::fit::KvQuantMode::F16 {
            format!(" kv_quant={}", kv_quant.as_str())
        } else {
            String::new()
        };
        println!(
            "hardware={} accelerator={:?} ram_mib={} bw_gbs={:.1} budget_mib={} use_case={} ctx={}{}",
            hw.chip_name,
            hw.accelerator,
            hw.total_ram_mib,
            hw.bandwidth_gb_s,
            budget_mib,
            use_case.as_str(),
            ctx_tokens,
            kvq_suffix
        );
        for (idx, r) in recs.iter().enumerate() {
            println!(
                "#{:<2} {:<30} {:<6} total={:>5}MiB/{:>5}MiB {:>6.1}tok/s score={:>3} (fit={} spd={} qlt={} ctx={}) {:?}",
                idx + 1,
                r.model_id,
                r.selected_quant,
                r.total_mib,
                r.budget_mib,
                r.estimated_tok_per_s,
                r.score.total,
                r.score.memory_fit,
                r.score.speed,
                r.score.quality,
                r.score.context,
                r.verdict,
            );
        }
    }
    Ok(())
}

const MAX_BENCH_RSS_FILE_BYTES: u64 = 64 * 1024;
static NEXT_RSS_TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn create_private_bench_rss_file() -> Option<PathBuf> {
    use std::sync::atomic::Ordering;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = NEXT_RSS_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "srx-bench-pipe-rss-{}-{nanos}-{seq}.txt",
        std::process::id()
    ));
    #[cfg(unix)]
    {
        use rustix::fs::{Mode, OFlags, openat};
        let fd = openat(
            rustix::fs::CWD,
            &path,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::RUSR | Mode::WUSR,
        )
        .ok()?;
        drop(fd);
    }
    #[cfg(not(unix))]
    {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .ok()?;
        drop(file);
    }
    Some(path)
}

fn read_temp_file_bounded_nofollow(path: &std::path::Path, max_bytes: u64) -> Option<String> {
    use std::io::Read;
    let pre = std::fs::symlink_metadata(path).ok()?;
    if pre.file_type().is_symlink() || !pre.file_type().is_file() || pre.len() > max_bytes {
        return None;
    }
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, openat};
        let fd = openat(
            rustix::fs::CWD,
            path,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )
        .ok()?;
        std::fs::File::from(fd)
    };
    #[cfg(not(unix))]
    let file = std::fs::File::open(path).ok()?;
    let post = file.metadata().ok()?;
    if !post.file_type().is_file() || post.len() > max_bytes {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (pre.dev(), pre.ino()) != (post.dev(), post.ino()) {
            return None;
        }
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .ok()?;
    if buf.len() as u64 > max_bytes {
        return None;
    }
    String::from_utf8(buf).ok()
}

fn run_bench_pipe(args: &[String]) -> Result<(), String> {
    use srx_llm::{LeaseRevoke, LlmError, WorkerInferReq, WorkerPipeClient};
    use std::io::{BufRead, Write};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let model_path = parse_flag_val(args, "--model")?
        .ok_or_else(|| "missing required --model".to_owned())?
        .to_owned();
    let worker_bin = parse_flag_val(args, "--worker-bin")?
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/local-infer/debug/srx-llm-local"));
    let calibration_file = parse_flag_val(args, "--calibration-file")?.map(PathBuf::from);
    let ctx_tokens: u32 = match parse_flag_val(args, "--ctx")? {
        Some(raw) => raw
            .parse::<u32>()
            .map_err(|_| format!("invalid --ctx '{raw}'"))?,
        None => 8_192,
    };
    let explicit_device = parse_flag_val(args, "--device")?.map(|s| s.to_ascii_lowercase());
    let explicit_kv_quant = match parse_flag_val(args, "--kv-quant")? {
        Some(raw) => Some(srx_llm::fit::KvQuantMode::parse(raw).map_err(|e| e.to_string())?),
        None => None,
    };

    let handle = std::thread::spawn(move || -> Result<(), String> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        rt.block_on(async move {
            struct TempFileGuard(Option<PathBuf>);
            impl Drop for TempFileGuard {
                fn drop(&mut self) {
                    if let Some(p) = self.0.take() {
                        let _ = std::fs::remove_file(p);
                    }
                }
            }

            let time_file = if cfg!(target_os = "macos")
                && std::path::Path::new("/usr/bin/time").is_file()
            {
                create_private_bench_rss_file()
            } else {
                None
            };
            let mut time_guard = TempFileGuard(time_file.clone());

            let mut cmd = if let Some(ref tf) = time_file {
                let mut c = Command::new("/usr/bin/time");
                c.arg("-l").arg("-o").arg(tf).arg(&worker_bin);
                c
            } else {
                Command::new(&worker_bin)
            };
            if let Some(kvq) = explicit_kv_quant {
                cmd.arg("--kv-quant").arg(kvq.as_str());
            }
            #[cfg(target_os = "macos")]
            if std::env::var_os("CANDLE_METAL_COMPUTE_PER_BUFFER").is_none() {
                cmd.env("CANDLE_METAL_COMPUTE_PER_BUFFER", "512");
            }
            let mut child = cmd
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
                .map_err(|e| format!("spawn {}: {e}", worker_bin.display()))?;
            let child_pid = child.id();
            let mut child_stdin = child
                .stdin
                .take()
                .ok_or_else(|| "missing child stdin".to_owned())?;
            let mut child_stdout = child
                .stdout
                .take()
                .ok_or_else(|| "missing child stdout".to_owned())?;

            let (to_worker_async, mut to_worker_pump) = tokio::io::duplex(512 * 1024);
            let (mut from_worker_pump, from_worker_async) = tokio::io::duplex(512 * 1024);
            let stdin_pump = tokio::spawn(async move {
                use tokio::io::AsyncReadExt;
                let mut buf = vec![0u8; 64 * 1024];
                while let Ok(n) = to_worker_pump.read(&mut buf).await {
                    if n == 0 {
                        break;
                    }
                    if std::io::Write::write_all(&mut child_stdin, &buf[..n]).is_err()
                        || std::io::Write::flush(&mut child_stdin).is_err()
                    {
                        break;
                    }
                }
                drop(child_stdin);
            });
            let (out_tx, mut out_rx) = tokio::sync::mpsc::channel::<Vec<u8>>(64);
            let stdout_reader = std::thread::spawn(move || {
                let mut buf = vec![0u8; 64 * 1024];
                loop {
                    match std::io::Read::read(&mut child_stdout, &mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            if out_tx.blocking_send(buf[..n].to_vec()).is_err() {
                                break;
                            }
                        }
                    }
                }
            });
            let stdout_pump = tokio::spawn(async move {
                use tokio::io::AsyncWriteExt;
                while let Some(chunk) = out_rx.recv().await {
                    if from_worker_pump.write_all(&chunk).await.is_err() {
                        break;
                    }
                }
            });

            let client = WorkerPipeClient::new(from_worker_async, to_worker_async);
            let stdin_io = std::io::stdin();
            let mut stdout_io = std::io::stdout();
            let mut saw_quit = false;
            let mut ttft_samples: Vec<f64> = Vec::new();
            let mut tps_samples: Vec<f64> = Vec::new();
            let mut observed_device: Option<String> = None;
            let mut observed_kv_quant: Option<String> = None;
            let mut peak_kv_cache_bytes: Option<u64> = None;
            for line_res in stdin_io.lock().lines() {
                let line = line_res.map_err(|e| e.to_string())?;
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let val: serde_json::Value =
                    serde_json::from_str(trimmed).map_err(|e| format!("bad json op: {e}"))?;
                let op = val.get("op").and_then(|v| v.as_str()).unwrap_or("");
                let reply = match op {
                    "load" => match client.load(model_path.clone()).await {
                        Ok(ok) => {
                            let (_, kv_q, kv_b) = client.last_kv_telemetry();
                            if let Some(q) = kv_q {
                                observed_kv_quant = Some(q);
                            }
                            if let Some(b) = kv_b {
                                peak_kv_cache_bytes =
                                    Some(peak_kv_cache_bytes.map_or(b, |prev| prev.max(b)));
                            }
                            serde_json::json!({
                                "id": 0, "ok": ok, "ttft_ms": null, "decode_tok_per_s": null,
                                "cancel_ms": null, "soft_unload_ms": null, "text": null, "error": null
                            })
                        }
                        Err(e) => serde_json::json!({
                            "id": 0, "ok": false, "ttft_ms": null, "decode_tok_per_s": null,
                            "cancel_ms": null, "soft_unload_ms": null, "text": null, "error": e.to_string()
                        }),
                    },
                    "soft_unload" => {
                        let t0 = Instant::now();
                        match client
                            .lease_revoke(LeaseRevoke {
                                grant_id: [0u8; 16],
                                grace_ms: 2_000,
                            })
                            .await
                        {
                            Ok(ack) => serde_json::json!({
                                "id": 0, "ok": ack.released, "ttft_ms": null, "decode_tok_per_s": null,
                                "cancel_ms": null, "soft_unload_ms": t0.elapsed().as_secs_f64() * 1_000.0,
                                "text": null, "error": null
                            }),
                            Err(e) => serde_json::json!({
                                "id": 0, "ok": false, "ttft_ms": null, "decode_tok_per_s": null,
                                "cancel_ms": null, "soft_unload_ms": null, "text": null, "error": e.to_string()
                            }),
                        }
                    }
                    "infer" => {
                        let id = val.get("id").and_then(|v| v.as_u64()).unwrap_or(1);
                        let prompt = val
                            .get("prompt")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_owned();
                        let max_tokens = val
                            .get("max_tokens")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(256)
                            .min(u32::MAX as u64) as u32;
                        let intent = val
                            .get("intent")
                            .and_then(|v| v.as_str())
                            .and_then(parse_intent)
                            .unwrap_or(ModelIntent::Quick);
                        let model_label = val
                            .get("model_label")
                            .and_then(|v| v.as_str())
                            .unwrap_or("local")
                            .to_owned();
                        let grammar = match val.get("grammar_json").and_then(|v| v.as_str()) {
                            Some(s) if !s.is_empty() => GrammarConstraint::JsonSchema(s.to_owned()),
                            _ => GrammarConstraint::None,
                        };
                        let cache_retention = match val
                            .get("cache_retention")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_ascii_lowercase())
                            .as_deref()
                        {
                            Some("none") => CacheRetention::None,
                            _ => CacheRetention::Default,
                        };
                        let cancel_after_ms = val.get("cancel_after_ms").and_then(|v| v.as_u64());
                        let t0 = Instant::now();
                        let infer_res = client
                            .infer_stream(WorkerInferReq {
                                req_id: id,
                                model_label,
                                prompt,
                                max_tokens,
                                grammar,
                                intent,
                                cache_retention,
                                trace_ctx: None,
                            })
                            .await;
                        match infer_res {
                            Ok((rid, mut rx)) => {
                                let cancel_issued: std::sync::Arc<
                                    std::sync::Mutex<Option<Instant>>,
                                > = std::sync::Arc::new(std::sync::Mutex::new(None));
                                if let Some(delay) = cancel_after_ms {
                                    let c = client.clone();
                                    let issued = std::sync::Arc::clone(&cancel_issued);
                                    tokio::spawn(async move {
                                        tokio::time::sleep(Duration::from_millis(delay)).await;
                                        if let Ok(mut g) = issued.lock() {
                                            *g = Some(Instant::now());
                                        }
                                        let _ = c.cancel(rid).await;
                                    });
                                }
                                let mut ttft_ms: Option<f64> = None;
                                let mut text = String::new();
                                let mut chunks = 0u64;
                                let mut input_tokens: Option<u32> = None;
                                let mut cached_input_tokens: Option<u32> = None;
                                let mut output_tokens: Option<u32> = None;
                                let mut err_msg: Option<String> = None;
                                let mut cancel_ms: Option<f64> = None;
                                while let Some(item) = rx.recv().await {
                                    match item {
                                        Ok(ch) => {
                                            if ttft_ms.is_none() {
                                                ttft_ms = Some(t0.elapsed().as_secs_f64() * 1_000.0);
                                            }
                                            chunks = chunks.saturating_add(1);
                                            text.push_str(&ch.text_delta);
                                            if let Some(u) = ch.usage.as_ref() {
                                                input_tokens = Some(u.input_tokens);
                                                cached_input_tokens = Some(u.cached_input_tokens);
                                                output_tokens = Some(u.output_tokens);
                                            }
                                            if ch.done {
                                                break;
                                            }
                                        }
                                        Err(LlmError::StreamCancelled) => {
                                            let issued_at = cancel_issued
                                                .lock()
                                                .ok()
                                                .and_then(|g| *g);
                                            cancel_ms = Some(
                                                issued_at
                                                    .unwrap_or(t0)
                                                    .elapsed()
                                                    .as_secs_f64()
                                                    * 1_000.0,
                                            );
                                            break;
                                        }
                                        Err(e) => {
                                            err_msg = Some(e.to_string());
                                            break;
                                        }
                                    }
                                }
                                let ttft_s = ttft_ms.unwrap_or(0.0) / 1_000.0;
                                let total_s = t0.elapsed().as_secs_f64().max(0.001);
                                let tok_count = f64::from(output_tokens.unwrap_or_else(|| {
                                    u32::try_from(chunks).unwrap_or(u32::MAX)
                                }));
                                let decode_s = if tok_count > 1.0 && total_s > ttft_s + 0.0005 {
                                    total_s - ttft_s
                                } else {
                                    total_s
                                };
                                let decode_tps = tok_count / decode_s.max(0.001);
                                if err_msg.is_none() && cancel_ms.is_none() {
                                    if let Some(t) = ttft_ms {
                                        ttft_samples.push(t);
                                    }
                                    if tok_count > 0.0 && decode_tps.is_finite() {
                                        tps_samples.push(decode_tps);
                                    }
                                }
                                if observed_device.is_none() {
                                    observed_device = client.last_device();
                                }
                                let (_, kv_q, kv_b) = client.last_kv_telemetry();
                                if let Some(q) = kv_q {
                                    observed_kv_quant = Some(q);
                                }
                                if let Some(b) = kv_b {
                                    peak_kv_cache_bytes =
                                        Some(peak_kv_cache_bytes.map_or(b, |prev| prev.max(b)));
                                }
                                serde_json::json!({
                                    "id": id,
                                    "ok": err_msg.is_none(),
                                    "ttft_ms": ttft_ms,
                                    "decode_tok_per_s": decode_tps,
                                    "cancel_ms": cancel_ms,
                                    "soft_unload_ms": null,
                                    "input_tokens": input_tokens,
                                    "cached_input_tokens": cached_input_tokens,
                                    "kv_cache_bytes": kv_b,
                                    "text": text,
                                    "error": err_msg,
                                })
                            }
                            Err(e) => serde_json::json!({
                                "id": id, "ok": false, "ttft_ms": null, "decode_tok_per_s": null,
                                "cancel_ms": null, "soft_unload_ms": null, "text": null, "error": e.to_string()
                            }),
                        }
                    }
                    "quit" => {
                        saw_quit = true;
                        break;
                    }
                    other => serde_json::json!({
                        "id": 0, "ok": false, "ttft_ms": null, "decode_tok_per_s": null,
                        "cancel_ms": null, "soft_unload_ms": null, "text": null,
                        "error": format!("unknown op '{other}'")
                    }),
                };
                writeln!(stdout_io, "{reply}").map_err(|e| e.to_string())?;
                stdout_io.flush().map_err(|e| e.to_string())?;
            }

            let linux_rss_mib: Option<f64> = if cfg!(target_os = "linux") {
                std::fs::read_to_string(format!("/proc/{child_pid}/status"))
                    .ok()
                    .and_then(|s| parse_proc_vmhwm_mib(&s))
            } else {
                None
            };
            if observed_device.is_none() {
                observed_device = client.last_device();
            }
            let (_, last_kv_q, last_kv_b) = client.last_kv_telemetry();
            if observed_kv_quant.is_none() {
                observed_kv_quant = last_kv_q;
            }
            if let Some(b) = last_kv_b {
                peak_kv_cache_bytes = Some(peak_kv_cache_bytes.map_or(b, |prev| prev.max(b)));
            }
            let kv_cache_mib: Option<f64> =
                peak_kv_cache_bytes.map(|b| (b as f64) / (1024.0 * 1024.0));
            drop(client);
            let _ = stdin_pump.await;
            let _ = child.wait();
            let _ = stdout_reader.join();
            let _ = stdout_pump.await;

            let macos_time_text: Option<String> = time_guard.0.take().and_then(|p| {
                let txt = read_temp_file_bounded_nofollow(&p, MAX_BENCH_RSS_FILE_BYTES);
                let _ = std::fs::remove_file(&p);
                txt
            });
            let macos_rss_mib = macos_time_text.as_deref().and_then(parse_macos_peak_rss_mib);
            let peak_footprint_mib = macos_time_text.as_deref().and_then(parse_macos_peak_footprint_mib);
            let peak_rss_mib = macos_rss_mib.or(linux_rss_mib);

            if saw_quit {
                if let (Some(cal_path), Some(rss)) = (calibration_file.as_ref(), peak_rss_mib)
                    && rss.is_finite()
                    && rss > 0.0
                {
                    let dev = explicit_device
                        .as_deref()
                        .or(observed_device.as_deref())
                        .unwrap_or("cpu");
                    let med_tps = median_f64(&mut tps_samples);
                    let med_ttft = median_f64(&mut ttft_samples);
                    let rss_mib = rss.ceil().clamp(1.0, u32::MAX as f64) as u32;
                    if let Err(e) = srx_llm::fit::record_calibration_with_kv_quant(
                        cal_path,
                        std::path::Path::new(&model_path),
                        dev,
                        ctx_tokens,
                        rss_mib,
                        med_tps,
                        med_ttft,
                        observed_kv_quant.as_deref(),
                    ) {
                        eprintln!("WARN: failed to record calibration: {e}");
                    }
                }
                let reply = serde_json::json!({
                    "id": 0, "ok": true, "ttft_ms": null, "decode_tok_per_s": null,
                    "cancel_ms": null, "soft_unload_ms": null, "peak_rss_mib": peak_rss_mib,
                    "peak_footprint_mib": peak_footprint_mib,
                    "kv_quant": observed_kv_quant, "kv_cache_mib": kv_cache_mib,
                    "text": null, "error": null
                });
                let _ = writeln!(stdout_io, "{reply}");
                let _ = stdout_io.flush();
            }
            Ok(())
        })
    });
    handle
        .join()
        .map_err(|_| "bench-pipe thread panicked".to_owned())?
}

fn median_f64(values: &mut [f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        Some(values[mid])
    } else {
        Some((values[mid - 1] + values[mid]) / 2.0)
    }
}

/// Parses `peak memory footprint` (bytes) from macOS `/usr/bin/time -l` output, in MiB.
fn parse_macos_peak_footprint_mib(text: &str) -> Option<f64> {
    text.lines()
        .find(|l| l.to_ascii_lowercase().contains("peak memory footprint"))
        .and_then(|l| l.split_whitespace().next())
        .and_then(|s| s.parse::<u64>().ok())
        .map(|bytes| bytes as f64 / 1_048_576.0)
}

fn parse_macos_peak_rss_mib(text: &str) -> Option<f64> {
    for line in text.lines() {
        if line
            .to_ascii_lowercase()
            .contains("maximum resident set size")
        {
            let bytes = line
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<u64>().ok())?;
            return Some(bytes as f64 / 1_048_576.0);
        }
    }
    None
}

fn parse_proc_vmhwm_mib(text: &str) -> Option<f64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let kib = rest.split_whitespace().next()?.parse::<u64>().ok()?;
            return Some(kib as f64 / 1_024.0);
        }
    }
    None
}

#[cfg(unix)]
mod serve_impl {
    use super::*;
    use async_trait::async_trait;
    use sha2::{Digest, Sha256};
    use srx_llm::{
        AmberBackpressureController, AuthKind, LeaseRevoke, LeaseRevokeAck, LlmError, PoolSyncSink,
        PoolSyncUpdate, QuotaPolicy, QuotaTracker, QuotaWindowKind, RateLimitHeaders,
        RouteDecision, RouterState, RuntimeClass, SrxdWorkerClient, StickyCredentialPool,
        TokenRefresher, TrustRing, WeightCasStore, WorkerFrame, WorkerInferReq,
        default_weights_dir, encode_req_id, estimate_model_mib, extract_req_id, extract_trace_ctx,
        parse_limit_kind, quota_key, select_route, verify_model,
    };
    use srx_proto::rpc_kind::{
        CMD_AUDIT_ENVELOPE, CMD_LEASE_RELEASE, CMD_LEASE_REQUEST, CMD_LLM_CANCEL,
        CMD_LLM_DOCTOR_LOCAL, CMD_LLM_INFER, CMD_LLM_MODEL_IMPORT, CMD_LLM_POOL_HYDRATE,
        CMD_LLM_POOL_SYNC, CMD_LLM_REGISTER, CMD_LLM_RESET_QUARANTINE, CMD_LLM_ROLLBACK,
        CMD_LLM_ROUTE_EXPLAIN, CMD_LLM_STATUS, CMD_PRESSURE_UPDATE, CMD_SUP_SPAWN_LLAMA,
        CMD_SUP_SPAWN_LOCAL, CMD_SUP_STOP_WORKER, CMD_SUP_VERIFY_PORT, CMD_WORKER_CANCEL,
        CMD_WORKER_HEADROOM, CMD_WORKER_LEASE_REVOKE, CMD_WORKER_LOAD,
    };
    use srx_proto::{
        ComputeReceiptDto, DoctorLocalResponse, ErrorPayload, FrameFlags, LlmInferChunk,
        LlmInferRequest, LlmPoolHydrateResp, ModelImportRequest, PressureLevel, ProtoVersion,
        ResetQuarantineRequest, ResourceGrantDto, ResourceRequestDto, RollbackRequest,
        RouteExplainRequest, RouteExplainResponse, RpcEnvelope, SpawnLlamaResp, StreamChunk,
        WORKER_ID_LLAMA_SERVER_BYTES, WORKER_ID_LLM_LOCAL_BYTES,
    };
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    struct NoopRefresher;

    #[async_trait]
    impl TokenRefresher for NoopRefresher {
        async fn refresh(&self, _account: &AccountHandle) -> Result<(), LlmError> {
            Err(LlmError::PermissionDenied { status: 401 })
        }
    }

    struct DaemonPoolSync {
        client: SrxdWorkerClient,
    }

    impl PoolSyncSink for DaemonPoolSync {
        fn sync_account(&self, row: PoolSyncUpdate) {
            let client = self.client.clone();
            let payload = serde_json::json!({
                "account_id": row.account_id,
                "account_fp": row.account_fp,
                "provider": row.provider,
                "handle_label": row.handle_label,
                "auth_kind": row.auth_kind_wire(),
                "status": row.status_wire(),
                "reason_code": row.reason_code,
                "consecutive_faults": row.consecutive_faults,
                "retry_wall_ms": row.retry_wall_ms,
                "cooldown_until_ns": row.cooldown_until_ns(),
                "weight": row.weight,
            });
            tokio::spawn(async move {
                let _: Result<serde_json::Value, _> =
                    client.call_json(CMD_LLM_POOL_SYNC, &payload).await;
            });
        }
    }

    enum SupervisedTransport {
        Http(Box<HyperLocalClient>),
        LocalPipe,
    }

    #[derive(Clone)]
    struct ResidentWorker {
        worker_id: [u8; 16],
        model_sha256: String,
        grant_id: [u8; 16],
        expires_ns: i64,
        endpoint_url: Option<String>,
        uds_path: Option<PathBuf>,
        api_key: Option<String>,
    }

    const MAX_INBOUND_CONCURRENCY: usize = 32;
    const MAX_ACTIVE_CANCELS: usize = 256;
    const MAX_RECEIPT_BUF: usize = 512;
    const MAX_INFER_PROMPT_BYTES: usize = 4 * 1024 * 1024;
    const LOCAL_CRASH_BREAKER_THRESHOLD: u32 = 2;
    const LOCAL_CRASH_BREAKER_WINDOW_NS: i64 = 60_000_000_000;

    #[derive(Debug, Default)]
    struct LocalCrashBreaker {
        consecutive_crashes: u32,
        window_start_ns: i64,
    }

    impl LocalCrashBreaker {
        fn record_crash(&mut self, now_ns: i64) -> bool {
            if self.consecutive_crashes == 0
                || now_ns.saturating_sub(self.window_start_ns) > LOCAL_CRASH_BREAKER_WINDOW_NS
            {
                self.consecutive_crashes = 1;
                self.window_start_ns = now_ns;
            } else {
                self.consecutive_crashes = self.consecutive_crashes.saturating_add(1);
            }
            self.consecutive_crashes >= LOCAL_CRASH_BREAKER_THRESHOLD
        }

        fn reset(&mut self) -> bool {
            let had_state = self.consecutive_crashes > 0 || self.window_start_ns != 0;
            self.consecutive_crashes = 0;
            self.window_start_ns = 0;
            had_state
        }
    }

    fn supervised_engine_slug(
        resident_worker_id: Option<[u8; 16]>,
        engine_mode: LlmEngineMode,
    ) -> &'static str {
        if resident_worker_id == Some(WORKER_ID_LLM_LOCAL_BYTES) {
            "srx-llm-local"
        } else if resident_worker_id == Some(WORKER_ID_LLAMA_SERVER_BYTES) {
            "llama-server"
        } else if engine_mode == LlmEngineMode::LocalInfer {
            "srx-llm-local"
        } else {
            "llama-server"
        }
    }

    const fn is_foreground_intent(intent: ModelIntent) -> bool {
        matches!(
            intent,
            ModelIntent::Quick
                | ModelIntent::Standard
                | ModelIntent::LocalPrivate
                | ModelIntent::Verify
        )
    }

    fn remove_matching_cancel(
        map: &Mutex<HashMap<u64, CancelToken>>,
        req_id: u64,
        cancel: &CancelToken,
    ) {
        if let Ok(mut m) = map.lock()
            && m.get(&req_id)
                .is_some_and(|tok| Arc::ptr_eq(tok.notify_handle(), cancel.notify_handle()))
        {
            m.remove(&req_id);
        }
    }

    fn cancel_all_foreground(
        fg_cancels: &Mutex<HashMap<u64, CancelToken>>,
        router: &Mutex<RouterState>,
    ) -> usize {
        let drained: Vec<CancelToken> = fg_cancels
            .lock()
            .ok()
            .map(|mut m| m.drain().map(|(_, tok)| tok).collect())
            .unwrap_or_default();
        let count = drained.len();
        for tok in drained {
            tok.cancel();
        }
        if let Ok(mut r) = router.lock() {
            r.cancel_foreground();
        }
        count
    }

    struct ActiveCancelGuard {
        state: Arc<ServeState>,
        req_id: u64,
        cancel: CancelToken,
    }

    impl Drop for ActiveCancelGuard {
        fn drop(&mut self) {
            remove_matching_cancel(&self.state.active_cancels, self.req_id, &self.cancel);
            remove_matching_cancel(&self.state.fg_cancels, self.req_id, &self.cancel);
        }
    }

    struct KvStatusSnapshot {
        kv_backend: Option<String>,
        kv_quant: Option<String>,
        kv_cache_bytes: Option<u64>,
    }

    const fn infer_error_code(err: &LlmError) -> &'static str {
        match err {
            LlmError::StreamCancelled => "stream_cancelled",
            LlmError::RouteAttestationInvalid { .. } => "route_attestation_invalid",
            LlmError::QuotaWindowExhausted { .. } => "quota_window_exhausted",
            LlmError::RateLimited { .. } => "rate_limited",
            LlmError::BillingExhausted => "billing_exhausted",
            LlmError::PermissionDenied { .. } => "permission_denied",
            LlmError::AirgapBlocked => "airgap_blocked",
            LlmError::DynamicAggregatorSuffixBlocked { .. } => "dynamic_aggregator_blocked",
            LlmError::AvailabilityHold { .. } => "availability_hold",
            _ => "llm_unavailable",
        }
    }

    struct ServeState {
        client: SrxdWorkerClient,
        cas: WeightCasStore,
        pool: Arc<StickyCredentialPool>,
        quota: Arc<QuotaTracker>,
        backpressure: Arc<AmberBackpressureController>,
        engine_mode: Mutex<LlmEngineMode>,
        standard_profile: StandardProfile,
        egress_ceiling: EgressTier,
        kv_quant: srx_llm::fit::KvQuantMode,
        boot_nonce: [u8; 16],
        router: Mutex<RouterState>,
        resident: tokio::sync::Mutex<Option<ResidentWorker>>,
        active_cancels: Mutex<HashMap<u64, CancelToken>>,
        fg_cancels: Mutex<HashMap<u64, CancelToken>>,
        active_grants: Mutex<HashMap<[u8; 16], [u8; 16]>>,
        last_pressure: Mutex<Option<PressureLevel>>,
        active_device: Mutex<Option<String>>,
        kv_telemetry: Mutex<KvStatusSnapshot>,
        local_crash_breaker: Mutex<LocalCrashBreaker>,
        receipt_buf: Mutex<Vec<ComputeReceiptDto>>,
        pricing_rev_sha256: Option<String>,
        spend_lease: Option<Arc<SpendLeaseLedger>>,
        cost_center: Option<String>,
    }

    #[derive(Default)]
    struct ReceiptFinOpsCtx<'a> {
        model_id: Option<&'a str>,
        cost_center: Option<&'a str>,
        pricing_rev: Option<&'a str>,
        spend_lease_id: Option<&'a str>,
        trace_ctx: Option<[u8; 24]>,
        spend_lease_halts: u64,
        is_local_offload: bool,
    }

    fn clear_worker_telemetry(state: &ServeState) {
        if let Ok(mut d) = state.active_device.lock() {
            *d = None;
        }
        if let Ok(mut kv) = state.kv_telemetry.lock() {
            kv.kv_backend = None;
            kv.kv_quant = None;
            kv.kv_cache_bytes = None;
        }
    }

    fn handle_local_pipe_crash(state: &ServeState, now_ns: i64) -> bool {
        clear_worker_telemetry(state);
        let tripped = state
            .local_crash_breaker
            .lock()
            .ok()
            .is_some_and(|mut b| b.record_crash(now_ns));
        if tripped {
            let switched = if let Ok(mut m) = state.engine_mode.lock() {
                if *m == LlmEngineMode::LocalInfer {
                    *m = LlmEngineMode::Interop;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if switched {
                if let Ok(mut b) = state.local_crash_breaker.lock() {
                    b.reset();
                }
                return true;
            }
        }
        false
    }

    fn now_ns() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
            .unwrap_or(0)
    }

    fn make_boot_nonce() -> [u8; 16] {
        let mut h = Sha256::new();
        h.update(now_ns().to_le_bytes());
        h.update(std::process::id().to_le_bytes());
        let d = h.finalize();
        let mut out = [0u8; 16];
        out.copy_from_slice(&d[..16]);
        out
    }

    fn derive_idem_key(boot_nonce: &[u8; 16], session: &[u8; 16], req_id: u64) -> IdempotencyKey {
        let mut h = Sha256::new();
        h.update(boot_nonce);
        h.update(session);
        h.update(req_id.to_le_bytes());
        let d = h.finalize();
        let mut out = [0u8; 16];
        out.copy_from_slice(&d[..16]);
        IdempotencyKey(out)
    }

    async fn send_json_reply<T: serde::Serialize>(
        client: &SrxdWorkerClient,
        kind: u16,
        req_id: Option<u64>,
        val: &T,
    ) {
        let body_bytes = serde_json::to_vec(val).unwrap_or_default();
        let _ = client
            .send_frame(WorkerFrame {
                flags: FrameFlags::RESPONSE,
                env: RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind,
                    body_bytes,
                    ext_bytes: req_id.map(encode_req_id).unwrap_or_default(),
                },
            })
            .await;
    }

    async fn send_err_reply(
        client: &SrxdWorkerClient,
        kind: u16,
        req_id: Option<u64>,
        code: &str,
        message: &str,
    ) {
        let body_bytes = serde_json::to_vec(&ErrorPayload {
            code: code.to_owned(),
            message: message.to_owned(),
        })
        .unwrap_or_default();
        let _ = client
            .send_frame(WorkerFrame {
                flags: FrameFlags::RESPONSE | FrameFlags::ERROR,
                env: RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind,
                    body_bytes,
                    ext_bytes: req_id.map(encode_req_id).unwrap_or_default(),
                },
            })
            .await;
    }

    pub async fn run_serve(args: &[String]) -> Result<(), String> {
        let worker_sock = parse_flag_val(args, "--worker-sock")?
            .map(PathBuf::from)
            .ok_or_else(|| "missing required --worker-sock".to_owned())?;
        let quota_gib: u32 = parse_flag_val(args, "--weight-cache-quota-gib")?
            .unwrap_or("16")
            .parse()
            .map_err(|_| "invalid --weight-cache-quota-gib".to_owned())?;
        let engine_mode = parse_engine_mode(parse_flag_val(args, "--engine")?.unwrap_or("interop"))
            .ok_or_else(|| "invalid --engine".to_owned())?;
        let standard_profile = parse_standard_profile(
            parse_flag_val(args, "--standard-profile")?.unwrap_or("local-only"),
        )
        .ok_or_else(|| "invalid --standard-profile".to_owned())?;
        let egress_ceiling =
            parse_egress(parse_flag_val(args, "--egress-tier")?.unwrap_or("airgap-local"))
                .ok_or_else(|| "invalid --egress-tier".to_owned())?;
        let kv_quant = match parse_flag_val(args, "--kv-quant")? {
            Some(raw) => srx_llm::fit::KvQuantMode::parse(raw).map_err(|e| e.to_string())?,
            None => srx_llm::fit::KvQuantMode::F16,
        };
        let finops_cfg = parse_serve_finops_config(args)?;

        let (client, mut inbound_rx) = SrxdWorkerClient::connect(&worker_sock)
            .await
            .map_err(|e| e.to_string())?;
        let _: serde_json::Value = client
            .call_json(
                CMD_LLM_REGISTER,
                &serde_json::json!({
                    "pid": std::process::id(),
                    "version": env!("CARGO_PKG_VERSION"),
                }),
            )
            .await
            .map_err(|e| e.to_string())?;

        let pool = Arc::new(StickyCredentialPool::new(Arc::new(NoopRefresher)));
        pool.set_sync_sink(Arc::new(DaemonPoolSync {
            client: client.clone(),
        }));
        let quota = Arc::new(QuotaTracker::new(QuotaPolicy::default()));
        let _ = pool
            .add_account_with_kind(
                "local",
                AccountHandle("supervised-local".to_owned()),
                1,
                AuthKind::StaticApiKey,
            )
            .await;
        // Hydrate persisted pool accounts and quota windows from srxd (non-fatal on older daemons).
        if let Ok(hydrated) = client
            .call_json::<_, LlmPoolHydrateResp>(CMD_LLM_POOL_HYDRATE, &serde_json::json!({}))
            .await
        {
            for acct in hydrated.accounts {
                let auth_kind = if acct.auth_kind == "oauth" {
                    AuthKind::OAuth
                } else {
                    AuthKind::StaticApiKey
                };
                let ring = match acct.trust_ring.as_str() {
                    "local" => TrustRing::Local,
                    "org_zdr" => TrustRing::OrgZdr,
                    "mesh" => TrustRing::Mesh,
                    _ => TrustRing::Personal,
                };
                let handle = AccountHandle(acct.handle_label.clone());
                pool.add_account_with_ring(
                    &acct.provider,
                    handle.clone(),
                    acct.weight,
                    auth_kind,
                    ring,
                )
                .await;
                let _ = pool.set_account_draining(&handle, acct.draining);
            }
            let now_ns = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
                .unwrap_or(0);
            for w in hydrated.quotas {
                let key = quota_key(&w.provider, &AccountHandle(w.handle_label.clone()));
                let reset_ms = w
                    .reset_at_ns
                    .and_then(|t| u64::try_from(t.saturating_sub(now_ns).max(0) / 1_000_000).ok())
                    .filter(|&ms| ms > 0);
                let headers = RateLimitHeaders {
                    limit_requests: w.limit_requests,
                    remaining_requests: w.remaining_requests,
                    limit_tokens: w.limit_tokens,
                    remaining_tokens: w.remaining_tokens,
                    quota_reset_ms: reset_ms,
                    limit_kind: parse_limit_kind(&w.window_kind),
                    ..RateLimitHeaders::default()
                };
                if !headers.is_empty() {
                    quota.record_at(&key, &headers, w.updated_ns);
                }
            }
        }

        let state = Arc::new(ServeState {
            client: client.clone(),
            cas: WeightCasStore::new(default_weights_dir(), quota_gib),
            pool,
            quota,
            backpressure: Arc::new(AmberBackpressureController::new()),
            engine_mode: Mutex::new(engine_mode),
            standard_profile,
            egress_ceiling,
            kv_quant,
            boot_nonce: make_boot_nonce(),
            router: Mutex::new(RouterState::default()),
            resident: tokio::sync::Mutex::new(None),
            active_cancels: Mutex::new(HashMap::new()),
            fg_cancels: Mutex::new(HashMap::new()),
            active_grants: Mutex::new(HashMap::new()),
            last_pressure: Mutex::new(None),
            active_device: Mutex::new(None),
            kv_telemetry: Mutex::new(KvStatusSnapshot {
                kv_backend: None,
                kv_quant: None,
                kv_cache_bytes: None,
            }),
            local_crash_breaker: Mutex::new(LocalCrashBreaker::default()),
            receipt_buf: Mutex::new(Vec::new()),
            pricing_rev_sha256: finops_cfg.pricing_rev_sha256,
            spend_lease: finops_cfg.spend_lease,
            cost_center: finops_cfg.cost_center,
        });

        let flush_state = Arc::clone(&state);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(5)).await;
                flush_receipts(&flush_state).await;
            }
        });

        let sem = Arc::new(tokio::sync::Semaphore::new(MAX_INBOUND_CONCURRENCY));
        while let Some(frame) = inbound_rx.recv().await {
            let Ok(permit) = Arc::clone(&sem).try_acquire_owned() else {
                let req_id = extract_req_id(&frame.env.ext_bytes);
                if req_id.is_some()
                    && !matches!(frame.env.kind, CMD_WORKER_HEADROOM | CMD_PRESSURE_UPDATE)
                {
                    send_err_reply(
                        &state.client,
                        frame.env.kind,
                        req_id,
                        "overloaded",
                        "too many concurrent worker requests",
                    )
                    .await;
                }
                continue;
            };
            let st = Arc::clone(&state);
            tokio::spawn(async move {
                let _permit = permit;
                handle_inbound(st, frame).await;
            });
        }
        flush_receipts(&state).await;
        Ok(())
    }

    async fn flush_receipts(state: &ServeState) {
        let batch: Vec<ComputeReceiptDto> = match state.receipt_buf.lock() {
            Ok(mut g) => std::mem::take(&mut *g),
            Err(_) => Vec::new(),
        };
        for dto in batch {
            let payload_json = serde_json::to_string(&dto).unwrap_or_default();
            let _: Result<serde_json::Value, _> = state
                .client
                .call_json(
                    CMD_AUDIT_ENVELOPE,
                    &serde_json::json!({
                        "category": "ComputeReceipt",
                        "payload_json": payload_json,
                    }),
                )
                .await;
        }
    }

    async fn handle_inbound(state: Arc<ServeState>, frame: WorkerFrame) {
        let kind = frame.env.kind;
        let req_id = extract_req_id(&frame.env.ext_bytes);
        match kind {
            CMD_WORKER_HEADROOM => {
                if let Ok(rep) =
                    serde_json::from_slice::<srx_proto::HeadroomReport>(&frame.env.body_bytes)
                {
                    if let Ok(mut g) = state.active_device.lock() {
                        *g = rep.active_device;
                    }
                    if let Ok(mut kv) = state.kv_telemetry.lock() {
                        kv.kv_backend = rep.kv_backend;
                        kv.kv_quant = rep.kv_quant;
                        kv.kv_cache_bytes = rep.kv_cache_bytes;
                    }
                }
            }
            CMD_PRESSURE_UPDATE => {
                handle_pressure_push(&state, &frame.env.body_bytes).await;
            }
            CMD_LLM_STATUS => {
                let res_guard = state.resident.lock().await;
                let (active_engine, resident_sha) = match res_guard.as_ref() {
                    Some(r) => {
                        let eng = if r.worker_id == WORKER_ID_LLM_LOCAL_BYTES {
                            "srx-llm-local"
                        } else {
                            "llama-server"
                        };
                        (Some(eng.to_owned()), Some(r.model_sha256.clone()))
                    }
                    None => (None, None),
                };
                drop(res_guard);
                let current_mode = state
                    .engine_mode
                    .lock()
                    .map(|g| *g)
                    .unwrap_or(LlmEngineMode::Interop);
                let mode = match current_mode {
                    LlmEngineMode::Interop => "interop",
                    LlmEngineMode::LocalInfer => "local_infer",
                };
                let pressure_level = state.last_pressure.lock().ok().and_then(|g| *g);
                let active_grants = state
                    .active_grants
                    .lock()
                    .map(|g| u32::try_from(g.len()).unwrap_or(u32::MAX))
                    .unwrap_or(0);
                let (active_device, kv_backend, kv_quant, kv_cache_bytes) =
                    if active_engine.is_some() {
                        let dev = state.active_device.lock().ok().and_then(|g| g.clone());
                        let (kb, kq, kbytes) = state
                            .kv_telemetry
                            .lock()
                            .ok()
                            .map(|kv| {
                                (
                                    kv.kv_backend.clone(),
                                    kv.kv_quant.clone(),
                                    kv.kv_cache_bytes,
                                )
                            })
                            .unwrap_or((None, None, None));
                        (dev, kb, kq, kbytes)
                    } else {
                        (None, None, None, None)
                    };
                let resp = LlmStatusResponse {
                    mode: mode.to_owned(),
                    local_infer: current_mode == LlmEngineMode::LocalInfer,
                    active_engine,
                    resident_model_sha256: resident_sha,
                    pressure_level,
                    active_grants,
                    active_device,
                    kv_backend,
                    kv_quant,
                    kv_cache_bytes,
                };
                send_json_reply(&state.client, kind, req_id, &resp).await;
            }
            CMD_LLM_DOCTOR_LOCAL => {
                let discovered = LocalEndpointProbe::default().probe_all().await;
                let engines: Vec<String> = discovered
                    .into_iter()
                    .map(|e| format!("{}:{}", e.engine, e.port))
                    .collect();
                let resp = DoctorLocalResponse {
                    total_mib: 0,
                    available_mib: 0,
                    discovered_engines: engines,
                    cas_model_count: state.cas.model_count(),
                };
                send_json_reply(&state.client, kind, req_id, &resp).await;
            }
            CMD_LLM_ROUTE_EXPLAIN => {
                let Ok(req) = serde_json::from_slice::<RouteExplainRequest>(&frame.env.body_bytes)
                else {
                    send_err_reply(
                        &state.client,
                        kind,
                        req_id,
                        "bad_request",
                        "invalid route explain request",
                    )
                    .await;
                    return;
                };
                if (req.egress_tier as u8) > (state.egress_ceiling as u8) {
                    send_json_reply(
                        &state.client,
                        kind,
                        req_id,
                        &RouteExplainResponse {
                            decision: "deny".to_owned(),
                            reason: "egress_tier exceeds daemon ceiling".to_owned(),
                        },
                    )
                    .await;
                    return;
                }
                let resident_wid = state.resident.lock().await.as_ref().map(|r| r.worker_id);
                let current_mode = state
                    .engine_mode
                    .lock()
                    .map(|g| *g)
                    .unwrap_or(LlmEngineMode::Interop);
                let available_local = if resident_wid.is_some() || state.cas.model_count() > 0 {
                    Some((RuntimeClass::SupervisedAirgap, EngineKind::LlamaServer))
                } else {
                    let discovered = LocalEndpointProbe::default().probe_all().await;
                    discovered.first().and_then(|e| {
                        EngineKind::parse_slug(&e.engine).map(|k| (e.runtime_class, k))
                    })
                };
                let has_distinct = state
                    .active_grants
                    .lock()
                    .map(|g| g.len() > 1)
                    .unwrap_or(false);
                let decision = select_route(
                    req.intent,
                    req.egress_tier,
                    available_local,
                    has_distinct,
                    None,
                    state.standard_profile,
                    srx_proto::MeshPrivateScope::LocalOnly,
                );
                let (dec_str, reason) = match decision {
                    RouteDecision::Local(class, eng) => {
                        if class == RuntimeClass::SupervisedAirgap {
                            let slug = supervised_engine_slug(resident_wid, current_mode);
                            (
                                format!("local:{slug}"),
                                format!("selected {class:?} {slug}"),
                            )
                        } else {
                            (
                                format!("local:{}", eng.as_str()),
                                format!("selected {class:?} {}", eng.as_str()),
                            )
                        }
                    }
                    RouteDecision::LanVpn(ep) => {
                        ("lan_vpn".to_owned(), format!("lan endpoint {ep}"))
                    }
                    RouteDecision::CloudProxy => {
                        ("cloud_proxy".to_owned(), "remote proxy fallback".to_owned())
                    }
                    RouteDecision::AvailabilityHold { reason } => {
                        ("availability_hold".to_owned(), format!("hold:{reason:?}"))
                    }
                    RouteDecision::Hold(r) => ("hold".to_owned(), r),
                    RouteDecision::Deny(r) => ("deny".to_owned(), r),
                };
                send_json_reply(
                    &state.client,
                    kind,
                    req_id,
                    &RouteExplainResponse {
                        decision: dec_str,
                        reason,
                    },
                )
                .await;
            }
            CMD_LLM_MODEL_IMPORT => {
                let Ok(req) = serde_json::from_slice::<ModelImportRequest>(&frame.env.body_bytes)
                else {
                    send_err_reply(
                        &state.client,
                        kind,
                        req_id,
                        "bad_request",
                        "invalid model import request",
                    )
                    .await;
                    return;
                };
                let cas = state.cas.clone();
                let res = tokio::task::spawn_blocking(move || match req.move_from_staging {
                    Some(staged) => cas.import_path(std::path::Path::new(&staged), true),
                    None => cas.import_path(std::path::Path::new(&req.source_path), false),
                })
                .await;
                match res {
                    Ok(Ok(resp)) => send_json_reply(&state.client, kind, req_id, &resp).await,
                    Ok(Err(err @ LlmError::InsufficientMemory { .. })) => {
                        send_err_reply(
                            &state.client,
                            kind,
                            req_id,
                            "insufficient_memory",
                            &err.to_string(),
                        )
                        .await;
                    }
                    Ok(Err(err @ LlmError::WeightDigestMismatch { .. })) => {
                        send_err_reply(
                            &state.client,
                            kind,
                            req_id,
                            "weight_digest_mismatch",
                            &err.to_string(),
                        )
                        .await;
                    }
                    Ok(Err(err)) => {
                        send_err_reply(
                            &state.client,
                            kind,
                            req_id,
                            "bad_request",
                            &err.to_string(),
                        )
                        .await;
                    }
                    Err(e) => {
                        send_err_reply(
                            &state.client,
                            kind,
                            req_id,
                            "worker_crashed",
                            &e.to_string(),
                        )
                        .await;
                    }
                }
            }
            CMD_LLM_RESET_QUARANTINE => {
                let Ok(req) =
                    serde_json::from_slice::<ResetQuarantineRequest>(&frame.env.body_bytes)
                else {
                    send_err_reply(
                        &state.client,
                        kind,
                        req_id,
                        "bad_request",
                        "invalid reset request",
                    )
                    .await;
                    return;
                };
                let mut reset = false;
                if let Some(aid) = req.account_id {
                    reset |= state.pool.reset_account_by_id(aid).await;
                }
                if req.account_id.is_none() || req.worker_id == Some(WORKER_ID_LLM_LOCAL_BYTES) {
                    reset |= state
                        .local_crash_breaker
                        .lock()
                        .ok()
                        .is_some_and(|mut b| b.reset());
                }
                send_json_reply(
                    &state.client,
                    kind,
                    req_id,
                    &serde_json::json!({ "reset": reset }),
                )
                .await;
            }
            CMD_LLM_CANCEL => {
                #[derive(serde::Deserialize)]
                struct CancelBody {
                    req_id: u64,
                }
                let Ok(body) = serde_json::from_slice::<CancelBody>(&frame.env.body_bytes) else {
                    send_err_reply(
                        &state.client,
                        kind,
                        req_id,
                        "bad_request",
                        "invalid cancel payload",
                    )
                    .await;
                    return;
                };
                let removed = state
                    .active_cancels
                    .lock()
                    .ok()
                    .and_then(|mut m| m.remove(&body.req_id));
                let cancelled = if let Some(tok) = removed {
                    tok.cancel();
                    send_err_reply(
                        &state.client,
                        CMD_LLM_INFER,
                        Some(body.req_id),
                        "stream_cancelled",
                        "stream cancelled by caller",
                    )
                    .await;
                    true
                } else {
                    false
                };
                send_json_reply(
                    &state.client,
                    kind,
                    req_id,
                    &serde_json::json!({ "cancelled": cancelled }),
                )
                .await;
            }
            CMD_LLM_ROLLBACK => {
                let Ok(rb) = serde_json::from_slice::<RollbackRequest>(&frame.env.body_bytes)
                else {
                    send_err_reply(
                        &state.client,
                        kind,
                        req_id,
                        "bad_request",
                        "invalid RollbackRequest",
                    )
                    .await;
                    return;
                };
                let target_wid = match rb.target {
                    LlmEngineMode::Interop => WORKER_ID_LLAMA_SERVER_BYTES,
                    LlmEngineMode::LocalInfer => WORKER_ID_LLM_LOCAL_BYTES,
                };
                {
                    let mut res_guard = state.resident.lock().await;
                    if let Some(res) = res_guard
                        .as_ref()
                        .filter(|r| r.worker_id != target_wid)
                        .cloned()
                    {
                        *res_guard = None;
                        clear_worker_telemetry(&state);
                        drop(res_guard);
                        let _: Result<serde_json::Value, _> = state
                            .client
                            .call_json(
                                CMD_SUP_STOP_WORKER,
                                &serde_json::json!({ "worker_id": res.worker_id, "grace_ms": 2000u64 }),
                            )
                            .await;
                        let _: Result<serde_json::Value, _> = state
                            .client
                            .call_json(
                                CMD_LEASE_RELEASE,
                                &serde_json::json!({ "grant_id": res.grant_id }),
                            )
                            .await;
                        if let Ok(mut g) = state.active_grants.lock() {
                            g.remove(&res.worker_id);
                        }
                    } else {
                        drop(res_guard);
                    }
                }
                if let Ok(mut b) = state.local_crash_breaker.lock() {
                    b.reset();
                }
                if let Ok(mut m) = state.engine_mode.lock() {
                    *m = rb.target;
                }
                let active_engine = match rb.target {
                    LlmEngineMode::Interop => "interop",
                    LlmEngineMode::LocalInfer => "local_infer",
                };
                send_json_reply(
                    &state.client,
                    kind,
                    req_id,
                    &serde_json::json!({ "active_engine": active_engine }),
                )
                .await;
            }
            CMD_LLM_INFER => {
                let trace_ctx = extract_trace_ctx(&frame.env.ext_bytes);
                handle_infer(state, frame.env.body_bytes, req_id, trace_ctx).await;
            }
            _ => {
                send_err_reply(
                    &state.client,
                    kind,
                    req_id,
                    "bad_request",
                    &format!("unsupported command {kind:#06x}"),
                )
                .await;
            }
        }
    }

    async fn handle_pressure_push(state: &ServeState, body_bytes: &[u8]) {
        #[derive(serde::Deserialize)]
        struct PushBody {
            level: PressureLevel,
            revoke: Vec<[u8; 16]>,
            #[serde(default)]
            advisory_reclaim: bool,
        }
        let Ok(push) = serde_json::from_slice::<PushBody>(body_bytes) else {
            return;
        };
        if let Ok(mut lp) = state.last_pressure.lock() {
            *lp = Some(push.level);
        }
        for wid in &push.revoke {
            let grant_id_opt = state
                .active_grants
                .lock()
                .ok()
                .and_then(|g| g.get(wid).copied());
            if *wid == WORKER_ID_LLAMA_SERVER_BYTES {
                let res_snap = state.resident.lock().await.clone();
                if let Some(res) = res_snap
                    && res.worker_id == *wid
                    && let Ok(c) = HyperLocalClient::new(
                        res.endpoint_url
                            .clone()
                            .unwrap_or_else(|| "http://localhost".to_owned()),
                        EngineKind::LlamaServer,
                        res.uds_path.clone(),
                        None,
                        res.api_key.clone(),
                        0,
                    )
                {
                    let _ = tokio::time::timeout(
                        Duration::from_secs(2),
                        c.soft_unload_slots(&[0, 1], 2_000),
                    )
                    .await;
                }
                let _: Result<serde_json::Value, _> = state
                    .client
                    .call_json(
                        CMD_SUP_STOP_WORKER,
                        &serde_json::json!({ "worker_id": wid, "grace_ms": 2000u64 }),
                    )
                    .await;
                if let Some(gid) = grant_id_opt {
                    let _: Result<serde_json::Value, _> = state
                        .client
                        .call_json(CMD_LEASE_RELEASE, &serde_json::json!({ "grant_id": gid }))
                        .await;
                }
            } else if *wid == WORKER_ID_LLM_LOCAL_BYTES {
                let mut released = false;
                if let Some(gid) = grant_id_opt {
                    let ack_res: Result<LeaseRevokeAck, _> = tokio::time::timeout(
                        Duration::from_secs(2),
                        state.client.call_json(
                            CMD_WORKER_LEASE_REVOKE,
                            &LeaseRevoke {
                                grant_id: gid,
                                grace_ms: 2_000,
                            },
                        ),
                    )
                    .await
                    .unwrap_or(Err(LlmError::UnloadTimeout { timeout_ms: 2_000 }));
                    released = ack_res.is_ok_and(|a| a.released);
                }
                if !released {
                    let _: Result<serde_json::Value, _> = state
                        .client
                        .call_json(
                            CMD_SUP_STOP_WORKER,
                            &serde_json::json!({ "worker_id": wid, "grace_ms": 2000u64 }),
                        )
                        .await;
                }
                if let Some(gid) = grant_id_opt {
                    let _: Result<serde_json::Value, _> = state
                        .client
                        .call_json(CMD_LEASE_RELEASE, &serde_json::json!({ "grant_id": gid }))
                        .await;
                }
            }
            if let Ok(mut g) = state.active_grants.lock() {
                g.remove(wid);
            }
            let mut res_guard = state.resident.lock().await;
            if res_guard.as_ref().is_some_and(|r| r.worker_id == *wid) {
                *res_guard = None;
                clear_worker_telemetry(state);
            }
        }

        if push.advisory_reclaim {
            let local_held = state
                .active_grants
                .lock()
                .ok()
                .is_some_and(|g| g.contains_key(&WORKER_ID_LLM_LOCAL_BYTES))
                && !push.revoke.contains(&WORKER_ID_LLM_LOCAL_BYTES);
            if local_held {
                let _: Result<LeaseRevokeAck, _> = state
                    .client
                    .call_json(
                        CMD_WORKER_LEASE_REVOKE,
                        &LeaseRevoke {
                            grant_id: [0u8; 16],
                            grace_ms: 0,
                        },
                    )
                    .await;
            }
        }
    }

    async fn handle_infer(
        state: Arc<ServeState>,
        body_bytes: Vec<u8>,
        orig_req_id: Option<u64>,
        trace_ctx: Option<[u8; 24]>,
    ) {
        let Ok(req) = serde_json::from_slice::<LlmInferRequest>(&body_bytes) else {
            send_err_reply(
                &state.client,
                CMD_LLM_INFER,
                orig_req_id,
                "bad_request",
                "invalid LlmInferRequest",
            )
            .await;
            return;
        };
        let req_id = req.req_id;
        if req.prompt.len() > MAX_INFER_PROMPT_BYTES {
            send_err_reply(
                &state.client,
                CMD_LLM_INFER,
                Some(req_id),
                "bad_request",
                "prompt exceeds 4 MiB cap",
            )
            .await;
            return;
        }
        if (req.egress_tier as u8) > (state.egress_ceiling as u8) {
            send_err_reply(
                &state.client,
                CMD_LLM_INFER,
                Some(req_id),
                "airgap_blocked",
                "egress_tier exceeds ceiling",
            )
            .await;
            return;
        }

        let cancel = CancelToken::new();
        let insert_err = match state.active_cancels.lock() {
            Ok(mut m) => {
                if m.contains_key(&req_id) {
                    Some("duplicate in-flight req_id")
                } else if m.len() >= MAX_ACTIVE_CANCELS {
                    Some("too many active inference requests")
                } else {
                    m.insert(req_id, cancel.clone());
                    None
                }
            }
            Err(_) => Some("active cancel ledger poisoned"),
        };
        if let Some(msg) = insert_err {
            send_err_reply(
                &state.client,
                CMD_LLM_INFER,
                Some(req_id),
                "bad_request",
                msg,
            )
            .await;
            return;
        }
        let _cancel_guard = ActiveCancelGuard {
            state: Arc::clone(&state),
            req_id,
            cancel: cancel.clone(),
        };
        if req.intent == ModelIntent::EditPredict {
            let _ = cancel_all_foreground(&state.fg_cancels, &state.router);
        } else if is_foreground_intent(req.intent)
            && let Ok(mut fg) = state.fg_cancels.lock()
        {
            fg.insert(req_id, cancel.clone());
        }

        let has_distinct = state
            .active_grants
            .lock()
            .map(|g| g.len() > 1)
            .unwrap_or(false);
        let available_local = if state.cas.model_count() > 0 {
            Some((RuntimeClass::SupervisedAirgap, EngineKind::LlamaServer))
        } else {
            let discovered = LocalEndpointProbe::default().probe_all().await;
            discovered
                .first()
                .and_then(|e| EngineKind::parse_slug(&e.engine).map(|k| (e.runtime_class, k)))
        };

        let decision = select_route(
            req.intent,
            req.egress_tier,
            available_local,
            has_distinct,
            None,
            state.standard_profile,
            srx_proto::MeshPrivateScope::LocalOnly,
        );

        let transport = match decision {
            RouteDecision::Local(RuntimeClass::SupervisedAirgap, _)
            | RouteDecision::Local(RuntimeClass::PersonalMeshSupervised, _) => {
                match ensure_supervised_worker(&state, &req.model_id, req.intent).await {
                    Ok(t) => t,
                    Err((code, msg)) => {
                        if state
                            .active_cancels
                            .lock()
                            .ok()
                            .and_then(|mut m| m.remove(&req_id))
                            .is_some()
                        {
                            send_err_reply(&state.client, CMD_LLM_INFER, Some(req_id), &code, &msg)
                                .await;
                        }
                        return;
                    }
                }
            }
            RouteDecision::Local(RuntimeClass::DiscoveredBestEffort, kind) => {
                let discovered = LocalEndpointProbe::default().probe_all().await;
                let Some(eng) = discovered
                    .into_iter()
                    .find(|e| EngineKind::parse_slug(&e.engine) == Some(kind))
                else {
                    if state
                        .active_cancels
                        .lock()
                        .ok()
                        .and_then(|mut m| m.remove(&req_id))
                        .is_some()
                    {
                        send_err_reply(
                            &state.client,
                            CMD_LLM_INFER,
                            Some(req_id),
                            "llm_unavailable",
                            "discovered engine vanished",
                        )
                        .await;
                    }
                    return;
                };
                #[derive(serde::Deserialize)]
                struct VerifyPortResp {
                    exe_path: Option<String>,
                }
                let verify_res: Result<VerifyPortResp, _> = state
                    .client
                    .call_json(
                        CMD_SUP_VERIFY_PORT,
                        &serde_json::json!({ "port": eng.port }),
                    )
                    .await;
                let verified_ok = match verify_res {
                    Ok(v) => {
                        #[cfg(any(target_os = "linux", target_os = "macos"))]
                        {
                            v.exe_path.is_some_and(|p| {
                                !p.trim().is_empty() && !p.chars().any(char::is_control)
                            })
                        }
                        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
                        {
                            let _ = v.exe_path;
                            true
                        }
                    }
                    Err(_) => false,
                };
                if !verified_ok {
                    if state
                        .active_cancels
                        .lock()
                        .ok()
                        .and_then(|mut m| m.remove(&req_id))
                        .is_some()
                    {
                        send_err_reply(
                            &state.client,
                            CMD_LLM_INFER,
                            Some(req_id),
                            "llm_unavailable",
                            "discovered local port verification failed",
                        )
                        .await;
                    }
                    return;
                }
                let url = if eng.host.contains(':') {
                    format!("http://[{}]:{}", eng.host, eng.port)
                } else {
                    format!("http://{}:{}", eng.host, eng.port)
                };
                match HyperLocalClient::new(url, kind, None, None, None, 0) {
                    Ok(c) => SupervisedTransport::Http(Box::new(
                        c.with_backpressure(Arc::clone(&state.backpressure), "gateway"),
                    )),
                    Err(e) => {
                        if state
                            .active_cancels
                            .lock()
                            .ok()
                            .and_then(|mut m| m.remove(&req_id))
                            .is_some()
                        {
                            send_err_reply(
                                &state.client,
                                CMD_LLM_INFER,
                                Some(req_id),
                                "llm_unavailable",
                                &e.to_string(),
                            )
                            .await;
                        }
                        return;
                    }
                }
            }
            RouteDecision::AvailabilityHold { reason } => {
                if state
                    .active_cancels
                    .lock()
                    .ok()
                    .and_then(|mut m| m.remove(&req_id))
                    .is_some()
                {
                    send_err_reply(
                        &state.client,
                        CMD_LLM_INFER,
                        Some(req_id),
                        "availability_hold",
                        &format!("{reason:?}"),
                    )
                    .await;
                }
                return;
            }
            RouteDecision::Hold(reason) | RouteDecision::Deny(reason) => {
                if state
                    .active_cancels
                    .lock()
                    .ok()
                    .and_then(|mut m| m.remove(&req_id))
                    .is_some()
                {
                    send_err_reply(
                        &state.client,
                        CMD_LLM_INFER,
                        Some(req_id),
                        "airgap_blocked",
                        &reason,
                    )
                    .await;
                }
                return;
            }
            RouteDecision::LanVpn(_) | RouteDecision::CloudProxy => {
                if state
                    .active_cancels
                    .lock()
                    .ok()
                    .and_then(|mut m| m.remove(&req_id))
                    .is_some()
                {
                    send_err_reply(
                        &state.client,
                        CMD_LLM_INFER,
                        Some(req_id),
                        "policy_denied",
                        "outbound proxy transport is deferred past Phase 1",
                    )
                    .await;
                }
                return;
            }
        };

        let grammar = match req.grammar_json {
            Some(s) if !s.is_empty() => GrammarConstraint::JsonSchema(s),
            _ => GrammarConstraint::None,
        };
        let started = std::time::Instant::now();
        let mut last_usage: Option<srx_llm::LlmUsage> = None;
        let mut last_gateway_meta: Option<srx_proto::GatewayResponseMeta> = None;
        let mut last_verified_attestation: Option<srx_proto::SignedRouteAttestation> = None;
        let is_local_pipe = matches!(&transport, SupervisedTransport::LocalPipe);
        let req_model_id = req.model_id.clone();
        let resolved_prefix_hash = req
            .prefix_hash
            .map(|b| BlobDigest(ContentDigest(b)))
            .unwrap_or_else(|| BlobDigest(ContentDigest::compute(req.prompt.as_bytes())));
        match transport {
            SupervisedTransport::Http(transport_client) => {
                let messages_json =
                    serde_json::json!([{ "role": "user", "content": req.prompt }]).to_string();
                let llm_req = LlmRequest {
                    session: SessionId(req.session),
                    idempotency_key: derive_idem_key(&state.boot_nonce, &req.session, req_id),
                    prefix_hash: resolved_prefix_hash,
                    model_id: req.model_id,
                    intent: req.intent,
                    cache_retention: req.cache_retention,
                    grammar,
                    max_output_tokens: req.max_tokens,
                    messages_json,
                    declassification_receipt_b64: req.declassification_receipt_b64,
                    upstream_host: req.upstream_host,
                    upstream_scheme: req.upstream_scheme,
                    upstream_path: None,
                    wire_protocol: None,
                    trace_ctx,
                };
                let acct_handle = AccountHandle("supervised-local".to_owned());
                let acct_quota_key = quota_key("local", &acct_handle);
                let mut rx = match transport_client.stream(&acct_handle, llm_req, cancel).await {
                    Ok(rx) => rx,
                    Err(err) => {
                        if let Some(hdrs) = transport_client.take_last_rate_limit_headers() {
                            state.quota.record_headers(&acct_quota_key, &hdrs);
                        }
                        if state
                            .active_cancels
                            .lock()
                            .ok()
                            .and_then(|mut m| m.remove(&req_id))
                            .is_some()
                        {
                            send_err_reply(
                                &state.client,
                                CMD_LLM_INFER,
                                Some(req_id),
                                infer_error_code(&err),
                                &err.to_string(),
                            )
                            .await;
                        }
                        return;
                    }
                };

                while let Some(item) = rx.recv().await {
                    match item {
                        Ok(chunk) => {
                            if let Some(ref u) = chunk.usage {
                                accumulate_stream_usage(&mut last_usage, u);
                            }
                            if chunk.done {
                                if state
                                    .active_cancels
                                    .lock()
                                    .ok()
                                    .and_then(|mut m| m.remove(&req_id))
                                    .is_some()
                                {
                                    send_json_reply(
                                        &state.client,
                                        CMD_LLM_INFER,
                                        Some(req_id),
                                        &LlmInferChunk { req_id, chunk },
                                    )
                                    .await;
                                }
                                break;
                            }
                            send_json_reply(
                                &state.client,
                                CMD_LLM_INFER,
                                Some(req_id),
                                &LlmInferChunk { req_id, chunk },
                            )
                            .await;
                        }
                        Err(LlmError::StreamCancelled) => {
                            if state
                                .active_cancels
                                .lock()
                                .ok()
                                .and_then(|mut m| m.remove(&req_id))
                                .is_some()
                            {
                                send_err_reply(
                                    &state.client,
                                    CMD_LLM_INFER,
                                    Some(req_id),
                                    "stream_cancelled",
                                    "stream cancelled",
                                )
                                .await;
                            }
                            break;
                        }
                        Err(err) => {
                            if state
                                .active_cancels
                                .lock()
                                .ok()
                                .and_then(|mut m| m.remove(&req_id))
                                .is_some()
                            {
                                send_err_reply(
                                    &state.client,
                                    CMD_LLM_INFER,
                                    Some(req_id),
                                    infer_error_code(&err),
                                    &err.to_string(),
                                )
                                .await;
                            }
                            break;
                        }
                    }
                }
                if let Some(hdrs) = transport_client.take_last_rate_limit_headers() {
                    state.quota.record_headers(&acct_quota_key, &hdrs);
                }
                if let Some(ref u) = last_usage {
                    let used = u.input_tokens.saturating_add(u.output_tokens);
                    if used > 0 {
                        let now_ns = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
                            .unwrap_or(0);
                        state.quota.record_local_usage_at(
                            &acct_quota_key,
                            u64::from(used),
                            QuotaWindowKind::Rolling5h,
                            None,
                            5 * 3_600_000,
                            now_ns,
                        );
                    }
                }
                last_gateway_meta = transport_client.last_gateway_meta();
                last_verified_attestation = transport_client.last_verified_attestation();
            }
            SupervisedTransport::LocalPipe => {
                let worker_req = WorkerInferReq {
                    req_id: 0,
                    model_label: req.model_id.clone(),
                    prompt: req.prompt.clone(),
                    grammar,
                    max_tokens: req.max_tokens,
                    intent: req.intent,
                    cache_retention: req.cache_retention,
                    trace_ctx,
                };
                let mut pipe_stream = match state.client.call_worker_infer_stream(worker_req).await
                {
                    Ok(s) => s,
                    Err(err) => {
                        if state
                            .active_cancels
                            .lock()
                            .ok()
                            .and_then(|mut m| m.remove(&req_id))
                            .is_some()
                        {
                            send_err_reply(
                                &state.client,
                                CMD_LLM_INFER,
                                Some(req_id),
                                infer_error_code(&err),
                                &err.to_string(),
                            )
                            .await;
                        }
                        return;
                    }
                };
                let pipe_req_id = pipe_stream.req_id;
                loop {
                    tokio::select! {
                        () = cancel.cancelled() => {
                            let _ = tokio::time::timeout(
                                Duration::from_millis(200),
                                state.client.call_json::<_, serde_json::Value>(
                                    CMD_WORKER_CANCEL,
                                    &serde_json::json!({ "req_id": pipe_req_id }),
                                ),
                            )
                            .await;
                            if state
                                .active_cancels
                                .lock()
                                .ok()
                                .and_then(|mut m| m.remove(&req_id))
                                .is_some()
                            {
                                send_err_reply(
                                    &state.client,
                                    CMD_LLM_INFER,
                                    Some(req_id),
                                    "stream_cancelled",
                                    "stream cancelled",
                                )
                                .await;
                            }
                            break;
                        }
                        maybe_frame = pipe_stream.rx.recv() => {
                            match maybe_frame {
                                Some(wf) if wf.flags.contains(FrameFlags::ERROR) => {
                                    let err = serde_json::from_slice::<ErrorPayload>(&wf.env.body_bytes)
                                        .unwrap_or_else(|_| ErrorPayload {
                                            code: "llm_unavailable".to_owned(),
                                            message: String::from_utf8_lossy(&wf.env.body_bytes).into_owned(),
                                        });
                                    if err.code == "worker_crashed" || err.code == "worker_not_running" {
                                        let mut res_guard = state.resident.lock().await;
                                        if res_guard.as_ref().is_some_and(|r| r.worker_id == WORKER_ID_LLM_LOCAL_BYTES) {
                                            *res_guard = None;
                                        }
                                        drop(res_guard);
                                        if let Ok(mut g) = state.active_grants.lock() {
                                            g.remove(&WORKER_ID_LLM_LOCAL_BYTES);
                                        }
                                        let _ = handle_local_pipe_crash(&state, now_ns());
                                    }
                                    if state
                                        .active_cancels
                                        .lock()
                                        .ok()
                                        .and_then(|mut m| m.remove(&req_id))
                                        .is_some()
                                    {
                                        send_err_reply(
                                            &state.client,
                                            CMD_LLM_INFER,
                                            Some(req_id),
                                            &err.code,
                                            &err.message,
                                        )
                                        .await;
                                    }
                                    break;
                                }
                                Some(wf) => {
                                    let Ok(chunk) = serde_json::from_slice::<StreamChunk>(&wf.env.body_bytes) else {
                                        if state
                                            .active_cancels
                                            .lock()
                                            .ok()
                                            .and_then(|mut m| m.remove(&req_id))
                                            .is_some()
                                        {
                                            send_err_reply(
                                                &state.client,
                                                CMD_LLM_INFER,
                                                Some(req_id),
                                                "llm_unavailable",
                                                "invalid StreamChunk from srx-llm-local",
                                            )
                                            .await;
                                        }
                                        break;
                                    };
                                    if let Some(ref u) = chunk.usage {
                                        accumulate_stream_usage(&mut last_usage, u);
                                    }
                                    if chunk.done {
                                        if let Ok(mut b) = state.local_crash_breaker.lock() {
                                            b.reset();
                                        }
                                        if state
                                            .active_cancels
                                            .lock()
                                            .ok()
                                            .and_then(|mut m| m.remove(&req_id))
                                            .is_some()
                                        {
                                            send_json_reply(
                                                &state.client,
                                                CMD_LLM_INFER,
                                                Some(req_id),
                                                &LlmInferChunk { req_id, chunk },
                                            )
                                            .await;
                                        }
                                        break;
                                    }
                                    send_json_reply(
                                        &state.client,
                                        CMD_LLM_INFER,
                                        Some(req_id),
                                        &LlmInferChunk { req_id, chunk },
                                    )
                                    .await;
                                }
                                None => {
                                    let mut res_guard = state.resident.lock().await;
                                    if res_guard.as_ref().is_some_and(|r| r.worker_id == WORKER_ID_LLM_LOCAL_BYTES) {
                                        *res_guard = None;
                                    }
                                    drop(res_guard);
                                    if let Ok(mut g) = state.active_grants.lock() {
                                        g.remove(&WORKER_ID_LLM_LOCAL_BYTES);
                                    }
                                    let _ = handle_local_pipe_crash(&state, now_ns());
                                    if state
                                        .active_cancels
                                        .lock()
                                        .ok()
                                        .and_then(|mut m| m.remove(&req_id))
                                        .is_some()
                                    {
                                        send_err_reply(
                                            &state.client,
                                            CMD_LLM_INFER,
                                            Some(req_id),
                                            "llm_unavailable",
                                            "srx-llm-local stream closed unexpectedly",
                                        )
                                        .await;
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        let active_device = state.active_device.lock().ok().and_then(|g| g.clone());
        let (kv_backend, kv_quant, kv_cache_bytes) = if is_local_pipe {
            state
                .kv_telemetry
                .lock()
                .ok()
                .map(|kv| {
                    (
                        kv.kv_backend.clone(),
                        kv.kv_quant.clone(),
                        kv.kv_cache_bytes,
                    )
                })
                .unwrap_or((None, None, None))
        } else {
            (None, None, None)
        };
        let elapsed_ms = started.elapsed().as_millis() as u64;
        let spend_lease_id = state
            .spend_lease
            .as_ref()
            .map(|l| l.lease().lease_id.clone());
        let finops_ctx = ReceiptFinOpsCtx {
            model_id: Some(req_model_id.as_str()),
            cost_center: state.cost_center.as_deref(),
            pricing_rev: state.pricing_rev_sha256.as_deref(),
            spend_lease_id: spend_lease_id.as_deref(),
            trace_ctx,
            spend_lease_halts: 0,
            is_local_offload: true,
        };
        let uses_two_slot_kv = is_local_pipe || route_uses_two_slot_kv(&decision);
        let receipt = build_compute_receipt(
            *uuid_v4_like_bytes(req_id, &req.session),
            derive_idem_key(&state.boot_nonce, &req.session, req_id).0,
            resolved_prefix_hash.0.0,
            req.intent,
            req.cache_retention,
            uses_two_slot_kv,
            active_device.as_deref(),
            kv_backend.as_deref(),
            kv_quant.as_deref(),
            kv_cache_bytes,
            last_usage.as_ref(),
            last_gateway_meta.as_ref(),
            last_verified_attestation.as_ref(),
            elapsed_ms,
            now_ns(),
            &finops_ctx,
        );
        let mut flush_now = false;
        if let Ok(mut buf) = state.receipt_buf.lock() {
            if buf.len() >= MAX_RECEIPT_BUF {
                buf.remove(0);
            }
            buf.push(receipt);
            flush_now = req.intent != ModelIntent::EditPredict || buf.len() >= 50;
        }
        if flush_now {
            flush_receipts(&state).await;
        }
    }

    fn accumulate_stream_usage(acc: &mut Option<srx_llm::LlmUsage>, delta: &srx_llm::LlmUsage) {
        if let Some(existing) = acc {
            srx_llm::merge_stream_usage(existing, delta);
        } else {
            *acc = Some(delta.clone());
        }
    }

    const fn intent_target_id(intent: ModelIntent) -> &'static str {
        match intent {
            ModelIntent::EditPredict => "edit_predict",
            ModelIntent::Quick => "quick",
            ModelIntent::Standard => "standard",
            ModelIntent::Deep => "deep",
            ModelIntent::Verify => "verify",
            ModelIntent::LocalPrivate => "local_private",
        }
    }

    fn hex_bytes_32(bytes: &[u8; 32]) -> String {
        use std::fmt::Write as _;
        let mut out = String::with_capacity(64);
        for b in bytes {
            let _ = write!(&mut out, "{b:02x}");
        }
        out
    }

    const fn llama_slot_for_intent(intent: ModelIntent) -> u8 {
        match intent {
            ModelIntent::EditPredict => 0,
            _ => 1,
        }
    }

    const fn route_uses_two_slot_kv(decision: &RouteDecision) -> bool {
        matches!(
            decision,
            RouteDecision::Local(
                RuntimeClass::SupervisedAirgap | RuntimeClass::PersonalMeshSupervised,
                _
            )
        )
    }

    const fn resolve_kv_slot_id(
        intent: ModelIntent,
        retention: CacheRetention,
        uses_two_slot_kv: bool,
    ) -> Option<u8> {
        if !uses_two_slot_kv || matches!(retention, CacheRetention::None) {
            None
        } else if matches!(intent, ModelIntent::EditPredict) {
            Some(0)
        } else {
            Some(1)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_compute_receipt(
        receipt_id: [u8; 16],
        idempotency_key: [u8; 16],
        request_digest: [u8; 32],
        intent: ModelIntent,
        retention: CacheRetention,
        uses_two_slot_kv: bool,
        active_device: Option<&str>,
        kv_backend: Option<&str>,
        kv_quant: Option<&str>,
        kv_cache_bytes: Option<u64>,
        last_usage: Option<&srx_llm::LlmUsage>,
        gateway_meta: Option<&srx_proto::GatewayResponseMeta>,
        verified_attestation: Option<&srx_proto::SignedRouteAttestation>,
        elapsed_ms: u64,
        created_ns: i64,
        finops_ctx: &ReceiptFinOpsCtx<'_>,
    ) -> ComputeReceiptDto {
        let kv_slot_id = resolve_kv_slot_id(intent, retention, uses_two_slot_kv);
        let prefix_hash_hex = hex_bytes_32(&request_digest);
        let mut ext_obj = match last_usage {
            Some(u) => serde_json::json!({
                "active_device": active_device,
                "cache_creation_input_tokens": u.cache_creation_input_tokens,
                "cache_miss_reason": u.cache_miss_reason,
                "cached_input_tokens": u.cached_input_tokens,
                "input_tokens": u.input_tokens,
                "kv_backend": kv_backend,
                "kv_cache_bytes": kv_cache_bytes,
                "kv_quant": kv_quant,
                "kv_slot_id": kv_slot_id,
                "output_tokens": u.output_tokens,
                "prefix_hash_hex": prefix_hash_hex,
            }),
            None => serde_json::json!({
                "active_device": active_device,
                "kv_backend": kv_backend,
                "kv_cache_bytes": kv_cache_bytes,
                "kv_quant": kv_quant,
                "kv_slot_id": kv_slot_id,
                "prefix_hash_hex": prefix_hash_hex,
            }),
        };
        if (gateway_meta.is_some() || verified_attestation.is_some())
            && let Some(map) = ext_obj.as_object_mut()
        {
            let mut gw_obj = if let Some(gm) = gateway_meta {
                let att_sha256 = gm.route_attestation_raw.as_deref().map(|raw| {
                    let digest: [u8; 32] = Sha256::digest(raw.as_bytes()).into();
                    hex_bytes_32(&digest)
                });
                let limit_kind_str = gm.limit_kind.map(|w| match w {
                    srx_proto::QuotaWindowKind::Burst => "burst",
                    srx_proto::QuotaWindowKind::Rolling5h => "rolling_5h",
                    srx_proto::QuotaWindowKind::Rolling7d => "rolling_7d",
                    srx_proto::QuotaWindowKind::Rolling30d => "rolling_30d",
                });
                serde_json::json!({
                    "attestation_verified": verified_attestation.is_some(),
                    "cost_micros": gm.cost_micros,
                    "limit_kind": limit_kind_str,
                    "quota_state": gm.quota_state,
                    "route_attestation_sha256": att_sha256,
                    "sticky_hit": gm.sticky_hit,
                    "upstream_provider": gm.upstream_provider,
                    "zdr_assurance": gm.zdr_assurance,
                })
            } else {
                serde_json::json!({
                    "attestation_verified": verified_attestation.is_some(),
                })
            };
            if let Some(att) = verified_attestation
                && let Some(gw_map) = gw_obj.as_object_mut()
            {
                gw_map.insert(
                    "route_attestation_key_id".to_owned(),
                    serde_json::Value::String(att.key_id.clone()),
                );
                gw_map.insert(
                    "route_attestation_jcs".to_owned(),
                    serde_json::Value::String(att.payload.canonical_jcs_json()),
                );
                gw_map.insert(
                    "zdr_contract_id".to_owned(),
                    serde_json::Value::String(att.payload.zdr_contract_id.clone()),
                );
                gw_map.insert(
                    "attested_cost_micros".to_owned(),
                    serde_json::Value::from(att.payload.cost_micros),
                );
                gw_map.insert(
                    "attested_cache_hit_tokens".to_owned(),
                    serde_json::Value::from(att.payload.cache_hit_tokens),
                );
            }
            map.insert("gateway".to_owned(), gw_obj);
        }
        let usage_cost = last_usage.map_or(0, |u| u.estimated_usd_micros);
        let cost_micro_usd = if usage_cost > 0 {
            usage_cost
        } else {
            gateway_meta
                .and_then(|g| g.cost_micros)
                .filter(|&c| c > 0)
                .or_else(|| verified_attestation.map(|a| a.payload.cost_micros))
                .unwrap_or(0)
        };
        if let Some(map) = ext_obj.as_object_mut() {
            let estimated = verified_attestation.is_none() && cost_micro_usd > 0;
            let mut seam04 = serde_json::Map::new();
            seam04.insert("schema_ver".to_owned(), serde_json::Value::from(1u32));
            seam04.insert(
                "bucket".to_owned(),
                serde_json::Value::String("llm".to_owned()),
            );
            seam04.insert("estimated".to_owned(), serde_json::Value::Bool(estimated));
            if let Some(cc) = finops_ctx.cost_center.filter(|s| {
                !s.is_empty()
                    && s.len() <= 64
                    && !s.chars().any(|c| c.is_control() || is_unsafe_cli_char(c))
            }) {
                seam04.insert(
                    "cost_center".to_owned(),
                    serde_json::Value::String(cc.to_owned()),
                );
            }
            if let Some(rev) = finops_ctx.pricing_rev.filter(|s| {
                s.len() == 64
                    && s.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            }) {
                seam04.insert(
                    "pricing_rev".to_owned(),
                    serde_json::Value::String(rev.to_owned()),
                );
            }
            if let Some(att_sha) = gateway_meta
                .and_then(|gm| gm.route_attestation_raw.as_deref())
                .map(|raw| {
                    let digest: [u8; 32] = Sha256::digest(raw.as_bytes()).into();
                    hex_bytes_32(&digest)
                })
            {
                seam04.insert(
                    "route_attestation_sha256".to_owned(),
                    serde_json::Value::String(att_sha),
                );
            }
            if let Some(lid) = finops_ctx.spend_lease_id.filter(|s| {
                !s.is_empty()
                    && s.len() <= 128
                    && !s.chars().any(|c| c.is_control() || is_unsafe_cli_char(c))
            }) {
                seam04.insert(
                    "spend_lease_id".to_owned(),
                    serde_json::Value::String(lid.to_owned()),
                );
            }
            if let Some(tp) = finops_ctx
                .trace_ctx
                .and_then(|raw| srx_proto::TraceContext::from_ext_bytes(&raw))
                .and_then(|tc| tc.to_traceparent().ok())
            {
                seam04.insert("traceparent".to_owned(), serde_json::Value::String(tp));
            }
            map.insert(
                "srx_finops_v1".to_owned(),
                serde_json::Value::Object(seam04),
            );

            if finops_ctx.is_local_offload && last_usage.is_some()
                || finops_ctx.spend_lease_halts > 0
            {
                let mut finops = serde_json::Map::new();
                if let Some(m) = finops_ctx.model_id.filter(|s| {
                    !s.is_empty() && !s.chars().any(|c| c.is_control() || is_unsafe_cli_char(c))
                }) {
                    finops.insert(
                        "model_id".to_owned(),
                        serde_json::Value::String(m.to_owned()),
                    );
                }
                if finops_ctx.is_local_offload
                    && let Some(u) = last_usage
                {
                    finops.insert(
                        "mesh_local_offloaded_input_tokens".to_owned(),
                        serde_json::Value::from(u.input_tokens),
                    );
                    finops.insert(
                        "mesh_local_offloaded_output_tokens".to_owned(),
                        serde_json::Value::from(u.output_tokens),
                    );
                    finops.insert(
                        "prefix_cache_hit_tokens".to_owned(),
                        serde_json::Value::from(u.cached_input_tokens),
                    );
                }
                if finops_ctx.spend_lease_halts > 0 {
                    finops.insert(
                        "spend_lease_halts".to_owned(),
                        serde_json::Value::from(finops_ctx.spend_lease_halts),
                    );
                }
                if !finops.is_empty() {
                    map.insert("finops".to_owned(), serde_json::Value::Object(finops));
                }
            }
        }
        let ext_jcs = ext_obj.to_string();
        ComputeReceiptDto {
            receipt_id,
            idempotency_key,
            request_digest,
            change_id: [0u8; 16],
            target_id: intent_target_id(intent).to_owned(),
            input_digest: [0u8; 32],
            duration_ms: elapsed_ms,
            llm_ms: elapsed_ms,
            cost_micro_usd,
            ext_jcs,
            created_ns,
        }
    }

    fn uuid_v4_like_bytes(req_id: u64, session: &[u8; 16]) -> Box<[u8; 16]> {
        let mut h = Sha256::new();
        h.update(req_id.to_le_bytes());
        h.update(session);
        h.update(now_ns().to_le_bytes());
        let d = h.finalize();
        let mut out = [0u8; 16];
        out.copy_from_slice(&d[..16]);
        Box::new(out)
    }

    async fn ensure_supervised_worker(
        state: &ServeState,
        model_id: &str,
        intent: ModelIntent,
    ) -> Result<SupervisedTransport, (String, String)> {
        let slot_id = llama_slot_for_intent(intent);
        let (sha256, model_path) =
            if model_id.len() == 64 && model_id.bytes().all(|b| b.is_ascii_hexdigit()) {
                (
                    model_id.to_ascii_lowercase(),
                    state.cas.model_path(&model_id.to_ascii_lowercase()),
                )
            } else {
                state
                    .cas
                    .default_model()
                    .ok_or_else(|| ("bad_request".to_owned(), "no CAS model imported".to_owned()))?
            };
        let sidecar = verify_model(&model_path)
            .map_err(|e| ("weight_digest_mismatch".to_owned(), e.to_string()))?;
        let preferred_dev: Option<String> = state.active_device.lock().ok().and_then(|g| g.clone());
        let cal_store = srx_llm::fit::default_calibration_path()
            .and_then(|cp| srx_llm::fit::CalibrationStore::load(&cp).ok());
        let estimated_mib = srx_llm::fit::predict_fit_calibrated_with_kv_quant(
            &model_path,
            8_192,
            u32::MAX,
            srx_llm::fit::DEFAULT_BANDWIDTH_GB_S,
            preferred_dev.as_deref(),
            state.kv_quant,
            cal_store.as_ref(),
        )
        .map(|e| e.total_mib)
        .unwrap_or_else(|_| estimate_model_mib(sidecar.byte_size, 8_192));
        let now = now_ns();
        let current_mode = state
            .engine_mode
            .lock()
            .map(|g| *g)
            .unwrap_or(LlmEngineMode::Interop);
        let preferred_wid = match current_mode {
            LlmEngineMode::LocalInfer => WORKER_ID_LLM_LOCAL_BYTES,
            LlmEngineMode::Interop => WORKER_ID_LLAMA_SERVER_BYTES,
        };

        let mut res_guard = state.resident.lock().await;
        if let Some(ref r) = *res_guard
            && r.worker_id == preferred_wid
            && r.model_sha256 == sha256
            && now.saturating_add(30_000_000_000) < r.expires_ns
        {
            if r.worker_id == WORKER_ID_LLM_LOCAL_BYTES {
                return Ok(SupervisedTransport::LocalPipe);
            }
            return HyperLocalClient::new(
                r.endpoint_url
                    .clone()
                    .unwrap_or_else(|| "http://localhost".to_owned()),
                EngineKind::LlamaServer,
                r.uds_path.clone(),
                None,
                r.api_key.clone(),
                slot_id,
            )
            .map(|c| {
                SupervisedTransport::Http(Box::new(
                    c.with_backpressure(Arc::clone(&state.backpressure), "gateway"),
                ))
            })
            .map_err(|e| ("llm_unavailable".to_owned(), e.to_string()));
        }

        if let Some(old) = res_guard.take() {
            clear_worker_telemetry(state);
            let _: Result<serde_json::Value, _> = state
                .client
                .call_json(
                    CMD_SUP_STOP_WORKER,
                    &serde_json::json!({ "worker_id": old.worker_id, "grace_ms": 2000u64 }),
                )
                .await;
            let _: Result<serde_json::Value, _> = state
                .client
                .call_json(
                    CMD_LEASE_RELEASE,
                    &serde_json::json!({ "grant_id": old.grant_id }),
                )
                .await;
            if let Ok(mut g) = state.active_grants.lock() {
                g.remove(&old.worker_id);
            }
        }

        let model_path_str = model_path.to_string_lossy().into_owned();
        if preferred_wid == WORKER_ID_LLM_LOCAL_BYTES {
            let grant =
                request_lease(&state.client, WORKER_ID_LLM_LOCAL_BYTES, estimated_mib, now).await?;
            if let Ok(mut g) = state.active_grants.lock() {
                g.insert(WORKER_ID_LLM_LOCAL_BYTES, grant.grant_id);
            }
            let spawn_res: Result<serde_json::Value, _> = state
                .client
                .call_json(
                    CMD_SUP_SPAWN_LOCAL,
                    &serde_json::json!({ "model_path": model_path_str }),
                )
                .await;
            let load_ok = if spawn_res.is_ok() {
                let load_res: Result<serde_json::Value, _> = state
                    .client
                    .call_json(
                        CMD_WORKER_LOAD,
                        &serde_json::json!({ "model_path": model_path_str }),
                    )
                    .await;
                if load_res.is_err() {
                    let _: Result<serde_json::Value, _> = state
                        .client
                        .call_json(
                            CMD_SUP_STOP_WORKER,
                            &serde_json::json!({ "worker_id": WORKER_ID_LLM_LOCAL_BYTES, "grace_ms": 2000u64 }),
                        )
                        .await;
                }
                load_res.is_ok()
            } else {
                false
            };
            if load_ok {
                *res_guard = Some(ResidentWorker {
                    worker_id: WORKER_ID_LLM_LOCAL_BYTES,
                    model_sha256: sha256,
                    grant_id: grant.grant_id,
                    expires_ns: grant.expires_ns,
                    endpoint_url: None,
                    uds_path: None,
                    api_key: None,
                });
                return Ok(SupervisedTransport::LocalPipe);
            }
            let _: Result<serde_json::Value, _> = state
                .client
                .call_json(
                    CMD_LEASE_RELEASE,
                    &serde_json::json!({ "grant_id": grant.grant_id }),
                )
                .await;
            if let Ok(mut g) = state.active_grants.lock() {
                g.remove(&WORKER_ID_LLM_LOCAL_BYTES);
            }
            clear_worker_telemetry(state);
        }

        // Spawn supervised llama-server (primary in Interop mode, fallback in LocalInfer).
        let grant = request_lease(
            &state.client,
            WORKER_ID_LLAMA_SERVER_BYTES,
            estimated_mib,
            now,
        )
        .await?;
        if let Ok(mut g) = state.active_grants.lock() {
            g.insert(WORKER_ID_LLAMA_SERVER_BYTES, grant.grant_id);
        }
        let spawn_resp: SpawnLlamaResp = match state
            .client
            .call_json(
                CMD_SUP_SPAWN_LLAMA,
                &serde_json::json!({ "model_path": model_path_str }),
            )
            .await
        {
            Ok(resp) => resp,
            Err(err) => {
                let _: Result<serde_json::Value, _> = state
                    .client
                    .call_json(
                        CMD_LEASE_RELEASE,
                        &serde_json::json!({ "grant_id": grant.grant_id }),
                    )
                    .await;
                if let Ok(mut g) = state.active_grants.lock() {
                    g.remove(&WORKER_ID_LLAMA_SERVER_BYTES);
                }
                return Err(("llm_unavailable".to_owned(), err.to_string()));
            }
        };
        let resident = ResidentWorker {
            worker_id: WORKER_ID_LLAMA_SERVER_BYTES,
            model_sha256: sha256,
            grant_id: grant.grant_id,
            expires_ns: grant.expires_ns,
            endpoint_url: spawn_resp.endpoint_url.clone(),
            uds_path: spawn_resp.uds_path.clone().map(PathBuf::from),
            api_key: spawn_resp.api_key.clone(),
        };
        let client = match HyperLocalClient::new(
            resident
                .endpoint_url
                .clone()
                .unwrap_or_else(|| "http://localhost".to_owned()),
            EngineKind::LlamaServer,
            resident.uds_path.clone(),
            None,
            resident.api_key.clone(),
            slot_id,
        ) {
            Ok(c) => c.with_backpressure(Arc::clone(&state.backpressure), "gateway"),
            Err(e) => {
                let _: Result<serde_json::Value, _> = state
                    .client
                    .call_json(
                        CMD_SUP_STOP_WORKER,
                        &serde_json::json!({ "worker_id": WORKER_ID_LLAMA_SERVER_BYTES, "grace_ms": 2000u64 }),
                    )
                    .await;
                let _: Result<serde_json::Value, _> = state
                    .client
                    .call_json(
                        CMD_LEASE_RELEASE,
                        &serde_json::json!({ "grant_id": grant.grant_id }),
                    )
                    .await;
                if let Ok(mut g) = state.active_grants.lock() {
                    g.remove(&WORKER_ID_LLAMA_SERVER_BYTES);
                }
                return Err(("llm_unavailable".to_owned(), e.to_string()));
            }
        };
        *res_guard = Some(resident);
        Ok(SupervisedTransport::Http(Box::new(client)))
    }

    async fn request_lease(
        client: &SrxdWorkerClient,
        holder_id: [u8; 16],
        estimated_mib: u32,
        now_ns: i64,
    ) -> Result<ResourceGrantDto, (String, String)> {
        let req = ResourceRequestDto {
            holder_id,
            task_id: None,
            priority: 2,
            cpu_rss_bytes: 0,
            gpu_vram_bytes: u64::from(estimated_mib).saturating_mul(1_048_576),
            codec_slots: 0,
            ttl_ns: 300_000_000_000,
            parent_grant_id: None,
            enqueued_ns: now_ns,
            pid: None,
            single_gpu_cap: true,
        };
        let grant_opt: Option<ResourceGrantDto> =
            client
                .call_json(CMD_LEASE_REQUEST, &req)
                .await
                .map_err(|e| ("insufficient_memory".to_owned(), e.to_string()))?;
        grant_opt.ok_or_else(|| {
            (
                "insufficient_memory".to_owned(),
                "resource lease denied by srxd".to_owned(),
            )
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use srx_llm::LlmUsage;
        use srx_proto::CacheMissReason;

        #[test]
        fn llama_slot_for_intent_isolates_edit_predict_from_foreground() {
            assert_eq!(llama_slot_for_intent(ModelIntent::EditPredict), 0);
            assert_eq!(llama_slot_for_intent(ModelIntent::Quick), 1);
            assert_eq!(llama_slot_for_intent(ModelIntent::Standard), 1);
            assert_eq!(llama_slot_for_intent(ModelIntent::LocalPrivate), 1);

            assert!(route_uses_two_slot_kv(&RouteDecision::Local(
                RuntimeClass::SupervisedAirgap,
                EngineKind::LlamaServer
            )));
            assert!(route_uses_two_slot_kv(&RouteDecision::Local(
                RuntimeClass::PersonalMeshSupervised,
                EngineKind::LlamaServer
            )));
            assert!(!route_uses_two_slot_kv(&RouteDecision::Local(
                RuntimeClass::DiscoveredBestEffort,
                EngineKind::LlamaServer
            )));
            assert!(!route_uses_two_slot_kv(&RouteDecision::CloudProxy));
        }

        #[test]
        fn compute_receipt_covers_all_intents_with_redacted_cache_telemetry() {
            let digest = [0xabu8; 32];
            let usage = LlmUsage {
                input_tokens: 120,
                cached_input_tokens: 96,
                cache_creation_input_tokens: 24,
                output_tokens: 16,
                cache_miss_reason: Some(CacheMissReason::CacheRetentionNone),
                estimated_usd_micros: 42,
            };

            let r_quick = build_compute_receipt(
                [1u8; 16],
                [2u8; 16],
                digest,
                ModelIntent::Quick,
                CacheRetention::Default,
                true,
                Some("metal"),
                Some("native"),
                Some("Q8_0"),
                Some(4096),
                Some(&usage),
                None,
                None,
                123,
                456,
                &ReceiptFinOpsCtx::default(),
            );
            assert_eq!(r_quick.target_id, "quick");
            assert_eq!(r_quick.cost_micro_usd, 42);
            let j_quick: serde_json::Value = serde_json::from_str(&r_quick.ext_jcs)
                .unwrap_or_else(|e| panic!("invalid ext_jcs: {e}"));
            assert_eq!(j_quick["kv_slot_id"], 1);
            assert_eq!(j_quick["kv_backend"], "native");
            assert_eq!(j_quick["kv_quant"], "Q8_0");
            assert_eq!(j_quick["kv_cache_bytes"], 4096);
            assert_eq!(j_quick["cached_input_tokens"], 96);
            assert_eq!(j_quick["input_tokens"], 120);
            assert_eq!(j_quick["output_tokens"], 16);
            assert_eq!(j_quick["prefix_hash_hex"].as_str().map(str::len), Some(64));
            assert!(!r_quick.ext_jcs.contains("prompt"));

            let r_eph = build_compute_receipt(
                [3u8; 16],
                [4u8; 16],
                digest,
                ModelIntent::Quick,
                CacheRetention::None,
                true,
                Some("metal"),
                Some("native"),
                Some("Q8_0"),
                Some(4096),
                Some(&usage),
                None,
                None,
                50,
                60,
                &ReceiptFinOpsCtx::default(),
            );
            let j_eph: serde_json::Value = serde_json::from_str(&r_eph.ext_jcs)
                .unwrap_or_else(|e| panic!("invalid ext_jcs: {e}"));
            assert!(j_eph["kv_slot_id"].is_null());

            let r_remote = build_compute_receipt(
                [5u8; 16],
                [6u8; 16],
                digest,
                ModelIntent::EditPredict,
                CacheRetention::Default,
                false,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                10,
                20,
                &ReceiptFinOpsCtx::default(),
            );
            let j_remote: serde_json::Value = serde_json::from_str(&r_remote.ext_jcs)
                .unwrap_or_else(|e| panic!("invalid remote ext_jcs: {e}"));
            assert!(j_remote["kv_quant"].is_null());
            assert_eq!(r_remote.target_id, "edit_predict");
            let j_remote: serde_json::Value = serde_json::from_str(&r_remote.ext_jcs)
                .unwrap_or_else(|e| panic!("invalid ext_jcs: {e}"));
            assert!(j_remote["kv_slot_id"].is_null());

            let gw_meta = srx_proto::GatewayResponseMeta {
                upstream_provider: Some("secondary".to_owned()),
                sticky_hit: Some(false),
                zdr_assurance: Some(srx_proto::ZdrAssurance::ContractualDpaPinned),
                cost_micros: Some(987),
                quota_remaining_micros: Some(50_000),
                quota_reset_at_secs: Some(1_700_000_000),
                quota_state: Some(srx_proto::QuotaBackpressureState::Amber),
                limit_kind: Some(srx_proto::QuotaWindowKind::Rolling5h),
                route_attestation_raw: Some("raw_b64_attestation_secret".to_owned()),
            };
            let r_gw = build_compute_receipt(
                [7u8; 16],
                [8u8; 16],
                digest,
                ModelIntent::Standard,
                CacheRetention::Default,
                false,
                None,
                None,
                None,
                None,
                None,
                Some(&gw_meta),
                None,
                20,
                30,
                &ReceiptFinOpsCtx::default(),
            );
            assert_eq!(r_gw.cost_micro_usd, 987);
            assert!(!r_gw.ext_jcs.contains("raw_b64_attestation_secret"));
            let j_gw: serde_json::Value = serde_json::from_str(&r_gw.ext_jcs)
                .unwrap_or_else(|e| panic!("invalid gw ext_jcs: {e}"));
            assert_eq!(j_gw["gateway"]["attestation_verified"], false);
            assert_eq!(j_gw["gateway"]["upstream_provider"], "secondary");
            assert_eq!(j_gw["gateway"]["sticky_hit"], false);
            assert_eq!(j_gw["gateway"]["quota_state"], "amber");
            assert_eq!(j_gw["gateway"]["limit_kind"], "rolling_5h");
            assert_eq!(j_gw["gateway"]["cost_micros"], 987);
            assert_eq!(
                j_gw["gateway"]["route_attestation_sha256"]
                    .as_str()
                    .map(str::len),
                Some(64)
            );

            let att = srx_proto::SignedRouteAttestation {
                key_id: "gw-k1".to_owned(),
                payload: srx_proto::RouteAttestationPayload {
                    request_id: "req-verified-1".to_owned(),
                    upstream_provider: "together".to_owned(),
                    model_id: "deepseek-ai/DeepSeek-V3".to_owned(),
                    zdr_contract_id: "zdr-dpa-2026".to_owned(),
                    cache_hit_tokens: 128,
                    cost_micros: 1543,
                },
                signature_b64: "c2lnX2I2NF9tdXN0X25vdF9sZWFr".to_owned(),
            };
            let gm_no_cost = srx_proto::GatewayResponseMeta {
                cost_micros: None,
                route_attestation_raw: Some("raw_b64_attestation_secret".to_owned()),
                ..gw_meta
            };
            let r_att = build_compute_receipt(
                [9u8; 16],
                [10u8; 16],
                digest,
                ModelIntent::Standard,
                CacheRetention::Default,
                false,
                None,
                None,
                None,
                None,
                None,
                Some(&gm_no_cost),
                Some(&att),
                25,
                35,
                &ReceiptFinOpsCtx::default(),
            );
            assert_eq!(r_att.cost_micro_usd, 1543);
            assert!(!r_att.ext_jcs.contains("raw_b64_attestation_secret"));
            assert!(!r_att.ext_jcs.contains("c2lnX2I2NF9tdXN0X25vdF9sZWFr"));
            let j_att: serde_json::Value = serde_json::from_str(&r_att.ext_jcs)
                .unwrap_or_else(|e| panic!("invalid att ext_jcs: {e}"));
            assert_eq!(j_att["gateway"]["attestation_verified"], true);
            assert_eq!(j_att["gateway"]["route_attestation_key_id"], "gw-k1");
            assert_eq!(
                j_att["gateway"]["route_attestation_jcs"],
                att.payload.canonical_jcs_json()
            );
            assert_eq!(j_att["gateway"]["zdr_contract_id"], "zdr-dpa-2026");
            assert_eq!(j_att["gateway"]["attested_cost_micros"], 1543);
            assert_eq!(j_att["gateway"]["attested_cache_hit_tokens"], 128);

            let rev_hex = "a".repeat(64);
            let mut trace_bytes = [0u8; 24];
            trace_bytes[0] = 0x11;
            trace_bytes[16] = 0x22;
            let finops_ctx = ReceiptFinOpsCtx {
                model_id: Some("gpt-5"),
                cost_center: Some("eng-101"),
                pricing_rev: Some(&rev_hex),
                spend_lease_id: Some("01900000-0000-7000-8000-000000000001"),
                trace_ctx: Some(trace_bytes),
                spend_lease_halts: 1,
                is_local_offload: true,
            };
            let r_fin = build_compute_receipt(
                [11u8; 16],
                [12u8; 16],
                digest,
                ModelIntent::Standard,
                CacheRetention::Default,
                false,
                None,
                None,
                None,
                None,
                Some(&usage),
                Some(&gm_no_cost),
                Some(&att),
                40,
                50,
                &finops_ctx,
            );
            let j_fin: serde_json::Value = serde_json::from_str(&r_fin.ext_jcs)
                .unwrap_or_else(|e| panic!("invalid finops ext_jcs: {e}"));
            let s4 = &j_fin["srx_finops_v1"];
            assert_eq!(s4["schema_ver"], 1);
            assert_eq!(s4["bucket"], "llm");
            assert_eq!(s4["estimated"], false);
            assert_eq!(s4["cost_center"], "eng-101");
            assert_eq!(s4["pricing_rev"], rev_hex);
            assert_eq!(
                s4["route_attestation_sha256"],
                j_fin["gateway"]["route_attestation_sha256"]
            );
            assert_eq!(s4["spend_lease_id"], "01900000-0000-7000-8000-000000000001");
            let tp = s4["traceparent"]
                .as_str()
                .unwrap_or_else(|| panic!("missing traceparent"));
            assert!(srx_proto::TraceContext::parse_traceparent(tp).is_ok());
            assert_eq!(j_fin["finops"]["model_id"], "gpt-5");
            assert_eq!(j_fin["finops"]["mesh_local_offloaded_input_tokens"], 120);
            assert_eq!(j_fin["finops"]["mesh_local_offloaded_output_tokens"], 16);
            assert_eq!(j_fin["finops"]["prefix_cache_hit_tokens"], 96);
            assert_eq!(j_fin["finops"]["spend_lease_halts"], 1);
            assert!(!r_fin.ext_jcs.contains("raw_b64_attestation_secret"));
            assert!(!r_fin.ext_jcs.contains("prompt"));
        }

        #[test]
        fn local_crash_breaker_trips_at_threshold_within_window_and_resets() {
            let mut b = LocalCrashBreaker::default();
            assert!(!b.record_crash(10_000_000_000));
            assert!(b.record_crash(40_000_000_000));
            assert!(b.reset());
            assert!(!b.reset());

            assert!(!b.record_crash(100_000_000_000));
            assert!(!b.record_crash(170_000_000_000));
            assert!(b.record_crash(200_000_000_000));
        }

        #[test]
        fn supervised_engine_slug_reflects_resident_and_mode() {
            assert_eq!(
                supervised_engine_slug(Some(WORKER_ID_LLM_LOCAL_BYTES), LlmEngineMode::Interop),
                "srx-llm-local"
            );
            assert_eq!(
                supervised_engine_slug(
                    Some(WORKER_ID_LLAMA_SERVER_BYTES),
                    LlmEngineMode::LocalInfer
                ),
                "llama-server"
            );
            assert_eq!(
                supervised_engine_slug(None, LlmEngineMode::LocalInfer),
                "srx-llm-local"
            );
            assert_eq!(
                supervised_engine_slug(None, LlmEngineMode::Interop),
                "llama-server"
            );
        }

        #[test]
        fn foreground_cancel_map_preempts_all_and_preserves_sibling_on_cleanup() {
            let fg_cancels = Mutex::new(HashMap::new());
            let router = Mutex::new(RouterState::default());
            let tok1 = CancelToken::new();
            let tok2 = CancelToken::new();
            let tok3 = CancelToken::new();
            let wrong_tok = CancelToken::new();

            if let Ok(mut m) = fg_cancels.lock() {
                m.insert(1, tok1.clone());
                m.insert(2, tok2.clone());
            }

            remove_matching_cancel(&fg_cancels, 1, &wrong_tok);
            assert!(
                fg_cancels.lock().ok().is_some_and(|m| m.contains_key(&1)),
                "mismatched token must not remove entry"
            );

            remove_matching_cancel(&fg_cancels, 1, &tok1);
            assert!(
                fg_cancels
                    .lock()
                    .ok()
                    .is_some_and(|m| !m.contains_key(&1) && m.contains_key(&2))
            );
            assert!(!tok2.is_cancelled());

            if let Ok(mut m) = fg_cancels.lock() {
                m.insert(3, tok3.clone());
            }

            assert_eq!(cancel_all_foreground(&fg_cancels, &router), 2);
            assert!(tok2.is_cancelled());
            assert!(tok3.is_cancelled());
            assert!(fg_cancels.lock().ok().is_some_and(|m| m.is_empty()));
        }

        #[test]
        fn accumulate_stream_usage_merges_usage_and_timings_chunks() {
            let mut acc: Option<srx_llm::LlmUsage> = None;
            let first = srx_llm::LlmUsage {
                input_tokens: 1_200,
                cached_input_tokens: 900,
                cache_creation_input_tokens: 200,
                output_tokens: 0,
                cache_miss_reason: Some(srx_llm::CacheMissReason::AccountRotated),
                estimated_usd_micros: 0,
            };
            let second = srx_llm::LlmUsage {
                input_tokens: 0,
                cached_input_tokens: 0,
                cache_creation_input_tokens: 0,
                output_tokens: 48,
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            };
            accumulate_stream_usage(&mut acc, &first);
            accumulate_stream_usage(&mut acc, &second);
            let merged = acc.unwrap_or_else(|| panic!("expected merged usage"));
            assert_eq!(merged.input_tokens, 1_200);
            assert_eq!(merged.cached_input_tokens, 900);
            assert_eq!(merged.cache_creation_input_tokens, 200);
            assert_eq!(merged.output_tokens, 48);
            assert_eq!(
                merged.cache_miss_reason,
                Some(srx_llm::CacheMissReason::AccountRotated)
            );
        }

        #[test]
        fn infer_error_code_maps_gateway_security_and_quota_errors_precisely() {
            assert_eq!(
                infer_error_code(&LlmError::StreamCancelled),
                "stream_cancelled"
            );
            assert_eq!(
                infer_error_code(&LlmError::RouteAttestationInvalid {
                    detail: "bad sig".to_owned()
                }),
                "route_attestation_invalid"
            );
            assert_eq!(
                infer_error_code(&LlmError::QuotaWindowExhausted {
                    window: QuotaWindowKind::Rolling7d,
                    reset_at_ns: 1_800_000_000_000_000_000
                }),
                "quota_window_exhausted"
            );
            assert_eq!(
                infer_error_code(&LlmError::RateLimited {
                    retry_after_ms: 500
                }),
                "rate_limited"
            );
            assert_eq!(
                infer_error_code(&LlmError::BillingExhausted),
                "billing_exhausted"
            );
            assert_eq!(
                infer_error_code(&LlmError::PermissionDenied { status: 403 }),
                "permission_denied"
            );
            assert_eq!(infer_error_code(&LlmError::AirgapBlocked), "airgap_blocked");
            assert_eq!(
                infer_error_code(&LlmError::DynamicAggregatorSuffixBlocked {
                    model_id: "m:fastest".to_owned()
                }),
                "dynamic_aggregator_blocked"
            );
            assert_eq!(
                infer_error_code(&LlmError::AvailabilityHold {
                    reason: srx_proto::HoldReason::QuotaExhausted
                }),
                "availability_hold"
            );
            assert_eq!(
                infer_error_code(&LlmError::TransportFailed {
                    detail: "timeout".to_owned()
                }),
                "llm_unavailable"
            );
        }

        #[test]
        fn parse_strict_kv_quant_flag_validates_modes_and_rejects_unknown() {
            assert_eq!(super::super::parse_strict_kv_quant_flag(&[]), Ok(None));
            assert_eq!(
                super::super::parse_strict_kv_quant_flag(&[
                    "--kv-quant".to_owned(),
                    "q8_0".to_owned()
                ]),
                Ok(Some(srx_llm::KvQuantMode::Q8_0))
            );
            assert_eq!(
                super::super::parse_strict_kv_quant_flag(&["--kv-quant=q4_0".to_owned()]),
                Ok(Some(srx_llm::KvQuantMode::Q4_0))
            );
            assert_eq!(
                super::super::parse_strict_kv_quant_flag(&["--kv-quant=f16".to_owned()]),
                Ok(Some(srx_llm::KvQuantMode::F16))
            );
            assert!(
                super::super::parse_strict_kv_quant_flag(&["--kv-quant=fp8".to_owned()]).is_err()
            );
            assert!(
                super::super::parse_strict_kv_quant_flag(&["--kv-quant=q8_0\n".to_owned()])
                    .is_err()
            );
        }
    }
}

fn parse_strict_kv_quant_flag(args: &[String]) -> Result<Option<srx_llm::KvQuantMode>, String> {
    match parse_flag_val(args, "--kv-quant")? {
        Some(raw) => {
            reject_cli_control(raw, "--kv-quant")?;
            srx_llm::KvQuantMode::parse(raw)
                .map(Some)
                .map_err(|e| e.to_string())
        }
        None => Ok(None),
    }
}

#[cfg(all(feature = "local-infer", unix))]
fn resolve_stage_kv_quant(args: &[String]) -> Result<srx_llm::kv::KvQuant, String> {
    use srx_llm::KvQuantMode;
    use srx_llm::kv::KvQuant;
    match parse_strict_kv_quant_flag(args)? {
        Some(KvQuantMode::F16) => Ok(KvQuant::Uncompressed),
        Some(KvQuantMode::Q8_0) => Ok(KvQuant::Q8_0),
        Some(KvQuantMode::Q4_0) => Ok(KvQuant::Q4_0),
        None => Ok(srx_llm::kv::parse_kv_quant_env()),
    }
}

#[cfg(all(feature = "local-infer", unix))]
fn run_serve_stage(args: &[String]) -> Result<(), String> {
    use candle_core::quantized::gguf_file;
    use candle_core::{DType, Device};
    use srx_llm::kv::KvSlot;
    use srx_llm::{
        GqaStage, GqaStageSession, bind_stage_session_uds, serve_stage_session_listener,
    };
    use srx_proto::PipelineStagePlan;
    use std::fs;
    use std::io::{BufReader, Write};
    use std::path::Component;
    use std::sync::atomic::AtomicBool;

    let gguf_raw =
        parse_flag_val(args, "--gguf")?.ok_or_else(|| "missing required --gguf".to_owned())?;
    reject_cli_control(gguf_raw, "--gguf")?;
    if gguf_raw.is_empty() {
        return Err("--gguf must not be empty".to_owned());
    }
    let gguf_path = PathBuf::from(gguf_raw);
    if gguf_path
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("--gguf must not contain parent traversal".to_owned());
    }
    let kv_quant = resolve_stage_kv_quant(args)?;
    let (file, _) =
        srx_llm::open_verified_regular_readonly(&gguf_path, "--gguf").map_err(|e| e.to_string())?;

    let parse_req_u16 = |flag: &str| -> Result<u16, String> {
        let raw = parse_flag_val(args, flag)?.ok_or_else(|| format!("missing required {flag}"))?;
        reject_cli_control(raw, flag)?;
        raw.parse::<u16>()
            .map_err(|_| format!("invalid {flag} '{raw}'"))
    };
    let stage_index = parse_req_u16("--stage-index")?;
    let stage_count = parse_req_u16("--stage-count")?;
    let start_layer = parse_req_u16("--start-layer")?;
    let end_layer = parse_req_u16("--end-layer")?;
    if stage_count == 0 {
        return Err("--stage-count must be greater than zero".to_owned());
    }
    if stage_index >= stage_count {
        return Err(format!(
            "--stage-index {stage_index} must be less than --stage-count {stage_count}"
        ));
    }
    if start_layer >= end_layer {
        return Err(format!(
            "--start-layer {start_layer} must be less than --end-layer {end_layer}"
        ));
    }

    let sock_raw = parse_flag_val(args, "--tensor-sock")?
        .ok_or_else(|| "missing required --tensor-sock".to_owned())?;
    reject_cli_control(sock_raw, "--tensor-sock")?;
    if sock_raw.is_empty() {
        return Err("--tensor-sock must not be empty".to_owned());
    }
    let tensor_sock = PathBuf::from(sock_raw);
    if tensor_sock
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("--tensor-sock must not contain parent traversal".to_owned());
    }
    if let Ok(meta) = fs::symlink_metadata(&tensor_sock)
        && meta.file_type().is_symlink()
    {
        return Err(format!(
            "--tensor-sock must not be a symlink: {}",
            tensor_sock.display()
        ));
    }

    let group_size: u16 = match parse_flag_val(args, "--group-size")? {
        Some(raw) => {
            reject_cli_control(raw, "--group-size")?;
            let gs = raw
                .parse::<u16>()
                .map_err(|_| format!("invalid --group-size '{raw}'"))?;
            if gs == 0 {
                return Err("--group-size must be greater than zero".to_owned());
            }
            gs
        }
        None => 32,
    };

    let device_raw = parse_flag_val(args, "--device")?.unwrap_or("cpu");
    reject_cli_control(device_raw, "--device")?;
    let device = match device_raw.to_ascii_lowercase().as_str() {
        "cpu" => Device::Cpu,
        "metal" => {
            #[cfg(feature = "local-infer-metal")]
            {
                Device::new_metal(0).map_err(|e| format!("open metal device: {e}"))?
            }
            #[cfg(not(feature = "local-infer-metal"))]
            {
                return Err("metal device requires feature local-infer-metal".to_owned());
            }
        }
        other => {
            return Err(format!(
                "invalid --device '{other}': expected 'cpu' or 'metal'"
            ));
        }
    };

    let max_ctx: Option<usize> = match parse_flag_val(args, "--max-ctx")? {
        Some(raw) => {
            reject_cli_control(raw, "--max-ctx")?;
            let ctx = raw
                .parse::<usize>()
                .map_err(|_| format!("invalid --max-ctx '{raw}'"))?;
            if ctx == 0 {
                return Err("--max-ctx must be greater than zero".to_owned());
            }
            Some(ctx)
        }
        None => None,
    };

    let mut reader = BufReader::new(file);
    let ct = gguf_file::Content::read(&mut reader)
        .map_err(|e| format!("read gguf header {}: {e}", gguf_path.display()))?;
    let arch = match ct.metadata.get("general.architecture") {
        Some(gguf_file::Value::String(s)) if !s.is_empty() => s.to_ascii_lowercase(),
        _ => return Err("missing or invalid general.architecture in gguf metadata".to_owned()),
    };

    let ring = args.iter().any(|a| a == "--ring");
    let plan = PipelineStagePlan {
        stage_index,
        stage_count,
        start_layer,
        end_layer,
        owns_embedding: stage_index == 0,
        owns_lm_head: if ring {
            stage_index == 0
        } else {
            stage_index.saturating_add(1) == stage_count
        },
    };
    let stage = GqaStage::from_gguf_stage(&arch, &ct, &mut reader, plan, &device)
        .map_err(|e| format!("load gguf stage {stage_index}: {e}"))?;
    let eff_ctx = max_ctx
        .unwrap_or_else(|| stage.spec().context_length.min(4_096))
        .min(stage.spec().context_length)
        .min(stage.max_rope_len())
        .max(1);
    let kv_dtype = if device.is_metal() {
        DType::F16
    } else {
        DType::F32
    };
    let kv = KvSlot::new_with_quant(
        stage.local_layer_count(),
        stage.spec().head_count_kv,
        stage.spec().head_dim,
        eff_ctx,
        kv_dtype,
        kv_quant,
        device.clone(),
    );
    let mut session = GqaStageSession::new(stage, kv, group_size)?;
    let listener = bind_stage_session_uds(&tensor_sock)?;
    println!(
        "{}",
        serde_json::json!({
            "ready": true,
            "arch": arch,
            "stage_index": stage_index,
            "stage_count": stage_count,
            "start_layer": start_layer,
            "end_layer": end_layer,
            "ring": ring,
            "kv_quant": session.kv().quant_label(),
            "tensor_sock": tensor_sock.to_string_lossy(),
        })
    );
    std::io::stdout()
        .flush()
        .map_err(|e| format!("flush serve-stage ready line: {e}"))?;
    let shutdown = AtomicBool::new(false);
    serve_stage_session_listener(&mut session, listener, &tensor_sock, &shutdown)
}

#[cfg(not(all(feature = "local-infer", unix)))]
fn run_serve_stage(_args: &[String]) -> Result<(), String> {
    Err("serve-stage requires a Unix build with feature local-infer".to_owned())
}

#[cfg(all(feature = "local-infer", unix))]
fn run_pipe_run(args: &[String]) -> Result<(), String> {
    use candle_core::quantized::gguf_file;
    use candle_core::{DType, Device};
    use srx_llm::kv::KvSlot;
    use srx_llm::{
        ArchSpec, GqaModel, GqaStage, GqaStageSession, SrxtFrame, SrxtFrameKind,
        decode_final_logits_wire, read_srxt_frame, write_srxt_frame,
    };
    use srx_proto::PipelineStagePlan;
    use std::fs;
    use std::io::BufReader;
    use std::os::unix::net::UnixStream;
    use std::path::{Component, Path};
    use std::time::{Duration, Instant};

    const MAX_REMOTE_STAGES: usize = 16;
    const MAX_PROMPT_TOKENS: usize = 4_096;
    const MAX_DECODE_STEPS: usize = 256;

    let gguf_raw =
        parse_flag_val(args, "--gguf")?.ok_or_else(|| "missing required --gguf".to_owned())?;
    reject_cli_control(gguf_raw, "--gguf")?;
    if gguf_raw.is_empty() {
        return Err("--gguf must not be empty".to_owned());
    }
    let gguf_path = PathBuf::from(gguf_raw);
    if gguf_path
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("--gguf must not contain parent traversal".to_owned());
    }
    let kv_quant = resolve_stage_kv_quant(args)?;
    let (file, _) =
        srx_llm::open_verified_regular_readonly(&gguf_path, "--gguf").map_err(|e| e.to_string())?;

    let mut stage_specs: Vec<(u16, u16, PathBuf)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let raw_spec = if args[i] == "--stage-spec" {
            let v = args
                .get(i + 1)
                .ok_or_else(|| "missing value for --stage-spec".to_owned())?;
            i += 2;
            Some(v.as_str())
        } else if let Some(v) = args[i].strip_prefix("--stage-spec=") {
            i += 1;
            Some(v)
        } else {
            i += 1;
            None
        };
        if let Some(raw) = raw_spec {
            reject_cli_control(raw, "--stage-spec")?;
            let mut parts = raw.splitn(3, ':');
            let start_s = parts
                .next()
                .ok_or_else(|| format!("invalid --stage-spec '{raw}'"))?;
            let end_s = parts
                .next()
                .ok_or_else(|| format!("invalid --stage-spec '{raw}'"))?;
            let sock_s = parts
                .next()
                .ok_or_else(|| format!("invalid --stage-spec '{raw}'"))?;
            let start: u16 = start_s
                .parse()
                .map_err(|_| format!("invalid stage start layer '{start_s}'"))?;
            let end: u16 = end_s
                .parse()
                .map_err(|_| format!("invalid stage end layer '{end_s}'"))?;
            if start >= end {
                return Err(format!(
                    "--stage-spec start {start} must be less than end {end}"
                ));
            }
            if sock_s.is_empty() {
                return Err("--stage-spec socket path must not be empty".to_owned());
            }
            let sock = PathBuf::from(sock_s);
            if sock.components().any(|c| matches!(c, Component::ParentDir)) {
                return Err("--stage-spec socket must not contain parent traversal".to_owned());
            }
            if let Ok(meta) = fs::symlink_metadata(&sock)
                && meta.file_type().is_symlink()
            {
                return Err(format!(
                    "--stage-spec socket must not be a symlink: {}",
                    sock.display()
                ));
            }
            stage_specs.push((start, end, sock));
            if stage_specs.len() > MAX_REMOTE_STAGES {
                return Err(format!(
                    "--stage-spec count exceeds cap {MAX_REMOTE_STAGES}"
                ));
            }
        }
    }
    if stage_specs.is_empty() {
        return Err("at least one --stage-spec <start:end:sock> is required".to_owned());
    }

    let tokens_opt = parse_flag_val(args, "--tokens")?;
    let prompt_opt = parse_flag_val(args, "--prompt")?;
    if tokens_opt.is_some() && prompt_opt.is_some() {
        return Err("pass either --tokens or --prompt, not both".to_owned());
    }
    if tokens_opt.is_none() && prompt_opt.is_none() {
        return Err("missing required --tokens or --prompt".to_owned());
    }
    const MAX_PROMPT_BYTES: usize = 65_536;
    let prompt_text_opt: Option<String> = match prompt_opt {
        Some(raw) => {
            if raw.is_empty() {
                return Err("--prompt must not be empty".to_owned());
            }
            if raw.len() > MAX_PROMPT_BYTES {
                return Err(format!("--prompt exceeds cap {MAX_PROMPT_BYTES} bytes"));
            }
            if raw.chars().any(|c| {
                (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) || is_unsafe_cli_char(c)
            }) {
                return Err("control or bidi character rejected in --prompt".to_owned());
            }
            Some(raw.to_owned())
        }
        None => None,
    };
    let mut raw_tokens_from_cli: Vec<u32> = Vec::new();
    if let Some(tokens_raw) = tokens_opt {
        reject_cli_control(tokens_raw, "--tokens")?;
        for tok in tokens_raw.split(',') {
            let t = tok.trim();
            if t.is_empty() {
                continue;
            }
            let id: u32 = t
                .parse()
                .map_err(|_| format!("invalid token id '{t}' in --tokens"))?;
            raw_tokens_from_cli.push(id);
            if raw_tokens_from_cli.len() > MAX_PROMPT_TOKENS {
                return Err(format!("--tokens length exceeds cap {MAX_PROMPT_TOKENS}"));
            }
        }
        if raw_tokens_from_cli.is_empty() {
            return Err("--tokens must contain at least one token id".to_owned());
        }
    }

    let steps: usize = match parse_flag_val(args, "--steps")? {
        Some(raw) => {
            reject_cli_control(raw, "--steps")?;
            let n: usize = raw
                .parse()
                .map_err(|_| format!("invalid --steps '{raw}'"))?;
            if n > MAX_DECODE_STEPS {
                return Err(format!("--steps exceeds cap {MAX_DECODE_STEPS}"));
            }
            n
        }
        None => 1,
    };
    let group_size: u16 = match parse_flag_val(args, "--group-size")? {
        Some(raw) => {
            reject_cli_control(raw, "--group-size")?;
            let gs: u16 = raw
                .parse()
                .map_err(|_| format!("invalid --group-size '{raw}'"))?;
            if gs == 0 {
                return Err("--group-size must be greater than zero".to_owned());
            }
            gs
        }
        None => 32,
    };
    let device_raw = parse_flag_val(args, "--device")?.unwrap_or("cpu");
    reject_cli_control(device_raw, "--device")?;
    let device = match device_raw.to_ascii_lowercase().as_str() {
        "cpu" => Device::Cpu,
        "metal" => {
            #[cfg(feature = "local-infer-metal")]
            {
                Device::new_metal(0).map_err(|e| format!("open metal device: {e}"))?
            }
            #[cfg(not(feature = "local-infer-metal"))]
            {
                return Err("metal device requires feature local-infer-metal".to_owned());
            }
        }
        other => {
            return Err(format!(
                "invalid --device '{other}': expected 'cpu' or 'metal'"
            ));
        }
    };
    let max_ctx: Option<usize> = match parse_flag_val(args, "--max-ctx")? {
        Some(raw) => {
            reject_cli_control(raw, "--max-ctx")?;
            let ctx: usize = raw
                .parse()
                .map_err(|_| format!("invalid --max-ctx '{raw}'"))?;
            if ctx == 0 {
                return Err("--max-ctx must be greater than zero".to_owned());
            }
            Some(ctx)
        }
        None => None,
    };
    let grammar_opt: Option<GrammarConstraint> = match parse_flag_val(args, "--grammar")? {
        Some(raw) => {
            const MAX_GRAMMAR_BYTES: usize = 65_536;
            if raw.is_empty() {
                return Err("--grammar must not be empty".to_owned());
            }
            if raw.len() > MAX_GRAMMAR_BYTES {
                return Err(format!("--grammar exceeds cap {MAX_GRAMMAR_BYTES} bytes"));
            }
            if raw.chars().any(|c| {
                (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) || is_unsafe_cli_char(c)
            }) {
                return Err("control or bidi character rejected in --grammar".to_owned());
            }
            let parsed = if raw == "json-object" {
                GrammarConstraint::JsonObject
            } else if let Some(schema) = raw.strip_prefix("json-schema:") {
                if schema.trim().is_empty() {
                    return Err("--grammar json-schema: payload must not be empty".to_owned());
                }
                GrammarConstraint::JsonSchema(schema.to_owned())
            } else if let Some(rules) = raw
                .strip_prefix("lark:")
                .or_else(|| raw.strip_prefix("ebnf:"))
            {
                if rules.trim().is_empty() {
                    return Err("--grammar lark:/ebnf: rules must not be empty".to_owned());
                }
                GrammarConstraint::Ebnf(rules.to_owned())
            } else {
                return Err(format!(
                    "invalid --grammar '{raw}': expected json-object, json-schema:<json>, or lark:<rules>"
                ));
            };
            if prompt_text_opt.is_none() {
                return Err("--grammar requires --prompt to load the GGUF tokenizer".to_owned());
            }
            Some(parsed)
        }
        None => None,
    };

    let ring = args.iter().any(|a| a == "--ring");
    let ignore_eos = args.iter().any(|a| a == "--ignore-eos");
    let verify_full = args.iter().any(|a| a == "--verify-full");
    let as_json = args.iter().any(|a| a == "--json");

    let mut reader = BufReader::new(file);
    let ct = gguf_file::Content::read(&mut reader)
        .map_err(|e| format!("read gguf header {}: {e}", gguf_path.display()))?;
    let arch = match ct.metadata.get("general.architecture") {
        Some(gguf_file::Value::String(s)) if !s.is_empty() => s.to_ascii_lowercase(),
        _ => return Err("missing or invalid general.architecture in gguf metadata".to_owned()),
    };
    let spec = ArchSpec::from_gguf(&arch, &ct).map_err(|e| format!("parse arch spec: {e}"))?;

    let meta_token_u32 = |key: &str| -> Option<u32> {
        match ct.metadata.get(key)? {
            gguf_file::Value::U32(v) => Some(*v),
            gguf_file::Value::I32(v) => u32::try_from(*v).ok(),
            gguf_file::Value::U64(v) => u32::try_from(*v).ok(),
            gguf_file::Value::I64(v) => u32::try_from(*v).ok(),
            _ => None,
        }
    };
    let bos_token_id = meta_token_u32("tokenizer.ggml.bos_token_id");
    let eos_token_id = meta_token_u32("tokenizer.ggml.eos_token_id");

    let (tokenizer_opt, prompt_tokens): (Option<tokenizers::Tokenizer>, Vec<u32>) =
        if let Some(ref prompt_text) = prompt_text_opt {
            use candle_core::quantized::tokenizer::TokenizerFromGguf;
            let tok = tokenizers::Tokenizer::from_gguf(&ct)
                .map_err(|e| format!("load gguf tokenizer: {e}"))?;
            let enc = tok
                .encode(prompt_text.as_str(), false)
                .map_err(|e| format!("encode --prompt: {e}"))?;
            let mut ids: Vec<u32> = enc.get_ids().to_vec();
            if let Some(bos) = bos_token_id
                && ids.first() != Some(&bos)
            {
                ids.insert(0, bos);
            }
            if ids.is_empty() {
                return Err("--prompt encoded to zero tokens".to_owned());
            }
            if ids.len() > MAX_PROMPT_TOKENS {
                return Err(format!("--prompt exceeds cap {MAX_PROMPT_TOKENS} tokens"));
            }
            (Some(tok), ids)
        } else {
            (None, raw_tokens_from_cli)
        };

    let stage_count = u16::try_from(stage_specs.len() + 1)
        .map_err(|_| "stage count exceeds u16::MAX".to_owned())?;
    let stage0_end = stage_specs[0].0;
    if stage0_end == 0 {
        return Err("stage 0 must own at least 1 layer".to_owned());
    }
    let stage0_plan = PipelineStagePlan {
        stage_index: 0,
        stage_count,
        start_layer: 0,
        end_layer: stage0_end,
        owns_embedding: true,
        owns_lm_head: ring,
    };
    let mut remote_plans: Vec<(PipelineStagePlan, PathBuf)> = Vec::with_capacity(stage_specs.len());
    let mut prev_end = stage0_end;
    for (idx, (start, end, sock)) in stage_specs.into_iter().enumerate() {
        if start != prev_end {
            return Err(format!(
                "non-contiguous stage boundary: expected start_layer {prev_end}, got {start}"
            ));
        }
        let stage_index =
            u16::try_from(idx + 1).map_err(|_| "stage index exceeds u16::MAX".to_owned())?;
        remote_plans.push((
            PipelineStagePlan {
                stage_index,
                stage_count,
                start_layer: start,
                end_layer: end,
                owns_embedding: false,
                owns_lm_head: !ring && stage_index.saturating_add(1) == stage_count,
            },
            sock,
        ));
        prev_end = end;
    }
    if usize::from(prev_end) != spec.block_count {
        return Err(format!(
            "stage topology ends at layer {prev_end}, model has {} layers",
            spec.block_count
        ));
    }

    let stage0 = GqaStage::from_gguf_stage(&arch, &ct, &mut reader, stage0_plan, &device)
        .map_err(|e| format!("load gguf stage 0: {e}"))?;
    let eff_ctx = max_ctx
        .unwrap_or_else(|| spec.context_length.min(4_096))
        .min(spec.context_length)
        .min(stage0.max_rope_len())
        .max(1);
    let kv_dtype = if device.is_metal() {
        DType::F16
    } else {
        DType::F32
    };
    let kv0 = KvSlot::new_with_quant(
        stage0.local_layer_count(),
        spec.head_count_kv,
        spec.head_dim,
        eff_ctx,
        kv_dtype,
        kv_quant,
        device.clone(),
    );
    let mut s0 = GqaStageSession::new(stage0, kv0, group_size)?;

    let io_timeout = Duration::from_secs(30);
    let call_stage = |sock: &Path, frame: &SrxtFrame| -> Result<SrxtFrame, String> {
        let mut stream = UnixStream::connect(sock)
            .map_err(|e| format!("connect stage socket {}: {e}", sock.display()))?;
        let _ = stream.set_read_timeout(Some(io_timeout));
        let _ = stream.set_write_timeout(Some(io_timeout));
        write_srxt_frame(&mut stream, frame)?;
        read_srxt_frame(&mut stream)
    };
    let argmax = |xs: &[f32]| -> Result<u32, String> {
        let (idx, _) = xs
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or_else(|| "empty logits".to_owned())?;
        u32::try_from(idx).map_err(|_| "argmax index exceeds u32::MAX".to_owned())
    };
    let run_remote_chain = |stage0_ref: &GqaStageSession,
                            first_wire: Vec<u8>,
                            wire_bytes_total: &mut u64|
     -> Result<Vec<f32>, String> {
        let mut wire = first_wire;
        for (idx, (plan, sock)) in remote_plans.iter().enumerate() {
            *wire_bytes_total = wire_bytes_total.saturating_add(wire.len() as u64);
            let resp = call_stage(
                sock,
                &SrxtFrame {
                    kind: SrxtFrameKind::ActivationChunk,
                    flags: 0,
                    payload: wire,
                },
            )?;
            *wire_bytes_total = wire_bytes_total.saturating_add(resp.payload.len() as u64);
            let is_last = idx + 1 == remote_plans.len();
            if is_last {
                if ring {
                    if resp.kind != SrxtFrameKind::ActivationChunk {
                        return Err(format!(
                            "ring final stage {} returned unexpected frame {:?}",
                            plan.stage_index, resp.kind
                        ));
                    }
                    return stage0_ref.project_wire_activation_to_logits(&resp.payload);
                }
                if resp.kind != SrxtFrameKind::FinalLogits {
                    return Err(format!(
                        "final stage {} returned unexpected frame {:?}",
                        plan.stage_index, resp.kind
                    ));
                }
                let (st_idx, logits) = decode_final_logits_wire(&resp.payload)?;
                if st_idx != plan.stage_index {
                    return Err(format!(
                        "final logits stage mismatch: expected {}, got {st_idx}",
                        plan.stage_index
                    ));
                }
                return Ok(logits);
            }
            if resp.kind != SrxtFrameKind::ActivationChunk {
                return Err(format!(
                    "intermediate stage {} returned unexpected frame {:?}",
                    plan.stage_index, resp.kind
                ));
            }
            wire = resp.payload;
        }
        Err("remote stage chain is empty".to_owned())
    };

    for (plan, sock) in &remote_plans {
        let payload =
            serde_json::to_vec(plan).map_err(|e| format!("encode StageInit plan: {e}"))?;
        let resp = call_stage(
            sock,
            &SrxtFrame {
                kind: SrxtFrameKind::StageInit,
                flags: 0,
                payload,
            },
        )?;
        if resp.kind != SrxtFrameKind::StageInit || resp.flags != 1 {
            return Err(format!(
                "stage {} rejected StageInit: {:?}",
                plan.stage_index, resp.kind
            ));
        }
        let echoed: PipelineStagePlan = serde_json::from_slice(&resp.payload)
            .map_err(|e| format!("decode StageInit echo: {e}"))?;
        if echoed != *plan {
            return Err(format!(
                "stage {} echoed mismatched StageInit plan",
                plan.stage_index
            ));
        }
    }

    let mut wire_bytes_total: u64 = 0;
    let mut grammar_skipped_hops: u64 = 0;
    let mut generated_tokens: Vec<u32> = Vec::with_capacity(steps + 1);
    let mut prefill_ms = 0.0f64;
    let mut total_decode_ms = 0.0f64;
    let mut decode_steps_done: usize = 0;

    let parser_factory_opt: Option<llguidance::ParserFactory> = match (&grammar_opt, &tokenizer_opt)
    {
        (Some(gc), Some(tok)) => {
            use llguidance::toktrie::{ApproximateTokEnv, TokEnv, TokRxInfo, TokTrie};
            use std::sync::Arc;
            let tok_json_str = tok
                .to_string(false)
                .map_err(|e| format!("serialize gguf tokenizer: {e}"))?;
            let tok_json: serde_json::Value = serde_json::from_str(&tok_json_str)
                .map_err(|e| format!("parse serialized tokenizer json: {e}"))?;
            let mut token_bytes = llguidance::token_bytes_from_tokenizer_json(&tok_json)
                .map_err(|e| format!("extract toktrie token bytes: {e}"))?;
            let tok_vocab = tok.get_vocab_size(true);
            if token_bytes.len() < tok_vocab {
                token_bytes.resize(tok_vocab, Vec::new());
            }
            if token_bytes.is_empty() {
                return Err("gguf tokenizer contains zero tokens".to_owned());
            }
            let vocab_u32 = u32::try_from(token_bytes.len())
                .map_err(|_| "gguf vocab exceeds u32".to_owned())?;
            let eos = eos_token_id.unwrap_or(0).min(vocab_u32.saturating_sub(1));
            let info = TokRxInfo {
                vocab_size: vocab_u32,
                tok_eos: eos,
                tok_bos: bos_token_id.filter(|&id| id < vocab_u32),
                tok_pad: None,
                tok_unk: None,
                tok_end_of_turn: None,
            };
            let trie = TokTrie::from(&info, &token_bytes);
            let tok_env: TokEnv = Arc::new(ApproximateTokEnv::new(trie));
            let mut factory = llguidance::ParserFactory::new_simple(&tok_env)
                .map_err(|e| format!("create llguidance factory: {e}"))?;
            factory.quiet();
            // Validate grammar eagerly before running remote StageInit work.
            let _ = srx_llm::gguf_engine::compile_top_level_grammar(gc)
                .map_err(|e| format!("compile --grammar: {e}"))?
                .ok_or_else(|| "empty grammar".to_owned())?;
            Some(factory)
        }
        _ => None,
    };

    let make_constraint = |factory: &llguidance::ParserFactory,
                           gc: &GrammarConstraint|
     -> Result<llguidance::Constraint, String> {
        let tlg = srx_llm::gguf_engine::compile_top_level_grammar(gc)
            .map_err(|e| format!("compile --grammar: {e}"))?
            .ok_or_else(|| "empty grammar".to_owned())?;
        let parser = factory
            .create_parser(tlg)
            .map_err(|e| format!("create grammar parser: {e}"))?;
        let mut c = llguidance::Constraint::new(parser);
        c.start_without_prompt();
        Ok(c)
    };

    let pick_argmax_vob = |logits: &[f32],
                           mask: &llguidance::toktrie::SimpleVob|
     -> Result<Option<u32>, String> {
        let mut best_id: Option<u32> = None;
        let mut best_val = f32::NEG_INFINITY;
        for (idx, &val) in logits.iter().enumerate() {
            if !val.is_finite() {
                continue;
            }
            let Ok(id) = u32::try_from(idx) else {
                break;
            };
            if (idx < mask.len()) && mask.is_allowed(id) && (best_id.is_none() || val > best_val) {
                best_id = Some(id);
                best_val = val;
            }
        }
        Ok(best_id)
    };

    if let (Some(factory), Some(gc)) = (&parser_factory_opt, &grammar_opt) {
        let mut c = make_constraint(factory, gc)?;
        let max_gen = steps.saturating_add(1);
        let mut pending_tokens = prompt_tokens.clone();
        let mut pos: usize = 0;
        let mut prefill_done = false;
        let mut stop_now = false;

        while generated_tokens.len() < max_gen && !stop_now {
            let step_res = c
                .compute_mask()
                .map_err(|e| format!("grammar compute_mask: {e:?}"))?;
            if step_res.is_stop() {
                break;
            }
            let sampled: Option<u32> = if step_res.unconditional_splice().is_some() {
                grammar_skipped_hops = grammar_skipped_hops.saturating_add(1);
                None
            } else if let Some(ref mask) = step_res.sample_mask {
                if mask.num_set() == 1 {
                    grammar_skipped_hops = grammar_skipped_hops.saturating_add(1);
                    let Some(only) = mask.first_bit_set().and_then(|v| u32::try_from(v).ok())
                    else {
                        break;
                    };
                    Some(only)
                } else {
                    let t0 = Instant::now();
                    let w0 = s0.step_entry_tokens_to_wire(&pending_tokens, pos)?;
                    let logits = run_remote_chain(&s0, w0, &mut wire_bytes_total)?;
                    let ms = t0.elapsed().as_secs_f64() * 1_000.0;
                    if !prefill_done {
                        prefill_ms = ms;
                        prefill_done = true;
                    } else {
                        total_decode_ms += ms;
                    }
                    pos = pos.saturating_add(pending_tokens.len());
                    pending_tokens.clear();
                    let Some(tok) = pick_argmax_vob(&logits, mask)? else {
                        break;
                    };
                    Some(tok)
                }
            } else {
                let t0 = Instant::now();
                let w0 = s0.step_entry_tokens_to_wire(&pending_tokens, pos)?;
                let logits = run_remote_chain(&s0, w0, &mut wire_bytes_total)?;
                let ms = t0.elapsed().as_secs_f64() * 1_000.0;
                if !prefill_done {
                    prefill_ms = ms;
                    prefill_done = true;
                } else {
                    total_decode_ms += ms;
                }
                pos = pos.saturating_add(pending_tokens.len());
                pending_tokens.clear();
                Some(argmax(&logits)?)
            };
            let commit = c
                .commit_token(sampled)
                .map_err(|e| format!("grammar commit_token: {e:?}"))?;
            let emitted: Vec<u32> = if !commit.ff_tokens.is_empty() {
                commit.ff_tokens
            } else if let Some(tok) = sampled {
                vec![tok]
            } else {
                Vec::new()
            };
            for tok in emitted {
                if generated_tokens.len() >= max_gen {
                    stop_now = true;
                    break;
                }
                if !ignore_eos && eos_token_id == Some(tok) {
                    stop_now = true;
                    break;
                }
                generated_tokens.push(tok);
                pending_tokens.push(tok);
            }
            if commit.stop {
                break;
            }
        }
        decode_steps_done = generated_tokens.len().saturating_sub(1);
    } else {
        let pre_start = Instant::now();
        let w0_pre = s0.step_entry_tokens_to_wire(&prompt_tokens, 0)?;
        let pre_logits = run_remote_chain(&s0, w0_pre, &mut wire_bytes_total)?;
        let mut last_tok = argmax(&pre_logits)?;
        prefill_ms = pre_start.elapsed().as_secs_f64() * 1_000.0;
        generated_tokens.push(last_tok);

        let dec_start = Instant::now();
        for step in 0..steps {
            if !ignore_eos && eos_token_id == Some(last_tok) {
                break;
            }
            let pos = prompt_tokens.len() + step;
            let w0 = s0.step_entry_tokens_to_wire(&[last_tok], pos)?;
            let logits = run_remote_chain(&s0, w0, &mut wire_bytes_total)?;
            last_tok = argmax(&logits)?;
            generated_tokens.push(last_tok);
            decode_steps_done += 1;
        }
        total_decode_ms = dec_start.elapsed().as_secs_f64() * 1_000.0;
    }

    let decode_tps = if total_decode_ms > 0.0 && decode_steps_done > 0 {
        (decode_steps_done as f64) / (total_decode_ms / 1_000.0)
    } else {
        0.0
    };

    let mut verified_full_match: Option<bool> = None;
    if verify_full {
        let (full_file, _) = srx_llm::open_verified_regular_readonly(&gguf_path, "--gguf")
            .map_err(|e| format!("reopen --gguf for verify: {e}"))?;
        let mut full_reader = BufReader::new(full_file);
        let full_ct = gguf_file::Content::read(&mut full_reader)
            .map_err(|e| format!("reread gguf for verify: {e}"))?;
        let full = GqaModel::from_gguf(&arch, &full_ct, &mut full_reader, &device)
            .map_err(|e| format!("load full model for verify: {e}"))?;
        let full_ctx = eff_ctx.min(full.max_rope_len()).max(1);
        let mut kv_full = KvSlot::new_with_quant(
            spec.block_count,
            spec.head_count_kv,
            spec.head_dim,
            full_ctx,
            kv_dtype,
            kv_quant,
            device,
        );
        if let (Some(factory), Some(gc)) = (&parser_factory_opt, &grammar_opt) {
            let mut c = make_constraint(factory, gc)?;
            let max_gen = steps.saturating_add(1);
            let mut full_generated: Vec<u32> = Vec::with_capacity(max_gen);
            let mut pending_tokens = prompt_tokens.clone();
            let mut pos: usize = 0;
            let mut stop_now = false;
            while full_generated.len() < max_gen && !stop_now {
                let step_res = c
                    .compute_mask()
                    .map_err(|e| format!("verify grammar compute_mask: {e:?}"))?;
                if step_res.is_stop() {
                    break;
                }
                let sampled: Option<u32> = if step_res.unconditional_splice().is_some() {
                    None
                } else if let Some(ref mask) = step_res.sample_mask {
                    if mask.num_set() == 1 {
                        let Some(only) = mask.first_bit_set().and_then(|v| u32::try_from(v).ok())
                        else {
                            break;
                        };
                        Some(only)
                    } else {
                        let logits = full
                            .forward_last_logits(&mut kv_full, &pending_tokens, pos)
                            .and_then(|t| t.to_vec1::<f32>())
                            .map_err(|e| format!("full grammar verify forward: {e}"))?;
                        pos = pos.saturating_add(pending_tokens.len());
                        pending_tokens.clear();
                        let Some(tok) = pick_argmax_vob(&logits, mask)? else {
                            break;
                        };
                        Some(tok)
                    }
                } else {
                    let logits = full
                        .forward_last_logits(&mut kv_full, &pending_tokens, pos)
                        .and_then(|t| t.to_vec1::<f32>())
                        .map_err(|e| format!("full grammar verify forward: {e}"))?;
                    pos = pos.saturating_add(pending_tokens.len());
                    pending_tokens.clear();
                    Some(argmax(&logits)?)
                };
                let commit = c
                    .commit_token(sampled)
                    .map_err(|e| format!("verify grammar commit_token: {e:?}"))?;
                let emitted: Vec<u32> = if !commit.ff_tokens.is_empty() {
                    commit.ff_tokens
                } else if let Some(tok) = sampled {
                    vec![tok]
                } else {
                    Vec::new()
                };
                for tok in emitted {
                    if full_generated.len() >= max_gen {
                        stop_now = true;
                        break;
                    }
                    if !ignore_eos && eos_token_id == Some(tok) {
                        stop_now = true;
                        break;
                    }
                    full_generated.push(tok);
                    pending_tokens.push(tok);
                }
                if commit.stop {
                    break;
                }
            }
            if full_generated != generated_tokens {
                return Err(format!(
                    "grammar pipeline mismatch: pipeline={generated_tokens:?}, full={full_generated:?}"
                ));
            }
        } else {
            let full_pre = full
                .forward_last_logits(&mut kv_full, &prompt_tokens, 0)
                .and_then(|t| t.to_vec1::<f32>())
                .map_err(|e| format!("full prefill verify: {e}"))?;
            let expected_pre = argmax(&full_pre)?;
            if expected_pre != generated_tokens[0] {
                return Err(format!(
                    "prefill argmax mismatch: pipeline={}, full={expected_pre}",
                    generated_tokens[0]
                ));
            }
            for step in 0..decode_steps_done {
                let pos = prompt_tokens.len() + step;
                let full_step = full
                    .forward_last_logits(&mut kv_full, &[generated_tokens[step]], pos)
                    .and_then(|t| t.to_vec1::<f32>())
                    .map_err(|e| format!("full decode verify step {step}: {e}"))?;
                let expected_tok = argmax(&full_step)?;
                if expected_tok != generated_tokens[step + 1] {
                    return Err(format!(
                        "decode step {step} argmax mismatch: pipeline={}, full={expected_tok}",
                        generated_tokens[step + 1]
                    ));
                }
            }
        }
        verified_full_match = Some(true);
    }

    let decoded_text: Option<String> = match tokenizer_opt {
        Some(ref tok) => Some(
            tok.decode(&generated_tokens, true)
                .map_err(|e| format!("decode generated tokens: {e}"))?,
        ),
        None => None,
    };
    let topology = if ring { "ring" } else { "linear" };

    if as_json {
        let mut out = serde_json::json!({
            "arch": arch,
            "topology": topology,
            "stage_count": stage_count,
            "prompt_len": prompt_tokens.len(),
            "decode_steps": decode_steps_done,
            "generated_tokens": generated_tokens,
            "wire_bytes_total": wire_bytes_total,
            "prefill_ms": prefill_ms,
            "decode_ms": total_decode_ms,
            "decode_tps": decode_tps,
            "verified_full_match": verified_full_match,
        });
        if grammar_opt.is_some()
            && let Some(obj) = out.as_object_mut()
        {
            obj.insert(
                "grammar_skipped_hops".to_owned(),
                serde_json::Value::Number(serde_json::Number::from(grammar_skipped_hops)),
            );
        }
        if let Some(ref text) = decoded_text
            && let Some(obj) = out.as_object_mut()
        {
            obj.insert("text".to_owned(), serde_json::Value::String(text.clone()));
        }
        println!("{out}");
    } else {
        println!(
            "pipe-run arch={arch} topology={topology} stages={stage_count} tokens={generated_tokens:?} wire_bytes={wire_bytes_total} grammar_skipped_hops={grammar_skipped_hops} prefill_ms={prefill_ms:.2} decode_ms={total_decode_ms:.2} decode_tps={decode_tps:.2} verified={verified_full_match:?}"
        );
    }
    Ok(())
}

#[cfg(not(all(feature = "local-infer", unix)))]
fn run_pipe_run(_args: &[String]) -> Result<(), String> {
    Err("pipe-run requires a Unix build with feature local-infer".to_owned())
}

#[cfg(all(feature = "local-infer", unix))]
fn parse_spec_device(raw: &str) -> Result<candle_core::Device, String> {
    use candle_core::Device;
    reject_cli_control(raw, "--device")?;
    match raw.to_ascii_lowercase().as_str() {
        "cpu" => Ok(Device::Cpu),
        "metal" => {
            #[cfg(feature = "local-infer-metal")]
            {
                Device::new_metal(0).map_err(|e| format!("open metal device: {e}"))
            }
            #[cfg(not(feature = "local-infer-metal"))]
            {
                Err("metal device requires feature local-infer-metal".to_owned())
            }
        }
        other => Err(format!(
            "invalid --device '{other}': expected 'cpu' or 'metal'"
        )),
    }
}

#[cfg(all(feature = "local-infer", unix))]
fn hex_encode_32(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

#[cfg(all(feature = "local-infer", unix))]
fn run_serve_verify(args: &[String]) -> Result<(), String> {
    use candle_core::DType;
    use candle_core::quantized::gguf_file;
    use srx_llm::kv::KvSlot;
    use srx_llm::{
        GqaModel, GqaSpecVerifierSession, bind_spec_verifier_uds, gguf_tokenizer_sha256,
        serve_spec_verifier_listener,
    };
    use std::fs;
    use std::io::{BufReader, Write};
    use std::path::Component;
    use std::sync::atomic::AtomicBool;

    let gguf_raw =
        parse_flag_val(args, "--gguf")?.ok_or_else(|| "missing required --gguf".to_owned())?;
    reject_cli_control(gguf_raw, "--gguf")?;
    if gguf_raw.is_empty() {
        return Err("--gguf must not be empty".to_owned());
    }
    let gguf_path = PathBuf::from(gguf_raw);
    if gguf_path
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("--gguf must not contain parent traversal".to_owned());
    }
    let sock_raw = parse_flag_val(args, "--spec-sock")?
        .ok_or_else(|| "missing required --spec-sock".to_owned())?;
    reject_cli_control(sock_raw, "--spec-sock")?;
    if sock_raw.is_empty() {
        return Err("--spec-sock must not be empty".to_owned());
    }
    let spec_sock = PathBuf::from(sock_raw);
    if spec_sock
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("--spec-sock must not contain parent traversal".to_owned());
    }
    if let Ok(meta) = fs::symlink_metadata(&spec_sock)
        && meta.file_type().is_symlink()
    {
        return Err(format!(
            "--spec-sock must not be a symlink: {}",
            spec_sock.display()
        ));
    }

    let device = parse_spec_device(parse_flag_val(args, "--device")?.unwrap_or("cpu"))?;
    let kv_quant = resolve_stage_kv_quant(args)?;
    let max_ctx: Option<usize> = match parse_flag_val(args, "--max-ctx")? {
        Some(raw) => {
            reject_cli_control(raw, "--max-ctx")?;
            let ctx = raw
                .parse::<usize>()
                .map_err(|_| format!("invalid --max-ctx '{raw}'"))?;
            if ctx == 0 {
                return Err("--max-ctx must be greater than zero".to_owned());
            }
            Some(ctx)
        }
        None => None,
    };

    let (file, _) =
        srx_llm::open_verified_regular_readonly(&gguf_path, "--gguf").map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(file);
    let ct = gguf_file::Content::read(&mut reader)
        .map_err(|e| format!("read gguf header {}: {e}", gguf_path.display()))?;
    let arch = match ct.metadata.get("general.architecture") {
        Some(gguf_file::Value::String(s)) if !s.is_empty() => s.to_ascii_lowercase(),
        _ => return Err("missing or invalid general.architecture in gguf metadata".to_owned()),
    };
    let model = GqaModel::from_gguf(&arch, &ct, &mut reader, &device)
        .map_err(|e| format!("load verifier gguf: {e}"))?;
    let tok_sha = gguf_tokenizer_sha256(&ct, model.vocab_size());
    let eff_ctx = max_ctx
        .unwrap_or_else(|| model.spec().context_length.min(4_096))
        .min(model.spec().context_length)
        .min(model.max_rope_len())
        .max(1);
    let kv_dtype = if device.is_metal() {
        DType::F16
    } else {
        DType::F32
    };
    let kv = KvSlot::new_with_quant(
        model.spec().block_count,
        model.spec().head_count_kv,
        model.spec().head_dim,
        eff_ctx,
        kv_dtype,
        kv_quant,
        device,
    );
    let mut session = GqaSpecVerifierSession::new(model, kv, tok_sha);
    let listener = bind_spec_verifier_uds(&spec_sock)?;
    println!(
        "{}",
        serde_json::json!({
            "ready": true,
            "mode": "serve-verify",
            "arch": arch,
            "vocab_size": session.model().vocab_size(),
            "layers": session.model().spec().block_count,
            "max_ctx": eff_ctx,
            "kv_quant": session.kv().quant_label(),
            "tokenizer_sha256": hex_encode_32(&tok_sha),
            "spec_sock": spec_sock.to_string_lossy(),
        })
    );
    std::io::stdout()
        .flush()
        .map_err(|e| format!("flush serve-verify ready line: {e}"))?;
    let shutdown = AtomicBool::new(false);
    serve_spec_verifier_listener(&mut session, listener, &spec_sock, &shutdown)
}

#[cfg(not(all(feature = "local-infer", unix)))]
fn run_serve_verify(_args: &[String]) -> Result<(), String> {
    Err("serve-verify requires a Unix build with feature local-infer".to_owned())
}

#[cfg(all(feature = "local-infer", unix))]
fn run_spec_run(args: &[String]) -> Result<(), String> {
    use candle_core::DType;
    use candle_core::quantized::gguf_file;
    use srx_llm::kv::KvSlot;
    use srx_llm::{
        GqaModel, MAX_FLEET_VERIFIERS, SPEC_FLAG_FRONTIER_SYNC, SPEC_FLAG_OK,
        SPEC_FLAG_VERIFY_BATCH, SPEC_FLAG_VERIFY_GREEDY, SrxmSpecFrame, gguf_tokenizer_sha256,
        read_spec_srxm_frame, write_spec_srxm_frame,
    };
    use srx_proto::{HoldReason, SpecDraftBatchReq, SpecVerifyBatchResp, TokenFrontierSnapshot};
    use std::collections::BTreeSet;
    use std::io::BufReader;
    use std::os::unix::net::UnixStream;
    use std::path::{Component, Path};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    const MAX_PROMPT_TOKENS: usize = 4_096;
    const MAX_STEPS: usize = 512;
    const MAX_DRAFT_LEN: usize = 32;

    let draft_raw = parse_flag_val(args, "--draft-gguf")?
        .ok_or_else(|| "missing required --draft-gguf".to_owned())?;
    reject_cli_control(draft_raw, "--draft-gguf")?;
    let draft_path = PathBuf::from(draft_raw);
    if draft_raw.is_empty()
        || draft_path
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("invalid --draft-gguf path".to_owned());
    }
    let mut spec_socks: Vec<PathBuf> = Vec::new();
    let mut seen_socks = BTreeSet::new();
    let mut arg_i = 0;
    while arg_i < args.len() {
        let sock_raw = if args[arg_i] == "--spec-sock" {
            let Some(val) = args.get(arg_i + 1) else {
                return Err("missing value for --spec-sock".to_owned());
            };
            arg_i += 2;
            Some(val.as_str())
        } else {
            arg_i += 1;
            args[arg_i - 1].strip_prefix("--spec-sock=")
        };
        if let Some(raw) = sock_raw {
            reject_cli_control(raw, "--spec-sock")?;
            let sock = PathBuf::from(raw);
            if raw.is_empty() || sock.components().any(|c| matches!(c, Component::ParentDir)) {
                return Err("invalid --spec-sock path".to_owned());
            }
            if let Ok(meta) = std::fs::symlink_metadata(&sock)
                && meta.file_type().is_symlink()
            {
                return Err(format!(
                    "--spec-sock must not be a symlink: {}",
                    sock.display()
                ));
            }
            if !seen_socks.insert(sock.clone()) {
                return Err(format!("duplicate --spec-sock path: {}", sock.display()));
            }
            spec_socks.push(sock);
        }
    }
    if spec_socks.is_empty() {
        return Err("missing required --spec-sock".to_owned());
    }
    if spec_socks.len() > MAX_FLEET_VERIFIERS {
        return Err(format!(
            "--spec-sock count {} exceeds cap {MAX_FLEET_VERIFIERS}",
            spec_socks.len()
        ));
    }

    let tokens_opt = parse_flag_val(args, "--tokens")?;
    let prompt_opt = parse_flag_val(args, "--prompt")?;
    if tokens_opt.is_some() == prompt_opt.is_some() {
        return Err("specify exactly one of --tokens or --prompt".to_owned());
    }

    let steps: usize = match parse_flag_val(args, "--steps")? {
        Some(raw) => {
            reject_cli_control(raw, "--steps")?;
            let n = raw
                .parse::<usize>()
                .map_err(|_| format!("invalid --steps '{raw}'"))?;
            if n == 0 || n > MAX_STEPS {
                return Err(format!("--steps must be 1..={MAX_STEPS}"));
            }
            n
        }
        None => 8,
    };
    let draft_len: usize = match parse_flag_val(args, "--draft-len")? {
        Some(raw) => {
            reject_cli_control(raw, "--draft-len")?;
            let n = raw
                .parse::<usize>()
                .map_err(|_| format!("invalid --draft-len '{raw}'"))?;
            if n == 0 || n > MAX_DRAFT_LEN {
                return Err(format!("--draft-len must be 1..={MAX_DRAFT_LEN}"));
            }
            n
        }
        None => 4,
    };
    let max_ctx: Option<usize> = match parse_flag_val(args, "--max-ctx")? {
        Some(raw) => {
            reject_cli_control(raw, "--max-ctx")?;
            let ctx = raw
                .parse::<usize>()
                .map_err(|_| format!("invalid --max-ctx '{raw}'"))?;
            if ctx == 0 {
                return Err("--max-ctx must be greater than zero".to_owned());
            }
            Some(ctx)
        }
        None => None,
    };
    let device = parse_spec_device(parse_flag_val(args, "--device")?.unwrap_or("cpu"))?;
    let kv_quant = resolve_stage_kv_quant(args)?;
    let greedy = args.iter().any(|a| a == "--greedy");
    let ignore_eos = args.iter().any(|a| a == "--ignore-eos");
    let as_json = args.iter().any(|a| a == "--json");
    let verify_path_opt: Option<PathBuf> = match parse_flag_val(args, "--verify-gguf")? {
        Some(raw) => {
            reject_cli_control(raw, "--verify-gguf")?;
            let p = PathBuf::from(raw);
            if raw.is_empty() || p.components().any(|c| matches!(c, Component::ParentDir)) {
                return Err("invalid --verify-gguf path".to_owned());
            }
            Some(p)
        }
        None => None,
    };

    let (file, _) = srx_llm::open_verified_regular_readonly(&draft_path, "--draft-gguf")
        .map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(file);
    let ct = gguf_file::Content::read(&mut reader)
        .map_err(|e| format!("read draft gguf header {}: {e}", draft_path.display()))?;
    let arch = match ct.metadata.get("general.architecture") {
        Some(gguf_file::Value::String(s)) if !s.is_empty() => s.to_ascii_lowercase(),
        _ => return Err("missing or invalid general.architecture in draft gguf".to_owned()),
    };
    let draft_model = GqaModel::from_gguf(&arch, &ct, &mut reader, &device)
        .map_err(|e| format!("load draft gguf: {e}"))?;
    let tok_sha = gguf_tokenizer_sha256(&ct, draft_model.vocab_size());

    let meta_token_u32 = |key: &str| -> Option<u32> {
        match ct.metadata.get(key)? {
            gguf_file::Value::U32(v) => Some(*v),
            gguf_file::Value::I32(v) => u32::try_from(*v).ok(),
            gguf_file::Value::U64(v) => u32::try_from(*v).ok(),
            gguf_file::Value::I64(v) => u32::try_from(*v).ok(),
            _ => None,
        }
    };
    let bos_token_id = meta_token_u32("tokenizer.ggml.bos_token_id");
    let eos_token_id = meta_token_u32("tokenizer.ggml.eos_token_id");

    let (tokenizer_opt, prompt_tokens): (Option<tokenizers::Tokenizer>, Vec<u32>) =
        if let Some(prompt_text) = prompt_opt {
            use candle_core::quantized::tokenizer::TokenizerFromGguf;
            reject_cli_control(prompt_text, "--prompt")?;
            let tok = tokenizers::Tokenizer::from_gguf(&ct)
                .map_err(|e| format!("load gguf tokenizer: {e}"))?;
            let enc = tok
                .encode(prompt_text, false)
                .map_err(|e| format!("encode --prompt: {e}"))?;
            let mut ids: Vec<u32> = enc.get_ids().to_vec();
            if let Some(bos) = bos_token_id
                && ids.first() != Some(&bos)
            {
                ids.insert(0, bos);
            }
            if ids.is_empty() || ids.len() > MAX_PROMPT_TOKENS {
                return Err(format!(
                    "--prompt token count {} must be 1..={MAX_PROMPT_TOKENS}",
                    ids.len()
                ));
            }
            (Some(tok), ids)
        } else {
            let raw = tokens_opt.unwrap_or("");
            reject_cli_control(raw, "--tokens")?;
            let mut ids = Vec::new();
            for part in raw.split(',') {
                let t = part.trim();
                if t.is_empty() {
                    continue;
                }
                ids.push(
                    t.parse::<u32>()
                        .map_err(|_| format!("invalid token id '{t}'"))?,
                );
            }
            if ids.is_empty() || ids.len() > MAX_PROMPT_TOKENS {
                return Err(format!(
                    "--tokens count {} must be 1..={MAX_PROMPT_TOKENS}",
                    ids.len()
                ));
            }
            (None, ids)
        };

    let eff_ctx = max_ctx
        .unwrap_or_else(|| draft_model.spec().context_length.min(4_096))
        .min(draft_model.spec().context_length)
        .min(draft_model.max_rope_len())
        .max(1);
    if prompt_tokens.len() >= eff_ctx {
        return Err("prompt length must be less than --max-ctx".to_owned());
    }
    let kv_dtype = if device.is_metal() {
        DType::F16
    } else {
        DType::F32
    };
    let mut draft_kv = KvSlot::new_with_quant(
        draft_model.spec().block_count,
        draft_model.spec().head_count_kv,
        draft_model.spec().head_dim,
        eff_ctx,
        kv_dtype,
        kv_quant,
        device.clone(),
    );

    enum SpecCallError {
        Transient(String),
        Fatal(String),
    }

    let io_timeout = Duration::from_secs(30);
    let call_spec =
        |sock: &Path, frame: &SrxmSpecFrame| -> Result<SpecVerifyBatchResp, SpecCallError> {
            let mut stream = UnixStream::connect(sock).map_err(|e| {
                SpecCallError::Transient(format!("connect spec socket {}: {e}", sock.display()))
            })?;
            let _ = stream.set_read_timeout(Some(io_timeout));
            let _ = stream.set_write_timeout(Some(io_timeout));
            write_spec_srxm_frame(&mut stream, frame).map_err(SpecCallError::Transient)?;
            let resp_frame = read_spec_srxm_frame(&mut stream).map_err(SpecCallError::Transient)?;
            let resp: SpecVerifyBatchResp = serde_json::from_slice(&resp_frame.payload)
                .map_err(|e| SpecCallError::Transient(format!("decode verifier response: {e}")))?;
            if resp_frame.flags != SPEC_FLAG_OK || resp.hold_reason.is_some() {
                let msg = format!("verifier rejected request: hold={:?}", resp.hold_reason);
                return match resp.hold_reason {
                    Some(
                        HoldReason::PlatformUnavailable
                        | HoldReason::DonorPreempted
                        | HoldReason::PoolSaturated
                        | HoldReason::DonorCooldown,
                    ) => Err(SpecCallError::Transient(msg)),
                    _ => Err(SpecCallError::Fatal(msg)),
                };
            }
            Ok(resp)
        };

    let mut session_id = [0u8; 16];
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0u128, |d| d.as_nanos());
    session_id[..4].copy_from_slice(&std::process::id().to_le_bytes());
    session_id[4..16].copy_from_slice(&nanos.to_le_bytes()[..12]);
    if session_id == [0u8; 16] {
        session_id[0] = 1;
    }

    let sync_payload = serde_json::to_vec(&TokenFrontierSnapshot {
        session_id,
        tokenizer_sha256: tok_sha,
        prompt_tokens: prompt_tokens.clone(),
        emitted_tokens: Vec::new(),
    })
    .map_err(|e| format!("encode frontier snapshot: {e}"))?;
    let mut active_idx: usize = 0;
    let mut failover_count: u64 = 0;
    let mut init_ok = false;
    let mut last_err = String::new();
    for (idx, sock) in spec_socks.iter().enumerate() {
        match call_spec(
            sock,
            &SrxmSpecFrame {
                flags: SPEC_FLAG_FRONTIER_SYNC,
                payload: sync_payload.clone(),
            },
        ) {
            Ok(init_resp) => {
                if init_resp.session_id != session_id {
                    return Err("verifier session id mismatch on frontier sync".to_owned());
                }
                active_idx = idx;
                if idx > 0 {
                    failover_count = failover_count.saturating_add(1);
                }
                init_ok = true;
                break;
            }
            Err(SpecCallError::Fatal(msg)) => return Err(msg),
            Err(SpecCallError::Transient(msg)) => last_err = msg,
        }
    }
    if !init_ok {
        return Err(format!("all speculative verifiers failed init: {last_err}"));
    }

    let prefill = &prompt_tokens[..prompt_tokens.len() - 1];
    if !prefill.is_empty() {
        draft_model
            .forward_prefill_chunk(&mut draft_kv, prefill, 0)
            .map_err(|e| format!("draft prefill: {e}"))?;
    }
    let Some(&first_anchor) = prompt_tokens.last() else {
        return Err("prompt tokens must not be empty".to_owned());
    };
    let mut cur_tok = first_anchor;

    let argmax_and_bps = |row: &[f32]| -> Result<(u32, u16), String> {
        let (idx, &max_v) = row
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .ok_or_else(|| "empty draft logits row".to_owned())?;
        let denom: f32 = row.iter().map(|&v| (v - max_v).exp()).sum();
        if !denom.is_finite() || denom <= 0.0 {
            return Err("non-finite softmax denominator in draft model".to_owned());
        }
        let prob = (1.0 / denom).clamp(0.0, 1.0);
        let bps = (prob * 10_000.0).round().clamp(1.0, 10_000.0) as u16;
        let tok = u32::try_from(idx).map_err(|_| "draft token index overflow".to_owned())?;
        Ok((tok, bps))
    };

    let mut emitted_tokens: Vec<u32> = Vec::with_capacity(steps);
    let mut rounds: u64 = 0;
    let mut drafted_total: u64 = 0;
    let mut accepted_total: u64 = 0;
    let mut round_seq: u32 = 0;
    let mut hit_eos = false;

    while emitted_tokens.len() < steps && !hit_eos {
        let prefix_len = draft_kv.valid_len();
        let avail = eff_ctx.saturating_sub(prefix_len + 1);
        let k = draft_len.min(steps - emitted_tokens.len()).min(avail);
        if k == 0 {
            break;
        }
        let mut draft_tokens = Vec::with_capacity(k);
        let mut draft_probs_bps = Vec::with_capacity(k);
        let mut step_tok = cur_tok;
        for j in 0..k {
            let logits = draft_model
                .forward_last_logits(&mut draft_kv, &[step_tok], prefix_len + j)
                .and_then(|t| t.to_vec1::<f32>())
                .map_err(|e| format!("draft step {j}: {e}"))?;
            let (next_tok, prob_bps) = argmax_and_bps(&logits)?;
            draft_tokens.push(next_tok);
            draft_probs_bps.push(prob_bps);
            step_tok = next_tok;
        }

        round_seq = round_seq.saturating_add(1);
        let req_flags = if greedy {
            SPEC_FLAG_VERIFY_GREEDY
        } else {
            SPEC_FLAG_VERIFY_BATCH
        };
        let prefix_len_u32 =
            u32::try_from(prefix_len).map_err(|_| "prefix length overflow".to_owned())?;
        let build_req_payload = |sid: [u8; 16], seq: u32| -> Result<Vec<u8>, String> {
            serde_json::to_vec(&SpecDraftBatchReq {
                session_id: sid,
                round_seq: seq,
                tokenizer_sha256: tok_sha,
                prefix_len: prefix_len_u32,
                draft_tokens: draft_tokens.clone(),
                draft_probs_bps: draft_probs_bps.clone(),
            })
            .map_err(|e| format!("encode SpecDraftBatchReq: {e}"))
        };
        let initial_payload = build_req_payload(session_id, round_seq)?;
        let resp = match call_spec(
            &spec_socks[active_idx],
            &SrxmSpecFrame {
                flags: req_flags,
                payload: initial_payload,
            },
        ) {
            Ok(r) => r,
            Err(SpecCallError::Fatal(msg)) => return Err(msg),
            Err(SpecCallError::Transient(mut last_err)) => {
                let mut recovered: Option<SpecVerifyBatchResp> = None;
                for (next_idx, next_sock) in spec_socks.iter().enumerate().skip(active_idx + 1) {
                    let mut next_sid = session_id;
                    next_sid[0] = next_sid[0].wrapping_add(1).max(1);
                    let replay_payload = serde_json::to_vec(&TokenFrontierSnapshot {
                        session_id: next_sid,
                        tokenizer_sha256: tok_sha,
                        prompt_tokens: prompt_tokens.clone(),
                        emitted_tokens: emitted_tokens.clone(),
                    })
                    .map_err(|e| format!("encode failover frontier snapshot: {e}"))?;
                    match call_spec(
                        next_sock,
                        &SrxmSpecFrame {
                            flags: SPEC_FLAG_FRONTIER_SYNC,
                            payload: replay_payload,
                        },
                    ) {
                        Ok(sync_resp) if sync_resp.session_id == next_sid => {
                            let retry_payload = build_req_payload(next_sid, 1)?;
                            match call_spec(
                                next_sock,
                                &SrxmSpecFrame {
                                    flags: req_flags,
                                    payload: retry_payload,
                                },
                            ) {
                                Ok(retry_resp) => {
                                    session_id = next_sid;
                                    round_seq = 1;
                                    active_idx = next_idx;
                                    failover_count = failover_count.saturating_add(1);
                                    recovered = Some(retry_resp);
                                    break;
                                }
                                Err(SpecCallError::Fatal(msg)) => return Err(msg),
                                Err(SpecCallError::Transient(e)) => last_err = e,
                            }
                        }
                        Ok(_) => {
                            last_err = "failover verifier session id mismatch".to_owned();
                        }
                        Err(SpecCallError::Fatal(msg)) => return Err(msg),
                        Err(SpecCallError::Transient(e)) => last_err = e,
                    }
                }
                recovered.ok_or_else(|| {
                    format!("verifier failed and no failover peer recovered: {last_err}")
                })?
            }
        };
        let acc = usize::from(resp.accepted_count);
        if resp.session_id != session_id || resp.round_seq != round_seq || acc > k {
            return Err("invalid verifier reply metadata".to_owned());
        }
        let Some(bonus) = resp.bonus_token else {
            return Err("verifier reply missing bonus token".to_owned());
        };

        rounds = rounds.saturating_add(1);
        drafted_total = drafted_total.saturating_add(k as u64);
        accepted_total = accepted_total.saturating_add(acc as u64);

        for &tok in &draft_tokens[..acc] {
            if emitted_tokens.len() >= steps {
                break;
            }
            if !ignore_eos && eos_token_id == Some(tok) {
                hit_eos = true;
                break;
            }
            emitted_tokens.push(tok);
        }
        if !hit_eos && emitted_tokens.len() < steps {
            if !ignore_eos && eos_token_id == Some(bonus) {
                hit_eos = true;
            } else {
                emitted_tokens.push(bonus);
            }
        }

        if emitted_tokens.len() < steps && !hit_eos {
            if acc == k {
                draft_model
                    .forward_prefill_chunk(&mut draft_kv, &[draft_tokens[k - 1]], prefix_len + k)
                    .map_err(|e| format!("sync draft kv after full accept: {e}"))?;
            } else {
                let mut committed = Vec::with_capacity(1 + acc);
                committed.push(cur_tok);
                committed.extend_from_slice(&draft_tokens[..acc]);
                draft_kv.commit_tokens(&committed, prefix_len);
            }
        }
        cur_tok = bonus;
    }

    let mut verified_full_match: Option<bool> = None;
    if let Some(ref verify_path) = verify_path_opt {
        let (vf, _) = srx_llm::open_verified_regular_readonly(verify_path, "--verify-gguf")
            .map_err(|e| e.to_string())?;
        let mut vr = BufReader::new(vf);
        let vct = gguf_file::Content::read(&mut vr)
            .map_err(|e| format!("read verify gguf header {}: {e}", verify_path.display()))?;
        let varch = match vct.metadata.get("general.architecture") {
            Some(gguf_file::Value::String(s)) if !s.is_empty() => s.to_ascii_lowercase(),
            _ => return Err("missing or invalid general.architecture in verify gguf".to_owned()),
        };
        let target = GqaModel::from_gguf(&varch, &vct, &mut vr, &device)
            .map_err(|e| format!("load verify gguf: {e}"))?;
        let mut vkv = KvSlot::new_with_quant(
            target.spec().block_count,
            target.spec().head_count_kv,
            target.spec().head_dim,
            eff_ctx,
            kv_dtype,
            kv_quant,
            device,
        );
        let mut expected_tokens = Vec::with_capacity(emitted_tokens.len());
        if !emitted_tokens.is_empty() {
            let pre_logits = target
                .forward_last_logits(&mut vkv, &prompt_tokens, 0)
                .and_then(|t| t.to_vec1::<f32>())
                .map_err(|e| format!("verify prefill: {e}"))?;
            let (first_tok, _) = argmax_and_bps(&pre_logits)?;
            expected_tokens.push(first_tok);
            for step in 1..emitted_tokens.len() {
                let pos = prompt_tokens.len() + step - 1;
                let step_logits = target
                    .forward_last_logits(&mut vkv, &[expected_tokens[step - 1]], pos)
                    .and_then(|t| t.to_vec1::<f32>())
                    .map_err(|e| format!("verify decode step {step}: {e}"))?;
                let (tok, _) = argmax_and_bps(&step_logits)?;
                expected_tokens.push(tok);
            }
        }
        let matched = expected_tokens == emitted_tokens;
        if greedy && !matched {
            return Err(format!(
                "greedy speculative mismatch: spec={emitted_tokens:?}, full={expected_tokens:?}"
            ));
        }
        verified_full_match = Some(matched);
    }

    let decoded_text: Option<String> = match tokenizer_opt {
        Some(ref tok) => Some(
            tok.decode(&emitted_tokens, true)
                .map_err(|e| format!("decode emitted tokens: {e}"))?,
        ),
        None => None,
    };
    let acceptance_rate = if drafted_total > 0 {
        (accepted_total as f64) / (drafted_total as f64)
    } else {
        0.0
    };
    let tokens_per_round = if rounds > 0 {
        (emitted_tokens.len() as f64) / (rounds as f64)
    } else {
        0.0
    };

    if as_json {
        let mut out = serde_json::json!({
            "mode": "spec-run",
            "greedy": greedy,
            "prompt_tokens": prompt_tokens,
            "emitted_tokens": emitted_tokens,
            "rounds": rounds,
            "drafted_total": drafted_total,
            "accepted_total": accepted_total,
            "acceptance_rate": acceptance_rate,
            "verifier_calls": rounds + 1,
            "tokens_per_round": tokens_per_round,
            "failover_count": failover_count,
            "spec_sock_count": spec_socks.len(),
            "active_spec_sock": spec_socks[active_idx].to_string_lossy(),
            "verified_full_match": verified_full_match,
            "tokenizer_sha256": hex_encode_32(&tok_sha),
        });
        if let Some(ref text) = decoded_text
            && let Some(obj) = out.as_object_mut()
        {
            obj.insert("text".to_owned(), serde_json::Value::String(text.clone()));
        }
        println!("{out}");
    } else {
        println!(
            "spec-run greedy={greedy} rounds={rounds} drafted={drafted_total} accepted={accepted_total} rate={acceptance_rate:.2} tokens={emitted_tokens:?} verified={verified_full_match:?}"
        );
    }
    Ok(())
}

const MAX_PRICING_CARD_FILE_BYTES: u64 = 256 * 1024;
const MAX_PRICING_ROOTS_FILE_BYTES: u64 = 64 * 1024;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CliQuorumRootsFile {
    schema_ver: u32,
    roots: std::collections::BTreeMap<String, CliQuorumRootDisk>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CliQuorumRootDisk {
    signer_set_epoch: u64,
    keys: std::collections::BTreeMap<String, String>,
}

fn decode_hex_lower_32(hex: &str, label: &str) -> Result<[u8; 32], String> {
    if hex.len() != 64
        || !hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(format!("{label} must be 64 lowercase hex characters"));
    }
    let mut out = [0u8; 32];
    let raw = hex.as_bytes();
    for (idx, byte) in out.iter_mut().enumerate() {
        let hi = (raw[idx * 2] as char)
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex in {label}"))?;
        let lo = (raw[idx * 2 + 1] as char)
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex in {label}"))?;
        *byte = ((hi << 4) | lo) as u8;
    }
    Ok(out)
}

fn read_regular_nofollow_bytes(
    path: &std::path::Path,
    max_bytes: u64,
    label: &str,
) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let pre = std::fs::symlink_metadata(path)
        .map_err(|e| format!("cannot stat {label} '{}': {e}", path.display()))?;
    if pre.file_type().is_symlink() || !pre.file_type().is_file() {
        return Err(format!(
            "{label} '{}' must be a regular non-symlink file",
            path.display()
        ));
    }
    if pre.len() > max_bytes {
        return Err(format!(
            "{label} '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, openat};
        let fd = openat(
            rustix::fs::CWD,
            path,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK,
            Mode::empty(),
        )
        .map_err(|e| format!("cannot open {label} '{}': {e}", path.display()))?;
        std::fs::File::from(fd)
    };
    #[cfg(not(unix))]
    let file = std::fs::File::open(path)
        .map_err(|e| format!("cannot open {label} '{}': {e}", path.display()))?;
    let post = file
        .metadata()
        .map_err(|e| format!("cannot stat opened {label} '{}': {e}", path.display()))?;
    if !post.file_type().is_file() || post.len() > max_bytes {
        return Err(format!(
            "{label} '{}' changed or exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (pre.dev(), pre.ino()) != (post.dev(), post.ino()) {
            return Err(format!("{label} '{}' changed during open", path.display()));
        }
    }
    let mut buf = Vec::new();
    file.take(max_bytes + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("cannot read {label} '{}': {e}", path.display()))?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "{label} '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    Ok(buf)
}

const MAX_FINOPS_COST_CENTER_CLI_BYTES: usize = 64;

#[cfg(unix)]
struct ServeFinOpsConfig {
    pricing_rev_sha256: Option<String>,
    spend_lease: Option<std::sync::Arc<SpendLeaseLedger>>,
    cost_center: Option<String>,
}

fn load_cli_quorum_roots(
    path: &std::path::Path,
) -> Result<std::collections::BTreeMap<String, OrgQuorumTrustRoot>, String> {
    let roots_bytes =
        read_regular_nofollow_bytes(path, MAX_PRICING_ROOTS_FILE_BYTES, "quorum roots")?;
    let disk_roots: CliQuorumRootsFile = serde_json::from_slice(&roots_bytes)
        .map_err(|e| format!("invalid quorum roots JSON: {e}"))?;
    if disk_roots.schema_ver != 1 {
        return Err(format!(
            "unsupported org-quorum-roots schema_ver {}",
            disk_roots.schema_ver
        ));
    }
    let mut out = std::collections::BTreeMap::new();
    for (scope, entry) in disk_roots.roots {
        let mut keys = std::collections::BTreeMap::new();
        for (kid, hex_vk) in entry.keys {
            keys.insert(kid, decode_hex_lower_32(&hex_vk, "verifying key")?);
        }
        let trust_root = OrgQuorumTrustRoot {
            signer_set_epoch: entry.signer_set_epoch,
            keys,
        };
        validate_org_quorum_trust_root(&trust_root)
            .map_err(|e| format!("invalid trust root: {e}"))?;
        out.insert(scope, trust_root);
    }
    Ok(out)
}

#[cfg(unix)]
fn parse_serve_finops_config(args: &[String]) -> Result<ServeFinOpsConfig, String> {
    let org_roots_opt = parse_flag_val(args, "--org-roots")?;
    let pricing_card_opt = parse_flag_val(args, "--pricing-card")?;
    let spend_lease_opt = parse_flag_val(args, "--spend-lease")?;
    let cost_center_opt = parse_flag_val(args, "--cost-center")?;
    let min_epoch: u64 = match parse_flag_val(args, "--min-pricing-epoch")? {
        Some(raw) => raw
            .parse::<u64>()
            .map_err(|_| format!("invalid --min-pricing-epoch '{raw}'"))?,
        None => 0,
    };

    if min_epoch > 0 && pricing_card_opt.is_none() {
        return Err("--min-pricing-epoch requires --pricing-card".to_owned());
    }
    if (pricing_card_opt.is_some() || spend_lease_opt.is_some()) && org_roots_opt.is_none() {
        return Err("--org-roots is required with --pricing-card or --spend-lease".to_owned());
    }
    if org_roots_opt.is_some() && pricing_card_opt.is_none() && spend_lease_opt.is_none() {
        return Err("--org-roots requires --pricing-card or --spend-lease".to_owned());
    }
    let cli_cost_center = match cost_center_opt {
        Some(raw) => {
            reject_cli_control(raw, "--cost-center")?;
            if raw.is_empty() || raw.len() > MAX_FINOPS_COST_CENTER_CLI_BYTES {
                return Err(format!(
                    "--cost-center must be 1..={MAX_FINOPS_COST_CENTER_CLI_BYTES} bytes"
                ));
            }
            Some(raw.to_owned())
        }
        None => None,
    };

    let Some(roots_raw) = org_roots_opt else {
        return Ok(ServeFinOpsConfig {
            pricing_rev_sha256: None,
            spend_lease: None,
            cost_center: cli_cost_center,
        });
    };
    reject_cli_control(roots_raw, "--org-roots")?;
    let root_map = load_cli_quorum_roots(std::path::Path::new(roots_raw))?;
    let now_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
        .unwrap_or(0);

    let pricing_rev_sha256 = if let Some(card_raw) = pricing_card_opt {
        reject_cli_control(card_raw, "--pricing-card")?;
        let card_bytes = read_regular_nofollow_bytes(
            std::path::Path::new(card_raw),
            MAX_PRICING_CARD_FILE_BYTES,
            "--pricing-card",
        )?;
        let card: PricingRateCardV1 = serde_json::from_slice(&card_bytes)
            .map_err(|e| format!("invalid PricingRateCardV1 JSON: {e}"))?;
        let root = root_map
            .get(&card.org_scope)
            .ok_or_else(|| format!("no pinned root for org_scope '{}'", card.org_scope))?;
        let rev_sha = verify_pricing_rate_card_v1(&card, root, min_epoch, now_ns)
            .map_err(|e| format!("verify PricingRateCardV1 failed: {e}"))?;
        let _ = OverrideModelCatalog::new(StaticModelCatalog::new(), card)
            .map_err(|e| e.to_string())?;
        Some(rev_sha)
    } else {
        None
    };

    let (spend_lease, lease_cost_center) = if let Some(lease_raw) = spend_lease_opt {
        reject_cli_control(lease_raw, "--spend-lease")?;
        let lease_bytes = read_regular_nofollow_bytes(
            std::path::Path::new(lease_raw),
            MAX_PRICING_CARD_FILE_BYTES,
            "--spend-lease",
        )?;
        let lease: SpendLeaseV1 = serde_json::from_slice(&lease_bytes)
            .map_err(|e| format!("invalid SpendLeaseV1 JSON: {e}"))?;
        let root = root_map
            .get(&lease.org_scope)
            .ok_or_else(|| format!("no pinned root for org_scope '{}'", lease.org_scope))?;
        verify_spend_lease_v1(&lease, root, now_ns)
            .map_err(|e| format!("verify SpendLeaseV1 failed: {e}"))?;
        if let (Some(lcc), Some(ccc)) = (lease.cost_center.as_deref(), cli_cost_center.as_deref())
            && lcc != ccc
        {
            return Err(format!(
                "--cost-center '{ccc}' conflicts with SpendLeaseV1 cost_center '{lcc}'"
            ));
        }
        let lcc = lease.cost_center.clone();
        let ledger =
            std::sync::Arc::new(SpendLeaseLedger::new(lease, 0).map_err(|e| e.to_string())?);
        (Some(ledger), lcc)
    } else {
        (None, None)
    };

    Ok(ServeFinOpsConfig {
        pricing_rev_sha256,
        spend_lease,
        cost_center: lease_cost_center.or(cli_cost_center),
    })
}

fn run_catalog(args: &[String], as_json: bool) -> Result<(), String> {
    let pricing_card_opt = parse_flag_val(args, "--pricing-card")?;
    let pricing_roots_opt = parse_flag_val(args, "--pricing-roots")?;
    let min_epoch: u64 = match parse_flag_val(args, "--min-pricing-epoch")? {
        Some(raw) => raw
            .parse::<u64>()
            .map_err(|_| format!("invalid --min-pricing-epoch '{raw}'"))?,
        None => 0,
    };

    let Some(card_raw) = pricing_card_opt else {
        if pricing_roots_opt.is_some() || min_epoch > 0 {
            return Err(
                "--pricing-roots and --min-pricing-epoch require --pricing-card".to_owned(),
            );
        }
        let catalog = StaticModelCatalog::new();
        let digest = catalog.catalog_digest();
        let hex: String = digest.0.0.iter().map(|b| format!("{b:02x}")).collect();
        if as_json {
            println!(
                "{}",
                serde_json::json!({
                    "providers": catalog.provider_count(),
                    "models": catalog.models().len(),
                    "digest_sha256": hex,
                })
            );
        } else {
            println!(
                "providers={} models={} digest={hex}",
                catalog.provider_count(),
                catalog.models().len()
            );
        }
        return Ok(());
    };

    reject_cli_control(card_raw, "--pricing-card")?;
    let roots_raw = pricing_roots_opt
        .ok_or_else(|| "--pricing-roots is required with --pricing-card".to_owned())?;
    reject_cli_control(roots_raw, "--pricing-roots")?;

    let card_bytes = read_regular_nofollow_bytes(
        std::path::Path::new(card_raw),
        MAX_PRICING_CARD_FILE_BYTES,
        "--pricing-card",
    )?;
    let card: PricingRateCardV1 = serde_json::from_slice(&card_bytes)
        .map_err(|e| format!("invalid PricingRateCardV1 JSON: {e}"))?;
    let root_map = load_cli_quorum_roots(std::path::Path::new(roots_raw))?;
    let trust_root = root_map
        .get(&card.org_scope)
        .ok_or_else(|| format!("no pinned root for org_scope '{}'", card.org_scope))?;

    let now_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
        .unwrap_or(0);
    let pricing_rev_sha256 = verify_pricing_rate_card_v1(&card, trust_root, min_epoch, now_ns)
        .map_err(|e| format!("verify PricingRateCardV1 failed: {e}"))?;
    let revision_epoch = card.revision_epoch;
    let override_count = card.overrides.len();
    let overrides_json: serde_json::Map<String, serde_json::Value> = card
        .overrides
        .iter()
        .map(|(model_id, ov)| {
            (
                model_id.clone(),
                serde_json::json!({
                    "input_micro_usd_per_mtok": ov.input_micro_usd_per_mtok,
                    "output_micro_usd_per_mtok": ov.output_micro_usd_per_mtok,
                }),
            )
        })
        .collect();

    let override_catalog =
        OverrideModelCatalog::new(StaticModelCatalog::new(), card).map_err(|e| e.to_string())?;
    let digest = override_catalog.catalog_digest();
    let hex: String = digest.0.0.iter().map(|b| format!("{b:02x}")).collect();
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "providers": override_catalog.provider_count(),
                "models": override_catalog.base().models().len(),
                "digest_sha256": hex,
                "pricing_card_verified": true,
                "pricing_rev_sha256": pricing_rev_sha256,
                "pricing_revision_epoch": revision_epoch,
                "override_count": override_count,
                "overrides": overrides_json,
            })
        );
    } else {
        println!(
            "providers={} models={} digest={hex} pricing_rev={pricing_rev_sha256} overrides={override_count}",
            override_catalog.provider_count(),
            override_catalog.base().models().len(),
        );
    }
    Ok(())
}

#[cfg(not(all(feature = "local-infer", unix)))]
fn run_spec_run(_args: &[String]) -> Result<(), String> {
    Err("spec-run requires a Unix build with feature local-infer".to_owned())
}

fn run_spec_plan(args: &[String]) -> Result<(), String> {
    use srx_llm::{
        KvQuantMode, SpecPlanOptions, SpeculativeGateConfig, build_fleet_spec_plan,
        gguf_header_tokenizer_sha256, parse_fleet_verifier_spec, parse_gguf_header,
    };
    use std::path::Path;

    let draft_raw = parse_flag_val(args, "--draft-gguf")?
        .ok_or_else(|| "missing required --draft-gguf".to_owned())?;
    reject_cli_control(draft_raw, "--draft-gguf")?;
    let target_raw = parse_flag_val(args, "--target-gguf")?
        .ok_or_else(|| "missing required --target-gguf".to_owned())?;
    reject_cli_control(target_raw, "--target-gguf")?;

    let mut verifiers = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--verifier" {
            let Some(val) = args.get(i + 1) else {
                return Err("missing value for --verifier".to_owned());
            };
            reject_cli_control(val, "--verifier")?;
            verifiers.push(parse_fleet_verifier_spec(val)?);
            i += 2;
            continue;
        }
        if let Some(val) = args[i].strip_prefix("--verifier=") {
            reject_cli_control(val, "--verifier")?;
            verifiers.push(parse_fleet_verifier_spec(val)?);
        }
        i += 1;
    }

    let draft_header = parse_gguf_header(Path::new(draft_raw)).map_err(|e| e.to_string())?;
    let target_header = parse_gguf_header(Path::new(target_raw)).map_err(|e| e.to_string())?;
    let draft_tok_sha =
        gguf_header_tokenizer_sha256(Path::new(draft_raw)).map_err(|e| e.to_string())?;
    let target_tok_sha =
        gguf_header_tokenizer_sha256(Path::new(target_raw)).map_err(|e| e.to_string())?;

    let parse_u32_opt = |flag: &str, default: u32| -> Result<u32, String> {
        match parse_flag_val(args, flag)? {
            Some(raw) => {
                reject_cli_control(raw, flag)?;
                raw.parse::<u32>()
                    .map_err(|_| format!("invalid {flag} '{raw}'"))
            }
            None => Ok(default),
        }
    };
    let default_ctx = draft_header
        .context_length
        .unwrap_or(4_096)
        .min(target_header.context_length.unwrap_or(4_096))
        .clamp(1, 4_096);
    let context_tokens = parse_u32_opt("--ctx", default_ctx)?;
    let kv_quant = parse_strict_kv_quant_flag(args)?.unwrap_or(KvQuantMode::Q8_0);
    let draft_device = parse_flag_val(args, "--draft-device")?
        .unwrap_or("cpu")
        .to_ascii_lowercase();
    reject_cli_control(&draft_device, "--draft-device")?;
    let egress = match parse_flag_val(args, "--egress")? {
        Some(raw) => {
            reject_cli_control(raw, "--egress")?;
            parse_egress(raw).ok_or_else(|| format!("invalid --egress '{raw}'"))?
        }
        None => EgressTier::LanVpnMesh,
    };
    let rtt_ms = parse_u32_opt("--rtt-ms", 10)?;
    let draft_tok_per_s = parse_u32_opt("--draft-tps", 80)?;
    let target_local_tok_per_s = parse_u32_opt("--target-local-tps", 12)?;
    let verifier_batch_ms = parse_u32_opt("--verifier-batch-ms", 25)?;
    let max_draft_len_u32 = parse_u32_opt("--draft-len", 8)?;
    let max_draft_len =
        u16::try_from(max_draft_len_u32).map_err(|_| "--draft-len exceeds u16::MAX".to_owned())?;
    let acceptance_u32 = parse_u32_opt("--acceptance-bps", 7_000)?;
    let expected_acceptance_bps = u16::try_from(acceptance_u32)
        .map_err(|_| "--acceptance-bps exceeds u16::MAX".to_owned())?;
    let max_rtt_ms = parse_u32_opt("--max-rtt-ms", 150)?;
    let sock_dir = parse_flag_val(args, "--sock-dir")?.unwrap_or("/tmp/srx-spec");
    reject_cli_control(sock_dir, "--sock-dir")?;
    let state_dir = parse_flag_val(args, "--state-dir")?.unwrap_or(".srx/mesh");
    reject_cli_control(state_dir, "--state-dir")?;
    let greedy = !args.iter().any(|a| a == "--stochastic");
    let as_json = args.iter().any(|a| a == "--json");

    let plan = build_fleet_spec_plan(
        &draft_header,
        &target_header,
        &draft_tok_sha,
        &target_tok_sha,
        &verifiers,
        &SpecPlanOptions {
            draft_path: draft_raw.to_owned(),
            target_path: target_raw.to_owned(),
            draft_device,
            context_tokens,
            kv_quant,
            egress,
            rtt_ms,
            gate: SpeculativeGateConfig {
                draft_tok_per_s,
                target_local_tok_per_s,
                verifier_batch_ms,
                max_draft_len,
                expected_acceptance_bps,
                max_rtt_ms,
            },
            greedy,
            sock_dir: sock_dir.to_owned(),
            state_dir: state_dir.to_owned(),
        },
    )?;

    if as_json {
        let out = serde_json::to_string_pretty(&plan)
            .map_err(|e| format!("encode spec-plan JSON: {e}"))?;
        println!("{out}");
    } else {
        println!(
            "spec-plan draft={} target={} speedup_bps={} draft_len={} verifiers={}",
            plan.draft_arch,
            plan.target_arch,
            plan.expected_speedup_bps,
            plan.draft_len,
            plan.verifiers.len()
        );
        for v in &plan.verifiers {
            println!("  verifier={} device={}", v.node, v.device);
            println!("    serve: {}", v.serve_verify_argv.join(" "));
            println!("    mesh:  {}", v.mesh_argv.join(" "));
        }
        println!("  coord: {}", plan.coord_mesh_argv.join(" "));
        println!("  run:   {}", plan.spec_run_argv.join(" "));
    }
    Ok(())
}

fn run_pipe_plan(args: &[String]) -> Result<(), String> {
    use srx_llm::{
        FleetPipelineOptions, KvQuantMode, build_fleet_pipeline_plan, parse_fleet_node_spec,
        parse_gguf_header,
    };
    use srx_proto::{DonorProfile, MeshTrustTier, WiredLinkMetrics};
    use std::path::Path;

    let gguf_raw =
        parse_flag_val(args, "--gguf")?.ok_or_else(|| "missing required --gguf".to_owned())?;
    reject_cli_control(gguf_raw, "--gguf")?;
    if gguf_raw.is_empty() {
        return Err("--gguf must not be empty".to_owned());
    }

    let mut nodes = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--node" {
            let Some(val) = args.get(i + 1) else {
                return Err("missing value for --node".to_owned());
            };
            reject_cli_control(val, "--node")?;
            nodes.push(parse_fleet_node_spec(val)?);
            i += 2;
            continue;
        }
        if let Some(val) = args[i].strip_prefix("--node=") {
            reject_cli_control(val, "--node")?;
            nodes.push(parse_fleet_node_spec(val)?);
        }
        i += 1;
    }

    let header = parse_gguf_header(Path::new(gguf_raw)).map_err(|e| e.to_string())?;
    let context_tokens: u32 = match parse_flag_val(args, "--ctx")? {
        Some(raw) => {
            reject_cli_control(raw, "--ctx")?;
            raw.parse::<u32>()
                .map_err(|_| format!("invalid --ctx '{raw}'"))?
        }
        None => header.context_length.unwrap_or(4_096).clamp(1, 4_096),
    };
    let kv_quant = parse_strict_kv_quant_flag(args)?.unwrap_or(KvQuantMode::Q8_0);
    let group_size: u16 = match parse_flag_val(args, "--group-size")? {
        Some(raw) => {
            reject_cli_control(raw, "--group-size")?;
            raw.parse::<u16>()
                .map_err(|_| format!("invalid --group-size '{raw}'"))?
        }
        None => 32,
    };
    let egress = match parse_flag_val(args, "--egress")? {
        Some(raw) => {
            reject_cli_control(raw, "--egress")?;
            parse_egress(raw).ok_or_else(|| format!("invalid --egress '{raw}'"))?
        }
        None => EgressTier::LanVpnMesh,
    };
    let trust_tier = match parse_flag_val(args, "--trust")? {
        Some(raw) => {
            reject_cli_control(raw, "--trust")?;
            match raw.to_ascii_lowercase().as_str() {
                "personal-fleet" | "personal_fleet" | "personal" => MeshTrustTier::PersonalFleet,
                "team-peer" | "team_peer" | "team" => MeshTrustTier::TeamPeer,
                other => {
                    return Err(format!(
                        "invalid --trust '{other}': expected 'personal-fleet' or 'team-peer'"
                    ));
                }
            }
        }
        None => MeshTrustTier::PersonalFleet,
    };
    let donor_profile = match parse_flag_val(args, "--donor-profile")? {
        Some(raw) => {
            reject_cli_control(raw, "--donor-profile")?;
            match raw.to_ascii_lowercase().as_str() {
                "off" => DonorProfile::Off,
                "opportunistic" => DonorProfile::Opportunistic,
                "dedicated" => DonorProfile::Dedicated,
                other => {
                    return Err(format!(
                        "invalid --donor-profile '{other}': expected 'off', 'opportunistic', or 'dedicated'"
                    ));
                }
            }
        }
        None => DonorProfile::Dedicated,
    };
    let rtt_us: u32 = match parse_flag_val(args, "--rtt-us")? {
        Some(raw) => {
            reject_cli_control(raw, "--rtt-us")?;
            raw.parse::<u32>()
                .map_err(|_| format!("invalid --rtt-us '{raw}'"))?
        }
        None => 500,
    };
    let bandwidth_mbps: u32 = match parse_flag_val(args, "--bandwidth-mbps")? {
        Some(raw) => {
            reject_cli_control(raw, "--bandwidth-mbps")?;
            raw.parse::<u32>()
                .map_err(|_| format!("invalid --bandwidth-mbps '{raw}'"))?
        }
        None => 10_000,
    };
    let sock_dir = parse_flag_val(args, "--sock-dir")?.unwrap_or("/tmp/srx-pipe");
    reject_cli_control(sock_dir, "--sock-dir")?;
    let state_dir = parse_flag_val(args, "--state-dir")?.unwrap_or(".srx/mesh");
    reject_cli_control(state_dir, "--state-dir")?;
    let ring = !args.iter().any(|a| a == "--linear");
    let wired = !args.iter().any(|a| a == "--wireless");
    let as_json = args.iter().any(|a| a == "--json");

    let plan = build_fleet_pipeline_plan(
        &header,
        &nodes,
        &FleetPipelineOptions {
            model_path: gguf_raw.to_owned(),
            context_tokens,
            kv_quant,
            group_size,
            ring,
            egress,
            trust_tier,
            donor_profile,
            link: WiredLinkMetrics {
                wired,
                rtt_us,
                bandwidth_mbps,
            },
            sock_dir: sock_dir.to_owned(),
            state_dir: state_dir.to_owned(),
        },
    )?;

    if as_json {
        let out = serde_json::to_string_pretty(&plan)
            .map_err(|e| format!("encode pipe-plan JSON: {e}"))?;
        println!("{out}");
    } else {
        println!(
            "pipe-plan arch={} quant={} topology={} layers={} ctx={} kv_quant={} all_fit={}",
            plan.architecture,
            plan.quant_label,
            plan.topology,
            plan.total_layers,
            plan.context_tokens,
            plan.kv_quant,
            plan.all_stages_fit
        );
        for s in &plan.stages {
            println!(
                "  stage={} node={} role={} layers={}..{} est_mib={} budget_mib={} fits={}",
                s.stage.stage_index,
                s.node,
                s.role,
                s.stage.start_layer,
                s.stage.end_layer,
                s.est_total_mib,
                s.budget_mib,
                s.fits
            );
            if !s.serve_stage_argv.is_empty() {
                println!("    serve: {}", s.serve_stage_argv.join(" "));
            }
            if !s.mesh_argv.is_empty() {
                println!("    mesh:  {}", s.mesh_argv.join(" "));
            }
        }
        println!("  run: {}", plan.pipe_run_argv.join(" "));
    }
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("--help");
    let rest = if args.len() > 1 { &args[1..] } else { &[] };
    let as_json = rest.iter().any(|a| a == "--json");

    match cmd {
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("srx-llm {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "catalog" => match run_catalog(rest, as_json) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "probe" => {
            let engines = LocalEndpointProbe::default().probe_all().await;
            if as_json {
                match serde_json::to_string(&engines) {
                    Ok(s) => println!("{s}"),
                    Err(e) => {
                        eprintln!("error: failed to serialize probe output: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            } else if engines.is_empty() {
                println!("no local LLM engines found on loopback");
            } else {
                for engine in engines {
                    println!(
                        "{} {}:{} ({} ms, class={:?})",
                        engine.engine,
                        engine.host,
                        engine.port,
                        engine.latency_ms,
                        engine.runtime_class
                    );
                }
            }
            ExitCode::SUCCESS
        }
        "route" => {
            let mut intent_raw: Option<&str> = None;
            let mut egress_raw: Option<&str> = None;
            let mut author_family: Option<&str> = None;
            let mut i = 0;
            while i < rest.len() {
                let arg = rest[i].as_str();
                match arg {
                    "--json" => {
                        i += 1;
                    }
                    "--intent" | "--egress" | "--author-family" => {
                        let Some(val) = rest.get(i + 1).map(String::as_str) else {
                            eprintln!("error: missing value for {arg}");
                            return ExitCode::FAILURE;
                        };
                        if val.starts_with("--") {
                            eprintln!("error: flag '{val}' passed as value for {arg}");
                            return ExitCode::FAILURE;
                        }
                        let slot = match arg {
                            "--intent" => &mut intent_raw,
                            "--egress" => &mut egress_raw,
                            _ => &mut author_family,
                        };
                        if slot.is_some() {
                            eprintln!("error: duplicate flag {arg}");
                            return ExitCode::FAILURE;
                        }
                        *slot = Some(val);
                        i += 2;
                    }
                    other => {
                        let matched = other
                            .strip_prefix("--intent=")
                            .map(|v| ("--intent", v))
                            .or_else(|| other.strip_prefix("--egress=").map(|v| ("--egress", v)))
                            .or_else(|| {
                                other
                                    .strip_prefix("--author-family=")
                                    .map(|v| ("--author-family", v))
                            });
                        let Some((flag, val)) = matched else {
                            eprintln!("error: unknown flag '{other}'");
                            return ExitCode::FAILURE;
                        };
                        let slot = match flag {
                            "--intent" => &mut intent_raw,
                            "--egress" => &mut egress_raw,
                            _ => &mut author_family,
                        };
                        if slot.is_some() {
                            eprintln!("error: duplicate flag {flag}");
                            return ExitCode::FAILURE;
                        }
                        *slot = Some(val);
                        i += 1;
                    }
                }
            }
            let intent_str = intent_raw.unwrap_or("standard");
            let Some(intent) = parse_intent(intent_str) else {
                eprintln!("error: unknown intent '{intent_str}'");
                return ExitCode::FAILURE;
            };
            let egress_str = egress_raw.unwrap_or("airgap");
            let Some(egress) = parse_egress(egress_str) else {
                eprintln!("error: unknown egress tier '{egress_str}'");
                return ExitCode::FAILURE;
            };

            let ladder = FallbackLadder::default_ladder();
            let resolved = match ladder.resolve(intent, egress, author_family) {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("error: {err}");
                    return ExitCode::FAILURE;
                }
            };
            if as_json {
                println!(
                    "{}",
                    serde_json::json!({
                        "intent": format!("{intent:?}"),
                        "egress": format!("{egress:?}"),
                        "author_family": author_family,
                        "candidates": resolved,
                    })
                );
            } else {
                for candidate in resolved {
                    println!(
                        "{}/{} family={} local={}",
                        candidate.provider,
                        candidate.model_id,
                        candidate.family,
                        candidate.is_local
                    );
                }
            }
            ExitCode::SUCCESS
        }
        "chat" => match run_chat(rest).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "status" => run_status(rest, as_json).await,
        "fit" => match run_fit(rest, as_json) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "recommend" => match run_recommend(rest, as_json) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "bench-pipe" => match run_bench_pipe(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "serve" => {
            #[cfg(unix)]
            {
                match serve_impl::run_serve(rest).await {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(err) => {
                        eprintln!("error: {err}");
                        ExitCode::FAILURE
                    }
                }
            }
            #[cfg(not(unix))]
            {
                eprintln!("error: srx-llm serve is not yet supported on non-Unix platforms");
                ExitCode::FAILURE
            }
        }
        "serve-stage" => match run_serve_stage(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "pipe-run" => match run_pipe_run(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "pipe-plan" => match run_pipe_plan(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "serve-verify" => match run_serve_verify(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "spec-run" => match run_spec_run(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "spec-plan" => match run_spec_plan(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        "grammar-trace" => run_grammar_trace(rest),
        other => {
            eprintln!("error: unknown command '{other}'");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn run_grammar_trace(args: &[String]) -> ExitCode {
    let as_json = args.iter().any(|a| a == "--json");
    if let Some(bad) = args.iter().find(|a| a.as_str() != "--json") {
        eprintln!("error: unknown flag '{bad}' for grammar-trace");
        return ExitCode::FAILURE;
    }
    #[cfg(feature = "local-infer")]
    {
        const SCHEMA: &str = r#"{"type":"object","properties":{"tool":{"type":"string"},"path":{"type":"string"}},"required":["tool","path"],"additionalProperties":false}"#;
        let cases: &[(&str, &str, bool)] = &[
            (
                "valid-tool-call",
                r#"{"tool":"read_file","path":"src/main.rs"}"#,
                true,
            ),
            (
                "malformed-unquoted-key",
                r#"{tool:"read_file","path":"src/main.rs"}"#,
                false,
            ),
            (
                "whitespace-cap-20",
                r#"{"tool":                     "read_file","path":"src/main.rs"}"#,
                false,
            ),
        ];
        let mut results = Vec::with_capacity(cases.len());
        let mut all_ok = true;
        for &(id, input, expected_accepted) in cases {
            match srx_llm::gguf_engine::trace_json_schema_bytes(SCHEMA, input.as_bytes()) {
                Ok(outcome) => {
                    let ok = outcome.accepted == expected_accepted;
                    if !ok {
                        all_ok = false;
                    }
                    results.push(serde_json::json!({
                        "id": id,
                        "expected_accepted": expected_accepted,
                        "accepted": outcome.accepted,
                        "accepted_bytes": outcome.accepted_bytes,
                        "total_bytes": outcome.total_bytes,
                        "passed": ok,
                    }));
                }
                Err(err) => {
                    eprintln!("error: grammar-trace case '{id}' failed: {err}");
                    return ExitCode::FAILURE;
                }
            }
        }
        let payload = serde_json::json!({
            "schema": "sharbh.proof-lab/v1",
            "lab": "grammar",
            "status": "LocalLive",
            "engine": "llguidance",
            "provenance": "Local Engine · Lab Fixture",
            "whitespace_pattern": srx_llm::gguf_engine::JSON_WHITESPACE_PATTERN,
            "cases": results,
            "passed": all_ok,
        });
        if as_json {
            println!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_else(|_| payload.to_string())
            );
        } else {
            println!(
                "Sharbh Proof Lab (grammar): {} [LocalLive · llguidance]",
                if all_ok { "PASS" } else { "FAIL" }
            );
            for item in &results {
                println!(
                    "  {} accepted={} ({}/{} B)",
                    item["id"], item["accepted"], item["accepted_bytes"], item["total_bytes"]
                );
            }
        }
        if all_ok {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    }
    #[cfg(not(feature = "local-infer"))]
    {
        let payload = serde_json::json!({
            "schema": "sharbh.proof-lab/v1",
            "lab": "grammar",
            "status": "Blocked_MissingPrereq",
            "engine": "unavailable",
            "provenance": "Local Engine · Missing Feature",
            "reason": "srx-llm was built without --features local-infer (llguidance disabled)",
            "rebuild_cmd": "cargo build -p srx-llm --features local-infer --bin srx-llm",
            "passed": false,
        });
        if as_json {
            println!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_else(|_| payload.to_string())
            );
        } else {
            println!(
                "Sharbh Proof Lab (grammar): BLOCKED (Blocked_MissingPrereq) — rebuild with: cargo build -p srx-llm --features local-infer --bin srx-llm"
            );
        }
        ExitCode::from(2)
    }
}

#[cfg(test)]
mod bench_rss_tests {
    use super::*;

    #[test]
    fn bench_rss_temp_file_read_is_bounded_and_rejects_symlinks() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("srx-llm-rss-t-{}-{nanos}", std::process::id()));
        assert!(std::fs::create_dir_all(&dir).is_ok());

        let normal = dir.join("rss.txt");
        assert!(std::fs::write(&normal, "123456 maximum resident set size\n").is_ok());
        assert!(
            read_temp_file_bounded_nofollow(&normal, MAX_BENCH_RSS_FILE_BYTES)
                .is_some_and(|s| s.contains("123456"))
        );

        let oversized = dir.join("big.txt");
        assert!(
            std::fs::write(
                &oversized,
                vec![b'a'; (MAX_BENCH_RSS_FILE_BYTES + 1) as usize]
            )
            .is_ok()
        );
        assert!(read_temp_file_bounded_nofollow(&oversized, MAX_BENCH_RSS_FILE_BYTES).is_none());

        #[cfg(unix)]
        {
            let link = dir.join("link.txt");
            assert!(std::os::unix::fs::symlink(&normal, &link).is_ok());
            assert!(read_temp_file_bounded_nofollow(&link, MAX_BENCH_RSS_FILE_BYTES).is_none());
        }

        let created = create_private_bench_rss_file();
        assert!(created.as_ref().is_some_and(|p| p.is_file()));
        if let Some(p) = created {
            let _ = std::fs::remove_file(p);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }
}
