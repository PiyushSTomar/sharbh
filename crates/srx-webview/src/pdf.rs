//! Pure-Rust visual PDF preview renderer moved out of `srx-ui` (`FF-095`, zero `mupdf`).

use crate::types::WebviewError;
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, SecretMatcher};

/// Hard cap on PDF payload bytes accepted by `srx-webview` (`32 MiB`).
pub const MAX_PDF_BYTES: usize = 32 * 1024 * 1024;
/// Hard cap on PDF page count rendered or advertised.
pub const MAX_PDF_PAGES: usize = 2_000;
/// Maximum visual surface width or height in pixels.
pub const MAX_PDF_RENDER_DIM: u32 = 1024;
/// Maximum UTF-8 bytes returned in `text_excerpt`.
pub const MAX_PDF_EXCERPT_BYTES: usize = 512;
/// Maximum decompressed bytes permitted per PDF stream (`2 MiB`).
pub const MAX_PDF_STREAM_DECOMPRESSED_BYTES: usize = 2 * 1024 * 1024;
/// Maximum cumulative decompressed bytes permitted across one PDF (`8 MiB`).
pub const MAX_PDF_TOTAL_DECOMPRESSED_BYTES: usize = 8 * 1024 * 1024;
/// Maximum decompression expansion ratio per PDF stream (`20:1`).
pub const MAX_PDF_DECOMPRESSION_RATIO: usize = 20;
/// Maximum chained `/Filter` stages accepted on one stream.
pub const MAX_PDF_FILTER_CHAIN_DEPTH: usize = 4;

/// Forbidden active PDF directives rejected fail-closed.
const FORBIDDEN_PDF_ACTIONS: &[&str] = &[
    "/JavaScript",
    "/JS",
    "/Launch",
    "/OpenAction",
    "/EmbeddedFile",
    "/AA",
    "/RichMedia",
    "/XFA",
    "/GoToR",
    "/GoToE",
    "/AcroForm",
    "/Sound",
    "/Movie",
    "/Rendition",
    "/ResetForm",
    "/Named",
    "/SubmitForm",
    "/ImportData",
    "/URI",
];

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn is_pdf_name_delimiter(b: u8) -> bool {
    b.is_ascii_whitespace()
        || matches!(
            b,
            b'/' | b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'%'
        )
}

fn find_forbidden_pdf_action(text: &str) -> Option<&'static str> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'/' {
            i += 1;
            continue;
        }
        let mut token = String::with_capacity(24);
        token.push('/');
        let mut j = i + 1;
        let mut overflowed = false;
        while j < bytes.len() && !is_pdf_name_delimiter(bytes[j]) {
            let decoded = if bytes[j] == b'#'
                && j + 2 < bytes.len()
                && let (Some(hi), Some(lo)) = (hex_nibble(bytes[j + 1]), hex_nibble(bytes[j + 2]))
            {
                j += 3;
                (hi << 4) | lo
            } else {
                let b = bytes[j];
                j += 1;
                b
            };
            if token.len() < 64 {
                token.push(char::from(decoded));
            } else {
                overflowed = true;
            }
        }
        if !overflowed
            && let Some(&matched) = FORBIDDEN_PDF_ACTIONS.iter().find(|&&f| f == token.as_str())
        {
            return Some(matched);
        }
        i = j;
    }
    None
}

/// Bounded RGBA8 visual representation of one rendered PDF page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfPageVisual {
    pub page_index: usize,
    pub width: u32,
    pub height: u32,
    pub rgba_pixels: Vec<u8>,
    pub text_excerpt: String,
}

/// Metadata and rendered visual page output from [`render_pdf_visual_preview`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfPreviewOutput {
    pub pdf_version: String,
    pub page_count: usize,
    pub title: String,
    pub rendered_page: PdfPageVisual,
}

