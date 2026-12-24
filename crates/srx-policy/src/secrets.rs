//! Linear-time secret scanner and redactor (`K-INV-12`).

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use zeroize::ZeroizeOnDrop;

/// Opaque 32-byte secret material zeroized on drop and compared in constant time (`ADR-0010`).
#[derive(ZeroizeOnDrop)]
pub struct PolicySecretBytes([u8; 32]);

impl PolicySecretBytes {
    /// Constructs an opaque secret wrapper from 32 raw bytes.
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Compares secret bytes in constant time.
    pub fn ct_eq(&self, other: &[u8; 32]) -> bool {
        bool::from(self.0.ct_eq(other))
    }
}

impl std::fmt::Debug for PolicySecretBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PolicySecretBytes([REDACTED])")
    }
}

/// Result of a secret scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrubStatus {
    Clean,
    SecretFound { match_count: u32 },
}

/// Linear-time secret scanner and redactor contract.
pub trait SecretMatcher: Send + Sync {
    /// Scans `bytes` for known secret prefixes or private key headers.
    fn scan(&self, bytes: &[u8]) -> ScrubStatus;
    /// Replaces detected secret tokens in `input` with `[REDACTED:SRX]`.
    fn redact(&self, input: &str) -> (String, u32);
}

const SECRET_PREFIXES: &[&str] = &[
    "AKIA",
    "ASIA",
    "hf_",
    "srx_gw_",
    "srx_hub_",
    "srx_zen_",
    "srx_go_",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "ghr_",
    "github_pat_",
    "sk-ant-",
    "sk-proj-",
    "sk-",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xoxs-",
    "xoxr-",
    "AIzaSy",
    "glpat-",
    "pypi-AgEI",
    "whsec_",
    "sk_live_",
    "rk_live_",
    "SRX-PQC-SK1:",
    "SRX-PQC-WRAP1:",
    "SRX-RK1-",
    "-----BEGIN ",
];

const REDACTION_TOKEN: &str = "[REDACTED:SRX]";

/// `aho-corasick` DFA implementation of [`SecretMatcher`].
#[derive(Debug)]
pub struct LinearSecretMatcher {
    automaton: AhoCorasick,
}

impl Default for LinearSecretMatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl LinearSecretMatcher {
    /// Builds the linear-time secret matcher from the built-in prefix table.
    pub fn new() -> Self {
        let automaton = AhoCorasickBuilder::new()
            .match_kind(MatchKind::LeftmostFirst)
            .build(SECRET_PREFIXES)
            .unwrap_or_else(|e| panic!("static secret prefix table must compile: {e}"));
        Self { automaton }
    }

    fn scan_raw(&self, bytes: &[u8]) -> ScrubStatus {
        let mut count: u32 = 0;
        let mut cursor = 0usize;
        while cursor < bytes.len() {
            let Some(m) = self.automaton.find(&bytes[cursor..]) else {
                break;
            };
            let abs_start = cursor + m.start();
            let abs_end = cursor + m.end();
            let matched = &bytes[abs_start..abs_end];
            if !has_left_boundary(bytes, abs_start, matched) {
                cursor = abs_start + 1;
                continue;
            }
            count = count.saturating_add(1);
            if matched == b"-----BEGIN " {
                cursor = find_pem_end(bytes, abs_end);
            } else {
                let mut end = abs_end;
                while end < bytes.len() && is_token_byte(bytes[end]) {
                    end += 1;
                }
                cursor = end.max(abs_end);
            }
        }
        if count == 0 {
            ScrubStatus::Clean
        } else {
            ScrubStatus::SecretFound { match_count: count }
        }
    }

    fn redact_raw(&self, input: &str) -> (String, u32) {
        let bytes = input.as_bytes();
        let mut out = String::with_capacity(input.len());
        let mut count: u32 = 0;
        let mut cursor = 0usize;

        while cursor < bytes.len() {
            let Some(m) = self.automaton.find(&bytes[cursor..]) else {
                out.push_str(&input[cursor..]);
                break;
            };
            let abs_start = cursor + m.start();
            let abs_end = cursor + m.end();
            let matched = &bytes[abs_start..abs_end];
            if !has_left_boundary(bytes, abs_start, matched) {
                out.push_str(&input[cursor..abs_start + 1]);
                cursor = abs_start + 1;
                continue;
            }
            out.push_str(&input[cursor..abs_start]);
            out.push_str(REDACTION_TOKEN);
            count = count.saturating_add(1);

            if matched == b"-----BEGIN " {
                cursor = find_pem_end(bytes, abs_end);
            } else {
                let mut end = abs_end;
                while end < bytes.len() && is_token_byte(bytes[end]) {
                    end += 1;
                }
                cursor = end.max(abs_end);
            }
        }

        (out, count)
    }
}

