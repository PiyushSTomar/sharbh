use crate::cli::SiteTarget;
use crate::error::SiteError;
use crate::{MAX_SITE_BINARY_FILE_BYTES, read_regular_bytes_capped};
use srx_docgen::tokens::{BrandTokens, Rgb8, ThemeResolved};
use srx_research::sha256::sha256_bytes;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub const SITE_CSS: &str = include_str!("../assets/tokens.css");
pub const HOME_CSS: &str = include_str!("../assets/home.css");
pub const ARCADE_CSS: &str = include_str!("../assets/arcade.css");
pub const PITCH_CSS: &str = include_str!("../assets/pitch.css");
/// Hard raw byte ceiling per Cloudflare Pages pitch media file (`8 MiB`).
pub const MAX_PITCH_MEDIA_FILE_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, Default)]
pub struct ArcadeIntegrity {
    pub boot_js_sri: String,
    pub wasm_sri: String,
}

pub fn sha256_sri(bytes: &[u8]) -> String {
    let digest = sha256_bytes(bytes);
    format!("sha256-{}", base64_encode(&digest))
}

pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i];
        let b1 = if i + 1 < input.len() { input[i + 1] } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] } else { 0 };
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < input.len() {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < input.len() {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

/// Canonical 11-family Sharbh Trinity registry:
/// `(radio_id, family_slug, display_name, subtitle, dark_slug, light_slug)`.
pub const THEME_FAMILIES: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "fam-sharbh",
        "sharbh",
        "Sharbh",
        "Sovereign Forge",
        "sharbh-dark",
        "sharbh-light",
    ),
    (
        "theme-parchment",
        "patra",
        "Patra",
        "Archival Folio",
        "patra-dark",
        "patra-light",
    ),
    (
        "theme-twilight",
        "sandhya",
        "Sandhya",
        "Astral Twilight",
        "sandhya-dark",
        "sandhya-light",
    ),
    (
        "theme-oled",
        "shunya",
        "Shunya",
        "Zero Emission (OLED / E-Ink)",
        "shunya-dark",
        "shunya-light",
    ),
    (
        "fam-sutra",
        "sutra",
        "Sutra",
        "Monastic Olive-Stone",
        "sutra-dark",
        "sutra-light",
    ),
    (
        "fam-aranya",
        "aranya",
        "Aranya",
        "Botanical Canopy",
        "aranya-dark",
        "aranya-light",
    ),
    (
        "fam-nalanda",
        "nalanda",
        "Nalanda",
        "Fired Terracotta",
        "nalanda-dark",
        "nalanda-light",
    ),
    (
        "fam-yantra",
        "yantra",
        "Yantra",
        "Verdigris Blueprint",
        "yantra-dark",
        "yantra-light",
    ),
    (
        "fam-shulni",
        "shulni",
        "Shulni",
        "Emerald Obsidian & Mint",
        "shulni-dark",
        "shulni-light",
    ),
    (
        "fam-prangri",
        "prangri",
        "Prangri",
        "Sovereign Crest",
        "prangri-dark",
        "prangri-light",
    ),
    (
        "fam-hc",
        "hc",
        "High Contrast",
        "WCAG AAA Baselines",
        "hc-dark",
        "hc-light",
    ),
];

