//! Verified OSS community themes, unified `ThemeRef`, stack-allocated `ThemePalette`,
//! and zero-allocation `palette_for` / `resolve_ref` (`brand/community/*.toml`).
//!
//! Zero heap allocation, zero filesystem I/O, zero `std`, and `wasm32`-clean.

use crate::theme::{
    AnsiTokens, ChromeTokens, DiffTokens, OutputCapability, ResolveInput, Rgba8, SAFETY_CAPSULES,
    SafetyCapsuleSet, SafetyCapsuleVariant, SyntaxTokens, THEME_COUNT, ThemeFamily, ThemeId,
    ThemePolarity, ThemeResolver, ThemeSource, spec_for,
};

mod generated {
    #![allow(dead_code, clippy::redundant_static_lifetimes)]
    include!("../../../brand/generated/community.rs");
}

pub use generated::{
    COMMUNITY_COUNT, COMMUNITY_FAMILY_COUNT, COMMUNITY_SCHEMA_SHA256, COMMUNITY_SEEDS,
    COMMUNITY_TABLE_BYTES, CVD_SEMANTIC_OVERLAY, CommunitySeed, CommunityThemeId,
    CvdSemanticOverlay,
};

/// Unified theme identifier spanning frozen built-in themes and verified OSS community themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeRef {
    Builtin(ThemeId),
    Community(CommunityThemeId),
}

impl core::hash::Hash for ThemeRef {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
        match *self {
            Self::Builtin(id) => id.index().hash(state),
            Self::Community(id) => id.index().hash(state),
        }
    }
}

/// Complete catalog of built-in (`22`) and community theme references in canonical order.
pub const ALL_CATALOG: [ThemeRef; THEME_COUNT + COMMUNITY_COUNT] = {
    let mut out = [ThemeRef::Builtin(ThemeId::SharbhDark); THEME_COUNT + COMMUNITY_COUNT];
    let mut i = 0;
    while i < THEME_COUNT {
        out[i] = ThemeRef::Builtin(ThemeId::ALL[i]);
        i += 1;
    }
    let mut j = 0;
    while j < COMMUNITY_COUNT {
        out[THEME_COUNT + j] = ThemeRef::Community(CommunityThemeId::ALL[j]);
        j += 1;
    }
    out
};

