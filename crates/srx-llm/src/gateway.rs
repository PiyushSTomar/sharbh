//! Gateway response header parsing, amber backpressure throttling, `pack` bulk guard, and canaries.

use crate::{BillingClass, LlmError, ModelIntent};
use sha2::{Digest, Sha256};
use srx_proto::{
    CanaryProbeRecord, CanaryProbeVerdict, GATEWAY_PACK_MAX_CONCURRENT_STREAMS,
    GatewayResponseMeta, HDR_SRX_COST_MICROS, HDR_SRX_LIMIT_KIND, HDR_SRX_QUOTA_REMAINING_MICROS,
    HDR_SRX_QUOTA_RESET_AT, HDR_SRX_QUOTA_STATE, HDR_SRX_ROUTE_ATTESTATION, HDR_SRX_STICKY_HIT,
    HDR_SRX_UPSTREAM_PROVIDER, HDR_SRX_ZDR_ASSURANCE, QuotaBackpressureState, QuotaWindowKind,
    ZdrAssurance,
};
use std::collections::BTreeMap;
use std::sync::Mutex;

const MAX_SCALAR_HEADER_BYTES: usize = 128;
const MAX_ATTESTATION_HEADER_BYTES: usize = 8 * 1024;

fn is_unsafe_header_value(raw: &str, max_bytes: usize) -> bool {
    raw.is_empty()
        || raw.len() > max_bytes
        || raw.chars().any(|c| {
            c == '\0'
                || c.is_control()
                || matches!(
                    c,
                    '\u{061C}'
                        | '\u{200E}'
                        | '\u{200F}'
                        | '\u{202A}'..='\u{202E}'
                        | '\u{2066}'..='\u{2069}'
                )
        })
}

fn parse_zdr_assurance(raw: &str) -> Option<ZdrAssurance> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "contractual_dpa_pinned" => Some(ZdrAssurance::ContractualDpaPinned),
        "self_reported_aggregator" => Some(ZdrAssurance::SelfReportedAggregator),
        "unverified" => Some(ZdrAssurance::Unverified),
        _ => None,
    }
}

fn parse_quota_state(raw: &str) -> Option<QuotaBackpressureState> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "green" => Some(QuotaBackpressureState::Green),
        "amber" => Some(QuotaBackpressureState::Amber),
        "red" => Some(QuotaBackpressureState::Red),
        _ => None,
    }
}

fn parse_limit_kind_gateway(raw: &str) -> Option<QuotaWindowKind> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "burst" => Some(QuotaWindowKind::Burst),
        "rolling_5h" => Some(QuotaWindowKind::Rolling5h),
        "rolling_7d" => Some(QuotaWindowKind::Rolling7d),
        "rolling_30d" => Some(QuotaWindowKind::Rolling30d),
        _ => None,
    }
}

/// Case-insensitively parses the 9 canonical `X-Srx-*` Gateway response headers.
pub fn parse_gateway_response_headers(headers: &[(String, String)]) -> GatewayResponseMeta {
    let mut meta = GatewayResponseMeta::default();
    for (name, val) in headers {
        let key = name.trim().to_ascii_lowercase();
        let max_len = if key == HDR_SRX_ROUTE_ATTESTATION {
            MAX_ATTESTATION_HEADER_BYTES
        } else {
            MAX_SCALAR_HEADER_BYTES
        };
        if is_unsafe_header_value(val, max_len) {
            continue;
        }
        let trimmed = val.trim();
        match key.as_str() {
            HDR_SRX_UPSTREAM_PROVIDER => meta.upstream_provider = Some(trimmed.to_owned()),
            HDR_SRX_STICKY_HIT => {
                meta.sticky_hit = match trimmed.to_ascii_lowercase().as_str() {
                    "true" | "1" => Some(true),
                    "false" | "0" => Some(false),
                    _ => None,
                };
            }
            HDR_SRX_ZDR_ASSURANCE => meta.zdr_assurance = parse_zdr_assurance(trimmed),
            HDR_SRX_COST_MICROS => meta.cost_micros = trimmed.parse().ok(),
            HDR_SRX_QUOTA_REMAINING_MICROS => meta.quota_remaining_micros = trimmed.parse().ok(),
            HDR_SRX_QUOTA_RESET_AT => meta.quota_reset_at_secs = trimmed.parse().ok(),
            HDR_SRX_QUOTA_STATE => meta.quota_state = parse_quota_state(trimmed),
            HDR_SRX_LIMIT_KIND => meta.limit_kind = parse_limit_kind_gateway(trimmed),
            HDR_SRX_ROUTE_ATTESTATION => meta.route_attestation_raw = Some(trimmed.to_owned()),
            _ => {}
        }
    }
    meta
}

