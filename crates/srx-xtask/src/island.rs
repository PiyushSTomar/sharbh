use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const ISLAND_CMD_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_ISLAND_WASM_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ISLAND_BOOT_BYTES: u64 = 256 * 1024;
static ISLAND_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Hard gzip ceiling for `srx_island.wasm` (`120 KiB`, matching `srx-site::verify`).
pub const ISLAND_WASM_GZIP_HARD_CAP: usize = 122_880;
/// Hard gzip ceiling for emitted `boot.js` (`4 KiB`, matching `srx-site::verify`).
pub const ISLAND_BOOT_JS_GZIP_HARD_CAP: usize = 4_096;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0o400000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn run_command_status_bounded(
    cmd: &mut Command,
    timeout: Duration,
    label: &str,
) -> Result<(), String> {
    cmd.stdin(Stdio::null());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn {label}: {e}"))?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return Ok(());
                }
                return Err(format!("{label} failed (exit status {status})."));
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!(
                        "{label} timed out after {}s.",
                        timeout.as_secs().max(1)
                    ));
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Failed waiting for {label}: {e}"));
            }
        }
    }
}

fn read_regular_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let meta =
        fs::symlink_metadata(path).map_err(|e| format!("Cannot stat {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!(
            "Refusing symlink or non-regular file: {}",
            path.display()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    let fmeta = file
        .metadata()
        .map_err(|e| format!("Cannot stat {}: {e}", path.display()))?;
    if !fmeta.file_type().is_file() {
        return Err(format!(
            "Opened path is not a regular file: {}",
            path.display()
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    if (buf.len() as u64) > max_bytes {
        return Err(format!(
            "File {} exceeds {max_bytes} byte limit.",
            path.display()
        ));
    }
    Ok(buf)
}

fn copy_regular_atomic_nofollow(src: &Path, dst: &Path, max_bytes: u64) -> Result<(), String> {
    let bytes = read_regular_bytes_capped(src, max_bytes)?;
    match fs::symlink_metadata(dst) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
            return Err(format!(
                "Refusing to overwrite symlink or non-regular destination: {}",
                dst.display()
            ));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Cannot stat {}: {e}", dst.display())),
    }
    let seq = ISLAND_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(
        ".{}.tmp.{}.{seq}",
        dst.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("artifact"),
        std::process::id()
    );
    let tmp_path = dst.with_file_name(tmp_name);
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow());
    }
    let mut file = opts
        .open(&tmp_path)
        .map_err(|e| format!("Failed creating temp file {}: {e}", tmp_path.display()))?;
    if let Err(e) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed writing {}: {e}", tmp_path.display()));
    }
    drop(file);
    fs::rename(&tmp_path, dst).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!(
            "Failed renaming {} to {}: {e}",
            tmp_path.display(),
            dst.display()
        )
    })
}

fn gzip_best_len(path: &Path) -> Result<usize, String> {
    let output = Command::new("gzip")
        .args(["-9", "-n", "-c"])
        .arg(path)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed to spawn gzip for {}: {e}", path.display()))?;
    if !output.status.success() {
        return Err(format!(
            "gzip failed for {} (exit status {}).",
            path.display(),
            output.status
        ));
    }
    Ok(output.stdout.len())
}

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    let rest = if args.is_empty() { &[] } else { &args[1..] };
    match sub {
        "build" => cmd_build(repo_root, parse_out_dir(repo_root, rest)?),
        "check" => cmd_check(repo_root, parse_out_dir(repo_root, rest)?),
        "-h" | "--help" | "help" => {
            println!("Usage: cargo xtask island <build|check> [--out-dir <dir>]");
            Ok(())
        }
        other => Err(format!(
            "Unknown island subcommand '{other}'. Use build or check."
        )),
    }
}

fn parse_out_dir(repo_root: &Path, args: &[String]) -> Result<PathBuf, String> {
    let mut out = repo_root.join("target/island");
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
            other => return Err(format!("Unknown flag '{other}' for island.")),
        }
        i += 1;
    }
    Ok(out)
}

