pub mod cli;
pub mod contain;
pub mod contain_og;
pub mod diagrams;
pub mod error;
#[allow(dead_code)]
#[path = "../../srx-icons/src/file_icons.rs"]
pub(crate) mod file_icons;
pub mod highlight;
pub mod ingest;
#[allow(dead_code)]
#[path = "../../srx-icons/src/ir.rs"]
pub(crate) mod ir;
pub mod learn;
pub mod manifest;
pub mod markdown;
pub mod nx;
pub mod pages;
pub mod pages_deploy;
pub mod replay;
pub mod routes;
pub mod showcase;
pub mod theme;
#[allow(dead_code)]
#[path = "../../srx-icons/src/trinity_vectors.rs"]
pub(crate) mod trinity_vectors;
#[allow(dead_code)]
#[path = "../../srx-icons/src/ui_icons.rs"]
pub(crate) mod ui_icons;
pub mod verify;
pub mod webfont;

use crate::cli::{BuildOptions, CheckOptions};
use crate::error::SiteError;
use crate::ingest::{SUBTRACK_DEFS, ingest_repo};
use crate::learn::validate_tracks_and_scenarios;
use crate::manifest::{BuildManifest, resolve_git_sha};
use crate::routes::{UrlResolver, emit_site};
use crate::theme::{prune_unreferenced_brand_assets, write_theme_and_assets};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum UTF-8 text file size read during site ingestion (`16 MiB`).
pub const MAX_SITE_TEXT_FILE_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum binary asset file size read during site builds (`32 MiB`).
pub const MAX_SITE_BINARY_FILE_BYTES: u64 = 32 * 1024 * 1024;

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0x10000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x0800;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

pub(crate) fn read_regular_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, SiteError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "Path '{}' must be a regular non-symlink file.",
            path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "Opened path '{}' is not a regular file.",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (fmeta.dev(), fmeta.ino()) != (meta.dev(), meta.ino()) {
            return Err(SiteError::SecurityViolation(format!(
                "Path '{}' changed between stat and open.",
                path.display()
            )));
        }
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if (buf.len() as u64) > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "File '{}' exceeds {max_bytes} byte cap.",
            path.display()
        )));
    }
    Ok(buf)
}

pub(crate) fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, SiteError> {
    let bytes = read_regular_bytes_capped(path, max_bytes)?;
    String::from_utf8(bytes).map_err(|e| {
        SiteError::InvalidManifest(format!("File '{}' is not valid UTF-8: {e}", path.display()))
    })
}

pub(crate) fn hardened_git_cmd(repo_root: &Path) -> Command {
    #[cfg(windows)]
    const NULL_DEV: &str = "NUL";
    #[cfg(not(windows))]
    const NULL_DEV: &str = "/dev/null";

    let mut cmd = Command::new("git");
    cmd.current_dir(repo_root)
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            &format!("core.hooksPath={NULL_DEV}"),
            "-c",
            "protocol.ext.allow=never",
        ])
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", NULL_DEV)
        .env("GIT_TERMINAL_PROMPT", "0");
    cmd
}

#[derive(Debug, Clone)]
pub struct CheckReport {
    pub manifests: Vec<BuildManifest>,
}

fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

pub fn validate_build_out_dir(repo: &Path, out: &Path) -> Result<(), SiteError> {
    if out.as_os_str().is_empty()
        || out
            .to_string_lossy()
            .chars()
            .any(|c| c == '\0' || c.is_control() || is_bidi_override(c))
    {
        return Err(SiteError::CliUsage(
            "Output directory must be non-empty and contain no control or BiDi characters."
                .to_owned(),
        ));
    }
    if out.parent().is_none() {
        return Err(SiteError::CliUsage(
            "Refusing to use filesystem root as output directory.".to_owned(),
        ));
    }
    if out == repo {
        return Err(SiteError::CliUsage(
            "Refusing to overwrite repository root as output directory.".to_owned(),
        ));
    }
    if let (Ok(canon_repo), Ok(canon_out)) = (fs::canonicalize(repo), fs::canonicalize(out))
        && canon_out == canon_repo
    {
        return Err(SiteError::CliUsage(
            "Refusing to overwrite canonical repository root as output directory.".to_owned(),
        ));
    }
    match fs::symlink_metadata(out) {
        Ok(m) if m.file_type().is_symlink() || !m.file_type().is_dir() => {
            Err(SiteError::CliUsage(format!(
                "Output directory '{}' must be a regular non-symlink directory.",
                out.display()
            )))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SiteError::Io(e)),
    }
}

