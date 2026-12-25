#![forbid(unsafe_code)]

//! Phase 2 wired `--dedicated` `PersonalFleet` pipeline-parallelism tests (`ADR-0022`).

use srx_llm::{
    ACTIVATION_WIRE_HEADER_LEN, PipelineRejectReason, check_wired_pipeline_gate,
    decode_quantized_activation_wire, dequantize_activation_group_i8,
    encode_quantized_activation_wire, plan_pipeline_stages, quantize_activation_group_i8,
};
use srx_proto::{DonorProfile, EgressTier, MeshTrustTier, WiredLinkMetrics};

#[test]
fn wired_pipeline_gate_enforces_all_prerequisites() {
    let ok_link = WiredLinkMetrics {
        wired: true,
        rtt_us: 1_500,
        bandwidth_mbps: 10_000,
    };
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            ok_link,
        ),
        Ok(())
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::AirgapLocal,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            ok_link,
        ),
        Err(PipelineRejectReason::AirgapForbidden)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::TeamPeer,
            DonorProfile::Dedicated,
            ok_link,
        ),
        Err(PipelineRejectReason::TrustTierMustBePersonalFleet)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Opportunistic,
            ok_link,
        ),
        Err(PipelineRejectReason::DonorMustBeDedicated)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            WiredLinkMetrics {
                wired: false,
                ..ok_link
            },
        ),
        Err(PipelineRejectReason::LinkNotWired)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            WiredLinkMetrics {
                rtt_us: 2_001,
                ..ok_link
            },
        ),
        Err(PipelineRejectReason::RttExceeds2Ms)
    );
    assert_eq!(
        check_wired_pipeline_gate(
            EgressTier::LanVpnMesh,
            MeshTrustTier::PersonalFleet,
            DonorProfile::Dedicated,
            WiredLinkMetrics {
                bandwidth_mbps: 4_999,
                ..ok_link
            },
        ),
        Err(PipelineRejectReason::BandwidthBelow5Gbps)
    );
}

#[test]
fn pipeline_planner_partitions_homogeneously_and_heterogeneously() -> Result<(), String> {
    let even = plan_pipeline_stages(64, &[16_384, 16_384, 16_384, 16_384])?;
    assert_eq!(even.len(), 4);
    assert!(even[0].owns_embedding && !even[0].owns_lm_head);
    assert!(!even[3].owns_embedding && even[3].owns_lm_head);
    let mut cursor = 0u16;
    for st in &even {
        assert_eq!(st.start_layer, cursor);
        assert_eq!(st.end_layer - st.start_layer, 16);
        cursor = st.end_layer;
    }
    assert_eq!(cursor, 64);

    let hetero = plan_pipeline_stages(40, &[8_192, 24_576])?;
    assert_eq!(hetero[0].start_layer, 0);
    assert_eq!(hetero[0].end_layer, hetero[1].start_layer);
    assert_eq!(hetero[1].end_layer, 40);
    assert!(hetero[1].end_layer - hetero[1].start_layer > hetero[0].end_layer);

    assert!(plan_pipeline_stages(2, &[1024, 1024, 1024]).is_err());
    assert!(plan_pipeline_stages(8, &[1024, 0]).is_err());
    Ok(())
}