pub fn write_theme_and_assets(
    repo_root: &Path,
    out_dir: &Path,
    tokens: Option<&BrandTokens>,
    target: SiteTarget,
    arcade_dir: Option<&Path>,
    pitch_media_dir: Option<&Path>,
) -> Result<Option<ArcadeIntegrity>, SiteError> {
    let assets_dir = out_dir.join("assets");
    fs::create_dir_all(&assets_dir)?;
    let mut core_css = String::from(SITE_CSS);
    let mut studio_css = String::from(
        "/* --- /brand/ 10-Family Trinity Studio + High Contrast + 44 CVD States --- */\n",
    );
    if let Some(bt) = tokens {
        core_css.push('\n');
        core_css.push_str(&emit_core_token_css(bt));
        studio_css.push_str(&emit_studio_token_css(bt));
    }
    fs::write(assets_dir.join("site.css"), core_css)?;
    fs::write(assets_dir.join("studio.css"), studio_css)?;
    if target == SiteTarget::Website {
        fs::write(assets_dir.join("home.css"), HOME_CSS)?;
        fs::write(assets_dir.join("pitch.css"), PITCH_CSS)?;
        let pitch_src = repo_root.join("pitch/assets");
        if pitch_src.is_dir() {
            let pitch_dst = assets_dir.join("pitch");
            fs::create_dir_all(&pitch_dst)?;
            let mut entries: Vec<_> = fs::read_dir(&pitch_src)?.filter_map(Result::ok).collect();
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let Ok(ft) = entry.file_type() else {
                    continue;
                };
                if ft.is_symlink() || !ft.is_file() {
                    continue;
                }
                let path = entry.path();
                let is_svg = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
                if is_svg {
                    let bytes = read_regular_bytes_capped(&path, MAX_SITE_BINARY_FILE_BYTES)?;
                    fs::write(pitch_dst.join(entry.file_name()), bytes)?;
                }
            }
        }
        if let Some(media_src) = pitch_media_dir {
            stage_pitch_media(media_src, &assets_dir.join("pitch/media"))?;
        }
    }

    let mut arcade_integrity = None;
    if target == SiteTarget::Website
        && let Some(src_dir) = arcade_dir
    {
        let wasm_src = src_dir.join("srx_arcade.wasm");
        let boot_src = src_dir.join("boot.js");
        if !wasm_src.is_file() || !boot_src.is_file() {
            return Err(SiteError::InvalidManifest(format!(
                "Arcade dir '{}' must contain srx_arcade.wasm and boot.js.",
                src_dir.display()
            )));
        }
        let wasm_bytes = read_regular_bytes_capped(&wasm_src, MAX_SITE_BINARY_FILE_BYTES)?;
        let boot_bytes = read_regular_bytes_capped(&boot_src, MAX_SITE_BINARY_FILE_BYTES)?;
        let arcade_dst = assets_dir.join("arcade");
        fs::create_dir_all(&arcade_dst)?;
        fs::write(arcade_dst.join("srx_arcade.wasm"), &wasm_bytes)?;
        fs::write(arcade_dst.join("boot.js"), &boot_bytes)?;
        fs::write(assets_dir.join("arcade.css"), ARCADE_CSS)?;
        arcade_integrity = Some(ArcadeIntegrity {
            boot_js_sri: sha256_sri(&boot_bytes),
            wasm_sri: sha256_sri(&wasm_bytes),
        });
    }

    let brand_src = repo_root.join("brand/assets");
    let brand_dst = assets_dir.join("brand");
    fs::create_dir_all(&brand_dst)?;
    if brand_src.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(&brand_src)?.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() || !ft.is_file() {
                continue;
            }
            let path = entry.path();
            let name = entry.file_name();
            let ext_ok = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "svg" | "png" | "jpg" | "jpeg" | "webp" | "gif"
                )
            });
            if ext_ok {
                let bytes = read_regular_bytes_capped(&path, MAX_SITE_BINARY_FILE_BYTES)?;
                fs::write(brand_dst.join(name), bytes)?;
            }
        }
    }

    let og_card = repo_root.join("brand/social/og-sharbh-1200x630.jpg");
    if og_card
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_file())
    {
        let bytes = read_regular_bytes_capped(&og_card, MAX_SITE_BINARY_FILE_BYTES)?;
        fs::write(brand_dst.join("og-sharbh-1200x630.jpg"), bytes)?;
    }

    if target == SiteTarget::Website {
        let wall_src = repo_root.join("brand/wallpapers");
        if wall_src.is_dir() {
            let wall_dst = assets_dir.join("wallpapers");
            fs::create_dir_all(&wall_dst)?;
            let mut entries: Vec<_> = fs::read_dir(&wall_src)?.filter_map(Result::ok).collect();
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let Ok(ft) = entry.file_type() else {
                    continue;
                };
                if ft.is_symlink() || !ft.is_file() {
                    continue;
                }
                let path = entry.path();
                let name = entry.file_name();
                let ext_ok = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                    matches!(
                        e.to_ascii_lowercase().as_str(),
                        "jpg" | "jpeg" | "png" | "webp"
                    )
                });
                if ext_ok {
                    let bytes = read_regular_bytes_capped(&path, MAX_SITE_BINARY_FILE_BYTES)?;
                    fs::write(wall_dst.join(name), bytes)?;
                }
            }
        }
    }
    Ok(arcade_integrity)
}

