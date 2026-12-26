//! Scrub, license, consent, and holdout promotion gate for [`DistillationRecord`]
//! (`specs/proto.md` §4.1 rules 12 & 14, `P-13`).

use crate::error::TelemetryError;
use crate::scrub::scrub_text_value;
use srx_proto::{DistillationRecord, ScrubStatus, Verdict};

/// Exact SPDX allowlist permitted for curated distillation traces and source weights.
pub const DISTILLATION_ALLOWED_LICENSES: &[&str] = &[
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unlicense",
    "CC0-1.0",
    "Apache-2.0 WITH LLVM-exception",
    "CC-BY-4.0",
];

/// Maximum number of `Bucket D` evidence digests permitted per distillation record.
pub const MAX_DISTILL_EVIDENCE: usize = 64;
/// Maximum number of span IDs permitted per distillation record.
pub const MAX_DISTILL_SPAN_IDS: usize = 256;
/// Maximum number of taint labels permitted per distillation record.
pub const MAX_DISTILL_TAINT_LABELS: usize = 64;
/// Maximum byte length permitted for string fields in a distillation record.
pub const MAX_DISTILL_FIELD_BYTES: usize = 512;

/// Returns `true` when `spdx` matches one entry in [`DISTILLATION_ALLOWED_LICENSES`] exactly.
pub fn is_allowed_distillation_license(spdx: &str) -> bool {
    DISTILLATION_ALLOWED_LICENSES.contains(&spdx)
}

fn has_control_or_bidi(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c))
}

fn check_clean_nonempty(field_name: &str, value: &str) -> Result<(), TelemetryError> {
    if value.trim().is_empty() || value != value.trim() {
        return Err(TelemetryError::DistillationRejected(format!(
            "{field_name} must be non-empty and trimmed"
        )));
    }
    if value.len() > MAX_DISTILL_FIELD_BYTES {
        return Err(TelemetryError::DistillationRejected(format!(
            "{field_name} exceeds {MAX_DISTILL_FIELD_BYTES} bytes"
        )));
    }
    if has_control_or_bidi(value) {
        return Err(TelemetryError::DistillationRejected(format!(
            "{field_name} contains control or bidi override characters"
        )));
    }
    let (_scrubbed, hits) = scrub_text_value(value);
    if hits > 0 {
        return Err(TelemetryError::DistillationRejected(format!(
            "{field_name} contains secret or PII material"
        )));
    }
    Ok(())
}

