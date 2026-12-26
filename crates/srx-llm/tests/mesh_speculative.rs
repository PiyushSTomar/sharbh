#![forbid(unsafe_code)]

//! Phase 1.5 distributed speculative decoding and stateless token-frontier failover tests
//! (`ADR-0022`, `2211.17192v2`).

use srx_llm::{
    SpeculativeAdmission, SpeculativeGateConfig, SpeculativeRejectReason, build_frontier_replay,
    check_speculative_admission, verify_draft_tokens_bps,
};
use srx_proto::{EgressTier, HoldReason, TokenFrontierSnapshot};

#[test]
fn admission_enforces_airgap_tokenizer_digest_and_rtt_break_even() {
    let tok_a = [0x42u8; 32];
    let mut tok_b = tok_a;
    tok_b[31] ^= 0x01;
    let cfg = SpeculativeGateConfig::default();

    // AirgapLocal fails closed immediately.
    assert_eq!(
        check_speculative_admission(EgressTier::AirgapLocal, &tok_a, &tok_a, 1, &cfg),
        SpeculativeAdmission::Reject {
            reason: SpeculativeRejectReason::AirgapForbidden
        }
    );

    // 1-bit tokenizer mismatch fails closed.
    assert_eq!(
        check_speculative_admission(EgressTier::LanVpnMesh, &tok_a, &tok_b, 1, &cfg),
        SpeculativeAdmission::Reject {
            reason: SpeculativeRejectReason::TokenizerMismatch
        }
    );

    // Zero config fields fail closed as InvalidConfig.
    let bad = SpeculativeGateConfig {
        draft_tok_per_s: 0,
        ..cfg
    };
    assert_eq!(
        check_speculative_admission(EgressTier::LanVpnMesh, &tok_a, &tok_a, 2, &bad),
        SpeculativeAdmission::Reject {
            reason: SpeculativeRejectReason::InvalidConfig
        }
    );

    // Fast LAN (2 ms) admits with positive speedup (> 1.0x = 10_000 bps).
    match check_speculative_admission(EgressTier::LanVpnMesh, &tok_a, &tok_a, 2, &cfg) {
        SpeculativeAdmission::Admit {
            expected_speedup_bps,
            draft_len,
        } => {
            assert!(expected_speedup_bps > 10_000);
            assert_eq!(draft_len, cfg.max_draft_len);
        }
        other => panic!("expected Admit on 2 ms LAN, got {other:?}"),
    }

    // High-RTT WAN (200 ms) fails break-even check.
    assert_eq!(
        check_speculative_admission(EgressTier::LanVpnMesh, &tok_a, &tok_a, 200, &cfg),
        SpeculativeAdmission::Reject {
            reason: SpeculativeRejectReason::RttExceedsBreakEven
        }
    );
}

#[test]
fn verifier_applies_exact_integer_bps_rejection_sampling() -> Result<(), String> {
    // All accepted when target >= draft.
    let (acc, bonus) = verify_draft_tokens_bps(
        &[10, 11, 12],
        &[4_000, 5_000, 6_000],
        &[5_000, 5_000, 7_000],
        Some(99),
        &[9_999, 9_999, 9_999],
    )?;
    assert_eq!(acc, 3);
    assert_eq!(bonus, Some(99));

    // Mid-batch reject when u * q > p * 10_000 on index 1.
    let (acc, bonus) = verify_draft_tokens_bps(
        &[10, 11, 12],
        &[8_000, 8_000, 8_000],
        &[4_000, 4_000, 8_000],
        Some(77),
        &[5_000, 5_001, 0],
    )?;
    assert_eq!(acc, 1);
    assert_eq!(bonus, Some(77));

    // Zero draft probability accepts when target > 0.
    let (acc, _) = verify_draft_tokens_bps(&[5], &[0], &[100], None, &[9_000])?;
    assert_eq!(acc, 1);

    // Mismatched lengths or bps > 10_000 reject cleanly.
    assert!(verify_draft_tokens_bps(&[1, 2], &[100], &[100], None, &[0]).is_err());
    assert!(verify_draft_tokens_bps(&[1], &[10_001], &[100], None, &[0]).is_err());
    Ok(())
}