pub fn build_site(opts: &BuildOptions) -> Result<BuildManifest, SiteError> {
    build_site_with_replay(opts, false)
}

pub fn build_site_with_replay(
    opts: &BuildOptions,
    enable_replay: bool,
) -> Result<BuildManifest, SiteError> {
    crate::cli::validate_origin(&opts.origin)?;
    crate::cli::validate_base_path(&opts.base_path)?;
    crate::cli::validate_cli_path("--repo", &opts.repo)?;
    if let Some(ref p) = opts.release_manifest {
        crate::cli::validate_cli_path("--release-manifest", p)?;
    }
    if let Some(ref p) = opts.bench_receipt {
        crate::cli::validate_cli_path("--bench-receipt", p)?;
    }
    if let Some(ref p) = opts.attack_proof {
        crate::cli::validate_cli_path("--attack-proof", p)?;
    }
    if let Some(ref p) = opts.arcade_dir {
        crate::cli::validate_cli_path("--arcade-dir", p)?;
    }
    if let Some(ref p) = opts.island_dir {
        crate::cli::validate_cli_path("--island-dir", p)?;
    }
    if let Some(ref p) = opts.pitch_media_dir {
        crate::cli::validate_cli_path("--pitch-media-dir", p)?;
    }
    if let Some(ref p) = opts.fonts_dir {
        crate::cli::validate_cli_path("--fonts-dir", p)?;
    }
    validate_build_out_dir(&opts.repo, &opts.out)?;

    let data = ingest_repo(
        &opts.repo,
        opts.release_manifest.as_deref(),
        opts.bench_receipt.as_deref(),
        opts.attack_proof.as_deref(),
    )?;
    validate_tracks_and_scenarios(&opts.repo, &data.scenarios)?;

    if opts.out.exists() {
        fs::remove_dir_all(&opts.out)?;
    }
    fs::create_dir_all(&opts.out)?;

    let tokens_ref = data.facts.tokens.as_ref().and_then(|r| r.as_ref().ok());
    let arcade_integrity = write_theme_and_assets(
        &opts.repo,
        &opts.out,
        tokens_ref,
        opts.target,
        opts.arcade_dir.as_deref(),
        opts.pitch_media_dir.as_deref(),
        opts.fonts_dir.as_deref(),
    )?;
    crate::contain_og::write_contain_og_cards(&data.contain_catalog, &opts.out)?;
    crate::contain_og::write_route_og_cards(&opts.out)?;
    let replay_sri = if enable_replay && opts.target == crate::cli::SiteTarget::Website {
        Some(crate::replay::write_replay_asset(&opts.out)?)
    } else {
        None
    };
    let island_assets = if opts.target == crate::cli::SiteTarget::Website
        && let Some(island_dir) = opts.island_dir.as_deref()
    {
        Some(crate::theme::stage_island_assets(island_dir, &opts.out)?)
    } else {
        None
    };
    let asset_versions = compute_asset_versions(&opts.out.join("assets"))?;
    let resolver = UrlResolver::new(&opts.origin, &opts.base_path)
        .with_asset_versions(asset_versions)
        .with_arcade_integrity(arcade_integrity.clone())
        .with_replay_sri(replay_sri.clone())
        .with_island_assets(island_assets.clone());
    let git_sha = resolve_git_sha(&opts.repo);
    let route_count = emit_site(
        &data,
        opts.target,
        opts.mode,
        &resolver,
        &git_sha,
        &opts.out,
    )?;
    prune_unreferenced_brand_assets(&opts.out)?;
    let stats = crate::verify::verify_site_full(
        &opts.repo,
        &opts.out,
        opts.target,
        opts.mode,
        &resolver.base_path,
        arcade_integrity.is_some(),
        replay_sri.is_some(),
        island_assets.is_some(),
    )?;

    let scenario_round_count: usize = data.scenarios.iter().map(|s| s.rounds.len()).sum();
    let manifest = BuildManifest {
        target: opts.target.as_str().to_owned(),
        git_sha,
        version: data.facts.version,
        mode: opts.mode.as_str().to_owned(),
        origin: resolver.origin,
        base_path: if resolver.base_path.is_empty() {
            "/".to_owned()
        } else {
            resolver.base_path
        },
        route_count,
        dossier_count: data.facts.dossiers.total,
        ledger_source_count: data.ledger.sources.len(),
        paper_count: data.catalog.papers.len(),
        subtrack_count: SUBTRACK_DEFS.len(),
        scenario_round_count,
        js_file_count: stats.js_file_count,
        wasm_file_count: stats.wasm_file_count,
        non_arcade_js_file_count: stats.non_arcade_js_file_count,
        non_arcade_wasm_file_count: stats.non_arcade_wasm_file_count,
        arcade_js_file_count: stats.arcade_js_file_count,
        arcade_wasm_file_count: stats.arcade_wasm_file_count,
        arcade_wasm_gzip_bytes: stats.arcade_wasm_gzip_bytes,
        arcade_boot_js_gzip_bytes: stats.arcade_boot_js_gzip_bytes,
        tools_page_gzip_bytes: stats.tools_page_gzip_bytes,
        total_bytes: stats.total_bytes,
        release_manifest_sha256: data.release_manifest.map(|m| m.manifest_sha256),
        bench_receipt_sha256: data.bench_receipt.map(|r| r.receipt_sha256),
        attack_proof_sha256: data.attack_proof.map(|r| r.receipt_sha256),
        broken_link_count: stats.broken_link_count,
    };
    manifest.write_to(&opts.out)?;
    Ok(manifest)
}