fn scrub_bounded(raw: &str, max_bytes: usize) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| (!c.is_control() || *c == ' ') && !crate::is_invisible_format(*c))
        .collect();
    let matcher = LinearSecretMatcher::new();
    let (redacted, _) = matcher.redact(&cleaned);
    let trimmed = redacted.trim();
    if trimmed.len() <= max_bytes {
        return trimmed.to_owned();
    }
    let mut end = max_bytes;
    while !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    trimmed[..end].to_owned()
}

fn find_unescaped_close_paren(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut depth = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i = i.saturating_add(2);
                continue;
            }
            b'(' => depth = depth.saturating_add(1),
            b')' => {
                if depth == 0 {
                    return Some(i);
                }
                depth -= 1;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn extract_pdf_title(text: &str) -> String {
    if let Some(pos) = text.find("/Title") {
        let rest = text[pos + 6..].trim_start();
        if let Some(inner) = rest.strip_prefix('(')
            && let Some(end) = find_unescaped_close_paren(inner)
        {
            return scrub_bounded(&inner[..end], 128);
        }
    }
    "Untitled PDF".to_owned()
}

fn count_pdf_pages(text: &str) -> usize {
    let mut count = 0usize;
    let mut cursor = text;
    while let Some(pos) = cursor.find("/Type") {
        let rest = cursor[pos + 5..].trim_start();
        if rest.starts_with("/Page") && !rest.starts_with("/Pages") {
            count = count.saturating_add(1);
        }
        cursor = &cursor[pos + 5..];
    }
    count.max(1)
}

fn extract_text_excerpt(text: &str) -> String {
    let max_raw = MAX_PDF_EXCERPT_BYTES.saturating_mul(2);
    let mut out = String::new();
    let mut cursor = text;
    while let Some(open) = cursor.find('(') {
        let inner = &cursor[open + 1..];
        let Some(close) = find_unescaped_close_paren(inner) else {
            break;
        };
        let chunk = &inner[..close];
        if !chunk.is_empty() && chunk.is_ascii() {
            let remaining = max_raw.saturating_sub(out.len());
            if remaining == 0 {
                break;
            }
            if !out.is_empty() {
                out.push(' ');
            }
            let take = chunk.len().min(max_raw.saturating_sub(out.len()));
            out.push_str(&chunk[..take]);
            if out.len() >= max_raw {
                break;
            }
        }
        cursor = &inner[close + 1..];
    }
    scrub_bounded(&out, MAX_PDF_EXCERPT_BYTES)
}

fn paint_page_canvas(
    width: u32,
    height: u32,
    page_index: usize,
    content_hash: &[u8; 32],
) -> Vec<u8> {
    let total = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    let mut pixels = vec![0xF4u8; total];
    let w = width as usize;
    let h = height as usize;
    let accent = [
        content_hash[page_index % 32].max(32),
        content_hash[(page_index + 7) % 32].max(48),
        content_hash[(page_index + 13) % 32].max(64),
        0xFFu8,
    ];
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            let border = x == 0 || y == 0 || x + 1 == w || y + 1 == h;
            let header = y < (h / 8).max(4) && x > 2 && x + 2 < w;
            let text_rule = y % 8 == 4 && y > h / 6 && y + 6 < h && x > 4 && x + 8 < w;
            let px = if border {
                [0x33, 0x3A, 0x45, 0xFF]
            } else if header {
                accent
            } else if text_rule {
                [0x24, 0x29, 0x2E, 0xFF]
            } else {
                [0xFA, 0xFA, 0xFC, 0xFF]
            };
            pixels[idx..idx + 4].copy_from_slice(&px);
        }
    }
    pixels
}

fn normalize_pdf_name(raw: &[u8]) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    while i < raw.len() {
        let b = if raw[i] == b'#'
            && i + 2 < raw.len()
            && let (Some(hi), Some(lo)) = (hex_nibble(raw[i + 1]), hex_nibble(raw[i + 2]))
        {
            i += 3;
            (hi << 4) | lo
        } else {
            let cur = raw[i];
            i += 1;
            cur
        };
        if out.len() < 64 {
            out.push(char::from(b));
        }
    }
    out
}

