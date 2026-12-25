#![forbid(unsafe_code)]

//! Phase 2 wired `--dedicated` `PersonalFleet` pipeline-parallelism (PP) gate,
//! capacity-weighted contiguous stage planner, and symmetric group-wise `i8` 3D
//! activation quantization (`ADR-0022`).
//!
//! Pure Rust with zero `iroh` or `candle` dependencies so both default `srx-llm`
//! and `--features local-infer` share identical invariants.

use serde::{Deserialize, Serialize};
use srx_proto::{
    ActivationQuantHeader, DonorProfile, EgressTier, MAX_PIPELINE_RTT_US, MIN_PIPELINE_BW_MBPS,
    MeshTrustTier, PipelineStagePlan, WiredLinkMetrics,
};
use std::collections::BTreeSet;
use std::path::{Component, Path};

/// Fail-closed reason wired pipeline parallelism is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineRejectReason {
    AirgapForbidden,
    TrustTierMustBePersonalFleet,
    DonorMustBeDedicated,
    LinkNotWired,
    RttExceeds2Ms,
    BandwidthBelow5Gbps,
}

/// Checks every `ADR-0022` Phase 2 prerequisite for wired pipeline parallelism.
pub fn check_wired_pipeline_gate(
    egress: EgressTier,
    trust_tier: MeshTrustTier,
    donor_profile: DonorProfile,
    link: WiredLinkMetrics,
) -> Result<(), PipelineRejectReason> {
    if egress == EgressTier::AirgapLocal {
        return Err(PipelineRejectReason::AirgapForbidden);
    }
    if trust_tier != MeshTrustTier::PersonalFleet {
        return Err(PipelineRejectReason::TrustTierMustBePersonalFleet);
    }
    if donor_profile != DonorProfile::Dedicated {
        return Err(PipelineRejectReason::DonorMustBeDedicated);
    }
    if !link.wired {
        return Err(PipelineRejectReason::LinkNotWired);
    }
    if link.rtt_us > MAX_PIPELINE_RTT_US {
        return Err(PipelineRejectReason::RttExceeds2Ms);
    }
    if link.bandwidth_mbps < MIN_PIPELINE_BW_MBPS {
        return Err(PipelineRejectReason::BandwidthBelow5Gbps);
    }
    Ok(())
}

/// Partitions `[0..total_layers)` proportionally across `stage_capacities_mib`.
///
/// Guarantees every stage owns at least `1` layer with contiguous, non-overlapping coverage.
pub fn plan_pipeline_stages(
    total_layers: u16,
    stage_capacities_mib: &[u32],
) -> Result<Vec<PipelineStagePlan>, String> {
    let stage_count = stage_capacities_mib.len();
    if stage_count == 0 {
        return Err("stage_capacities_mib must be non-empty".to_owned());
    }
    if usize::from(total_layers) < stage_count {
        return Err(format!(
            "total_layers ({total_layers}) must be >= stage_count ({stage_count})"
        ));
    }
    if stage_capacities_mib.contains(&0) {
        return Err("every stage capacity must be > 0 MiB".to_owned());
    }
    let total_cap: u128 = stage_capacities_mib.iter().map(|c| u128::from(*c)).sum();
    let remaining_layers = usize::from(total_layers) - stage_count;

    // Seed every stage with 1 layer, then distribute remaining proportionally via largest-remainder.
    let mut counts = vec![1usize; stage_count];
    let mut remainders: Vec<(usize, u128)> = Vec::with_capacity(stage_count);
    let mut assigned: usize = 0;
    for (idx, cap) in stage_capacities_mib.iter().enumerate() {
        let num = u128::from(*cap) * (remaining_layers as u128);
        let extra = (num / total_cap) as usize;
        let rem = num % total_cap;
        counts[idx] = counts[idx].saturating_add(extra);
        assigned = assigned.saturating_add(extra);
        remainders.push((idx, rem));
    }
    remainders.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let leftover = remaining_layers.saturating_sub(assigned);
    for (idx, _) in remainders.into_iter().take(leftover) {
        counts[idx] = counts[idx].saturating_add(1);
    }

    let stage_count_u16 =
        u16::try_from(stage_count).map_err(|_| "stage_count exceeds u16::MAX".to_owned())?;
    let mut cursor: u16 = 0;
    let mut plan = Vec::with_capacity(stage_count);
    for (idx, count) in counts.into_iter().enumerate() {
        let stage_index =
            u16::try_from(idx).map_err(|_| "stage_index exceeds u16::MAX".to_owned())?;
        let count_u16 =
            u16::try_from(count).map_err(|_| "stage layer count overflow".to_owned())?;
        let end_layer = cursor
            .checked_add(count_u16)
            .ok_or_else(|| "layer index overflow".to_owned())?;
        plan.push(PipelineStagePlan {
            stage_index,
            stage_count: stage_count_u16,
            start_layer: cursor,
            end_layer,
            owns_embedding: stage_index == 0,
            owns_lm_head: stage_index + 1 == stage_count_u16,
        });
        cursor = end_layer;
    }
    Ok(plan)
}

