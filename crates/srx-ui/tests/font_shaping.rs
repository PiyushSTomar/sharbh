//! Independent OpenType verification using real `skrifa` and `harfrust` (HarfBuzz).
//!
//! Verifies all 14 canonical Sharbh clean-room Apache-2.0 Nerd Font binaries emitted by `srx-font`:
//! - `GDEF` v1.0 `ClassDefFormat2`, `GSUB`, `GPOS`, vertical metrics, and glyph outlines via `skrifa`
//! - Latin kerning (`GPOS` `kern`), coding ligatures (`calt`/`liga`), and PUA/astral icon advances via `harfrust`
//! - Devanagari Indic `dev2` shaping (`rphf` Repha reordering, `blwf`/`vatu` Rakar, `akhn`, `half`, `cjct`, `GPOS` `mark`) via `harfrust`

use harfrust::{GlyphBuffer, ShapeOptions, ShaperData, UnicodeBuffer};
use skrifa::raw::TableProvider;
use skrifa::{FontRef as SkrifaFont, GlyphId, GlyphNames, MetadataProvider};
use srx_font::{MONO_ADVANCE, NORMAL_ICON_ADVANCE, build_all_variants};
use std::collections::HashMap;

fn shape(bytes: &[u8], text: &str) -> GlyphBuffer {
    let font = harfrust::FontRef::new(bytes).unwrap_or_else(|e| panic!("harfrust FontRef: {e}"));
    let data = ShaperData::new(&font);
    let shaper = data.shaper(&font).build();
    let mut buf = UnicodeBuffer::new();
    buf.push_str(text);
    buf.guess_segment_properties();
    shaper.shape(buf, ShapeOptions::default())
}

fn glyph_name_map(bytes: &[u8]) -> HashMap<String, u32> {
    let font = SkrifaFont::new(bytes).unwrap_or_else(|e| panic!("skrifa FontRef: {e}"));
    let names = GlyphNames::new(&font);
    let num_glyphs = font
        .maxp()
        .map(|m| m.num_glyphs())
        .unwrap_or_else(|e| panic!("maxp: {e}"));
    let mut out = HashMap::with_capacity(usize::from(num_glyphs));
    for gid in 0..num_glyphs {
        let g = GlyphId::new(u32::from(gid));
        if let Some(name) = names.get(g) {
            out.insert(name.as_str().to_owned(), u32::from(gid));
        }
    }
    out
}

fn shaped_names(bytes: &[u8], buf: &GlyphBuffer) -> Vec<String> {
    let font = SkrifaFont::new(bytes).unwrap_or_else(|e| panic!("skrifa FontRef: {e}"));
    let names = GlyphNames::new(&font);
    buf.glyph_infos()
        .iter()
        .map(|info| {
            names.get(GlyphId::new(info.glyph_id)).map_or_else(
                || format!("gid{}", info.glyph_id),
                |n| n.as_str().to_owned(),
            )
        })
        .collect()
}

