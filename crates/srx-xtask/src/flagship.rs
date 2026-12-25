//! Pure-Rust budget, airlock, and cross-repo `src/core/` parity checks for `srx-flagship`.

use crate::sha256::sha256_file;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const FLAGSHIP_MAX_SLOC: usize = 10_000;
pub const FLAGSHIP_SYS_MAX_SLOC: usize = 200;
pub const FLAGSHIP_GLSL_MAX_BYTES: usize = 24_576;
pub const FLAGSHIP_WASM_GZIP_HARD_CAP: usize = 512_000;
pub const FLAGSHIP_BOOT_JS_GZIP_HARD_CAP: usize = 12_288;

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    let rest = if args.is_empty() { &[] } else { &args[1..] };
    match sub {
        "build" => cmd_build(repo_root, parse_out_dir(repo_root, rest)?),
        "check" => cmd_check(repo_root, parse_out_dir(repo_root, rest)?),
        "sync" => cmd_sync(repo_root),
        "-h" | "--help" | "help" => {
            println!("Usage: cargo xtask flagship <build|check|sync> [--out-dir <dir>] [--check]");
            Ok(())
        }
        other => Err(format!(
            "Unknown flagship subcommand '{other}'. Use build, check, or sync."
        )),
    }
}

fn parse_out_dir(repo_root: &Path, args: &[String]) -> Result<PathBuf, String> {
    let mut out = repo_root.join("target/flagship");
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out-dir" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "Missing value for '--out-dir'.".to_owned())?;
                let p = PathBuf::from(val);
                out = if p.is_absolute() {
                    p
                } else {
                    repo_root.join(p)
                };
            }
            "--check" => {}
            other => return Err(format!("Unknown flag '{other}' for flagship.")),
        }
        i += 1;
    }
    Ok(out)
}

fn cmd_build(repo_root: &Path, out_dir: PathBuf) -> Result<(), String> {
    let sys_manifest = repo_root.join("crates/srx-flagship-sys/Cargo.toml");
    let lib_manifest = repo_root.join("crates/srx-flagship/Cargo.toml");
    let status = Command::new("cargo")
        .args([
            "build",
            "--manifest-path",
            &sys_manifest.to_string_lossy(),
            "--target",
            "wasm32-unknown-unknown",
            "--release",
        ])
        .status()
        .map_err(|e| format!("Failed spawning cargo build: {e}"))?;
    if !status.success() {
        return Err(format!("srx-flagship-sys WASM build failed ({status})."));
    }
    fs::create_dir_all(&out_dir).map_err(|e| format!("Cannot create out dir: {e}"))?;
    let src_wasm = repo_root.join(
        "crates/srx-flagship-sys/target/wasm32-unknown-unknown/release/srx_flagship_sys.wasm",
    );
    let dst_wasm = out_dir.join("srx_flagship.wasm");
    fs::copy(&src_wasm, &dst_wasm).map_err(|e| format!("Failed copying WASM: {e}"))?;
    let dst_boot = out_dir.join("boot.js");
    let status = Command::new("cargo")
        .args([
            "run",
            "--manifest-path",
            &lib_manifest.to_string_lossy(),
            "--bin",
            "srx-flagship-boot",
            "--",
            "--out",
            &dst_boot.to_string_lossy(),
        ])
        .status()
        .map_err(|e| format!("Failed running srx-flagship-boot: {e}"))?;
    if !status.success() {
        return Err(format!("srx-flagship-boot failed ({status})."));
    }
    cmd_check(repo_root, out_dir)
}