impl ThemeRef {
    /// Returns the static catalog slice of all built-in and community themes.
    #[must_use]
    pub const fn all_catalog() -> &'static [ThemeRef] {
        &ALL_CATALOG
    }

    /// Returns the canonical kebab-case slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Builtin(id) => id.slug(),
            Self::Community(id) => id.slug(),
        }
    }

    /// Returns the theme polarity (`Dark` or `Light`).
    #[must_use]
    pub const fn polarity(self) -> ThemePolarity {
        match self {
            Self::Builtin(id) => id.polarity(),
            Self::Community(id) => {
                if id.is_dark() {
                    ThemePolarity::Dark
                } else {
                    ThemePolarity::Light
                }
            }
        }
    }

    /// Returns `true` for dark themes.
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self.polarity(), ThemePolarity::Dark)
    }

    /// Returns `true` only for built-in high-contrast baselines (`hc-dark`, `hc-light`).
    #[must_use]
    pub const fn is_high_contrast(self) -> bool {
        match self {
            Self::Builtin(id) => id.is_high_contrast(),
            Self::Community(_) => false,
        }
    }

    /// Returns `true` only for built-in true-black OLED themes (`shunya-dark`).
    #[must_use]
    pub const fn true_black_canvas(self) -> bool {
        match self {
            Self::Builtin(id) => id.true_black_canvas(),
            Self::Community(_) => false,
        }
    }

    /// Returns the OS day/night counterpart theme.
    #[must_use]
    pub const fn counterpart(self) -> Self {
        match self {
            Self::Builtin(id) => Self::Builtin(id.counterpart()),
            Self::Community(id) => Self::Community(id.counterpart()),
        }
    }

    /// Returns the hoisted Zone-0 Safety Capsule variant for this theme.
    #[must_use]
    pub const fn capsule_variant(self) -> SafetyCapsuleVariant {
        match self {
            Self::Builtin(id) => id.capsule_variant(),
            Self::Community(id) => {
                if id.is_dark() {
                    SafetyCapsuleVariant::Dark
                } else {
                    SafetyCapsuleVariant::Light
                }
            }
        }
    }

    /// Maps legacy TUI and convenience aliases to canonical `ThemeRef` targets.
    fn resolve_alias(raw: &str, os_prefers_dark: bool) -> Option<(Self, &'static str, bool)> {
        let (target, slug, auto_pol) = match raw {
            // Legacy TUI aliases
            "nord-frost" => (Self::Community(CommunityThemeId::Nord), "nord", false),
            "gruv-warm" => (
                Self::Community(CommunityThemeId::GruvboxDark),
                "gruvbox-dark",
                false,
            ),
            "gruv-paper" => (
                Self::Community(CommunityThemeId::GruvboxLight),
                "gruvbox-light",
                false,
            ),
            "solar-dusk" => (
                Self::Community(CommunityThemeId::SolarizedDark),
                "solarized-dark",
                false,
            ),
            "solar-dawn" => (
                Self::Community(CommunityThemeId::SolarizedLight),
                "solarized-light",
                false,
            ),
            "oled-night" => (Self::Builtin(ThemeId::ShunyaDark), "shunya-dark", false),
            // Convenience community aliases
            "rose-pine-main" => (
                Self::Community(CommunityThemeId::RosePine),
                "rose-pine",
                false,
            ),
            "rosepine" => {
                let id = CommunityThemeId::from_family_slug("rosepine", os_prefers_dark)?;
                (Self::Community(id), id.slug(), true)
            }
            "tokyo-night" => {
                let id = CommunityThemeId::from_family_slug("tokyonight", os_prefers_dark)?;
                (Self::Community(id), id.slug(), true)
            }
            "tokyo-night-night" => (
                Self::Community(CommunityThemeId::TokyoNight),
                "tokyo-night",
                false,
            ),
            "one-dark-default" => (
                Self::Community(CommunityThemeId::OneDark),
                "one-dark",
                false,
            ),
            "github-dark-default" => (
                Self::Community(CommunityThemeId::GithubDark),
                "github-dark",
                false,
            ),
            "github-light-default" => (
                Self::Community(CommunityThemeId::GithubLight),
                "github-light",
                false,
            ),
            "synthwave-84" => (
                Self::Community(CommunityThemeId::Synthwave84),
                "synthwave84",
                false,
            ),
            "night-owl" => (
                Self::Community(CommunityThemeId::Nightowl),
                "nightowl",
                false,
            ),
            _ => {
                // Exact bare community family slugs (e.g., "catppuccin", "ayu", "gruvbox", ...).
                // Note: "tokyo-night" is handled above because its slug matches the dark variant.
                let id = CommunityThemeId::from_family_slug(raw, os_prefers_dark)?;
                (Self::Community(id), id.slug(), true)
            }
        };
        Some((target, slug, auto_pol))
    }

    /// Parses a built-in slug, community flavor slug, bare family alias, or legacy TUI alias.
    /// Prefers dark polarity for dual-polarity bare family aliases.
    #[must_use]
    pub fn from_slug(raw: &str) -> Option<Self> {
        Self::from_slug_with_polarity(raw, true)
    }

    /// Parses a slug or alias while applying `os_prefers_dark` to bare family aliases.
    #[must_use]
    pub fn from_slug_with_polarity(raw: &str, os_prefers_dark: bool) -> Option<Self> {
        if let Some(id) = ThemeId::from_slug(raw) {
            return Some(Self::Builtin(id));
        }
        if let Some(id) = CommunityThemeId::from_slug(raw) {
            return Some(Self::Community(id));
        }
        if let Some((target, _, _)) = Self::resolve_alias(raw, os_prefers_dark) {
            return Some(target);
        }
        let (builtin, _, _, _, _) = ThemeResolver::parse_slug_detailed(raw, os_prefers_dark);
        builtin.map(Self::Builtin)
    }
}