#[test]
fn skrifa_parses_all_14_variants_gdef_gsub_gpos_and_outlines() {
    let variants = build_all_variants().unwrap_or_else(|e| panic!("build_all_variants: {e}"));
    assert_eq!(variants.len(), 14);

    for v in &variants {
        let font = SkrifaFont::new(&v.bytes)
            .unwrap_or_else(|e| panic!("{}: skrifa FontRef failed: {e}", v.spec.filename));
        let head = font
            .head()
            .unwrap_or_else(|e| panic!("{}: head: {e}", v.spec.filename));
        let _hhea = font
            .hhea()
            .unwrap_or_else(|e| panic!("{}: hhea: {e}", v.spec.filename));
        let maxp = font
            .maxp()
            .unwrap_or_else(|e| panic!("{}: maxp: {e}", v.spec.filename));
        let _os2 = font
            .os2()
            .unwrap_or_else(|e| panic!("{}: OS/2: {e}", v.spec.filename));
        let _post = font
            .post()
            .unwrap_or_else(|e| panic!("{}: post: {e}", v.spec.filename));
        let _cmap = font
            .cmap()
            .unwrap_or_else(|e| panic!("{}: cmap: {e}", v.spec.filename));
        let gdef = font
            .gdef()
            .unwrap_or_else(|e| panic!("{}: GDEF: {e}", v.spec.filename));
        let class_def = gdef
            .glyph_class_def()
            .unwrap_or_else(|| panic!("{}: missing GDEF glyph_class_def", v.spec.filename))
            .unwrap_or_else(|e| panic!("{}: invalid GDEF glyph_class_def: {e}", v.spec.filename));

        assert_eq!(head.units_per_em(), 2048, "{}", v.spec.filename);
        assert_eq!(
            maxp.num_glyphs(),
            v.audit.glyph_count,
            "{}",
            v.spec.filename
        );

        let charmap = font.charmap();
        let outlines = font.outline_glyphs();
        for cp in [0xE900u32, 0xF1617u32] {
            let gid = charmap
                .map(cp)
                .unwrap_or_else(|| panic!("{}: missing U+{cp:04X}", v.spec.filename));
            assert_eq!(
                class_def.get(skrifa::GlyphId16::new(gid.to_u32() as u16)),
                1,
                "{}",
                v.spec.filename
            );
            assert!(
                outlines.get(gid).is_some(),
                "{}: missing outline for U+{cp:04X}",
                v.spec.filename
            );
        }

        if v.spec.include_latin {
            let _gsub = font
                .gsub()
                .unwrap_or_else(|e| panic!("{}: GSUB: {e}", v.spec.filename));
            let _gpos = font
                .gpos()
                .unwrap_or_else(|e| panic!("{}: GPOS: {e}", v.spec.filename));
            let names = glyph_name_map(&v.bytes);

            for ch in ['A', 'श'] {
                let gid = charmap
                    .map(ch)
                    .unwrap_or_else(|| panic!("{}: missing `{ch}`", v.spec.filename));
                assert_eq!(
                    class_def.get(skrifa::GlyphId16::new(gid.to_u32() as u16)),
                    1,
                    "{}",
                    v.spec.filename
                );
                assert!(
                    outlines.get(gid).is_some(),
                    "{}: missing outline for `{ch}`",
                    v.spec.filename
                );
            }
            for cp in [0x0902u32, 0x094Du32] {
                let gid = charmap
                    .map(cp)
                    .unwrap_or_else(|| panic!("{}: missing mark U+{cp:04X}", v.spec.filename));
                assert_eq!(
                    class_def.get(skrifa::GlyphId16::new(gid.to_u32() as u16)),
                    3,
                    "{}: expected Mark class for U+{cp:04X}",
                    v.spec.filename
                );
            }
            for mark_name in ["deva_repha", "deva_rakar"] {
                let gid = *names
                    .get(mark_name)
                    .unwrap_or_else(|| panic!("{}: missing glyph {mark_name}", v.spec.filename));
                assert_eq!(
                    class_def.get(skrifa::GlyphId16::new(gid as u16)),
                    3,
                    "{}: expected Mark class for {mark_name}",
                    v.spec.filename
                );
            }
            for lig_name in ["deva_kssa", "deva_tra", "deva_gra", "deva_ta_half"] {
                let gid = *names
                    .get(lig_name)
                    .unwrap_or_else(|| panic!("{}: missing glyph {lig_name}", v.spec.filename));
                assert_eq!(
                    class_def.get(skrifa::GlyphId16::new(gid as u16)),
                    2,
                    "{}: expected Ligature class for {lig_name}",
                    v.spec.filename
                );
            }
            let wide_gid = *names
                .get("deva_matra_i_wide")
                .unwrap_or_else(|| panic!("{}: missing deva_matra_i_wide", v.spec.filename));
            assert_eq!(
                class_def.get(skrifa::GlyphId16::new(wide_gid as u16)),
                1,
                "{}: expected Base class for deva_matra_i_wide",
                v.spec.filename
            );
        }
    }
}

