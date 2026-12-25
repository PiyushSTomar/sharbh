//! Capability-grant `srx-media://` byte-range stream protocol (`FF-052`).
//!
//! Enforces scoped per-file HMAC-SHA256 capability tokens, expiry, safe relative
//! paths, constant-time MAC comparison, and bounded HTTP `Range` slicing.

use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::path::{Component, Path};
use thiserror::Error;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

/// Maximum bytes served in a single `srx-media://` range response (`4 MiB`).
pub const MAX_MEDIA_CHUNK_BYTES: usize = 4 * 1024 * 1024;
/// Maximum addressable file size for a `srx-media://` grant (`512 MiB`).
pub const MAX_MEDIA_FILE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_MEDIA_PATH_BYTES: usize = 1_024;
const MAX_MIME_TYPE_BYTES: usize = 128;

/// Scoped per-file capability grant for `srx-media://<token_id>/<rel_path>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaCapabilityToken {
    pub token_id: String,
    pub canonical_rel_path: String,
    pub mime_type: String,
    pub file_len: u64,
    pub expires_at_ns: u64,
    pub mac: [u8; 32],
}

/// Inclusive byte range verified against file length and chunk caps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaByteRange {
    pub start: u64,
    pub end_inclusive: u64,
}

/// Validated response slice returned by [`MediaStreamRegistry::serve_slice`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaRangeResponse {
    pub canonical_rel_path: String,
    pub mime_type: String,
    pub range: MediaByteRange,
    pub total_len: u64,
    pub content_range_header: String,
    pub bytes: Vec<u8>,
}

/// Errors returned by [`MediaStreamRegistry`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum MediaStreamError {
    #[error("unsafe or absolute media path: {path}")]
    UnsafePath { path: String },
    #[error("invalid srx-media:// URI")]
    InvalidUri,
    #[error("invalid media MIME type")]
    InvalidMimeType,
    #[error("capability token scope mismatch")]
    ScopeMismatch,
    #[error("capability token MAC verification failed")]
    InvalidMac,
    #[error("capability token expired")]
    Expired,
    #[error("media file length exceeds {MAX_MEDIA_FILE_BYTES} bytes")]
    FileTooLarge,
    #[error("invalid byte range header: {header}")]
    InvalidRange { header: String },
    #[error("requested range exceeds chunk cap ({MAX_MEDIA_CHUNK_BYTES} bytes)")]
    ChunkTooLarge,
    #[error("unsafe SVG payload rejected")]
    UnsafeSvg,
}

/// Issues and verifies scoped `srx-media://` capability tokens without filesystem traversal.
#[derive(Clone)]
pub struct MediaStreamRegistry {
    signing_key: [u8; 32],
    next_id: u64,
}

impl std::fmt::Debug for MediaStreamRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MediaStreamRegistry")
            .field("signing_key", &"[REDACTED]")
            .field("next_id", &self.next_id)
            .finish()
    }
}

impl Drop for MediaStreamRegistry {
    fn drop(&mut self) {
        self.signing_key.fill(0);
        std::hint::black_box(&self.signing_key);
    }
}

impl MediaStreamRegistry {
    /// Creates a new registry bound to a secret 32-byte signing key.
    pub fn new(signing_key: [u8; 32]) -> Self {
        Self {
            signing_key,
            next_id: 1,
        }
    }

    /// Issues a scoped capability token pinned to one safe relative file path.
    pub fn issue_token(
        &mut self,
        rel_path: &str,
        mime_type: &str,
        file_len: u64,
        expires_at_ns: u64,
    ) -> Result<MediaCapabilityToken, MediaStreamError> {
        if self.signing_key == [0u8; 32] {
            return Err(MediaStreamError::InvalidMac);
        }
        validate_safe_rel_path(rel_path)?;
        validate_mime_type(mime_type)?;
        if file_len > MAX_MEDIA_FILE_BYTES {
            return Err(MediaStreamError::FileTooLarge);
        }
        let next = self
            .next_id
            .checked_add(1)
            .ok_or(MediaStreamError::ScopeMismatch)?;
        let token_id = format!("m{}", self.next_id);
        self.next_id = next;
        let mac = compute_token_mac(
            &self.signing_key,
            &token_id,
            rel_path,
            mime_type,
            file_len,
            expires_at_ns,
        );
        Ok(MediaCapabilityToken {
            token_id,
            canonical_rel_path: rel_path.to_owned(),
            mime_type: mime_type.to_owned(),
            file_len,
            expires_at_ns,
            mac,
        })
    }

