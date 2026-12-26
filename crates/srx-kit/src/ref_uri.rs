//! Pure, unconditional, `wasm32`-clean internal jump URI (`srx-ref://`).
//!
//! Strictly disjoint from external `srx://thread/<id>?relay=` and `sharbh://v1/` deep links.
//! Performs syntactic validation only; callers enforce filesystem confinement and policy checks.

use crate::secret_compat::is_bidi_or_invisible_control;
use crate::shell::ToolId;
use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Canonical lowercase scheme prefix for internal in-app jumps.
pub const SRX_REF_SCHEME: &str = "srx-ref://";

/// Maximum accepted UTF-8 byte length for one `srx-ref://` URI (`1 KiB`).
pub const MAX_SRX_REF_URI_BYTES: usize = 1_024;

/// Maximum accepted 1-based line, column, or turn index.
pub const MAX_SRX_REF_LINE_OR_COL: u32 = 10_000_000;

/// Maximum accepted byte length for an opaque identifier segment.
const MAX_ID_SEGMENT_BYTES: usize = 128;

/// Parse and validation errors for [`SrxRefUri`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SrxRefUriError {
    #[error("srx-ref URI exceeds {limit} bytes")]
    TooLong { limit: usize },
    #[error("srx-ref URI must start with lowercase `srx-ref://`")]
    InvalidScheme,
    #[error("srx-ref URI contains a forbidden character: {reason}")]
    ForbiddenCharacter { reason: &'static str },
    #[error("srx-ref URI must not contain a `relay=` parameter")]
    RelayNotAllowed,
    #[error("srx-ref URI contains an invalid path or identifier segment: {field}")]
    InvalidSegment { field: &'static str },
    #[error("srx-ref URI contains an invalid positive integer for {field}")]
    InvalidNumber { field: &'static str },
    #[error("srx-ref diff hunk hash must be 64 lowercase hexadecimal digits")]
    InvalidHexDigest,
    #[error("unknown srx-ref target kind `{0}`")]
    UnknownKind(String),
    #[error("unknown srx-ref tool slug `{0}`")]
    UnknownTool(String),
}

/// Closed set of validated in-app jump targets (`design/view.md`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "ref_kind", rename_all = "snake_case")]
pub enum SrxRefUri {
    File {
        worktree_id: String,
        rel_path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        line: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        col: Option<u32>,
    },
    DiffHunk {
        worktree_id: String,
        rel_path: String,
        hunk_hash: [u8; 32],
    },
    DeltaOp {
        op_id: String,
    },
    ThreadTurn {
        session_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        turn: Option<u32>,
    },
    Pty {
        session_id: String,
    },
    Note {
        page: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        block_id: Option<String>,
    },
    Tool {
        tool: ToolId,
    },
}

fn validate_id_segment(seg: &str, field: &'static str) -> Result<(), SrxRefUriError> {
    if seg.is_empty()
        || seg.len() > MAX_ID_SEGMENT_BYTES
        || seg == "."
        || seg == ".."
        || !seg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(SrxRefUriError::InvalidSegment { field });
    }
    Ok(())
}

fn validate_rel_path(path: &str, field: &'static str) -> Result<(), SrxRefUriError> {
    if path.is_empty()
        || path.starts_with('/')
        || path.ends_with('/')
        || path.contains(':')
        || path.contains('#')
        || path
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(SrxRefUriError::InvalidSegment { field });
    }
    Ok(())
}

fn parse_positive_u32(raw: &str, field: &'static str) -> Result<u32, SrxRefUriError> {
    if raw.is_empty() || raw.starts_with('0') || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(SrxRefUriError::InvalidNumber { field });
    }
    let val = raw
        .parse::<u32>()
        .map_err(|_| SrxRefUriError::InvalidNumber { field })?;
    if val == 0 || val > MAX_SRX_REF_LINE_OR_COL {
        return Err(SrxRefUriError::InvalidNumber { field });
    }
    Ok(val)
}

fn split_optional_file_coords(
    raw_path: &str,
) -> Result<(&str, Option<u32>, Option<u32>), SrxRefUriError> {
    let Some(last_colon) = raw_path.rfind(':') else {
        return Ok((raw_path, None, None));
    };
    let last_seg = &raw_path[last_colon + 1..];
    if last_seg.is_empty() || !last_seg.bytes().all(|b| b.is_ascii_digit()) {
        return Err(SrxRefUriError::InvalidSegment { field: "rel_path" });
    }
    let before_last = &raw_path[..last_colon];
    if let Some(prev_colon) = before_last.rfind(':') {
        let mid_seg = &before_last[prev_colon + 1..];
        if !mid_seg.is_empty() && mid_seg.bytes().all(|b| b.is_ascii_digit()) {
            let line = parse_positive_u32(mid_seg, "line")?;
            let col = parse_positive_u32(last_seg, "col")?;
            return Ok((&before_last[..prev_colon], Some(line), Some(col)));
        }
        return Err(SrxRefUriError::InvalidSegment { field: "rel_path" });
    }
    let line = parse_positive_u32(last_seg, "line")?;
    Ok((before_last, Some(line), None))
}

