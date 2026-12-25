//! Build-time parser, SPDX validator, OKLCH WCAG/CVD clamper, Zone-0 anti-camouflage
//! verifier, and compact `.rodata` Rust emitter for `brand/community/*.toml`.

use crate::check::Violation;
use crate::glossary::{parse_quoted_string, strip_toml_comment};
use crate::sha256::sha256_manifest_files_hex;
use crate::tokens::{
    BrandTokens, Rgb8, blend_srgb, clamp_chroma_to_srgb, contrast_ratio, delta_e_ok, parse_hex_rgb,
    quantize_ansi256, relative_luminance, rgb8_to_oklch,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

pub const ALLOWED_COMMUNITY_SPDX: &[&str] = &[
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unlicense",
    "CC0-1.0",
];

pub const FORBIDDEN_COMMUNITY_IDS: &[&str] = &[
    "zenburn",
    "modus",
    "modus-operandi",
    "modus-vivendi",
    "dracula-pro",
    "monokai-pro",
    "cursor",
    "cursor-dark",
    "cursor-light",
    "vercel",
    "opencode",
    "material",
    "material-theme",
];

pub const COMMUNITY_TABLE_BYTE_BUDGET: usize = 8_192;
pub const MIN_TEXT_CONTRAST: f64 = 4.5;
pub const MIN_UI_CONTRAST: f64 = 3.0;
pub const MIN_ZONE0_HALO_CONTRAST: f64 = 3.0;
pub const MIN_ZONE0_DELTA_E_OK: f64 = 0.08;
pub const YELLOW_MUD_HUE_MIN: f64 = 80.0;
pub const YELLOW_MUD_HUE_MAX: f64 = 115.0;
pub const YELLOW_MUD_LIGHTNESS_FLOOR: f64 = 0.62;
pub const YELLOW_MUD_MAX_WARM_SHIFT_DEG: f64 = 15.0;

/// Canonical hoisted CVD semantic overlay (dark = index 0, light = index 1), matching
/// `brand/themes/*.toml` `[cvd_overlay.*]` tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CvdOverlaySpec {
    pub status_pass: Rgb8,
    pub status_warn: Rgb8,
    pub status_fail: Rgb8,
    pub status_info: Rgb8,
    pub diff_add_fg: Rgb8,
    pub diff_del_fg: Rgb8,
    pub diff_change_fg: Rgb8,
    pub diff_add_gutter: Rgb8,
    pub diff_del_gutter: Rgb8,
    pub diff_change_gutter: Rgb8,
    pub diff_add_bg: Rgb8,
}

pub const CVD_OVERLAY_DARK: CvdOverlaySpec = CvdOverlaySpec {
    status_pass: Rgb8 {
        r: 0x38,
        g: 0xBD,
        b: 0xF8,
    },
    status_warn: Rgb8 {
        r: 0xFD,
        g: 0xE6,
        b: 0x8A,
    },
    status_fail: Rgb8 {
        r: 0xF8,
        g: 0x71,
        b: 0x71,
    },
    status_info: Rgb8 {
        r: 0xC4,
        g: 0xB5,
        b: 0xFD,
    },
    diff_add_fg: Rgb8 {
        r: 0x38,
        g: 0xBD,
        b: 0xF8,
    },
    diff_del_fg: Rgb8 {
        r: 0xF8,
        g: 0x71,
        b: 0x71,
    },
    diff_change_fg: Rgb8 {
        r: 0xFD,
        g: 0xE6,
        b: 0x8A,
    },
    diff_add_gutter: Rgb8 {
        r: 0x38,
        g: 0xBD,
        b: 0xF8,
    },
    diff_del_gutter: Rgb8 {
        r: 0xF8,
        g: 0x71,
        b: 0x71,
    },
    diff_change_gutter: Rgb8 {
        r: 0xFD,
        g: 0xE6,
        b: 0x8A,
    },
    diff_add_bg: Rgb8 {
        r: 0x0C,
        g: 0x4A,
        b: 0x6E,
    },
};

pub const CVD_OVERLAY_LIGHT: CvdOverlaySpec = CvdOverlaySpec {
    status_pass: Rgb8 {
        r: 0x07,
        g: 0x59,
        b: 0x85,
    },
    status_warn: Rgb8 {
        r: 0x78,
        g: 0x35,
        b: 0x0F,
    },
    status_fail: Rgb8 {
        r: 0x99,
        g: 0x1B,
        b: 0x1B,
    },
    status_info: Rgb8 {
        r: 0x5B,
        g: 0x21,
        b: 0xB6,
    },
    diff_add_fg: Rgb8 {
        r: 0x0C,
        g: 0x4A,
        b: 0x6E,
    },
    diff_del_fg: Rgb8 {
        r: 0x7F,
        g: 0x1D,
        b: 0x1D,
    },
    diff_change_fg: Rgb8 {
        r: 0x45,
        g: 0x1A,
        b: 0x03,
    },
    diff_add_gutter: Rgb8 {
        r: 0x07,
        g: 0x59,
        b: 0x85,
    },
    diff_del_gutter: Rgb8 {
        r: 0x99,
        g: 0x1B,
        b: 0x1B,
    },
    diff_change_gutter: Rgb8 {
        r: 0x78,
        g: 0x35,
        b: 0x0F,
    },
    diff_add_bg: Rgb8 {
        r: 0xE0,
        g: 0xF2,
        b: 0xFE,
    },
};