fn cmd_build(repo_root: &Path, out_dir: PathBuf) -> Result<(), String> {
    let sys_manifest = repo_root.join("crates/srx-island-sys/Cargo.toml");
    let engine_manifest = repo_root.join("crates/srx-island/Cargo.toml");
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("Failed to create {}: {e}", out_dir.display()))?;

    let cargo = crate::dispatch::resolved_cargo_program();
    let mut build_cmd = Command::new(&cargo);
    build_cmd
        .args([
            "build",
            "--manifest-path",
            &sys_manifest.to_string_lossy(),
            "--target",
            "wasm32-unknown-unknown",
            "--release",
        ])
        .current_dir(repo_root);
    if let Some(bin_dir) = cargo.parent() {
        let rustc = bin_dir.join(if cfg!(windows) { "rustc.exe" } else { "rustc" });
        if rustc.is_file() {
            build_cmd.env("RUSTC", rustc);
        }
    }
    run_command_status_bounded(
        &mut build_cmd,
        ISLAND_CMD_TIMEOUT,
        "cargo build for srx-island-sys (wasm32-unknown-unknown)",
    )?;

    let built_wasm = repo_root
        .join("crates/srx-island-sys/target/wasm32-unknown-unknown/release/srx_island_sys.wasm");
    if !built_wasm.is_file() {
        return Err(format!(
            "Expected WASM artifact missing: {}",
            built_wasm.display()
        ));
    }
    let staged_wasm = out_dir.join("srx_island.wasm");
    copy_regular_atomic_nofollow(&built_wasm, &staged_wasm, MAX_ISLAND_WASM_BYTES)?;

    let staged_boot = out_dir.join("boot.js");
    let mut boot_cmd = Command::new(&cargo);
    boot_cmd
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            &engine_manifest.to_string_lossy(),
            "--bin",
            "srx-island-boot",
            "--",
            "--out",
            &staged_boot.to_string_lossy(),
        ])
        .current_dir(repo_root);
    run_command_status_bounded(
        &mut boot_cmd,
        ISLAND_CMD_TIMEOUT,
        "srx-island boot.js emitter",
    )?;

    let wasm_raw = fs::metadata(&staged_wasm).map(|m| m.len()).unwrap_or(0);
    let boot_raw = fs::metadata(&staged_boot).map(|m| m.len()).unwrap_or(0);
    let wasm_gz = gzip_best_len(&staged_wasm)?;
    let boot_gz = gzip_best_len(&staged_boot)?;
    let wasm_sha =
        crate::sha256::sha256_file(&staged_wasm).map_err(|e| format!("sha256 wasm: {e}"))?;
    let boot_sha =
        crate::sha256::sha256_file(&staged_boot).map_err(|e| format!("sha256 boot.js: {e}"))?;
    println!(
        "OK: island staged wasm={wasm_raw} B ({wasm_gz} B gz, sha256={wasm_sha}), boot.js={boot_raw} B ({boot_gz} B gz, sha256={boot_sha}) in {}",
        out_dir.display()
    );
    Ok(())
}

fn cmd_check(repo_root: &Path, out_dir: PathBuf) -> Result<(), String> {
    let cargo = crate::dispatch::resolved_cargo_program();
    for (label, manifest_rel) in [
        ("srx-island tests", "crates/srx-island/Cargo.toml"),
        ("srx-island-sys tests", "crates/srx-island-sys/Cargo.toml"),
    ] {
        let mut test_cmd = Command::new(&cargo);
        test_cmd
            .args([
                "test",
                "--quiet",
                "--manifest-path",
                &repo_root.join(manifest_rel).to_string_lossy(),
            ])
            .current_dir(repo_root);
        run_command_status_bounded(&mut test_cmd, ISLAND_CMD_TIMEOUT, label)?;
    }

    let staged_wasm = out_dir.join("srx_island.wasm");
    let staged_boot = out_dir.join("boot.js");
    if !staged_wasm.is_file() || !staged_boot.is_file() {
        return Err(format!(
            "Staged island artifacts missing in {}. Run `cargo xtask island build` first.",
            out_dir.display()
        ));
    }

    let wasm_bytes = read_regular_bytes_capped(&staged_wasm, MAX_ISLAND_WASM_BYTES)?;
    if !wasm_bytes.starts_with(b"\0asm") {
        return Err(format!(
            "{} does not start with valid WASM magic bytes.",
            staged_wasm.display()
        ));
    }
    let wasm_gz = gzip_best_len(&staged_wasm)?;
    if wasm_gz > ISLAND_WASM_GZIP_HARD_CAP {
        return Err(format!(
            "srx_island.wasm gzip size {wasm_gz} B exceeds cap {ISLAND_WASM_GZIP_HARD_CAP} B."
        ));
    }

    let boot_bytes = read_regular_bytes_capped(&staged_boot, MAX_ISLAND_BOOT_BYTES)?;
    let boot_text =
        String::from_utf8(boot_bytes).map_err(|e| format!("boot.js is not valid UTF-8: {e}"))?;
    for banned in [
        "innerHTML",
        "requestAnimationFrame",
        "setInterval",
        " eval(",
        "new Function",
    ] {
        if boot_text.contains(banned) {
            return Err(format!("boot.js contains banned pattern '{banned}'."));
        }
    }
    let boot_gz = gzip_best_len(&staged_boot)?;
    if boot_gz > ISLAND_BOOT_JS_GZIP_HARD_CAP {
        return Err(format!(
            "boot.js gzip size {boot_gz} B exceeds cap {ISLAND_BOOT_JS_GZIP_HARD_CAP} B."
        ));
    }

    println!(
        "OK: island wasm_gz={wasm_gz}/{ISLAND_WASM_GZIP_HARD_CAP} B boot_gz={boot_gz}/{ISLAND_BOOT_JS_GZIP_HARD_CAP} B"
    );
    Ok(())
}