fn find_bytes(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    if needle.is_empty() || start >= haystack.len() {
        return None;
    }
    haystack[start..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|rel| start + rel)
}

fn rfind_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

fn decode_ascii_hex(input: &[u8], limit: usize) -> Result<Vec<u8>, WebviewError> {
    let mut out = Vec::new();
    let mut hi: Option<u8> = None;
    for &b in input {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'>' {
            break;
        }
        let nib = hex_nibble(b)
            .ok_or_else(|| WebviewError::PdfRejected("invalid ASCIIHexDecode byte".to_owned()))?;
        if let Some(h) = hi.take() {
            if out.len() >= limit {
                return Err(WebviewError::PdfRejected(
                    "ASCIIHexDecode stream exceeds limit".to_owned(),
                ));
            }
            out.push((h << 4) | nib);
        } else {
            hi = Some(nib);
        }
    }
    if let Some(h) = hi {
        if out.len() >= limit {
            return Err(WebviewError::PdfRejected(
                "ASCIIHexDecode stream exceeds limit".to_owned(),
            ));
        }
        out.push(h << 4);
    }
    Ok(out)
}

fn decode_ascii85(input: &[u8], limit: usize) -> Result<Vec<u8>, WebviewError> {
    let mut out = Vec::new();
    let mut tuple = [0u32; 5];
    let mut count = 0usize;
    let mut i = 0usize;
    while i < input.len() {
        let b = input[i];
        i += 1;
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'~' {
            if i < input.len() && input[i] == b'>' {
                break;
            }
            return Err(WebviewError::PdfRejected(
                "malformed ASCII85Decode terminator".to_owned(),
            ));
        }
        if b == b'z' {
            if count != 0 {
                return Err(WebviewError::PdfRejected(
                    "invalid 'z' inside ASCII85Decode tuple".to_owned(),
                ));
            }
            if out.len().saturating_add(4) > limit {
                return Err(WebviewError::PdfRejected(
                    "ASCII85Decode stream exceeds limit".to_owned(),
                ));
            }
            out.extend_from_slice(&[0u8; 4]);
            continue;
        }
        if !(b'!'..=b'u').contains(&b) {
            return Err(WebviewError::PdfRejected(
                "invalid ASCII85Decode byte".to_owned(),
            ));
        }
        tuple[count] = u32::from(b - b'!');
        count += 1;
        if count == 5 {
            let mut acc: u64 = 0;
            for &d in &tuple {
                acc = acc * 85 + u64::from(d);
            }
            if acc > u64::from(u32::MAX) {
                return Err(WebviewError::PdfRejected(
                    "ASCII85Decode tuple overflow".to_owned(),
                ));
            }
            if out.len().saturating_add(4) > limit {
                return Err(WebviewError::PdfRejected(
                    "ASCII85Decode stream exceeds limit".to_owned(),
                ));
            }
            out.extend_from_slice(&(acc as u32).to_be_bytes());
            count = 0;
        }
    }
    if count == 1 {
        return Err(WebviewError::PdfRejected(
            "truncated ASCII85Decode tuple".to_owned(),
        ));
    }
    if count > 1 {
        for slot in tuple.iter_mut().skip(count) {
            *slot = 84;
        }
        let mut acc: u64 = 0;
        for &d in &tuple {
            acc = acc * 85 + u64::from(d);
        }
        let bytes = (acc.min(u64::from(u32::MAX)) as u32).to_be_bytes();
        let emit = count - 1;
        if out.len().saturating_add(emit) > limit {
            return Err(WebviewError::PdfRejected(
                "ASCII85Decode stream exceeds limit".to_owned(),
            ));
        }
        out.extend_from_slice(&bytes[..emit]);
    }
    Ok(out)
}