const REQUIRED_COLOR_KEYS: &[&str] = &[
    "bg_canvas",
    "bg_recessed",
    "bg_elevated",
    "bg_overlay",
    "bg_hover",
    "bg_selection",
    "fg_primary",
    "fg_secondary",
    "fg_muted",
    "border_subtle",
    "border_default",
    "focus_ring",
    "accent_primary",
    "accent_on_primary",
    "status_pass",
    "status_warn",
    "status_fail",
    "status_info",
    "syn_keyword",
    "syn_function",
    "syn_type",
    "syn_string",
    "syn_number",
    "syn_constant",
    "syn_comment",
    "syn_operator",
    "syn_macro",
    "syn_tag",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityError {
    pub file: String,
    pub line: usize,
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityFamilyMeta {
    pub family: String,
    pub display_name: String,
    pub spdx: String,
    pub upstream: String,
    pub attribution: String,
    pub default_dark: Option<String>,
    pub default_light: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityThemeResolved {
    pub slug: String,
    pub display_name: String,
    pub family: String,
    pub spdx: String,
    pub upstream: String,
    pub attribution: String,
    pub source_file: String,
    pub is_dark: bool,
    pub counterpart: String,
    pub raw_bg_canvas: Rgb8,
    pub colors: BTreeMap<String, Rgb8>,
    pub cvd_status_pass: Rgb8,
    pub cvd_status_warn: Rgb8,
    pub cvd_status_fail: Rgb8,
    pub cvd_status_info: Rgb8,
    pub cvd_diff_add_fg: Rgb8,
    pub cvd_diff_del_fg: Rgb8,
    pub cvd_diff_change_fg: Rgb8,
    pub cvd_diff_add_bg: Rgb8,
    pub ansi256_indices: [u8; 16],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityCatalog {
    pub schema_sha256: String,
    pub families: Vec<CommunityFamilyMeta>,
    pub themes: Vec<CommunityThemeResolved>,
    pub table_bytes: usize,
}

#[derive(Debug, Clone, Copy)]
struct CapsuleHalo {
    outer_halo: Rgb8,
}

fn default_capsule_halos(tokens: Option<&BrandTokens>) -> (CapsuleHalo, CapsuleHalo) {
    let lookup = |variant: &str, fallback: Rgb8| -> CapsuleHalo {
        let color = tokens
            .and_then(|t| t.safety_capsules.get(variant))
            .and_then(|c| c.colors.get("outer_halo"))
            .map(|c| c.rgb)
            .unwrap_or(fallback);
        CapsuleHalo { outer_halo: color }
    };
    (
        lookup(
            "dark",
            Rgb8 {
                r: 0xFF,
                g: 0xFF,
                b: 0xFF,
            },
        ),
        lookup(
            "light",
            Rgb8 {
                r: 0x0F,
                g: 0x17,
                b: 0x2A,
            },
        ),
    )
}

fn search_oklch_lightness(
    l0: f64,
    c0: f64,
    h: f64,
    bg: Rgb8,
    min_ratio: f64,
    go_darker: bool,
) -> Option<(Rgb8, f64)> {
    if go_darker {
        if contrast_ratio(clamp_chroma_to_srgb(0.0, c0, h), bg) < min_ratio {
            return None;
        }
        let mut lo = 0.0_f64;
        let mut hi = l0;
        for _ in 0..32 {
            let mid = (lo + hi) * 0.5;
            if contrast_ratio(clamp_chroma_to_srgb(mid, c0, h), bg) >= min_ratio {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some((clamp_chroma_to_srgb(lo, c0, h), lo))
    } else {
        if contrast_ratio(clamp_chroma_to_srgb(1.0, c0, h), bg) < min_ratio {
            return None;
        }
        let mut lo = l0;
        let mut hi = 1.0_f64;
        for _ in 0..32 {
            let mid = (lo + hi) * 0.5;
            if contrast_ratio(clamp_chroma_to_srgb(mid, c0, h), bg) >= min_ratio {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        Some((clamp_chroma_to_srgb(hi, c0, h), hi))
    }
}

/// Hue-preserving OKLCH lightness-only WCAG clamper with zero-distortion fast path
/// and Yellow-on-Light Mud Guard (`H0 in [80, 115]` deg, max `15` deg warm shift).
pub fn clamp_fg_to_wcag(seed: Rgb8, bg: Rgb8, min_ratio: f64, is_light_bg: bool) -> Rgb8 {
    if contrast_ratio(seed, bg) >= min_ratio {
        return seed;
    }
    let [l0, c0, h0] = rgb8_to_oklch(seed);
    let mut h = h0;
    if is_light_bg && (YELLOW_MUD_HUE_MIN..=YELLOW_MUD_HUE_MAX).contains(&h0) && c0 >= 0.04 {
        let shift = match search_oklch_lightness(l0, c0, h0, bg, min_ratio, true) {
            Some((rgb, l_cand)) if l_cand >= YELLOW_MUD_LIGHTNESS_FLOOR => return rgb,
            Some((_, l_cand)) => ((YELLOW_MUD_LIGHTNESS_FLOOR - l_cand) / 0.25
                * YELLOW_MUD_MAX_WARM_SHIFT_DEG)
                .clamp(0.0, YELLOW_MUD_MAX_WARM_SHIFT_DEG),
            None => YELLOW_MUD_MAX_WARM_SHIFT_DEG,
        };
        h = (h0 - shift).max(h0 - YELLOW_MUD_MAX_WARM_SHIFT_DEG);
    }

    if let Some((rgb, _)) = search_oklch_lightness(l0, c0, h, bg, min_ratio, is_light_bg) {
        return rgb;
    }
    if let Some((rgb, _)) = search_oklch_lightness(l0, c0, h, bg, min_ratio, !is_light_bg) {
        return rgb;
    }
    if is_light_bg {
        Rgb8 { r: 0, g: 0, b: 0 }
    } else {
        Rgb8 {
            r: 255,
            g: 255,
            b: 255,
        }
    }
}

/// Clamps foreground color so it satisfies `min_ratio` against every background in `bgs`.
fn clamp_fg_over_all(seed: Rgb8, bgs: &[Rgb8], min_ratio: f64, is_light_bg: bool) -> Rgb8 {
    let mut cur = seed;
    for _ in 0..3 {
        let mut all_ok = true;
        for &bg in bgs {
            if contrast_ratio(cur, bg) < min_ratio {
                cur = clamp_fg_to_wcag(cur, bg, min_ratio, is_light_bg);
                all_ok = false;
            }
        }
        if all_ok {
            break;
        }
    }
    cur
}

fn split_kv(line: &str) -> Option<(&str, &str)> {
    let idx = line.find('=')?;
    Some((line[..idx].trim(), line[idx + 1..].trim()))
}

struct ParsedCommunityTheme {
    slug: String,
    line: usize,
    is_dark: bool,
    display_name: String,
    counterpart: String,
    colors: BTreeMap<String, Rgb8>,
}

#[derive(Clone)]
struct RawCommunityEntry {
    meta: CommunityFamilyMeta,
    rel_file: String,
    line: usize,
    is_dark: bool,
    display_name: String,
    counterpart: String,
    colors: BTreeMap<String, Rgb8>,
}

fn parse_community_file(
    rel_file: &str,
    content: &str,
    errors: &mut Vec<CommunityError>,
) -> Option<(CommunityFamilyMeta, Vec<ParsedCommunityTheme>)> {
    let mut section = String::new();
    let mut meta_kv: BTreeMap<String, (String, usize)> = BTreeMap::new();
    let mut theme_str: BTreeMap<String, BTreeMap<String, (String, usize)>> = BTreeMap::new();
    let mut theme_lines: BTreeMap<String, usize> = BTreeMap::new();

    for (idx, raw_line) in content.lines().enumerate() {
        let line_no = idx + 1;
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let hdr = line[1..line.len() - 1].trim();
            if hdr == "meta" {
                section = hdr.to_owned();
            } else if let Some(slug) = hdr.strip_prefix("themes.") {
                if slug.is_empty() || slug.contains('.') {
                    errors.push(CommunityError {
                        file: rel_file.to_owned(),
                        line: line_no,
                        code: "COMMUNITY_TOML",
                        message: format!("invalid theme section header '[{hdr}]'"),
                    });
                    section.clear();
                } else {
                    theme_lines.entry(slug.to_owned()).or_insert(line_no);
                    theme_str.entry(slug.to_owned()).or_default();
                    section = hdr.to_owned();
                }
            } else {
                errors.push(CommunityError {
                    file: rel_file.to_owned(),
                    line: line_no,
                    code: "COMMUNITY_TOML",
                    message: format!("unexpected section '[{hdr}]'"),
                });
                section.clear();
            }
            continue;
        }
        let Some((key, val_raw)) = split_kv(line) else {
            errors.push(CommunityError {
                file: rel_file.to_owned(),
                line: line_no,
                code: "COMMUNITY_TOML",
                message: "expected key = value assignment".to_owned(),
            });
            continue;
        };
        let val = match parse_quoted_string(val_raw, line_no) {
            Ok(v) => v,
            Err(e) => {
                errors.push(CommunityError {
                    file: rel_file.to_owned(),
                    line: line_no,
                    code: "COMMUNITY_TOML",
                    message: e,
                });
                continue;
            }
        };
        if section == "meta" {
            meta_kv.insert(key.to_owned(), (val, line_no));
        } else if let Some(slug) = section.strip_prefix("themes.") {
            theme_str
                .entry(slug.to_owned())
                .or_default()
                .insert(key.to_owned(), (val, line_no));
        } else {
            errors.push(CommunityError {
                file: rel_file.to_owned(),
                line: line_no,
                code: "COMMUNITY_TOML",
                message: format!("key '{key}' appears outside [meta] or [themes.<slug>]"),
            });
        }
    }

    let req_meta = |k: &str, errs: &mut Vec<CommunityError>| -> Option<String> {
        match meta_kv.get(k) {
            Some((v, _)) if !v.trim().is_empty() => Some(v.clone()),
            _ => {
                errs.push(CommunityError {
                    file: rel_file.to_owned(),
                    line: 1,
                    code: "COMMUNITY_META",
                    message: format!("missing required [meta].{k}"),
                });
                None
            }
        }
    };

    let family = req_meta("family", errors)?;
    let display_name = req_meta("display_name", errors)?;
    let spdx = req_meta("spdx", errors)?;
    let upstream = req_meta("upstream", errors)?;
    let attribution = req_meta("attribution", errors)?;

    if !ALLOWED_COMMUNITY_SPDX.contains(&spdx.as_str()) {
        let line = meta_kv.get("spdx").map(|(_, l)| *l).unwrap_or(1);
        errors.push(CommunityError {
            file: rel_file.to_owned(),
            line,
            code: "COMMUNITY_LICENSE",
            message: format!("SPDX '{spdx}' is not in the workspace allowlist"),
        });
        return None;
    }

    if FORBIDDEN_COMMUNITY_IDS.contains(&family.as_str()) {
        errors.push(CommunityError {
            file: rel_file.to_owned(),
            line: 1,
            code: "COMMUNITY_EXCLUDED",
            message: format!("family '{family}' is explicitly excluded"),
        });
        return None;
    }

    let default_dark = meta_kv.get("default_dark").map(|(v, _)| v.clone());
    let default_light = meta_kv.get("default_light").map(|(v, _)| v.clone());

    let mut themes_out = Vec::new();
    for (slug, kvs) in theme_str {
        let t_line = theme_lines.get(&slug).copied().unwrap_or(1);
        if FORBIDDEN_COMMUNITY_IDS.contains(&slug.as_str()) {
            errors.push(CommunityError {
                file: rel_file.to_owned(),
                line: t_line,
                code: "COMMUNITY_EXCLUDED",
                message: format!("theme '{slug}' is explicitly excluded"),
            });
            continue;
        }
        let Some((t_name, _)) = kvs.get("display_name") else {
            errors.push(CommunityError {
                file: rel_file.to_owned(),
                line: t_line,
                code: "COMMUNITY_SCHEMA",
                message: format!("theme '{slug}' missing display_name"),
            });
            continue;
        };
        let Some((pol_str, pol_line)) = kvs.get("polarity") else {
            errors.push(CommunityError {
                file: rel_file.to_owned(),
                line: t_line,
                code: "COMMUNITY_SCHEMA",
                message: format!("theme '{slug}' missing polarity"),
            });
            continue;
        };
        let is_dark = match pol_str.as_str() {
            "dark" => true,
            "light" => false,
            other => {
                errors.push(CommunityError {
                    file: rel_file.to_owned(),
                    line: *pol_line,
                    code: "COMMUNITY_SCHEMA",
                    message: format!(
                        "theme '{slug}' polarity must be 'dark' or 'light', got '{other}'"
                    ),
                });
                continue;
            }
        };
        let Some((counterpart, _)) = kvs.get("counterpart") else {
            errors.push(CommunityError {
                file: rel_file.to_owned(),
                line: t_line,
                code: "COMMUNITY_SCHEMA",
                message: format!("theme '{slug}' missing counterpart"),
            });
            continue;
        };

        let mut colors = BTreeMap::new();
        let mut missing_or_bad = false;
        for &ck in REQUIRED_COLOR_KEYS {
            match kvs.get(ck) {
                Some((hex, l)) => match parse_hex_rgb(hex) {
                    Some(rgb) => {
                        colors.insert(ck.to_owned(), rgb);
                    }
                    None => {
                        errors.push(CommunityError {
                            file: rel_file.to_owned(),
                            line: *l,
                            code: "COMMUNITY_HEX",
                            message: format!("invalid #RRGGBB hex '{hex}' for {slug}.{ck}"),
                        });
                        missing_or_bad = true;
                    }
                },
                None => {
                    errors.push(CommunityError {
                        file: rel_file.to_owned(),
                        line: t_line,
                        code: "COMMUNITY_SCHEMA",
                        message: format!("theme '{slug}' missing color key '{ck}'"),
                    });
                    missing_or_bad = true;
                }
            }
        }
        if missing_or_bad {
            continue;
        }
        themes_out.push(ParsedCommunityTheme {
            slug,
            line: t_line,
            is_dark,
            display_name: t_name.clone(),
            counterpart: counterpart.clone(),
            colors,
        });
    }

    Some((
        CommunityFamilyMeta {
            family,
            display_name,
            spdx,
            upstream,
            attribution,
            default_dark,
            default_light,
        },
        themes_out,
    ))
}

fn color_or_black(map: &BTreeMap<String, Rgb8>, key: &str) -> Rgb8 {
    map.get(key).copied().unwrap_or(Rgb8 { r: 0, g: 0, b: 0 })
}

/// Scans, validates, clamps, and verifies all `brand/community/*.toml` files.
/// Returns `Ok(None)` when `brand/community/` does not exist or contains no `.toml` files.
pub fn load_community_catalog(
    root: &Path,
    brand_tokens: Option<&BrandTokens>,
) -> io::Result<Option<Result<CommunityCatalog, Vec<CommunityError>>>> {
    let dir = root.join("brand/community");
    match fs::symlink_metadata(&dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
        Ok(m) if m.file_type().is_symlink() || !m.file_type().is_dir() => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "brand/community must be a real non-symlink directory",
            ));
        }
        Ok(_) => {}
    }

    let mut files = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if entry.file_type()?.is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "symlink forbidden in brand/community: {}",
                    entry.path().display()
                ),
            ));
        }
        let path = entry.path();
        if entry.file_type()?.is_file() && path.extension().and_then(|e| e.to_str()) == Some("toml")
        {
            files.push(path);
        }
    }
    if files.is_empty() {
        return Ok(None);
    }
    files.sort();

    let mut errors = Vec::new();
    let mut sha_inputs: Vec<(String, String)> = Vec::new();
    let mut families: Vec<CommunityFamilyMeta> = Vec::new();
    let mut raw_themes: BTreeMap<String, RawCommunityEntry> = BTreeMap::new();
    let mut seen_families = BTreeSet::new();

    for path in files {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.toml");
        let rel_file = format!("brand/community/{file_name}");
        let stem = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if stem.is_empty()
            || !stem
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            errors.push(CommunityError {
                file: rel_file.clone(),
                line: 1,
                code: "COMMUNITY_FILENAME",
                message: format!("filename '{file_name}' must be single-word lowercase ASCII"),
            });
        }

        let content = crate::read_regular_utf8_capped(&path, crate::MAX_DOC_FILE_BYTES)?;
        sha_inputs.push((rel_file.clone(), content.clone()));

        let Some((meta, parsed_themes)) = parse_community_file(&rel_file, &content, &mut errors)
        else {
            continue;
        };
        if !seen_families.insert(meta.family.clone()) {
            errors.push(CommunityError {
                file: rel_file.clone(),
                line: 1,
                code: "COMMUNITY_DUPLICATE",
                message: format!("duplicate family '{}'", meta.family),
            });
            continue;
        }
        families.push(meta.clone());
        for theme in parsed_themes {
            if raw_themes.contains_key(&theme.slug) {
                errors.push(CommunityError {
                    file: rel_file.clone(),
                    line: theme.line,
                    code: "COMMUNITY_DUPLICATE",
                    message: format!("duplicate theme slug '{}'", theme.slug),
                });
                continue;
            }
            raw_themes.insert(
                theme.slug,
                RawCommunityEntry {
                    meta: meta.clone(),
                    rel_file: rel_file.clone(),
                    line: theme.line,
                    is_dark: theme.is_dark,
                    display_name: theme.display_name,
                    counterpart: theme.counterpart,
                    colors: theme.colors,
                },
            );
        }
    }

    let (dark_capsule, light_capsule) = default_capsule_halos(brand_tokens);
    let mut resolved = Vec::new();

    for (slug, entry) in raw_themes.clone() {
        let RawCommunityEntry {
            meta,
            rel_file,
            line: t_line,
            is_dark,
            display_name,
            counterpart,
            mut colors,
        } = entry;
        if !raw_themes.contains_key(&counterpart) {
            errors.push(CommunityError {
                file: rel_file.clone(),
                line: t_line,
                code: "COMMUNITY_COUNTERPART",
                message: format!("theme '{slug}' counterpart '{counterpart}' does not exist"),
            });
            continue;
        }

        let bg_canvas = color_or_black(&colors, "bg_canvas");
        let raw_bg_canvas = bg_canvas;
        let is_light_bg = !is_dark;

        // Zone-0 Safety Capsule anti-camouflage verification (against locked bg_canvas).
        let capsule = if is_dark { dark_capsule } else { light_capsule };
        let halo_ratio = contrast_ratio(capsule.outer_halo, bg_canvas);
        let halo_de = delta_e_ok(capsule.outer_halo, bg_canvas);
        if halo_ratio < MIN_ZONE0_HALO_CONTRAST || halo_de < MIN_ZONE0_DELTA_E_OK {
            errors.push(CommunityError {
                file: rel_file.clone(),
                line: t_line,
                code: "COMMUNITY_ZONE0",
                message: format!(
                    "theme '{slug}' failed Zone-0 outer_halo anti-camouflage (ratio={halo_ratio:.2}, delta_e_ok={halo_de:.3})"
                ),
            });
            continue;
        }

        // Clamp text, syntax, and status colors >= 4.5:1 against locked bg_canvas (and tinted diff bgs for status_*).
        let text_keys = [
            "fg_primary",
            "fg_secondary",
            "fg_muted",
            "syn_keyword",
            "syn_function",
            "syn_type",
            "syn_string",
            "syn_number",
            "syn_constant",
            "syn_comment",
            "syn_operator",
            "syn_macro",
            "syn_tag",
        ];
        for k in text_keys {
            let seed = color_or_black(&colors, k);
            let clamped = clamp_fg_to_wcag(seed, bg_canvas, MIN_TEXT_CONTRAST, is_light_bg);
            colors.insert(k.to_owned(), clamped);
        }

        for k in ["status_pass", "status_warn", "status_fail", "status_info"] {
            let seed = color_or_black(&colors, k);
            let alpha = 0.16;
            let tinted = blend_srgb(seed, alpha, bg_canvas);
            let clamped =
                clamp_fg_over_all(seed, &[bg_canvas, tinted], MIN_TEXT_CONTRAST, is_light_bg);
            colors.insert(k.to_owned(), clamped);
        }

        // Clamp borders and focus ring >= 3.0:1 against locked bg_canvas.
        for k in ["border_subtle", "border_default", "focus_ring"] {
            let seed = color_or_black(&colors, k);
            let clamped = clamp_fg_to_wcag(seed, bg_canvas, MIN_UI_CONTRAST, is_light_bg);
            colors.insert(k.to_owned(), clamped);
        }

        // Clamp accent_on_primary >= 4.5:1 against accent_primary.
        let accent_primary = color_or_black(&colors, "accent_primary");
        let accent_on_seed = color_or_black(&colors, "accent_on_primary");
        let accent_is_light = relative_luminance(accent_primary) > 0.35;
        let accent_on = clamp_fg_to_wcag(
            accent_on_seed,
            accent_primary,
            MIN_TEXT_CONTRAST,
            accent_is_light,
        );
        colors.insert("accent_on_primary".to_owned(), accent_on);

        // Apply hoisted CVD_SEMANTIC_OVERLAY[polarity] BEFORE clamping.
        let ov = if is_dark {
            CVD_OVERLAY_DARK
        } else {
            CVD_OVERLAY_LIGHT
        };
        let cvd_add_bg = ov.diff_add_bg;
        let cvd_add_tinted = blend_srgb(cvd_add_bg, 0.16, bg_canvas);
        let cvd_status_pass =
            clamp_fg_to_wcag(ov.status_pass, bg_canvas, MIN_TEXT_CONTRAST, is_light_bg);
        let cvd_status_warn =
            clamp_fg_to_wcag(ov.status_warn, bg_canvas, MIN_TEXT_CONTRAST, is_light_bg);
        let cvd_status_fail =
            clamp_fg_to_wcag(ov.status_fail, bg_canvas, MIN_TEXT_CONTRAST, is_light_bg);
        let cvd_status_info =
            clamp_fg_to_wcag(ov.status_info, bg_canvas, MIN_TEXT_CONTRAST, is_light_bg);
        let cvd_diff_add_fg = clamp_fg_over_all(
            ov.diff_add_fg,
            &[bg_canvas, cvd_add_tinted],
            MIN_TEXT_CONTRAST,
            is_light_bg,
        );
        let cvd_del_tinted = blend_srgb(color_or_black(&colors, "status_fail"), 0.16, bg_canvas);
        let cvd_diff_del_fg = clamp_fg_over_all(
            ov.diff_del_fg,
            &[bg_canvas, cvd_del_tinted],
            MIN_TEXT_CONTRAST,
            is_light_bg,
        );
        let cvd_chg_tinted = blend_srgb(color_or_black(&colors, "status_warn"), 0.16, bg_canvas);
        let cvd_diff_change_fg = clamp_fg_over_all(
            ov.diff_change_fg,
            &[bg_canvas, cvd_chg_tinted],
            MIN_TEXT_CONTRAST,
            is_light_bg,
        );

        // Precompute ANSI-256 indices from the 16 clamped ANSI palette slots.
        let fg_primary = color_or_black(&colors, "fg_primary");
        let palette16 = [
            if is_dark { bg_canvas } else { fg_primary },
            color_or_black(&colors, "status_fail"),
            color_or_black(&colors, "status_pass"),
            color_or_black(&colors, "status_warn"),
            color_or_black(&colors, "status_info"),
            color_or_black(&colors, "syn_constant"),
            color_or_black(&colors, "syn_function"),
            color_or_black(&colors, "fg_secondary"),
            color_or_black(&colors, "fg_muted"),
            color_or_black(&colors, "syn_tag"),
            color_or_black(&colors, "syn_string"),
            color_or_black(&colors, "syn_type"),
            accent_primary,
            color_or_black(&colors, "syn_keyword"),
            color_or_black(&colors, "syn_operator"),
            if is_dark { fg_primary } else { bg_canvas },
        ];
        let mut ansi256_indices = [0u8; 16];
        for (i, rgb) in palette16.iter().enumerate() {
            ansi256_indices[i] = quantize_ansi256(*rgb);
        }

        // Verify bg_canvas lock invariant (delta_e == 0).
        if delta_e_ok(color_or_black(&colors, "bg_canvas"), raw_bg_canvas) != 0.0 {
            errors.push(CommunityError {
                file: rel_file.clone(),
                line: t_line,
                code: "COMMUNITY_CANVAS_DRIFT",
                message: format!("theme '{slug}' mutated locked bg_canvas"),
            });
            continue;
        }

        resolved.push(CommunityThemeResolved {
            slug,
            display_name,
            family: meta.family.clone(),
            spdx: meta.spdx.clone(),
            upstream: meta.upstream.clone(),
            attribution: meta.attribution.clone(),
            source_file: rel_file,
            is_dark,
            counterpart,
            raw_bg_canvas,
            colors,
            cvd_status_pass,
            cvd_status_warn,
            cvd_status_fail,
            cvd_status_info,
            cvd_diff_add_fg,
            cvd_diff_del_fg,
            cvd_diff_change_fg,
            cvd_diff_add_bg: cvd_add_bg,
            ansi256_indices,
        });
    }

    // Validate family default_dark / default_light pointers.
    let slug_set: BTreeSet<&str> = resolved.iter().map(|t| t.slug.as_str()).collect();
    for fam in &families {
        if let Some(d) = fam.default_dark.as_deref()
            && !slug_set.contains(d)
        {
            errors.push(CommunityError {
                file: format!("brand/community/{}.toml", fam.family),
                line: 1,
                code: "COMMUNITY_META",
                message: format!("family '{}' default_dark '{d}' does not exist", fam.family),
            });
        }
        if let Some(l) = fam.default_light.as_deref()
            && !slug_set.contains(l)
        {
            errors.push(CommunityError {
                file: format!("brand/community/{}.toml", fam.family),
                line: 1,
                code: "COMMUNITY_META",
                message: format!("family '{}' default_light '{l}' does not exist", fam.family),
            });
        }
    }

    if !errors.is_empty() {
        return Ok(Some(Err(errors)));
    }

    // Compact seed struct size: 28 base RGB (84) + 7 CVD RGB (21) + 1 CVD add_bg RGB (3)
    // + 16 ANSI-256 indices (16) + polarity (1) + counterpart (1) = 126 B per flavor.
    // Hoisted CVD_SEMANTIC_OVERLAY: 2 * 33 B = 66 B.
    let table_bytes = resolved.len() * 126 + 2 * 33;
    if table_bytes > COMMUNITY_TABLE_BYTE_BUDGET {
        errors.push(CommunityError {
            file: "brand/generated/community.rs".to_owned(),
            line: 1,
            code: "COMMUNITY_BUDGET",
            message: format!(
                "COMMUNITY_TABLE_BYTES ({table_bytes}) exceeds {COMMUNITY_TABLE_BYTE_BUDGET} B budget"
            ),
        });
        return Ok(Some(Err(errors)));
    }

    let sha_refs: Vec<(&str, &str)> = sha_inputs
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_str()))
        .collect();
    let schema_sha256 = sha256_manifest_files_hex(&sha_refs);
    families.sort_by(|a, b| a.family.cmp(&b.family));

    Ok(Some(Ok(CommunityCatalog {
        schema_sha256,
        families,
        themes: resolved,
        table_bytes,
    })))
}

