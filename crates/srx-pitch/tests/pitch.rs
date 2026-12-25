use srx_pitch::deck::{check_compliance, load_pitch, parse_deck, sanitize_svg};
use srx_pitch::error::PitchError;
use srx_pitch::fonts::stage_fonts;
use srx_pitch::media::{MAX_PAGES_MEDIA_BYTES, render_media, write_content_addressed};
use srx_pitch::pdf::build_pdf;
use srx_pitch::pptx::build_pptx;
use srx_pitch::release::{PackageReleaseOpts, package_release, verify_release};
use srx_pitch::zip::list_zip_entries;
use srx_research::sha256::sha256_hex;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn temp_dir(label: &str) -> PathBuf {
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "srx-pitch-test-{label}-{}-{seq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::create_dir_all(&dir);
    dir
}

#[test]
fn real_repo_deck_and_script_pass_validation() {
    let loaded = load_pitch(&repo_root());
    assert!(loaded.is_ok(), "load_pitch failed: {:?}", loaded.err());
    let loaded = match loaded {
        Ok(l) => l,
        Err(_) => return,
    };
    assert_eq!(loaded.deck.slides.len(), 10);
    assert_eq!(loaded.script.slides.len(), 10);
    assert!(check_compliance("pitch/deck.yaml", "memory-safe type-safe fail-safe").is_ok());
    assert!(check_compliance("pitch/deck.yaml", "Invest in our SAFE round.").is_err());
    assert!(check_compliance("pitch/script.yaml", "No valuation cap here.").is_err());
}

#[test]
fn pptx_is_deterministic_valid_zip_with_alt_text() {
    let loaded = match load_pitch(&repo_root()) {
        Ok(l) => l,
        Err(e) => panic!("load_pitch failed: {e}"),
    };
    let a = match build_pptx(&loaded) {
        Ok(b) => b,
        Err(e) => panic!("build_pptx A failed: {e}"),
    };
    let b = match build_pptx(&loaded) {
        Ok(b) => b,
        Err(e) => panic!("build_pptx B failed: {e}"),
    };
    assert_eq!(sha256_hex(&a), sha256_hex(&b));
    let entries = match list_zip_entries(&a) {
        Ok(e) => e,
        Err(e) => panic!("list_zip_entries failed: {e}"),
    };
    assert!(entries.contains(&"[Content_Types].xml".to_owned()));
    assert!(entries.contains(&"ppt/presentation.xml".to_owned()));
    assert!(entries.contains(&"ppt/slides/slide1.xml".to_owned()));
    assert!(entries.contains(&"ppt/slides/slide10.xml".to_owned()));
    assert!(entries.contains(&"ppt/notesSlides/notesSlide1.xml".to_owned()));
    assert!(entries.contains(&"ppt/notesSlides/notesSlide10.xml".to_owned()));
    assert!(entries.contains(&"ppt/media/slide-01.svg".to_owned()));
    assert!(entries.contains(&"ppt/media/slide-01.png".to_owned()));
}

#[test]
fn pdf_is_deterministic_tagged_with_alt_text() {
    let loaded = match load_pitch(&repo_root()) {
        Ok(l) => l,
        Err(e) => panic!("load_pitch failed: {e}"),
    };
    let a = match build_pdf(&loaded) {
        Ok(b) => b,
        Err(e) => panic!("build_pdf A failed: {e}"),
    };
    let b = match build_pdf(&loaded) {
        Ok(b) => b,
        Err(e) => panic!("build_pdf B failed: {e}"),
    };
    assert_eq!(sha256_hex(&a), sha256_hex(&b));
    assert!(a.starts_with(b"%PDF-1.7"));
    let text = String::from_utf8_lossy(&a);
    assert!(text.ends_with("%%EOF\n"));
    assert!(text.contains("/StructTreeRoot"));
    assert!(text.contains("/Marked true"));
    assert_eq!(text.matches("/S /Figure").count(), 10);
    assert_eq!(text.matches("/Alt (").count(), 10);
}