fn parse_stream_filters(dict: &[u8]) -> Result<(Vec<String>, bool), WebviewError> {
    let text = String::from_utf8_lossy(dict);
    let mut is_objstm = false;
    let mut filters = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'/' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < bytes.len() && !is_pdf_name_delimiter(bytes[j]) {
            j += 1;
        }
        let name = normalize_pdf_name(&bytes[i + 1..j]);
        if name == "ObjStm" {
            is_objstm = true;
        } else if name == "Filter" {
            let mut k = j;
            while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < bytes.len() && bytes[k] == b'/' {
                let mut m = k + 1;
                while m < bytes.len() && !is_pdf_name_delimiter(bytes[m]) {
                    m += 1;
                }
                filters.push(normalize_pdf_name(&bytes[k + 1..m]));
                j = m;
            } else if k < bytes.len() && bytes[k] == b'[' {
                let mut m = k + 1;
                while m < bytes.len() && bytes[m] != b']' {
                    if bytes[m] == b'/' {
                        let mut n = m + 1;
                        while n < bytes.len() && !is_pdf_name_delimiter(bytes[n]) {
                            n += 1;
                        }
                        filters.push(normalize_pdf_name(&bytes[m + 1..n]));
                        m = n;
                    } else {
                        m += 1;
                    }
                }
                j = m.saturating_add(1);
            }
        }
        i = j;
    }
    if filters.len() > MAX_PDF_FILTER_CHAIN_DEPTH {
        return Err(WebviewError::PdfRejected(format!(
            "PDF filter chain exceeds depth {MAX_PDF_FILTER_CHAIN_DEPTH}"
        )));
    }
    Ok((filters, is_objstm))
}

fn decode_flate_bounded(input: &[u8], limit: usize) -> Result<Vec<u8>, WebviewError> {
    if let Ok(decoded) = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(input, limit) {
        return Ok(decoded);
    }
    miniz_oxide::inflate::decompress_to_vec_with_limit(input, limit).map_err(|e| {
        WebviewError::PdfRejected(format!("FlateDecode failed or exceeded cap: {e:?}"))
    })
}

fn scan_pdf_streams(pdf_bytes: &[u8]) -> Result<(), WebviewError> {
    let mut cursor = 0usize;
    let mut total_decoded = 0usize;
    while let Some(pos) = find_bytes(pdf_bytes, b"stream", cursor) {
        if pos > 0 && !is_pdf_name_delimiter(pdf_bytes[pos - 1]) {
            cursor = pos + 6;
            continue;
        }
        let after = pos + 6;
        let data_start = if pdf_bytes.get(after..after + 2) == Some(b"\r\n") {
            after + 2
        } else if pdf_bytes.get(after) == Some(&b'\n') {
            after + 1
        } else {
            cursor = after;
            continue;
        };
        let Some(end_pos) = find_bytes(pdf_bytes, b"endstream", data_start) else {
            break;
        };
        let mut data_end = end_pos;
        if data_end >= data_start + 2 && &pdf_bytes[data_end - 2..data_end] == b"\r\n" {
            data_end -= 2;
        } else if data_end > data_start && pdf_bytes[data_end - 1] == b'\n' {
            data_end -= 1;
        }
        let dict_slice = match (
            rfind_bytes(&pdf_bytes[..pos], b"<<"),
            rfind_bytes(&pdf_bytes[..pos], b">>"),
        ) {
            (Some(d_start), Some(d_end)) if d_end > d_start => &pdf_bytes[d_start..d_end + 2],
            _ => b"",
        };
        let (filters, is_objstm) = parse_stream_filters(dict_slice)?;
        let raw_stream = &pdf_bytes[data_start..data_end];
        let stream_cap = MAX_PDF_STREAM_DECOMPRESSED_BYTES.min(
            raw_stream
                .len()
                .saturating_mul(MAX_PDF_DECOMPRESSION_RATIO)
                .max(4_096),
        );
        let mut cur = raw_stream.to_vec();
        for filter in &filters {
            cur = match filter.as_str() {
                "FlateDecode" | "Fl" => decode_flate_bounded(&cur, stream_cap)?,
                "ASCIIHexDecode" | "AHx" => decode_ascii_hex(&cur, stream_cap)?,
                "ASCII85Decode" | "A85" => decode_ascii85(&cur, stream_cap)?,
                other => {
                    if is_objstm {
                        return Err(WebviewError::PdfRejected(format!(
                            "unsupported /ObjStm filter /{other}"
                        )));
                    }
                    break;
                }
            };
        }
        if !filters.is_empty() || is_objstm {
            total_decoded = total_decoded.saturating_add(cur.len());
            if total_decoded > MAX_PDF_TOTAL_DECOMPRESSED_BYTES {
                return Err(WebviewError::PdfRejected(format!(
                    "decompressed PDF streams exceed {MAX_PDF_TOTAL_DECOMPRESSED_BYTES} B cap"
                )));
            }
            let decoded_text = String::from_utf8_lossy(&cur);
            if let Some(forbidden) = find_forbidden_pdf_action(&decoded_text) {
                return Err(WebviewError::PdfRejected(format!(
                    "active directive {forbidden} is forbidden inside stream"
                )));
            }
        }
        cursor = end_pos + 9;
    }
    Ok(())
}

