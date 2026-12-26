//! Planted-positive smoke test verifying `.srx/clippy-std/clippy.toml` rejects
//! `PermissionsExt::from_mode` and `std::os::unix::fs::symlink`.

#[cfg(unix)]
#[test]
fn clippy_std_profile_rejects_from_mode_and_symlink() {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDirGuard(PathBuf);
    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-clippy-std-smoke-{}-{nanos}",
        std::process::id()
    ));
    let _guard = TempDirGuard(dir.clone());
    let src_dir = dir.join("src");
    fs::create_dir_all(&src_dir).unwrap_or_else(|e| panic!("mkdir src: {e}"));

    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"clippy-std-probe\"\nversion = \"0.0.1\"\nedition = \"2024\"\n",
    )
    .unwrap_or_else(|e| panic!("write Cargo.toml: {e}"));
    fs::write(
        src_dir.join("lib.rs"),
        r#"use std::fs::Permissions;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

pub fn probe(src: &Path, dst: &Path) -> std::io::Result<Permissions> {
    symlink(src, dst)?;
    Ok(Permissions::from_mode(0o644))
}
"#,
    )
    .unwrap_or_else(|e| panic!("write lib.rs: {e}"));

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|e| panic!("resolve repo root: {e}"));
    let conf_dir = repo_root.join(".srx/clippy-std");
    assert!(conf_dir.join("clippy.toml").is_file());

    let out = Command::new("cargo")
        .current_dir(&dir)
        .env("CLIPPY_CONF_DIR", &conf_dir)
        .args([
            "clippy",
            "--offline",
            "--",
            "-D",
            "clippy::disallowed_methods",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn cargo clippy: {e}"));

    assert!(
        !out.status.success(),
        "expected clippy to reject probe; stdout={}\nstderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("from_mode"),
        "missing from_mode diagnostic:\n{stderr}"
    );
    assert!(
        stderr.contains("symlink"),
        "missing symlink diagnostic:\n{stderr}"
    );
}