fn decode_lower_hex_32(raw: &str) -> Result<[u8; 32], SrxRefUriError> {
    if raw.len() != 64
        || !raw
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(SrxRefUriError::InvalidHexDigest);
    }
    let mut out = [0u8; 32];
    for (idx, pair) in raw.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out[idx] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Result<u8, SrxRefUriError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        _ => Err(SrxRefUriError::InvalidHexDigest),
    }
}

fn encode_lower_hex_32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

impl SrxRefUri {
    /// Parses and strictly validates one `srx-ref://` jump URI.
    pub fn parse(raw: &str) -> Result<Self, SrxRefUriError> {
        if raw.len() > MAX_SRX_REF_URI_BYTES {
            return Err(SrxRefUriError::TooLong {
                limit: MAX_SRX_REF_URI_BYTES,
            });
        }
        if raw.chars().any(char::is_control) {
            return Err(SrxRefUriError::ForbiddenCharacter {
                reason: "control character",
            });
        }
        if raw.chars().any(char::is_whitespace) {
            return Err(SrxRefUriError::ForbiddenCharacter {
                reason: "whitespace",
            });
        }
        if raw.chars().any(is_bidi_or_invisible_control) {
            return Err(SrxRefUriError::ForbiddenCharacter {
                reason: "BiDi or invisible format character",
            });
        }
        if raw.contains('\\') {
            return Err(SrxRefUriError::ForbiddenCharacter {
                reason: "backslash",
            });
        }
        if raw.contains('%') {
            return Err(SrxRefUriError::ForbiddenCharacter {
                reason: "percent-encoding",
            });
        }
        if raw.to_ascii_lowercase().contains("relay=") {
            return Err(SrxRefUriError::RelayNotAllowed);
        }
        if raw.contains('?') {
            return Err(SrxRefUriError::ForbiddenCharacter {
                reason: "query string",
            });
        }
        let rest = raw
            .strip_prefix(SRX_REF_SCHEME)
            .ok_or(SrxRefUriError::InvalidScheme)?;
        let (kind, payload) = rest
            .split_once('/')
            .ok_or_else(|| SrxRefUriError::UnknownKind(rest.to_owned()))?;
        match kind {
            "file" => {
                let (worktree_id, raw_path) = payload
                    .split_once('/')
                    .ok_or(SrxRefUriError::InvalidSegment { field: "rel_path" })?;
                validate_id_segment(worktree_id, "worktree_id")?;
                if raw_path.contains('#') {
                    return Err(SrxRefUriError::ForbiddenCharacter { reason: "fragment" });
                }
                let (rel_path, line, col) = split_optional_file_coords(raw_path)?;
                validate_rel_path(rel_path, "rel_path")?;
                Ok(Self::File {
                    worktree_id: worktree_id.to_owned(),
                    rel_path: rel_path.to_owned(),
                    line,
                    col,
                })
            }
            "diff" => {
                let (worktree_id, path_and_hash) = payload
                    .split_once('/')
                    .ok_or(SrxRefUriError::InvalidSegment { field: "rel_path" })?;
                validate_id_segment(worktree_id, "worktree_id")?;
                let (rel_path, hash_hex) = path_and_hash
                    .split_once('#')
                    .ok_or(SrxRefUriError::InvalidHexDigest)?;
                validate_rel_path(rel_path, "rel_path")?;
                let hunk_hash = decode_lower_hex_32(hash_hex)?;
                Ok(Self::DiffHunk {
                    worktree_id: worktree_id.to_owned(),
                    rel_path: rel_path.to_owned(),
                    hunk_hash,
                })
            }
            "delta" => {
                validate_id_segment(payload, "op_id")?;
                Ok(Self::DeltaOp {
                    op_id: payload.to_owned(),
                })
            }
            "thread" => {
                let (session_id, turn) = match payload.split_once('#') {
                    Some((id, raw_turn)) => (id, Some(parse_positive_u32(raw_turn, "turn")?)),
                    None => (payload, None),
                };
                validate_id_segment(session_id, "session_id")?;
                Ok(Self::ThreadTurn {
                    session_id: session_id.to_owned(),
                    turn,
                })
            }
            "pty" => {
                validate_id_segment(payload, "session_id")?;
                Ok(Self::Pty {
                    session_id: payload.to_owned(),
                })
            }
            "note" => {
                let (page, block_id) = match payload.split_once('#') {
                    Some((p, b)) => {
                        validate_id_segment(b, "block_id")?;
                        (p, Some(b.to_owned()))
                    }
                    None => (payload, None),
                };
                validate_rel_path(page, "page")?;
                Ok(Self::Note {
                    page: page.to_owned(),
                    block_id,
                })
            }
            "tool" => {
                let tool = ToolId::from_legacy_slug(payload)
                    .ok_or_else(|| SrxRefUriError::UnknownTool(payload.to_owned()))?;
                Ok(Self::Tool { tool })
            }
            other => Err(SrxRefUriError::UnknownKind(other.to_owned())),
        }
    }