/// Removes files in `out_dir/assets/brand` not referenced by any HTML or `assets/site.css`.
pub fn prune_unreferenced_brand_assets(out_dir: &Path) -> Result<(), SiteError> {
    let brand_dir = out_dir.join("assets/brand");
    if !brand_dir.is_dir() {
        return Ok(());
    }
    let mut candidates = Vec::new();
    for entry in fs::read_dir(&brand_dir)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let path = entry.path();
        if let Some(name) = entry.file_name().to_str() {
            candidates.push((name.to_owned(), path));
        }
    }
    if candidates.is_empty() {
        return Ok(());
    }

    let mut scan_files = Vec::new();
    collect_html_files(out_dir, &mut scan_files)?;
    for css_name in [
        "assets/site.css",
        "assets/home.css",
        "assets/studio.css",
        "assets/arcade.css",
    ] {
        let css_path = out_dir.join(css_name);
        if css_path.is_file() {
            scan_files.push(css_path);
        }
    }

    let mut referenced = HashSet::new();
    let mut remaining: Vec<(&str, String)> = candidates
        .iter()
        .map(|(name, _)| (name.as_str(), format!("assets/brand/{name}")))
        .collect();

    for path in scan_files {
        if remaining.is_empty() {
            break;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        remaining.retain(|(name, needle)| {
            if content.contains(needle.as_str()) {
                referenced.insert((*name).to_owned());
                false
            } else {
                true
            }
        });
    }

    for (name, path) in candidates {
        if !referenced.contains(&name) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn collect_html_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), SiteError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            collect_html_files(&path, out)?;
        } else if ft.is_file() && path.extension().and_then(|e| e.to_str()) == Some("html") {
            out.push(path);
        }
    }
    Ok(())
}

fn rgba(rgb: Rgb8, alpha: &str) -> String {
    format!("rgba({}, {}, {}, {alpha})", rgb.r, rgb.g, rgb.b)
}

fn emit_core_token_css(bt: &BrandTokens) -> String {
    let mut out = String::from(
        "/* --- Default Sharbh Precision Foundry syntax, diff & CVD tokens from brand/tokens.toml --- */\n",
    );
    let mut auto_light_body = String::new();

    if let Some(theme) = bt.themes.get("sharbh-dark") {
        emit_syntax_block(&mut out, ":root", theme);
        emit_cvd_block(&mut out, ":root:has(#cvd-safe:checked)", theme);
    }
    if let Some(theme) = bt.themes.get("sharbh-light") {
        emit_syntax_block(&mut out, ":root:has(#theme-light:checked)", theme);
        emit_syntax_block(
            &mut auto_light_body,
            "  :root:has(#theme-auto:checked), :root:not(:has(.theme-radio))",
            theme,
        );
        emit_cvd_block(
            &mut out,
            ":root:has(#theme-light:checked):has(#cvd-safe:checked)",
            theme,
        );
        emit_cvd_block(
            &mut auto_light_body,
            "  :root:has(#theme-auto:checked):has(#cvd-safe:checked)",
            theme,
        );
    }

    if !auto_light_body.is_empty() {
        out.push_str("@media (prefers-color-scheme: light) {\n");
        out.push_str(&auto_light_body);
        out.push_str("}\n");
    }
    out
}

