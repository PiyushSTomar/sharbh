#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Local-first Two-Class telemetry ring, rotating JSONL rollups, opt-in `OTLP`
//! (`semconv-genai-dev`), and scrubbed SARIF `2.1.0` diagnostics (`FF-115`).

pub mod distill;
pub mod error;
pub mod otlp;
pub mod ring;
pub mod sarif;
pub mod scrub;

pub(crate) const fn is_bidi_override(ch: char) -> bool {
    matches!(
        ch,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

pub(crate) const fn is_invisible_format(ch: char) -> bool {
    is_bidi_override(ch)
        || matches!(
            ch,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200D}'
                | '\u{2028}'..='\u{2029}'
                | '\u{2060}'..='\u{2065}'
                | '\u{206A}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

pub use distill::{
    DISTILLATION_ALLOWED_LICENSES, MAX_DISTILL_EVIDENCE, MAX_DISTILL_FIELD_BYTES,
    MAX_DISTILL_SPAN_IDS, MAX_DISTILL_TAINT_LABELS, export_clean_distillation_jsonl,
    filter_clean_distillation_records, is_allowed_distillation_license,
    validate_distillation_record,
};
pub use error::TelemetryError;
pub use otlp::{
    MAX_OTLP_BATCH_SPANS, MAX_OTLP_ENDPOINT_BYTES, OtlpExportConfig, export_otlp_batch,
    map_span_to_otlp_json, validate_otlp_endpoint,
};
pub use ring::{
    DEFAULT_MAX_FILE_BYTES, DEFAULT_MAX_FILES, DiagTopReport, LocalTelemetryStore, MinuteRollup,
    RING_CAPACITY, RotatingSinkConfig, TelemetrySink,
};
pub use sarif::{
    MAX_SARIF_FINDINGS, MAX_SARIF_MESSAGE_BYTES, SarifFinding, SarifSeverity, build_sarif_log,
};
pub use scrub::{
    MAX_SPAN_ATTRS, MAX_SPAN_KEY_BYTES, MAX_SPAN_OP_BYTES, MAX_SPAN_VAL_BYTES, scrub_span_event,
    scrub_text_value, validate_active_span_buckets,
};
pub use srx_proto::{
    ActiveSpanBuckets, AdeSpanEvent, DistillationRecord, ScrubStatus, SourceModelMeta, SpanBucket,
};