#[test]
fn harfrust_verifies_latin_kerning_and_coding_ligatures() {
    let variants = build_all_variants().unwrap_or_else(|e| panic!("build_all_variants: {e}"));
    let normal = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhNerdFont-Regular.ttf"));
    let mono = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFont-Regular.ttf"));
    let strict = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFontMono-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFontMono-Regular.ttf"));

    // Proportional Latin kerning via GPOS PairPosFormat1 (`kern`).
    for (pair, expected_delta) in [("AV", -115i32), ("To", -75i32), ("Yo", -85i32)] {
        let mut chars = pair.chars();
        let c0 = chars.next().unwrap_or('A').to_string();
        let c1 = chars.next().unwrap_or('V').to_string();
        let sep_adv = shape(&normal.bytes, &c0)
            .glyph_positions()
            .iter()
            .map(|p| p.x_advance)
            .sum::<i32>()
            + shape(&normal.bytes, &c1)
                .glyph_positions()
                .iter()
                .map(|p| p.x_advance)
                .sum::<i32>();
        let pair_adv = shape(&normal.bytes, pair)
            .glyph_positions()
            .iter()
            .map(|p| p.x_advance)
            .sum::<i32>();
        assert_eq!(
            pair_adv - sep_adv,
            expected_delta,
            "unexpected GPOS kern delta for `{pair}`"
        );
    }

    // Rust & Shulni coding ligatures collapse to 1 non-.notdef glyph in both Mono variants.
    for v in [mono, strict] {
        for seq in ["===", "->", "|>", "<->", "..=", "::", "!="] {
            let shaped = shape(&v.bytes, seq);
            assert_eq!(
                shaped.glyph_infos().len(),
                1,
                "{}: expected `{seq}` to shape to 1 ligature glyph, got {:?}",
                v.spec.filename,
                shaped_names(&v.bytes, &shaped)
            );
            assert_ne!(
                shaped.glyph_infos()[0].glyph_id,
                0,
                "{}: `{seq}` shaped to .notdef",
                v.spec.filename
            );
        }
    }

    // PUA + Plane-15 astral icons shape to non-.notdef glyphs with exact advances.
    let pua = "\u{E900}\u{E936}\u{F1617}";
    for (v, expected_adv) in [
        (normal, i32::from(NORMAL_ICON_ADVANCE)),
        (strict, i32::from(MONO_ADVANCE)),
    ] {
        let shaped = shape(&v.bytes, pua);
        assert_eq!(shaped.glyph_infos().len(), 3, "{}", v.spec.filename);
        for (info, pos) in shaped
            .glyph_infos()
            .iter()
            .zip(shaped.glyph_positions().iter())
        {
            assert_ne!(info.glyph_id, 0, "{}", v.spec.filename);
            assert_eq!(pos.x_advance, expected_adv, "{}", v.spec.filename);
        }
    }
}