fn emit_studio_token_css(bt: &BrandTokens) -> String {
    let mut out = String::new();
    let mut auto_light_body = String::new();
    let mut swatch_dots = String::new();

    for &(radio_id, family_slug, _, _, dark_slug, light_slug) in &THEME_FAMILIES[1..] {
        let is_hc = family_slug == "hc";
        let is_flat = family_slug == "shunya";
        if let Some(dark) = bt.themes.get(dark_slug) {
            let sel = format!(":root:has(#{radio_id}:checked)");
            emit_chrome_block(&mut out, &sel, dark, is_hc, is_flat);
            if let (Some(canvas), Some(accent)) = (
                dark.chrome.get("bg_canvas"),
                dark.chrome.get("accent_primary"),
            ) {
                swatch_dots.push_str(&format!(
                    ".theme-dot--{family_slug} {{ background: linear-gradient(135deg, {} 50%, {} 50%); }}\n",
                    canvas.rgb.to_hex(),
                    accent.rgb.to_hex()
                ));
            }
        }
        if let Some(light) = bt.themes.get(light_slug) {
            let explicit_sel = format!(":root:has(#{radio_id}:checked):has(#theme-light:checked)");
            emit_chrome_block(&mut out, &explicit_sel, light, is_hc, is_flat);
            let auto_sel = format!("  :root:has(#{radio_id}:checked):has(#theme-auto:checked)");
            emit_chrome_block(&mut auto_light_body, &auto_sel, light, is_hc, is_flat);
        }
    }

    for &(radio_id, _, _, _, dark_slug, light_slug) in &THEME_FAMILIES[1..] {
        if let Some(dark) = bt.themes.get(dark_slug) {
            let sel = format!(":root:has(#{radio_id}:checked):has(#cvd-safe:checked)");
            emit_cvd_block(&mut out, &sel, dark);
        }
        if let Some(light) = bt.themes.get(light_slug) {
            let explicit_sel = format!(
                ":root:has(#{radio_id}:checked):has(#theme-light:checked):has(#cvd-safe:checked)"
            );
            emit_cvd_block(&mut out, &explicit_sel, light);
            let auto_sel = format!(
                "  :root:has(#{radio_id}:checked):has(#theme-auto:checked):has(#cvd-safe:checked)"
            );
            emit_cvd_block(&mut auto_light_body, &auto_sel, light);
        }
    }

    if !auto_light_body.is_empty() {
        out.push_str("@media (prefers-color-scheme: light) {\n");
        out.push_str(&auto_light_body);
        out.push_str("}\n");
    }
    if !swatch_dots.is_empty() {
        out.push_str(&swatch_dots);
    }
    out
}