/// Complete materialized theme palette returned by value on the stack (zero heap allocation).
/// Always hoists Zone-0 `SAFETY_CAPSULES[capsule_variant]` without duplicating capsule data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    pub theme_ref: ThemeRef,
    pub polarity: ThemePolarity,
    pub cvd_safe: bool,
    pub is_high_contrast: bool,
    pub capsule_variant: SafetyCapsuleVariant,
    pub chrome: ChromeTokens,
    pub diff: DiffTokens,
    pub ansi: AnsiTokens,
    pub syntax: SyntaxTokens,
    pub safety: &'static SafetyCapsuleSet,
}

impl ThemePalette {
    #[must_use]
    pub const fn is_dark(&self) -> bool {
        matches!(self.polarity, ThemePolarity::Dark)
    }

    #[must_use]
    pub const fn chrome(&self) -> &ChromeTokens {
        &self.chrome
    }

    #[must_use]
    pub const fn diff(&self) -> &DiffTokens {
        &self.diff
    }

    #[must_use]
    pub const fn ansi(&self) -> &AnsiTokens {
        &self.ansi
    }

    #[must_use]
    pub const fn syntax(&self) -> &SyntaxTokens {
        &self.syntax
    }

    #[must_use]
    pub const fn safety(&self) -> &'static SafetyCapsuleSet {
        self.safety
    }
}

const fn rgb(c: [u8; 3]) -> Rgba8 {
    Rgba8::rgb(c[0], c[1], c[2])
}

const fn rgba(c: [u8; 3], a: u8) -> Rgba8 {
    Rgba8::rgba(c[0], c[1], c[2], a)
}