#[test]
fn activation_group_i8_round_trips_and_rejects_non_finite() -> Result<(), String> {
    let values: Vec<f32> = (0..128).map(|i| (i as f32 - 64.0) * 0.25).collect();
    let block = quantize_activation_group_i8(&values, 4, 32, 16, 1)?;
    assert_eq!(block.header.scales_count, 8);
    let recon = dequantize_activation_group_i8(&block)?;
    let max_err = values
        .iter()
        .zip(recon.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    // Max dynamic range is 32.0; 1% = 0.32.
    assert!(max_err < 0.32, "round-trip error too large: {max_err}");

    let zeros = vec![0.0f32; 32];
    let zblock = quantize_activation_group_i8(&zeros, 2, 16, 8, 0)?;
    assert_eq!(dequantize_activation_group_i8(&zblock)?, zeros);

    assert!(quantize_activation_group_i8(&[f32::NAN; 4], 2, 2, 2, 0).is_err());
    assert!(quantize_activation_group_i8(&[f32::INFINITY; 4], 2, 2, 2, 0).is_err());
    Ok(())
}

#[test]
fn activation_wire_codec_round_trips_and_rejects_malformed_frames() -> Result<(), String> {
    let values: Vec<f32> = (0..64).map(|i| (i as f32 - 32.0) * 0.5).collect();
    let block = quantize_activation_group_i8(&values, 2, 32, 16, 1)?;
    let wire = encode_quantized_activation_wire(&block)?;
    assert_eq!(wire.len(), ACTIVATION_WIRE_HEADER_LEN + 4 * 4 + 64);

    let decoded = decode_quantized_activation_wire(&wire)?;
    assert_eq!(decoded, block);

    assert!(decode_quantized_activation_wire(&wire[..10]).is_err());
    assert!(decode_quantized_activation_wire(&wire[..wire.len() - 1]).is_err());

    let mut bad_scale = wire.clone();
    bad_scale[16..20].copy_from_slice(&0.0f32.to_le_bytes());
    assert!(decode_quantized_activation_wire(&bad_scale).is_err());
    bad_scale[16..20].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(decode_quantized_activation_wire(&bad_scale).is_err());
    Ok(())
}

#[cfg(feature = "local-infer")]
#[test]
fn gqa_stage_validates_bounds_and_quantized_handoff_shape() -> Result<(), Box<dyn std::error::Error>>
{
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{ArchSpec, kv::KvSlot, validate_stage_plan};
    use srx_proto::PipelineStagePlan;

    let spec = ArchSpec {
        arch: "qwen2".to_owned(),
        block_count: 32,
        embedding_length: 64,
        head_count: 4,
        head_count_kv: 2,
        head_dim: 16,
        context_length: 1024,
        rms_norm_eps: 1e-5,
        rope_freq_base: 10_000.0,
        rope_is_neox: true,
        sliding_window: None,
        expert_count: 0,
        expert_used_count: 0,
        norm_topk_prob: false,
    };

    let stages = plan_pipeline_stages(32, &[8_192, 8_192])?;
    for st in &stages {
        let (s, e) = validate_stage_plan(&spec, st)?;
        assert_eq!(s, usize::from(st.start_layer));
        assert_eq!(e, usize::from(st.end_layer));
    }

    let empty = PipelineStagePlan {
        stage_index: 0,
        stage_count: 1,
        start_layer: 4,
        end_layer: 4,
        owns_embedding: false,
        owns_lm_head: false,
    };
    let inverted = PipelineStagePlan {
        start_layer: 8,
        end_layer: 4,
        ..empty
    };
    let oob = PipelineStagePlan {
        start_layer: 16,
        end_layer: 33,
        ..empty
    };
    assert!(validate_stage_plan(&spec, &empty).is_err());
    assert!(validate_stage_plan(&spec, &inverted).is_err());
    assert!(validate_stage_plan(&spec, &oob).is_err());

    let mut kv = KvSlot::new(16, 2, 16, 64, DType::F32, Device::Cpu);
    kv.commit_hidden_positions(4, 0);
    assert_eq!(kv.valid_len(), 4);
    kv.commit_hidden_positions(1, 4);
    assert_eq!(kv.valid_len(), 5);

    let data: Vec<f32> = (0..(4 * 64)).map(|i| (i as f32 - 128.0) * 0.125).collect();
    let hidden = Tensor::from_vec(data.clone(), (1, 4, 64), &Device::Cpu)?;
    let flat = hidden.flatten_all()?.to_vec1::<f32>()?;
    let block = quantize_activation_group_i8(&flat, 4, 64, 16, 0)?;
    let recon = dequantize_activation_group_i8(&block)?;
    let recon_tensor = Tensor::from_vec(recon.clone(), (1, 4, 64), &Device::Cpu)?;
    assert_eq!(recon_tensor.dims3()?, (1, 4, 64));

    let max_err = data
        .iter()
        .zip(recon.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    // Max dynamic range is 32.0; 1% = 0.32.
    assert!(max_err < 0.32, "stage handoff error too large: {max_err}");
    Ok(())
}

#[cfg(feature = "local-infer")]
#[test]
fn gqa_two_stage_pipeline_matches_full_model_logits_and_quantized_handoff()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{GqaModel, GqaStage, kv::KvSlot};
    use std::io::Cursor;

    const VOCAB: usize = 32;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const HEADS_KV: usize = 2;
    const Q_DIM: usize = HEADS * HEAD_DIM;
    const KV_DIM: usize = HEADS_KV * HEAD_DIM;
    const HIDDEN: usize = 64;
    const INTER: usize = 128;
    const LAYERS: usize = 2;
    const CONTEXT: usize = 64;

    let det_q8 = |rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let len = rows * cols;
        let data: Vec<f32> = (0..len)
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.06)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::Q8_0)
    };
    let norm_f32 = |len: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..len)
            .map(|i| 1.0 + (((i as f32) * 0.11 + seed).cos()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, len, &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::F32)
    };
    let argmax = |xs: &[f32]| -> Result<usize, Box<dyn std::error::Error>> {
        let (idx, _) = xs
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("empty logits")?;
        Ok(idx)
    };
    let max_diff = |a: &[f32], b: &[f32]| -> f32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max)
    };

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("llama".to_owned()),
        ),
        ("llama.block_count", gguf_file::Value::U32(LAYERS as u32)),
        (
            "llama.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        (
            "llama.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "llama.attention.head_count_kv",
            gguf_file::Value::U32(HEADS_KV as u32),
        ),
        (
            "llama.context_length",
            gguf_file::Value::U32(CONTEXT as u32),
        ),
        (
            "llama.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("llama.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "llama.rope.dimension_count",
            gguf_file::Value::U32(HEAD_DIM as u32),
        ),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let mut owned_tensors: Vec<(String, QTensor)> = vec![
        ("token_embd.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.1)?),
        ("output_norm.weight".to_owned(), norm_f32(HIDDEN, 0.2)?),
        ("output.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.15)?),
    ];
    for layer in 0..LAYERS {
        let s = (layer as f32) * 3.1;
        let p = format!("blk.{layer}");
        owned_tensors.push((format!("{p}.attn_norm.weight"), norm_f32(HIDDEN, 0.3 + s)?));
        owned_tensors.push((format!("{p}.ffn_norm.weight"), norm_f32(HIDDEN, 0.4 + s)?));
        owned_tensors.push((
            format!("{p}.attn_q.weight"),
            det_q8(Q_DIM, HIDDEN, 0.5 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k.weight"),
            det_q8(KV_DIM, HIDDEN, 0.6 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_v.weight"),
            det_q8(KV_DIM, HIDDEN, 0.7 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_output.weight"),
            det_q8(HIDDEN, Q_DIM, 0.8 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate.weight"),
            det_q8(INTER, HIDDEN, 0.9 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_up.weight"),
            det_q8(INTER, HIDDEN, 1.0 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_down.weight"),
            det_q8(HIDDEN, INTER, 1.1 + s)?,
        ));
    }
    let tensor_refs: Vec<(&str, &QTensor)> = owned_tensors
        .iter()
        .map(|(name, t)| (name.as_str(), t))
        .collect();

    let mut gguf_writer = Cursor::new(Vec::new());
    gguf_file::write(&mut gguf_writer, &metadata_refs, &tensor_refs)?;
    let gguf_bytes = gguf_writer.into_inner();

    let device = Device::Cpu;
    let mut c_full = Cursor::new(gguf_bytes.as_slice());
    let ct_full = gguf_file::Content::read(&mut c_full)?;
    let full = GqaModel::from_gguf("llama", &ct_full, &mut c_full, &device)?;
    let mut kv_full = KvSlot::new(
        LAYERS,
        HEADS_KV,
        HEAD_DIM,
        CONTEXT,
        DType::F32,
        device.clone(),
    );
    let full_prefill = full
        .forward_last_logits(&mut kv_full, &[2, 3, 4], 0)?
        .to_vec1::<f32>()?;
    let full_decode = full
        .forward_last_logits(&mut kv_full, &[5], 3)?
        .to_vec1::<f32>()?;

    let plans = plan_pipeline_stages(LAYERS as u16, &[8_192, 8_192])?;
    let mut c0 = Cursor::new(gguf_bytes.as_slice());
    let ct0 = gguf_file::Content::read(&mut c0)?;
    let stage0 = GqaStage::from_gguf_stage("llama", &ct0, &mut c0, plans[0], &device)?;
    let mut c1 = Cursor::new(gguf_bytes.as_slice());
    let ct1 = gguf_file::Content::read(&mut c1)?;
    let stage1 = GqaStage::from_gguf_stage("llama", &ct1, &mut c1, plans[1], &device)?;

    assert_eq!(stage0.local_layer_count(), 1);
    assert_eq!(stage1.local_layer_count(), 1);

    // Fail-closed ownership guards.
    let mut kv0 = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    let mut kv1 = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    assert!(
        stage1
            .forward_tokens_to_hidden(&mut kv1, &[2, 3], 0)
            .is_err()
    );

    // 1. Unquantized 2-stage equivalence on prefill + decode.
    let h0_pre = stage0.forward_tokens_to_hidden(&mut kv0, &[2, 3, 4], 0)?;
    assert!(stage0.project_last_logits(&h0_pre).is_err());
    let h1_pre = stage1.forward_hidden_to_hidden(&mut kv1, &h0_pre, 0)?;
    let st_prefill = stage1.project_last_logits(&h1_pre)?.to_vec1::<f32>()?;
    assert!(
        max_diff(&full_prefill, &st_prefill) < 1e-4,
        "prefill drift={}",
        max_diff(&full_prefill, &st_prefill)
    );

    let h0_dec = stage0.forward_tokens_to_hidden(&mut kv0, &[5], 3)?;
    let h1_dec = stage1.forward_hidden_to_hidden(&mut kv1, &h0_dec, 3)?;
    let st_decode = stage1.project_last_logits(&h1_dec)?.to_vec1::<f32>()?;
    assert_eq!(kv0.valid_len(), 4);
    assert_eq!(kv1.valid_len(), 4);
    assert!(
        max_diff(&full_decode, &st_decode) < 1e-4,
        "decode drift={}",
        max_diff(&full_decode, &st_decode)
    );

    // 2. Group-wise i8 quantized activation handoff across stages.
    let mut kv0_q = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    let mut kv1_q = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    let quant_handoff = |h: &Tensor, seq_len: u32| -> Result<Tensor, Box<dyn std::error::Error>> {
        let flat = h.flatten_all()?.to_vec1::<f32>()?;
        let block = quantize_activation_group_i8(&flat, seq_len, HIDDEN as u32, 16, 0)?;
        let wire = encode_quantized_activation_wire(&block)?;
        let decoded = decode_quantized_activation_wire(&wire)?;
        let recon = dequantize_activation_group_i8(&decoded)?;
        Ok(Tensor::from_vec(
            recon,
            (1, seq_len as usize, HIDDEN),
            &device,
        )?)
    };

    let h0q_pre = stage0.forward_tokens_to_hidden(&mut kv0_q, &[2, 3, 4], 0)?;
    let h0q_pre_wire = quant_handoff(&h0q_pre, 3)?;
    let h1q_pre = stage1.forward_hidden_to_hidden(&mut kv1_q, &h0q_pre_wire, 0)?;
    let q_prefill = stage1.project_last_logits(&h1q_pre)?.to_vec1::<f32>()?;
    assert!(q_prefill.iter().all(|v| v.is_finite()));
    assert_eq!(argmax(&q_prefill)?, argmax(&full_prefill)?);
    assert!(
        max_diff(&full_prefill, &q_prefill) < 0.15,
        "quantized prefill drift={}",
        max_diff(&full_prefill, &q_prefill)
    );

    let h0q_dec = stage0.forward_tokens_to_hidden(&mut kv0_q, &[5], 3)?;
    let h0q_dec_wire = quant_handoff(&h0q_dec, 1)?;
    let h1q_dec = stage1.forward_hidden_to_hidden(&mut kv1_q, &h0q_dec_wire, 3)?;
    let q_decode = stage1.project_last_logits(&h1q_dec)?.to_vec1::<f32>()?;
    assert!(q_decode.iter().all(|v| v.is_finite()));
    assert_eq!(argmax(&q_decode)?, argmax(&full_decode)?);
    assert!(
        max_diff(&full_decode, &q_decode) < 0.15,
        "quantized decode drift={}",
        max_diff(&full_decode, &q_decode)
    );
    Ok(())
}

#[cfg(feature = "local-infer")]
#[test]
fn gqa_moe_full_model_two_stage_pipeline_and_speculative_verify()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{ArchSpec, GqaModel, GqaStage, kv::KvSlot};
    use srx_proto::SpecDraftBatchReq;
    use std::io::Cursor;

    const VOCAB: usize = 32;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const HEADS_KV: usize = 2;
    const Q_DIM: usize = HEADS * HEAD_DIM;
    const KV_DIM: usize = HEADS_KV * HEAD_DIM;
    const HIDDEN: usize = 64;
    const INTER: usize = 64;
    const EXPERTS: usize = 4;
    const TOP_K: usize = 2;
    const LAYERS: usize = 2;
    const CONTEXT: usize = 64;

    let det_q8 = |rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let len = rows * cols;
        let data: Vec<f32> = (0..len)
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.06)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::Q8_0)
    };
    let det_q8_3d =
        |exps: usize, rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
            let len = exps * rows * cols;
            let data: Vec<f32> = (0..len)
                .map(|i| (((i as f32) * 0.13 + seed).sin()) * 0.05)
                .collect();
            let t = Tensor::from_vec(data, (exps, rows, cols), &Device::Cpu)?;
            QTensor::quantize(&t, GgmlDType::Q8_0)
        };
    let norm_f32 = |len: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..len)
            .map(|i| 1.0 + (((i as f32) * 0.11 + seed).cos()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, len, &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::F32)
    };
    let argmax = |xs: &[f32]| -> Result<usize, Box<dyn std::error::Error>> {
        let (idx, _) = xs
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("empty logits")?;
        Ok(idx)
    };
    let max_diff = |a: &[f32], b: &[f32]| -> f32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max)
    };

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("qwen3moe".to_owned()),
        ),
        ("qwen3moe.block_count", gguf_file::Value::U32(LAYERS as u32)),
        (
            "qwen3moe.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        (
            "qwen3moe.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "qwen3moe.attention.head_count_kv",
            gguf_file::Value::U32(HEADS_KV as u32),
        ),
        (
            "qwen3moe.attention.key_length",
            gguf_file::Value::U32(HEAD_DIM as u32),
        ),
        (
            "qwen3moe.context_length",
            gguf_file::Value::U32(CONTEXT as u32),
        ),
        (
            "qwen3moe.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("qwen3moe.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "qwen3moe.expert_count",
            gguf_file::Value::U32(EXPERTS as u32),
        ),
        (
            "qwen3moe.expert_used_count",
            gguf_file::Value::U32(TOP_K as u32),
        ),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let mut owned_tensors: Vec<(String, QTensor)> = vec![
        ("token_embd.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.2)?),
        ("output_norm.weight".to_owned(), norm_f32(HIDDEN, 0.3)?),
        ("output.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.25)?),
    ];
    for layer in 0..LAYERS {
        let s = (layer as f32) * 2.9;
        let p = format!("blk.{layer}");
        owned_tensors.push((format!("{p}.attn_norm.weight"), norm_f32(HIDDEN, 0.4 + s)?));
        owned_tensors.push((format!("{p}.ffn_norm.weight"), norm_f32(HIDDEN, 0.5 + s)?));
        owned_tensors.push((
            format!("{p}.attn_q_norm.weight"),
            norm_f32(HEAD_DIM, 0.6 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k_norm.weight"),
            norm_f32(HEAD_DIM, 0.7 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_q.weight"),
            det_q8(Q_DIM, HIDDEN, 0.8 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k.weight"),
            det_q8(KV_DIM, HIDDEN, 0.9 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_v.weight"),
            det_q8(KV_DIM, HIDDEN, 1.0 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_output.weight"),
            det_q8(HIDDEN, Q_DIM, 1.1 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_inp.weight"),
            det_q8(EXPERTS, HIDDEN, 1.2 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.3 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_up_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.4 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_down_exps.weight"),
            det_q8_3d(EXPERTS, HIDDEN, INTER, 1.5 + s)?,
        ));
    }
    let tensor_refs: Vec<(&str, &QTensor)> = owned_tensors
        .iter()
        .map(|(name, t)| (name.as_str(), t))
        .collect();

    let mut gguf_writer = Cursor::new(Vec::new());
    gguf_file::write(&mut gguf_writer, &metadata_refs, &tensor_refs)?;
    let gguf_bytes = gguf_writer.into_inner();

    let device = Device::Cpu;
    let mut c_spec = Cursor::new(gguf_bytes.as_slice());
    let ct_spec = gguf_file::Content::read(&mut c_spec)?;
    let spec = ArchSpec::from_gguf("qwen3moe", &ct_spec)?;
    assert_eq!(spec.expert_count, EXPERTS);
    assert_eq!(spec.expert_used_count, TOP_K);
    assert!(spec.norm_topk_prob);
    assert!(spec.rope_is_neox);

    let mut c_full = Cursor::new(gguf_bytes.as_slice());
    let ct_full = gguf_file::Content::read(&mut c_full)?;
    let full = GqaModel::from_gguf("qwen3moe", &ct_full, &mut c_full, &device)?;
    let mut kv_full = KvSlot::new(
        LAYERS,
        HEADS_KV,
        HEAD_DIM,
        CONTEXT,
        DType::F32,
        device.clone(),
    );
    let full_prefill = full
        .forward_last_logits(&mut kv_full, &[1, 2, 3], 0)?
        .to_vec1::<f32>()?;
    let full_decode = full
        .forward_last_logits(&mut kv_full, &[4], 3)?
        .to_vec1::<f32>()?;
    assert!(full_prefill.iter().all(|v| v.is_finite()));
    assert!(full_decode.iter().all(|v| v.is_finite()));

    let plans = plan_pipeline_stages(LAYERS as u16, &[8_192, 8_192])?;
    let mut c0 = Cursor::new(gguf_bytes.as_slice());
    let ct0 = gguf_file::Content::read(&mut c0)?;
    let stage0 = GqaStage::from_gguf_stage("qwen3moe", &ct0, &mut c0, plans[0], &device)?;
    let mut c1 = Cursor::new(gguf_bytes.as_slice());
    let ct1 = gguf_file::Content::read(&mut c1)?;
    let stage1 = GqaStage::from_gguf_stage("qwen3moe", &ct1, &mut c1, plans[1], &device)?;

    let mut kv0 = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    let mut kv1 = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    let h0_pre = stage0.forward_tokens_to_hidden(&mut kv0, &[1, 2, 3], 0)?;
    let h1_pre = stage1.forward_hidden_to_hidden(&mut kv1, &h0_pre, 0)?;
    let st_prefill = stage1.project_last_logits(&h1_pre)?.to_vec1::<f32>()?;
    assert!(
        max_diff(&full_prefill, &st_prefill) < 1e-4,
        "qwen3moe prefill drift={}",
        max_diff(&full_prefill, &st_prefill)
    );

    let h0_dec = stage0.forward_tokens_to_hidden(&mut kv0, &[4], 3)?;
    let h1_dec = stage1.forward_hidden_to_hidden(&mut kv1, &h0_dec, 3)?;
    let st_decode = stage1.project_last_logits(&h1_dec)?.to_vec1::<f32>()?;
    assert!(
        max_diff(&full_decode, &st_decode) < 1e-4,
        "qwen3moe decode drift={}",
        max_diff(&full_decode, &st_decode)
    );

    // Quantized activation wire handoff preserves argmax on qwen3moe.
    let mut kv0_q = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    let mut kv1_q = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    let h0q = stage0.forward_tokens_to_hidden(&mut kv0_q, &[1, 2, 3], 0)?;
    let flat = h0q.flatten_all()?.to_vec1::<f32>()?;
    let block = quantize_activation_group_i8(&flat, 3, HIDDEN as u32, 16, 0)?;
    let wire = encode_quantized_activation_wire(&block)?;
    let decoded = decode_quantized_activation_wire(&wire)?;
    let recon = dequantize_activation_group_i8(&decoded)?;
    let recon_t = Tensor::from_vec(recon, (1, 3, HIDDEN), &device)?;
    let h1q = stage1.forward_hidden_to_hidden(&mut kv1_q, &recon_t, 0)?;
    let q_logits = stage1.project_last_logits(&h1q)?.to_vec1::<f32>()?;
    assert_eq!(argmax(&q_logits)?, argmax(&full_prefill)?);

    // Speculative batch verification accepts matching draft token and rolls back KV on mismatch.
    let mut kv_ref = KvSlot::new(
        LAYERS,
        HEADS_KV,
        HEAD_DIM,
        CONTEXT,
        DType::F32,
        device.clone(),
    );
    let ref_logits = full
        .forward_last_logits(&mut kv_ref, &[1, 2, 3], 0)?
        .to_vec1::<f32>()?;
    let target_tok = argmax(&ref_logits)? as u32;
    let tok_hash = [0x44u8; 32];

    let mut kv_accept = KvSlot::new(
        LAYERS,
        HEADS_KV,
        HEAD_DIM,
        CONTEXT,
        DType::F32,
        device.clone(),
    );
    let _ = full.forward_last_logits(&mut kv_accept, &[1, 2], 0)?;
    let accept_req = SpecDraftBatchReq {
        session_id: [0x11u8; 16],
        round_seq: 1,
        tokenizer_sha256: tok_hash,
        prefix_len: 2,
        draft_tokens: vec![target_tok],
        draft_probs_bps: vec![10_000],
    };
    let accept_resp =
        full.verify_speculative_batch(&mut kv_accept, 3, &accept_req, &tok_hash, &[0])?;
    assert_eq!(accept_resp.accepted_count, 1);
    assert!(accept_resp.bonus_token.is_some());
    assert_eq!(kv_accept.valid_len(), 4);

    let mut kv_reject = KvSlot::new(LAYERS, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device);
    let _ = full.forward_last_logits(&mut kv_reject, &[1, 2], 0)?;
    let bad_draft = (target_tok + 1) % (VOCAB as u32);
    let reject_req = SpecDraftBatchReq {
        session_id: [0x11u8; 16],
        round_seq: 2,
        tokenizer_sha256: tok_hash,
        prefix_len: 2,
        draft_tokens: vec![bad_draft, target_tok],
        draft_probs_bps: vec![10_000, 10_000],
    };
    let reject_resp =
        full.verify_speculative_batch(&mut kv_reject, 3, &reject_req, &tok_hash, &[9_999, 9_999])?;
    assert_eq!(reject_resp.accepted_count, 0);
    assert!(reject_resp.bonus_token.is_some());
    assert_eq!(kv_reject.valid_len(), 3);
    Ok(())
}

#[cfg(feature = "local-infer")]
#[test]
fn gqa_moe_split_experts_shared_expert_and_invalid_metadata_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{ArchSpec, GqaModel, GqaStage, gqa::MAX_GQA_EXPERTS, kv::KvSlot};
    use std::io::Cursor;

    const VOCAB: usize = 32;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const HEADS_KV: usize = 2;
    const Q_DIM: usize = HEADS * HEAD_DIM;
    const KV_DIM: usize = HEADS_KV * HEAD_DIM;
    const HIDDEN: usize = 64;
    const INTER: usize = 64;
    const EXPERTS: usize = 3;
    const TOP_K: usize = 2;
    const LAYERS: usize = 2;
    const CONTEXT: usize = 64;

    let det_q8 = |rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let len = rows * cols;
        let data: Vec<f32> = (0..len)
            .map(|i| (((i as f32) * 0.19 + seed).sin()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::Q8_0)
    };
    let norm_f32 = |len: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..len)
            .map(|i| 1.0 + (((i as f32) * 0.11 + seed).cos()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, len, &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::F32)
    };
    let max_diff = |a: &[f32], b: &[f32]| -> f32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max)
    };

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("qwen2moe".to_owned()),
        ),
        ("qwen2moe.block_count", gguf_file::Value::U32(LAYERS as u32)),
        (
            "qwen2moe.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        (
            "qwen2moe.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "qwen2moe.attention.head_count_kv",
            gguf_file::Value::U32(HEADS_KV as u32),
        ),
        (
            "qwen2moe.context_length",
            gguf_file::Value::U32(CONTEXT as u32),
        ),
        (
            "qwen2moe.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("qwen2moe.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "qwen2moe.expert_count",
            gguf_file::Value::U32(EXPERTS as u32),
        ),
        (
            "qwen2moe.expert_used_count",
            gguf_file::Value::U32(TOP_K as u32),
        ),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let mut owned_tensors: Vec<(String, QTensor)> = vec![
        ("token_embd.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.1)?),
        ("output_norm.weight".to_owned(), norm_f32(HIDDEN, 0.2)?),
        ("output.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.3)?),
    ];
    for layer in 0..LAYERS {
        let s = (layer as f32) * 3.7;
        let p = format!("blk.{layer}");
        owned_tensors.push((format!("{p}.attn_norm.weight"), norm_f32(HIDDEN, 0.4 + s)?));
        owned_tensors.push((format!("{p}.ffn_norm.weight"), norm_f32(HIDDEN, 0.5 + s)?));
        owned_tensors.push((
            format!("{p}.attn_q.weight"),
            det_q8(Q_DIM, HIDDEN, 0.6 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k.weight"),
            det_q8(KV_DIM, HIDDEN, 0.7 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_v.weight"),
            det_q8(KV_DIM, HIDDEN, 0.8 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_output.weight"),
            det_q8(HIDDEN, Q_DIM, 0.9 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_inp.weight"),
            det_q8(EXPERTS, HIDDEN, 1.0 + s)?,
        ));
        for exp in 0..EXPERTS {
            let es = s + (exp as f32) * 0.41;
            owned_tensors.push((
                format!("{p}.ffn_gate.{exp}.weight"),
                det_q8(INTER, HIDDEN, 1.1 + es)?,
            ));
            owned_tensors.push((
                format!("{p}.ffn_up.{exp}.weight"),
                det_q8(INTER, HIDDEN, 1.2 + es)?,
            ));
            owned_tensors.push((
                format!("{p}.ffn_down.{exp}.weight"),
                det_q8(HIDDEN, INTER, 1.3 + es)?,
            ));
        }
        owned_tensors.push((
            format!("{p}.ffn_gate_shexp.weight"),
            det_q8(INTER, HIDDEN, 2.0 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_up_shexp.weight"),
            det_q8(INTER, HIDDEN, 2.1 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_down_shexp.weight"),
            det_q8(HIDDEN, INTER, 2.2 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_inp_shexp.weight"),
            det_q8(1, HIDDEN, 2.3 + s)?,
        ));
    }
    let tensor_refs: Vec<(&str, &QTensor)> = owned_tensors
        .iter()
        .map(|(name, t)| (name.as_str(), t))
        .collect();

    let mut gguf_writer = Cursor::new(Vec::new());
    gguf_file::write(&mut gguf_writer, &metadata_refs, &tensor_refs)?;
    let gguf_bytes = gguf_writer.into_inner();

    let device = Device::Cpu;
    let mut c_full = Cursor::new(gguf_bytes.as_slice());
    let ct_full = gguf_file::Content::read(&mut c_full)?;
    let full = GqaModel::from_gguf("qwen2moe", &ct_full, &mut c_full, &device)?;
    let mut kv_full = KvSlot::new(
        LAYERS,
        HEADS_KV,
        HEAD_DIM,
        CONTEXT,
        DType::F32,
        device.clone(),
    );
    let full_logits = full
        .forward_last_logits(&mut kv_full, &[3, 4], 0)?
        .to_vec1::<f32>()?;
    assert!(full_logits.iter().all(|v| v.is_finite()));

    let plans = plan_pipeline_stages(LAYERS as u16, &[8_192, 8_192])?;
    let mut c0 = Cursor::new(gguf_bytes.as_slice());
    let ct0 = gguf_file::Content::read(&mut c0)?;
    let stage0 = GqaStage::from_gguf_stage("qwen2moe", &ct0, &mut c0, plans[0], &device)?;
    let mut c1 = Cursor::new(gguf_bytes.as_slice());
    let ct1 = gguf_file::Content::read(&mut c1)?;
    let stage1 = GqaStage::from_gguf_stage("qwen2moe", &ct1, &mut c1, plans[1], &device)?;
    let mut kv0 = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    let mut kv1 = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device);
    let h0 = stage0.forward_tokens_to_hidden(&mut kv0, &[3, 4], 0)?;
    let h1 = stage1.forward_hidden_to_hidden(&mut kv1, &h0, 0)?;
    let st_logits = stage1.project_last_logits(&h1)?.to_vec1::<f32>()?;
    assert!(
        max_diff(&full_logits, &st_logits) < 1e-4,
        "qwen2moe split+shared drift={}",
        max_diff(&full_logits, &st_logits)
    );

    // Invalid MoE metadata combinations fail closed.
    let mut ct_zero_used = gguf_file::Content::read(&mut Cursor::new(gguf_bytes.as_slice()))?;
    ct_zero_used.metadata.insert(
        "qwen2moe.expert_used_count".to_owned(),
        gguf_file::Value::U32(0),
    );
    assert!(ArchSpec::from_gguf("qwen2moe", &ct_zero_used).is_err());

    let mut ct_used_gt = gguf_file::Content::read(&mut Cursor::new(gguf_bytes.as_slice()))?;
    ct_used_gt.metadata.insert(
        "qwen2moe.expert_used_count".to_owned(),
        gguf_file::Value::U32((EXPERTS + 1) as u32),
    );
    assert!(ArchSpec::from_gguf("qwen2moe", &ct_used_gt).is_err());

    let mut ct_too_many = gguf_file::Content::read(&mut Cursor::new(gguf_bytes.as_slice()))?;
    ct_too_many.metadata.insert(
        "qwen2moe.expert_count".to_owned(),
        gguf_file::Value::U32((MAX_GQA_EXPERTS + 1) as u32),
    );
    assert!(ArchSpec::from_gguf("qwen2moe", &ct_too_many).is_err());

    Ok(())
}

#[test]
fn final_logits_wire_codec_round_trips_and_rejects_malformed_or_nan() -> Result<(), String> {
    use srx_llm::{FINAL_LOGITS_HEADER_LEN, decode_final_logits_wire, encode_final_logits_wire};

    let logits = [0.25f32, -1.5, 3.75, 0.0];
    let wire = encode_final_logits_wire(2, &logits)?;
    assert_eq!(wire.len(), FINAL_LOGITS_HEADER_LEN + logits.len() * 4);
    let (stage_idx, decoded) = decode_final_logits_wire(&wire)?;
    assert_eq!(stage_idx, 2);
    assert_eq!(decoded, logits);

    assert!(encode_final_logits_wire(0, &[]).is_err());
    assert!(encode_final_logits_wire(0, &[0.1, f32::NAN]).is_err());
    assert!(decode_final_logits_wire(&wire[..4]).is_err());
    assert!(decode_final_logits_wire(&wire[..wire.len() - 1]).is_err());

    let mut bad_reserved = wire.clone();
    bad_reserved[6..8].copy_from_slice(&1u16.to_le_bytes());
    assert!(decode_final_logits_wire(&bad_reserved).is_err());

    let mut nan_wire = wire;
    nan_wire[FINAL_LOGITS_HEADER_LEN..FINAL_LOGITS_HEADER_LEN + 4]
        .copy_from_slice(&f32::INFINITY.to_le_bytes());
    assert!(decode_final_logits_wire(&nan_wire).is_err());
    Ok(())
}

#[cfg(feature = "local-infer")]
#[test]
fn gqa_stage_session_three_stage_wire_pipeline_matches_full_model_argmax()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{
        GqaModel, GqaStage, GqaStageSession, StageWireOutput, decode_final_logits_wire, kv::KvSlot,
    };
    use std::io::Cursor;

    const VOCAB: usize = 32;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const HEADS_KV: usize = 2;
    const Q_DIM: usize = HEADS * HEAD_DIM;
    const KV_DIM: usize = HEADS_KV * HEAD_DIM;
    const HIDDEN: usize = 64;
    const INTER: usize = 64;
    const EXPERTS: usize = 4;
    const TOP_K: usize = 2;
    const LAYERS: usize = 3;
    const CONTEXT: usize = 64;

    let det_q8 = |rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..(rows * cols))
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::Q8_0)
    };
    let det_q8_3d =
        |exps: usize, rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
            let data: Vec<f32> = (0..(exps * rows * cols))
                .map(|i| (((i as f32) * 0.13 + seed).sin()) * 0.04)
                .collect();
            let t = Tensor::from_vec(data, (exps, rows, cols), &Device::Cpu)?;
            QTensor::quantize(&t, GgmlDType::Q8_0)
        };
    let norm_f32 = |len: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..len)
            .map(|i| 1.0 + (((i as f32) * 0.11 + seed).cos()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, len, &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::F32)
    };
    let argmax = |xs: &[f32]| -> Result<usize, Box<dyn std::error::Error>> {
        let (idx, _) = xs
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("empty logits")?;
        Ok(idx)
    };

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("qwen3moe".to_owned()),
        ),
        ("qwen3moe.block_count", gguf_file::Value::U32(LAYERS as u32)),
        (
            "qwen3moe.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        (
            "qwen3moe.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "qwen3moe.attention.head_count_kv",
            gguf_file::Value::U32(HEADS_KV as u32),
        ),
        (
            "qwen3moe.attention.key_length",
            gguf_file::Value::U32(HEAD_DIM as u32),
        ),
        (
            "qwen3moe.context_length",
            gguf_file::Value::U32(CONTEXT as u32),
        ),
        (
            "qwen3moe.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("qwen3moe.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "qwen3moe.expert_count",
            gguf_file::Value::U32(EXPERTS as u32),
        ),
        (
            "qwen3moe.expert_used_count",
            gguf_file::Value::U32(TOP_K as u32),
        ),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let mut owned_tensors: Vec<(String, QTensor)> = vec![
        ("token_embd.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.2)?),
        ("output_norm.weight".to_owned(), norm_f32(HIDDEN, 0.3)?),
        ("output.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.25)?),
    ];
    for layer in 0..LAYERS {
        let s = (layer as f32) * 2.1;
        let p = format!("blk.{layer}");
        owned_tensors.push((format!("{p}.attn_norm.weight"), norm_f32(HIDDEN, 0.4 + s)?));
        owned_tensors.push((format!("{p}.ffn_norm.weight"), norm_f32(HIDDEN, 0.5 + s)?));
        owned_tensors.push((
            format!("{p}.attn_q_norm.weight"),
            norm_f32(HEAD_DIM, 0.6 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k_norm.weight"),
            norm_f32(HEAD_DIM, 0.7 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_q.weight"),
            det_q8(Q_DIM, HIDDEN, 0.8 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k.weight"),
            det_q8(KV_DIM, HIDDEN, 0.9 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_v.weight"),
            det_q8(KV_DIM, HIDDEN, 1.0 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_output.weight"),
            det_q8(HIDDEN, Q_DIM, 1.1 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_inp.weight"),
            det_q8(EXPERTS, HIDDEN, 1.2 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.3 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_up_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.4 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_down_exps.weight"),
            det_q8_3d(EXPERTS, HIDDEN, INTER, 1.5 + s)?,
        ));
    }
    let tensor_refs: Vec<(&str, &QTensor)> = owned_tensors
        .iter()
        .map(|(name, t)| (name.as_str(), t))
        .collect();

    let mut gguf_writer = Cursor::new(Vec::new());
    gguf_file::write(&mut gguf_writer, &metadata_refs, &tensor_refs)?;
    let gguf_bytes = gguf_writer.into_inner();

    let device = Device::Cpu;
    let mut c_full = Cursor::new(gguf_bytes.as_slice());
    let ct_full = gguf_file::Content::read(&mut c_full)?;
    let full = GqaModel::from_gguf("qwen3moe", &ct_full, &mut c_full, &device)?;
    let mut kv_full = KvSlot::new(
        LAYERS,
        HEADS_KV,
        HEAD_DIM,
        CONTEXT,
        DType::F32,
        device.clone(),
    );
    let full_prefill = full
        .forward_last_logits(&mut kv_full, &[1, 2, 3], 0)?
        .to_vec1::<f32>()?;
    let full_decode = full
        .forward_last_logits(&mut kv_full, &[4], 3)?
        .to_vec1::<f32>()?;

    let plans = plan_pipeline_stages(LAYERS as u16, &[8_192, 8_192, 8_192])?;
    let mut sessions = Vec::with_capacity(3);
    for plan in plans {
        let mut cursor = Cursor::new(gguf_bytes.as_slice());
        let ct = gguf_file::Content::read(&mut cursor)?;
        let st = GqaStage::from_gguf_stage("qwen3moe", &ct, &mut cursor, plan, &device)?;
        let kv = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
        sessions.push(GqaStageSession::new(st, kv, 16)?);
    }

    // Prefill over raw wire payloads: stage 0 -> stage 1 -> stage 2 -> FinalLogits.
    let w0_pre = sessions[0].step_entry_tokens_to_wire(&[1, 2, 3], 0)?;
    // Out-of-order stage injection (stage 0 -> stage 2) fails closed.
    assert!(sessions[2].step_wire_activation(&w0_pre, 0).is_err());

    let w1_pre = match sessions[1].step_wire_activation(&w0_pre, 0)? {
        StageWireOutput::NextActivation(bytes) => bytes,
        StageWireOutput::FinalLogits(_) => return Err("stage 1 emitted FinalLogits".into()),
    };
    let w2_pre = match sessions[2].step_wire_activation(&w1_pre, 0)? {
        StageWireOutput::FinalLogits(bytes) => bytes,
        StageWireOutput::NextActivation(_) => return Err("stage 2 did not emit FinalLogits".into()),
    };
    let (pre_stage, pre_logits) = decode_final_logits_wire(&w2_pre)?;
    assert_eq!(pre_stage, 2);
    assert_eq!(argmax(&pre_logits)?, argmax(&full_prefill)?);

    // Decode step over raw wire payloads.
    let w0_dec = sessions[0].step_entry_tokens_to_wire(&[4], 3)?;
    let w1_dec = match sessions[1].step_wire_activation(&w0_dec, 3)? {
        StageWireOutput::NextActivation(bytes) => bytes,
        StageWireOutput::FinalLogits(_) => return Err("stage 1 emitted FinalLogits".into()),
    };
    let w2_dec = match sessions[2].step_wire_activation(&w1_dec, 3)? {
        StageWireOutput::FinalLogits(bytes) => bytes,
        StageWireOutput::NextActivation(_) => return Err("stage 2 did not emit FinalLogits".into()),
    };
    let (dec_stage, dec_logits) = decode_final_logits_wire(&w2_dec)?;
    assert_eq!(dec_stage, 2);
    assert_eq!(argmax(&dec_logits)?, argmax(&full_decode)?);
    assert_eq!(sessions[0].kv().valid_len(), 4);
    assert_eq!(sessions[1].kv().valid_len(), 4);
    assert_eq!(sessions[2].kv().valid_len(), 4);
    Ok(())
}

#[test]
fn srxt_uds_frame_codec_round_trips_and_rejects_bad_magic_or_oversize() -> Result<(), String> {
    use srx_llm::{SrxtFrame, SrxtFrameKind, read_srxt_frame, write_srxt_frame};
    use std::io::Cursor;

    let frame = SrxtFrame {
        kind: SrxtFrameKind::ActivationChunk,
        flags: 1,
        payload: vec![1, 2, 3, 4, 5],
    };
    let mut buf = Vec::new();
    write_srxt_frame(&mut buf, &frame)?;
    let decoded = read_srxt_frame(&mut Cursor::new(buf.as_slice()))?;
    assert_eq!(decoded, frame);

    let mut bad_magic = buf.clone();
    bad_magic[0] = b'X';
    assert!(read_srxt_frame(&mut Cursor::new(bad_magic.as_slice())).is_err());

    let mut bad_ver = buf.clone();
    bad_ver[4] = 9;
    assert!(read_srxt_frame(&mut Cursor::new(bad_ver.as_slice())).is_err());

    let mut oversize = buf;
    oversize[8..12].copy_from_slice(&((32u32 * 1024 * 1024) + 1).to_be_bytes());
    assert!(read_srxt_frame(&mut Cursor::new(oversize.as_slice())).is_err());
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn gqa_stage_uds_servers_execute_three_stage_qwen3moe_pipeline_and_reset_kv()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{
        GqaModel, GqaStage, GqaStageSession, SrxtFrame, SrxtFrameKind, decode_final_logits_wire,
        kv::KvSlot, read_srxt_frame, serve_stage_session_uds, write_srxt_frame,
    };
    use std::io::Cursor;
    use std::os::unix::net::UnixStream;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    const VOCAB: usize = 32;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const HEADS_KV: usize = 2;
    const Q_DIM: usize = HEADS * HEAD_DIM;
    const KV_DIM: usize = HEADS_KV * HEAD_DIM;
    const HIDDEN: usize = 64;
    const INTER: usize = 64;
    const EXPERTS: usize = 4;
    const TOP_K: usize = 2;
    const LAYERS: usize = 3;
    const CONTEXT: usize = 64;

    let det_q8 = |rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..(rows * cols))
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::Q8_0)
    };
    let det_q8_3d =
        |exps: usize, rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
            let data: Vec<f32> = (0..(exps * rows * cols))
                .map(|i| (((i as f32) * 0.13 + seed).sin()) * 0.04)
                .collect();
            let t = Tensor::from_vec(data, (exps, rows, cols), &Device::Cpu)?;
            QTensor::quantize(&t, GgmlDType::Q8_0)
        };
    let norm_f32 = |len: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..len)
            .map(|i| 1.0 + (((i as f32) * 0.11 + seed).cos()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, len, &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::F32)
    };
    let argmax = |xs: &[f32]| -> Result<usize, Box<dyn std::error::Error>> {
        let (idx, _) = xs
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("empty logits")?;
        Ok(idx)
    };

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("qwen3moe".to_owned()),
        ),
        ("qwen3moe.block_count", gguf_file::Value::U32(LAYERS as u32)),
        (
            "qwen3moe.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        (
            "qwen3moe.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "qwen3moe.attention.head_count_kv",
            gguf_file::Value::U32(HEADS_KV as u32),
        ),
        (
            "qwen3moe.attention.key_length",
            gguf_file::Value::U32(HEAD_DIM as u32),
        ),
        (
            "qwen3moe.context_length",
            gguf_file::Value::U32(CONTEXT as u32),
        ),
        (
            "qwen3moe.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("qwen3moe.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "qwen3moe.expert_count",
            gguf_file::Value::U32(EXPERTS as u32),
        ),
        (
            "qwen3moe.expert_used_count",
            gguf_file::Value::U32(TOP_K as u32),
        ),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let mut owned_tensors: Vec<(String, QTensor)> = vec![
        ("token_embd.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.2)?),
        ("output_norm.weight".to_owned(), norm_f32(HIDDEN, 0.3)?),
        ("output.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.25)?),
    ];
    for layer in 0..LAYERS {
        let s = (layer as f32) * 2.1;
        let p = format!("blk.{layer}");
        owned_tensors.push((format!("{p}.attn_norm.weight"), norm_f32(HIDDEN, 0.4 + s)?));
        owned_tensors.push((format!("{p}.ffn_norm.weight"), norm_f32(HIDDEN, 0.5 + s)?));
        owned_tensors.push((
            format!("{p}.attn_q_norm.weight"),
            norm_f32(HEAD_DIM, 0.6 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k_norm.weight"),
            norm_f32(HEAD_DIM, 0.7 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_q.weight"),
            det_q8(Q_DIM, HIDDEN, 0.8 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k.weight"),
            det_q8(KV_DIM, HIDDEN, 0.9 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_v.weight"),
            det_q8(KV_DIM, HIDDEN, 1.0 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_output.weight"),
            det_q8(HIDDEN, Q_DIM, 1.1 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_inp.weight"),
            det_q8(EXPERTS, HIDDEN, 1.2 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.3 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_up_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.4 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_down_exps.weight"),
            det_q8_3d(EXPERTS, HIDDEN, INTER, 1.5 + s)?,
        ));
    }
    let tensor_refs: Vec<(&str, &QTensor)> = owned_tensors
        .iter()
        .map(|(name, t)| (name.as_str(), t))
        .collect();

    let mut gguf_writer = Cursor::new(Vec::new());
    gguf_file::write(&mut gguf_writer, &metadata_refs, &tensor_refs)?;
    let gguf_bytes = gguf_writer.into_inner();

    let device = Device::Cpu;
    let mut c_full = Cursor::new(gguf_bytes.as_slice());
    let ct_full = gguf_file::Content::read(&mut c_full)?;
    let full = GqaModel::from_gguf("qwen3moe", &ct_full, &mut c_full, &device)?;
    let mut kv_full = KvSlot::new(
        LAYERS,
        HEADS_KV,
        HEAD_DIM,
        CONTEXT,
        DType::F32,
        device.clone(),
    );
    let full_prefill = full
        .forward_last_logits(&mut kv_full, &[1, 2, 3], 0)?
        .to_vec1::<f32>()?;
    let full_decode = full
        .forward_last_logits(&mut kv_full, &[4], 3)?
        .to_vec1::<f32>()?;

    let plans = plan_pipeline_stages(LAYERS as u16, &[8_192, 8_192, 8_192])?;
    let mut c0 = Cursor::new(gguf_bytes.as_slice());
    let ct0 = gguf_file::Content::read(&mut c0)?;
    let mut s0 = GqaStageSession::new(
        GqaStage::from_gguf_stage("qwen3moe", &ct0, &mut c0, plans[0], &device)?,
        KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone()),
        16,
    )?;
    let mut c1 = Cursor::new(gguf_bytes.as_slice());
    let ct1 = gguf_file::Content::read(&mut c1)?;
    let mut s1 = GqaStageSession::new(
        GqaStage::from_gguf_stage("qwen3moe", &ct1, &mut c1, plans[1], &device)?,
        KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone()),
        16,
    )?;
    let mut c2 = Cursor::new(gguf_bytes.as_slice());
    let ct2 = gguf_file::Content::read(&mut c2)?;
    let mut s2 = GqaStageSession::new(
        GqaStage::from_gguf_stage("qwen3moe", &ct2, &mut c2, plans[2], &device)?,
        KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device),
        16,
    )?;

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let sock_dir = std::path::PathBuf::from(format!("/tmp/srx-st-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&sock_dir)?;
    let sock1 = sock_dir.join("1.sock");
    let sock2 = sock_dir.join("2.sock");
    let shutdown = Arc::new(AtomicBool::new(false));
    let stop1 = Arc::clone(&shutdown);
    let stop2 = Arc::clone(&shutdown);
    let s1_path = sock1.clone();
    let s2_path = sock2.clone();

    let t1 = std::thread::spawn(move || serve_stage_session_uds(&mut s1, &s1_path, &stop1));
    let t2 = std::thread::spawn(move || serve_stage_session_uds(&mut s2, &s2_path, &stop2));

    for _ in 0..200 {
        if sock1.exists() && sock2.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(sock1.exists() && sock2.exists());

    let call = |sock: &std::path::Path, frame: &SrxtFrame| -> Result<SrxtFrame, String> {
        let mut stream = UnixStream::connect(sock).map_err(|e| format!("connect: {e}"))?;
        write_srxt_frame(&mut stream, frame)?;
        read_srxt_frame(&mut stream)
    };

    let init1 = call(
        &sock1,
        &SrxtFrame {
            kind: SrxtFrameKind::StageInit,
            flags: 0,
            payload: serde_json::to_vec(&plans[1])?,
        },
    )?;
    assert_eq!(init1.kind, SrxtFrameKind::StageInit);
    let init2 = call(
        &sock2,
        &SrxtFrame {
            kind: SrxtFrameKind::StageInit,
            flags: 0,
            payload: serde_json::to_vec(&plans[2])?,
        },
    )?;
    assert_eq!(init2.kind, SrxtFrameKind::StageInit);

    // Prefill over live UDS sockets.
    let w0_pre = s0.step_entry_tokens_to_wire(&[1, 2, 3], 0)?;
    let r1_pre = call(
        &sock1,
        &SrxtFrame {
            kind: SrxtFrameKind::ActivationChunk,
            flags: 0,
            payload: w0_pre,
        },
    )?;
    assert_eq!(r1_pre.kind, SrxtFrameKind::ActivationChunk);
    let r2_pre = call(
        &sock2,
        &SrxtFrame {
            kind: SrxtFrameKind::ActivationChunk,
            flags: 0,
            payload: r1_pre.payload,
        },
    )?;
    assert_eq!(r2_pre.kind, SrxtFrameKind::FinalLogits);
    let (_, pre_logits) = decode_final_logits_wire(&r2_pre.payload)?;
    assert_eq!(argmax(&pre_logits)?, argmax(&full_prefill)?);

    // Decode step over live UDS sockets.
    let w0_dec = s0.step_entry_tokens_to_wire(&[4], 3)?;
    let r1_dec = call(
        &sock1,
        &SrxtFrame {
            kind: SrxtFrameKind::ActivationChunk,
            flags: 0,
            payload: w0_dec,
        },
    )?;
    assert_eq!(r1_dec.kind, SrxtFrameKind::ActivationChunk);
    let r2_dec = call(
        &sock2,
        &SrxtFrame {
            kind: SrxtFrameKind::ActivationChunk,
            flags: 0,
            payload: r1_dec.payload,
        },
    )?;
    assert_eq!(r2_dec.kind, SrxtFrameKind::FinalLogits);
    let (_, dec_logits) = decode_final_logits_wire(&r2_dec.payload)?;
    assert_eq!(argmax(&dec_logits)?, argmax(&full_decode)?);

    // Second StageInit resets KV on both UDS workers and yields identical prefill logits.
    s0.reset_kv();
    let _ = call(
        &sock1,
        &SrxtFrame {
            kind: SrxtFrameKind::StageInit,
            flags: 0,
            payload: serde_json::to_vec(&plans[1])?,
        },
    )?;
    let _ = call(
        &sock2,
        &SrxtFrame {
            kind: SrxtFrameKind::StageInit,
            flags: 0,
            payload: serde_json::to_vec(&plans[2])?,
        },
    )?;
    let w0_reset = s0.step_entry_tokens_to_wire(&[1, 2, 3], 0)?;
    let r1_reset = call(
        &sock1,
        &SrxtFrame {
            kind: SrxtFrameKind::ActivationChunk,
            flags: 0,
            payload: w0_reset,
        },
    )?;
    let r2_reset = call(
        &sock2,
        &SrxtFrame {
            kind: SrxtFrameKind::ActivationChunk,
            flags: 0,
            payload: r1_reset.payload,
        },
    )?;
    let (_, reset_logits) = decode_final_logits_wire(&r2_reset.payload)?;
    assert_eq!(reset_logits, pre_logits);

    shutdown.store(true, Ordering::Release);
    let _ = t1.join().map_err(|_| "stage 1 thread panicked")?;
    let _ = t2.join().map_err(|_| "stage 2 thread panicked")?;
    let _ = std::fs::remove_dir_all(&sock_dir);
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn serve_stage_cli_binary_executes_live_qwen3moe_stage_and_matches_full_model()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{
        GqaModel, GqaStage, GqaStageSession, SrxtFrame, SrxtFrameKind, decode_final_logits_wire,
        kv::KvSlot, read_srxt_frame, write_srxt_frame,
    };
    use std::io::{BufRead, BufReader, Cursor};
    use std::os::unix::net::UnixStream;
    use std::process::{Child, Command, Stdio};

    struct ChildGuard(Option<Child>);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    const VOCAB: usize = 32;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const HEADS_KV: usize = 2;
    const Q_DIM: usize = HEADS * HEAD_DIM;
    const KV_DIM: usize = HEADS_KV * HEAD_DIM;
    const HIDDEN: usize = 64;
    const INTER: usize = 64;
    const EXPERTS: usize = 4;
    const TOP_K: usize = 2;
    const LAYERS: usize = 2;
    const CONTEXT: usize = 64;

    let det_q8 = |rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..(rows * cols))
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::Q8_0)
    };
    let det_q8_3d =
        |exps: usize, rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
            let data: Vec<f32> = (0..(exps * rows * cols))
                .map(|i| (((i as f32) * 0.13 + seed).sin()) * 0.04)
                .collect();
            let t = Tensor::from_vec(data, (exps, rows, cols), &Device::Cpu)?;
            QTensor::quantize(&t, GgmlDType::Q8_0)
        };
    let norm_f32 = |len: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..len)
            .map(|i| 1.0 + (((i as f32) * 0.11 + seed).cos()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, len, &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::F32)
    };
    let argmax = |xs: &[f32]| -> Result<usize, Box<dyn std::error::Error>> {
        let (idx, _) = xs
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("empty logits")?;
        Ok(idx)
    };

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("qwen3moe".to_owned()),
        ),
        ("qwen3moe.block_count", gguf_file::Value::U32(LAYERS as u32)),
        (
            "qwen3moe.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        (
            "qwen3moe.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "qwen3moe.attention.head_count_kv",
            gguf_file::Value::U32(HEADS_KV as u32),
        ),
        (
            "qwen3moe.attention.key_length",
            gguf_file::Value::U32(HEAD_DIM as u32),
        ),
        (
            "qwen3moe.context_length",
            gguf_file::Value::U32(CONTEXT as u32),
        ),
        (
            "qwen3moe.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("qwen3moe.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "qwen3moe.expert_count",
            gguf_file::Value::U32(EXPERTS as u32),
        ),
        (
            "qwen3moe.expert_used_count",
            gguf_file::Value::U32(TOP_K as u32),
        ),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let mut owned_tensors: Vec<(String, QTensor)> = vec![
        ("token_embd.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.2)?),
        ("output_norm.weight".to_owned(), norm_f32(HIDDEN, 0.3)?),
        ("output.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.25)?),
    ];
    for layer in 0..LAYERS {
        let s = (layer as f32) * 2.1;
        let p = format!("blk.{layer}");
        owned_tensors.push((format!("{p}.attn_norm.weight"), norm_f32(HIDDEN, 0.4 + s)?));
        owned_tensors.push((format!("{p}.ffn_norm.weight"), norm_f32(HIDDEN, 0.5 + s)?));
        owned_tensors.push((
            format!("{p}.attn_q_norm.weight"),
            norm_f32(HEAD_DIM, 0.6 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k_norm.weight"),
            norm_f32(HEAD_DIM, 0.7 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_q.weight"),
            det_q8(Q_DIM, HIDDEN, 0.8 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k.weight"),
            det_q8(KV_DIM, HIDDEN, 0.9 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_v.weight"),
            det_q8(KV_DIM, HIDDEN, 1.0 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_output.weight"),
            det_q8(HIDDEN, Q_DIM, 1.1 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_inp.weight"),
            det_q8(EXPERTS, HIDDEN, 1.2 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.3 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_up_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.4 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_down_exps.weight"),
            det_q8_3d(EXPERTS, HIDDEN, INTER, 1.5 + s)?,
        ));
    }
    let tensor_refs: Vec<(&str, &QTensor)> = owned_tensors
        .iter()
        .map(|(name, t)| (name.as_str(), t))
        .collect();

    let mut gguf_writer = Cursor::new(Vec::new());
    gguf_file::write(&mut gguf_writer, &metadata_refs, &tensor_refs)?;
    let gguf_bytes = gguf_writer.into_inner();

    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-sc-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    std::fs::create_dir_all(&dir)?;
    let gguf_path = dir.join("model.gguf");
    let sock_path = dir.join("s1.sock");
    let sym_sock = dir.join("sym.sock");
    std::fs::write(&gguf_path, &gguf_bytes)?;
    std::os::unix::fs::symlink(&sock_path, &sym_sock)?;

    let bin = env!("CARGO_BIN_EXE_srx-llm");

    // Fail-closed CLI validation checks.
    let bad_stage = Command::new(bin)
        .args(["serve-stage", "--gguf"])
        .arg(&gguf_path)
        .args([
            "--stage-index",
            "2",
            "--stage-count",
            "2",
            "--start-layer",
            "1",
            "--end-layer",
            "2",
            "--tensor-sock",
        ])
        .arg(&sock_path)
        .output()?;
    assert!(!bad_stage.status.success());

    let bad_sym = Command::new(bin)
        .args(["serve-stage", "--gguf"])
        .arg(&gguf_path)
        .args([
            "--stage-index",
            "1",
            "--stage-count",
            "2",
            "--start-layer",
            "1",
            "--end-layer",
            "2",
            "--tensor-sock",
        ])
        .arg(&sym_sock)
        .output()?;
    assert!(!bad_sym.status.success());

    let device = Device::Cpu;
    let mut c_full = Cursor::new(gguf_bytes.as_slice());
    let ct_full = gguf_file::Content::read(&mut c_full)?;
    let full = GqaModel::from_gguf("qwen3moe", &ct_full, &mut c_full, &device)?;
    let mut kv_full = KvSlot::new(
        LAYERS,
        HEADS_KV,
        HEAD_DIM,
        CONTEXT,
        DType::F32,
        device.clone(),
    );
    let full_prefill = full
        .forward_last_logits(&mut kv_full, &[1, 2, 3], 0)?
        .to_vec1::<f32>()?;
    let full_decode = full
        .forward_last_logits(&mut kv_full, &[4], 3)?
        .to_vec1::<f32>()?;

    let plans = plan_pipeline_stages(LAYERS as u16, &[8_192, 8_192])?;
    let mut c0 = Cursor::new(gguf_bytes.as_slice());
    let ct0 = gguf_file::Content::read(&mut c0)?;
    let stage0 = GqaStage::from_gguf_stage("qwen3moe", &ct0, &mut c0, plans[0], &device)?;
    let kv0 = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device);
    let mut s0 = GqaStageSession::new(stage0, kv0, 16)?;

    let mut child = Command::new(bin)
        .args(["serve-stage", "--gguf"])
        .arg(&gguf_path)
        .args([
            "--stage-index",
            "1",
            "--stage-count",
            "2",
            "--start-layer",
            "1",
            "--end-layer",
            "2",
            "--tensor-sock",
        ])
        .arg(&sock_path)
        .args(["--group-size", "16", "--device", "cpu", "--max-ctx", "64"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().ok_or("missing child stdout")?;
    let _guard = ChildGuard(Some(child));

    let mut ready_line = String::new();
    let mut reader = BufReader::new(stdout);
    reader.read_line(&mut ready_line)?;
    let ready: serde_json::Value = serde_json::from_str(ready_line.trim())?;
    assert_eq!(ready["ready"], true);
    assert_eq!(ready["stage_index"], 1);
    assert_eq!(ready["arch"], "qwen3moe");

    let call = |frame: &SrxtFrame| -> Result<SrxtFrame, Box<dyn std::error::Error>> {
        let mut stream = UnixStream::connect(&sock_path)?;
        write_srxt_frame(&mut stream, frame)?;
        Ok(read_srxt_frame(&mut stream)?)
    };

    let init_resp = call(&SrxtFrame {
        kind: SrxtFrameKind::StageInit,
        flags: 0,
        payload: serde_json::to_vec(&plans[1])?,
    })?;
    assert_eq!(init_resp.kind, SrxtFrameKind::StageInit);
    assert_eq!(init_resp.flags, 1);

    let w0_pre = s0.step_entry_tokens_to_wire(&[1, 2, 3], 0)?;
    let r1_pre = call(&SrxtFrame {
        kind: SrxtFrameKind::ActivationChunk,
        flags: 0,
        payload: w0_pre,
    })?;
    assert_eq!(r1_pre.kind, SrxtFrameKind::FinalLogits);
    let (pre_stage, pre_logits) = decode_final_logits_wire(&r1_pre.payload)?;
    assert_eq!(pre_stage, 1);
    assert_eq!(argmax(&pre_logits)?, argmax(&full_prefill)?);

    let w0_dec = s0.step_entry_tokens_to_wire(&[4], 3)?;
    let r1_dec = call(&SrxtFrame {
        kind: SrxtFrameKind::ActivationChunk,
        flags: 0,
        payload: w0_dec,
    })?;
    assert_eq!(r1_dec.kind, SrxtFrameKind::FinalLogits);
    let (dec_stage, dec_logits) = decode_final_logits_wire(&r1_dec.payload)?;
    assert_eq!(dec_stage, 1);
    assert_eq!(argmax(&dec_logits)?, argmax(&full_decode)?);

    let abort_resp = call(&SrxtFrame {
        kind: SrxtFrameKind::Abort,
        flags: 0,
        payload: Vec::new(),
    })?;
    assert_eq!(abort_resp.kind, SrxtFrameKind::Abort);

    drop(_guard);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
fn build_synthetic_qwen3moe_gguf(layers: usize) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    build_synthetic_qwen3moe_gguf_with_tokenizer(layers, false)
}

#[cfg(all(feature = "local-infer", unix))]
fn build_synthetic_qwen3moe_gguf_with_tokenizer(
    layers: usize,
    with_tokenizer: bool,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{Device, Tensor};
    use std::io::Cursor;

    const VOCAB: usize = 32;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const HEADS_KV: usize = 2;
    const Q_DIM: usize = HEADS * HEAD_DIM;
    const KV_DIM: usize = HEADS_KV * HEAD_DIM;
    const HIDDEN: usize = 64;
    const INTER: usize = 64;
    const EXPERTS: usize = 4;
    const TOP_K: usize = 2;
    const CONTEXT: usize = 64;

    let det_q8 = |rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..(rows * cols))
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::Q8_0)
    };
    let det_q8_3d =
        |exps: usize, rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
            let data: Vec<f32> = (0..(exps * rows * cols))
                .map(|i| (((i as f32) * 0.13 + seed).sin()) * 0.04)
                .collect();
            let t = Tensor::from_vec(data, (exps, rows, cols), &Device::Cpu)?;
            QTensor::quantize(&t, GgmlDType::Q8_0)
        };
    let norm_f32 = |len: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..len)
            .map(|i| 1.0 + (((i as f32) * 0.11 + seed).cos()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, len, &Device::Cpu)?;
        QTensor::quantize(&t, GgmlDType::F32)
    };

    let mut metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("qwen3moe".to_owned()),
        ),
        ("qwen3moe.block_count", gguf_file::Value::U32(layers as u32)),
        (
            "qwen3moe.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        (
            "qwen3moe.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "qwen3moe.attention.head_count_kv",
            gguf_file::Value::U32(HEADS_KV as u32),
        ),
        (
            "qwen3moe.attention.key_length",
            gguf_file::Value::U32(HEAD_DIM as u32),
        ),
        (
            "qwen3moe.context_length",
            gguf_file::Value::U32(CONTEXT as u32),
        ),
        (
            "qwen3moe.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("qwen3moe.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "qwen3moe.expert_count",
            gguf_file::Value::U32(EXPERTS as u32),
        ),
        (
            "qwen3moe.expert_used_count",
            gguf_file::Value::U32(TOP_K as u32),
        ),
    ];
    if with_tokenizer {
        let mut vocab_tokens: Vec<gguf_file::Value> = vec![
            gguf_file::Value::String("<bos>".to_owned()),
            gguf_file::Value::String("<eos>".to_owned()),
            gguf_file::Value::String("Ġ".to_owned()),
            gguf_file::Value::String("Ċ".to_owned()),
            gguf_file::Value::String(".".to_owned()),
            gguf_file::Value::String(",".to_owned()),
            gguf_file::Value::String("{".to_owned()),
            gguf_file::Value::String("}".to_owned()),
            gguf_file::Value::String("\"".to_owned()),
            gguf_file::Value::String(":".to_owned()),
            gguf_file::Value::String("0".to_owned()),
            gguf_file::Value::String("1".to_owned()),
        ];
        for ch in b'a'..=b't' {
            vocab_tokens.push(gguf_file::Value::String((ch as char).to_string()));
        }
        debug_assert_eq!(vocab_tokens.len(), VOCAB);
        metadata.push((
            "tokenizer.ggml.model",
            gguf_file::Value::String("gpt2".to_owned()),
        ));
        metadata.push((
            "tokenizer.ggml.tokens",
            gguf_file::Value::Array(vocab_tokens),
        ));
        metadata.push(("tokenizer.ggml.merges", gguf_file::Value::Array(Vec::new())));
        metadata.push(("tokenizer.ggml.bos_token_id", gguf_file::Value::U32(0)));
        metadata.push(("tokenizer.ggml.eos_token_id", gguf_file::Value::U32(1)));
    }
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let mut owned_tensors: Vec<(String, QTensor)> = vec![
        ("token_embd.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.2)?),
        ("output_norm.weight".to_owned(), norm_f32(HIDDEN, 0.3)?),
        ("output.weight".to_owned(), det_q8(VOCAB, HIDDEN, 0.25)?),
    ];
    for layer in 0..layers {
        let s = (layer as f32) * 2.1;
        let p = format!("blk.{layer}");
        owned_tensors.push((format!("{p}.attn_norm.weight"), norm_f32(HIDDEN, 0.4 + s)?));
        owned_tensors.push((format!("{p}.ffn_norm.weight"), norm_f32(HIDDEN, 0.5 + s)?));
        owned_tensors.push((
            format!("{p}.attn_q_norm.weight"),
            norm_f32(HEAD_DIM, 0.6 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k_norm.weight"),
            norm_f32(HEAD_DIM, 0.7 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_q.weight"),
            det_q8(Q_DIM, HIDDEN, 0.8 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_k.weight"),
            det_q8(KV_DIM, HIDDEN, 0.9 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_v.weight"),
            det_q8(KV_DIM, HIDDEN, 1.0 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.attn_output.weight"),
            det_q8(HIDDEN, Q_DIM, 1.1 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_inp.weight"),
            det_q8(EXPERTS, HIDDEN, 1.2 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_gate_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.3 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_up_exps.weight"),
            det_q8_3d(EXPERTS, INTER, HIDDEN, 1.4 + s)?,
        ));
        owned_tensors.push((
            format!("{p}.ffn_down_exps.weight"),
            det_q8_3d(EXPERTS, HIDDEN, INTER, 1.5 + s)?,
        ));
    }
    let tensor_refs: Vec<(&str, &QTensor)> = owned_tensors
        .iter()
        .map(|(name, t)| (name.as_str(), t))
        .collect();
    let mut gguf_writer = Cursor::new(Vec::new());
    gguf_file::write(&mut gguf_writer, &metadata_refs, &tensor_refs)?;
    Ok(gguf_writer.into_inner())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn pipe_run_cli_binary_executes_two_stage_qwen3moe_and_verifies_full_model()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    struct ChildGuard(Option<Child>);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    let gguf_bytes = build_synthetic_qwen3moe_gguf(2)?;
    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-pr-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    std::fs::create_dir_all(&dir)?;
    let gguf_path = dir.join("model.gguf");
    let sock_path = dir.join("s1.sock");
    std::fs::write(&gguf_path, &gguf_bytes)?;

    let bin = env!("CARGO_BIN_EXE_srx-llm");
    let mut child = Command::new(bin)
        .args(["serve-stage", "--gguf"])
        .arg(&gguf_path)
        .args([
            "--stage-index",
            "1",
            "--stage-count",
            "2",
            "--start-layer",
            "1",
            "--end-layer",
            "2",
            "--tensor-sock",
        ])
        .arg(&sock_path)
        .args(["--group-size", "16", "--device", "cpu", "--max-ctx", "64"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().ok_or("missing stage stdout")?;
    let _guard = ChildGuard(Some(child));

    let mut ready_line = String::new();
    BufReader::new(stdout).read_line(&mut ready_line)?;
    let ready: serde_json::Value = serde_json::from_str(ready_line.trim())?;
    assert_eq!(ready["ready"], true);

    let out = Command::new(bin)
        .args(["pipe-run", "--gguf"])
        .arg(&gguf_path)
        .arg("--stage-spec")
        .arg(format!("1:2:{}", sock_path.display()))
        .args([
            "--tokens",
            "1,2,3",
            "--steps",
            "3",
            "--group-size",
            "16",
            "--device",
            "cpu",
            "--max-ctx",
            "64",
            "--verify-full",
            "--json",
        ])
        .output()?;
    if !out.status.success() {
        return Err(format!(
            "pipe-run failed: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    let val: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(val["verified_full_match"], true);
    assert_eq!(val["generated_tokens"].as_array().map(Vec::len), Some(4));

    drop(_guard);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
#[ignore]
fn mesh_quic_pipeline_soak() -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    struct ChildGuard(Option<Child>);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    let mesh_bin = std::env::var("SRX_MESH_BIN")
        .map_err(|_| "SRX_MESH_BIN must point to built srx-mesh binary")?;
    let llm_bin = env!("CARGO_BIN_EXE_srx-llm");

    // 3-stage, 6-process live QUIC soak in Ring topology (local stage 0 retains lm_head & tokenizer).
    let gguf_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(3, true)?;
    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-sk-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    let donor1_store = dir.join("d1s");
    let donor1_data = dir.join("d1d");
    let donor1_stage = dir.join("d1g");
    let donor2_store = dir.join("d2s");
    let donor2_data = dir.join("d2d");
    let donor2_stage = dir.join("d2g");
    let coord_store = dir.join("cs");
    let coord_data = dir.join("cd");
    let coord_stage = dir.join("cg");
    std::fs::create_dir_all(&dir)?;
    let gguf_path = dir.join("model.gguf");
    let stage1_sock = dir.join("s1.sock");
    let stage2_sock = dir.join("s2.sock");
    let proxy1_sock = dir.join("p1.sock");
    let proxy2_sock = dir.join("p2.sock");
    let verify_sock = dir.join("sv.sock");
    let verify2_sock = dir.join("sv2.sock");
    let spec_proxy_sock = dir.join("sp.sock");
    let spec_proxy2_sock = dir.join("sp2.sock");
    let draft_gguf_path = dir.join("draft.gguf");
    let donor1_addr_path = dir.join("d1_addr.json");
    let donor2_addr_path = dir.join("d2_addr.json");
    std::fs::write(&gguf_path, &gguf_bytes)?;
    let draft_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(1, true)?;
    std::fs::write(&draft_gguf_path, &draft_bytes)?;

    let print_id = |store: &std::path::Path| -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new(&mesh_bin)
            .args(["--print-endpoint-id", "--store-dir"])
            .arg(store)
            .output()?;
        if !out.status.success() {
            return Err(format!(
                "srx-mesh --print-endpoint-id failed: {}",
                String::from_utf8_lossy(&out.stderr)
            )
            .into());
        }
        let val: serde_json::Value = serde_json::from_slice(&out.stdout)?;
        let id = val["endpoint_id"]
            .as_str()
            .ok_or("missing endpoint_id")?
            .to_owned();
        Ok(id)
    };
    let donor1_id = print_id(&donor1_store)?;
    let donor2_id = print_id(&donor2_store)?;
    let coord_id = print_id(&coord_store)?;

    let spawn_stage = |idx: &str,
                       start: &str,
                       end: &str,
                       sock: &std::path::Path|
     -> Result<ChildGuard, Box<dyn std::error::Error>> {
        let mut proc = Command::new(llm_bin)
            .args(["serve-stage", "--gguf"])
            .arg(&gguf_path)
            .args([
                "--stage-index",
                idx,
                "--stage-count",
                "3",
                "--start-layer",
                start,
                "--end-layer",
                end,
                "--tensor-sock",
            ])
            .arg(sock)
            .args([
                "--group-size",
                "16",
                "--device",
                "cpu",
                "--max-ctx",
                "64",
                "--ring",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let out = proc.stdout.take().ok_or("missing stage stdout")?;
        let guard = ChildGuard(Some(proc));
        let mut line = String::new();
        BufReader::new(out).read_line(&mut line)?;
        let ready: serde_json::Value = serde_json::from_str(line.trim())?;
        assert_eq!(ready["ready"], true);
        Ok(guard)
    };
    let _g_stage1 = spawn_stage("1", "1", "2", &stage1_sock)?;
    let _g_stage2 = spawn_stage("2", "2", "3", &stage2_sock)?;

    let spawn_verify = |sock: &std::path::Path| -> Result<ChildGuard, Box<dyn std::error::Error>> {
        let mut proc = Command::new(llm_bin)
            .args(["serve-verify", "--gguf"])
            .arg(&gguf_path)
            .args(["--spec-sock"])
            .arg(sock)
            .args(["--device", "cpu", "--max-ctx", "64"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let v_out = proc.stdout.take().ok_or("missing verify stdout")?;
        let guard = ChildGuard(Some(proc));
        let mut v_line = String::new();
        BufReader::new(v_out).read_line(&mut v_line)?;
        let v_ready: serde_json::Value = serde_json::from_str(v_line.trim())?;
        assert_eq!(v_ready["ready"], true);
        Ok(guard)
    };
    let mut g_verify = Some(spawn_verify(&verify_sock)?);
    let _g_verify2 = spawn_verify(&verify2_sock)?;

    let spawn_donor = |store: &std::path::Path,
                       data: &std::path::Path,
                       staging: &std::path::Path,
                       sock: &std::path::Path,
                       spec_sock: Option<&std::path::Path>,
                       addr_out: &std::path::Path|
     -> Result<ChildGuard, Box<dyn std::error::Error>> {
        let mut cmd = Command::new(&mesh_bin);
        cmd.args(["--store-dir"])
            .arg(store)
            .args(["--data-dir"])
            .arg(data)
            .args(["--staging-dir"])
            .arg(staging)
            .args([
                "--egress",
                "lan-vpn-mesh",
                "--enable-tensor",
                "--tensor-sock",
            ])
            .arg(sock);
        if let Some(sp) = spec_sock {
            cmd.args(["--spec-sock"]).arg(sp);
        }
        let mut proc = cmd
            .args(["--allow-peer", &coord_id])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let out = proc.stdout.take().ok_or("missing donor stdout")?;
        let guard = ChildGuard(Some(proc));
        let mut line = String::new();
        BufReader::new(out).read_line(&mut line)?;
        let ready: serde_json::Value = serde_json::from_str(line.trim())?;
        std::fs::write(addr_out, serde_json::to_vec(&ready["endpoint_addr"])?)?;
        Ok(guard)
    };
    let _g_donor1 = spawn_donor(
        &donor1_store,
        &donor1_data,
        &donor1_stage,
        &stage1_sock,
        Some(&verify_sock),
        &donor1_addr_path,
    )?;
    let _g_donor2 = spawn_donor(
        &donor2_store,
        &donor2_data,
        &donor2_stage,
        &stage2_sock,
        Some(&verify2_sock),
        &donor2_addr_path,
    )?;

    let mut coord_proc = Command::new(&mesh_bin)
        .args(["--store-dir"])
        .arg(&coord_store)
        .args(["--data-dir"])
        .arg(&coord_data)
        .args(["--staging-dir"])
        .arg(&coord_stage)
        .args([
            "--egress",
            "lan-vpn-mesh",
            "--enable-tensor",
            "--allow-peer",
            &donor1_id,
            "--allow-peer",
            &donor2_id,
            "--tensor-proxy",
            &format!("{}={}", proxy1_sock.display(), donor1_addr_path.display()),
            "--tensor-proxy",
            &format!("{}={}", proxy2_sock.display(), donor2_addr_path.display()),
            "--spec-proxy",
            &format!(
                "{}={}",
                spec_proxy_sock.display(),
                donor1_addr_path.display()
            ),
            "--spec-proxy",
            &format!(
                "{}={}",
                spec_proxy2_sock.display(),
                donor2_addr_path.display()
            ),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let c_out = coord_proc.stdout.take().ok_or("missing coord stdout")?;
    let _g_coord = ChildGuard(Some(coord_proc));
    let mut c_line = String::new();
    BufReader::new(c_out).read_line(&mut c_line)?;
    let c_ready: serde_json::Value = serde_json::from_str(c_line.trim())?;
    assert_eq!(
        c_ready["tensor_proxy_socks"].as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(
        c_ready["spec_proxy_socks"].as_array().map(Vec::len),
        Some(2)
    );

    let run_pipe = |input_args: &[&str]| -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let out = Command::new(llm_bin)
            .args(["pipe-run", "--gguf"])
            .arg(&gguf_path)
            .arg("--stage-spec")
            .arg(format!("1:2:{}", proxy1_sock.display()))
            .arg("--stage-spec")
            .arg(format!("2:3:{}", proxy2_sock.display()))
            .args(input_args)
            .args([
                "--group-size",
                "16",
                "--device",
                "cpu",
                "--max-ctx",
                "64",
                "--ring",
                "--verify-full",
                "--json",
            ])
            .output()?;
        if !out.status.success() {
            return Err(format!(
                "soak pipe-run failed: stdout={} stderr={}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
            .into());
        }
        Ok(serde_json::from_slice(&out.stdout)?)
    };

    let run1 = run_pipe(&["--prompt", "abc", "--steps", "4", "--ignore-eos"])?;
    assert_eq!(run1["topology"], "ring");
    assert_eq!(run1["stage_count"], 3);
    assert_eq!(run1["verified_full_match"], true);
    assert!(run1["text"].is_string());
    assert_eq!(run1["generated_tokens"].as_array().map(Vec::len), Some(5));

    // Second back-to-back request verifies StageInit KV reset across both live QUIC donors.
    let run2 = run_pipe(&["--tokens", "5,6", "--steps", "3"])?;
    assert_eq!(run2["topology"], "ring");
    assert_eq!(run2["stage_count"], 3);
    assert_eq!(run2["verified_full_match"], true);
    assert_eq!(run2["generated_tokens"].as_array().map(Vec::len), Some(4));

    // Third request verifies Stage-0 llguidance constrained JSON decoding over live QUIC.
    let run3 = run_pipe(&[
        "--prompt",
        "abc",
        "--steps",
        "12",
        "--grammar",
        "lark:start: \"{\\\"a\\\":\" (\"0\" | \"1\") \"}\"",
    ])?;
    assert_eq!(run3["topology"], "ring");
    assert_eq!(run3["verified_full_match"], true);
    assert!(run3["grammar_skipped_hops"].as_u64().is_some_and(|n| n > 0));
    let r3_text = run3["text"].as_str().ok_or("missing run3 text")?;
    let r3_json: serde_json::Value = serde_json::from_str(r3_text)?;
    assert!(r3_json["a"] == 0 || r3_json["a"] == 1);

    // Fourth request verifies Phase 1.5 SpecDraftVerify over live sharbh/mesh/1 QUIC.
    let run4_out = Command::new(llm_bin)
        .args(["spec-run", "--draft-gguf"])
        .arg(&draft_gguf_path)
        .args(["--spec-sock"])
        .arg(&spec_proxy_sock)
        .args([
            "--prompt",
            "abc",
            "--steps",
            "6",
            "--draft-len",
            "3",
            "--greedy",
            "--ignore-eos",
            "--verify-gguf",
        ])
        .arg(&gguf_path)
        .args(["--device", "cpu", "--max-ctx", "64", "--json"])
        .output()?;
    if !run4_out.status.success() {
        return Err(format!(
            "soak spec-run failed: stdout={} stderr={}",
            String::from_utf8_lossy(&run4_out.stdout),
            String::from_utf8_lossy(&run4_out.stderr)
        )
        .into());
    }
    let run4: serde_json::Value = serde_json::from_slice(&run4_out.stdout)?;
    assert_eq!(run4["verified_full_match"], true);
    assert!(run4["rounds"].as_u64().is_some_and(|n| n >= 1));

    // Fifth request kills Donor 1's serve-verify while Donor 1 srx-mesh stays up
    // returning HoldReason::PlatformUnavailable, proving live 2-donor QUIC failover.
    drop(g_verify.take());
    let _ = std::fs::remove_file(&verify_sock);
    let run5_out = Command::new(llm_bin)
        .args(["spec-run", "--draft-gguf"])
        .arg(&draft_gguf_path)
        .args(["--spec-sock"])
        .arg(&spec_proxy_sock)
        .args(["--spec-sock"])
        .arg(&spec_proxy2_sock)
        .args([
            "--prompt",
            "abc",
            "--steps",
            "6",
            "--draft-len",
            "3",
            "--greedy",
            "--ignore-eos",
            "--verify-gguf",
        ])
        .arg(&gguf_path)
        .args(["--device", "cpu", "--max-ctx", "64", "--json"])
        .output()?;
    if !run5_out.status.success() {
        return Err(format!(
            "soak spec-run failover failed: stdout={} stderr={}",
            String::from_utf8_lossy(&run5_out.stdout),
            String::from_utf8_lossy(&run5_out.stderr)
        )
        .into());
    }
    let run5: serde_json::Value = serde_json::from_slice(&run5_out.stdout)?;
    assert_eq!(run5["verified_full_match"], true);
    assert_eq!(run5["failover_count"], 1);
    assert_eq!(run5["spec_sock_count"], 2);
    assert_eq!(
        run5["active_spec_sock"].as_str(),
        Some(spec_proxy2_sock.to_string_lossy().as_ref())
    );
    assert_eq!(run5["emitted_tokens"], run4["emitted_tokens"]);

    println!(
        "{}",
        serde_json::json!({
            "soak_pass": true,
            "topology": "ring",
            "stages": 3,
            "requests_verified": 5,
            "spec_quic_verified": true,
            "spec_quic_failover_verified": true,
            "run1": run1,
            "run2": run2,
            "run3": run3,
            "run4": run4,
            "run5": run5,
        })
    );

    drop(_g_coord);
    drop(_g_donor2);
    drop(_g_donor1);
    drop(_g_verify2);
    drop(g_verify);
    drop(_g_stage2);
    drop(_g_stage1);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn pipe_run_ring_topology_and_prompt_tokenizer_match_full_model()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    struct ChildGuard(Option<Child>);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    let gguf_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(2, true)?;
    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-rg-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    std::fs::create_dir_all(&dir)?;
    let gguf_path = dir.join("model.gguf");
    let ring_sock = dir.join("ring1.sock");
    let lin_sock = dir.join("lin1.sock");
    std::fs::write(&gguf_path, &gguf_bytes)?;

    let bin = env!("CARGO_BIN_EXE_srx-llm");
    let spawn_stage = |sock: &std::path::Path,
                       extra: &[&str]|
     -> Result<ChildGuard, Box<dyn std::error::Error>> {
        let mut proc = Command::new(bin)
            .args(["serve-stage", "--gguf"])
            .arg(&gguf_path)
            .args([
                "--stage-index",
                "1",
                "--stage-count",
                "2",
                "--start-layer",
                "1",
                "--end-layer",
                "2",
                "--tensor-sock",
            ])
            .arg(sock)
            .args(["--group-size", "16", "--device", "cpu", "--max-ctx", "64"])
            .args(extra)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let out = proc.stdout.take().ok_or("missing stage stdout")?;
        let guard = ChildGuard(Some(proc));
        let mut line = String::new();
        BufReader::new(out).read_line(&mut line)?;
        let ready: serde_json::Value = serde_json::from_str(line.trim())?;
        assert_eq!(ready["ready"], true);
        Ok(guard)
    };

    let _g_ring = spawn_stage(&ring_sock, &["--ring"])?;
    let _g_lin = spawn_stage(&lin_sock, &[])?;

    // Reject both --prompt and --tokens together.
    let both = Command::new(bin)
        .args(["pipe-run", "--gguf"])
        .arg(&gguf_path)
        .arg("--stage-spec")
        .arg(format!("1:2:{}", ring_sock.display()))
        .args(["--prompt", "abc", "--tokens", "1,2", "--ring"])
        .output()?;
    assert!(!both.status.success());

    // Mismatched topology (linear client -> ring stage) fails closed at StageInit.
    let mismatch = Command::new(bin)
        .args(["pipe-run", "--gguf"])
        .arg(&gguf_path)
        .arg("--stage-spec")
        .arg(format!("1:2:{}", ring_sock.display()))
        .args(["--tokens", "1,2,3"])
        .output()?;
    assert!(!mismatch.status.success());

    // Ring run with --prompt uses embedded GGUF tokenizer and reduces return wire bytes.
    let ring_out = Command::new(bin)
        .args(["pipe-run", "--gguf"])
        .arg(&gguf_path)
        .arg("--stage-spec")
        .arg(format!("1:2:{}", ring_sock.display()))
        .args([
            "--prompt",
            "abc",
            "--steps",
            "3",
            "--group-size",
            "16",
            "--device",
            "cpu",
            "--max-ctx",
            "64",
            "--ring",
            "--ignore-eos",
            "--verify-full",
            "--json",
        ])
        .output()?;
    if !ring_out.status.success() {
        return Err(format!(
            "ring pipe-run failed: stdout={} stderr={}",
            String::from_utf8_lossy(&ring_out.stdout),
            String::from_utf8_lossy(&ring_out.stderr)
        )
        .into());
    }
    let ring_val: serde_json::Value = serde_json::from_slice(&ring_out.stdout)?;
    assert_eq!(ring_val["topology"], "ring");
    assert_eq!(ring_val["verified_full_match"], true);
    assert_eq!(
        ring_val["generated_tokens"].as_array().map(Vec::len),
        Some(4)
    );
    assert!(ring_val["text"].as_str().is_some_and(|s| !s.is_empty()));

    let lin_out = Command::new(bin)
        .args(["pipe-run", "--gguf"])
        .arg(&gguf_path)
        .arg("--stage-spec")
        .arg(format!("1:2:{}", lin_sock.display()))
        .args([
            "--prompt",
            "abc",
            "--steps",
            "3",
            "--group-size",
            "16",
            "--device",
            "cpu",
            "--max-ctx",
            "64",
            "--ignore-eos",
            "--verify-full",
            "--json",
        ])
        .output()?;
    if !lin_out.status.success() {
        return Err(format!(
            "linear pipe-run failed: stdout={} stderr={}",
            String::from_utf8_lossy(&lin_out.stdout),
            String::from_utf8_lossy(&lin_out.stderr)
        )
        .into());
    }
    let lin_val: serde_json::Value = serde_json::from_slice(&lin_out.stdout)?;
    assert_eq!(lin_val["topology"], "linear");
    assert_eq!(lin_val["verified_full_match"], true);

    let ring_bytes = ring_val["wire_bytes_total"]
        .as_u64()
        .ok_or("missing ring wire_bytes_total")?;
    let lin_bytes = lin_val["wire_bytes_total"]
        .as_u64()
        .ok_or("missing linear wire_bytes_total")?;
    assert!(
        ring_bytes < lin_bytes,
        "expected ring wire_bytes ({ring_bytes}) < linear wire_bytes ({lin_bytes})"
    );

    drop(_g_lin);
    drop(_g_ring);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn pipe_run_ring_llguidance_grammar_forces_valid_json_and_skips_remote_hops()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};

    struct ChildGuard(Option<Child>);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    let gguf_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(2, true)?;
    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-lg-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    std::fs::create_dir_all(&dir)?;
    let gguf_path = dir.join("model.gguf");
    let sock_path = dir.join("ring1.sock");
    std::fs::write(&gguf_path, &gguf_bytes)?;

    let bin = env!("CARGO_BIN_EXE_srx-llm");
    let mut proc = Command::new(bin)
        .args(["serve-stage", "--gguf"])
        .arg(&gguf_path)
        .args([
            "--stage-index",
            "1",
            "--stage-count",
            "2",
            "--start-layer",
            "1",
            "--end-layer",
            "2",
            "--tensor-sock",
        ])
        .arg(&sock_path)
        .args([
            "--group-size",
            "16",
            "--device",
            "cpu",
            "--max-ctx",
            "64",
            "--ring",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let out = proc.stdout.take().ok_or("missing stage stdout")?;
    let _guard = ChildGuard(Some(proc));
    let mut ready_line = String::new();
    BufReader::new(out).read_line(&mut ready_line)?;
    let ready: serde_json::Value = serde_json::from_str(ready_line.trim())?;
    assert_eq!(ready["ready"], true);

    // Reject --grammar without --prompt.
    let no_prompt = Command::new(bin)
        .args(["pipe-run", "--gguf"])
        .arg(&gguf_path)
        .arg("--stage-spec")
        .arg(format!("1:2:{}", sock_path.display()))
        .args(["--tokens", "1,2", "--grammar", "json-object", "--ring"])
        .output()?;
    assert!(!no_prompt.status.success());

    // Reject invalid --grammar kind.
    let bad_grammar = Command::new(bin)
        .args(["pipe-run", "--gguf"])
        .arg(&gguf_path)
        .arg("--stage-spec")
        .arg(format!("1:2:{}", sock_path.display()))
        .args(["--prompt", "abc", "--grammar", "invalid-kind", "--ring"])
        .output()?;
    assert!(!bad_grammar.status.success());

    let run = Command::new(bin)
        .args(["pipe-run", "--gguf"])
        .arg(&gguf_path)
        .arg("--stage-spec")
        .arg(format!("1:2:{}", sock_path.display()))
        .args([
            "--prompt",
            "abc",
            "--steps",
            "12",
            "--group-size",
            "16",
            "--device",
            "cpu",
            "--max-ctx",
            "64",
            "--grammar",
            "lark:start: \"{\\\"a\\\":\" (\"0\" | \"1\") \"}\"",
            "--ring",
            "--verify-full",
            "--json",
        ])
        .output()?;
    if !run.status.success() {
        return Err(format!(
            "grammar pipe-run failed: stdout={} stderr={}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
        .into());
    }
    let val: serde_json::Value = serde_json::from_slice(&run.stdout)?;
    assert_eq!(val["topology"], "ring");
    assert_eq!(val["verified_full_match"], true);
    assert!(
        val["grammar_skipped_hops"].as_u64().is_some_and(|n| n > 0),
        "expected grammar_skipped_hops > 0, got {val}"
    );
    let text = val["text"].as_str().ok_or("missing text field")?;
    let parsed: serde_json::Value = serde_json::from_str(text)?;
    assert!(
        parsed["a"] == 0 || parsed["a"] == 1,
        "expected valid constrained JSON {{\"a\":0|1}}, got {text}"
    );

    drop(_guard);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn spec_run_serve_verify_matches_full_target_and_supports_failover()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::Device;
    use candle_core::quantized::gguf_file;
    use srx_llm::{
        GqaModel, SPEC_FLAG_FRONTIER_SYNC, SPEC_FLAG_OK, SPEC_FLAG_VERIFY_GREEDY, SrxmSpecFrame,
        gguf_tokenizer_sha256, read_spec_srxm_frame, write_spec_srxm_frame,
    };
    use srx_proto::{SpecDraftBatchReq, SpecVerifyBatchResp, TokenFrontierSnapshot};
    use std::io::{BufRead, BufReader, Cursor};
    use std::os::unix::net::UnixStream;
    use std::process::{Child, Command, Stdio};

    struct ChildGuard(Option<Child>);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    let target_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(2, true)?;
    let draft_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(1, true)?;
    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-sp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    std::fs::create_dir_all(&dir)?;
    let target_path = dir.join("target.gguf");
    let draft_path = dir.join("draft.gguf");
    let v1_sock = dir.join("v1.sock");
    let v2_sock = dir.join("v2.sock");
    let sym_sock = dir.join("sym.sock");
    std::fs::write(&target_path, &target_bytes)?;
    std::fs::write(&draft_path, &draft_bytes)?;
    std::os::unix::fs::symlink(&v1_sock, &sym_sock)?;

    let bin = env!("CARGO_BIN_EXE_srx-llm");

    // Reject symlink --spec-sock fail-closed.
    let bad_sym = Command::new(bin)
        .args(["serve-verify", "--gguf"])
        .arg(&target_path)
        .args(["--spec-sock"])
        .arg(&sym_sock)
        .output()?;
    assert!(!bad_sym.status.success());

    let spawn_verifier =
        |sock: &std::path::Path| -> Result<ChildGuard, Box<dyn std::error::Error>> {
            let mut proc = Command::new(bin)
                .args(["serve-verify", "--gguf"])
                .arg(&target_path)
                .args(["--spec-sock"])
                .arg(sock)
                .args(["--device", "cpu", "--max-ctx", "64"])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            let out = proc.stdout.take().ok_or("missing verifier stdout")?;
            let guard = ChildGuard(Some(proc));
            let mut line = String::new();
            BufReader::new(out).read_line(&mut line)?;
            let ready: serde_json::Value = serde_json::from_str(line.trim())?;
            assert_eq!(ready["ready"], true);
            assert_eq!(ready["mode"], "serve-verify");
            Ok(guard)
        };
    let _g1 = spawn_verifier(&v1_sock)?;

    let run_out = Command::new(bin)
        .args(["spec-run", "--draft-gguf"])
        .arg(&draft_path)
        .args(["--spec-sock"])
        .arg(&v1_sock)
        .args([
            "--prompt",
            "abc",
            "--steps",
            "7",
            "--draft-len",
            "3",
            "--greedy",
            "--ignore-eos",
            "--verify-gguf",
        ])
        .arg(&target_path)
        .args(["--device", "cpu", "--max-ctx", "64", "--json"])
        .output()?;
    if !run_out.status.success() {
        return Err(format!(
            "spec-run failed: stdout={} stderr={}",
            String::from_utf8_lossy(&run_out.stdout),
            String::from_utf8_lossy(&run_out.stderr)
        )
        .into());
    }
    let val: serde_json::Value = serde_json::from_slice(&run_out.stdout)?;
    assert_eq!(val["verified_full_match"], true);
    assert!(val["rounds"].as_u64().is_some_and(|n| n >= 1));
    let prompt_tokens: Vec<u32> = serde_json::from_value(val["prompt_tokens"].clone())?;
    let emitted_tokens: Vec<u32> = serde_json::from_value(val["emitted_tokens"].clone())?;
    assert_eq!(emitted_tokens.len(), 7);

    // Mid-stream TokenFrontierSnapshot failover onto a fresh verifier v2.
    let _g2 = spawn_verifier(&v2_sock)?;
    let mut cursor = Cursor::new(target_bytes.as_slice());
    let ct = gguf_file::Content::read(&mut cursor)?;
    let target = GqaModel::from_gguf("qwen3moe", &ct, &mut cursor, &Device::Cpu)?;
    let tok_sha = gguf_tokenizer_sha256(&ct, target.vocab_size());

    let call_v2 =
        |frame: &SrxmSpecFrame| -> Result<SpecVerifyBatchResp, Box<dyn std::error::Error>> {
            let mut st = UnixStream::connect(&v2_sock)?;
            write_spec_srxm_frame(&mut st, frame)?;
            let resp_f = read_spec_srxm_frame(&mut st)?;
            assert_eq!(resp_f.flags, SPEC_FLAG_OK);
            Ok(serde_json::from_slice(&resp_f.payload)?)
        };

    let split = 3usize;
    let session_id = [0x99u8; 16];
    let sync = call_v2(&SrxmSpecFrame {
        flags: SPEC_FLAG_FRONTIER_SYNC,
        payload: serde_json::to_vec(&TokenFrontierSnapshot {
            session_id,
            tokenizer_sha256: tok_sha,
            prompt_tokens: prompt_tokens.clone(),
            emitted_tokens: emitted_tokens[..split].to_vec(),
        })?,
    })?;
    assert_eq!(sync.hold_reason, None);
    assert_eq!(sync.bonus_token, Some(emitted_tokens[split - 1]));

    let prefix_len = u32::try_from(prompt_tokens.len() + split - 1)?;
    let verify_next = call_v2(&SrxmSpecFrame {
        flags: SPEC_FLAG_VERIFY_GREEDY,
        payload: serde_json::to_vec(&SpecDraftBatchReq {
            session_id,
            round_seq: 1,
            tokenizer_sha256: tok_sha,
            prefix_len,
            draft_tokens: vec![emitted_tokens[split], emitted_tokens[split + 1]],
            draft_probs_bps: vec![10_000, 10_000],
        })?,
    })?;
    assert_eq!(verify_next.hold_reason, None);
    assert_eq!(verify_next.accepted_count, 2);
    assert_eq!(verify_next.bonus_token, Some(emitted_tokens[split + 2]));

    // Cross-check tokenizer mismatch fails closed on v2.
    let mut bad_sha = tok_sha;
    bad_sha[0] ^= 0xff;
    let mut st = UnixStream::connect(&v2_sock)?;
    write_spec_srxm_frame(
        &mut st,
        &SrxmSpecFrame {
            flags: SPEC_FLAG_FRONTIER_SYNC,
            payload: serde_json::to_vec(&TokenFrontierSnapshot {
                session_id: [0x88u8; 16],
                tokenizer_sha256: bad_sha,
                prompt_tokens,
                emitted_tokens: Vec::new(),
            })?,
        },
    )?;
    let bad_resp_f = read_spec_srxm_frame(&mut st)?;
    assert_eq!(bad_resp_f.flags, 0);

    drop(_g2);
    drop(_g1);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn fleet_pipeline_planner_splits_by_capacity_and_enforces_wired_gates() -> Result<(), String> {
    use srx_llm::{
        FleetPipelineOptions, GgufHeaderSummary, KvQuantMode, build_fleet_pipeline_plan,
        parse_fleet_node_spec,
    };
    use srx_proto::{DonorProfile, EgressTier, MeshTrustTier, WiredLinkMetrics};

    let header = GgufHeaderSummary {
        version: 3,
        tensor_count: 100,
        file_size_bytes: 12 * 1024 * 1024 * 1024,
        architecture: "qwen3moe".to_owned(),
        name: Some("test-moe".to_owned()),
        file_type: Some(7),
        quant_label: "Q8_0".to_owned(),
        block_count: Some(6),
        embedding_length: Some(2048),
        head_count: Some(16),
        head_count_kv: Some(4),
        key_length: Some(128),
        context_length: Some(32_768),
        sliding_window: None,
        expert_count: Some(32),
        expert_used_count: Some(4),
    };
    let nodes = vec![
        parse_fleet_node_spec("coord:8192:metal")?,
        parse_fleet_node_spec("donor1:16384:metal")?,
        parse_fleet_node_spec("donor2:8192")?,
    ];
    assert_eq!(nodes[2].device, "cpu");
    let opts = FleetPipelineOptions {
        model_path: "/models/test.gguf".to_owned(),
        context_tokens: 4096,
        kv_quant: KvQuantMode::Q8_0,
        group_size: 32,
        ring: true,
        egress: EgressTier::LanVpnMesh,
        trust_tier: MeshTrustTier::PersonalFleet,
        donor_profile: DonorProfile::Dedicated,
        link: WiredLinkMetrics {
            wired: true,
            rtt_us: 500,
            bandwidth_mbps: 10_000,
        },
        sock_dir: "/tmp/srx-plan".to_owned(),
        state_dir: ".srx/mesh".to_owned(),
    };

    let plan = build_fleet_pipeline_plan(&header, &nodes, &opts)?;
    assert_eq!(plan.topology, "ring");
    assert_eq!(plan.total_layers, 6);
    assert_eq!(plan.stages.len(), 3);
    assert_eq!(
        plan.stages.iter().map(|s| s.layer_count).sum::<u16>(),
        plan.total_layers
    );
    assert!(plan.stages[0].stage.owns_lm_head);
    assert!(!plan.stages[1].stage.owns_lm_head);
    assert!(!plan.stages[2].stage.owns_lm_head);
    assert!(plan.all_stages_fit);
    assert!(plan.pipe_run_argv.iter().any(|a| a == "--ring"));
    let header_12 = GgufHeaderSummary {
        block_count: Some(12),
        ..header.clone()
    };
    let plan_12 = build_fleet_pipeline_plan(&header_12, &nodes, &opts)?;
    assert_eq!(
        plan_12
            .stages
            .iter()
            .map(|s| s.layer_count)
            .collect::<Vec<_>>(),
        vec![3, 6, 3]
    );
    assert!(
        plan.stages[1]
            .serve_stage_argv
            .iter()
            .any(|a| a == "serve-stage")
    );
    assert!(
        plan.stages[0]
            .mesh_argv
            .iter()
            .any(|a| a == "--tensor-proxy")
    );

    // Fail-closed gate rejections.
    assert!(
        build_fleet_pipeline_plan(
            &header,
            &nodes,
            &FleetPipelineOptions {
                egress: EgressTier::AirgapLocal,
                ..opts.clone()
            }
        )
        .is_err()
    );
    assert!(
        build_fleet_pipeline_plan(
            &header,
            &nodes,
            &FleetPipelineOptions {
                trust_tier: MeshTrustTier::TeamPeer,
                ..opts.clone()
            }
        )
        .is_err()
    );
    assert!(
        build_fleet_pipeline_plan(
            &header,
            &nodes,
            &FleetPipelineOptions {
                donor_profile: DonorProfile::Opportunistic,
                ..opts.clone()
            }
        )
        .is_err()
    );
    assert!(
        build_fleet_pipeline_plan(
            &header,
            &nodes,
            &FleetPipelineOptions {
                link: WiredLinkMetrics {
                    wired: false,
                    rtt_us: 500,
                    bandwidth_mbps: 10_000,
                },
                ..opts.clone()
            }
        )
        .is_err()
    );
    assert!(
        build_fleet_pipeline_plan(
            &header,
            &nodes,
            &FleetPipelineOptions {
                link: WiredLinkMetrics {
                    wired: true,
                    rtt_us: 3_000,
                    bandwidth_mbps: 10_000,
                },
                ..opts.clone()
            }
        )
        .is_err()
    );
    assert!(
        build_fleet_pipeline_plan(
            &header,
            &nodes,
            &FleetPipelineOptions {
                link: WiredLinkMetrics {
                    wired: true,
                    rtt_us: 500,
                    bandwidth_mbps: 1_000,
                },
                ..opts.clone()
            }
        )
        .is_err()
    );
    assert!(build_fleet_pipeline_plan(&header, &nodes[..1], &opts).is_err());
    assert!(parse_fleet_node_spec("bad name:1024").is_err());
    assert!(parse_fleet_node_spec("a:0").is_err());
    assert!(parse_fleet_node_spec("a:1024:cuda").is_err());
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn pipe_plan_cli_binary_emits_ring_plan_and_rejects_invalid_gates()
-> Result<(), Box<dyn std::error::Error>> {
    let gguf_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(6, true)?;
    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-pp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    std::fs::create_dir_all(&dir)?;
    let gguf_path = dir.join("model.gguf");
    std::fs::write(&gguf_path, &gguf_bytes)?;

    let bin = env!("CARGO_BIN_EXE_srx-llm");
    let ok = std::process::Command::new(bin)
        .args(["pipe-plan", "--gguf"])
        .arg(&gguf_path)
        .args([
            "--node",
            "coord:8192:metal",
            "--node",
            "donor1:16384:metal",
            "--node",
            "donor2:8192:cpu",
            "--ctx",
            "64",
            "--kv-quant",
            "q8_0",
            "--json",
        ])
        .output()?;
    if !ok.status.success() {
        return Err(format!(
            "pipe-plan failed: stdout={} stderr={}",
            String::from_utf8_lossy(&ok.stdout),
            String::from_utf8_lossy(&ok.stderr)
        )
        .into());
    }
    let val: serde_json::Value = serde_json::from_slice(&ok.stdout)?;
    assert_eq!(val["topology"], "ring");
    assert_eq!(val["total_layers"], 6);
    assert_eq!(val["all_stages_fit"], true);
    assert_eq!(val["stages"].as_array().map(Vec::len), Some(3));

    for bad_args in [
        vec!["--egress", "airgap-local"],
        vec!["--trust", "team-peer"],
        vec!["--donor-profile", "opportunistic"],
        vec!["--wireless"],
        vec!["--rtt-us", "3000"],
        vec!["--bandwidth-mbps", "1000"],
    ] {
        let out = std::process::Command::new(bin)
            .args(["pipe-plan", "--gguf"])
            .arg(&gguf_path)
            .args(["--node", "a:4096", "--node", "b:4096"])
            .args(&bad_args)
            .output()?;
        assert!(!out.status.success(), "expected failure for {bad_args:?}");
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn spec_plan_cli_admits_matched_tokenizers_and_rejects_mismatch_or_high_rtt()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::quantized::gguf_file;
    use srx_llm::{gguf_header_tokenizer_sha256, gguf_tokenizer_sha256};
    use std::io::Cursor;

    let draft_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(1, true)?;
    let target_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(2, true)?;
    let untok_bytes = build_synthetic_qwen3moe_gguf(2)?;
    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-spn-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    std::fs::create_dir_all(&dir)?;
    let draft_path = dir.join("draft.gguf");
    let target_path = dir.join("target.gguf");
    let untok_path = dir.join("untok.gguf");
    std::fs::write(&draft_path, &draft_bytes)?;
    std::fs::write(&target_path, &target_bytes)?;
    std::fs::write(&untok_path, &untok_bytes)?;

    // Header-only digest MUST match GqaModel loader digest byte-for-byte.
    let mut cur = Cursor::new(target_bytes.as_slice());
    let ct = gguf_file::Content::read(&mut cur)?;
    let loader_sha = gguf_tokenizer_sha256(&ct, 32);
    let header_sha = gguf_header_tokenizer_sha256(&target_path)?;
    assert_eq!(header_sha, loader_sha);
    assert!(gguf_header_tokenizer_sha256(&untok_path).is_err());

    let bin = env!("CARGO_BIN_EXE_srx-llm");
    let ok = std::process::Command::new(bin)
        .args(["spec-plan", "--draft-gguf"])
        .arg(&draft_path)
        .args(["--target-gguf"])
        .arg(&target_path)
        .args([
            "--verifier",
            "gpu1:metal",
            "--verifier",
            "gpu2:cpu",
            "--ctx",
            "64",
            "--kv-quant",
            "q8_0",
            "--rtt-ms",
            "10",
            "--json",
        ])
        .output()?;
    if !ok.status.success() {
        return Err(format!(
            "spec-plan failed: stdout={} stderr={}",
            String::from_utf8_lossy(&ok.stdout),
            String::from_utf8_lossy(&ok.stderr)
        )
        .into());
    }
    let val: serde_json::Value = serde_json::from_slice(&ok.stdout)?;
    assert!(
        val["expected_speedup_bps"]
            .as_u64()
            .is_some_and(|bps| bps > 10_000)
    );
    assert_eq!(val["verifiers"].as_array().map(Vec::len), Some(2));
    let spec_run_argv = val["spec_run_argv"]
        .as_array()
        .ok_or("missing spec_run_argv")?;
    assert_eq!(
        spec_run_argv
            .iter()
            .filter(|a| a.as_str() == Some("--spec-sock"))
            .count(),
        2
    );
    let coord_argv = val["coord_mesh_argv"]
        .as_array()
        .ok_or("missing coord_mesh_argv")?;
    assert_eq!(
        coord_argv
            .iter()
            .filter(|a| a.as_str() == Some("--spec-proxy"))
            .count(),
        2
    );

    // Reject airgap-local and excessive RTT fail-closed.
    for bad in [vec!["--egress", "airgap-local"], vec!["--rtt-ms", "500"]] {
        let out = std::process::Command::new(bin)
            .args(["spec-plan", "--draft-gguf"])
            .arg(&draft_path)
            .args(["--target-gguf"])
            .arg(&target_path)
            .args(["--verifier", "gpu1:cpu"])
            .args(&bad)
            .output()?;
        assert!(!out.status.success(), "expected rejection for {bad:?}");
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(all(feature = "local-infer", unix))]
#[test]
fn spec_run_live_automatic_midstream_failover_across_two_verifiers()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_llm::{read_spec_srxm_frame, write_spec_srxm_frame};
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::process::{Child, Command, Stdio};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    struct ChildGuard(Option<Child>);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    let target_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(2, true)?;
    let draft_bytes = build_synthetic_qwen3moe_gguf_with_tokenizer(1, true)?;
    let dir = std::path::PathBuf::from(format!(
        "/tmp/srx-sfo-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000)
    ));
    std::fs::create_dir_all(&dir)?;
    let target_path = dir.join("target.gguf");
    let draft_path = dir.join("draft.gguf");
    let v1_real = dir.join("v1r.sock");
    let v1_flaky = dir.join("v1f.sock");
    let v2_sock = dir.join("v2.sock");
    std::fs::write(&target_path, &target_bytes)?;
    std::fs::write(&draft_path, &draft_bytes)?;

    let bin = env!("CARGO_BIN_EXE_srx-llm");
    let spawn_verifier =
        |sock: &std::path::Path| -> Result<ChildGuard, Box<dyn std::error::Error>> {
            let mut proc = Command::new(bin)
                .args(["serve-verify", "--gguf"])
                .arg(&target_path)
                .args(["--spec-sock"])
                .arg(sock)
                .args(["--device", "cpu", "--max-ctx", "64"])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            let out = proc.stdout.take().ok_or("missing verifier stdout")?;
            let guard = ChildGuard(Some(proc));
            let mut line = String::new();
            BufReader::new(out).read_line(&mut line)?;
            let ready: serde_json::Value = serde_json::from_str(line.trim())?;
            assert_eq!(ready["ready"], true);
            Ok(guard)
        };
    let _g1 = spawn_verifier(&v1_real)?;
    let _g2 = spawn_verifier(&v2_sock)?;

    // Flaky proxy forwards the first 2 SRXM calls (sync + round 1) then drops call 3.
    let listener = UnixListener::bind(&v1_flaky)?;
    let stop = Arc::new(AtomicBool::new(false));
    let calls = Arc::new(AtomicUsize::new(0));
    let stop_bg = Arc::clone(&stop);
    let calls_bg = Arc::clone(&calls);
    let v1_real_c = v1_real.clone();
    let proxy = std::thread::spawn(move || {
        for incoming in listener.incoming() {
            if stop_bg.load(Ordering::Acquire) {
                break;
            }
            let Ok(mut client) = incoming else {
                break;
            };
            if stop_bg.load(Ordering::Acquire) {
                break;
            }
            let n = calls_bg.fetch_add(1, Ordering::AcqRel);
            if n >= 2 {
                drop(client);
                continue;
            }
            let Ok(frame) = read_spec_srxm_frame(&mut client) else {
                continue;
            };
            let Ok(mut backend) = UnixStream::connect(&v1_real_c) else {
                continue;
            };
            if write_spec_srxm_frame(&mut backend, &frame).is_err() {
                continue;
            }
            let Ok(resp) = read_spec_srxm_frame(&mut backend) else {
                continue;
            };
            let _ = write_spec_srxm_frame(&mut client, &resp);
        }
    });

    let out = Command::new(bin)
        .args(["spec-run", "--draft-gguf"])
        .arg(&draft_path)
        .args(["--spec-sock"])
        .arg(&v1_flaky)
        .args(["--spec-sock"])
        .arg(&v2_sock)
        .args([
            "--prompt",
            "abc",
            "--steps",
            "7",
            "--draft-len",
            "2",
            "--greedy",
            "--ignore-eos",
            "--verify-gguf",
        ])
        .arg(&target_path)
        .args(["--device", "cpu", "--max-ctx", "64", "--json"])
        .output()?;
    if !out.status.success() {
        return Err(format!(
            "spec-run failover failed: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    let val: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(val["verified_full_match"], true);
    assert_eq!(val["failover_count"], 1);
    assert_eq!(val["spec_sock_count"], 2);
    assert_eq!(
        val["active_spec_sock"].as_str(),
        Some(v2_sock.to_string_lossy().as_ref())
    );
    assert_eq!(val["emitted_tokens"].as_array().map(Vec::len), Some(7));

    stop.store(true, Ordering::Release);
    let _ = UnixStream::connect(&v1_flaky);
    let _ = proxy.join();
    drop(_g2);
    drop(_g1);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
