//! Pure-Rust scrubbed SARIF `2.1.0` diagnostic log builder (`FF-115`).

use crate::error::TelemetryError;
use crate::scrub::scrub_text_value;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// SARIF severity levels mapped to standard result `level` strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SarifSeverity {
    Error,
    Warning,
    Note,
}

impl SarifSeverity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Note => "note",
        }
    }
}

/// Maximum number of findings accepted in one SARIF `2.1.0` document.
pub const MAX_SARIF_FINDINGS: usize = 4_096;
/// Maximum UTF-8 byte length retained for one scrubbed SARIF finding message.
pub const MAX_SARIF_MESSAGE_BYTES: usize = 16_384;

/// Single diagnostic finding formatted into SARIF `2.1.0`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SarifFinding {
    pub rule_id: String,
    pub message: String,
    pub relative_path: String,
    pub start_line: u32,
    pub start_column: u32,
    pub severity: SarifSeverity,
}

fn is_windows_reserved_stem(seg: &str) -> bool {
    let trimmed = seg.trim_end_matches(['.', ' ']);
    let stem = trimmed.split('.').next().unwrap_or(trimmed);
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "CONIN$"
            | "CONOUT$"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn truncate_utf8_bytes(input: &str, max_bytes: usize) -> String {
    if input.len() <= max_bytes {
        return input.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    input[..end].to_owned()
}

fn validate_sarif_rel_path(path: &str) -> Result<String, TelemetryError> {
    if path.trim().is_empty()
        || path != path.trim()
        || path.len() > 1_024
        || path
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
        || path.contains([':', '?', '#'])
        || path.starts_with('/')
        || path.starts_with('\\')
    {
        return Err(TelemetryError::InvalidPath(format!(
            "SARIF path must be trimmed, workspace-relative, and free of control, invisible, or URI delimiter chars: {path}"
        )));
    }
    let normalized = path.replace('\\', "/");
    if normalized.split('/').any(|seg| {
        seg.is_empty()
            || seg == "."
            || seg == ".."
            || seg.ends_with('.')
            || is_windows_reserved_stem(seg)
    }) {
        return Err(TelemetryError::InvalidPath(format!(
            "SARIF path must not contain empty, '.', '..', trailing-dot, or reserved segments: {path}"
        )));
    }
    Ok(normalized)
}

/// Builds a secret-scrubbed SARIF `2.1.0` JSON log from `findings`.
pub fn build_sarif_log(
    tool_name: &str,
    findings: &[SarifFinding],
) -> Result<Value, TelemetryError> {
    if tool_name.trim().is_empty()
        || tool_name != tool_name.trim()
        || tool_name.len() > 128
        || tool_name
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(TelemetryError::InvalidConfig(
            "SARIF tool_name must be 1..=128 trimmed, non-control, non-invisible bytes".to_owned(),
        ));
    }
    if findings.len() > MAX_SARIF_FINDINGS {
        return Err(TelemetryError::InvalidConfig(format!(
            "SARIF finding count {} exceeds {MAX_SARIF_FINDINGS}",
            findings.len()
        )));
    }
    let mut results = Vec::with_capacity(findings.len());
    for f in findings {
        let uri = validate_sarif_rel_path(&f.relative_path)?;
        let (rule_id_raw, _) = scrub_text_value(&f.rule_id);
        let rule_id = rule_id_raw.trim().to_owned();
        if rule_id.is_empty() || rule_id.len() > 128 {
            return Err(TelemetryError::InvalidConfig(
                "SARIF rule_id must be 1..=128 bytes after scrubbing".to_owned(),
            ));
        }
        let (message_raw, _) = scrub_text_value(&f.message);
        let message = truncate_utf8_bytes(&message_raw, MAX_SARIF_MESSAGE_BYTES);
        let start_line = f.start_line.max(1);
        let start_column = f.start_column.max(1);
        results.push(json!({
            "ruleId": rule_id,
            "level": f.severity.as_str(),
            "message": { "text": message },
            "locations": [{
                "physicalLocation": {
                    "artifactLocation": { "uri": uri },
                    "region": {
                        "startLine": start_line,
                        "startColumn": start_column
                    }
                }
            }]
        }));
    }
    let (clean_tool, _) = scrub_text_value(tool_name);
    Ok(json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": clean_tool,
                    "version": env!("CARGO_PKG_VERSION")
                }
            },
            "results": results
        }]
    }))
}