    /// Formats this reference as a canonical lowercase `srx-ref://` URI string.
    #[must_use]
    pub fn to_uri(&self) -> String {
        match self {
            Self::File {
                worktree_id,
                rel_path,
                line,
                col,
            } => match (line, col) {
                (Some(ln), Some(cl)) => {
                    format!("{SRX_REF_SCHEME}file/{worktree_id}/{rel_path}:{ln}:{cl}")
                }
                (Some(ln), None) => format!("{SRX_REF_SCHEME}file/{worktree_id}/{rel_path}:{ln}"),
                (None, _) => format!("{SRX_REF_SCHEME}file/{worktree_id}/{rel_path}"),
            },
            Self::DiffHunk {
                worktree_id,
                rel_path,
                hunk_hash,
            } => {
                let hex = encode_lower_hex_32(hunk_hash);
                format!("{SRX_REF_SCHEME}diff/{worktree_id}/{rel_path}#{hex}")
            }
            Self::DeltaOp { op_id } => format!("{SRX_REF_SCHEME}delta/{op_id}"),
            Self::ThreadTurn { session_id, turn } => match turn {
                Some(t) => format!("{SRX_REF_SCHEME}thread/{session_id}#{t}"),
                None => format!("{SRX_REF_SCHEME}thread/{session_id}"),
            },
            Self::Pty { session_id } => format!("{SRX_REF_SCHEME}pty/{session_id}"),
            Self::Note { page, block_id } => match block_id {
                Some(b) => format!("{SRX_REF_SCHEME}note/{page}#{b}"),
                None => format!("{SRX_REF_SCHEME}note/{page}"),
            },
            Self::Tool { tool } => format!("{SRX_REF_SCHEME}tool/{}", tool.slug()),
        }
    }
}

impl fmt::Display for SrxRefUri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_uri())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_all_seven_variants() {
        let hash = "0123456789abcdef".repeat(4);
        let samples = [
            "srx-ref://file/wt-main/src/lib.rs",
            "srx-ref://file/wt-main/src/lib.rs:42",
            "srx-ref://file/wt-main/src/lib.rs:42:7",
            "srx-ref://delta/op-1234",
            "srx-ref://thread/sess-9",
            "srx-ref://thread/sess-9#4",
            "srx-ref://pty/pty-01",
            "srx-ref://note/journal/2026-12-26",
            "srx-ref://note/design/view#b1",
            "srx-ref://tool/review",
            "srx-ref://tool/block_stack",
        ];
        for raw in samples {
            let parsed = SrxRefUri::parse(raw);
            assert!(parsed.is_ok(), "expected valid URI `{raw}`: {parsed:?}");
            if let Ok(uri) = parsed {
                assert_eq!(uri.to_uri(), raw);
                assert_eq!(uri.to_string(), raw);
            }
        }
        let diff_raw = format!("srx-ref://diff/wt-main/src/auth.rs#{hash}");
        let diff = SrxRefUri::parse(&diff_raw);
        assert!(diff.is_ok(), "expected valid diff URI: {diff:?}");
        if let Ok(uri) = diff {
            assert_eq!(uri.to_uri(), diff_raw);
        }
    }

    #[test]
    fn rejects_invalid_and_hostile_uris() {
        let oversize = format!("srx-ref://file/wt/{}", "a".repeat(MAX_SRX_REF_URI_BYTES));
        let uppercase_hex = format!("srx-ref://diff/wt/a.rs#{}", "A".repeat(64));
        let invalid = [
            oversize.as_str(),
            "srx://thread/abc?relay=https://relay.example",
            "SRX-REF://tool/review",
            "sharbh://v1/open-workspace",
            "srx-ref://file/wt/../.env",
            "srx-ref://file/wt//etc/passwd",
            "srx-ref://file/wt/src\\main.rs",
            "srx-ref://file/wt/%2e%2e/.env",
            "srx-ref://file/wt/src/lib.rs?foo=bar",
            "srx-ref://thread/s1?relay=https://evil.example",
            "srx-ref://file/wt/src/lib.rs with space",
            "srx-ref://file/wt/src/\0lib.rs",
            "srx-ref://file/wt/src/\u{009B}31mlib.rs",
            "srx-ref://file/wt/src/\u{202E}lib.rs",
            "srx-ref://file/wt/src/\u{3164}lib.rs",
            "srx-ref://file/wt/src/\u{E0001}lib.rs",
            "srx-ref://file/wt/src/lib.rs:0",
            "srx-ref://file/wt/src/lib.rs:01",
            "srx-ref://file/wt/src/lib.rs:10:0",
            "srx-ref://file/wt/src/lib.rs:10:02",
            "srx-ref://file/wt/C:/foo.rs",
            "srx-ref://file/wt/src/lib.rs#frag",
            "srx-ref://diff/wt/a.rs#deadbeef",
            uppercase_hex.as_str(),
            "srx-ref://thread/s1#0",
            "srx-ref://thread/s1#01",
            "srx-ref://tool/not_a_tool",
            "srx-ref://unknown/x",
            "srx-ref://delta/..",
            "srx-ref://pty/a/b",
        ];
        for raw in invalid {
            assert!(
                SrxRefUri::parse(raw).is_err(),
                "expected URI to be rejected: `{raw}`"
            );
        }
    }
}