/// Materializes the complete `ThemePalette` for `(theme_ref, cvd_safe)` on the stack with
/// zero heap allocation and zero distortion for frozen built-in themes.
#[must_use]
pub const fn palette_for(theme_ref: ThemeRef, cvd_safe: bool) -> ThemePalette {
    match theme_ref {
        ThemeRef::Builtin(id) => {
            let spec = spec_for(id, cvd_safe);
            ThemePalette {
                theme_ref,
                polarity: spec.polarity,
                cvd_safe: spec.cvd_safe,
                is_high_contrast: spec.is_high_contrast,
                capsule_variant: spec.safety_idx,
                chrome: *spec.chrome(),
                diff: *spec.diff(),
                ansi: *spec.ansi(),
                syntax: *spec.syntax(),
                safety: spec.safety(),
            }
        }
        ThemeRef::Community(id) => {
            let seed = &COMMUNITY_SEEDS[id.index()];
            let is_dark = seed.polarity == 0;
            let polarity = if is_dark {
                ThemePolarity::Dark
            } else {
                ThemePolarity::Light
            };
            let capsule_variant = if is_dark {
                SafetyCapsuleVariant::Dark
            } else {
                SafetyCapsuleVariant::Light
            };

            let status_pass = if cvd_safe {
                rgb(seed.cvd_status_pass)
            } else {
                rgb(seed.status_pass)
            };
            let status_warn = if cvd_safe {
                rgb(seed.cvd_status_warn)
            } else {
                rgb(seed.status_warn)
            };
            let status_fail = if cvd_safe {
                rgb(seed.cvd_status_fail)
            } else {
                rgb(seed.status_fail)
            };
            let status_info = if cvd_safe {
                rgb(seed.cvd_status_info)
            } else {
                rgb(seed.status_info)
            };

            let diff_add_bg = if cvd_safe {
                rgba(seed.cvd_diff_add_bg, 41)
            } else {
                rgba(seed.status_pass, 41)
            };
            let diff_add_fg = if cvd_safe {
                rgb(seed.cvd_diff_add_fg)
            } else {
                rgb(seed.status_pass)
            };
            let diff_del_fg = if cvd_safe {
                rgb(seed.cvd_diff_del_fg)
            } else {
                rgb(seed.status_fail)
            };
            let diff_change_fg = if cvd_safe {
                rgb(seed.cvd_diff_change_fg)
            } else {
                rgb(seed.status_warn)
            };

            let bg_canvas = rgb(seed.bg_canvas);
            let fg_primary = rgb(seed.fg_primary);
            let fg_secondary = rgb(seed.fg_secondary);
            let fg_muted = rgb(seed.fg_muted);
            let border_default = rgb(seed.border_default);
            let accent_primary = rgb(seed.accent_primary);

            let chrome = ChromeTokens {
                bg_canvas,
                bg_recessed: rgb(seed.bg_recessed),
                bg_elevated: rgb(seed.bg_elevated),
                bg_overlay: rgb(seed.bg_overlay),
                bg_hover: rgba(seed.bg_hover, 89),
                bg_selection: rgba(seed.bg_selection, 115),
                fg_primary,
                fg_secondary,
                fg_muted,
                fg_inverse: bg_canvas,
                fg_disabled: fg_muted,
                border_subtle: rgb(seed.border_subtle),
                border_default,
                focus_ring: rgb(seed.focus_ring),
                focus_ring_outer: bg_canvas,
                accent_primary,
                accent_on_primary: rgb(seed.accent_on_primary),
                status_pass,
                status_warn,
                status_fail,
                status_info,
                mermaid_bg: rgb(seed.bg_elevated),
                mermaid_fg: fg_primary,
                mermaid_edge: border_default,
                mermaid_accent: accent_primary,
            };

            let diff = DiffTokens {
                add_bg: diff_add_bg,
                add_fg: diff_add_fg,
                add_word_bg: rgba(seed.status_pass, 71),
                add_gutter: status_pass,
                del_bg: rgba(seed.status_fail, 41),
                del_fg: diff_del_fg,
                del_word_bg: rgba(seed.status_fail, 71),
                del_gutter: status_fail,
                change_bg: rgba(seed.status_warn, 41),
                change_fg: diff_change_fg,
                change_word_bg: rgba(seed.status_warn, 71),
                change_gutter: status_warn,
                conflict_bg: rgba(seed.syn_constant, 51),
                conflict_fg: rgb(seed.syn_constant),
                conflict_word_bg: rgba(seed.syn_constant, 77),
                conflict_gutter: rgb(seed.syn_constant),
                hunk_bg: rgba(seed.status_info, 41),
                hunk_fg: rgb(seed.status_info),
            };

            let palette16 = [
                if is_dark { bg_canvas } else { fg_primary },
                rgb(seed.status_fail),
                rgb(seed.status_pass),
                rgb(seed.status_warn),
                rgb(seed.status_info),
                rgb(seed.syn_constant),
                rgb(seed.syn_function),
                fg_secondary,
                fg_muted,
                rgb(seed.syn_tag),
                rgb(seed.syn_string),
                rgb(seed.syn_type),
                accent_primary,
                rgb(seed.syn_keyword),
                rgb(seed.syn_operator),
                if is_dark { fg_primary } else { bg_canvas },
            ];

            let ansi = AnsiTokens {
                palette16,
                palette256_indices: seed.ansi256_indices,
                terminal_bg: bg_canvas,
                terminal_fg: fg_primary,
                cursor_bg: rgb(seed.focus_ring),
                cursor_fg: bg_canvas,
                selection_bg: rgb(seed.bg_selection),
                role_pass: 2,
                role_warn: 3,
                role_fail: 1,
                role_info: 4,
                role_accent: 3,
                role_muted: 8,
                role_tainted: 1,
                role_diff_add: 2,
                role_diff_del: 1,
                role_diff_change: 3,
                role_hunk: 6,
                role_selection: -1,
            };

            let syntax = SyntaxTokens {
                keyword: rgb(seed.syn_keyword),
                keyword_control: rgb(seed.syn_keyword),
                function: rgb(seed.syn_function),
                function_builtin: rgb(seed.status_info),
                type_name: rgb(seed.syn_type),
                type_builtin: rgb(seed.status_warn),
                string: rgb(seed.syn_string),
                string_escape: rgb(seed.status_pass),
                number: rgb(seed.syn_number),
                constant: rgb(seed.syn_constant),
                comment: rgb(seed.syn_comment),
                comment_doc: fg_secondary,
                operator: rgb(seed.syn_operator),
                punctuation: fg_muted,
                variable: fg_primary,
                variable_parameter: rgb(seed.syn_number),
                property: rgb(seed.status_info),
                attribute: rgb(seed.syn_type),
                macro_call: rgb(seed.syn_macro),
                tag: rgb(seed.syn_tag),
            };

            ThemePalette {
                theme_ref,
                polarity,
                cvd_safe,
                is_high_contrast: false,
                capsule_variant,
                chrome,
                diff,
                ansi,
                syntax,
                safety: &SAFETY_CAPSULES[capsule_variant.index()],
            }
        }
    }
}

