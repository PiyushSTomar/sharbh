//! Emits build-time `boot.js` from `srx-arcade` layout constants.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::{env, process::ExitCode};

static NEXT_ARCADE_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[cfg(unix)]
const UNIX_O_NOFOLLOW: i32 = if cfg!(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
)) {
    0x0100
} else if cfg!(all(
    target_os = "linux",
    any(target_arch = "aarch64", target_arch = "arm")
)) {
    0o100000
} else if cfg!(target_os = "linux") {
    0o400000
} else {
    0
};

fn reject_non_regular(path: &Path) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_file())
    {
        return Err(format!(
            "refusing to overwrite symlink or non-regular file '{}'",
            path.display()
        ));
    }
    Ok(())
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let pmeta = fs::symlink_metadata(parent).map_err(|e| e.to_string())?;
    if pmeta.file_type().is_symlink() || !pmeta.file_type().is_dir() {
        return Err(format!(
            "output directory '{}' must be a non-symlink directory",
            parent.display()
        ));
    }
    reject_non_regular(path)?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("invalid output file name '{}'", path.display()))?;
    let seq = NEXT_ARCADE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.tmp.{}.{seq}", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW);
    }
    let mut file = opts.open(&tmp).map_err(|e| e.to_string())?;
    let res = file
        .write_all(bytes)
        .and_then(|()| file.flush())
        .map_err(|e| e.to_string());
    drop(file);
    let res = res
        .and_then(|()| reject_non_regular(path))
        .and_then(|()| fs::rename(&tmp, path).map_err(|e| e.to_string()));
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let js = srx_arcade::boot::render_boot_js();
    let Some(pos) = args.iter().position(|a| a == "--out") else {
        print!("{js}");
        return ExitCode::SUCCESS;
    };
    let Some(path) = args.get(pos + 1) else {
        eprintln!("ERROR: --out requires a file path.");
        return ExitCode::FAILURE;
    };
    write_atomic_nofollow(Path::new(path), js.as_bytes()).map_or_else(
        |err| {
            eprintln!("ERROR: failed to write {path}: {err}");
            ExitCode::FAILURE
        },
        |()| ExitCode::SUCCESS,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_atomic_nofollow_writes_file_and_rejects_symlinks() {
        let base = std::env::temp_dir().join(format!("srx-arcade-out-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap_or_else(|e| panic!("mkdir: {e}"));
        let out = base.join("boot.js");
        write_atomic_nofollow(&out, b"console.log('ok');\n")
            .unwrap_or_else(|e| panic!("write failed: {e}"));
        let got = fs::read_to_string(&out).unwrap_or_else(|e| panic!("read: {e}"));
        assert_eq!(got, "console.log('ok');\n");

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let sentinel = base.join("sentinel.js");
            fs::write(&sentinel, "original").unwrap_or_else(|e| panic!("write sentinel: {e}"));
            let link = base.join("link.js");
            symlink(&sentinel, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
            let err = write_atomic_nofollow(&link, b"tampered")
                .err()
                .unwrap_or_else(|| panic!("expected symlink rejection"));
            assert!(err.contains("symlink"));
            let after = fs::read_to_string(&sentinel).unwrap_or_else(|e| panic!("read: {e}"));
            assert_eq!(after, "original");
        }
        let _ = fs::remove_dir_all(&base);
    }
}