#[test]
fn harfrust_shapes_devanagari_repha_rakar_conjuncts_half_and_marks() {
    let variants = build_all_variants().unwrap_or_else(|e| panic!("build_all_variants: {e}"));
    let normal = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhNerdFont-Regular.ttf"));
    let mono = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFont-Regular.ttf"));

    for v in [normal, mono] {
        let label = v.spec.filename;

        // 1. Repha (`rphf`) + Indic reordering + GPOS `mark` positioning.
        for (word, expected) in [
            ("शर्भ", vec!["deva_sha", "deva_bha", "deva_repha"]),
            ("धर्म", vec!["deva_dha", "deva_ma", "deva_repha"]),
            ("कर्म", vec!["deva_ka", "deva_ma", "deva_repha"]),
        ] {
            let shaped = shape(&v.bytes, word);
            let names = shaped_names(&v.bytes, &shaped);
            assert_eq!(names, expected, "{label}: `{word}`");
            let repha_pos = &shaped.glyph_positions()[2];
            assert_eq!(repha_pos.x_advance, 0, "{label}: `{word}` repha advance");
            assert_ne!(
                repha_pos.x_offset, 0,
                "{label}: `{word}` expected GPOS mark x_offset on deva_repha"
            );
        }

        // 2. Sculpted Rakar conjuncts (`blwf` -> `vatu`).
        for (cluster, expected_name) in [
            ("त्र", "deva_tra"),
            ("प्र", "deva_pra"),
            ("क्र", "deva_kra"),
            ("श्र", "deva_shra"),
            ("द्र", "deva_dra"),
            ("ग्र", "deva_gra"),
            ("ब्र", "deva_bra"),
            ("भ्र", "deva_bhra"),
        ] {
            let shaped = shape(&v.bytes, cluster);
            let names = shaped_names(&v.bytes, &shaped);
            assert_eq!(names, vec![expected_name], "{label}: `{cluster}`");
        }

        // 3. Universal `blwf` subjoined `deva_rakar` + GPOS `mark` positioning on `म्र`.
        let mra = shape(&v.bytes, "म्र");
        let mra_names = shaped_names(&v.bytes, &mra);
        assert_eq!(mra_names, vec!["deva_ma", "deva_rakar"], "{label}: `म्र`");
        assert_eq!(mra.glyph_positions()[1].x_advance, 0, "{label}: `म्र`");
        assert_ne!(mra.glyph_positions()[1].x_offset, 0, "{label}: `म्र`");

        // 4. Akhand (`akhn`) and non-rakar conjuncts (`cjct`).
        for (cluster, expected_name) in [
            ("क्ष", "deva_kssa"),
            ("ज्ञ", "deva_jna"),
            ("स्त", "deva_sta"),
            ("द्व", "deva_dva"),
        ] {
            let shaped = shape(&v.bytes, cluster);
            let names = shaped_names(&v.bytes, &shaped);
            assert_eq!(names, vec![expected_name], "{label}: `{cluster}`");
        }

        // 5. Half-forms (`half`).
        let satya = shape(&v.bytes, "सत्य");
        let satya_names = shaped_names(&v.bytes, &satya);
        assert!(
            satya_names.iter().any(|n| n == "deva_ta_half"),
            "{label}: `सत्य` expected deva_ta_half, got {satya_names:?}"
        );
        let svagata = shape(&v.bytes, "स्वागत");
        let svagata_names = shaped_names(&v.bytes, &svagata);
        assert!(
            svagata_names.iter().any(|n| n == "deva_sa_half"),
            "{label}: `स्वागत` expected deva_sa_half, got {svagata_names:?}"
        );

        // 6. Complex cluster `प्रत्यङ्गिरा` starts with `deva_pra`, `deva_ta_half`, `deva_ya` and zero `.notdef`.
        let pratyangira = shape(&v.bytes, "प्रत्यङ्गिरा");
        let pn = shaped_names(&v.bytes, &pratyangira);
        assert!(
            pn.len() >= 3 && pn[0] == "deva_pra" && pn[1] == "deva_ta_half" && pn[2] == "deva_ya",
            "{label}: unexpected `प्रत्यङ्गिरा` shaping: {pn:?}"
        );
        for info in pratyangira.glyph_infos() {
            assert_ne!(info.glyph_id, 0, "{label}: `.notdef` in `प्रत्यङ्गिरा`");
        }

        // 7. Combining vowel mark `ू` (U+0942) attaches to `श` with GPOS offset.
        let shulini = shape(&v.bytes, "शूलिनी");
        let sn = shaped_names(&v.bytes, &shulini);
        let uu_idx = sn
            .iter()
            .position(|n| n == "deva_matra_uu")
            .unwrap_or_else(|| panic!("{label}: missing deva_matra_uu in `शूलिनी`: {sn:?}"));
        assert_eq!(shulini.glyph_positions()[uu_idx].x_advance, 0);
        assert_ne!(shulini.glyph_positions()[uu_idx].x_offset, 0);
    }
}