fn emit_chrome_block(
    out: &mut String,
    selector: &str,
    theme: &ThemeResolved,
    is_hc: bool,
    is_flat: bool,
) {
    let c = &theme.chrome;
    let is_light = theme.polarity == "light";
    let mut body = String::new();
    body.push_str(if is_light {
        "  color-scheme: light;\n"
    } else {
        "  color-scheme: dark;\n"
    });
    if let Some(v) = c.get("bg_canvas") {
        body.push_str(&format!("  --srx-bg: {};\n", v.rgb.to_hex()));
        body.push_str(&format!("  --srx-header-bg: {};\n", v.rgb.to_hex()));
    }
    if is_light {
        if let Some(v) = c.get("bg_recessed") {
            let h = v.rgb.to_hex();
            body.push_str(&format!("  --srx-band: {h};\n  --srx-panel: {h};\n"));
        }
        if let Some(v) = c.get("bg_elevated") {
            body.push_str(&format!("  --srx-elevated: {};\n", v.rgb.to_hex()));
        }
        if let Some(v) = c.get("bg_overlay") {
            body.push_str(&format!("  --srx-overlay: {};\n", v.rgb.to_hex()));
        }
    } else {
        if let Some(v) = c.get("bg_recessed") {
            body.push_str(&format!("  --srx-band: {};\n", v.rgb.to_hex()));
        }
        if let Some(v) = c.get("bg_elevated") {
            body.push_str(&format!("  --srx-panel: {};\n", v.rgb.to_hex()));
        }
        if let Some(v) = c.get("bg_overlay") {
            body.push_str(&format!("  --srx-elevated: {};\n", v.rgb.to_hex()));
        }
        if let Some(v) = c.get("bg_hover") {
            body.push_str(&format!("  --srx-overlay: {};\n", v.rgb.to_hex()));
        }
    }
    if let Some(v) = c.get("fg_primary") {
        let h = v.rgb.to_hex();
        body.push_str(&format!("  --srx-ink: {h};\n  --srx-cta-bg: {h};\n"));
    }
    if let Some(v) = c.get("fg_secondary") {
        let h = v.rgb.to_hex();
        body.push_str(&format!(
            "  --srx-prose: {h};\n  --srx-cta-hover: {h};\n  --srx-gradient-mid: {h};\n"
        ));
    }
    if let Some(v) = c.get("fg_muted") {
        body.push_str(&format!("  --srx-muted: {};\n", v.rgb.to_hex()));
    }
    if let Some(v) = c.get("fg_inverse") {
        let h = v.rgb.to_hex();
        body.push_str(&format!("  --srx-cta-ink: {h};\n  --srx-info-ink: {h};\n"));
    }
    if is_hc {
        if let Some(v) = c.get("border_default") {
            body.push_str(&format!("  --srx-border: {};\n", v.rgb.to_hex()));
        }
        let strong = if is_light {
            c.get("fg_primary")
        } else {
            c.get("focus_ring")
        };
        if let Some(v) = strong {
            body.push_str(&format!("  --srx-border-strong: {};\n", v.rgb.to_hex()));
        }
        body.push_str("  --srx-aura-1: transparent;\n  --srx-aura-2: transparent;\n");
    } else if let Some(v) = c.get("border_subtle") {
        body.push_str(&format!("  --srx-border: {};\n", rgba(v.rgb, "0.28")));
    }
    if let Some(v) = c.get("accent_primary") {
        let h = v.rgb.to_hex();
        body.push_str(&format!(
            "  --srx-accent: {h};\n  --srx-accent-hi: {h};\n  --srx-accent-deep: {h};\n"
        ));
        body.push_str(&format!(
            "  --srx-accent-soft: {};\n  --srx-accent-glow: {};\n",
            rgba(v.rgb, "0.13"),
            rgba(v.rgb, "0.22")
        ));
        if !is_hc {
            body.push_str(&format!(
                "  --srx-border-strong: {};\n  --srx-aura-1: {};\n",
                rgba(v.rgb, "0.44"),
                rgba(v.rgb, if is_light { "0.10" } else { "0.14" })
            ));
        }
    }
    if let Some(v) = c.get("accent_on_primary") {
        body.push_str(&format!("  --srx-accent-ink: {};\n", v.rgb.to_hex()));
    }
    if let Some(v) = c.get("focus_ring") {
        let h = v.rgb.to_hex();
        body.push_str(&format!("  --srx-focus: {h};\n"));
        if !is_light {
            body.push_str(&format!("  --srx-link-hover: {h};\n"));
        }
    }
    if is_light && let Some(v) = c.get("fg_primary") {
        body.push_str(&format!("  --srx-link-hover: {};\n", v.rgb.to_hex()));
    }
    if let Some(v) = c.get("status_pass") {
        body.push_str(&format!(
            "  --srx-ok: {};\n  --srx-ok-soft: {};\n",
            v.rgb.to_hex(),
            rgba(v.rgb, "0.12")
        ));
    }
    if let Some(v) = c.get("status_warn") {
        body.push_str(&format!(
            "  --srx-warn: {};\n  --srx-warn-soft: {};\n",
            v.rgb.to_hex(),
            rgba(v.rgb, "0.12")
        ));
    }
    if let Some(v) = c.get("status_fail") {
        body.push_str(&format!(
            "  --srx-danger: {};\n  --srx-danger-soft: {};\n",
            v.rgb.to_hex(),
            rgba(v.rgb, "0.12")
        ));
    }
    if let Some(v) = c.get("status_info") {
        let h = v.rgb.to_hex();
        body.push_str(&format!(
            "  --srx-info: {h};\n  --srx-link: {h};\n  --srx-info-soft: {};\n",
            rgba(v.rgb, "0.12")
        ));
        if !is_hc {
            body.push_str(&format!("  --srx-aura-2: {};\n", rgba(v.rgb, "0.08")));
        }
    }
    if is_flat || is_hc {
        body.push_str(
            "  --srx-shadow-lg: 0 0 0 1px var(--srx-border);\n  --srx-shadow-md: 0 0 0 1px var(--srx-border);\n  --srx-shadow-glow: 0 0 0 1px var(--srx-border-strong);\n",
        );
    } else if is_light {
        body.push_str(
            "  --srx-shadow-lg: 0 24px 60px -28px rgba(0, 0, 0, 0.18), 0 0 0 1px var(--srx-border);\n  --srx-shadow-md: 0 12px 28px -18px rgba(0, 0, 0, 0.14);\n  --srx-shadow-glow: 0 0 0 1px var(--srx-border-strong), 0 16px 36px -22px var(--srx-accent-glow);\n",
        );
    } else {
        body.push_str(
            "  --srx-shadow-lg: 0 24px 64px -24px rgba(0, 0, 0, 0.82), 0 0 0 1px var(--srx-border);\n  --srx-shadow-md: 0 12px 32px -16px rgba(0, 0, 0, 0.72);\n  --srx-shadow-glow: 0 0 0 1px var(--srx-border-strong), 0 18px 44px -20px var(--srx-accent-glow);\n",
        );
    }
    emit_syntax_vars(&mut body, theme);
    out.push_str(&format!("{selector} {{\n{body}}}\n"));
}