fn cmd_check(repo_root: &Path, out_dir: PathBuf) -> Result<(), String> {
    let eng_src = repo_root.join("crates/srx-flagship/src");
    let sys_src = repo_root.join("crates/srx-flagship-sys/src");
    let eng_sloc = count_rs_sloc(&eng_src)?;
    let sys_sloc = count_rs_sloc(&sys_src)?;
    let total_sloc = eng_sloc + sys_sloc;
    if total_sloc > FLAGSHIP_MAX_SLOC {
        return Err(format!(
            "srx-flagship SLOC {total_sloc} exceeds {FLAGSHIP_MAX_SLOC} cap."
        ));
    }
    if sys_sloc > FLAGSHIP_SYS_MAX_SLOC {
        return Err(format!(
            "srx-flagship-sys SLOC {sys_sloc} exceeds {FLAGSHIP_SYS_MAX_SLOC} cap."
        ));
    }
    let shaders_rs = eng_src.join("core/webgl2/shaders.rs");
    let shader_src = fs::read_to_string(&shaders_rs)
        .map_err(|e| format!("Cannot read {}: {e}", shaders_rs.display()))?;
    let glsl_bytes = measure_glsl_bytes(&shader_src);
    if glsl_bytes > FLAGSHIP_GLSL_MAX_BYTES {
        return Err(format!(
            "srx-flagship GLSL {glsl_bytes} B exceeds {FLAGSHIP_GLSL_MAX_BYTES} B cap."
        ));
    }
    let wasm = out_dir.join("srx_flagship.wasm");
    let boot = out_dir.join("boot.js");
    if wasm.is_file() {
        let gz = gzip_size(&wasm)?;
        if gz > FLAGSHIP_WASM_GZIP_HARD_CAP {
            return Err(format!(
                "srx_flagship.wasm gzip {gz} B exceeds {FLAGSHIP_WASM_GZIP_HARD_CAP} B cap."
            ));
        }
        println!("OK: wasm_gzip={gz}B");
    }
    if boot.is_file() {
        let text = fs::read_to_string(&boot)
            .map_err(|e| format!("Cannot read {}: {e}", boot.display()))?;
        if text.contains(".style.") {
            return Err("boot.js must not mutate .style.* under style-src 'self'.".to_owned());
        }
        if text.contains("innerHTML") {
            return Err("boot.js must not use innerHTML.".to_owned());
        }
        let gz = gzip_size(&boot)?;
        if gz > FLAGSHIP_BOOT_JS_GZIP_HARD_CAP {
            return Err(format!(
                "boot.js gzip {gz} B exceeds {FLAGSHIP_BOOT_JS_GZIP_HARD_CAP} B cap."
            ));
        }
        println!("OK: boot_gzip={gz}B");
    }
    println!(
        "OK: flagship check passed (sloc={total_sloc}/{FLAGSHIP_MAX_SLOC}, sys={sys_sloc}/{FLAGSHIP_SYS_MAX_SLOC}, glsl={glsl_bytes}B/{FLAGSHIP_GLSL_MAX_BYTES}B)."
    );
    Ok(())
}

fn cmd_sync(repo_root: &Path) -> Result<(), String> {
    let canonical = repo_root.join("crates/srx-flagship/src/core");
    let base_map = hash_tree(&canonical, &canonical)?;
    let siblings = [
        (
            "shulni",
            repo_root.join("shulni/crates/sn-flagship/src/core"),
        ),
        (
            "prangri",
            repo_root.join("prangri/crates/pn-flagship/src/core"),
        ),
    ];
    let mut checked = 0usize;
    for (name, dir) in siblings {
        if !dir.is_dir() {
            println!(
                "SKIP: {name} src/core not yet scaffolded ({})",
                dir.display()
            );
            continue;
        }
        let sib_map = hash_tree(&dir, &dir)?;
        if sib_map != base_map {
            return Err(format!(
                "Flagship src/core drift detected between sharbh ({} files) and {name} ({} files).",
                base_map.len(),
                sib_map.len()
            ));
        }
        checked += 1;
        println!(
            "OK: {name} src/core matches sharbh ({} files).",
            sib_map.len()
        );
    }
    println!(
        "OK: flagship sync check passed ({} canonical files, {checked} sibling repos verified).",
        base_map.len()
    );
    Ok(())
}

fn hash_tree(root: &Path, dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("Cannot read {}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            return Err(format!("Symlink forbidden in src/core: {}", path.display()));
        }
        if ft.is_dir() {
            out.extend(hash_tree(root, &path)?);
        } else if ft.is_file() {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let digest =
                sha256_file(&path).map_err(|e| format!("Cannot hash {}: {e}", path.display()))?;
            out.insert(rel, digest);
        }
    }
    Ok(out)
}

fn count_rs_sloc(dir: &Path) -> Result<usize, String> {
    let mut total = 0usize;
    let entries = fs::read_dir(dir).map_err(|e| format!("Cannot read {}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            total += count_rs_sloc(&path)?;
        } else if ft.is_file() && path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
            for line in text.lines() {
                let t = line.trim();
                if t.starts_with("#[cfg(test)]") {
                    break;
                }
                if !t.is_empty() && !t.starts_with("//") {
                    total += 1;
                }
            }
        }
    }
    Ok(total)
}

fn measure_glsl_bytes(src: &str) -> usize {
    let mut total = 0usize;
    let mut in_shader = false;
    for line in src.lines() {
        let t = line.trim();
        if t.contains("#version 300 es") {
            in_shader = true;
        }
        if in_shader {
            total += line.len() + 1;
            if t.contains("\"#;") || t.ends_with("\";") {
                in_shader = false;
            }
        }
    }
    total
}

fn gzip_size(path: &Path) -> Result<usize, String> {
    let out = Command::new("gzip")
        .args(["-9", "-c", &path.to_string_lossy()])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed running gzip: {e}"))?;
    if !out.status.success() {
        return Err(format!("gzip failed for {}", path.display()));
    }
    Ok(out.stdout.len())
}