#[test]
fn harfrust_shapes_devanagari_pres_matra_i_and_mkmk_stacking() {
    let variants = build_all_variants().unwrap_or_else(|e| panic!("build_all_variants: {e}"));
    let normal = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhNerdFont-Regular.ttf"));
    let mono = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFont-Regular.ttf"));
    let strict = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFontMono-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFontMono-Regular.ttf"));

    for v in [normal, mono, strict] {
        let label = v.spec.filename;

        // 1. Pre-base matra ि (`pres` ChainContextSubstFormat3): narrow on single base, wide on clusters.
        for (word, expected) in [
            ("कि", vec!["deva_matra_i", "deva_ka"]),
            ("शि", vec!["deva_matra_i", "deva_sha"]),
            ("स्वि", vec!["deva_matra_i_wide", "deva_sa_half", "deva_va"]),
            ("त्वि", vec!["deva_matra_i_wide", "deva_ta_half", "deva_va"]),
            ("श्वि", vec!["deva_matra_i_wide", "deva_sha_half", "deva_va"]),
            ("न्मि", vec!["deva_matra_i_wide", "deva_na_half", "deva_ma"]),
            (
                "अग्नि",
                vec!["deva_a", "deva_matra_i_wide", "deva_ga_half", "deva_na"],
            ),
        ] {
            let shaped = shape(&v.bytes, word);
            let names = shaped_names(&v.bytes, &shaped);
            assert_eq!(names, expected, "{label}: `{word}`");
            if v.spec.is_fixed_pitch {
                for pos in shaped.glyph_positions() {
                    if pos.x_advance != 0 {
                        assert_eq!(
                            pos.x_advance,
                            i32::from(MONO_ADVANCE),
                            "{label}: `{word}` strict mono advance"
                        );
                    }
                }
            }
        }

        // In `प्रत्यङ्गिरा`, `ङ` keeps explicit halant (`deva_nga` + `deva_virama`), so `dev2`
        // places narrow `deva_matra_i` directly before `deva_ga`.
        let praty = shape(&v.bytes, "प्रत्यङ्गिरा");
        let pn = shaped_names(&v.bytes, &praty);
        assert_eq!(
            pn,
            vec![
                "deva_pra",
                "deva_ta_half",
                "deva_ya",
                "deva_nga",
                "deva_virama",
                "deva_matra_i",
                "deva_ga",
                "deva_ra",
                "deva_matra_aa",
            ],
            "{label}: unexpected `प्रत्यङ्गिरा` shaping"
        );

        // 2. GPOS `mkmk` mark-to-mark stacking above Shirorekha.
        for (word, expected) in [
            ("में", vec!["deva_ma", "deva_matra_e", "deva_anusvara"]),
            ("हैं", vec!["deva_ha", "deva_matra_ai", "deva_anusvara"]),
            ("केँ", vec!["deva_ka", "deva_matra_e", "deva_candrabindu"]),
            ("कॅं", vec!["deva_ka", "deva_matra_ecandra", "deva_anusvara"]),
            (
                "कर्मं",
                vec!["deva_ka", "deva_ma", "deva_repha", "deva_anusvara"],
            ),
            (
                "धर्मे",
                vec!["deva_dha", "deva_ma", "deva_matra_e", "deva_repha"],
            ),
        ] {
            let shaped = shape(&v.bytes, word);
            let names = shaped_names(&v.bytes, &shaped);
            assert_eq!(names, expected, "{label}: `{word}`");
            let n = names.len();
            let top = &shaped.glyph_positions()[n - 1];
            let host = &shaped.glyph_positions()[n - 2];
            assert_eq!(top.x_advance, 0, "{label}: `{word}` top mark advance");
            assert!(
                top.y_offset > host.y_offset,
                "{label}: `{word}` expected mkmk vertical lift ({} <= {})",
                top.y_offset,
                host.y_offset
            );
        }

        // Triple above-base stack: `धर्में` (`े` + `repha` + `ं`).
        let dharmen = shape(&v.bytes, "धर्में");
        let dn = shaped_names(&v.bytes, &dharmen);
        assert_eq!(
            dn,
            vec![
                "deva_dha",
                "deva_ma",
                "deva_matra_e",
                "deva_repha",
                "deva_anusvara"
            ],
            "{label}: `धर्में`"
        );
        let p = dharmen.glyph_positions();
        assert!(
            p[4].y_offset > p[3].y_offset && p[3].y_offset > p[2].y_offset,
            "{label}: `धर्में` expected monotonic mkmk stack: e={}, repha={}, anusvara={}",
            p[2].y_offset,
            p[3].y_offset,
            p[4].y_offset
        );

        // 3. Multi-syllable Sanskrit/Hindi regression words (zero .notdef).
        for word in ["आशीर्वाद", "सूर्य", "शरभेश्वर"] {
            let shaped = shape(&v.bytes, word);
            for info in shaped.glyph_infos() {
                assert_ne!(info.glyph_id, 0, "{label}: `.notdef` in `{word}`");
            }
        }
        let ashir = shape(&v.bytes, "आशीर्वाद");
        assert!(
            shaped_names(&v.bytes, &ashir)
                .iter()
                .any(|n| n == "deva_repha"),
            "{label}: missing deva_repha in `आशीर्वाद`"
        );
        let surya = shape(&v.bytes, "सूर्य");
        let sun = shaped_names(&v.bytes, &surya);
        assert!(
            sun.iter().any(|n| n == "deva_matra_uu") && sun.iter().any(|n| n == "deva_repha"),
            "{label}: unexpected `सूर्य` shaping: {sun:?}"
        );
        let sharabheshvara = shape(&v.bytes, "शरभेश्वर");
        assert!(
            shaped_names(&v.bytes, &sharabheshvara)
                .iter()
                .any(|n| n == "deva_sha_half"),
            "{label}: missing deva_sha_half in `शरभेश्वर`"
        );
    }
}