fn emit_syntax_block(out: &mut String, selector: &str, theme: &ThemeResolved) {
    let mut body = String::new();
    emit_syntax_vars(&mut body, theme);
    if !body.is_empty() {
        out.push_str(&format!("{selector} {{\n{body}}}\n"));
    }
}

fn emit_syntax_vars(body: &mut String, theme: &ThemeResolved) {
    let pairs: &[(&str, &str)] = &[
        ("keyword", "--srx-syn-kw"),
        ("type", "--srx-syn-ty"),
        ("function", "--srx-syn-fn"),
        ("string", "--srx-syn-str"),
        ("number", "--srx-syn-num"),
        ("comment", "--srx-syn-cmt"),
        ("macro", "--srx-syn-mac"),
        ("property", "--srx-syn-prop"),
        ("operator", "--srx-syn-op"),
    ];
    for (key, var) in pairs {
        if let Some(c) = theme.syntax.get(*key) {
            body.push_str(&format!("  {var}: {};\n", c.rgb.to_hex()));
        }
    }
    if let Some(c) = theme.diff.get("add_fg") {
        body.push_str(&format!("  --srx-diff-add: {};\n", c.rgb.to_hex()));
    }
    if let Some(c) = theme.diff.get("del_fg") {
        body.push_str(&format!("  --srx-diff-del: {};\n", c.rgb.to_hex()));
    }
}

fn emit_cvd_block(out: &mut String, selector: &str, theme: &ThemeResolved) {
    let pairs: &[(&str, &str, Option<&str>)] = &[
        ("status_pass", "--srx-ok", Some("--srx-ok-soft")),
        ("status_warn", "--srx-warn", Some("--srx-warn-soft")),
        ("status_fail", "--srx-danger", Some("--srx-danger-soft")),
        ("status_info", "--srx-info", Some("--srx-info-soft")),
    ];
    let mut body = String::new();
    for (key, var, soft_opt) in pairs {
        if let Some(c) = theme.cvd_overrides.get(*key) {
            body.push_str(&format!("  {var}: {};\n", c.rgb.to_hex()));
            if let Some(soft_var) = soft_opt {
                body.push_str(&format!("  {soft_var}: {};\n", rgba(c.rgb, "0.14")));
            }
        }
    }
    if let Some(c) = theme.cvd_overrides.get("diff_add_fg") {
        body.push_str(&format!("  --srx-diff-add: {};\n", c.rgb.to_hex()));
    }
    if let Some(c) = theme.cvd_overrides.get("diff_del_fg") {
        body.push_str(&format!("  --srx-diff-del: {};\n", c.rgb.to_hex()));
    }
    if !body.is_empty() {
        out.push_str(&format!("{selector} {{\n{body}}}\n"));
    }
}

/// Copies content-addressed pitch media (`<64-hex>-*.{mp4,m4a,opus,vtt,png}`) with an `8 MiB` fail-closed cap.
fn stage_pitch_media(src_dir: &Path, dst_dir: &Path) -> Result<(), SiteError> {
    if !src_dir.is_dir() {
        return Err(SiteError::InvalidManifest(format!(
            "Pitch media directory '{}' does not exist.",
            src_dir.display()
        )));
    }
    fs::create_dir_all(dst_dir)?;
    let mut entries: Vec<_> = fs::read_dir(src_dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "pptx" | "pdf") {
            return Err(SiteError::SecurityViolation(format!(
                "Pitch media dir must not contain downloadable deck binary '{name}' (GitHub Releases only)."
            )));
        }
        if !matches!(ext.as_str(), "mp4" | "m4a" | "opus" | "vtt" | "png") {
            continue;
        }
        if !is_content_addressed_media_name(&name) {
            return Err(SiteError::SecurityViolation(format!(
                "Pitch media file '{name}' must use '<64-hex>-<name>' content-addressed naming."
            )));
        }
        let bytes = read_regular_bytes_capped(&path, MAX_PITCH_MEDIA_FILE_BYTES)?;
        fs::write(dst_dir.join(&name), bytes)?;
    }
    Ok(())
}