fn slug_to_variant(slug: &str) -> String {
    let mut out = String::with_capacity(slug.len());
    let mut upper = true;
    for ch in slug.chars() {
        if ch == '-' || ch == '_' {
            upper = true;
        } else if upper {
            out.push(ch.to_ascii_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    out
}

fn fmt_arr(c: Rgb8) -> String {
    format!("[{}, {}, {}]", c.r, c.g, c.b)
}

impl CommunityCatalog {
    /// Emits deterministic, zero-relocation, `no_std`-clean `brand/generated/community.rs`.
    pub fn render_community_rs(&self) -> String {
        let mut out = String::with_capacity(32 * 1024);
        out.push_str("// GENERATED FROM brand/community/*.toml — DO NOT EDIT BY HAND.\n");
        out.push_str("// Zero-relocation .rodata tables, no_std-friendly Rust library.\n\n");
        let _ = writeln!(
            out,
            "/// SHA-256 of sorted LF-normalized `brand/community/*.toml` manifests."
        );
        let _ = writeln!(
            out,
            "pub const COMMUNITY_SCHEMA_SHA256: &str = \"{}\";\n",
            self.schema_sha256
        );
        let _ = writeln!(
            out,
            "pub const COMMUNITY_COUNT: usize = {};",
            self.themes.len()
        );
        let _ = writeln!(
            out,
            "pub const COMMUNITY_FAMILY_COUNT: usize = {};\n",
            self.families.len()
        );

        // Emit CvdSemanticOverlay
        out.push_str(
            r#"/// Hoisted CVD semantic overlay (index 0 = dark, index 1 = light).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CvdSemanticOverlay {
    pub status_pass: [u8; 3],
    pub status_warn: [u8; 3],
    pub status_fail: [u8; 3],
    pub status_info: [u8; 3],
    pub diff_add_fg: [u8; 3],
    pub diff_del_fg: [u8; 3],
    pub diff_change_fg: [u8; 3],
    pub diff_add_gutter: [u8; 3],
    pub diff_del_gutter: [u8; 3],
    pub diff_change_gutter: [u8; 3],
    pub diff_add_bg: [u8; 3],
}

"#,
        );
        out.push_str("pub static CVD_SEMANTIC_OVERLAY: [CvdSemanticOverlay; 2] = [\n");
        for ov in [CVD_OVERLAY_DARK, CVD_OVERLAY_LIGHT] {
            out.push_str("    CvdSemanticOverlay {\n");
            let _ = writeln!(out, "        status_pass: {},", fmt_arr(ov.status_pass));
            let _ = writeln!(out, "        status_warn: {},", fmt_arr(ov.status_warn));
            let _ = writeln!(out, "        status_fail: {},", fmt_arr(ov.status_fail));
            let _ = writeln!(out, "        status_info: {},", fmt_arr(ov.status_info));
            let _ = writeln!(out, "        diff_add_fg: {},", fmt_arr(ov.diff_add_fg));
            let _ = writeln!(out, "        diff_del_fg: {},", fmt_arr(ov.diff_del_fg));
            let _ = writeln!(
                out,
                "        diff_change_fg: {},",
                fmt_arr(ov.diff_change_fg)
            );
            let _ = writeln!(
                out,
                "        diff_add_gutter: {},",
                fmt_arr(ov.diff_add_gutter)
            );
            let _ = writeln!(
                out,
                "        diff_del_gutter: {},",
                fmt_arr(ov.diff_del_gutter)
            );
            let _ = writeln!(
                out,
                "        diff_change_gutter: {},",
                fmt_arr(ov.diff_change_gutter)
            );
            let _ = writeln!(out, "        diff_add_bg: {},", fmt_arr(ov.diff_add_bg));
            out.push_str("    },\n");
        }
        out.push_str("];\n\n");

        // Emit CommunityThemeId enum
        let index_by_slug: BTreeMap<&str, usize> = self
            .themes
            .iter()
            .enumerate()
            .map(|(i, t)| (t.slug.as_str(), i))
            .collect();

        out.push_str("/// Verified OSS community theme flavor identifier.\n");
        out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n");
        out.push_str("#[repr(u8)]\n");
        out.push_str("pub enum CommunityThemeId {\n");
        for (i, t) in self.themes.iter().enumerate() {
            let _ = writeln!(out, "    {} = {i},", slug_to_variant(&t.slug));
        }
        out.push_str("}\n\n");

        out.push_str("impl CommunityThemeId {\n");
        out.push_str("    pub const ALL: [CommunityThemeId; COMMUNITY_COUNT] = [\n");
        for t in &self.themes {
            let _ = writeln!(out, "        Self::{},", slug_to_variant(&t.slug));
        }
        out.push_str("    ];\n\n");
        out.push_str("    pub const fn index(self) -> usize {\n        self as usize\n    }\n\n");
        out.push_str("    pub const fn is_dark(self) -> bool {\n        COMMUNITY_SEEDS[self.index()].polarity == 0\n    }\n\n");
        out.push_str("    pub const fn counterpart(self) -> Self {\n        Self::ALL[COMMUNITY_SEEDS[self.index()].counterpart as usize]\n    }\n\n");

        out.push_str("    pub const fn slug(self) -> &'static str {\n        match self {\n");
        for t in &self.themes {
            let _ = writeln!(
                out,
                "            Self::{} => \"{}\",",
                slug_to_variant(&t.slug),
                t.slug
            );
        }
        out.push_str("        }\n    }\n\n");

        out.push_str(
            "    pub const fn display_name(self) -> &'static str {\n        match self {\n",
        );
        for t in &self.themes {
            let _ = writeln!(
                out,
                "            Self::{} => \"{}\",",
                slug_to_variant(&t.slug),
                t.display_name
            );
        }
        out.push_str("        }\n    }\n\n");

        out.push_str("    pub const fn family(self) -> &'static str {\n        match self {\n");
        for t in &self.themes {
            let _ = writeln!(
                out,
                "            Self::{} => \"{}\",",
                slug_to_variant(&t.slug),
                t.family
            );
        }
        out.push_str("        }\n    }\n\n");

        out.push_str("    pub const fn spdx(self) -> &'static str {\n        match self {\n");
        for t in &self.themes {
            let _ = writeln!(
                out,
                "            Self::{} => \"{}\",",
                slug_to_variant(&t.slug),
                t.spdx
            );
        }
        out.push_str("        }\n    }\n\n");

        out.push_str("    pub const fn upstream(self) -> &'static str {\n        match self {\n");
        for t in &self.themes {
            let _ = writeln!(
                out,
                "            Self::{} => \"{}\",",
                slug_to_variant(&t.slug),
                t.upstream
            );
        }
        out.push_str("        }\n    }\n\n");

        out.push_str("    pub fn from_slug(raw: &str) -> Option<Self> {\n        match raw {\n");
        for t in &self.themes {
            let _ = writeln!(
                out,
                "            \"{}\" => Some(Self::{}),",
                t.slug,
                slug_to_variant(&t.slug)
            );
        }
        out.push_str("            _ => None,\n        }\n    }\n\n");

        out.push_str(
            "    pub fn from_family_slug(raw: &str, os_prefers_dark: bool) -> Option<Self> {\n        match raw {\n",
        );
        for fam in &self.families {
            let dark_target = fam.default_dark.as_deref().or(fam.default_light.as_deref());
            let light_target = fam.default_light.as_deref().or(fam.default_dark.as_deref());
            if let (Some(d), Some(l)) = (dark_target, light_target) {
                let d_var = slug_to_variant(d);
                let l_var = slug_to_variant(l);
                if d_var == l_var {
                    let _ = writeln!(
                        out,
                        "            \"{}\" => Some(Self::{d_var}),",
                        fam.family
                    );
                } else {
                    let _ = writeln!(
                        out,
                        "            \"{}\" => Some(if os_prefers_dark {{ Self::{d_var} }} else {{ Self::{l_var} }}),",
                        fam.family
                    );
                }
            }
        }
        out.push_str("            _ => None,\n        }\n    }\n");
        out.push_str("}\n\n");

        // Emit CommunitySeed struct (126 B, zero padding)
        out.push_str(
            r#"/// Compact WCAG/CVD-clamped community theme seed (`126` B, zero padding, zero relocations).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommunitySeed {
    pub bg_canvas: [u8; 3],
    pub bg_recessed: [u8; 3],
    pub bg_elevated: [u8; 3],
    pub bg_overlay: [u8; 3],
    pub bg_hover: [u8; 3],
    pub bg_selection: [u8; 3],
    pub fg_primary: [u8; 3],
    pub fg_secondary: [u8; 3],
    pub fg_muted: [u8; 3],
    pub border_subtle: [u8; 3],
    pub border_default: [u8; 3],
    pub focus_ring: [u8; 3],
    pub accent_primary: [u8; 3],
    pub accent_on_primary: [u8; 3],
    pub status_pass: [u8; 3],
    pub status_warn: [u8; 3],
    pub status_fail: [u8; 3],
    pub status_info: [u8; 3],
    pub syn_keyword: [u8; 3],
    pub syn_function: [u8; 3],
    pub syn_type: [u8; 3],
    pub syn_string: [u8; 3],
    pub syn_number: [u8; 3],
    pub syn_constant: [u8; 3],
    pub syn_comment: [u8; 3],
    pub syn_operator: [u8; 3],
    pub syn_macro: [u8; 3],
    pub syn_tag: [u8; 3],
    pub cvd_status_pass: [u8; 3],
    pub cvd_status_warn: [u8; 3],
    pub cvd_status_fail: [u8; 3],
    pub cvd_status_info: [u8; 3],
    pub cvd_diff_add_fg: [u8; 3],
    pub cvd_diff_del_fg: [u8; 3],
    pub cvd_diff_change_fg: [u8; 3],
    pub cvd_diff_add_bg: [u8; 3],
    pub ansi256_indices: [u8; 16],
    pub polarity: u8,
    pub counterpart: u8,
}

"#,
        );

        out.push_str("pub static COMMUNITY_SEEDS: [CommunitySeed; COMMUNITY_COUNT] = [\n");
        for t in &self.themes {
            let cp = index_by_slug
                .get(t.counterpart.as_str())
                .copied()
                .unwrap_or(0);
            let pol = if t.is_dark { 0u8 } else { 1u8 };
            out.push_str("    CommunitySeed {\n");
            for k in REQUIRED_COLOR_KEYS {
                let rgb = color_or_black(&t.colors, k);
                let _ = writeln!(out, "        {k}: {},", fmt_arr(rgb));
            }
            let _ = writeln!(
                out,
                "        cvd_status_pass: {},",
                fmt_arr(t.cvd_status_pass)
            );
            let _ = writeln!(
                out,
                "        cvd_status_warn: {},",
                fmt_arr(t.cvd_status_warn)
            );
            let _ = writeln!(
                out,
                "        cvd_status_fail: {},",
                fmt_arr(t.cvd_status_fail)
            );
            let _ = writeln!(
                out,
                "        cvd_status_info: {},",
                fmt_arr(t.cvd_status_info)
            );
            let _ = writeln!(
                out,
                "        cvd_diff_add_fg: {},",
                fmt_arr(t.cvd_diff_add_fg)
            );
            let _ = writeln!(
                out,
                "        cvd_diff_del_fg: {},",
                fmt_arr(t.cvd_diff_del_fg)
            );
            let _ = writeln!(
                out,
                "        cvd_diff_change_fg: {},",
                fmt_arr(t.cvd_diff_change_fg)
            );
            let _ = writeln!(
                out,
                "        cvd_diff_add_bg: {},",
                fmt_arr(t.cvd_diff_add_bg)
            );
            let _ = writeln!(out, "        ansi256_indices: {:?},", t.ansi256_indices);
            let _ = writeln!(out, "        polarity: {pol},");
            let _ = writeln!(out, "        counterpart: {cp},");
            out.push_str("    },\n");
        }
        out.push_str("];\n\n");
        out.push_str(
            "/// Combined `.rodata` byte size of `COMMUNITY_SEEDS` + `CVD_SEMANTIC_OVERLAY`.\n",
        );
        out.push_str(
            "pub const COMMUNITY_TABLE_BYTES: usize = core::mem::size_of::<[CommunitySeed; COMMUNITY_COUNT]>() + core::mem::size_of::<[CvdSemanticOverlay; 2]>();\n",
        );
        out
    }
}

/// Checks `brand/community/*.toml` validity and `brand/generated/community.rs` parity.
pub fn check_community_themes(
    root: &Path,
    brand_tokens: Option<&BrandTokens>,
    out: &mut Vec<Violation>,
) -> io::Result<()> {
    let Some(res) = load_community_catalog(root, brand_tokens)? else {
        return Ok(());
    };
    let catalog = match res {
        Ok(c) => c,
        Err(errs) => {
            for e in errs {
                out.push(Violation {
                    file: e.file,
                    line: e.line,
                    severity: crate::check::Severity::Error,
                    code: e.code,
                    message: e.message,
                });
            }
            return Ok(());
        }
    };
    let gen_path = root.join("brand/generated/community.rs");
    let expected = catalog.render_community_rs();
    match crate::read_regular_utf8_capped(&gen_path, crate::MAX_DOC_FILE_BYTES) {
        Ok(actual) if actual == expected => {}
        _ => out.push(Violation {
            file: "brand/generated/community.rs".to_owned(),
            line: 1,
            severity: crate::check::Severity::Error,
            code: "COMMUNITY_DRIFT",
            message:
                "brand/generated/community.rs is stale or missing. Run `cargo xtask docs sync`."
                    .to_owned(),
        }),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_distortion_fast_path_preserves_compliant_seed() {
        let bg = Rgb8 {
            r: 0x1E,
            g: 0x1E,
            b: 0x2E,
        };
        let fg = Rgb8 {
            r: 0xCD,
            g: 0xD6,
            b: 0xF4,
        };
        assert!(contrast_ratio(fg, bg) >= MIN_TEXT_CONTRAST);
        assert_eq!(clamp_fg_to_wcag(fg, bg, MIN_TEXT_CONTRAST, false), fg);
    }

    #[test]
    fn yellow_on_light_mud_guard_shifts_warm_within_15_degrees() {
        let bg = Rgb8 {
            r: 0xFD,
            g: 0xF6,
            b: 0xE3,
        };
        let bright_yellow = Rgb8 {
            r: 0xE6,
            g: 0xDB,
            b: 0x42,
        };
        let [_, _, h0] = rgb8_to_oklch(bright_yellow);
        assert!(
            (YELLOW_MUD_HUE_MIN..=YELLOW_MUD_HUE_MAX).contains(&h0),
            "expected yellow seed hue in [80, 115], got {h0}"
        );
        let clamped = clamp_fg_to_wcag(bright_yellow, bg, MIN_TEXT_CONTRAST, true);
        assert!(contrast_ratio(clamped, bg) >= MIN_TEXT_CONTRAST);
        let [_, _, h1] = rgb8_to_oklch(clamped);
        let shift = h0 - h1;
        assert!(
            (0.0..=YELLOW_MUD_MAX_WARM_SHIFT_DEG + 1.0).contains(&shift),
            "warm shift out of bounds: h0={h0:.2} h1={h1:.2} shift={shift:.2}"
        );
    }

    #[test]
    fn rejects_non_allowlisted_spdx_and_excluded_themes() {
        let bad_spdx = r#"
[meta]
family = "copyleft"
display_name = "Bad"
spdx = "GPL-3.0-only"
upstream = "https://example.invalid"
attribution = "test"
"#;
        let mut errs = Vec::new();
        assert!(
            parse_community_file("brand/community/copyleft.toml", bad_spdx, &mut errs).is_none()
        );
        assert!(errs.iter().any(|e| e.code == "COMMUNITY_LICENSE"));

        let excluded = r#"
[meta]
family = "monokai-pro"
display_name = "Monokai Pro"
spdx = "MIT"
upstream = "https://example.invalid"
attribution = "test"
"#;
        let mut errs2 = Vec::new();
        assert!(
            parse_community_file("brand/community/monokaipro.toml", excluded, &mut errs2).is_none()
        );
        assert!(errs2.iter().any(|e| e.code == "COMMUNITY_EXCLUDED"));
    }
}