/// Validates and renders a deterministic visual preview of a PDF page inside `srx-webview`.
pub fn render_pdf_visual_preview(
    pdf_bytes: &[u8],
    page_index: usize,
    width: u32,
    height: u32,
) -> Result<PdfPreviewOutput, WebviewError> {
    if pdf_bytes.is_empty() || pdf_bytes.len() > MAX_PDF_BYTES {
        return Err(WebviewError::PdfRejected(format!(
            "PDF byte length must be 1..={MAX_PDF_BYTES}"
        )));
    }
    if width == 0 || height == 0 || width > MAX_PDF_RENDER_DIM || height > MAX_PDF_RENDER_DIM {
        return Err(WebviewError::PdfRejected(format!(
            "render dimensions must be 1..={MAX_PDF_RENDER_DIM}"
        )));
    }
    if pdf_bytes.len() < 8 || !pdf_bytes.starts_with(b"%PDF-") {
        return Err(WebviewError::PdfRejected("missing %PDF- header".to_owned()));
    }
    let ver_bytes = &pdf_bytes[5..8];
    let version = std::str::from_utf8(ver_bytes)
        .map_err(|_| WebviewError::PdfRejected("invalid PDF version bytes".to_owned()))?
        .to_owned();
    if (!version.starts_with("1.") && !version.starts_with("2.")) || !ver_bytes[2].is_ascii_digit()
    {
        return Err(WebviewError::PdfRejected(format!(
            "unsupported PDF version: {version}"
        )));
    }
    if let Some(rest_after_ver) = pdf_bytes.get(8)
        && !matches!(rest_after_ver, b'\r' | b'\n' | b' ' | b'\t')
    {
        return Err(WebviewError::PdfRejected(
            "malformed PDF version header".to_owned(),
        ));
    }
    let lossy = String::from_utf8_lossy(pdf_bytes);
    if let Some(forbidden) = find_forbidden_pdf_action(&lossy) {
        return Err(WebviewError::PdfRejected(format!(
            "active directive {forbidden} is forbidden"
        )));
    }
    scan_pdf_streams(pdf_bytes)?;
    let page_count = count_pdf_pages(&lossy);
    if page_count > MAX_PDF_PAGES {
        return Err(WebviewError::PdfRejected(format!(
            "page count {page_count} exceeds cap {MAX_PDF_PAGES}"
        )));
    }
    if page_index >= page_count {
        return Err(WebviewError::PdfRejected(format!(
            "page index {page_index} out of range for {page_count} page(s)"
        )));
    }
    let title = extract_pdf_title(&lossy);
    let text_excerpt = extract_text_excerpt(&lossy);
    let digest = blake3::hash(pdf_bytes);
    let rgba_pixels = paint_page_canvas(width, height, page_index, digest.as_bytes());
    Ok(PdfPreviewOutput {
        pdf_version: version,
        page_count,
        title,
        rendered_page: PdfPageVisual {
            page_index,
            width,
            height,
            rgba_pixels,
            text_excerpt,
        },
    })
}