fn is_content_addressed_media_name(name: &str) -> bool {
    let Some((hash, rest)) = name.split_once('-') else {
        return false;
    };
    !rest.is_empty() && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Exact frameless `S1 — S-Enclave` vector mark (`24×24` navbar lockup, dual-polarity CSS fill).
pub fn brand_mark_svg(cls: &str, size: u32) -> String {
    format!(
        "<svg class=\"{cls}\" viewBox=\"0 0 256 256\" width=\"{size}\" height=\"{size}\" aria-hidden=\"true\">\
<path class=\"s1-jaw\" d=\"M66 32 H196 L218 54 L198 74 L185 61 H78 L61 78 V116 L87 142 L67 162 L32 127 V66 Z\"/>\
<path class=\"s1-jaw\" d=\"M190 224 H60 L38 202 L58 182 L71 195 H178 L195 178 V140 L169 114 L189 94 L224 129 V190 Z\"/>\
<path class=\"s1-core\" d=\"M128 104 L152 128 L128 152 L104 128 Z\"/>\
</svg>"
    )
}

/// Exact `61×24` integer-snapped `Sharbh` vector wordmark (`currentColor`, inline only).
pub fn brand_wordmark_svg() -> &'static str {
    r#"<svg class="brand-wordmark" viewBox="0 0 61 24" width="61" height="24" fill="currentColor" aria-hidden="true"><path d="M 5.1 4.75 C 7.75 4.75 9.7 6.2 9.8 8.55 H 7.75 C 7.65 7.2 6.6 6.55 5.05 6.55 C 3.4 6.55 2.45 7.35 2.45 8.55 C 2.45 9.55 3.2 10.26 5.45 10.8 C 8.45 11.52 10.2 12.75 10.2 15.05 C 10.2 17.65 8.15 19.25 5.15 19.25 C 2.1 19.25 0.1 17.65 0 15.05 H 2.05 C 2.15 16.6 3.35 17.45 5.15 17.45 C 7 17.45 8.15 16.55 8.15 15.15 C 8.15 14.05 7.25 13.3 4.75 12.7 C 1.75 11.98 0.35 10.75 0.35 8.65 C 0.35 6.25 2.3 4.75 5.1 4.75 Z"/><path d="M 12 5 H 14 V 10.15 C 14.75 9.25 15.9 8.75 17.4 8.75 C 19.6 8.75 21 10.1 21 12.65 V 19 H 19 V 12.85 C 19 11.35 18.15 10.55 16.85 10.55 C 15.35 10.55 14 11.85 14 13.75 V 19 H 12 Z"/><path d="M 27.65 8.75 C 30.4 8.75 32 10.05 32 12.45 V 19 H 30 V 18.05 C 29.15 18.85 27.95 19.25 26.5 19.25 C 24.3 19.25 22.8 17.95 22.8 16.15 C 22.8 14.35 25 13.25 27.5 13.05 L 30 12.85 V 12.35 C 30 11.1 29.1 10.45 27.6 10.45 C 26.25 10.45 25.45 11 25.25 11.95 H 23.25 C 23.5 9.95 25.15 8.75 27.65 8.75 Z M 30 14.35 L 27.5 14.55 C 26 14.67 24.8 15.15 24.8 16.1 C 24.8 17 25.65 17.55 26.9 17.55 C 28.55 17.55 30 16.5 30 14.95 Z" fill-rule="evenodd"/><path d="M 34 9 H 36 V 10.25 C 36.7 9.25 37.75 8.75 39.15 8.75 H 39.6 V 10.6 H 38.9 C 37.3 10.6 36 11.95 36 13.95 V 19 H 34 Z"/><path d="M 41 5 H 43 V 10.1 C 43.75 9.2 44.95 8.75 46.45 8.75 C 48.85 8.75 50.2 10.8 50.2 14 C 50.2 17.2 48.85 19.25 46.45 19.25 C 44.95 19.25 43.75 18.8 43 17.9 V 19 H 41 Z M 45.95 10.55 C 44.3 10.55 43 12 43 14 C 43 16 44.3 17.45 45.95 17.45 C 47.35 17.45 48.15 16.15 48.15 14 C 48.15 11.85 47.35 10.55 45.95 10.55 Z" fill-rule="evenodd"/><path d="M 52 5 H 54 V 10.15 C 54.75 9.25 55.9 8.75 57.4 8.75 C 59.6 8.75 61 10.1 61 12.65 V 19 H 59 V 12.85 C 59 11.35 58.15 10.55 56.85 10.55 C 55.35 10.55 54 11.85 54 13.75 V 19 H 52 Z"/></svg>"#
}

