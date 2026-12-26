//! Property and security boundary tests for core fail-closed `srx-sys` I/O helpers.

use proptest::prelude::*;
use srx_sys::{
    open_new_private_file, open_regular_read_nofollow, read_regular_file_capped,
    validate_clean_dir_path,
};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-sys-confined-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[test]
fn validate_clean_dir_path_rejects_empty_traversal_and_invisible_chars() {
    assert!(validate_clean_dir_path(std::path::Path::new(""), "empty").is_err());
    assert!(validate_clean_dir_path(std::path::Path::new("a/../b"), "trav").is_err());
    assert!(validate_clean_dir_path(std::path::Path::new("a/\u{202E}b"), "bidi").is_err());
    assert!(validate_clean_dir_path(std::path::Path::new("a/\u{E0041}b"), "tag").is_err());
    assert!(validate_clean_dir_path(std::path::Path::new("a/\0b"), "nul").is_err());
    assert!(open_regular_read_nofollow(std::path::Path::new("a/../b")).is_err());
    assert!(open_regular_read_nofollow(std::path::Path::new("a/\u{E0041}b")).is_err());
    assert!(validate_clean_dir_path(std::path::Path::new("safe/path.txt"), "ok").is_ok());
}

#[test]
fn open_new_private_file_sets_0600_and_rejects_existing_or_0644_files() {
    let dir = temp_dir("private");
    let created = dir.join("secret.bin");
    let mut file = open_new_private_file(&created, "secret")
        .unwrap_or_else(|e| panic!("open_new_private_file: {e}"));
    file.write_all(b"top-secret")
        .unwrap_or_else(|e| panic!("write_all: {e}"));
    drop(file);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = fs::symlink_metadata(&created).unwrap_or_else(|e| panic!("stat: {e}"));
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    }

    // Re-creating must fail closed (O_EXCL).
    assert!(open_new_private_file(&created, "secret-dup").is_err());

    // Pre-existing 0644 file must also be rejected.
    let public_file = dir.join("public.txt");
    fs::write(&public_file, b"public").unwrap_or_else(|e| panic!("write public: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&public_file, fs::Permissions::from_mode(0o644))
            .unwrap_or_else(|e| panic!("chmod 0644: {e}"));
    }
    assert!(open_new_private_file(&public_file, "public").is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = dir.join("link.bin");
        symlink(&created, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(open_new_private_file(&link, "link").is_err());
        assert!(open_regular_read_nofollow(&link).is_err());
        assert!(read_regular_file_capped(&link, 1024, "link").is_err());

        let real_sub = dir.join("real-sub");
        fs::create_dir_all(&real_sub).unwrap_or_else(|e| panic!("mkdir real-sub: {e}"));
        let inside = real_sub.join("inside.txt");
        fs::write(&inside, b"inside").unwrap_or_else(|e| panic!("write inside: {e}"));
        let sym_dir = dir.join("sym-dir");
        symlink(&real_sub, &sym_dir).unwrap_or_else(|e| panic!("symlink dir: {e}"));
        assert!(open_regular_read_nofollow(&sym_dir.join("inside.txt")).is_err());
        assert!(open_new_private_file(&sym_dir.join("new.bin"), "sym-parent-new").is_err());
    }

    let _ = fs::remove_dir_all(&dir);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn read_regular_file_capped_enforces_exact_bounds(data in proptest::collection::vec(any::<u8>(), 0..=256)) {
        let dir = temp_dir("bounds");
        let path = dir.join("payload.bin");
        fs::write(&path, &data).unwrap_or_else(|e| panic!("write payload: {e}"));

        let len = data.len() as u64;
        let exact = read_regular_file_capped(&path, len, "exact")
            .unwrap_or_else(|e| panic!("exact read failed: {e}"));
        prop_assert_eq!(&exact, &data);

        let over = read_regular_file_capped(&path, len.saturating_add(1), "over")
            .unwrap_or_else(|e| panic!("over read failed: {e}"));
        prop_assert_eq!(&over, &data);

        if len > 0 {
            prop_assert!(read_regular_file_capped(&path, len - 1, "short").is_err());
        } else {
            let zero = read_regular_file_capped(&path, 0, "zero")
                .unwrap_or_else(|e| panic!("zero read failed: {e}"));
            prop_assert!(zero.is_empty());
        }

        let _ = fs::remove_dir_all(&dir);
    }
}