    /// Verifies URI, token scope, constant-time MAC, expiry, and bounded HTTP `Range`.
    pub fn serve_slice(
        &self,
        uri: &str,
        token: &MediaCapabilityToken,
        range_header: &str,
        now_ns: u64,
        file_bytes: &[u8],
    ) -> Result<MediaRangeResponse, MediaStreamError> {
        if self.signing_key == [0u8; 32] {
            return Err(MediaStreamError::InvalidMac);
        }
        let Some(rest) = uri.strip_prefix("srx-media://") else {
            return Err(MediaStreamError::InvalidUri);
        };
        let Some((uri_token_id, uri_path)) = rest.split_once('/') else {
            return Err(MediaStreamError::InvalidUri);
        };
        if uri_token_id.is_empty() || uri_token_id.chars().any(char::is_control) {
            return Err(MediaStreamError::InvalidUri);
        }
        validate_safe_rel_path(uri_path)?;
        validate_mime_type(&token.mime_type)?;
        if token.file_len > MAX_MEDIA_FILE_BYTES {
            return Err(MediaStreamError::FileTooLarge);
        }
        if uri_token_id != token.token_id || uri_path != token.canonical_rel_path {
            return Err(MediaStreamError::ScopeMismatch);
        }
        if now_ns >= token.expires_at_ns {
            return Err(MediaStreamError::Expired);
        }
        let expected_mac = compute_token_mac(
            &self.signing_key,
            &token.token_id,
            &token.canonical_rel_path,
            &token.mime_type,
            token.file_len,
            token.expires_at_ns,
        );
        if !ct_eq_32(&expected_mac, &token.mac) {
            return Err(MediaStreamError::InvalidMac);
        }
        if (file_bytes.len() as u64) != token.file_len {
            return Err(MediaStreamError::ScopeMismatch);
        }

        let total_len = token.file_len;
        let range = parse_range_header(range_header, total_len)?;
        let len = range
            .end_inclusive
            .saturating_sub(range.start)
            .saturating_add(1);
        if len > MAX_MEDIA_CHUNK_BYTES as u64 {
            return Err(MediaStreamError::ChunkTooLarge);
        }
        let start = usize::try_from(range.start).map_err(|_| MediaStreamError::InvalidRange {
            header: range_header.to_owned(),
        })?;
        let end_u64 =
            range
                .end_inclusive
                .checked_add(1)
                .ok_or_else(|| MediaStreamError::InvalidRange {
                    header: range_header.to_owned(),
                })?;
        let end = usize::try_from(end_u64).map_err(|_| MediaStreamError::InvalidRange {
            header: range_header.to_owned(),
        })?;
        let bytes = file_bytes
            .get(start..end)
            .ok_or_else(|| MediaStreamError::InvalidRange {
                header: range_header.to_owned(),
            })?
            .to_vec();
        let content_range_header =
            format!("bytes {}-{}/{total_len}", range.start, range.end_inclusive);
        Ok(MediaRangeResponse {
            canonical_rel_path: token.canonical_rel_path.clone(),
            mime_type: token.mime_type.clone(),
            range,
            total_len,
            content_range_header,
            bytes,
        })
    }