/// Inner SVG path markup from the shared clean-room `Apache-2.0` vector IR.
pub fn icon_paths(name: &str) -> &'static str {
    use crate::ir::{IconStyle, OpticalSize, render_svg_inner};
    use crate::ui_icons::lookup_ui_icon;
    use std::collections::HashMap;
    use std::sync::OnceLock;

    static CACHE: OnceLock<HashMap<&'static str, String>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| {
        let mut map = HashMap::new();
        for &id in &[
            "check",
            "shield",
            "lock",
            "layers",
            "book-open",
            "chevron-right",
        ] {
            if let Some(spec) = lookup_ui_icon(id) {
                map.insert(
                    id,
                    render_svg_inner(spec.vector, OpticalSize::Size24, IconStyle::Outline),
                );
            }
        }
        map
    });
    cache.get(name).map_or("", String::as_str)
}

/// Sharbh clean-room `Apache-2.0` inline SVG icons rendered from the shared packed `0.25 px` vector IR.
pub fn icon(name: &str) -> &'static str {
    use crate::ir::{IconStyle, OpticalSize, render_svg_inner};
    use crate::ui_icons::lookup_ui_icon;
    use std::collections::HashMap;
    use std::sync::OnceLock;

    const FALLBACK: &str = r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" aria-hidden="true"><circle cx="12" cy="12" r="9"/></svg>"#;
    static CACHE: OnceLock<HashMap<&'static str, String>> = OnceLock::new();

    let cache = CACHE.get_or_init(|| {
        let mut map = HashMap::with_capacity(ICON_NAMES.len());
        for &site_name in ICON_NAMES {
            let ir_id = match site_name {
                "x" => "close",
                "gamepad-2" => "gamepad",
                "github" => "git-forge",
                "sparkles" => "sparkle",
                other => other,
            };
            let Some(spec) = lookup_ui_icon(ir_id) else {
                continue;
            };
            let cls = if site_name == "arrow-right" {
                "icon arrow-glide"
            } else {
                "icon"
            };
            let inner = render_svg_inner(spec.vector, OpticalSize::Size24, IconStyle::Outline);
            map.insert(
                site_name,
                format!(
                    r#"<svg class="{cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{inner}</svg>"#
                ),
            );
        }
        map
    });

    cache.get(name).map_or(FALLBACK, String::as_str)
}

/// Renders a showcase `<svg>` from the shared `Apache-2.0` vector IR across Trinity, UI, and File icons.
#[must_use]
pub fn showcase_icon(id: &str) -> Option<String> {
    use crate::file_icons::lookup_file_icon;
    use crate::ir::{IconStyle, OpticalSize, render_svg_inner};
    use crate::trinity_vectors::TRINITY_VECTORS;
    use crate::ui_icons::lookup_ui_icon;

    let bytes = TRINITY_VECTORS
        .iter()
        .find(|&&(_, name, _)| name == id)
        .map(|&(_, _, b)| b)
        .or_else(|| lookup_ui_icon(id).map(|s| s.vector))
        .or_else(|| lookup_file_icon(id).map(|s| s.vector))?;
    let inner = render_svg_inner(bytes, OpticalSize::Size24, IconStyle::Outline);
    Some(format!(
        r#"<svg class="icon icon--lg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{inner}</svg>"#
    ))
}

pub const ICON_NAMES: &[&str] = &[
    "check",
    "x",
    "shield",
    "shield-alert",
    "layers",
    "book-open",
    "gamepad-2",
    "search",
    "external-link",
    "github",
    "download",
    "sun",
    "moon",
    "sun-moon",
    "terminal",
    "cpu",
    "arrow-right",
    "palette",
    "file-text",
    "compass",
    "lock",
    "git-branch",
    "zap",
    "sparkles",
    "pause",
    "play",
    "chevron-right",
];