/// Group-wise symmetrically `i8`-quantized 3D activation payload for `sharbh/tensor/1`.
#[derive(Debug, Clone, PartialEq)]
pub struct QuantizedActivationBlock {
    pub header: ActivationQuantHeader,
    pub scales: Vec<f32>,
    pub data: Vec<i8>,
}

/// Quantizes a finite `f32` activation tensor into symmetric group-wise `i8` values.
pub fn quantize_activation_group_i8(
    values: &[f32],
    seq_len: u32,
    hidden_dim: u32,
    group_size: u16,
    stage_index: u16,
) -> Result<QuantizedActivationBlock, String> {
    if group_size == 0 {
        return Err("group_size must be > 0".to_owned());
    }
    let expected = usize::try_from(seq_len)
        .ok()
        .and_then(|s| {
            usize::try_from(hidden_dim)
                .ok()
                .and_then(|h| s.checked_mul(h))
        })
        .ok_or_else(|| "activation shape overflows usize".to_owned())?;
    if values.len() != expected {
        return Err(format!(
            "activation len {} does not match seq_len * hidden_dim ({expected})",
            values.len()
        ));
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err("activation tensor contains non-finite value (NaN/Inf)".to_owned());
    }

    let gs = usize::from(group_size);
    let num_groups = values.len().div_ceil(gs);
    let scales_count =
        u32::try_from(num_groups).map_err(|_| "scales_count overflows u32".to_owned())?;
    let mut scales = Vec::with_capacity(num_groups);
    let mut data = Vec::with_capacity(values.len());

    for chunk in values.chunks(gs) {
        let mut max_abs = 0.0f32;
        for &v in chunk {
            let a = v.abs();
            if a > max_abs {
                max_abs = a;
            }
        }
        let scale = if max_abs == 0.0 {
            1.0f32
        } else {
            max_abs / 127.0f32
        };
        scales.push(scale);
        for &v in chunk {
            let q = (v / scale).round().clamp(-127.0, 127.0) as i8;
            data.push(q);
        }
    }

    Ok(QuantizedActivationBlock {
        header: ActivationQuantHeader {
            seq_len,
            hidden_dim,
            group_size,
            stage_index,
            scales_count,
        },
        scales,
        data,
    })
}

/// Dequantizes a group-wise `i8` activation block back to `f32`.
pub fn dequantize_activation_group_i8(
    block: &QuantizedActivationBlock,
) -> Result<Vec<f32>, String> {
    let gs = usize::from(block.header.group_size);
    if gs == 0 {
        return Err("group_size must be > 0".to_owned());
    }
    let expected = usize::try_from(block.header.seq_len)
        .ok()
        .and_then(|s| {
            usize::try_from(block.header.hidden_dim)
                .ok()
                .and_then(|h| s.checked_mul(h))
        })
        .ok_or_else(|| "activation shape overflows usize".to_owned())?;
    if block.data.len() != expected {
        return Err("quantized data length mismatch".to_owned());
    }
    let expected_groups = expected.div_ceil(gs);
    if block.scales.len() != expected_groups
        || usize::try_from(block.header.scales_count).ok() != Some(expected_groups)
    {
        return Err("quantized scales length mismatch".to_owned());
    }
    if block.scales.iter().any(|s| !s.is_finite() || *s <= 0.0) {
        return Err("quantized scale must be finite and > 0".to_owned());
    }

    let mut out = Vec::with_capacity(expected);
    for (g_idx, chunk) in block.data.chunks(gs).enumerate() {
        let scale = block.scales[g_idx];
        for &q in chunk {
            out.push(f32::from(q) * scale);
        }
    }
    Ok(out)
}

/// Binary header size for quantized activation payloads on `sharbh/tensor/1`:
/// `[seq_len: u32 LE][hidden_dim: u32 LE][group_size: u16 LE][stage_index: u16 LE][scales_count: u32 LE]`.
pub const ACTIVATION_WIRE_HEADER_LEN: usize = 16;

/// Maximum serialized activation wire payload size (`32 MiB`, matching `MAX_TENSOR_FRAME_BYTES`).
pub const MAX_ACTIVATION_WIRE_BYTES: usize = 32 * 1024 * 1024;