    /// Streams one bounded HTTP `Range` from disk using `O_NOFOLLOW` and `pread` (`<= 4 MiB` in RAM).
    pub fn serve_file_range(
        &self,
        uri: &str,
        token: &MediaCapabilityToken,
        range_header: &str,
        now_ns: u64,
        root_dir: &Path,
    ) -> Result<MediaRangeResponse, MediaStreamError> {
        self.verify_token_for_uri(uri, token, now_ns)?;
        let range = parse_range_header(range_header, token.file_len)?;
        let len_u64 = range
            .end_inclusive
            .saturating_sub(range.start)
            .saturating_add(1);
        if len_u64 > MAX_MEDIA_CHUNK_BYTES as u64 {
            return Err(MediaStreamError::ChunkTooLarge);
        }
        let len = usize::try_from(len_u64).map_err(|_| MediaStreamError::InvalidRange {
            header: range_header.to_owned(),
        })?;
        let rel = Path::new(&token.canonical_rel_path);
        let mut cursor = root_dir.to_path_buf();
        for comp in rel.components() {
            match comp {
                Component::Normal(seg) => {
                    cursor.push(seg);
                    let meta = fs::symlink_metadata(&cursor).map_err(|_| {
                        MediaStreamError::UnsafePath {
                            path: token.canonical_rel_path.clone(),
                        }
                    })?;
                    if meta.file_type().is_symlink() {
                        return Err(MediaStreamError::UnsafePath {
                            path: token.canonical_rel_path.clone(),
                        });
                    }
                }
                _ => {
                    return Err(MediaStreamError::UnsafePath {
                        path: token.canonical_rel_path.clone(),
                    });
                }
            }
        }
        let mut opts = OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(UNIX_O_NOFOLLOW);
        }
        let file = opts
            .open(&cursor)
            .map_err(|_| MediaStreamError::UnsafePath {
                path: token.canonical_rel_path.clone(),
            })?;
        let open_meta = file.metadata().map_err(|_| MediaStreamError::UnsafePath {
            path: token.canonical_rel_path.clone(),
        })?;
        if !open_meta.file_type().is_file() || open_meta.len() != token.file_len {
            return Err(MediaStreamError::ScopeMismatch);
        }
        let mut bytes = vec![0u8; len];
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.read_exact_at(&mut bytes, range.start).map_err(|_| {
                MediaStreamError::InvalidRange {
                    header: range_header.to_owned(),
                }
            })?;
        }
        #[cfg(not(unix))]
        {
            use std::io::{Read, Seek, SeekFrom};
            let mut file = file;
            file.seek(SeekFrom::Start(range.start)).map_err(|_| {
                MediaStreamError::InvalidRange {
                    header: range_header.to_owned(),
                }
            })?;
            file.read_exact(&mut bytes)
                .map_err(|_| MediaStreamError::InvalidRange {
                    header: range_header.to_owned(),
                })?;
        }
        let content_range_header = format!(
            "bytes {}-{}/{}",
            range.start, range.end_inclusive, token.file_len
        );
        Ok(MediaRangeResponse {
            canonical_rel_path: token.canonical_rel_path.clone(),
            mime_type: token.mime_type.clone(),
            range,
            total_len: token.file_len,
            content_range_header,
            bytes,
        })
    }

    fn verify_token_for_uri(
        &self,
        uri: &str,
        token: &MediaCapabilityToken,
        now_ns: u64,
    ) -> Result<(), MediaStreamError> {
        if self.signing_key == [0u8; 32] {
            return Err(MediaStreamError::InvalidMac);
        }
        let Some(rest) = uri.strip_prefix("srx-media://") else {
            return Err(MediaStreamError::InvalidUri);
        };
        let Some((uri_token_id, uri_path)) = rest.split_once('/') else {
            return Err(MediaStreamError::InvalidUri);
        };
        if uri_token_id.is_empty() || uri_token_id.chars().any(char::is_control) {
            return Err(MediaStreamError::InvalidUri);
        }
        validate_safe_rel_path(uri_path)?;
        validate_mime_type(&token.mime_type)?;
        if token.file_len > MAX_MEDIA_FILE_BYTES {
            return Err(MediaStreamError::FileTooLarge);
        }
        if uri_token_id != token.token_id || uri_path != token.canonical_rel_path {
            return Err(MediaStreamError::ScopeMismatch);
        }
        if now_ns >= token.expires_at_ns {
            return Err(MediaStreamError::Expired);
        }
        let expected_mac = compute_token_mac(
            &self.signing_key,
            &token.token_id,
            &token.canonical_rel_path,
            &token.mime_type,
            token.file_len,
            token.expires_at_ns,
        );
        if !ct_eq_32(&expected_mac, &token.mac) {
            return Err(MediaStreamError::InvalidMac);
        }
        Ok(())
    }
}

