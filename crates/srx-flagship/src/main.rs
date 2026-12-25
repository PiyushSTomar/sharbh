//! Build-time CLI emitting `boot.js` with atomic `O_NOFOLLOW`/`O_NONBLOCK` writes.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x800;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

fn check_regular_target_or_missing(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "refusing to overwrite symlink or non-regular {}",
                        path.display()
                    ),
                ));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if bytes.len() > 64 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "boot.js output exceeds 64 KiB safety cap",
        ));
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
        let meta = fs::symlink_metadata(parent)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("refusing symlink parent {}", parent.display()),
            ));
        }
    }
    check_regular_target_or_missing(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".boot-{}-{seq}.tmp", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let mut file = opts.open(&tmp)?;
    let res = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(err) = res {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = check_regular_target_or_missing(path).and_then(|()| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut out_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" if i + 1 < args.len() => {
                out_path = Some(args[i + 1].clone());
                i += 2;
            }
            _ => {
                eprintln!("Usage: srx-flagship-boot --out <path>");
                return ExitCode::from(2);
            }
        }
    }
    let js = srx_flagship::emit_boot_js();
    if let Some(p) = out_path {
        if let Err(err) = write_atomic_nofollow(Path::new(&p), js.as_bytes()) {
            eprintln!("ERROR: {err}");
            return ExitCode::FAILURE;
        }
    } else {
        print!("{js}");
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_test_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let dir = env::temp_dir().join(format!(
            "srx-flagship-boot-{tag}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    #[test]
    fn write_atomic_nofollow_writes_boot_js_and_enforces_size_cap()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_test_dir("ok")?;
        let out = dir.join("boot.js");
        let js = srx_flagship::emit_boot_js();
        write_atomic_nofollow(&out, js.as_bytes())?;
        assert_eq!(fs::read_to_string(&out)?, js);

        let oversized = vec![b'a'; 64 * 1024 + 1];
        assert!(write_atomic_nofollow(&dir.join("big.js"), &oversized).is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn write_atomic_nofollow_rejects_symlink_target_and_parent()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::os::unix::fs::symlink;

        let dir = temp_test_dir("sym")?;
        let real_file = dir.join("real.js");
        fs::write(&real_file, b"ok")?;
        let sym_file = dir.join("link.js");
        symlink(&real_file, &sym_file)?;
        assert!(write_atomic_nofollow(&sym_file, b"bad").is_err());
        assert_eq!(fs::read(&real_file)?, b"ok");

        let real_sub = dir.join("sub");
        fs::create_dir_all(&real_sub)?;
        let sym_sub = dir.join("sym_sub");
        symlink(&real_sub, &sym_sub)?;
        assert!(write_atomic_nofollow(&sym_sub.join("boot.js"), b"bad").is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