/// Encodes a [`QuantizedActivationBlock`] into its compact little-endian `sharbh/tensor/1` wire bytes.
pub fn encode_quantized_activation_wire(
    block: &QuantizedActivationBlock,
) -> Result<Vec<u8>, String> {
    let h = &block.header;
    let gs = usize::from(h.group_size);
    if gs == 0 {
        return Err("group_size must be > 0".to_owned());
    }
    let expected_elems = usize::try_from(h.seq_len)
        .ok()
        .and_then(|s| {
            usize::try_from(h.hidden_dim)
                .ok()
                .and_then(|d| s.checked_mul(d))
        })
        .ok_or_else(|| "activation shape overflows usize".to_owned())?;
    if block.data.len() != expected_elems {
        return Err("quantized data length mismatch".to_owned());
    }
    let expected_groups = expected_elems.div_ceil(gs);
    if block.scales.len() != expected_groups
        || usize::try_from(h.scales_count).ok() != Some(expected_groups)
    {
        return Err("quantized scales length mismatch".to_owned());
    }
    if block.scales.iter().any(|s| !s.is_finite() || *s <= 0.0) {
        return Err("quantized scale must be finite and > 0".to_owned());
    }
    let scale_bytes = expected_groups
        .checked_mul(4)
        .ok_or_else(|| "scales byte length overflow".to_owned())?;
    let total_bytes = ACTIVATION_WIRE_HEADER_LEN
        .checked_add(scale_bytes)
        .and_then(|v| v.checked_add(expected_elems))
        .ok_or_else(|| "activation wire length overflow".to_owned())?;
    if total_bytes > MAX_ACTIVATION_WIRE_BYTES {
        return Err(format!(
            "activation wire payload {total_bytes} exceeds cap {MAX_ACTIVATION_WIRE_BYTES}"
        ));
    }

    let mut out = Vec::with_capacity(total_bytes);
    out.extend_from_slice(&h.seq_len.to_le_bytes());
    out.extend_from_slice(&h.hidden_dim.to_le_bytes());
    out.extend_from_slice(&h.group_size.to_le_bytes());
    out.extend_from_slice(&h.stage_index.to_le_bytes());
    out.extend_from_slice(&h.scales_count.to_le_bytes());
    for &s in &block.scales {
        out.extend_from_slice(&s.to_le_bytes());
    }
    for &q in &block.data {
        out.push(q as u8);
    }
    Ok(out)
}

/// Decodes and validates a [`QuantizedActivationBlock`] from little-endian wire bytes.
pub fn decode_quantized_activation_wire(bytes: &[u8]) -> Result<QuantizedActivationBlock, String> {
    if bytes.len() < ACTIVATION_WIRE_HEADER_LEN {
        return Err("truncated activation wire header".to_owned());
    }
    if bytes.len() > MAX_ACTIVATION_WIRE_BYTES {
        return Err(format!(
            "activation wire payload {} exceeds cap {MAX_ACTIVATION_WIRE_BYTES}",
            bytes.len()
        ));
    }
    let seq_len = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let hidden_dim = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    let group_size = u16::from_le_bytes([bytes[8], bytes[9]]);
    let stage_index = u16::from_le_bytes([bytes[10], bytes[11]]);
    let scales_count = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);

    let gs = usize::from(group_size);
    if gs == 0 {
        return Err("group_size must be > 0".to_owned());
    }
    let expected_elems = usize::try_from(seq_len)
        .ok()
        .and_then(|s| {
            usize::try_from(hidden_dim)
                .ok()
                .and_then(|d| s.checked_mul(d))
        })
        .ok_or_else(|| "activation shape overflows usize".to_owned())?;
    let expected_groups = expected_elems.div_ceil(gs);
    if usize::try_from(scales_count).ok() != Some(expected_groups) {
        return Err("activation wire scales_count mismatch".to_owned());
    }
    let scale_bytes = expected_groups
        .checked_mul(4)
        .ok_or_else(|| "scales byte length overflow".to_owned())?;
    let total_bytes = ACTIVATION_WIRE_HEADER_LEN
        .checked_add(scale_bytes)
        .and_then(|v| v.checked_add(expected_elems))
        .ok_or_else(|| "activation wire length overflow".to_owned())?;
    if bytes.len() != total_bytes {
        return Err(format!(
            "activation wire length mismatch: expected {total_bytes}, got {}",
            bytes.len()
        ));
    }

    let scales_start = ACTIVATION_WIRE_HEADER_LEN;
    let data_start = scales_start + scale_bytes;
    let mut scales = Vec::with_capacity(expected_groups);
    for &chunk in bytes[scales_start..data_start].as_chunks::<4>().0 {
        let s = f32::from_le_bytes(chunk);
        if !s.is_finite() || s <= 0.0 {
            return Err("activation wire scale must be finite and > 0".to_owned());
        }
        scales.push(s);
    }
    let data: Vec<i8> = bytes[data_start..].iter().map(|&b| b as i8).collect();

    Ok(QuantizedActivationBlock {
        header: ActivationQuantHeader {
            seq_len,
            hidden_dim,
            group_size,
            stage_index,
            scales_count,
        },
        scales,
        data,
    })
}

