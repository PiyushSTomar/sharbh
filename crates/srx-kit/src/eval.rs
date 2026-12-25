#![forbid(unsafe_code)]

//! Fail-closed `wasm32`-clean view model for `J13` Structured Output and Eval Gates.

use crate::airgap::sanitize_lane_b_display;

/// Maximum retained eval case rows in [`EvalGateView`].
pub const MAX_EVAL_CASES: usize = 64;

/// Maximum UTF-8 byte length for any sanitized eval label or detail string.
pub const MAX_EVAL_LABEL_BYTES: usize = 160;

/// Fail-closed gate status for structured-output decoding and evaluation checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EvalGateStatus {
    #[default]
    Pending,
    Decoding,
    Passed,
    Blocked,
}

impl EvalGateStatus {
    /// Returns the uppercase status label rendered across surfaces.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Decoding => "DECODING",
            Self::Passed => "PASSED",
            Self::Blocked => "BLOCKED",
        }
    }
}

/// Sanitized summary of one deterministic eval case result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalCaseSummary {
    pub id: String,
    pub schema_name: String,
    pub passed: bool,
    pub detail: String,
}

/// Shared observer view model for `J13` Structured Output and Eval Gates across all surfaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalGateView {
    pub grammar_id: String,
    pub schema_digest_hex: String,
    pub status: EvalGateStatus,
    pub prompt_tokens: u32,
    pub passed_cases: u32,
    pub failed_cases: u32,
    pub cases: Vec<EvalCaseSummary>,
}

impl Default for EvalGateView {
    fn default() -> Self {
        Self {
            grammar_id: "sharbh.structured-output/v1".to_owned(),
            schema_digest_hex: "00000000".to_owned(),
            status: EvalGateStatus::Pending,
            prompt_tokens: 0,
            passed_cases: 0,
            failed_cases: 0,
            cases: Vec::new(),
        }
    }
}

impl EvalGateView {
    /// Creates a pending fail-closed eval gate view with sanitized metadata.
    pub fn new(grammar_id: &str, schema_digest_hex: &str, prompt_tokens: u32) -> Self {
        Self {
            grammar_id: sanitize_bounded(grammar_id),
            schema_digest_hex: sanitize_bounded(schema_digest_hex),
            status: EvalGateStatus::Pending,
            prompt_tokens,
            passed_cases: 0,
            failed_cases: 0,
            cases: Vec::new(),
        }
    }

    /// Records one sanitized eval case and recomputes fail-closed status.
    pub fn record_case(&mut self, id: &str, schema_name: &str, passed: bool, detail: &str) {
        if passed {
            self.passed_cases = self.passed_cases.saturating_add(1);
        } else {
            self.failed_cases = self.failed_cases.saturating_add(1);
        }
        if self.cases.len() < MAX_EVAL_CASES {
            self.cases.push(EvalCaseSummary {
                id: sanitize_bounded(id),
                schema_name: sanitize_bounded(schema_name),
                passed,
                detail: sanitize_bounded(detail),
            });
        }
        self.status = if self.failed_cases > 0 {
            EvalGateStatus::Blocked
        } else if self.passed_cases > 0 {
            EvalGateStatus::Passed
        } else {
            EvalGateStatus::Pending
        };
    }

    /// Returns `true` only when at least one case passed and zero cases failed.
    pub const fn can_promote(&self) -> bool {
        matches!(self.status, EvalGateStatus::Passed)
            && self.passed_cases > 0
            && self.failed_cases == 0
    }

    /// Formats the compact cross-surface status badge (`EVAL:<STATUS> (pass/total)`).
    pub fn summary_badge(&self) -> String {
        let total = self.passed_cases.saturating_add(self.failed_cases);
        format!(
            "EVAL:{} ({}/{})",
            self.status.label(),
            self.passed_cases,
            total
        )
    }
}

fn sanitize_bounded(raw: &str) -> String {
    let clean = sanitize_lane_b_display(raw);
    if clean.len() <= MAX_EVAL_LABEL_BYTES {
        return clean;
    }
    let mut end = MAX_EVAL_LABEL_BYTES;
    while end > 0 && !clean.is_char_boundary(end) {
        end -= 1;
    }
    clean[..end].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_blocked_states_fail_closed() {
        let mut view = EvalGateView::default();
        assert_eq!(view.status, EvalGateStatus::Pending);
        assert!(!view.can_promote());
        assert_eq!(view.summary_badge(), "EVAL:PENDING (0/0)");

        view.record_case("c1", "OutputV1", true, "valid json");
        assert_eq!(view.status, EvalGateStatus::Passed);
        assert!(view.can_promote());
        assert_eq!(view.summary_badge(), "EVAL:PASSED (1/1)");

        view.record_case("c2", "OutputV1", false, "missing field");
        assert_eq!(view.status, EvalGateStatus::Blocked);
        assert!(!view.can_promote());
        assert_eq!(view.summary_badge(), "EVAL:BLOCKED (1/2)");
    }

    #[test]
    fn sanitizes_ansi_bidi_and_caps_cases() {
        let mut view = EvalGateView::new("gram\x1b[31m-1\x1b[0m\u{202E}", "abcd", 128);
        assert!(!view.grammar_id.contains('\x1b'));
        assert!(!view.grammar_id.contains('\u{202E}'));

        let long_detail = "x".repeat(MAX_EVAL_LABEL_BYTES + 40);
        for i in 0..(MAX_EVAL_CASES + 10) {
            view.record_case(&format!("case-{i}"), "Schema", true, &long_detail);
        }
        assert_eq!(view.cases.len(), MAX_EVAL_CASES);
        assert_eq!(view.passed_cases, (MAX_EVAL_CASES + 10) as u32);
        assert!(view.cases[0].detail.len() <= MAX_EVAL_LABEL_BYTES);
    }
}