/// Tracks per-provider `X-Srx-Quota-State` backpressure (`green`, `amber`, `red`).
#[derive(Debug, Default)]
pub struct AmberBackpressureController {
    states: Mutex<BTreeMap<String, QuotaBackpressureState>>,
}

impl AmberBackpressureController {
    /// Creates a new controller defaulting every provider to [`QuotaBackpressureState::Green`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Records the latest observed backpressure state for `provider`.
    pub fn record_state(&self, provider: &str, state: QuotaBackpressureState) {
        if let Ok(mut guard) = self.states.lock() {
            guard.insert(provider.to_ascii_lowercase(), state);
        }
    }

    /// Records `quota_state` from parsed Gateway response headers when present.
    pub fn record_from_meta(&self, provider: &str, meta: &GatewayResponseMeta) {
        if let Some(state) = meta.quota_state {
            self.record_state(provider, state);
        }
    }

    /// Returns the active backpressure state for `provider`.
    pub fn state_of(&self, provider: &str) -> QuotaBackpressureState {
        self.states
            .lock()
            .ok()
            .and_then(|g| g.get(&provider.to_ascii_lowercase()).copied())
            .unwrap_or(QuotaBackpressureState::Green)
    }

    /// Caps concurrent fan-out slots to `<= 2` in `amber` and `0` in `red`.
    pub fn effective_fanout_slots(&self, provider: &str, requested_slots: u32) -> u32 {
        match self.state_of(provider) {
            QuotaBackpressureState::Green => requested_slots,
            QuotaBackpressureState::Amber => {
                requested_slots.min(GATEWAY_PACK_MAX_CONCURRENT_STREAMS)
            }
            QuotaBackpressureState::Red => 0,
        }
    }

    /// Routes `Quick` and `EditPredict` turns to local models during `amber` or `red`.
    pub fn should_route_intent_locally(&self, provider: &str, intent: ModelIntent) -> bool {
        matches!(
            self.state_of(provider),
            QuotaBackpressureState::Amber | QuotaBackpressureState::Red
        ) && matches!(intent, ModelIntent::Quick | ModelIntent::EditPredict)
    }
}

/// Blocks bulk `DarkFactory` or `Refinery` fan-out jobs on `BillingClass::QuotaPack`.
pub fn check_pack_bulk_admission(
    billing_class: BillingClass,
    is_bulk_wave: bool,
) -> Result<(), LlmError> {
    if billing_class == BillingClass::QuotaPack && is_bulk_wave {
        return Err(LlmError::PermissionDenied { status: 403 });
    }
    Ok(())
}

/// Specification for a deterministic temperature-0 JSON canary probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanaryProbeSpec {
    pub probe_id: String,
    pub upstream_provider: String,
    pub model_id: String,
    pub required_json_keys: Vec<String>,
    pub expected_canonical_sha256: String,
}

/// Evaluates raw canary probe output for JSON integrity and silent quantization drift.
pub fn evaluate_canary_response(
    spec: &CanaryProbeSpec,
    raw_output: &str,
    checked_utc_secs: i64,
) -> CanaryProbeRecord {
    let trimmed = raw_output.trim();
    let actual_sha256: String = Sha256::digest(trimmed.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let verdict = match serde_json::from_str::<serde_json::Value>(trimmed) {
        Ok(serde_json::Value::Object(obj)) => {
            if spec
                .required_json_keys
                .iter()
                .any(|k| !obj.contains_key(k.as_str()))
                || actual_sha256 != spec.expected_canonical_sha256
            {
                CanaryProbeVerdict::QuantizationDegraded
            } else {
                CanaryProbeVerdict::Healthy
            }
        }
        _ => CanaryProbeVerdict::FormatCorrupted,
    };
    CanaryProbeRecord {
        upstream_provider: spec.upstream_provider.clone(),
        model_id: spec.model_id.clone(),
        probe_id: spec.probe_id.clone(),
        verdict,
        expected_sha256: spec.expected_canonical_sha256.clone(),
        actual_sha256,
        checked_utc_secs,
    }
}