#[test]
fn token_frontier_replay_checks_tokenizer_and_context_cap() -> Result<(), HoldReason> {
    let tok = [0xAAu8; 32];
    let other_tok = [0xBBu8; 32];
    let snap = TokenFrontierSnapshot {
        session_id: [0x01u8; 16],
        tokenizer_sha256: tok,
        prompt_tokens: vec![1, 2, 3],
        emitted_tokens: vec![4, 5],
    };

    assert_eq!(build_frontier_replay(&snap, &tok, 5)?, vec![1, 2, 3, 4, 5]);
    assert_eq!(
        build_frontier_replay(&snap, &other_tok, 16),
        Err(HoldReason::PolicyDenied)
    );
    assert_eq!(
        build_frontier_replay(&snap, &tok, 4),
        Err(HoldReason::TransferCapExceeded)
    );
    Ok(())
}

#[cfg(feature = "local-infer")]
#[test]
fn gqa_verify_speculative_batch_accepts_target_matches_rolls_back_kv_on_reject_and_rejects_bad_tokenizer()
-> Result<(), Box<dyn std::error::Error>> {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};
    use srx_llm::{GqaModel, kv::KvSlot};
    use srx_proto::SpecDraftBatchReq;
    use std::io::Cursor;

    const VOCAB: usize = 32;
    const HEAD_DIM: usize = 32;
    const HEADS: usize = 2;
    const HEADS_KV: usize = 2;
    const Q_DIM: usize = HEADS * HEAD_DIM;
    const KV_DIM: usize = HEADS_KV * HEAD_DIM;
    const HIDDEN: usize = 64;
    const INTER: usize = 128;
    const CONTEXT: usize = 64;

    let det_q8 = |rows: usize, cols: usize, seed: f32| -> Result<QTensor, candle_core::Error> {
        let data: Vec<f32> = (0..(rows * cols))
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
    let argmax = |xs: &[f32]| -> Result<u32, Box<dyn std::error::Error>> {
        let (idx, _) = xs
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("empty logits")?;
        Ok(u32::try_from(idx)?)
    };

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("llama".to_owned()),
        ),
        ("llama.block_count", gguf_file::Value::U32(1)),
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
    let owned_tensors: Vec<(&str, QTensor)> = vec![
        ("token_embd.weight", det_q8(VOCAB, HIDDEN, 0.1)?),
        ("output_norm.weight", norm_f32(HIDDEN, 0.2)?),
        ("output.weight", det_q8(VOCAB, HIDDEN, 0.15)?),
        ("blk.0.attn_norm.weight", norm_f32(HIDDEN, 0.3)?),
        ("blk.0.ffn_norm.weight", norm_f32(HIDDEN, 0.4)?),
        ("blk.0.attn_q.weight", det_q8(Q_DIM, HIDDEN, 0.5)?),
        ("blk.0.attn_k.weight", det_q8(KV_DIM, HIDDEN, 0.6)?),
        ("blk.0.attn_v.weight", det_q8(KV_DIM, HIDDEN, 0.7)?),
        ("blk.0.attn_output.weight", det_q8(HIDDEN, Q_DIM, 0.8)?),
        ("blk.0.ffn_gate.weight", det_q8(INTER, HIDDEN, 0.9)?),
        ("blk.0.ffn_up.weight", det_q8(INTER, HIDDEN, 1.0)?),
        ("blk.0.ffn_down.weight", det_q8(HIDDEN, INTER, 1.1)?),
    ];
    let tensor_refs: Vec<(&str, &QTensor)> = owned_tensors.iter().map(|(k, v)| (*k, v)).collect();
    let mut writer = Cursor::new(Vec::new());
    gguf_file::write(&mut writer, &metadata_refs, &tensor_refs)?;
    let gguf_bytes = writer.into_inner();

    let device = Device::Cpu;
    let mut cursor = Cursor::new(gguf_bytes.as_slice());
    let ct = gguf_file::Content::read(&mut cursor)?;
    let model = GqaModel::from_gguf("llama", &ct, &mut cursor, &device)?;

    let tok_sha = [0x55u8; 32];
    let mut bad_tok_sha = tok_sha;
    bad_tok_sha[0] ^= 0x01;

    // Generate greedy reference tokens [anchor=4, t0, t1, t2, t3] after prefix [2, 3].
    let mut kv_ref = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    model.forward_prefill_chunk(&mut kv_ref, &[2, 3], 0)?;
    let anchor = 4u32;
    let t0 = argmax(
        &model
            .forward_last_logits(&mut kv_ref, &[anchor], 2)?
            .to_vec1::<f32>()?,
    )?;
    let t1 = argmax(
        &model
            .forward_last_logits(&mut kv_ref, &[t0], 3)?
            .to_vec1::<f32>()?,
    )?;
    let t2 = argmax(
        &model
            .forward_last_logits(&mut kv_ref, &[t1], 4)?
            .to_vec1::<f32>()?,
    )?;
    let t3 = argmax(
        &model
            .forward_last_logits(&mut kv_ref, &[t2], 5)?
            .to_vec1::<f32>()?,
    )?;

    // Case A: Tokenizer mismatch fails closed without mutating KV.
    let mut kv_a = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    model.forward_prefill_chunk(&mut kv_a, &[2, 3], 0)?;
    let bad_req = SpecDraftBatchReq {
        session_id: [0x11u8; 16],
        round_seq: 1,
        tokenizer_sha256: bad_tok_sha,
        prefix_len: 2,
        draft_tokens: vec![t0, t1, t2],
        draft_probs_bps: vec![500, 500, 500],
    };
    let resp_a =
        model.verify_speculative_batch(&mut kv_a, anchor, &bad_req, &tok_sha, &[0, 0, 0])?;
    assert_eq!(resp_a.hold_reason, Some(HoldReason::PolicyDenied));
    assert_eq!(resp_a.accepted_count, 0);
    assert_eq!(resp_a.bonus_token, None);
    assert_eq!(kv_a.valid_len(), 2);

    // Case B: Full acceptance returns accepted_count = 3, bonus_token = Some(t3), valid_len = 6.
    let ok_req = SpecDraftBatchReq {
        tokenizer_sha256: tok_sha,
        ..bad_req.clone()
    };
    let resp_b =
        model.verify_speculative_batch(&mut kv_a, anchor, &ok_req, &tok_sha, &[0, 0, 0])?;
    assert_eq!(resp_b.hold_reason, None);
    assert_eq!(resp_b.accepted_count, 3);
    assert_eq!(resp_b.bonus_token, Some(t3));
    assert_eq!(kv_a.valid_len(), 6);

    // Case C: Mid-batch rejection rolls back KV to prefix + anchor + accepted = 2 + 1 + 1 = 4.
    let mut kv_rej = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    model.forward_prefill_chunk(&mut kv_rej, &[2, 3], 0)?;
    let bad_draft = (t1 + 1) % (VOCAB as u32);
    let rej_req = SpecDraftBatchReq {
        session_id: [0x11u8; 16],
        round_seq: 2,
        tokenizer_sha256: tok_sha,
        prefix_len: 2,
        draft_tokens: vec![t0, bad_draft, t2],
        draft_probs_bps: vec![500, 10_000, 500],
    };
    let resp_c =
        model.verify_speculative_batch(&mut kv_rej, anchor, &rej_req, &tok_sha, &[0, 9_999, 0])?;
    assert_eq!(resp_c.hold_reason, None);
    assert_eq!(resp_c.accepted_count, 1);
    assert_eq!(resp_c.bonus_token, Some(t1));
    assert_eq!(kv_rej.valid_len(), 4);

    // Case D: Speculative batch exceeding KV slot capacity fails closed without mutating KV.
    let mut kv_cap = KvSlot::new(1, HEADS_KV, HEAD_DIM, 4, DType::F32, device.clone());
    model.forward_prefill_chunk(&mut kv_cap, &[2, 3], 0)?;
    let resp_d =
        model.verify_speculative_batch(&mut kv_cap, anchor, &ok_req, &tok_sha, &[0, 0, 0])?;
    assert_eq!(resp_d.hold_reason, Some(HoldReason::PolicyDenied));
    assert_eq!(resp_d.accepted_count, 0);
    assert_eq!(resp_d.bonus_token, None);
    assert_eq!(kv_cap.valid_len(), 2);

    // Case E: Out-of-vocab anchor or draft tokens fail closed pre-forward without mutating KV,
    // and greedy verification matches exact greedy tokens via batched on-device argmax.
    let mut kv_oov = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    model.forward_prefill_chunk(&mut kv_oov, &[2, 3], 0)?;
    let oov_draft_req = SpecDraftBatchReq {
        draft_tokens: vec![t0, VOCAB as u32, t2],
        ..ok_req.clone()
    };
    for (anc, r) in [(VOCAB as u32, &ok_req), (anchor, &oov_draft_req)] {
        let ra = model.verify_speculative_batch(&mut kv_oov, anc, r, &tok_sha, &[0, 0, 0])?;
        assert_eq!(ra.hold_reason, Some(HoldReason::PolicyDenied));
        assert_eq!(ra.accepted_count, 0);
        assert_eq!(ra.bonus_token, None);
        assert_eq!(kv_oov.valid_len(), 2);

        let rg = model.verify_speculative_batch_greedy(&mut kv_oov, anc, r, &tok_sha)?;
        assert_eq!(rg.hold_reason, Some(HoldReason::PolicyDenied));
        assert_eq!(rg.accepted_count, 0);
        assert_eq!(rg.bonus_token, None);
        assert_eq!(kv_oov.valid_len(), 2);
    }

    let greedy_ok =
        model.verify_speculative_batch_greedy(&mut kv_oov, anchor, &ok_req, &tok_sha)?;
    assert_eq!(greedy_ok.hold_reason, None);
    assert_eq!(greedy_ok.accepted_count, 3);
    assert_eq!(greedy_ok.bonus_token, Some(t3));
    assert_eq!(kv_oov.valid_len(), 6);

    let mut kv_greedy_rej = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    model.forward_prefill_chunk(&mut kv_greedy_rej, &[2, 3], 0)?;
    let greedy_rej =
        model.verify_speculative_batch_greedy(&mut kv_greedy_rej, anchor, &rej_req, &tok_sha)?;
    assert_eq!(greedy_rej.hold_reason, None);
    assert_eq!(greedy_rej.accepted_count, 1);
    assert_eq!(greedy_rej.bonus_token, Some(t1));
    assert_eq!(kv_greedy_rej.valid_len(), 4);

    // Case F: Direct forward helpers reject out-of-vocab tokens without mutating KV,
    // and probabilistic bonus token matches exact logits argmax at accepted_count.
    let mut kv_fwd = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    model.forward_prefill_chunk(&mut kv_fwd, &[2, 3], 0)?;
    let fwd_pos = kv_fwd.valid_len();
    assert!(
        model
            .forward_last_logits(&mut kv_fwd, &[VOCAB as u32], fwd_pos)
            .is_err()
    );
    assert_eq!(kv_fwd.valid_len(), 2);
    assert!(
        model
            .forward_all_logits(&mut kv_fwd, &[0, VOCAB as u32], fwd_pos)
            .is_err()
    );
    assert_eq!(kv_fwd.valid_len(), 2);

    let mut kv_logits = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
    model.forward_prefill_chunk(&mut kv_logits, &[2, 3], 0)?;
    let logits_2d = model.forward_all_logits(&mut kv_logits, &[anchor, t0, t1, t2], 2)?;
    let expected_bonus = argmax(
        &logits_2d
            .get(usize::from(resp_b.accepted_count))?
            .to_vec1::<f32>()?,
    )?;
    assert_eq!(resp_b.bonus_token, Some(expected_bonus));

    // Verify batched on-device softmax+gather matches CPU reference probability boundary.
    let row0 = logits_2d.get(0)?.to_vec1::<f32>()?;
    let max0 = row0.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let denom0: f32 = row0.iter().map(|&v| (v - max0).exp()).sum();
    let p0 = ((row0[t0 as usize] - max0).exp() / denom0).clamp(0.0, 1.0);
    let p0_bps = (p0 * 10_000.0).round().clamp(0.0, 10_000.0) as u16;
    if p0_bps > 1 && p0_bps < 10_000 {
        let single_req = SpecDraftBatchReq {
            session_id: [0x22u8; 16],
            round_seq: 3,
            tokenizer_sha256: tok_sha,
            prefix_len: 2,
            draft_tokens: vec![t0],
            draft_probs_bps: vec![10_000],
        };
        let mut kv_acc = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device.clone());
        model.forward_prefill_chunk(&mut kv_acc, &[2, 3], 0)?;
        let r_acc = model.verify_speculative_batch(
            &mut kv_acc,
            anchor,
            &single_req,
            &tok_sha,
            &[p0_bps - 1],
        )?;
        assert_eq!(r_acc.accepted_count, 1);

        let mut kv_drop = KvSlot::new(1, HEADS_KV, HEAD_DIM, CONTEXT, DType::F32, device);
        model.forward_prefill_chunk(&mut kv_drop, &[2, 3], 0)?;
        let r_drop = model.verify_speculative_batch(
            &mut kv_drop,
            anchor,
            &single_req,
            &tok_sha,
            &[p0_bps.saturating_add(1).min(10_000)],
        )?;
        assert_eq!(r_drop.accepted_count, 0);
    }
    Ok(())
}