fn compute_asset_versions(assets_dir: &Path) -> Result<BTreeMap<String, String>, SiteError> {
    let mut out = BTreeMap::new();
    collect_asset_hashes(assets_dir, assets_dir, &mut out)?;
    Ok(out)
}

fn collect_asset_hashes(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            collect_asset_hashes(root, &path, out)?;
        } else if ft.is_file()
            && let Ok(rel) = path.strip_prefix(root)
        {
            let key = rel.to_string_lossy().replace('\\', "/");
            let bytes = read_regular_bytes_capped(&path, MAX_SITE_BINARY_FILE_BYTES)?;
            let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
            for byte in bytes {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
            out.insert(key, format!("{hash:016x}")[..12].to_owned());
        }
    }
    Ok(())
}

pub fn check_site(opts: &CheckOptions) -> Result<CheckReport, SiteError> {
    check_site_with_replay(opts, false)
}

pub fn check_site_with_replay(
    opts: &CheckOptions,
    enable_replay: bool,
) -> Result<CheckReport, SiteError> {
    static TEMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut manifests = Vec::new();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for target in &opts.verify_targets {
        let seq = TEMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let owned_temp;
        let out_dir = match &opts.out {
            Some(base) => base.join(target.as_str()),
            None => {
                owned_temp = std::env::temp_dir().join(format!(
                    "srx-site-check-{}-{}-{nanos}-{seq}",
                    target.as_str(),
                    std::process::id()
                ));
                owned_temp
            }
        };
        let build_opts = BuildOptions {
            target: *target,
            repo: opts.repo.clone(),
            out: out_dir.clone(),
            origin: target.default_origin().to_owned(),
            base_path: target.default_base_path().to_owned(),
            mode: opts.mode,
            release_manifest: opts.release_manifest.clone(),
            bench_receipt: opts.bench_receipt.clone(),
            attack_proof: opts.attack_proof.clone(),
            arcade_dir: opts.arcade_dir.clone(),
            island_dir: opts.island_dir.clone(),
            pitch_media_dir: opts.pitch_media_dir.clone(),
            fonts_dir: opts.fonts_dir.clone(),
        };
        let manifest = build_site_with_replay(&build_opts, enable_replay)?;
        if opts.out.is_none() {
            let _ = fs::remove_dir_all(&out_dir);
        }
        manifests.push(manifest);
    }
    Ok(CheckReport { manifests })
}

pub fn deploy_site(
    opts: &crate::pages_deploy::DeployOptions,
) -> Result<crate::pages_deploy::DeployReport, SiteError> {
    crate::pages_deploy::deploy_pages(opts)
}