/// Computes the minimum linear-light Zone-1 scrim alpha guaranteeing `target_contrast`
/// against both `#000000` and `#FFFFFF` backdrops for any built-in or community palette.
#[must_use]
pub fn zone1_scrim_alpha_min_palette(palette: &ThemePalette, target_contrast: f64) -> f64 {
    if palette.is_high_contrast || palette.theme_ref.true_black_canvas() {
        return 1.0;
    }
    let chrome = palette.chrome();
    crate::theme::solve_scrim_alpha_min_rgb(chrome.fg_primary, chrome.bg_elevated, target_contrast)
}

/// Resolved unified theme output spanning built-in and community catalogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedThemeRef {
    pub theme_ref: ThemeRef,
    pub palette: ThemePalette,
    pub cvd_safe: bool,
    pub source: ThemeSource,
    pub family: Option<ThemeFamily>,
    pub community_family: Option<&'static str>,
    pub polarity: ThemePolarity,
    pub auto_polarity: bool,
    pub capsule_variant: SafetyCapsuleVariant,
    pub alias_resolved_from: Option<&'static str>,
    pub deprecated_alias: bool,
    pub fallback_reason: Option<&'static str>,
}

/// Resolves a unified `ThemeRef` using the frozen 3-axis precedence ladder.
pub fn resolve_ref(input: ResolveInput<'_>) -> ResolvedThemeRef {
    let prefers_dark = input.os_prefers_dark.unwrap_or(true);
    let os_default = ThemeRef::Builtin(if prefers_dark {
        ThemeId::SharbhDark
    } else {
        ThemeId::SharbhLight
    });
    let effective_auto_hc = input.org_mdm_locked_auto_hc.unwrap_or(input.auto_hc);

    let mut deprecated_alias = false;
    let mut fallback_reason: Option<&'static str> = None;
    let mut cvd_from_preset = false;
    let mut auto_polarity = false;
    let mut alias_resolved_from: Option<&'static str> = None;

    let parse_one = |raw: &str,
                     dep: &mut bool,
                     cvd: &mut bool,
                     auto_p: &mut bool,
                     alias: &mut Option<&'static str>,
                     fb: &mut Option<&'static str>|
     -> ThemeRef {
        if let Some(id) = ThemeId::from_slug(raw) {
            return ThemeRef::Builtin(id);
        }
        if let Some(id) = CommunityThemeId::from_slug(raw) {
            return ThemeRef::Community(id);
        }
        if let Some((target, target_slug, is_auto)) = ThemeRef::resolve_alias(raw, prefers_dark) {
            *alias = Some(target_slug);
            if is_auto {
                *auto_p = true;
            }
            return target;
        }
        let (id, is_dep, is_cvd, is_auto, target_alias) =
            ThemeResolver::parse_slug_detailed(raw, prefers_dark);
        if is_dep {
            *dep = true;
        }
        if is_auto {
            *auto_p = true;
        }
        if target_alias.is_some() {
            *alias = target_alias;
        }
        if is_cvd {
            *cvd = true;
            return os_default;
        }
        match id {
            Some(found) => ThemeRef::Builtin(found),
            None => {
                *fb = Some("unknown_theme_slug");
                *auto_p = true;
                os_default
            }
        }
    };

    let requested_non_hc = input
        .cli_theme
        .or(input.env_srx_theme)
        .or(input.user_global)
        .or(input.org_mdm_default);

    let (chosen_ref, source) = if let Some(raw) = input.org_mdm_locked {
        (
            parse_one(
                raw,
                &mut deprecated_alias,
                &mut cvd_from_preset,
                &mut auto_polarity,
                &mut alias_resolved_from,
                &mut fallback_reason,
            ),
            ThemeSource::OrgMdm,
        )
    } else if input.os_high_contrast && effective_auto_hc {
        let explicit_hc = requested_non_hc.and_then(|raw| {
            let (id, dep, _cvd, _auto, alias) =
                ThemeResolver::parse_slug_detailed(raw, prefers_dark);
            match id {
                Some(ThemeId::HcDark) => Some((ThemeId::HcDark, dep, alias)),
                Some(ThemeId::HcLight) => Some((ThemeId::HcLight, dep, alias)),
                _ => None,
            }
        });
        if let Some((hc_id, dep, alias)) = explicit_hc {
            deprecated_alias = dep;
            alias_resolved_from = alias;
            (ThemeRef::Builtin(hc_id), ThemeSource::OsHighContrast)
        } else {
            auto_polarity = true;
            let hc_id = if prefers_dark {
                ThemeId::HcDark
            } else {
                ThemeId::HcLight
            };
            (ThemeRef::Builtin(hc_id), ThemeSource::OsHighContrast)
        }
    } else if let Some(raw) = input.cli_theme {
        (
            parse_one(
                raw,
                &mut deprecated_alias,
                &mut cvd_from_preset,
                &mut auto_polarity,
                &mut alias_resolved_from,
                &mut fallback_reason,
            ),
            ThemeSource::CliFlag,
        )
    } else if let Some(raw) = input.env_srx_theme {
        (
            parse_one(
                raw,
                &mut deprecated_alias,
                &mut cvd_from_preset,
                &mut auto_polarity,
                &mut alias_resolved_from,
                &mut fallback_reason,
            ),
            ThemeSource::EnvVar,
        )
    } else if let Some(raw) = input.user_global {
        (
            parse_one(
                raw,
                &mut deprecated_alias,
                &mut cvd_from_preset,
                &mut auto_polarity,
                &mut alias_resolved_from,
                &mut fallback_reason,
            ),
            ThemeSource::UserGlobal,
        )
    } else if let Some(raw) = input.org_mdm_default {
        (
            parse_one(
                raw,
                &mut deprecated_alias,
                &mut cvd_from_preset,
                &mut auto_polarity,
                &mut alias_resolved_from,
                &mut fallback_reason,
            ),
            ThemeSource::OrgMdm,
        )
    } else {
        auto_polarity = true;
        (os_default, ThemeSource::SystemDefault)
    };

    let cvd_safe = input
        .org_mdm_locked_cvd_safe
        .or(input.explicit_cvd_safe)
        .unwrap_or(cvd_from_preset);
    let palette = palette_for(chosen_ref, cvd_safe);
    let (family, community_family) = match chosen_ref {
        ThemeRef::Builtin(id) => (id.family(), None),
        ThemeRef::Community(id) => (None, Some(id.family())),
    };

    ResolvedThemeRef {
        theme_ref: chosen_ref,
        palette,
        cvd_safe,
        source,
        family,
        community_family,
        polarity: chosen_ref.polarity(),
        auto_polarity,
        capsule_variant: chosen_ref.capsule_variant(),
        alias_resolved_from,
        deprecated_alias,
        fallback_reason,
    }
}

/// Projects one community or built-in ANSI role index respecting `OutputCapability`.
#[must_use]
pub const fn project_palette_role(
    role_idx: i8,
    truecolor: Rgba8,
    idx256: u8,
    cap: OutputCapability,
) -> crate::theme::AnsiColor {
    AnsiTokens::project_role(role_idx, truecolor, idx256, cap)
}