/// Binary header length for `sharbh/tensor/1` `FinalLogits` payloads:
/// `[stage_index: u16 LE][vocab_len: u32 LE][reserved: u16 = 0]`.
pub const FINAL_LOGITS_HEADER_LEN: usize = 8;

/// Encodes final-stage 1D `F32` logits into compact little-endian `sharbh/tensor/1` wire bytes.
pub fn encode_final_logits_wire(stage_index: u16, logits: &[f32]) -> Result<Vec<u8>, String> {
    if logits.is_empty() {
        return Err("final logits must be non-empty".to_owned());
    }
    let vocab_len = u32::try_from(logits.len())
        .map_err(|_| "final logits length exceeds u32::MAX".to_owned())?;
    let payload_bytes = logits
        .len()
        .checked_mul(4)
        .and_then(|v| v.checked_add(FINAL_LOGITS_HEADER_LEN))
        .ok_or_else(|| "final logits wire length overflow".to_owned())?;
    if payload_bytes > MAX_ACTIVATION_WIRE_BYTES {
        return Err(format!(
            "final logits wire payload {payload_bytes} exceeds cap {MAX_ACTIVATION_WIRE_BYTES}"
        ));
    }
    if logits.iter().any(|v| !v.is_finite()) {
        return Err("final logits must all be finite".to_owned());
    }
    let mut out = Vec::with_capacity(payload_bytes);
    out.extend_from_slice(&stage_index.to_le_bytes());
    out.extend_from_slice(&vocab_len.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    for &val in logits {
        out.extend_from_slice(&val.to_le_bytes());
    }
    Ok(out)
}

/// Decodes and validates a `sharbh/tensor/1` `FinalLogits` payload.
pub fn decode_final_logits_wire(bytes: &[u8]) -> Result<(u16, Vec<f32>), String> {
    if bytes.len() < FINAL_LOGITS_HEADER_LEN {
        return Err("truncated final logits header".to_owned());
    }
    if bytes.len() > MAX_ACTIVATION_WIRE_BYTES {
        return Err(format!(
            "final logits wire payload {} exceeds cap {MAX_ACTIVATION_WIRE_BYTES}",
            bytes.len()
        ));
    }
    let stage_index = u16::from_le_bytes([bytes[0], bytes[1]]);
    let vocab_len = u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]);
    let reserved = u16::from_le_bytes([bytes[6], bytes[7]]);
    if reserved != 0 {
        return Err(format!("non-zero final logits reserved field: {reserved}"));
    }
    if vocab_len == 0 {
        return Err("final logits vocab_len must be > 0".to_owned());
    }
    let count = usize::try_from(vocab_len).map_err(|_| "vocab_len overflow".to_owned())?;
    let expected_len = count
        .checked_mul(4)
        .and_then(|v| v.checked_add(FINAL_LOGITS_HEADER_LEN))
        .ok_or_else(|| "final logits length overflow".to_owned())?;
    if bytes.len() != expected_len {
        return Err(format!(
            "final logits wire length mismatch: expected {expected_len}, got {}",
            bytes.len()
        ));
    }
    let mut logits = Vec::with_capacity(count);
    for &chunk in bytes[FINAL_LOGITS_HEADER_LEN..].as_chunks::<4>().0 {
        let v = f32::from_le_bytes(chunk);
        if !v.is_finite() {
            return Err("final logits wire value must be finite".to_owned());
        }
        logits.push(v);
    }
    Ok((stage_index, logits))
}

/// Magic bytes for local `SRXT` stage-worker UDS frames (byte-identical to `sharbh/tensor/1`).
pub const SRXT_MAGIC: [u8; 4] = *b"SRXT";

/// Protocol version byte for `SRXT` stage-worker UDS frames.
pub const SRXT_VERSION: u8 = 1;

/// Fixed header length for `SRXT` stage-worker UDS frames:
/// `[magic: 4B "SRXT"][ver: u8 = 1][kind: u8][flags: u16 BE][len: u32 BE]`.
pub const SRXT_HEADER_LEN: usize = 12;

const SRXT_READ_CHUNK_BYTES: usize = 64 * 1024;

/// Discriminant byte for `SRXT` frames matching `srx-collab::compute::TensorFrameKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SrxtFrameKind {
    StageInit = 0x00,
    ActivationChunk = 0x01,
    FinalLogits = 0x02,
    Abort = 0x03,
}