/// Validates and returns an SVG payload with active scripting and external URIs rejected.
pub fn sanitize_svg_strict(raw_svg: &str) -> Result<String, MediaStreamError> {
    let trimmed = raw_svg.trim();
    if trimmed.is_empty() {
        return Err(MediaStreamError::UnsafeSvg);
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.contains("<svg") {
        return Err(MediaStreamError::UnsafeSvg);
    }
    const FORBIDDEN_MARKERS: &[&str] = &[
        "<script",
        "<foreignobject",
        "javascript:",
        "vbscript:",
        "onload=",
        "onerror=",
        "onclick=",
        "onmouseover=",
        "onfocus=",
        "onanimationstart=",
    ];
    if FORBIDDEN_MARKERS.iter().any(|m| lower.contains(m)) {
        return Err(MediaStreamError::UnsafeSvg);
    }
    if (lower.contains("href=") || lower.contains("xlink:href="))
        && (lower.contains("http://") || lower.contains("https://"))
    {
        return Err(MediaStreamError::UnsafeSvg);
    }
    Ok(trimmed.to_owned())
}

/// Parses a single `bytes=start-end` HTTP Range header bounded by `file_len`.
pub fn parse_range_header(header: &str, file_len: u64) -> Result<MediaByteRange, MediaStreamError> {
    if file_len == 0 {
        return Err(MediaStreamError::InvalidRange {
            header: header.to_owned(),
        });
    }
    let Some(spec) = header.trim().strip_prefix("bytes=") else {
        return Err(MediaStreamError::InvalidRange {
            header: header.to_owned(),
        });
    };
    if spec.contains(',') {
        return Err(MediaStreamError::InvalidRange {
            header: header.to_owned(),
        });
    }
    let Some((start_s, end_s)) = spec.split_once('-') else {
        return Err(MediaStreamError::InvalidRange {
            header: header.to_owned(),
        });
    };
    if start_s.starts_with('+') || end_s.starts_with('+') {
        return Err(MediaStreamError::InvalidRange {
            header: header.to_owned(),
        });
    }
    let (start, end_inclusive) = if start_s.is_empty() && !end_s.is_empty() {
        let suffix = end_s
            .parse::<u64>()
            .map_err(|_| MediaStreamError::InvalidRange {
                header: header.to_owned(),
            })?;
        if suffix == 0 {
            return Err(MediaStreamError::InvalidRange {
                header: header.to_owned(),
            });
        }
        let s = file_len.saturating_sub(suffix);
        (s, file_len - 1)
    } else {
        let s = start_s
            .parse::<u64>()
            .map_err(|_| MediaStreamError::InvalidRange {
                header: header.to_owned(),
            })?;
        let e = if end_s.is_empty() {
            file_len - 1
        } else {
            end_s
                .parse::<u64>()
                .map_err(|_| MediaStreamError::InvalidRange {
                    header: header.to_owned(),
                })?
                .min(file_len - 1)
        };
        (s, e)
    };
    if start >= file_len || start > end_inclusive {
        return Err(MediaStreamError::InvalidRange {
            header: header.to_owned(),
        });
    }
    Ok(MediaByteRange {
        start,
        end_inclusive,
    })
}

fn validate_mime_type(mime: &str) -> Result<(), MediaStreamError> {
    if mime.is_empty()
        || mime.len() > MAX_MIME_TYPE_BYTES
        || !mime.is_ascii()
        || mime.contains(';')
        || mime.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(MediaStreamError::InvalidMimeType);
    }
    let Some((kind, sub)) = mime.split_once('/') else {
        return Err(MediaStreamError::InvalidMimeType);
    };
    if kind.is_empty() || sub.is_empty() || sub.contains('/') {
        return Err(MediaStreamError::InvalidMimeType);
    }
    let valid_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.');
    if !kind.chars().all(valid_char) || !sub.chars().all(valid_char) {
        return Err(MediaStreamError::InvalidMimeType);
    }
    Ok(())
}

fn validate_safe_rel_path(path: &str) -> Result<(), MediaStreamError> {
    if path.is_empty()
        || path.len() > MAX_MEDIA_PATH_BYTES
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains('\0')
        || path.contains(':')
        || path.contains('?')
        || path.contains('#')
        || path
            .chars()
            .any(|c| c.is_control() || crate::workspace::is_bidi_override(c))
        || path
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(MediaStreamError::UnsafePath {
            path: path.to_owned(),
        });
    }
    Ok(())
}