fn has_left_boundary(bytes: &[u8], start: usize, matched: &[u8]) -> bool {
    if start == 0 {
        return true;
    }
    let prev = bytes[start - 1];
    if matched == b"hf_" {
        return !prev.is_ascii_alphanumeric() && prev != b'_';
    }
    match matched.first() {
        Some(first) if first.is_ascii_alphanumeric() => !prev.is_ascii_alphanumeric(),
        _ => true,
    }
}

fn is_token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/' | b'+' | b'=')
}

fn find_pem_end(bytes: &[u8], start: usize) -> usize {
    const MARKER: &[u8] = b"-----END ";
    if let Some(rel) = bytes[start..]
        .windows(MARKER.len())
        .position(|w| w == MARKER)
    {
        let after = start + rel + MARKER.len();
        if let Some(tail) = bytes[after..].windows(5).position(|w| w == b"-----") {
            return after + tail + 5;
        }
    }
    bytes.len()
}

impl SecretMatcher for LinearSecretMatcher {
    fn scan(&self, bytes: &[u8]) -> ScrubStatus {
        let raw = self.scan_raw(bytes);
        if bytes.iter().any(|&b| b >= 0x80)
            && let Ok(text) = std::str::from_utf8(bytes)
            && text.chars().any(crate::is_invisible_format)
        {
            let clean: String = text
                .chars()
                .filter(|c| !crate::is_invisible_format(*c))
                .collect();
            let stripped = self.scan_raw(clean.as_bytes());
            return match (raw, stripped) {
                (
                    ScrubStatus::SecretFound { match_count: a },
                    ScrubStatus::SecretFound { match_count: b },
                ) => ScrubStatus::SecretFound {
                    match_count: a.max(b),
                },
                (ScrubStatus::SecretFound { match_count }, ScrubStatus::Clean)
                | (ScrubStatus::Clean, ScrubStatus::SecretFound { match_count }) => {
                    ScrubStatus::SecretFound { match_count }
                }
                (ScrubStatus::Clean, ScrubStatus::Clean) => ScrubStatus::Clean,
            };
        }
        raw
    }

    fn redact(&self, input: &str) -> (String, u32) {
        if !input.chars().any(crate::is_invisible_format) {
            return self.redact_raw(input);
        }
        let (raw_out, raw_count) = self.redact_raw(input);
        let stripped: String = input
            .chars()
            .filter(|c| !crate::is_invisible_format(*c))
            .collect();
        let (stripped_out, stripped_count) = self.redact_raw(&stripped);
        let raw_out_stripped: String = raw_out
            .chars()
            .filter(|c| !crate::is_invisible_format(*c))
            .collect();
        if stripped_count > raw_count || (stripped_count > 0 && raw_out_stripped != stripped_out) {
            (stripped_out, stripped_count)
        } else {
            (raw_out, raw_count)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_and_redacts_platform_and_hf_prefixes() {
        let matcher = LinearSecretMatcher::new();
        for token in [
            "hf_abc123def456",
            "srx_gw_secret_01",
            "srx_hub_secret_02",
            "srx_zen_secret_03",
            "srx_go_secret_04",
        ] {
            let line = format!("Authorization: Bearer {token}");
            assert_eq!(
                matcher.scan(line.as_bytes()),
                ScrubStatus::SecretFound { match_count: 1 },
                "expected secret match for {token}"
            );
            let (redacted, count) = matcher.redact(&line);
            assert_eq!(count, 1);
            assert!(!redacted.contains(token));
            assert!(redacted.contains(REDACTION_TOKEN));
        }

        for benign in ["my_hf_notes", "cargo_build_flag", "sharbh_gateway_mode"] {
            assert_eq!(matcher.scan(benign.as_bytes()), ScrubStatus::Clean);
        }
    }
}
