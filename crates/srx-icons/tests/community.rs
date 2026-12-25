//! Verification tests for `srx-icons::community`, `ThemeRef`, `ThemePalette`,
//! `palette_for`, and `ThemeResolver::resolve_ref`.

use srx_icons::community::{
    COMMUNITY_COUNT, COMMUNITY_FAMILY_COUNT, COMMUNITY_SCHEMA_SHA256, COMMUNITY_SEEDS,
    COMMUNITY_TABLE_BYTES, CVD_SEMANTIC_OVERLAY, CommunityThemeId, ThemePalette, ThemeRef,
    palette_for,
};
use srx_icons::theme::{
    FAMILY_COUNT, ResolveInput, Rgba8, SAFETY_CAPSULES, STATIC_TABLE_BYTES, THEME_COUNT, ThemeId,
    ThemePolarity, ThemeResolver, ThemeSource, rgba8_to_rgb, spec_for,
};
use srx_icons::{contrast_ratio, relative_luminance};
use std::collections::BTreeSet;

fn linear_to_oklab(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    (
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    )
}

fn srgb_to_linear(u: u8) -> f64 {
    let c = f64::from(u) / 255.0;
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn delta_e_ok(a: Rgba8, b: Rgba8) -> f64 {
    let (l1, a1, b1) = linear_to_oklab(
        srgb_to_linear(a.r),
        srgb_to_linear(a.g),
        srgb_to_linear(a.b),
    );
    let (l2, a2, b2) = linear_to_oklab(
        srgb_to_linear(b.r),
        srgb_to_linear(b.g),
        srgb_to_linear(b.b),
    );
    ((l1 - l2).powi(2) + (a1 - a2).powi(2) + (b1 - b2).powi(2)).sqrt()
}

fn ratio(a: Rgba8, b: Rgba8) -> f64 {
    contrast_ratio(rgba8_to_rgb(a), rgba8_to_rgb(b))
}

#[test]
fn frozen_builtin_and_community_table_budgets() {
    assert_eq!(FAMILY_COUNT, 10);
    assert_eq!(THEME_COUNT, 22);
    const { assert!(STATIC_TABLE_BYTES < 20_480) };

    assert_eq!(COMMUNITY_FAMILY_COUNT, 20);
    assert_eq!(COMMUNITY_COUNT, 40);
    assert_eq!(COMMUNITY_SEEDS.len(), COMMUNITY_COUNT);
    assert_eq!(CVD_SEMANTIC_OVERLAY.len(), 2);
    assert_eq!(COMMUNITY_SCHEMA_SHA256.len(), 64);
    assert!(
        COMMUNITY_SCHEMA_SHA256
            .bytes()
            .all(|b| b.is_ascii_hexdigit())
    );
    const { assert!(COMMUNITY_TABLE_BYTES <= 8_192) };
    const { assert!(COMMUNITY_TABLE_BYTES <= 6_144) };
    assert_eq!(
        core::mem::size_of::<srx_icons::community::CommunitySeed>(),
        126
    );
    assert_eq!(ThemeRef::all_catalog().len(), THEME_COUNT + COMMUNITY_COUNT);

    // Ensure ThemePalette is Copy and stack-sized.
    let copy_check: ThemePalette = palette_for(ThemeRef::Community(CommunityThemeId::Nord), false);
    let copy_check2 = copy_check;
    assert_eq!(copy_check, copy_check2);
}

#[test]
fn zero_distortion_on_all_builtin_themes() {
    for id in ThemeId::ALL {
        for cvd_safe in [false, true] {
            let spec = spec_for(id, cvd_safe);
            let pal = palette_for(ThemeRef::Builtin(id), cvd_safe);
            assert_eq!(pal.polarity, spec.polarity);
            assert_eq!(pal.cvd_safe, spec.cvd_safe);
            assert_eq!(pal.is_high_contrast, spec.is_high_contrast);
            assert_eq!(pal.capsule_variant, spec.safety_idx);
            assert_eq!(pal.chrome, *spec.chrome());
            assert_eq!(pal.diff, *spec.diff());
            assert_eq!(pal.ansi, *spec.ansi());
            assert_eq!(pal.syntax, *spec.syntax());
            assert!(core::ptr::eq(pal.safety, spec.safety()));
        }
    }
}

#[test]
fn all_community_themes_meet_wcag_cvd_and_zone0_invariants() {
    let allowed_spdx = [
        "MIT",
        "Apache-2.0",
        "BSD-2-Clause",
        "BSD-3-Clause",
        "ISC",
        "Unlicense",
        "CC0-1.0",
    ];
    let excluded = [
        "zenburn",
        "modus",
        "dracula-pro",
        "monokai-pro",
        "cursor",
        "vercel",
        "opencode",
        "material",
    ];

    let mut checked = 0usize;
    for id in CommunityThemeId::ALL {
        assert!(
            allowed_spdx.contains(&id.spdx()),
            "disallowed SPDX `{}` for {}",
            id.spdx(),
            id.slug()
        );
        assert!(
            !excluded.contains(&id.slug()) && !excluded.contains(&id.family()),
            "excluded theme leaked: {}",
            id.slug()
        );
        assert!(id.upstream().starts_with("https://"));

        // Counterpart round-trip / validity check.
        let cp = id.counterpart();
        if cp == id {
            // Single-polarity flavor stays self-paired.
            assert_eq!(cp.counterpart(), id);
        } else {
            assert_ne!(
                cp.is_dark(),
                id.is_dark(),
                "counterpart polarity mismatch for {}",
                id.slug()
            );
        }

        for cvd_safe in [false, true] {
            checked += 1;
            let tref = ThemeRef::Community(id);
            let pal = palette_for(tref, cvd_safe);
            let chrome = pal.chrome();
            let diff = pal.diff();
            let syn = pal.syntax();
            let bg = chrome.bg_canvas;

            // Hoisted Zone-0 Safety Capsule pointer identity & anti-camouflage.
            let expected_cap = &SAFETY_CAPSULES[pal.capsule_variant.index()];
            assert!(core::ptr::eq(pal.safety, expected_cap));
            let halo = pal.safety.cedar.outer_halo();
            assert!(
                ratio(halo, bg) >= 3.0,
                "{} (cvd={cvd_safe}) outer_halo contrast < 3.0: {:.2}",
                id.slug(),
                ratio(halo, bg)
            );
            assert!(
                delta_e_ok(halo, bg) >= 0.08,
                "{} (cvd={cvd_safe}) outer_halo delta_e_ok < 0.08: {:.3}",
                id.slug(),
                delta_e_ok(halo, bg)
            );

            // Text & status contrast >= 4.5:1 against locked bg_canvas.
            for (name, fg) in [
                ("fg_primary", chrome.fg_primary),
                ("fg_secondary", chrome.fg_secondary),
                ("fg_muted", chrome.fg_muted),
                ("status_pass", chrome.status_pass),
                ("status_warn", chrome.status_warn),
                ("status_fail", chrome.status_fail),
                ("status_info", chrome.status_info),
                ("diff.add_fg", diff.add_fg),
                ("diff.del_fg", diff.del_fg),
                ("diff.change_fg", diff.change_fg),
                ("diff.conflict_fg", diff.conflict_fg),
                ("diff.hunk_fg", diff.hunk_fg),
                ("syn.keyword", syn.keyword),
                ("syn.keyword_control", syn.keyword_control),
                ("syn.function", syn.function),
                ("syn.function_builtin", syn.function_builtin),
                ("syn.type_name", syn.type_name),
                ("syn.type_builtin", syn.type_builtin),
                ("syn.string", syn.string),
                ("syn.string_escape", syn.string_escape),
                ("syn.number", syn.number),
                ("syn.constant", syn.constant),
                ("syn.comment", syn.comment),
                ("syn.comment_doc", syn.comment_doc),
                ("syn.operator", syn.operator),
                ("syn.punctuation", syn.punctuation),
                ("syn.variable", syn.variable),
                ("syn.variable_parameter", syn.variable_parameter),
                ("syn.property", syn.property),
                ("syn.attribute", syn.attribute),
                ("syn.macro_call", syn.macro_call),
                ("syn.tag", syn.tag),
            ] {
                let r = ratio(fg, bg);
                assert!(
                    r >= 4.49,
                    "{} (cvd={cvd_safe}) {name} contrast {r:.2} < 4.5",
                    id.slug()
                );
            }

            // accent_on_primary >= 4.5:1 against accent_primary.
            let ar = ratio(chrome.accent_on_primary, chrome.accent_primary);
            assert!(
                ar >= 4.49,
                "{} (cvd={cvd_safe}) accent_on_primary contrast {ar:.2} < 4.5",
                id.slug()
            );

            // UI borders & focus ring >= 3.0:1 against bg_canvas.
            for (name, fg) in [
                ("border_subtle", chrome.border_subtle),
                ("border_default", chrome.border_default),
                ("focus_ring", chrome.focus_ring),
            ] {
                let r = ratio(fg, bg);
                assert!(
                    r >= 2.99,
                    "{} (cvd={cvd_safe}) {name} contrast {r:.2} < 3.0",
                    id.slug()
                );
            }

            // Sanity polarity vs luminance.
            let lum = relative_luminance(rgba8_to_rgb(bg));
            if id.is_dark() {
                assert!(
                    lum < 0.2,
                    "dark theme {} has high bg luminance {lum:.3}",
                    id.slug()
                );
            } else {
                assert!(
                    lum > 0.5,
                    "light theme {} has low bg luminance {lum:.3}",
                    id.slug()
                );
            }
        }
    }
    assert_eq!(checked, 80);
}

#[test]
fn authentic_bg_canvas_hexes_are_locked_with_zero_drift() {
    let cases = [
        (
            CommunityThemeId::CatppuccinMocha,
            Rgba8::rgb(0x1E, 0x1E, 0x2E),
        ),
        (
            CommunityThemeId::CatppuccinLatte,
            Rgba8::rgb(0xEF, 0xF1, 0xF5),
        ),
        (CommunityThemeId::Nord, Rgba8::rgb(0x2E, 0x34, 0x40)),
        (CommunityThemeId::GruvboxDark, Rgba8::rgb(0x28, 0x28, 0x28)),
        (CommunityThemeId::GruvboxLight, Rgba8::rgb(0xFB, 0xF1, 0xC7)),
        (
            CommunityThemeId::SolarizedDark,
            Rgba8::rgb(0x00, 0x2B, 0x36),
        ),
        (
            CommunityThemeId::SolarizedLight,
            Rgba8::rgb(0xFD, 0xF6, 0xE3),
        ),
        (CommunityThemeId::FlexokiDark, Rgba8::rgb(0x10, 0x0F, 0x0F)),
        (CommunityThemeId::FlexokiLight, Rgba8::rgb(0xFF, 0xFC, 0xF0)),
        (CommunityThemeId::GithubDark, Rgba8::rgb(0x0D, 0x11, 0x17)),
        (CommunityThemeId::GithubLight, Rgba8::rgb(0xFF, 0xFF, 0xFF)),
        (CommunityThemeId::TokyoNight, Rgba8::rgb(0x1A, 0x1B, 0x26)),
        (CommunityThemeId::Vesper, Rgba8::rgb(0x10, 0x10, 0x10)),
        (CommunityThemeId::Poimandres, Rgba8::rgb(0x1B, 0x1E, 0x28)),
        (CommunityThemeId::Dracula, Rgba8::rgb(0x28, 0x2A, 0x36)),
        (CommunityThemeId::Monokai, Rgba8::rgb(0x27, 0x28, 0x22)),
    ];
    for (id, expected) in cases {
        let pal = palette_for(ThemeRef::Community(id), false);
        assert_eq!(
            pal.chrome().bg_canvas,
            expected,
            "bg_canvas drifted for {}",
            id.slug()
        );
    }
}

#[test]
fn aliases_catalog_uniqueness_and_resolve_ref_precedence() {
    // Catalog slugs are all unique and round-trip through from_slug.
    let mut seen = BTreeSet::new();
    for &tref in ThemeRef::all_catalog() {
        assert!(
            seen.insert(tref.slug()),
            "duplicate catalog slug {}",
            tref.slug()
        );
        assert_eq!(ThemeRef::from_slug(tref.slug()), Some(tref));
    }

    // Legacy TUI aliases.
    for (alias, expected) in [
        ("nord-frost", ThemeRef::Community(CommunityThemeId::Nord)),
        (
            "gruv-warm",
            ThemeRef::Community(CommunityThemeId::GruvboxDark),
        ),
        (
            "gruv-paper",
            ThemeRef::Community(CommunityThemeId::GruvboxLight),
        ),
        (
            "solar-dusk",
            ThemeRef::Community(CommunityThemeId::SolarizedDark),
        ),
        (
            "solar-dawn",
            ThemeRef::Community(CommunityThemeId::SolarizedLight),
        ),
        ("oled-night", ThemeRef::Builtin(ThemeId::ShunyaDark)),
    ] {
        assert_eq!(ThemeRef::from_slug(alias), Some(expected), "alias {alias}");
    }

    // Bare family aliases follow OS polarity.
    let cat_dark = ThemeResolver::resolve_ref(ResolveInput {
        cli_theme: Some("catppuccin"),
        os_prefers_dark: Some(true),
        ..ResolveInput::default()
    });
    assert_eq!(
        cat_dark.theme_ref,
        ThemeRef::Community(CommunityThemeId::CatppuccinMocha)
    );
    assert!(cat_dark.auto_polarity);
    assert_eq!(cat_dark.community_family, Some("catppuccin"));

    let cat_light = ThemeResolver::resolve_ref(ResolveInput {
        cli_theme: Some("catppuccin"),
        os_prefers_dark: Some(false),
        ..ResolveInput::default()
    });
    assert_eq!(
        cat_light.theme_ref,
        ThemeRef::Community(CommunityThemeId::CatppuccinLatte)
    );
    assert_eq!(cat_light.polarity, ThemePolarity::Light);

    // OS High Contrast overrides community theme when auto_hc = true.
    let hc = ThemeResolver::resolve_ref(ResolveInput {
        os_high_contrast: true,
        auto_hc: true,
        cli_theme: Some("dracula"),
        os_prefers_dark: Some(true),
        ..ResolveInput::default()
    });
    assert_eq!(hc.theme_ref, ThemeRef::Builtin(ThemeId::HcDark));
    assert_eq!(hc.source, ThemeSource::OsHighContrast);

    // auto_hc = false preserves community theme.
    let keep = ThemeResolver::resolve_ref(ResolveInput {
        os_high_contrast: true,
        auto_hc: false,
        cli_theme: Some("nord-frost"),
        explicit_cvd_safe: Some(true),
        ..ResolveInput::default()
    });
    assert_eq!(keep.theme_ref, ThemeRef::Community(CommunityThemeId::Nord));
    assert!(keep.cvd_safe);
    assert_eq!(keep.alias_resolved_from, Some("nord"));

    // OrgMdm lock overrides CLI/env/user.
    let locked = ThemeResolver::resolve_ref(ResolveInput {
        org_mdm_locked: Some("gruv-paper"),
        org_mdm_locked_cvd_safe: Some(true),
        cli_theme: Some("dracula"),
        explicit_cvd_safe: Some(false),
        ..ResolveInput::default()
    });
    assert_eq!(
        locked.theme_ref,
        ThemeRef::Community(CommunityThemeId::GruvboxLight)
    );
    assert_eq!(locked.source, ThemeSource::OrgMdm);
    assert!(locked.cvd_safe);

    // Unknown slug falls back safely.
    let unk = ThemeResolver::resolve_ref(ResolveInput {
        user_global: Some("monokai-pro"),
        os_prefers_dark: Some(false),
        ..ResolveInput::default()
    });
    assert_eq!(unk.theme_ref, ThemeRef::Builtin(ThemeId::SharbhLight));
    assert_eq!(unk.fallback_reason, Some("unknown_theme_slug"));
}

#[test]
fn zone1_scrim_alpha_min_palette_preserves_hc_oled_and_bounds_community() {
    use srx_icons::community::zone1_scrim_alpha_min_palette;

    for id in [ThemeId::HcDark, ThemeId::HcLight, ThemeId::ShunyaDark] {
        let pal = palette_for(ThemeRef::Builtin(id), false);
        assert_eq!(zone1_scrim_alpha_min_palette(&pal, 4.5), 1.0);
        assert_eq!(zone1_scrim_alpha_min_palette(&pal, 7.0), 1.0);
    }
    assert!(ThemeRef::Builtin(ThemeId::ShunyaDark).true_black_canvas());
    assert!(!ThemeRef::Community(CommunityThemeId::CatppuccinMocha).true_black_canvas());

    for cid in [CommunityThemeId::CatppuccinMocha, CommunityThemeId::Nord] {
        let pal = palette_for(ThemeRef::Community(cid), false);
        let a = zone1_scrim_alpha_min_palette(&pal, 4.5);
        assert!(
            (0.0..=1.0).contains(&a),
            "out-of-range scrim alpha for {}: {a}",
            cid.slug()
        );
    }
}
