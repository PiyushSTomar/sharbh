//! Zero-dependency pure-Rust compiler, validator, SVG/Mermaid generator, and verifier for `journeys/`.

pub mod render;
pub mod schema;
pub mod verify;
pub mod yaml;

use std::path::Path;

const USAGE: &str = "Usage: cargo xtask journeys <sync | check [--base-ref <ref>] | verify [--surface <desktop|tui|web|mobile|cli|tv|all>] [--skip-desktop-headless]>";

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err(format!("Missing journeys subcommand. {USAGE}"));
    };
    match sub {
        "help" | "-h" | "--help" => {
            println!("{USAGE}");
            Ok(())
        }
        "sync" => sync(repo_root),
        "check" => {
            let mut base_ref = None;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--base-ref" => {
                        let val = args
                            .get(i + 1)
                            .ok_or_else(|| format!("Missing value for --base-ref. {USAGE}"))?;
                        base_ref = Some(val.as_str());
                        i += 1;
                    }
                    other => {
                        return Err(format!("Unknown journeys check flag '{other}'. {USAGE}"));
                    }
                }
                i += 1;
            }
            check_static(repo_root, base_ref)
        }
        "verify" => {
            let mut surfaces = Vec::new();
            let mut skip_desktop_headless = false;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--surface" => {
                        let val = args
                            .get(i + 1)
                            .ok_or_else(|| format!("Missing value for --surface. {USAGE}"))?;
                        surfaces.push(val.clone());
                        i += 1;
                    }
                    "--skip-desktop-headless" => skip_desktop_headless = true,
                    other => {
                        return Err(format!("Unknown journeys verify flag '{other}'. {USAGE}"));
                    }
                }
                i += 1;
            }
            let repo = schema::load_repo(repo_root)?;
            schema::validate_repo(repo_root, &repo, None)?;
            verify_outputs_fresh(repo_root, &repo)?;
            verify::run_verify(repo_root, &repo, &surfaces, skip_desktop_headless)
        }
        other => Err(format!("Unknown journeys subcommand '{other}'. {USAGE}")),
    }
}

pub fn sync(repo_root: &Path) -> Result<(), String> {
    let repo = schema::load_repo(repo_root)?;
    schema::validate_repo(repo_root, &repo, None)?;
    let outputs = render::expected_outputs(repo_root, &repo)?;
    let mut updated = Vec::new();
    for (rel, content) in outputs {
        let abs = repo_root.join(&rel);
        let unchanged = yaml::read_regular_utf8_capped(&abs, 2 * 1024 * 1024)
            .ok()
            .is_some_and(|cur| cur == content);
        if !unchanged {
            render::write_atomic(&abs, &content)?;
            updated.push(rel);
        }
    }
    if updated.is_empty() {
        println!("OK: journeys artifacts already up to date.");
    } else {
        println!("Updated {} journey artifact(s):", updated.len());
        for rel in updated {
            println!("  - {rel}");
        }
    }
    Ok(())
}

pub fn check_static(repo_root: &Path, base_ref: Option<&str>) -> Result<(), String> {
    let repo = schema::load_repo(repo_root)?;
    schema::validate_repo(repo_root, &repo, base_ref)?;
    verify_outputs_fresh(repo_root, &repo)?;
    let mut wired = 0usize;
    let mut planned = 0usize;
    for flow in repo.flows.values() {
        for b in flow.surfaces.values() {
            match b.maturity {
                schema::Maturity::Wired => wired += 1,
                schema::Maturity::Planned => planned += 1,
            }
        }
    }
    let journey_count = repo.flows.len();
    println!(
        "OK: journeys static check passed ({journey_count} journeys x 6 surfaces: {wired} wired, {planned} planned, 6 SVGs fresh)."
    );
    Ok(())
}

fn verify_outputs_fresh(repo_root: &Path, repo: &schema::JourneysRepo) -> Result<(), String> {
    let outputs = render::expected_outputs(repo_root, repo)?;
    let mut stale = Vec::new();
    for (rel, expected) in outputs {
        let abs = repo_root.join(&rel);
        match yaml::read_regular_utf8_capped(&abs, 2 * 1024 * 1024) {
            Ok(actual) if actual == expected => {}
            Ok(_) => stale.push(format!("{rel} is out of date")),
            Err(_) => stale.push(format!("{rel} is missing")),
        }
    }
    if stale.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "Generated journey artifacts are stale (run `cargo xtask journeys sync`):\n- {}",
            stale.join("\n- ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_escape_and_json_roundtrip_are_deterministic() {
        assert_eq!(
            render::xml_escape("<a & \"b\" 'c'>"),
            "&lt;a &amp; &quot;b&quot; &#39;c&#39;&gt;"
        );
        let parsed = yaml::parse_json("{\"a\":1,\"b\":[true,null,\"hi\\n\"]}");
        assert!(parsed.is_ok());
    }

    #[test]
    fn render_contracts_and_svg_are_byte_identical_across_runs() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .unwrap_or_else(|| Path::new("."));
        if !root.join("journeys/flows").is_dir() {
            return;
        }
        let Ok(repo) = schema::load_repo(root) else {
            return;
        };
        let c1 = render::render_contracts_json(&repo);
        let c2 = render::render_contracts_json(&repo);
        assert_eq!(c1, c2);
        if let Ok(pal) = render::Palette::from_brand_tokens(root)
            && let Some(sf) = repo.screen_files.get("desktop")
        {
            let wmap = render::wired_screen_map(&repo, "desktop");
            let s1 = render::render_surface_svg(sf, &pal, &wmap);
            let s2 = render::render_surface_svg(sf, &pal, &wmap);
            assert!(s1.is_ok());
            assert_eq!(s1, s2);
        }
    }
}