#[test]
fn stage_fonts_builds_and_verifies_apache2_ttfs() {
    let loaded = match load_pitch(&repo_root()) {
        Ok(l) => l,
        Err(e) => panic!("load_pitch failed: {e}"),
    };
    let dir = temp_dir("fonts");
    let rep = stage_fonts(&dir, &loaded.used_chars());
    assert!(rep.is_ok(), "stage_fonts failed: {:?}", rep.err());
    let rep = match rep {
        Ok(r) => r,
        Err(_) => return,
    };
    assert!(rep.font_count >= 1);
    assert!(dir.join("SHA256SUMS").is_file());
    assert!(rep.missing_ascii_chars.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn render_media_fails_closed_without_founder_audio_and_caps_8mib() {
    let loaded = match load_pitch(&repo_root()) {
        Ok(l) => l,
        Err(e) => panic!("load_pitch failed: {e}"),
    };
    let dir = temp_dir("media");
    let err = render_media(&loaded, None, &dir, false);
    assert!(err.is_err(), "expected failure without founder audio");

    let oversized = vec![0u8; (MAX_PAGES_MEDIA_BYTES as usize) + 1];
    let cap_err = write_content_addressed(&dir, "too-big.mp4", &oversized);
    assert!(cap_err.is_err(), "expected 8 MiB cap error");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_and_verify_release_round_trip() {
    let root = repo_root();
    let loaded = match load_pitch(&root) {
        Ok(l) => l,
        Err(e) => panic!("load_pitch failed: {e}"),
    };
    let dir = temp_dir("release");
    let manifest = dir.join("release.yaml");

    let mut existing_rev = 0u32;
    let pinned_manifest = root.join("pitch/release.yaml");
    if let Ok(raw) = fs::read_to_string(&pinned_manifest) {
        let mut pinned_ver = None;
        let mut pinned_rev = None;
        for line in raw.lines() {
            let line = line.trim();
            if let Some(val) = line.strip_prefix("version:") {
                pinned_ver = Some(val.trim().trim_matches('"').to_owned());
            } else if let Some(val) = line.strip_prefix("revision:") {
                pinned_rev = val.trim().parse::<u32>().ok();
            }
        }
        if pinned_ver.as_deref() == Some("0.0.1")
            && let Some(rev) = pinned_rev
        {
            existing_rev = rev;
        }
    }

    if existing_rev > 0 {
        let rejected = package_release(
            &root,
            &loaded,
            PackageReleaseOpts {
                version: "0.0.1",
                revision: existing_rev,
                audio_dir: None,
                narration_source: None,
                out_dir: &dir,
                write_manifest: Some(&manifest),
            },
        );
        assert!(
            rejected.is_err(),
            "expected monotonic revision guard to reject r{existing_rev}"
        );
    }

    let next_rev = existing_rev.saturating_add(1);
    let rep = package_release(
        &root,
        &loaded,
        PackageReleaseOpts {
            version: "0.0.1",
            revision: next_rev,
            audio_dir: None,
            narration_source: None,
            out_dir: &dir,
            write_manifest: Some(&manifest),
        },
    );
    assert!(rep.is_ok(), "package_release failed: {:?}", rep.err());
    let rep = match rep {
        Ok(r) => r,
        Err(_) => return,
    };
    assert_eq!(rep.tag, format!("pitch-v0.0.1-r{next_rev}"));
    assert!(manifest.is_file());
    let verified = verify_release(&root, &dir);
    assert!(
        verified.is_ok(),
        "verify_release failed: {:?}",
        verified.err()
    );
    if let Ok(d) = verified {
        assert_eq!(d, rep.sha256sums_digest);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn svg_ops_parse_all_slides_and_glyphs_cover_dollar_sign() {
    use srx_pitch::svg_render::{SvgOp, glyph_5x7, parse_svg_ops};
    let loaded = match load_pitch(&repo_root()) {
        Ok(l) => l,
        Err(e) => panic!("load_pitch failed: {e}"),
    };
    for slide in &loaded.deck.slides {
        let ops = parse_svg_ops(&slide.svg_content);
        assert!(
            ops.iter().any(|op| matches!(op, SvgOp::Text { .. })),
            "slide {} produced zero text ops",
            slide.id
        );
    }
    assert!(glyph_5x7('$').iter().any(|&row| row != 0));
    assert!(loaded.deck.slides[6].svg_content.contains("$0"));
}

#[test]
fn prepare_tts_text_and_scaled_webvtt_match_expected_output() {
    use srx_pitch::media::{generate_webvtt_scaled, prepare_tts_text};
    let spoken =
        prepare_tts_text("Sharbh, Shulni, and Prangri run Apache-2.0 at 0.0.1 on 512 MiB.");
    assert!(spoken.contains("Sharb"));
    assert!(spoken.contains("Shool-nee"));
    assert!(spoken.contains("Prahn-gree"));
    assert!(spoken.contains("Apache 2 point 0"));
    assert!(spoken.contains("0 point 0 point 1"));
    assert!(spoken.contains("512 megabytes"));

    let loaded = match load_pitch(&repo_root()) {
        Ok(l) => l,
        Err(e) => panic!("load_pitch failed: {e}"),
    };
    let durations = vec![11.0; loaded.script.slides.len()];
    let vtt = generate_webvtt_scaled(&loaded, &durations);
    assert!(vtt.starts_with("WEBVTT\n\n"));
    assert!(vtt.contains("00:00:00.000 --> "));
    assert!(vtt.contains("00:00:11.000 --> "));
}

#[test]
fn slide_frame_png_is_deterministic_full_hd_1080p() {
    use srx_pitch::svg_render::{FRAME_HEIGHT, FRAME_WIDTH, render_slide_frame_png};
    let loaded = match load_pitch(&repo_root()) {
        Ok(l) => l,
        Err(e) => panic!("load_pitch failed: {e}"),
    };
    let slide = &loaded.deck.slides[0];
    let a = match render_slide_frame_png(&loaded, slide, 1, loaded.deck.slides.len()) {
        Ok(b) => b,
        Err(e) => panic!("render_slide_frame_png A failed: {e}"),
    };
    let b = match render_slide_frame_png(&loaded, slide, 1, loaded.deck.slides.len()) {
        Ok(b) => b,
        Err(e) => panic!("render_slide_frame_png B failed: {e}"),
    };
    assert_eq!(sha256_hex(&a), sha256_hex(&b));
    assert!(a.len() > 24 && a.starts_with(b"\x89PNG\r\n\x1a\n"));
    let w = u32::from_be_bytes([a[16], a[17], a[18], a[19]]);
    let h = u32::from_be_bytes([a[20], a[21], a[22], a[23]]);
    assert_eq!(w, FRAME_WIDTH);
    assert_eq!(h, FRAME_HEIGHT);
}

#[test]
fn sanitize_svg_rejects_inline_event_handlers_xml_entities_and_external_refs() {
    let path = PathBuf::from("pitch/assets/slide-01.svg");
    let clean = r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="10" height="10"/></svg>"#;
    assert!(
        sanitize_svg(&path, clean).is_ok(),
        "clean SVG should pass sanitize_svg"
    );

    for bad in [
        r#"<svg xmlns="http://www.w3.org/2000/svg" onmouseover="alert(1)"></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg" onload = "alert(1)"></svg>"#,
        r#"<!DOCTYPE svg><svg xmlns="http://www.w3.org/2000/svg"></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><!ENTITY xxe "x"></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><![CDATA[x]]></svg>"#,
        r#"<?xml-stylesheet href="a.css"?><svg xmlns="http://www.w3.org/2000/svg"></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><foreignObject/></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><a href="vbscript:x">x</a></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="https://example.com/a.png"/></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="http://example.com/a.png"/></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><image href="data:image/svg+xml;base64,AA=="/></svg>"#,
    ] {
        let res = sanitize_svg(&path, bad);
        assert!(res.is_err(), "expected sanitize_svg to reject: {bad}");
    }
}

#[test]
fn parse_deck_enforces_paired_light_svg_existence_and_sanitization()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("light-svg");
    let assets_dir = dir.join("pitch/assets");
    fs::create_dir_all(&assets_dir)?;

    let clean_svg =
        r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="10" height="10"/></svg>"#;
    let malicious_svg = r#"<svg xmlns="http://www.w3.org/2000/svg" onfocus="alert(1)"></svg>"#;
    let deck_yaml = r#"schema_version: 1
disclaimer: "Informational thesis only."
legal_scope_note: "Automated checks only."
contact_email: "investors@sharbh.dev"
slides:
  - id: "vision"
    layout: "hero_split"
    title: "Vision"
    lead: "Pure Rust workspace."
    epistemic_tier: "product_concept"
    hero_visual: "assets/pitch/slide-01.svg"
    hero_alt: "Clean diagram."
"#;

    fs::write(assets_dir.join("slide-01.svg"), clean_svg)?;

    match parse_deck(&dir, deck_yaml) {
        Err(PitchError::InvalidSpec(msg)) => {
            assert!(
                msg.contains("slide-01-light.svg"),
                "expected missing light SVG error to mention slide-01-light.svg, got: {msg}"
            );
        }
        other => {
            let _ = fs::remove_dir_all(&dir);
            return Err(
                format!("expected InvalidSpec for missing light SVG, got: {other:?}").into(),
            );
        }
    }

    fs::write(assets_dir.join("slide-01-light.svg"), malicious_svg)?;
    match parse_deck(&dir, deck_yaml) {
        Err(PitchError::ComplianceViolation(_)) => {}
        other => {
            let _ = fs::remove_dir_all(&dir);
            return Err(format!(
                "expected ComplianceViolation for malicious light SVG, got: {other:?}"
            )
            .into());
        }
    }

    fs::write(assets_dir.join("slide-01-light.svg"), clean_svg)?;
    let parsed = parse_deck(&dir, deck_yaml);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        parsed.is_ok(),
        "expected clean dark+light SVG pair to pass parse_deck: {:?}",
        parsed.err()
    );
    Ok(())
}