#[test]
fn srx_ui_smoke_render_loads_verified_sidecars_and_fails_closed_on_tampering() {
    use srx_font::render_manifest_toml;
    use std::fs;
    use std::process::Command;

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir =
        std::env::temp_dir().join(format!("srx-ui-smoke-fonts-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));

    let variants = build_all_variants().unwrap_or_else(|e| panic!("build_all_variants: {e}"));
    for v in &variants {
        fs::write(dir.join(v.spec.filename), &v.bytes)
            .unwrap_or_else(|e| panic!("write {}: {e}", v.spec.filename));
    }
    let manifest = render_manifest_toml(&variants);
    fs::write(dir.join("MANIFEST.toml"), manifest)
        .unwrap_or_else(|e| panic!("write MANIFEST.toml: {e}"));

    let bin = env!("CARGO_BIN_EXE_srx-ui");
    for profile in ["sharbh-nf", "sharbh-nf-mono"] {
        let out = Command::new(bin)
            .env("SRX_FONT_DIR", &dir)
            .args(["--smoke-render", "--font-profile", profile])
            .output()
            .unwrap_or_else(|e| panic!("run srx-ui {profile}: {e}"));
        assert!(
            out.status.success(),
            "srx-ui failed for {profile}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        let expected_prefix = format!(
            "srx-ui fonts: requested={profile} effective={profile} sidecars=14 verified_bytes="
        );
        let line = stdout
            .lines()
            .find(|l| l.starts_with(&expected_prefix))
            .unwrap_or_else(|| panic!("missing `{expected_prefix}` in stdout:\n{stdout}"));
        let bytes_str = line.trim_start_matches(&expected_prefix);
        let verified_bytes: usize = bytes_str
            .parse()
            .unwrap_or_else(|e| panic!("bad verified_bytes `{bytes_str}`: {e}"));
        assert!(
            (2_000_000..=6_000_000).contains(&verified_bytes),
            "expected verified_bytes in 2..=6 MB after Bezier ribbon engine, got {verified_bytes}"
        );
    }

    let native_out = Command::new(bin)
        .env("SRX_FONT_DIR", &dir)
        .args(["--smoke-render", "--font-profile", "system-native"])
        .output()
        .unwrap_or_else(|e| panic!("run srx-ui system-native: {e}"));
    assert!(native_out.status.success());
    let native_stdout = String::from_utf8_lossy(&native_out.stdout);
    assert!(
        native_stdout.contains(
            "srx-ui fonts: requested=system-native effective=system-native sidecars=0 verified_bytes=0"
        ),
        "unexpected system-native stdout:\n{native_stdout}"
    );

    // Flip 1 byte in one sidecar font and verify fail-closed fallback.
    let target_ttf = dir.join("SharbhNerdFont-Regular.ttf");
    let mut tampered =
        fs::read(&target_ttf).unwrap_or_else(|e| panic!("read {}: {e}", target_ttf.display()));
    tampered[128] ^= 0xFF;
    fs::write(&target_ttf, tampered)
        .unwrap_or_else(|e| panic!("write tampered {}: {e}", target_ttf.display()));

    let empty_home = dir.join("empty-home");
    fs::create_dir_all(&empty_home)
        .unwrap_or_else(|e| panic!("mkdir {}: {e}", empty_home.display()));

    let fail_out = Command::new(bin)
        .env("SRX_FONT_DIR", &dir)
        .env("HOME", &empty_home)
        .env("XDG_DATA_HOME", &empty_home)
        .args(["--smoke-render", "--font-profile", "sharbh-nf"])
        .output()
        .unwrap_or_else(|e| panic!("run srx-ui tampered: {e}"));
    assert!(fail_out.status.success());
    let fail_stdout = String::from_utf8_lossy(&fail_out.stdout);
    assert!(
        fail_stdout.contains(
            "srx-ui fonts: requested=sharbh-nf effective=system-native sidecars=0 verified_bytes=0"
        ),
        "expected fail-closed fallback on tampered TTF:\n{fail_stdout}"
    );

    let _ = fs::remove_dir_all(&dir);
}