impl SrxtFrameKind {
    const fn from_byte(b: u8) -> Option<Self> {
        match b {
            0x00 => Some(Self::StageInit),
            0x01 => Some(Self::ActivationChunk),
            0x02 => Some(Self::FinalLogits),
            0x03 => Some(Self::Abort),
            _ => None,
        }
    }
}

/// One framed `SRXT` message exchanged over a local stage-worker Unix domain socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrxtFrame {
    pub kind: SrxtFrameKind,
    pub flags: u16,
    pub payload: Vec<u8>,
}

/// Writes one bounded `SRXT` frame onto `w` and flushes.
pub fn write_srxt_frame<W: std::io::Write>(w: &mut W, frame: &SrxtFrame) -> Result<(), String> {
    if frame.payload.len() > MAX_ACTIVATION_WIRE_BYTES {
        return Err(format!(
            "SRXT payload {} exceeds cap {MAX_ACTIVATION_WIRE_BYTES}",
            frame.payload.len()
        ));
    }
    let len_u32 = u32::try_from(frame.payload.len())
        .map_err(|_| "SRXT payload length exceeds u32::MAX".to_owned())?;
    let mut header = [0u8; SRXT_HEADER_LEN];
    header[0..4].copy_from_slice(&SRXT_MAGIC);
    header[4] = SRXT_VERSION;
    header[5] = frame.kind as u8;
    header[6..8].copy_from_slice(&frame.flags.to_be_bytes());
    header[8..12].copy_from_slice(&len_u32.to_be_bytes());
    w.write_all(&header)
        .map_err(|e| format!("write SRXT header: {e}"))?;
    w.write_all(&frame.payload)
        .map_err(|e| format!("write SRXT payload: {e}"))?;
    w.flush().map_err(|e| format!("flush SRXT frame: {e}"))
}

/// Reads one bounded `SRXT` frame incrementally from `r`.
pub fn read_srxt_frame<R: std::io::Read>(r: &mut R) -> Result<SrxtFrame, String> {
    let mut header = [0u8; SRXT_HEADER_LEN];
    r.read_exact(&mut header)
        .map_err(|e| format!("read SRXT header: {e}"))?;
    if header[0..4] != SRXT_MAGIC {
        return Err("invalid SRXT frame magic".to_owned());
    }
    if header[4] != SRXT_VERSION {
        return Err(format!("unsupported SRXT frame version {}", header[4]));
    }
    let kind = SrxtFrameKind::from_byte(header[5])
        .ok_or_else(|| format!("unknown SRXT frame kind {:#04x}", header[5]))?;
    let flags = u16::from_be_bytes([header[6], header[7]]);
    let payload_len = u32::from_be_bytes([header[8], header[9], header[10], header[11]]) as usize;
    if payload_len > MAX_ACTIVATION_WIRE_BYTES {
        return Err(format!(
            "SRXT payload {payload_len} exceeds cap {MAX_ACTIVATION_WIRE_BYTES}"
        ));
    }
    let mut payload = Vec::with_capacity(payload_len.min(SRXT_READ_CHUNK_BYTES));
    let mut remaining = payload_len;
    let mut buf = [0u8; SRXT_READ_CHUNK_BYTES];
    while remaining > 0 {
        let chunk = remaining.min(buf.len());
        r.read_exact(&mut buf[..chunk])
            .map_err(|e| format!("read SRXT payload: {e}"))?;
        payload.extend_from_slice(&buf[..chunk]);
        remaining -= chunk;
    }
    Ok(SrxtFrame {
        kind,
        flags,
        payload,
    })
}

/// Hard upper bound on nodes accepted by [`build_fleet_pipeline_plan`].
pub const MAX_FLEET_PIPELINE_NODES: usize = 16;

/// One machine in a wired `PersonalFleet` pipeline plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetNodeSpec {
    pub name: String,
    pub budget_mib: u32,
    pub device: String,
}

/// Options governing [`build_fleet_pipeline_plan`] topology, quantization, and gate checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FleetPipelineOptions {
    pub model_path: String,
    pub context_tokens: u32,
    pub kv_quant: crate::fit::KvQuantMode,
    pub group_size: u16,
    pub ring: bool,
    pub egress: EgressTier,
    pub trust_tier: MeshTrustTier,
    pub donor_profile: DonorProfile,
    pub link: WiredLinkMetrics,
    pub sock_dir: String,
    pub state_dir: String,
}