fn compute_token_mac(
    key: &[u8; 32],
    token_id: &str,
    rel_path: &str,
    mime_type: &str,
    file_len: u64,
    expires_at_ns: u64,
) -> [u8; 32] {
    // RFC 2104 HMAC-SHA256 using workspace sha2 (zero extra crate dependencies).
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5Cu8; 64];
    for i in 0..32 {
        ipad[i] ^= key[i];
        opad[i] ^= key[i];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(b"srx.media.cap.v1\0");
    for field in [token_id, rel_path, mime_type] {
        inner.update((field.len() as u64).to_le_bytes());
        inner.update(field.as_bytes());
    }
    inner.update(file_len.to_le_bytes());
    inner.update(expires_at_ns.to_le_bytes());
    let inner_digest = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_digest);
    let digest = outer.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    std::hint::black_box(diff) == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn serve_file_range_uses_pread_rejects_symlinks_drift_and_oversized_chunk() {
        let dir = std::env::temp_dir().join(format!("srx-media-pread-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let sub = dir.join("assets");
        fs::create_dir_all(&sub).unwrap_or_else(|e| panic!("mkdir: {e}"));
        let file_path = sub.join("clip.bin");
        let mut f = fs::File::create(&file_path).unwrap_or_else(|e| panic!("create: {e}"));
        let data = b"0123456789abcdef";
        f.write_all(data).unwrap_or_else(|e| panic!("write: {e}"));
        drop(f);

        let mut reg = MediaStreamRegistry::new([0x33u8; 32]);
        let tok = reg
            .issue_token(
                "assets/clip.bin",
                "application/octet-stream",
                data.len() as u64,
                1_000,
            )
            .unwrap_or_else(|e| panic!("issue: {e}"));
        let uri = format!("srx-media://{}/{}", tok.token_id, tok.canonical_rel_path);
        let resp = reg
            .serve_file_range(&uri, &tok, "bytes=4-9", 500, &dir)
            .unwrap_or_else(|e| panic!("serve_file_range: {e}"));
        assert_eq!(resp.bytes, b"456789");
        assert_eq!(resp.content_range_header, "bytes 4-9/16");

        // File length drift fails closed.
        let tok_bad_len = reg
            .issue_token("assets/clip.bin", "application/octet-stream", 99, 1_000)
            .unwrap_or_else(|e| panic!("issue drift: {e}"));
        let uri_drift = format!(
            "srx-media://{}/{}",
            tok_bad_len.token_id, tok_bad_len.canonical_rel_path
        );
        assert_eq!(
            reg.serve_file_range(&uri_drift, &tok_bad_len, "bytes=0-3", 500, &dir),
            Err(MediaStreamError::ScopeMismatch)
        );

        #[cfg(unix)]
        {
            let link_path = sub.join("link.bin");
            std::os::unix::fs::symlink(&file_path, &link_path)
                .unwrap_or_else(|e| panic!("symlink: {e}"));
            let tok_link = reg
                .issue_token(
                    "assets/link.bin",
                    "application/octet-stream",
                    data.len() as u64,
                    1_000,
                )
                .unwrap_or_else(|e| panic!("issue link: {e}"));
            let uri_link = format!(
                "srx-media://{}/{}",
                tok_link.token_id, tok_link.canonical_rel_path
            );
            assert!(matches!(
                reg.serve_file_range(&uri_link, &tok_link, "bytes=0-3", 500, &dir),
                Err(MediaStreamError::UnsafePath { .. })
            ));
        }

        // > 4 MiB chunk cap fails closed.
        let big = (MAX_MEDIA_CHUNK_BYTES as u64) + 1024;
        let tok_big = reg
            .issue_token("assets/clip.bin", "application/octet-stream", big, 1_000)
            .unwrap_or_else(|e| panic!("issue big: {e}"));
        let uri_big = format!(
            "srx-media://{}/{}",
            tok_big.token_id, tok_big.canonical_rel_path
        );
        assert_eq!(
            reg.serve_file_range(
                &uri_big,
                &tok_big,
                &format!("bytes=0-{MAX_MEDIA_CHUNK_BYTES}"),
                500,
                &dir
            ),
            Err(MediaStreamError::ChunkTooLarge)
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sanitize_svg_strict_accepts_clean_and_rejects_active_or_external() {
        let clean = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/></svg>"#;
        assert!(sanitize_svg_strict(clean).is_ok());
        assert_eq!(
            sanitize_svg_strict("<svg><script>alert(1)</script></svg>"),
            Err(MediaStreamError::UnsafeSvg)
        );
        assert_eq!(
            sanitize_svg_strict("<svg><foreignObject/></svg>"),
            Err(MediaStreamError::UnsafeSvg)
        );
        assert_eq!(
            sanitize_svg_strict(r#"<svg onload="alert(1)"></svg>"#),
            Err(MediaStreamError::UnsafeSvg)
        );
        assert_eq!(
            sanitize_svg_strict(r#"<svg><image href="https://evil.example/x.png"/></svg>"#),
            Err(MediaStreamError::UnsafeSvg)
        );
    }
}
