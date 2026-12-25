//! Bounded pure-Rust raster preview decoder (`PNG`, `JPEG`, `WebP`) for `srx-webview`.
//!
//! Enforces file-size and decoded-RGBA allocation caps before decoding pixel buffers so
//! decompression bombs fail closed out-of-process. Rejects SVG, PDF, GIF, and unknown inputs.

use crate::types::WebviewError;
use image::{ImageFormat, ImageReader, Limits};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

/// Hard maximum compressed image file size (`10 MiB`).
pub const MAX_RASTER_FILE_BYTES: usize = 10 * 1024 * 1024;
/// Hard maximum decoded RGBA8 buffer size (`16 MiB`, e.g. `2048x2048x4`).
pub const MAX_RASTER_RGBA_BYTES: usize = 16 * 1024 * 1024;
/// Maximum allowed image width or height in pixels.
pub const MAX_RASTER_DIM: u32 = 8192;

/// Bounded RGBA8 preview decoded from a `PNG`, `JPEG`, or `WebP` payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RasterPreviewOutput {
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub rgba_pixels: Vec<u8>,
}

fn sniff_allowed_raster_format(bytes: &[u8]) -> Option<(ImageFormat, &'static str)> {
    if bytes.len() >= 8 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
        return Some((ImageFormat::Png, "png"));
    }
    if bytes.len() >= 3 && &bytes[..3] == b"\xFF\xD8\xFF" {
        return Some((ImageFormat::Jpeg, "jpeg"));
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some((ImageFormat::WebP, "webp"));
    }
    None
}

/// Validates magic bytes, header dimensions, and decodes `PNG`/`JPEG`/`WebP` to RGBA8.
pub fn decode_raster_preview(image_bytes: &[u8]) -> Result<RasterPreviewOutput, WebviewError> {
    if image_bytes.is_empty() || image_bytes.len() > MAX_RASTER_FILE_BYTES {
        return Err(WebviewError::ImageRejected(format!(
            "raster byte length must be 1..={MAX_RASTER_FILE_BYTES}"
        )));
    }
    let Some((fmt, fmt_label)) = sniff_allowed_raster_format(image_bytes) else {
        return Err(WebviewError::ImageRejected(
            "unsupported image format (only PNG, JPEG, and WebP are allowed)".to_owned(),
        ));
    };

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_RASTER_DIM);
    limits.max_image_height = Some(MAX_RASTER_DIM);
    limits.max_alloc = Some(MAX_RASTER_RGBA_BYTES as u64);

    let mut dim_reader = ImageReader::with_format(Cursor::new(image_bytes), fmt);
    dim_reader.limits(limits.clone());
    let (width, height) = dim_reader
        .into_dimensions()
        .map_err(|e| WebviewError::ImageRejected(format!("header check failed: {e}")))?;
    if width == 0 || height == 0 || width > MAX_RASTER_DIM || height > MAX_RASTER_DIM {
        return Err(WebviewError::ImageRejected(format!(
            "dimensions {width}x{height} exceed allowed bounds 1..={MAX_RASTER_DIM}"
        )));
    }
    let expected_rgba = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| WebviewError::ImageRejected("RGBA byte size overflow".to_owned()))?;
    if expected_rgba > MAX_RASTER_RGBA_BYTES {
        return Err(WebviewError::ImageRejected(format!(
            "decoded RGBA size {expected_rgba} exceeds cap {MAX_RASTER_RGBA_BYTES}"
        )));
    }

    let mut reader = ImageReader::with_format(Cursor::new(image_bytes), fmt);
    reader.limits(limits);
    let img = reader
        .decode()
        .map_err(|e| WebviewError::ImageRejected(format!("decode failed: {e}")))?;
    let rgba = img.into_rgba8().into_raw();
    if rgba.len() > MAX_RASTER_RGBA_BYTES {
        return Err(WebviewError::ImageRejected(format!(
            "decoded RGBA output {} exceeds cap {MAX_RASTER_RGBA_BYTES}",
            rgba.len()
        )));
    }

    Ok(RasterPreviewOutput {
        format: fmt_label.to_owned(),
        width,
        height,
        rgba_pixels: rgba,
    })
}