/// Per-node stage assignment and ready-to-run command arrays inside [`FleetPipelinePlan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetStageAssignment {
    pub node: String,
    pub role: String,
    pub device: String,
    pub stage: PipelineStagePlan,
    pub layer_count: u16,
    pub budget_mib: u32,
    pub est_weights_mib: u32,
    pub est_kv_mib: u32,
    pub est_total_mib: u32,
    pub fits: bool,
    pub tensor_sock: Option<String>,
    pub proxy_sock: Option<String>,
    pub serve_stage_argv: Vec<String>,
    pub mesh_argv: Vec<String>,
}

/// Complete capacity-weighted multi-host pipeline plan emitted by `srx-llm pipe-plan`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetPipelinePlan {
    pub model_path: String,
    pub architecture: String,
    pub quant_label: String,
    pub topology: String,
    pub total_layers: u16,
    pub context_tokens: u32,
    pub kv_quant: String,
    pub group_size: u16,
    pub egress: String,
    pub all_stages_fit: bool,
    pub est_model_weights_mib: u32,
    pub est_total_kv_mib: u32,
    pub total_fleet_budget_mib: u64,
    pub stages: Vec<FleetStageAssignment>,
    pub pipe_run_argv: Vec<String>,
}

fn validate_clean_plan_path(raw: &str, label: &str) -> Result<(), String> {
    if raw.is_empty()
        || raw.chars().any(char::is_control)
        || Path::new(raw)
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!("invalid {label} path"));
    }
    Ok(())
}

/// Parses `<name>:<budget_mib>` or `<name>:<budget_mib>:<device>` for `srx-llm pipe-plan`.
pub fn parse_fleet_node_spec(raw: &str) -> Result<FleetNodeSpec, String> {
    if raw.is_empty() || raw.chars().any(char::is_control) {
        return Err("invalid --node specification".to_owned());
    }
    let parts: Vec<&str> = raw.split(':').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return Err(format!(
            "invalid --node '{raw}': expected <name>:<budget_mib>[:<device>]"
        ));
    }
    let name = parts[0];
    if name.is_empty()
        || name.len() > 32
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(format!(
            "invalid node name '{name}': use 1..=32 ASCII letters, digits, '-' or '_'"
        ));
    }
    let budget_mib: u32 = parts[1]
        .parse()
        .map_err(|_| format!("invalid budget_mib '{}' for node '{name}'", parts[1]))?;
    if budget_mib == 0 {
        return Err(format!("budget_mib must be > 0 for node '{name}'"));
    }
    let device = if parts.len() == 3 {
        parts[2].to_ascii_lowercase()
    } else {
        "cpu".to_owned()
    };
    if device != "cpu" && device != "metal" {
        return Err(format!(
            "invalid device '{device}' for node '{name}': expected 'cpu' or 'metal'"
        ));
    }
    Ok(FleetNodeSpec {
        name: name.to_owned(),
        budget_mib,
        device,
    })
}

fn format_reject_reason(reason: PipelineRejectReason) -> &'static str {
    match reason {
        PipelineRejectReason::AirgapForbidden => {
            "wired pipeline planning rejected under airgap-local egress"
        }
        PipelineRejectReason::TrustTierMustBePersonalFleet => {
            "wired pipeline planning requires personal-fleet trust tier"
        }
        PipelineRejectReason::DonorMustBeDedicated => {
            "wired pipeline planning requires dedicated donor profile"
        }
        PipelineRejectReason::LinkNotWired => "wired pipeline planning requires a wired link",
        PipelineRejectReason::RttExceeds2Ms => {
            "wired pipeline planning requires link RTT <= 2000 us"
        }
        PipelineRejectReason::BandwidthBelow5Gbps => {
            "wired pipeline planning requires link bandwidth >= 5000 Mbps"
        }
    }
}

fn egress_cli_label(egress: EgressTier) -> &'static str {
    match egress {
        EgressTier::AirgapLocal => "airgap-local",
        EgressTier::LanVpnMesh => "lan-vpn-mesh",
        EgressTier::InternetRelay => "internet-relay",
    }
}

fn kv_quant_cli_label(kv_quant: crate::fit::KvQuantMode) -> &'static str {
    match kv_quant {
        crate::fit::KvQuantMode::F16 => "f16",
        crate::fit::KvQuantMode::Q8_0 => "q8_0",
        crate::fit::KvQuantMode::Q4_0 => "q4_0",
    }
}