/// Validates a single [`DistillationRecord`] against scrub, license, consent, and holdout rules.
pub fn validate_distillation_record(record: &DistillationRecord) -> Result<(), TelemetryError> {
    if record.scrub_status != ScrubStatus::Clean {
        return Err(TelemetryError::DistillationRejected(format!(
            "scrub_status is {:?}, expected Clean",
            record.scrub_status
        )));
    }
    if !record.source_model.distillation_permitted {
        return Err(TelemetryError::DistillationRejected(
            "source model disallows distillation".to_owned(),
        ));
    }
    if !is_allowed_distillation_license(&record.source_model.weights_license) {
        return Err(TelemetryError::DistillationRejected(format!(
            "disallowed weights_license '{}'",
            record.source_model.weights_license
        )));
    }
    if !is_allowed_distillation_license(&record.repo_license_spdx) {
        return Err(TelemetryError::DistillationRejected(format!(
            "disallowed repo_license_spdx '{}'",
            record.repo_license_spdx
        )));
    }
    if record.outcome != Verdict::Pass {
        return Err(TelemetryError::DistillationRejected(format!(
            "outcome is {:?}, expected Pass",
            record.outcome
        )));
    }
    if record.verifier_evidence.is_empty() || record.verifier_evidence.len() > MAX_DISTILL_EVIDENCE
    {
        return Err(TelemetryError::DistillationRejected(format!(
            "verifier_evidence count {} out of bounds (1..={MAX_DISTILL_EVIDENCE})",
            record.verifier_evidence.len()
        )));
    }
    if record.verifier_evidence.iter().any(|d| d.0 == [0u8; 32]) {
        return Err(TelemetryError::DistillationRejected(
            "verifier_evidence contains all-zero digest".to_owned(),
        ));
    }
    if record.export_id == [0u8; 16] {
        return Err(TelemetryError::DistillationRejected(
            "export_id must not be all-zero".to_owned(),
        ));
    }
    if record.trace_id == [0u8; 16] {
        return Err(TelemetryError::DistillationRejected(
            "trace_id must not be all-zero".to_owned(),
        ));
    }
    if record.change_id.0 == [0u8; 16] {
        return Err(TelemetryError::DistillationRejected(
            "change_id must not be all-zero".to_owned(),
        ));
    }
    if record.span_ids.is_empty() || record.span_ids.len() > MAX_DISTILL_SPAN_IDS {
        return Err(TelemetryError::DistillationRejected(format!(
            "span_ids count {} out of bounds (1..={MAX_DISTILL_SPAN_IDS})",
            record.span_ids.len()
        )));
    }
    if record.span_ids.contains(&[0u8; 8]) {
        return Err(TelemetryError::DistillationRejected(
            "span_ids contains all-zero span ID".to_owned(),
        ));
    }
    if record.payload_digest.0 == [0u8; 32] {
        return Err(TelemetryError::DistillationRejected(
            "payload_digest must not be all-zero".to_owned(),
        ));
    }
    if !record.base_commit_oid.is_canonical() || record.base_commit_oid.bytes == [0u8; 32] {
        return Err(TelemetryError::DistillationRejected(
            "base_commit_oid must be canonical and non-zero".to_owned(),
        ));
    }
    let consent_actor = record.human_consent_actor.as_deref().ok_or_else(|| {
        TelemetryError::DistillationRejected("missing human_consent_actor".to_owned())
    })?;
    check_clean_nonempty("human_consent_actor", consent_actor)?;
    check_clean_nonempty("repo_id", &record.repo_id)?;
    check_clean_nonempty("task_format", &record.task_format)?;
    check_clean_nonempty("scrub_pipeline_version", &record.scrub_pipeline_version)?;
    check_clean_nonempty("source_model.provider", &record.source_model.provider)?;
    check_clean_nonempty("source_model.model_id", &record.source_model.model_id)?;

    if record.taint_labels.len() > MAX_DISTILL_TAINT_LABELS {
        return Err(TelemetryError::DistillationRejected(format!(
            "taint_labels count {} exceeds {MAX_DISTILL_TAINT_LABELS}",
            record.taint_labels.len()
        )));
    }
    for label in &record.taint_labels {
        check_clean_nonempty("taint_labels entry", label)?;
        let alnum: String = label
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if alnum.contains("holdout")
            || alnum.contains("tainted")
            || alnum.contains("unscrubbed")
            || alnum.contains("secret")
        {
            return Err(TelemetryError::DistillationRejected(format!(
                "disallowed taint label '{label}'"
            )));
        }
    }
    Ok(())
}

/// Drops invalid records per `specs/proto.md` §4.1 rule 14 and returns `(accepted, dropped)`.
pub fn filter_clean_distillation_records(
    records: &[DistillationRecord],
) -> (Vec<DistillationRecord>, usize) {
    let mut accepted = Vec::with_capacity(records.len());
    let mut dropped = 0usize;
    for record in records {
        if validate_distillation_record(record).is_ok() {
            accepted.push(record.clone());
        } else {
            dropped += 1;
        }
    }
    (accepted, dropped)
}

/// Filters records through [`validate_distillation_record`] and encodes accepted entries as JSONL.
pub fn export_clean_distillation_jsonl(
    records: &[DistillationRecord],
) -> Result<(String, usize), TelemetryError> {
    let (accepted, dropped) = filter_clean_distillation_records(records);
    let mut out = String::new();
    for record in &accepted {
        let line = serde_json::to_string(record)
            .map_err(|e| TelemetryError::Serialization(e.to_string()))?;
        out.push_str(&line);
        out.push('\n');
    }
    Ok((out, dropped))
}