/// Builds a fail-closed, capacity-weighted multi-host pipeline plan from a parsed GGUF header.
pub fn build_fleet_pipeline_plan(
    header: &crate::fit::GgufHeaderSummary,
    nodes: &[FleetNodeSpec],
    opts: &FleetPipelineOptions,
) -> Result<FleetPipelinePlan, String> {
    if let Err(reason) =
        check_wired_pipeline_gate(opts.egress, opts.trust_tier, opts.donor_profile, opts.link)
    {
        return Err(format_reject_reason(reason).to_owned());
    }
    if nodes.len() < 2 {
        return Err("pipe-plan requires at least 2 --node entries".to_owned());
    }
    if nodes.len() > MAX_FLEET_PIPELINE_NODES {
        return Err(format!(
            "pipe-plan node count {} exceeds cap {MAX_FLEET_PIPELINE_NODES}",
            nodes.len()
        ));
    }
    if opts.group_size == 0 {
        return Err("--group-size must be > 0".to_owned());
    }
    if opts.context_tokens == 0 {
        return Err("--ctx must be > 0".to_owned());
    }
    validate_clean_plan_path(&opts.model_path, "--gguf")?;
    validate_clean_plan_path(&opts.sock_dir, "--sock-dir")?;
    validate_clean_plan_path(&opts.state_dir, "--state-dir")?;

    let mut seen_names = BTreeSet::new();
    let mut caps = Vec::with_capacity(nodes.len());
    let mut total_fleet_budget_mib: u64 = 0;
    for node in nodes {
        if node.budget_mib == 0 {
            return Err(format!("budget_mib must be > 0 for node '{}'", node.name));
        }
        if !seen_names.insert(node.name.as_str()) {
            return Err(format!("duplicate node name '{}'", node.name));
        }
        caps.push(node.budget_mib);
        total_fleet_budget_mib = total_fleet_budget_mib.saturating_add(u64::from(node.budget_mib));
    }

    let total_layers_u32 = header
        .block_count
        .ok_or_else(|| "gguf metadata is missing block_count".to_owned())?;
    let total_layers = u16::try_from(total_layers_u32)
        .map_err(|_| format!("block_count {total_layers_u32} exceeds u16::MAX"))?;
    let head_count = header.head_count.unwrap_or(1).max(1);
    let kv_heads = header.head_count_kv.unwrap_or(head_count).max(1);
    let head_dim = header
        .key_length
        .or_else(|| header.embedding_length.map(|emb| (emb / head_count).max(1)))
        .unwrap_or(128)
        .max(1);

    let mut raw_stages = plan_pipeline_stages(total_layers, &caps)?;
    if opts.ring {
        for stage in &mut raw_stages {
            stage.owns_lm_head = stage.stage_index == 0;
        }
    }

    let est_model_weights_mib_u64 = header.file_size_bytes.div_ceil(1_048_576).max(1);
    let est_model_weights_mib = u32::try_from(est_model_weights_mib_u64).unwrap_or(u32::MAX);
    let egress_str = egress_cli_label(opts.egress);
    let kv_flag = kv_quant_cli_label(opts.kv_quant);
    let sock_dir = opts.sock_dir.trim_end_matches('/');
    let state_dir = opts.state_dir.trim_end_matches('/');

    let mut stages = Vec::with_capacity(nodes.len());
    let mut pipe_run_argv = vec![
        "srx-llm".to_owned(),
        "pipe-run".to_owned(),
        "--gguf".to_owned(),
        opts.model_path.clone(),
    ];
    let mut coord_mesh_argv = vec![
        "srx-mesh".to_owned(),
        "--store-dir".to_owned(),
        format!("{state_dir}/{}/store", nodes[0].name),
        "--data-dir".to_owned(),
        format!("{state_dir}/{}/data", nodes[0].name),
        "--staging-dir".to_owned(),
        format!("{state_dir}/{}/staging", nodes[0].name),
        "--egress".to_owned(),
        egress_str.to_owned(),
        "--enable-tensor".to_owned(),
    ];

    let mut all_stages_fit = true;
    let mut est_total_kv_mib: u32 = 0;

    for (idx, (node, stage)) in nodes.iter().zip(raw_stages).enumerate() {
        let layer_count = stage.end_layer.saturating_sub(stage.start_layer);
        let weight_num =
            u128::from(est_model_weights_mib_u64).saturating_mul(u128::from(layer_count));
        let est_weights_mib = u32::try_from(weight_num.div_ceil(u128::from(total_layers.max(1))))
            .unwrap_or(u32::MAX)
            .max(1);
        let kv_bytes = opts
            .kv_quant
            .kv_bytes_per_token(u32::from(layer_count), kv_heads, head_dim)
            .saturating_mul(u128::from(opts.context_tokens));
        let est_kv_mib = u32::try_from(kv_bytes.div_ceil(1_048_576)).unwrap_or(u32::MAX);
        est_total_kv_mib = est_total_kv_mib.saturating_add(est_kv_mib);
        let est_total_mib = est_weights_mib.saturating_add(est_kv_mib);
        let fits = est_total_mib <= node.budget_mib;
        if !fits {
            all_stages_fit = false;
        }

        if idx == 0 {
            stages.push(FleetStageAssignment {
                node: node.name.clone(),
                role: "coordinator".to_owned(),
                device: node.device.clone(),
                stage,
                layer_count,
                budget_mib: node.budget_mib,
                est_weights_mib,
                est_kv_mib,
                est_total_mib,
                fits,
                tensor_sock: None,
                proxy_sock: None,
                serve_stage_argv: Vec::new(),
                mesh_argv: Vec::new(),
            });
            continue;
        }

        let tensor_sock = format!("{sock_dir}/{}-stage{idx}.sock", node.name);
        let proxy_sock = format!("{sock_dir}/proxy-stage{idx}.sock");
        let addr_file = format!("{state_dir}/{}/endpoint_addr.json", node.name);

        let mut serve_stage_argv = vec![
            "srx-llm".to_owned(),
            "serve-stage".to_owned(),
            "--gguf".to_owned(),
            opts.model_path.clone(),
            "--stage-index".to_owned(),
            stage.stage_index.to_string(),
            "--stage-count".to_owned(),
            stage.stage_count.to_string(),
            "--start-layer".to_owned(),
            stage.start_layer.to_string(),
            "--end-layer".to_owned(),
            stage.end_layer.to_string(),
            "--tensor-sock".to_owned(),
            tensor_sock.clone(),
            "--group-size".to_owned(),
            opts.group_size.to_string(),
            "--device".to_owned(),
            node.device.clone(),
            "--max-ctx".to_owned(),
            opts.context_tokens.to_string(),
            "--kv-quant".to_owned(),
            kv_flag.to_owned(),
        ];
        if opts.ring {
            serve_stage_argv.push("--ring".to_owned());
        }

        let mesh_argv = vec![
            "srx-mesh".to_owned(),
            "--store-dir".to_owned(),
            format!("{state_dir}/{}/store", node.name),
            "--data-dir".to_owned(),
            format!("{state_dir}/{}/data", node.name),
            "--staging-dir".to_owned(),
            format!("{state_dir}/{}/staging", node.name),
            "--egress".to_owned(),
            egress_str.to_owned(),
            "--enable-tensor".to_owned(),
            "--tensor-sock".to_owned(),
            tensor_sock.clone(),
            "--allow-peer".to_owned(),
            format!("<{}-endpoint-id>", nodes[0].name),
        ];

        coord_mesh_argv.push("--allow-peer".to_owned());
        coord_mesh_argv.push(format!("<{}-endpoint-id>", node.name));
        coord_mesh_argv.push("--tensor-proxy".to_owned());
        coord_mesh_argv.push(format!("{proxy_sock}={addr_file}"));

        pipe_run_argv.push("--stage-spec".to_owned());
        pipe_run_argv.push(format!(
            "{}:{}:{proxy_sock}",
            stage.start_layer, stage.end_layer
        ));

        stages.push(FleetStageAssignment {
            node: node.name.clone(),
            role: "donor".to_owned(),
            device: node.device.clone(),
            stage,
            layer_count,
            budget_mib: node.budget_mib,
            est_weights_mib,
            est_kv_mib,
            est_total_mib,
            fits,
            tensor_sock: Some(tensor_sock),
            proxy_sock: Some(proxy_sock),
            serve_stage_argv,
            mesh_argv,
        });
    }

    if let Some(coord) = stages.first_mut() {
        coord.mesh_argv = coord_mesh_argv;
    }

    pipe_run_argv.extend([
        "--prompt".to_owned(),
        "<prompt>".to_owned(),
        "--group-size".to_owned(),
        opts.group_size.to_string(),
        "--device".to_owned(),
        nodes[0].device.clone(),
        "--max-ctx".to_owned(),
        opts.context_tokens.to_string(),
        "--kv-quant".to_owned(),
        kv_flag.to_owned(),
    ]);
    if opts.ring {
        pipe_run_argv.push("--ring".to_owned());
    }

    Ok(FleetPipelinePlan {
        model_path: opts.model_path.clone(),
        architecture: header.architecture.clone(),
        quant_label: header.quant_label.clone(),
        topology: if opts.ring {
            "ring".to_owned()
        } else {
            "linear".to_owned()
        },
        total_layers,
        context_tokens: opts.context_tokens,
        kv_quant: opts.kv_quant.as_str().to_owned(),
        group_size: opts.group_size,
        egress: egress_str.to_owned(),
        all_stages_fit,
        est_model_weights_mib,
        est_total_kv_mib,
        total_fleet_budget_mib,
        stages,
        pipe_run_argv,
    })
}
