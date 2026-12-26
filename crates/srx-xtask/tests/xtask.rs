use srx_xtask::backlog;
use srx_xtask::dispatch::prebuilt_is_fresh;
use srx_xtask::package::linux::{has_forbidden_ldd_libs, parse_glibc_violations};
use srx_xtask::package::mobile::has_16k_elf_alignment;
use srx_xtask::package::tv::parse_rustc_minor;
use srx_xtask::package::web::has_forbidden_web_deps;
use srx_xtask::package::{self, parse_opts};
use srx_xtask::release::{
    BumpKind, ReleasePhase, USABLE_ADE_CORE_CRATES, USABLE_ADE_CORE_TASKS,
    USABLE_ADE_GA_EXTRA_CRATES, USABLE_ADE_GA_EXTRA_TASKS, bump_semver, check_usable_ade_gate,
    check_version_consistency, cut_changelog_release, parse_semver, release_phase,
    update_c_version_macro, update_gradle_version_name, update_plist_short_version,
    update_root_cargo_toml, update_standalone_cargo_toml,
};
use srx_xtask::sha256::sha256_hex;
use srx_xtask::validate;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-xtask-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("create_dir_all failed: {e}");
    }
    dir
}

fn seed_valid_repo(root: &Path) {
    for sub in ["scripts", "brand/assets", ".srx/clippy-std", ".githooks"] {
        if let Err(e) = fs::create_dir_all(root.join(sub)) {
            panic!("mkdir {sub}: {e}");
        }
    }
    let _ = fs::write(root.join("VERSION"), "0.0.1\n");
    let _ = fs::write(root.join("deny.toml"), "[licenses]\nallow = [\"MIT\"]\n");
    let _ = fs::write(root.join("clippy.toml"), "disallowed-methods = []\n");
    let _ = fs::write(
        root.join(".srx/clippy-std/clippy.toml"),
        "disallowed-methods = [\n  { path = \"std::os::unix::fs::PermissionsExt::from_mode\" },\n  { path = \"std::os::unix::fs::symlink\" },\n]\n",
    );
    let _ = fs::write(
        root.join(".srx/lint-baseline.yaml"),
        "schema_version: 1\ncrates: {}\n",
    );
    let _ = fs::write(
        root.join(".srx/ste-glossary.toml"),
        "technical_names = [\"ADE\"]\n",
    );
    let _ = fs::write(
        root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"stable\"\n",
    );
    let _ = fs::write(root.join("scripts/sharbh.wxs"), "<Wix></Wix>\n");
    let _ = fs::write(root.join("scripts/README.md"), "# Scripts\n");
    let _ = fs::write(root.join("brand/assets/mark.svg"), "<svg></svg>\n");
    let _ = fs::write(
        root.join(".srx/allowed_signers"),
        "sarvex@sharbh,sarvex.jatasra@gmail.com namespaces=\"file,git\" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIEho9NXaCEGrhxrVVn6V+h+SkdGWmdD835KFNn+YcHVp\n",
    );
    for hook in [
        "pre-commit",
        "commit-msg",
        "pre-push",
        "reference-transaction",
    ] {
        let _ = fs::write(
            root.join(".githooks").join(hook),
            format!("#!/bin/sh\nexec cargo xtask hook {hook} \"$@\"\n"),
        );
    }
}

#[test]
fn sha256_matches_nist_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn glibc_and_ldd_parsers_work() {
    let sample = "000000 GLIBC_2.2.5 GLIBC_2.34 GLIBC_2.35 GLIBC_2.36 GLIBC_3.0\n";
    let bad = parse_glibc_violations(sample);
    assert_eq!(bad, vec!["GLIBC_2.36", "GLIBC_3.0"]);
    assert!(parse_glibc_violations("GLIBC_2.17 GLIBC_2.35").is_empty());

    assert!(has_forbidden_ldd_libs(
        "libgtk-3.so.0 => /usr/lib/libgtk-3.so.0"
    ));
    assert!(has_forbidden_ldd_libs("libwebkit2gtk-4.1.so => found"));
    assert!(has_forbidden_ldd_libs("libssl.so.3 => found"));
    assert!(!has_forbidden_ldd_libs("libc.so.6 => /lib/libc.so.6"));
}

#[test]
fn web_dep_and_alignment_and_rustc_parsers_work() {
    assert!(has_forbidden_web_deps("srx-web v0.0.1\nwgpu v24.0.0\n"));
    assert!(has_forbidden_web_deps("naga v24.0.0\n"));
    assert!(has_forbidden_web_deps("vello v0.4.0\n"));
    assert!(has_forbidden_web_deps("tree-sitter v0.25.0\n"));
    assert!(!has_forbidden_web_deps("srx-web v0.0.1\nweb-sys v0.3.77\n"));

    assert!(has_16k_elf_alignment("  LOAD 0x000000 0x000000 0x4000\n"));
    assert!(has_16k_elf_alignment("  LOAD offset 0 align 2**14\n"));
    assert!(!has_16k_elf_alignment("  LOAD 0x000000 0x000000 0x1000\n"));

    assert_eq!(
        parse_rustc_minor("rustc 1.95.0 (abcd 2026-01-01)"),
        Some(95)
    );
    assert_eq!(parse_rustc_minor("rustc 1.92.1"), Some(92));
}

#[test]
fn prebuilt_freshness_detects_stale_manifest_and_nested_src() {
    let dir = temp_dir("fresh");
    let crate_dir = dir.join("crates/tool");
    let nested_dir = crate_dir.join("src/sub");
    if let Err(e) = fs::create_dir_all(&nested_dir) {
        panic!("mkdir: {e}");
    }
    let manifest = crate_dir.join("Cargo.toml");
    let nested_rs = nested_dir.join("mod.rs");
    let bin = dir.join("tool-bin");

    let _ = fs::write(&manifest, "[package]\nname = \"tool\"\n");
    let _ = fs::write(&nested_rs, "pub fn ok() {}\n");
    thread::sleep(Duration::from_millis(20));
    let _ = fs::write(&bin, "#!/bin/sh\nexit 0\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
    }
    assert!(prebuilt_is_fresh(&bin, &crate_dir));

    thread::sleep(Duration::from_millis(20));
    let _ = fs::write(&nested_rs, "pub fn updated() {}\n");
    assert!(!prebuilt_is_fresh(&bin, &crate_dir));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn prebuilt_freshness_watches_shared_icon_ir_for_srx_font() {
    let dir = temp_dir("fresh-font-ir");
    let font_dir = dir.join("crates/srx-font");
    let icons_src = dir.join("crates/srx-icons/src");
    if let Err(e) = fs::create_dir_all(font_dir.join("src")) {
        panic!("mkdir font: {e}");
    }
    if let Err(e) = fs::create_dir_all(&icons_src) {
        panic!("mkdir icons: {e}");
    }
    let manifest = font_dir.join("Cargo.toml");
    let main_rs = font_dir.join("src/main.rs");
    let ir_rs = icons_src.join("ir.rs");
    let vec_rs = icons_src.join("trinity_vectors.rs");
    let nerd_rs = icons_src.join("nerd_vectors.rs");
    let ui_rs = icons_src.join("ui_icons.rs");
    let file_rs = icons_src.join("file_icons.rs");
    let bin = dir.join("srx-font-bin");

    let _ = fs::write(&manifest, "[package]\nname = \"srx-font\"\n");
    let _ = fs::write(&main_rs, "fn main() {}\n");
    let _ = fs::write(&ir_rs, "pub const X: u8 = 1;\n");
    let _ = fs::write(&vec_rs, "pub const Y: u8 = 2;\n");
    let _ = fs::write(&nerd_rs, "pub const Z: u8 = 3;\n");
    let _ = fs::write(&ui_rs, "pub const W: u8 = 4;\n");
    let _ = fs::write(&file_rs, "pub const F: u8 = 5;\n");
    thread::sleep(Duration::from_millis(20));
    let _ = fs::write(&bin, "#!/bin/sh\nexit 0\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
    }
    assert!(prebuilt_is_fresh(&bin, &font_dir));

    for shared in [&ir_rs, &vec_rs, &nerd_rs, &ui_rs, &file_rs] {
        thread::sleep(Duration::from_millis(20));
        let _ = fs::write(shared, "pub const UPDATED: u8 = 9;\n");
        assert!(!prebuilt_is_fresh(&bin, &font_dir));
        thread::sleep(Duration::from_millis(20));
        let _ = fs::write(&bin, "#!/bin/sh\nexit 0\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
        }
        assert!(prebuilt_is_fresh(&bin, &font_dir));
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn prebuilt_freshness_watches_shared_icon_ir_for_srx_site() {
    let dir = temp_dir("fresh-site-ir");
    let site_dir = dir.join("crates/srx-site");
    let icons_src = dir.join("crates/srx-icons/src");
    if let Err(e) = fs::create_dir_all(site_dir.join("src")) {
        panic!("mkdir site: {e}");
    }
    if let Err(e) = fs::create_dir_all(&icons_src) {
        panic!("mkdir icons: {e}");
    }
    let manifest = site_dir.join("Cargo.toml");
    let main_rs = site_dir.join("src/main.rs");
    let ir_rs = icons_src.join("ir.rs");
    let trinity_rs = icons_src.join("trinity_vectors.rs");
    let ui_rs = icons_src.join("ui_icons.rs");
    let file_rs = icons_src.join("file_icons.rs");
    let nerd_rs = icons_src.join("nerd_vectors.rs");
    let bin = dir.join("srx-site-bin");

    let _ = fs::write(&manifest, "[package]\nname = \"srx-site\"\n");
    let _ = fs::write(&main_rs, "fn main() {}\n");
    let _ = fs::write(&ir_rs, "pub const X: u8 = 1;\n");
    let _ = fs::write(&trinity_rs, "pub const T: u8 = 2;\n");
    let _ = fs::write(&ui_rs, "pub const W: u8 = 4;\n");
    let _ = fs::write(&file_rs, "pub const F: u8 = 5;\n");
    let _ = fs::write(&nerd_rs, "pub const N: u8 = 6;\n");
    thread::sleep(Duration::from_millis(20));
    let _ = fs::write(&bin, "#!/bin/sh\nexit 0\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
    }
    assert!(prebuilt_is_fresh(&bin, &site_dir));

    // Unwatched nerd_vectors.rs does not invalidate srx-site.
    thread::sleep(Duration::from_millis(20));
    let _ = fs::write(&nerd_rs, "pub const N: u8 = 9;\n");
    assert!(prebuilt_is_fresh(&bin, &site_dir));

    for shared in [&ir_rs, &trinity_rs, &ui_rs, &file_rs] {
        thread::sleep(Duration::from_millis(20));
        let _ = fs::write(shared, "pub const UPDATED: u8 = 9;\n");
        assert!(!prebuilt_is_fresh(&bin, &site_dir));
        thread::sleep(Duration::from_millis(20));
        let _ = fs::write(&bin, "#!/bin/sh\nexit 0\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
        }
        assert!(prebuilt_is_fresh(&bin, &site_dir));
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validate_accepts_pure_rust_and_rejects_shell_scripts() {
    let dir = temp_dir("validate");
    seed_valid_repo(&dir);
    assert!(validate::run(&dir).is_ok());

    let _ = fs::write(dir.join("scripts/foo.sh"), "#!/bin/sh\n");
    let _ = fs::write(dir.join("scripts/bar.ps1"), "Write-Host 'hi'\n");
    assert!(validate::run(&dir).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_dry_runs_succeed_and_invalid_target_fails() {
    let dir = temp_dir("pkg");
    seed_valid_repo(&dir);

    for args in [
        vec!["--target", "all", "--dry-run"],
        vec![
            "--target",
            "web",
            "--stage-dir",
            "/tmp/srx-stage",
            "--dry-run",
        ],
        vec!["--target", "tablet", "--dry-run"],
        vec!["--target", "mobile", "--dry-run"],
        vec!["--target", "icons", "--dry-run"],
        vec!["--target", "tv", "--dry-run"],
        vec!["--target", "windows", "--arch", "arm64", "--dry-run"],
    ] {
        let owned: Vec<String> = args.into_iter().map(str::to_owned).collect();
        assert!(package::run(&dir, &owned).is_ok(), "failed for {owned:?}");
    }

    let bad: Vec<String> = vec![
        "--target".to_owned(),
        "bogus".to_owned(),
        "--dry-run".to_owned(),
    ];
    assert!(package::run(&dir, &bad).is_err());

    let bad_arch: Vec<String> = vec!["--arch".to_owned(), "mips".to_owned()];
    assert!(parse_opts(&dir, "0.0.1", &bad_arch).is_err());

    let skip_icons_args = vec![
        "--target".to_owned(),
        "all".to_owned(),
        "--skip-icons".to_owned(),
    ];
    let parsed_icons = parse_opts(&dir, "0.0.1", &skip_icons_args);
    assert!(parsed_icons.is_ok_and(|o| o.skip_icons));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn backlog_add_next_pick_status_sync_and_check_roundtrip() {
    let dir = temp_dir("backlog");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n");

    let run = |args: &[&str]| {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        backlog::run(&dir, &owned)
    };

    assert!(
        run(&[
            "add",
            "--key",
            "e-alpha",
            "--title",
            "Alpha epic",
            "--kind",
            "epic",
            "--priority",
            "p0",
            "--status",
            "todo",
            "--milestone",
            "v0.1.0-alpha.2",
        ])
        .is_ok()
    );
    assert!(
        run(&[
            "add",
            "--key",
            "t-first",
            "--title",
            "First ready task",
            "--priority",
            "p0",
            "--status",
            "todo",
            "--epic",
            "e-alpha",
            "--milestone",
            "v0.1.0-alpha.2",
            "--crates",
            "srx,srx-kernel",
        ])
        .is_ok()
    );
    assert!(
        run(&[
            "add",
            "--key",
            "t-second",
            "--title",
            "Blocked follow-up task",
            "--priority",
            "p0",
            "--status",
            "todo",
            "--epic",
            "e-alpha",
            "--depends-on",
            "t-first",
            "--milestone",
            "v0.1.0-alpha.2",
        ])
        .is_ok()
    );

    // Sync generates plan/README.md and check passes.
    assert_eq!(backlog::sync_repo(&dir), Ok(true));
    assert!(backlog::check_repo(&dir).is_ok());
    assert_eq!(backlog::sync_repo(&dir), Ok(false));

    // Picking blocked task fails closed.
    assert!(run(&["pick", "t-second"]).is_err());

    // Picking next selects t-first and preserves [ext] and body verbatim.
    let before = fs::read_to_string(dir.join("plan/tasks/t-first.md")).unwrap_or_default();
    assert!(run(&["pick", "--next"]).is_ok());
    let after = fs::read_to_string(dir.join("plan/tasks/t-first.md")).unwrap_or_default();
    assert!(after.contains("status = \"in_progress\""));
    assert!(after.contains("crates = [\"srx\", \"srx-kernel\"]"));
    assert_eq!(
        before.split_once("## Scope").map(|p| p.1),
        after.split_once("## Scope").map(|p| p.1)
    );

    // Completing t-first unblocks t-second.
    assert!(run(&["set-status", "t-first", "done"]).is_ok());
    assert!(run(&["next"]).is_ok());
    assert!(run(&["pick", "t-second"]).is_ok());
    assert!(backlog::sync_repo(&dir).is_ok());
    assert!(backlog::check_repo(&dir).is_ok());

    // Drift detection catches stale content inside guarded blocks.
    let current_readme = fs::read_to_string(dir.join("plan/README.md")).unwrap_or_default();
    let drifted = current_readme.replace("**Epics:** 1", "**Epics:** 99");
    assert_ne!(current_readme, drifted);
    let _ = fs::write(dir.join("plan/README.md"), &drifted);
    assert!(backlog::check_repo(&dir).is_err());
    assert!(backlog::sync_repo(&dir).is_ok());

    // Missing guarded markers fail closed.
    let _ = fs::write(dir.join("plan/README.md"), "# Stale\n");
    assert!(backlog::sync_repo(&dir).is_err());
    let _ = fs::remove_file(dir.join("plan/README.md"));
    assert!(backlog::sync_repo(&dir).is_ok());

    // Forbidden K-INV-13 [ext] key fails closed.
    let bad_ext = "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a7b\"\nkey = \"t-bad\"\nkind = \"task\"\ntitle = \"Bad ext\"\nstatus = \"todo\"\npriority = \"p1\"\n\n[ext]\nsandbox = \"off\"\n```\n";
    let _ = fs::write(dir.join("plan/tasks/t-bad.md"), bad_ext);
    assert!(backlog::check_repo(&dir).is_err());
    let _ = fs::remove_file(dir.join("plan/tasks/t-bad.md"));

    // Cycle detection fails closed.
    let cyc_a = "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a01\"\nkey = \"t-ca\"\nkind = \"task\"\ntitle = \"Cycle A\"\nstatus = \"todo\"\npriority = \"p1\"\ndepends_on = [\"t-cb\"]\n```\n";
    let cyc_b = "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a02\"\nkey = \"t-cb\"\nkind = \"task\"\ntitle = \"Cycle B\"\nstatus = \"todo\"\npriority = \"p1\"\ndepends_on = [\"t-ca\"]\n```\n";
    let _ = fs::write(dir.join("plan/tasks/t-ca.md"), cyc_a);
    let _ = fs::write(dir.join("plan/tasks/t-cb.md"), cyc_b);
    let err = backlog::check_repo(&dir).err().unwrap_or_default();
    assert!(err.contains("cycle"), "expected cycle error, got: {err}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn release_semver_bumps_and_prepare_dry_run_and_apply() {
    let v_alpha = parse_semver("0.1.0-alpha.1").unwrap_or_else(|e| panic!("parse: {e}"));
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Alpha).map(|v| v.to_string()),
        Ok("0.1.0-alpha.2".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Beta).map(|v| v.to_string()),
        Ok("0.1.0-beta.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Rc).map(|v| v.to_string()),
        Ok("0.1.0-rc.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Graduate).map(|v| v.to_string()),
        Ok("0.1.0".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Minor).map(|v| v.to_string()),
        Ok("0.2.0".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Major).map(|v| v.to_string()),
        Ok("1.0.0".to_owned())
    );

    let v_stable = parse_semver("0.1.0").unwrap_or_else(|e| panic!("parse: {e}"));
    assert!(bump_semver(&v_stable, BumpKind::Graduate).is_err());
    assert_eq!(
        bump_semver(&v_stable, BumpKind::Patch).map(|v| v.to_string()),
        Ok("0.1.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v_stable, BumpKind::Alpha).map(|v| v.to_string()),
        Ok("0.1.1-alpha.1".to_owned())
    );

    let root_toml = "[workspace.package]\nversion = \"0.1.0-alpha.1\"\nedition = \"2024\"\n\n[workspace.dependencies]\nsrx-proto = { path = \"crates/srx-proto\", version = \"0.1.0-alpha.1\" }\nserde = \"1\"\n";
    let updated_root =
        update_root_cargo_toml(root_toml, "0.1.0-alpha.2").unwrap_or_else(|e| panic!("{e}"));
    assert!(updated_root.contains("[workspace.package]\nversion = \"0.1.0-alpha.2\""));
    assert!(
        updated_root
            .contains("srx-proto = { path = \"crates/srx-proto\", version = \"0.1.0-alpha.2\" }")
    );
    assert!(updated_root.contains("serde = \"1\""));

    let standalone = "[package]\nname = \"srx-xtask\"\nversion = \"0.1.0-alpha.1\"\n";
    let updated_standalone =
        update_standalone_cargo_toml(standalone, "0.1.0-alpha.2").unwrap_or_else(|e| panic!("{e}"));
    assert!(updated_standalone.contains("version = \"0.1.0-alpha.2\""));

    let cl = "# Changelog\n\n## [Unreleased]\n\n### Added\n\n* Added backlog.\n\n## [0.0.1] - 2026-12-19\n\n### Added\n\n* Init.\n";
    let cut =
        cut_changelog_release(cl, "0.1.0-alpha.2", "2026-12-20").unwrap_or_else(|e| panic!("{e}"));
    assert!(cut.contains(
        "## [Unreleased]\n\n## [0.1.0-alpha.2] - 2026-12-20\n\n### Added\n\n* Added backlog."
    ));
    assert!(cut.contains("## [0.0.1] - 2026-12-19"));

    // Dry-run mutates zero files; apply updates VERSION, Cargo.toml, and CHANGELOG.md.
    let dir = temp_dir("release");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n");
    let _ = fs::write(dir.join("Cargo.toml"), root_toml);
    let _ = fs::write(dir.join("CHANGELOG.md"), cl);

    let dry: Vec<String> = [
        "prepare",
        "--bump",
        "alpha",
        "--dry-run",
        "--date",
        "2026-12-20",
        "--skip-verify",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert!(srx_xtask::release::run(&dir, &dry).is_ok());
    assert_eq!(
        fs::read_to_string(dir.join("VERSION")).ok().as_deref(),
        Some("0.1.0-alpha.1\n")
    );

    let apply: Vec<String> = [
        "prepare",
        "--bump",
        "alpha",
        "--date",
        "2026-12-20",
        "--skip-verify",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let res = srx_xtask::release::run(&dir, &apply);
    // In temp repo without real crate dirs, cargo metadata fails cleanly after updating VERSION/Cargo.toml/CHANGELOG.md.
    assert!(res.is_err());
    assert_eq!(
        fs::read_to_string(dir.join("VERSION")).ok().as_deref(),
        Some("0.1.0-alpha.2\n")
    );
    assert!(
        fs::read_to_string(dir.join("Cargo.toml"))
            .unwrap_or_default()
            .contains("version = \"0.1.0-alpha.2\"")
    );
    assert!(
        fs::read_to_string(dir.join("CHANGELOG.md"))
            .unwrap_or_default()
            .contains("## [0.1.0-alpha.2] - 2026-12-20")
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pre_ade_001_semver_bumps_and_usable_ade_gate() {
    let v001 = parse_semver("0.0.1").unwrap_or_else(|e| panic!("parse: {e}"));
    assert_eq!(release_phase(&v001), ReleasePhase::PreAde);
    assert_eq!(
        bump_semver(&v001, BumpKind::Patch).map(|v| v.to_string()),
        Ok("0.0.2".to_owned())
    );
    assert_eq!(
        bump_semver(&v001, BumpKind::Alpha).map(|v| v.to_string()),
        Ok("0.1.0-alpha.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v001, BumpKind::Beta).map(|v| v.to_string()),
        Ok("0.1.0-beta.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v001, BumpKind::Rc).map(|v| v.to_string()),
        Ok("0.1.0-rc.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v001, BumpKind::Minor).map(|v| v.to_string()),
        Ok("0.1.0".to_owned())
    );
    assert_eq!(
        bump_semver(&v001, BumpKind::Major).map(|v| v.to_string()),
        Ok("1.0.0".to_owned())
    );
    assert!(bump_semver(&v001, BumpKind::Graduate).is_err());

    let dir = temp_dir("ade-gate");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.0.1\n");
    let members_list: Vec<String> = USABLE_ADE_CORE_CRATES
        .iter()
        .chain(USABLE_ADE_GA_EXTRA_CRATES.iter())
        .map(|c| format!("    \"{c}\","))
        .collect();
    let root_toml = format!(
        "[workspace]\nmembers = [\n{}\n]\n\n[workspace.package]\nversion = \"0.0.1\"\n",
        members_list.join("\n")
    );
    let _ = fs::write(dir.join("Cargo.toml"), root_toml);
    for c in USABLE_ADE_CORE_CRATES
        .iter()
        .chain(USABLE_ADE_GA_EXTRA_CRATES.iter())
    {
        let name = c.trim_start_matches("crates/");
        let _ = fs::create_dir_all(dir.join(c));
        let _ = fs::write(
            dir.join(c).join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion.workspace = true\n"),
        );
    }
    let _ = fs::create_dir_all(dir.join("plan/tasks"));
    let write_task = |key: &str, status: &str| {
        let content = format!(
            "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01940000-0000-7000-8000-000000000001\"\nkey = \"{key}\"\nkind = \"task\"\ntitle = \"Task {key}\"\nstatus = \"{status}\"\npriority = \"p0\"\ndepends_on = []\nlabels = []\n```\n\n# {key}\n"
        );
        let _ = fs::write(dir.join("plan/tasks").join(format!("{key}.md")), content);
    };
    for key in USABLE_ADE_CORE_TASKS {
        let st = if *key == "t-crate-srx-ui" {
            "backlog"
        } else {
            "done"
        };
        write_task(key, st);
    }
    for key in USABLE_ADE_GA_EXTRA_TASKS {
        write_task(key, "backlog");
    }

    let alpha_args: Vec<String> = ["prepare", "--bump", "alpha", "--dry-run"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let alpha_err = srx_xtask::release::run(&dir, &alpha_args)
        .err()
        .unwrap_or_default();
    assert!(
        alpha_err.contains("t-crate-srx-ui"),
        "expected incomplete task error, got: {alpha_err}"
    );

    let patch_args: Vec<String> = ["prepare", "--bump", "patch", "--dry-run"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(srx_xtask::release::run(&dir, &patch_args).is_ok());

    write_task("t-crate-srx-ui", "done");
    let v_alpha1 = parse_semver("0.1.0-alpha.1").unwrap_or_else(|e| panic!("{e}"));
    let v_ga = parse_semver("0.1.0").unwrap_or_else(|e| panic!("{e}"));
    assert!(check_usable_ade_gate(&dir, &v_alpha1).is_ok());
    assert!(check_usable_ade_gate(&dir, &v_ga).is_err());

    for key in USABLE_ADE_GA_EXTRA_TASKS {
        write_task(key, "done");
    }
    assert!(check_usable_ade_gate(&dir, &v_ga).is_ok());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn version_check_catches_workspace_and_lockfile_drift() {
    let dir = temp_dir("ver-drift");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.0.1\n");
    let _ = fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/srx-a\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n\n[workspace.dependencies]\nsrx-a = { path = \"crates/srx-a\", version = \"0.2.0\" }\n",
    );
    let _ = fs::create_dir_all(dir.join("crates/srx-a"));
    let _ = fs::write(
        dir.join("crates/srx-a/Cargo.toml"),
        "[package]\nname = \"srx-a\"\nversion.workspace = true\n",
    );
    let _ = fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"srx-a\"\nversion = \"0.3.0\"\n",
    );
    let _ = fs::create_dir_all(dir.join("crates/srx-tool"));
    let _ = fs::write(
        dir.join("crates/srx-tool/Cargo.toml"),
        "[package]\nname = \"srx-tool\"\nversion = \"0.4.0\"\n",
    );
    let _ = fs::write(
        dir.join("crates/srx-tool/Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"srx-tool\"\nversion = \"0.5.0\"\n",
    );
    let _ = fs::create_dir_all(dir.join("plan/tasks"));
    let _ = fs::write(
        dir.join("plan/README.md"),
        "# Plan\n\n* **Version:** `0.1.0-alpha.1`\n",
    );
    let _ = fs::create_dir_all(dir.join("app/apple"));
    let _ = fs::write(
        dir.join("app/apple/Info.plist"),
        "<dict>\n\t<key>CFBundleShortVersionString</key>\n\t<string>0.6.0</string>\n</dict>\n",
    );
    let _ = fs::write(
        dir.join("app/apple/NSEInfo.plist"),
        "<dict>\n\t<key>CFBundleShortVersionString</key>\n\t<string>0.6.1</string>\n</dict>\n",
    );
    let _ = fs::create_dir_all(dir.join("app/android/app"));
    let _ = fs::write(
        dir.join("app/android/app/build.gradle.kts"),
        "android {\n    defaultConfig {\n        versionName = \"0.6.2\"\n    }\n}\n",
    );
    let _ = fs::create_dir_all(dir.join("shulni/crates/srx-sn/wave1/lint"));
    let _ = fs::write(
        dir.join("shulni/crates/srx-sn/wave1/lint/runtime.c"),
        "#ifndef SRX_LINT_VERSION\n#define SRX_LINT_VERSION \"0.7.0\"\n#endif\n",
    );

    let errs = check_version_consistency(&dir).unwrap_or_else(|e| panic!("{e}"));
    let joined = errs.join("\n");
    for expected in [
        "[workspace.package] version '0.1.0'",
        "local crate version '0.2.0'",
        "Cargo.lock package 'srx-a' version '0.3.0'",
        "crates/srx-tool/Cargo.toml version '0.4.0'",
        "crates/srx-tool/Cargo.lock package 'srx-tool' version '0.5.0'",
        "plan/README.md header Version",
        "app/apple/Info.plist CFBundleShortVersionString '0.6.0'",
        "app/apple/NSEInfo.plist CFBundleShortVersionString '0.6.1'",
        "app/android/app/build.gradle.kts versionName '0.6.2'",
        "SRX_LINT_VERSION '0.7.0'",
    ] {
        assert!(
            joined.contains(expected),
            "missing '{expected}' in:\n{joined}"
        );
    }

    assert_eq!(
        update_plist_short_version(
            "<dict>\n\t<key>CFBundleShortVersionString</key>\n\t<string>0.6.0</string>\n</dict>\n",
            "0.0.1"
        )
        .as_deref(),
        Ok("<dict>\n\t<key>CFBundleShortVersionString</key>\n\t<string>0.0.1</string>\n</dict>\n")
    );
    assert_eq!(
        update_gradle_version_name("        versionName = \"0.6.2\"\n", "0.0.1").as_deref(),
        Ok("        versionName = \"0.0.1\"\n")
    );
    assert_eq!(
        update_c_version_macro(
            "#define SRX_LINT_VERSION \"0.7.0\"\n",
            "SRX_LINT_VERSION",
            "0.0.1"
        )
        .as_deref(),
        Ok("#define SRX_LINT_VERSION \"0.0.1\"\n")
    );

    let _ = fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n");
    let errs2 = check_version_consistency(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        errs2.iter().any(|e| e.contains("requires a usable ADE")),
        "expected usable ADE gate failure, got: {errs2:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn version_check_uses_shulni_submodule_version_when_present() {
    let dir = temp_dir("ver-shulni-submod");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n");
    let _ = fs::create_dir_all(dir.join("shulni/crates/srx-sn/wave1/lint"));
    let _ = fs::write(dir.join("shulni/VERSION"), "0.0.1\n");
    let lint_c = dir.join("shulni/crates/srx-sn/wave1/lint/runtime.c");

    let _ = fs::write(
        &lint_c,
        "#ifndef SRX_LINT_VERSION\n#define SRX_LINT_VERSION \"0.0.1\"\n#endif\n",
    );
    let ok_errs = check_version_consistency(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        !ok_errs.iter().any(|e| e.contains("SRX_LINT_VERSION")),
        "expected no SRX_LINT_VERSION error when matching shulni/VERSION, got: {ok_errs:?}"
    );

    let _ = fs::write(
        &lint_c,
        "#ifndef SRX_LINT_VERSION\n#define SRX_LINT_VERSION \"0.7.0\"\n#endif\n",
    );
    let bad_errs = check_version_consistency(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        bad_errs
            .iter()
            .any(|e| e.contains("SRX_LINT_VERSION '0.7.0' does not match shulni/VERSION '0.0.1'")),
        "expected SRX_LINT_VERSION mismatch against shulni/VERSION, got: {bad_errs:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_version_conversions_and_deb_arch_rpm_builders_work() {
    use srx_xtask::dispatch::command_exists;
    use srx_xtask::package::deb;

    assert_eq!(deb::semver_to_deb_version("0.1.0-alpha.2"), "0.1.0~alpha.2");
    assert_eq!(deb::semver_to_deb_version("1.2.3"), "1.2.3");
    assert_eq!(
        deb::semver_to_rpm_version_release("0.1.0-alpha.2"),
        ("0.1.0".to_owned(), "0.1.alpha.2".to_owned())
    );
    assert_eq!(
        deb::semver_to_rpm_version_release("1.2.3"),
        ("1.2.3".to_owned(), "1".to_owned())
    );
    assert_eq!(deb::semver_to_arch_pkgver("0.1.0-alpha.2"), "0.1.0_alpha.2");
    assert_eq!(deb::semver_to_msi_version("0.1.0-alpha.2"), "0.1.0.2");
    assert_eq!(deb::semver_to_msi_version("0.1.0-beta.1"), "0.1.0.101");
    assert_eq!(deb::semver_to_msi_version("0.1.0-rc.3"), "0.1.0.203");
    assert_eq!(deb::semver_to_msi_version("0.1.0"), "0.1.0.0");

    let spec = deb::render_rpm_spec("0.1.0-alpha.2", "x86_64", &["srx", "srxd"]);
    assert!(spec.contains("Version: 0.1.0"));
    assert!(spec.contains("Release: 0.1.alpha.2"));
    assert!(spec.contains("/usr/bin/srx"));
    assert!(spec.contains("/usr/bin/srxd"));

    let dir = temp_dir("deb-arch");
    let stage = dir.join("stage");
    let usr_bin = stage.join("usr/bin");
    let usr_doc = stage.join("usr/share/doc/sharbh");
    if let Err(e) = fs::create_dir_all(&usr_bin) {
        panic!("mkdir usr/bin: {e}");
    }
    if let Err(e) = fs::create_dir_all(&usr_doc) {
        panic!("mkdir usr/share/doc/sharbh: {e}");
    }
    let _ = fs::write(usr_bin.join("srx"), b"#!/bin/sh\n");
    let _ = fs::write(usr_doc.join("LICENSE"), b"MIT\n");

    let out_deb = dir.join("sharbh-v0.1.0-alpha.2-amd64.deb");
    deb::build_deb(&stage, &out_deb, "0.1.0-alpha.2", "amd64")
        .unwrap_or_else(|e| panic!("build_deb failed: {e}"));
    let deb_bytes = fs::read(&out_deb).unwrap_or_else(|e| panic!("read deb: {e}"));
    assert!(deb_bytes.starts_with(b"!<arch>\n"));
    let deb_lossy = String::from_utf8_lossy(&deb_bytes);
    assert!(deb_lossy.contains("debian-binary"));
    assert!(deb_lossy.contains("control.tar.gz"));
    assert!(deb_lossy.contains("data.tar.gz"));

    if command_exists("zstd") {
        let out_arch = dir.join("sharbh-v0.1.0-alpha.2-x86_64.pkg.tar.zst");
        deb::build_arch_pkg(&stage, &out_arch, "0.1.0-alpha.2", "x86_64")
            .unwrap_or_else(|e| panic!("build_arch_pkg failed: {e}"));
        let arch_bytes = fs::read(&out_arch).unwrap_or_else(|e| panic!("read arch pkg: {e}"));
        // Zstandard frame magic bytes: 28 B5 2F FD
        assert!(arch_bytes.len() > 4);
        assert_eq!(&arch_bytes[..4], &[0x28, 0xB5, 0x2F, 0xFD]);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn manifests_assemble_generates_all_ecosystems_and_sha256sums() {
    use srx_xtask::package::manifests;

    let version = "0.1.0-alpha.2";
    let dir = temp_dir("manifests");
    let expected_archives = [
        format!("sharbh-cli-v{version}-aarch64-apple-darwin.tar.gz"),
        format!("sharbh-cli-v{version}-x86_64-apple-darwin.tar.gz"),
        format!("sharbh-cli-v{version}-x86_64-unknown-linux-gnu.tar.gz"),
        format!("sharbh-cli-v{version}-aarch64-unknown-linux-gnu.tar.gz"),
        format!("sharbh-cli-v{version}-x86_64-pc-windows-msvc.zip"),
        format!("sharbh-cli-v{version}-aarch64-pc-windows-msvc.zip"),
        format!("sharbh-v{version}-macos-universal.dmg"),
    ];
    for name in &expected_archives {
        let _ = fs::write(dir.join(name), format!("payload-{name}"));
    }

    // Without .msi files, WinGet emits portable zip fallback with real uppercase hashes.
    manifests::assemble_dir(version, &dir, false)
        .unwrap_or_else(|e| panic!("assemble zip mode failed: {e}"));

    let brew = fs::read_to_string(dir.join("sharbh.rb")).unwrap_or_default();
    assert!(!brew.contains("<SHA256_PENDING>"));
    assert!(brew.contains("  on_macos do\n"));
    assert!(brew.contains("    on_arm do\n"));
    assert!(brew.contains("aarch64-apple-darwin.tar.gz"));
    assert!(brew.contains("x86_64-unknown-linux-gnu.tar.gz"));
    assert!(brew.contains("bin.install \"bin/srx\""));
    assert!(brew.contains("(libexec/\"sharbh\").install Dir[\"libexec/sharbh/*\"]"));
    assert!(brew.contains("assert_predicate libexec/\"sharbh/srxd\", :executable?"));

    let alpha_brew =
        fs::read_to_string(dir.join("manifests/homebrew/sharbh-alpha.rb")).unwrap_or_default();
    assert!(alpha_brew.contains("class SharbhAlpha < Formula"));
    assert!(alpha_brew.contains("bin.install \"bin/srx\""));

    let cask = fs::read_to_string(dir.join("sharbh-cask.rb")).unwrap_or_default();
    let cask_nested =
        fs::read_to_string(dir.join("manifests/homebrew/Casks/sharbh.rb")).unwrap_or_default();
    assert_eq!(cask, cask_nested);
    assert!(!cask.contains("<SHA256_PENDING>"));
    assert!(cask.contains("cask \"sharbh\""));
    assert!(cask.contains("Sharbh.app"));
    assert!(cask.contains("github.com/SharbhDev/sharbh/"));
    assert!(cask.contains("caveats <<~EOS"));
    assert!(!cask.contains("binary \"#{appdir}/Sharbh.app/Contents/MacOS/srx\""));
    assert!(!cask.contains("binary \"#{appdir}/Sharbh.app/Contents/MacOS/srxd\""));

    let alpha_cask = fs::read_to_string(dir.join("manifests/homebrew/Casks/sharbh-alpha.rb"))
        .unwrap_or_default();
    assert!(alpha_cask.contains("cask \"sharbh-alpha\""));
    let alpha_scoop =
        fs::read_to_string(dir.join("manifests/scoop/sharbh-alpha.json")).unwrap_or_default();
    assert!(alpha_scoop.contains("\"version\": \"0.1.0-alpha.2\""));

    let channel_json = fs::read_to_string(dir.join("channel-alpha.json")).unwrap_or_default();
    assert!(channel_json.contains("\"channel\": \"alpha\""));
    assert!(channel_json.contains("\"kind\":\"cli-archive\""));
    assert!(channel_json.contains("\"target\":\"aarch64-apple-darwin\""));
    assert!(!channel_json.contains("\"filename\":\"channel-alpha.json\""));

    let scoop = fs::read_to_string(dir.join("sharbh.json")).unwrap_or_default();
    assert!(!scoop.contains("<SHA256_PENDING>"));
    assert!(scoop.contains("\"arm64\""));
    assert!(scoop.contains("\"autoupdate\""));

    let winget_zip = fs::read_to_string(dir.join("dev.sharbh.srx.yaml")).unwrap_or_default();
    assert!(!winget_zip.contains("<SHA256_PENDING>"));
    assert!(winget_zip.contains("  - Architecture: x64\n    InstallerType: zip\n"));
    assert!(winget_zip.contains("NestedInstallerType: portable"));
    assert!(winget_zip.contains("ManifestVersion: 1.6.0"));

    let pkgbuild = fs::read_to_string(dir.join("manifests/aur/PKGBUILD")).unwrap_or_default();
    assert!(!pkgbuild.contains("<SHA256_PENDING>"));
    assert!(pkgbuild.contains("pkgname=sharbh-bin"));
    assert!(pkgbuild.contains("pkgver=0.1.0_alpha.2"));
    assert!(pkgbuild.contains("install -Dm755 \"$srcdir/bin/srx\" \"$pkgdir/usr/bin/srx\""));
    assert!(pkgbuild.contains("$pkgdir/usr/libexec/sharbh/$bin"));

    let srcinfo = fs::read_to_string(dir.join("manifests/aur/.SRCINFO")).unwrap_or_default();
    assert!(srcinfo.contains("pkgbase = sharbh-bin"));
    assert!(!srcinfo.contains("<SHA256_PENDING>"));

    let nuspec =
        fs::read_to_string(dir.join("manifests/chocolatey/sharbh.nuspec")).unwrap_or_default();
    assert!(nuspec.contains("<id>sharbh</id>"));
    let choco_ps1 =
        fs::read_to_string(dir.join("manifests/chocolatey/tools/chocolateyinstall.ps1"))
            .unwrap_or_default();
    assert!(!choco_ps1.contains("<SHA256_PENDING>"));
    assert!(choco_ps1.contains("Install-ChocolateyZipPackage"));

    let nix = fs::read_to_string(dir.join("manifests/nix/sharbh.nix")).unwrap_or_default();
    assert!(!nix.contains("<SHA256_PENDING>"));
    assert!(nix.contains("stdenvNoCC.mkDerivation"));
    assert!(nix.contains("install -m755 bin/srx $out/bin/srx"));
    assert!(nix.contains("install -m755 libexec/sharbh/* $out/libexec/sharbh/"));
    let flake = fs::read_to_string(dir.join("manifests/nix/flake.nix")).unwrap_or_default();
    assert!(flake.contains("callPackage ./sharbh.nix"));

    let rel_yaml = fs::read_to_string(dir.join("release-manifest.yaml")).unwrap_or_default();
    assert!(rel_yaml.contains("schema_version: 1"));
    assert!(rel_yaml.contains("sharbh-cli-v0.1.0-alpha.2-aarch64-apple-darwin.tar.gz"));

    let sums = fs::read_to_string(dir.join("SHA256SUMS")).unwrap_or_default();
    assert!(sums.contains("sharbh.rb"));
    assert!(sums.contains("sharbh-cask.rb"));
    assert!(sums.contains("release-manifest.yaml"));

    // With .msi files present, WinGet switches to InstallerType: wix with real hashes.
    let _ = fs::write(
        dir.join(format!("sharbh-v{version}-x86_64-pc-windows-msvc.msi")),
        b"msi-x64",
    );
    let _ = fs::write(
        dir.join(format!("sharbh-v{version}-aarch64-pc-windows-msvc.msi")),
        b"msi-arm64",
    );
    manifests::assemble_dir(version, &dir, false)
        .unwrap_or_else(|e| panic!("assemble msi mode failed: {e}"));
    let winget_msi = fs::read_to_string(dir.join("dev.sharbh.srx.yaml")).unwrap_or_default();
    assert!(winget_msi.contains("InstallerType: wix"));
    assert!(!winget_msi.contains("<SHA256_PENDING>"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn release_dist_assemble_and_notes_work() {
    let dir = temp_dir("release-dist");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.1.0-alpha.2\n");
    let _ = fs::write(
        dir.join("CHANGELOG.md"),
        "# Changelog\n\n## [Unreleased]\n\n## [0.1.0-alpha.2] - 2026-12-20\n\n### Added\n\n* Added release pipeline.\n\n## [0.1.0-alpha.1] - 2026-12-19\n\n* Init.\n",
    );

    let notes = srx_xtask::release::extract_changelog_notes(
        &fs::read_to_string(dir.join("CHANGELOG.md")).unwrap_or_default(),
        "0.1.0-alpha.2",
    );
    assert!(notes.contains("Added release pipeline."));
    assert!(!notes.contains("Init."));

    let dist_dry: Vec<String> = ["dist", "--dry-run"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(srx_xtask::release::run(&dir, &dist_dry).is_ok());

    let asm_dry: Vec<String> = ["assemble", "--dry-run"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(srx_xtask::release::run(&dir, &asm_dry).is_ok());

    let notes_args: Vec<String> = ["notes"].into_iter().map(str::to_owned).collect();
    assert!(srx_xtask::release::run(&dir, &notes_args).is_ok());

    let doctor_args: Vec<String> = ["doctor"].into_iter().map(str::to_owned).collect();
    assert!(srx_xtask::release::run(&dir, &doctor_args).is_ok());

    let pub_dry: Vec<String> = ["publish", "--dry-run", "--draft"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(srx_xtask::release::run(&dir, &pub_dry).is_ok());

    let multi_args: Vec<String> = [
        "--triple",
        "x86_64-unknown-linux-gnu",
        "--triple",
        "aarch64-unknown-linux-gnu",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let parsed = parse_opts(&dir, "0.1.0-alpha.2", &multi_args)
        .unwrap_or_else(|e| panic!("parse_opts multi triple failed: {e}"));
    assert_eq!(
        parsed.triples,
        vec![
            "x86_64-unknown-linux-gnu".to_owned(),
            "aarch64-unknown-linux-gnu".to_owned()
        ]
    );

    let bundle_dir = dir.join("bundle");
    if let Err(e) = fs::create_dir_all(&bundle_dir) {
        panic!("mkdir bundle: {e}");
    }
    let _ = fs::write(
        bundle_dir.join("sharbh-cli-v0.1.0-alpha.2-aarch64-apple-darwin.tar.gz"),
        b"archive",
    );
    srx_xtask::package::manifests::stage_release_bundle("0.1.0-alpha.2", &bundle_dir)
        .unwrap_or_else(|e| panic!("stage_release_bundle failed: {e}"));
    assert!(
        bundle_dir
            .join("sharbh-manifests-v0.1.0-alpha.2.tar.gz")
            .is_file()
    );
    assert!(bundle_dir.join("PKGBUILD").is_file());
    assert!(bundle_dir.join(".SRCINFO").is_file());
    assert!(bundle_dir.join("sharbh.nuspec").is_file());
    assert!(bundle_dir.join("sharbh.nix").is_file());
    assert!(bundle_dir.join("flake.nix").is_file());
    let sums = fs::read_to_string(bundle_dir.join("SHA256SUMS")).unwrap_or_default();
    assert!(sums.contains("sharbh-manifests-v0.1.0-alpha.2.tar.gz"));
    assert!(sums.contains("PKGBUILD"));
    assert!(sums.contains("release-v0.1.0-alpha.2.json"));

    let rel_json_nested = bundle_dir.join("releases/v0.1.0-alpha.2.json");
    let rel_json_top = bundle_dir.join("release-v0.1.0-alpha.2.json");
    assert!(rel_json_nested.is_file());
    assert!(rel_json_top.is_file());
    let json_text = fs::read_to_string(&rel_json_top).unwrap_or_default();
    assert!(json_text.contains("\"schema_version\": 1"));
    assert!(json_text.contains("\"os\":\"macOS\""));
    assert!(json_text.contains("\"arch\":\"aarch64\""));
    assert!(json_text.contains("sharbh-cli-v0.1.0-alpha.2-aarch64-apple-darwin.tar.gz"));
    assert!(
        !json_text.contains("\"filename\":\"release-v0.1.0-alpha.2.json\""),
        "manifest JSON must not list itself as an artifact"
    );

    // Round-trip SSHSIG signing & verification with an ephemeral Ed25519 key.
    let key_path = dir.join("ephemeral_ed25519");
    let keygen = std::process::Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(&key_path)
        .status()
        .unwrap_or_else(|e| panic!("ssh-keygen failed: {e}"));
    assert!(keygen.success());

    let pub_key = fs::read_to_string(dir.join("ephemeral_ed25519.pub"))
        .unwrap_or_default()
        .trim()
        .to_owned();
    let signers_path = dir.join("allowed_signers");
    let _ = fs::write(
        &signers_path,
        format!("sarvex@sharbh namespaces=\"file\" {pub_key}\n"),
    );

    let sign_status = std::process::Command::new("ssh-keygen")
        .args(["-Y", "sign", "-f"])
        .arg(&key_path)
        .args(["-n", "file"])
        .arg(bundle_dir.join("SHA256SUMS"))
        .status()
        .unwrap_or_else(|e| panic!("ssh-keygen sign failed: {e}"));
    assert!(sign_status.success());

    srx_xtask::package::verify_sha256sums_sig(&bundle_dir, &signers_path, "sarvex@sharbh")
        .unwrap_or_else(|e| panic!("expected valid signature: {e}"));

    // Tampering with SHA256SUMS must fail verification.
    let _ = fs::write(bundle_dir.join("SHA256SUMS"), format!("{sums}\ntampered\n"));
    assert!(
        srx_xtask::package::verify_sha256sums_sig(&bundle_dir, &signers_path, "sarvex@sharbh")
            .is_err(),
        "tampered SHA256SUMS must fail verification"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn enriched_path_env_contains_valid_entries() {
    let dirs = srx_xtask::dispatch::toolchain_search_dirs();
    for dir in &dirs {
        assert!(dir.is_dir(), "expected dir to exist: {}", dir.display());
    }
    let path_env = srx_xtask::dispatch::enriched_path_env();
    let entries: Vec<PathBuf> = std::env::split_paths(&path_env).collect();
    assert!(!entries.is_empty());
    let cargo_bin = srx_xtask::dispatch::resolved_cargo_program();
    assert!(!cargo_bin.as_os_str().is_empty());
}

#[test]
fn validate_rejects_benches_scripts_cleanroom_assets_and_unsafe_drift() {
    let dir = temp_dir("validate-gates");
    seed_valid_repo(&dir);
    let _ = fs::create_dir_all(dir.join("benches"));
    let _ = fs::create_dir_all(dir.join("crates/srx-demo"));
    let _ = fs::create_dir_all(dir.join("crates/srx-mobile"));
    let _ = fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.92.0\"\nlicense = \"Apache-2.0\"\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\n",
    );
    let _ = fs::create_dir_all(dir.join(".github"));
    let _ = fs::write(
        dir.join(".github/CODEOWNERS"),
        "/LICENSE @sarvex\n/NOTICE @sarvex\n/DCO @sarvex\n/TRADEMARKS.md @sarvex\n/REUSE.toml @sarvex\n/SECURITY.md @sarvex\n/GOVERNANCE.md @sarvex\n/.srx/allowed_signers @sarvex\n/.github/workflows/ @sarvex\n/vendor/ @sarvex\n**/build.rs @sarvex\n* @sarvex\n",
    );
    let _ = fs::write(
        dir.join("crates/srx-demo/Cargo.toml"),
        "[package]\nname = \"srx-demo\"\nlicense.workspace = true\n[lints]\nworkspace = true\n",
    );
    let _ = fs::write(
        dir.join("crates/srx-mobile/Cargo.toml"),
        "[package]\nname = \"srx-mobile\"\nlicense.workspace = true\n[lints.rust]\nunsafe_code = \"deny\"\n",
    );
    assert!(validate::run(&dir).is_ok());

    // Evicted rival directory `zed/` is no longer skipped; allowed `SharbhDev` submodules are.
    let _ = fs::create_dir_all(dir.join("zed/assets/fonts"));
    let _ = fs::write(dir.join("zed/assets/fonts/Lilex-Regular.ttf"), b"font");
    assert!(validate::run(&dir).is_err());
    let _ = fs::remove_dir_all(dir.join("zed"));

    let _ = fs::create_dir_all(dir.join("shulni/assets"));
    let _ = fs::write(dir.join("shulni/assets/sample.pdf"), b"%PDF-1.4");
    let _ = fs::create_dir_all(dir.join("vendor-sub"));
    let _ = fs::write(
        dir.join("vendor-sub/.git"),
        b"gitdir: ../.git/modules/vendor-sub\n",
    );
    let _ = fs::write(dir.join("vendor-sub/spec.pdf"), b"%PDF-1.4");
    assert!(validate::run(&dir).is_ok());
    let _ = fs::remove_dir_all(dir.join("shulni"));
    let _ = fs::remove_dir_all(dir.join("vendor-sub"));

    let _ = fs::write(dir.join("benches/run.sh"), "#!/bin/sh\n");
    assert!(validate::run(&dir).is_err());
    let _ = fs::remove_file(dir.join("benches/run.sh"));

    let _ = fs::write(dir.join("paper.pdf"), b"%PDF-1.4");
    assert!(validate::run(&dir).is_err());
    let _ = fs::remove_file(dir.join("paper.pdf"));

    let _ = fs::write(dir.join("font.ttf"), b"font");
    assert!(validate::run(&dir).is_err());
    let _ = fs::remove_file(dir.join("font.ttf"));

    let _ = fs::write(dir.join("font.woff2"), b"font");
    assert!(validate::run(&dir).is_err());
    let _ = fs::remove_file(dir.join("font.woff2"));

    let _ = fs::write(
        dir.join("crates/srx-demo/Cargo.toml"),
        "[package]\nname = \"srx-demo\"\n[lints.rust]\nunsafe_code = \"allow\"\n",
    );
    assert!(validate::run(&dir).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn gui_dependency_wall_checks_exact_crate_tokens() {
    let clean = "srx-kit v0.1.0-alpha.2\nsrx-proto v0.1.0-alpha.2\nsrx-icons v0.1.0-alpha.2\nsrx-ui v0.1.0-alpha.2\n";
    assert!(srx_xtask::gui::check_dependency_tree_text("srx-ui", clean).is_ok());

    for bad in ["tokio", "wry", "gtk4-sys", "srxd", "gpui"] {
        let sample = format!("srx-ui v0.1.0-alpha.2\n{bad} v1.0.0\n");
        let err = match srx_xtask::gui::check_dependency_tree_text("srx-ui", &sample) {
            Ok(()) => panic!("forbidden crate {bad} must fail"),
            Err(msg) => msg,
        };
        assert!(err.contains(bad), "expected {bad} in error: {err}");
    }
}

#[test]
fn gui_tier0_deny_bans_and_clock_hygiene_helpers_catch_drift() {
    let mut full_deny = String::new();
    for name in srx_xtask::gui::REQUIRED_DENY_BANS {
        full_deny.push_str(&format!("{{ crate = \"{name}\", reason = \"test\" }},\n"));
    }
    assert!(srx_xtask::gui::check_deny_toml_bans(&full_deny).is_ok());

    let missing_gtk = full_deny.replace("crate = \"gtk4-sys\"", "crate = \"other\"");
    let err = match srx_xtask::gui::check_deny_toml_bans(&missing_gtk) {
        Ok(()) => panic!("missing gtk4-sys ban must fail"),
        Err(msg) => msg,
    };
    assert!(
        err.contains("gtk4-sys"),
        "expected gtk4-sys in error: {err}"
    );

    let dir = temp_dir("gui-clock-hygiene");
    let _ = fs::create_dir_all(&dir);
    let rs_path = dir.join("clock.rs");
    let _ = fs::write(&rs_path, "pub fn tick(ms: u64) -> u64 { ms }\n");
    assert!(srx_xtask::gui::check_kit_clock_hygiene(&dir).is_ok());

    let _ = fs::write(
        &rs_path,
        "pub fn bad() { let _ = std::time::Instant::now(); }\n",
    );
    let err = match srx_xtask::gui::check_kit_clock_hygiene(&dir) {
        Ok(()) => panic!("Instant::now must fail"),
        Err(msg) => msg,
    };
    assert!(
        err.contains("Instant::now"),
        "expected Instant::now in error: {err}"
    );

    let _ = fs::write(
        &rs_path,
        "pub fn bad() { let _ = std::time::SystemTime::now(); }\n",
    );
    let err = match srx_xtask::gui::check_kit_clock_hygiene(&dir) {
        Ok(()) => panic!("SystemTime::now must fail"),
        Err(msg) => msg,
    };
    assert!(
        err.contains("SystemTime::now"),
        "expected SystemTime::now in error: {err}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn gui_gpui_native_wall_and_web_storage_hygiene_catch_drift() {
    let clean_gpui = "srx-ui v0.1.0-alpha.2\ngpui v0.3.0\ngpui_platform v0.3.0\n";
    assert!(
        srx_xtask::gui::check_dependency_tree_against(
            "srx-ui[gpui-native]",
            clean_gpui,
            srx_xtask::gui::FORBIDDEN_GPUI_NATIVE_CRATES,
        )
        .is_ok()
    );

    for bad in ["cbindgen", "option-ext"] {
        let sample = format!("srx-ui v0.1.0-alpha.2\ngpui v0.3.0\n{bad} v1.0.0\n");
        let err = match srx_xtask::gui::check_dependency_tree_against(
            "srx-ui[gpui-native]",
            &sample,
            srx_xtask::gui::FORBIDDEN_GPUI_NATIVE_CRATES,
        ) {
            Ok(()) => panic!("forbidden gpui-native crate {bad} must fail"),
            Err(msg) => msg,
        };
        assert!(err.contains(bad), "expected {bad} in error: {err}");
    }

    let dir = temp_dir("web-storage-hygiene");
    let _ = fs::create_dir_all(&dir);
    let rs_path = dir.join("ui.rs");
    let _ = fs::write(&rs_path, "pub fn render() -> &'static str { \"ok\" }\n");
    assert!(srx_xtask::gui::check_web_storage_hygiene(&dir).is_ok());

    for token in srx_xtask::gui::FORBIDDEN_WEB_STORAGE_TOKENS {
        let _ = fs::write(&rs_path, format!("pub const BAD: &str = \"{token}\";\n"));
        let err = match srx_xtask::gui::check_web_storage_hygiene(&dir) {
            Ok(()) => panic!("forbidden web storage token {token} must fail"),
            Err(msg) => msg,
        };
        assert!(err.contains(token), "expected {token} in error: {err}");
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn working_code_gate_blocks_minor_major_and_allows_prerelease() {
    use srx_xtask::release::{
        check_milestone_backlog_ready, parse_semver, requires_working_code_gate,
    };

    for raw in ["0.0.1", "0.1.0-alpha.2", "0.1.0-beta.1", "0.1.0-rc.1"] {
        let v = parse_semver(raw).unwrap_or_else(|e| panic!("parse {raw}: {e}"));
        assert!(
            !requires_working_code_gate(&v),
            "expected prerelease/patch0 {raw} to bypass working-code gate"
        );
    }
    for raw in ["0.1.0", "0.2.0", "1.0.0", "2.3.4"] {
        let v = parse_semver(raw).unwrap_or_else(|e| panic!("parse {raw}: {e}"));
        assert!(
            requires_working_code_gate(&v),
            "expected stable minor/major {raw} to require working-code gate"
        );
    }

    let dir = temp_dir("working-code-gate");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.0.1\n");
    let _ = fs::create_dir_all(dir.join("plan/tasks"));

    // Pre-ADE 0.0.1 passes readiness; 0.1.0-alpha.1 fails closed without usable-ADE crates/tasks.
    let pre_ade_args: Vec<String> = ["readiness", "--version", "0.0.1", "--skip-tests"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    srx_xtask::release::run(&dir, &pre_ade_args)
        .unwrap_or_else(|e| panic!("expected pre-ADE 0.0.1 readiness to pass: {e}"));

    let alpha_args: Vec<String> = ["readiness", "--version", "0.1.0-alpha.1", "--skip-tests"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(
        srx_xtask::release::run(&dir, &alpha_args).is_err(),
        "expected 0.1.0-alpha.1 readiness to fail closed when usable-ADE crates/tasks are missing"
    );

    // Seed usable-ADE core crates and completed required tasks.
    let members_list: Vec<String> = USABLE_ADE_CORE_CRATES
        .iter()
        .chain(USABLE_ADE_GA_EXTRA_CRATES.iter())
        .map(|c| format!("    \"{c}\","))
        .collect();
    let root_toml = format!(
        "[workspace]\nmembers = [\n{}\n]\n\n[workspace.package]\nversion = \"0.0.1\"\n",
        members_list.join("\n")
    );
    let _ = fs::write(dir.join("Cargo.toml"), root_toml);
    for c in USABLE_ADE_CORE_CRATES
        .iter()
        .chain(USABLE_ADE_GA_EXTRA_CRATES.iter())
    {
        let name = c.trim_start_matches("crates/");
        let _ = fs::create_dir_all(dir.join(c));
        let _ = fs::write(
            dir.join(c).join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion.workspace = true\n"),
        );
    }
    for key in USABLE_ADE_CORE_TASKS
        .iter()
        .chain(USABLE_ADE_GA_EXTRA_TASKS.iter())
    {
        let content = format!(
            "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01940000-0000-7000-8000-000000000001\"\nkey = \"{key}\"\nkind = \"task\"\ntitle = \"Task {key}\"\nstatus = \"done\"\npriority = \"p0\"\ndepends_on = []\nlabels = []\n```\n\n# {key}\n"
        );
        let _ = fs::write(dir.join("plan/tasks").join(format!("{key}.md")), content);
    }

    let task_path = dir.join("plan/tasks/t-demo-gate.md");
    let make_task = |status: &str| {
        format!(
            "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01a293eb-ad3a-70be-9a6b-acb97f4ccc99\"\nkey = \"t-demo-gate\"\nkind = \"task\"\ntitle = \"Demo gate task\"\nstatus = \"{status}\"\npriority = \"p1\"\ndepends_on = []\nlabels = [\"gate\"]\n\n[ext]\nmilestone = \"v0.1.0-beta.1\"\n```\n\n# Demo gate task\n"
        )
    };
    let _ = fs::write(&task_path, make_task("backlog"));

    let target = parse_semver("0.1.0").unwrap_or_else(|e| panic!("parse 0.1.0: {e}"));
    let err = match check_milestone_backlog_ready(&dir, &target) {
        Ok(()) => panic!("expected open backlog task to block 0.1.0"),
        Err(msg) => msg,
    };
    assert!(
        err.contains("t-demo-gate"),
        "expected blocking task key in error: {err}"
    );

    let prep_args: Vec<String> = ["prepare", "--bump", "minor", "--date", "2026-12-21"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(srx_xtask::release::run(&dir, &prep_args).is_err());
    let ver_after = fs::read_to_string(dir.join("VERSION")).unwrap_or_default();
    assert_eq!(
        ver_after.trim(),
        "0.0.1",
        "VERSION must remain unchanged when working-code gate fails"
    );

    let _ = fs::write(&task_path, make_task("done"));
    check_milestone_backlog_ready(&dir, &target)
        .unwrap_or_else(|e| panic!("expected done task to pass gate: {e}"));

    let ready_args: Vec<String> = ["readiness", "--version", "0.1.0", "--skip-tests"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    srx_xtask::release::run(&dir, &ready_args)
        .unwrap_or_else(|e| panic!("expected readiness --skip-tests to pass: {e}"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pure_rust_rpm_builder_produces_valid_lead_headers_and_cpio() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let dir = temp_dir("pure-rust-rpm");
    let stage = dir.join("stage");
    let bin_dir = stage.join("usr/bin");
    let doc_dir = stage.join("usr/share/doc/sharbh");
    let _ = fs::create_dir_all(&bin_dir);
    let _ = fs::create_dir_all(&doc_dir);
    let _ = fs::write(bin_dir.join("srx"), b"fake-srx-binary");
    let _ = fs::write(doc_dir.join("LICENSE"), b"Apache-2.0 License\n");
    // Deterministic 512 KB pseudo-random payload so compressed output exceeds 64 KB pipe buffer.
    let mut state: u32 = 0x1234_5678;
    let mut large = vec![0u8; 512 * 1024];
    for byte in &mut large {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        *byte = (state >> 24) as u8;
    }
    let _ = fs::write(bin_dir.join("srx-large"), &large);

    let out_x64 = dir.join("sharbh-v0.1.0-alpha.2-x86_64.rpm");
    srx_xtask::package::rpm::build_rpm_pure_rust(&stage, &out_x64, "0.1.0-alpha.2", "x86_64")
        .unwrap_or_else(|e| panic!("build_rpm_pure_rust x86_64 failed: {e}"));

    let bytes = fs::read(&out_x64).unwrap_or_else(|e| panic!("read rpm: {e}"));
    assert!(bytes.len() > 96 + 16 + 16);
    assert_eq!(&bytes[0..4], &[0xED, 0xAB, 0xEE, 0xDB]);
    assert_eq!(bytes[4], 3);
    assert_eq!(bytes[5], 0);
    assert_eq!(u16::from_be_bytes([bytes[8], bytes[9]]), 1); // x86_64
    assert_eq!(u16::from_be_bytes([bytes[76], bytes[77]]), 1); // Linux
    assert_eq!(u16::from_be_bytes([bytes[78], bytes[79]]), 5); // RPMSIGTYPE_HEADERSIG

    let hdr_magic = [0x8E, 0xAD, 0xE8, 0x01, 0x00, 0x00, 0x00, 0x00];
    assert_eq!(&bytes[96..104], &hdr_magic);

    let sig_nindex = u32::from_be_bytes([bytes[104], bytes[105], bytes[106], bytes[107]]) as usize;
    let sig_hsize = u32::from_be_bytes([bytes[108], bytes[109], bytes[110], bytes[111]]) as usize;
    let sig_raw_len = 16 + sig_nindex * 16 + sig_hsize;
    let sig_padded_len = sig_raw_len.div_ceil(8) * 8;
    let main_off = 96 + sig_padded_len;
    assert_eq!(&bytes[main_off..main_off + 8], &hdr_magic);

    let main_nindex = u32::from_be_bytes([
        bytes[main_off + 8],
        bytes[main_off + 9],
        bytes[main_off + 10],
        bytes[main_off + 11],
    ]) as usize;
    let main_hsize = u32::from_be_bytes([
        bytes[main_off + 12],
        bytes[main_off + 13],
        bytes[main_off + 14],
        bytes[main_off + 15],
    ]) as usize;
    let payload_off = main_off + 16 + main_nindex * 16 + main_hsize;
    assert_eq!(
        &bytes[payload_off..payload_off + 3],
        &[0x1F, 0x8B, 0x08],
        "expected gzip payload immediately after main RPM header"
    );

    let mut child = Command::new("gzip")
        .args(["-dc"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn gzip -dc: {e}"));
    let Some(mut stdin) = child.stdin.take() else {
        panic!("missing gzip stdin");
    };
    let payload_slice = &bytes[payload_off..];
    let (write_res, output_res) = std::thread::scope(|s| {
        let writer = s.spawn(move || {
            let res = stdin.write_all(payload_slice);
            drop(stdin);
            res
        });
        let output_res = child.wait_with_output();
        let write_res = match writer.join() {
            Ok(res) => res,
            Err(_) => panic!("gzip -dc writer thread panicked"),
        };
        (write_res, output_res)
    });
    let output = output_res.unwrap_or_else(|e| panic!("wait gzip -dc: {e}"));
    assert!(output.status.success(), "gzip -dc failed");
    write_res.unwrap_or_else(|e| panic!("write gzip stdin: {e}"));
    assert!(output.stdout.starts_with(b"070701"));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("./usr/bin/srx"));
    assert!(text.contains("./usr/bin/srx-large"));
    assert!(text.contains("./usr/share/doc/sharbh/LICENSE"));
    assert!(text.contains("TRAILER!!!"));

    let out_arm = dir.join("sharbh-v0.1.0-alpha.2-aarch64.rpm");
    srx_xtask::package::rpm::build_rpm_pure_rust(&stage, &out_arm, "0.1.0-alpha.2", "aarch64")
        .unwrap_or_else(|e| panic!("build_rpm_pure_rust aarch64 failed: {e}"));
    let arm_bytes = fs::read(&out_arm).unwrap_or_else(|e| panic!("read arm rpm: {e}"));
    assert_eq!(u16::from_be_bytes([arm_bytes[8], arm_bytes[9]]), 19); // aarch64

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn gui_linked_libs_audit_allows_system_libs_and_rejects_forbidden() {
    let macos_clean = "target/debug/srx-ui:\n\t/usr/lib/libSystem.B.dylib (compatibility version 1.0.0)\n\t/usr/lib/libiconv.2.dylib (compatibility version 7.0.0)\n";
    assert!(srx_xtask::gui::check_linked_libs_text("srx-ui", macos_clean).is_ok());

    let linux_clean = "\tlinux-vdso.so.1 (0x00007fff)\n\tlibgcc_s.so.1 => /lib/x86_64-linux-gnu/libgcc_s.so.1\n\tlibc.so.6 => /lib/x86_64-linux-gnu/libc.so.6\n";
    assert!(srx_xtask::gui::check_linked_libs_text("srx-ui", linux_clean).is_ok());

    for (bad, prefix) in [
        ("libgtk-4.so.1", "libgtk"),
        ("libwebkit2gtk-4.1.so", "libwebkit"),
        ("libssl.3.dylib", "libssl"),
        ("libcrypto.3.dylib", "libcrypto"),
        ("libfltk.so", "libfltk"),
        ("libmupdf.so", "libmupdf"),
    ] {
        let sample = format!("\t/usr/lib/{bad} => /usr/lib/{bad}\n");
        let err = match srx_xtask::gui::check_linked_libs_text("srx-ui", &sample) {
            Ok(()) => panic!("forbidden dynamic lib {bad} must fail"),
            Err(msg) => msg,
        };
        assert!(
            err.contains(prefix),
            "expected {prefix} in error for {bad}: {err}"
        );
    }

    let missing = match srx_xtask::gui::run(Path::new("."), &["linked-libs".to_owned()]) {
        Ok(()) => panic!("linked-libs without binary arg must fail"),
        Err(msg) => msg,
    };
    assert!(
        missing.contains("Missing binary path"),
        "expected missing binary message: {missing}"
    );
}

#[test]
fn gui_tui_wall_allows_ratatui_and_rejects_forbidden_crates() {
    let clean_tui = "srx-tui v0.0.1\nratatui v0.30.2\ncrossterm v0.29.0\n";
    assert!(
        srx_xtask::gui::check_dependency_tree_against(
            "srx-tui",
            clean_tui,
            srx_xtask::gui::FORBIDDEN_TUI_CRATES,
        )
        .is_ok()
    );

    for bad in ["gpui", "wry", "tokio", "rusqlite", "openssl-sys"] {
        let sample = format!("srx-tui v0.0.1\nratatui v0.30.2\n{bad} v1.0.0\n");
        let err = match srx_xtask::gui::check_dependency_tree_against(
            "srx-tui",
            &sample,
            srx_xtask::gui::FORBIDDEN_TUI_CRATES,
        ) {
            Ok(()) => panic!("forbidden tui crate {bad} must fail"),
            Err(msg) => msg,
        };
        assert!(err.contains(bad), "expected {bad} in error: {err}");
    }
}

#[test]
fn milestone_backlog_gate_scopes_prerelease_and_native_packaging() {
    use srx_xtask::package::{CargoBuilder, should_build_gpui_native};
    use srx_xtask::release::{check_milestone_backlog_ready, parse_semver};

    assert!(should_build_gpui_native(CargoBuilder::Native, true));
    assert!(!should_build_gpui_native(CargoBuilder::Native, false));
    assert!(!should_build_gpui_native(CargoBuilder::Xwin, true));
    assert!(!should_build_gpui_native(
        CargoBuilder::Zigbuild {
            glibc_floor: "2.35",
        },
        true
    ));

    let dir = temp_dir("milestone-prerelease-scope");
    seed_valid_repo(&dir);
    let _ = fs::create_dir_all(dir.join("plan/tasks"));
    let write_task = |key: &str, id: &str, status: &str, milestone: &str| {
        let content = format!(
            "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"{id}\"\nkey = \"{key}\"\nkind = \"task\"\ntitle = \"{key}\"\nstatus = \"{status}\"\npriority = \"p1\"\ndepends_on = []\nlabels = [\"gate\"]\n\n[ext]\nmilestone = \"{milestone}\"\n```\n\n# {key}\n"
        );
        let _ = fs::write(dir.join("plan/tasks").join(format!("{key}.md")), content);
    };
    write_task(
        "t-ui",
        "01a293eb-ad3a-70be-9a6b-acb97f4ccc01",
        "done",
        "v0.1.0-alpha.1",
    );
    write_task(
        "t-mobile",
        "01a293eb-ad3a-70be-9a6b-acb97f4ccc02",
        "backlog",
        "v0.1.0-rc.1",
    );
    write_task(
        "t-verify",
        "01a293eb-ad3a-70be-9a6b-acb97f4ccc03",
        "backlog",
        "v0.1.0",
    );

    let alpha = parse_semver("0.1.0-alpha.1").unwrap_or_else(|e| panic!("parse alpha: {e}"));
    let rc = parse_semver("0.1.0-rc.1").unwrap_or_else(|e| panic!("parse rc: {e}"));
    let ga = parse_semver("0.1.0").unwrap_or_else(|e| panic!("parse ga: {e}"));

    assert!(check_milestone_backlog_ready(&dir, &alpha).is_ok());
    let rc_err = match check_milestone_backlog_ready(&dir, &rc) {
        Ok(()) => panic!("expected rc to block on t-mobile"),
        Err(msg) => msg,
    };
    assert!(rc_err.contains("t-mobile"));
    assert!(!rc_err.contains("t-verify"));

    let ga_err = match check_milestone_backlog_ready(&dir, &ga) {
        Ok(()) => panic!("expected ga to block on t-mobile and t-verify"),
        Err(msg) => msg,
    };
    assert!(ga_err.contains("t-mobile"));
    assert!(ga_err.contains("t-verify"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn release_assemble_bundle_stages_tarball_and_top_level_manifests() {
    let dir = temp_dir("release-assemble-bundle");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.0.1\n");

    let out_dir = dir.join("dist/v0.0.1");
    if let Err(e) = fs::create_dir_all(&out_dir) {
        panic!("mkdir out_dir: {e}");
    }
    let _ = fs::write(
        out_dir.join("sharbh-cli-v0.0.1-aarch64-apple-darwin.tar.gz"),
        b"archive-arm64",
    );

    let out_str = out_dir.to_string_lossy().into_owned();
    let args: Vec<String> = ["assemble", "--out", out_str.as_str(), "--bundle"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    srx_xtask::release::run(&dir, &args)
        .unwrap_or_else(|e| panic!("release assemble --bundle failed: {e}"));

    for rel in [
        "sharbh-manifests-v0.0.1.tar.gz",
        "PKGBUILD",
        ".SRCINFO",
        "sharbh.nuspec",
        "sharbh.nix",
        "flake.nix",
        "release-v0.0.1.json",
        "SHA256SUMS",
    ] {
        assert!(out_dir.join(rel).is_file(), "missing expected {rel}");
    }
    let sums = fs::read_to_string(out_dir.join("SHA256SUMS")).unwrap_or_default();
    assert!(sums.contains("sharbh-manifests-v0.0.1.tar.gz"));
    assert!(sums.contains("PKGBUILD"));
    assert!(sums.contains("release-v0.0.1.json"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bench_hooks_json_and_cli_validation() {
    use srx_xtask::bench::{
        BenchHooksReport, derive_interop_status, format_hooks_json, parse_json, run,
    };

    assert_eq!(
        derive_interop_status("detected", "detected", "detected"),
        "Measured"
    );
    assert_eq!(
        derive_interop_status("detected", "not_installed_interop", "detected"),
        "Blocked_MissingPrereq"
    );

    let report = BenchHooksReport {
        hello_tax_tokens: 42,
        hello_tax_limit: 1_000,
        cold_start_ms: 18,
        verify_self_test: "pass".to_owned(),
        interop_ademark: "not_installed_interop",
        interop_ade_bench: "not_installed_interop",
        interop_adebench: "detected",
        interop_status: derive_interop_status(
            "not_installed_interop",
            "not_installed_interop",
            "detected",
        ),
        passed: true,
    };
    let json = format_hooks_json(&report);
    assert!(parse_json(&json).is_ok(), "invalid JSON: {json}");
    assert!(json.contains("\"schema\":\"sharbh.bench-hooks/v1\""));
    assert!(json.contains("\"bucket\":\"Deterministic\""));
    assert!(json.contains("\"hello_tax_tokens\":42"));
    assert!(json.contains("\"hello_tax_limit\":1000"));
    assert!(json.contains("\"verify_self_test\":\"pass\""));
    assert!(json.contains("\"interop_status\":\"Blocked_MissingPrereq\""));
    assert!(json.contains("\"passed\":true"));

    let dir = temp_dir("bench-hooks-cli");
    seed_valid_repo(&dir);
    assert!(run(&dir, &["--help".to_owned()]).is_ok());
    assert!(run(&dir, &["unknown-sub".to_owned()]).is_err());
    assert!(run(&dir, &["hooks".to_owned(), "--bogus".to_owned()]).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bench_hooks_out_and_release_assemble_receipt() {
    use srx_xtask::bench::{
        BenchHooksOpts, BenchHooksReport, parse_hooks_args, parse_json, run_bench_hooks_in,
        write_hooks_receipt,
    };
    use srx_xtask::release::{self, verify_release_dir};

    assert_eq!(
        parse_hooks_args(&[]),
        Ok(BenchHooksOpts {
            as_json: false,
            skip_build: false,
            bin_dir: None,
            out_path: None,
            require_interop: false,
        })
    );
    assert_eq!(
        parse_hooks_args(&[
            "--json".to_owned(),
            "--skip-build".to_owned(),
            "--bin-dir".to_owned(),
            "target/dist".to_owned(),
            "--out".to_owned(),
            "/tmp/a.json".to_owned(),
            "--require-interop".to_owned(),
        ]),
        Ok(BenchHooksOpts {
            as_json: true,
            skip_build: true,
            bin_dir: Some(PathBuf::from("target/dist")),
            out_path: Some(PathBuf::from("/tmp/a.json")),
            require_interop: true,
        })
    );
    assert_eq!(
        parse_hooks_args(&[
            "--bin-dir=target/release".to_owned(),
            "--out=/tmp/b.json".to_owned(),
        ]),
        Ok(BenchHooksOpts {
            as_json: false,
            skip_build: false,
            bin_dir: Some(PathBuf::from("target/release")),
            out_path: Some(PathBuf::from("/tmp/b.json")),
            require_interop: false,
        })
    );
    assert!(parse_hooks_args(&["--bin-dir".to_owned()]).is_err());
    assert!(parse_hooks_args(&["--bin-dir=".to_owned()]).is_err());
    assert!(parse_hooks_args(&["--out".to_owned()]).is_err());
    assert!(parse_hooks_args(&["--out=".to_owned()]).is_err());
    assert!(parse_hooks_args(&["--unknown".to_owned()]).is_err());

    let dir = temp_dir("bench-hooks-assemble");
    seed_valid_repo(&dir);
    assert!(run_bench_hooks_in(&dir, false, Some(Path::new("target/dist"))).is_err());
    let receipt_path = dir.join("tmp-receipt/bench-hooks.json");
    let report = BenchHooksReport {
        hello_tax_tokens: 42,
        hello_tax_limit: 1_000,
        cold_start_ms: 18,
        verify_self_test: "pass".to_owned(),
        interop_ademark: "not_installed_interop",
        interop_ade_bench: "not_installed_interop",
        interop_adebench: "detected",
        interop_status: "Blocked_MissingPrereq",
        passed: true,
    };
    assert!(write_hooks_receipt(&receipt_path, &report).is_ok());
    let written = fs::read_to_string(&receipt_path).unwrap_or_else(|e| panic!("read receipt: {e}"));
    assert!(written.ends_with('\n'));
    assert!(written.contains("\"schema\":\"sharbh.bench-hooks/v1\""));
    assert!(parse_json(&written).is_ok());

    #[cfg(unix)]
    {
        let sym_target = dir.join("sym-receipt.json");
        std::os::unix::fs::symlink(&receipt_path, &sym_target)
            .unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(write_hooks_receipt(&sym_target, &report).is_err());
    }

    let out_dir = dir.join("dist/v0.0.1");
    let assemble_res = release::run(
        &dir,
        &[
            "assemble".to_owned(),
            "--out".to_owned(),
            out_dir.to_string_lossy().into_owned(),
            "--bench-receipt".to_owned(),
            receipt_path.to_string_lossy().into_owned(),
        ],
    );
    assert!(assemble_res.is_ok(), "assemble failed: {assemble_res:?}");

    let staged = out_dir.join("bench-hooks-v0.0.1.json");
    assert!(staged.is_file());
    let yaml = fs::read_to_string(out_dir.join("release-manifest.yaml"))
        .unwrap_or_else(|e| panic!("read release-manifest.yaml: {e}"));
    assert!(yaml.contains("name: \"bench-hooks-v0.0.1.json\""));
    assert!(yaml.contains("kind: \"bench-receipt\""));
    let sums = fs::read_to_string(out_dir.join("SHA256SUMS"))
        .unwrap_or_else(|e| panic!("read SHA256SUMS: {e}"));
    assert!(sums.contains("bench-hooks-v0.0.1.json"));
    let rel_json = fs::read_to_string(out_dir.join("release-v0.0.1.json"))
        .unwrap_or_else(|e| panic!("read release-v0.0.1.json: {e}"));
    assert!(!rel_json.contains("bench-hooks-v0.0.1.json"));
    assert!(verify_release_dir(&out_dir, false, None).is_ok());

    let bad_passed = dir.join("bad-passed.json");
    let mut failed_report = report.clone();
    failed_report.passed = false;
    assert!(write_hooks_receipt(&bad_passed, &failed_report).is_ok());
    assert!(
        release::run(
            &dir,
            &[
                "assemble".to_owned(),
                "--out".to_owned(),
                dir.join("dist-bad-1").to_string_lossy().into_owned(),
                "--bench-receipt".to_owned(),
                bad_passed.to_string_lossy().into_owned(),
            ],
        )
        .is_err()
    );

    let bad_schema = dir.join("bad-schema.json");
    fs::write(&bad_schema, r#"{"schema":"other/v1","passed":true}"#)
        .unwrap_or_else(|e| panic!("write bad_schema: {e}"));
    assert!(
        release::run(
            &dir,
            &[
                "assemble".to_owned(),
                "--out".to_owned(),
                dir.join("dist-bad-2").to_string_lossy().into_owned(),
                "--bench-receipt".to_owned(),
                bad_schema.to_string_lossy().into_owned(),
            ],
        )
        .is_err()
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn release_verify_validates_checksums_magic_bytes_and_catches_tampering() {
    use srx_xtask::package::manifests;
    use srx_xtask::release::verify_release_dir;

    let version = "0.0.1";
    let dir = temp_dir("release-verify");
    let out = dir.join("dist/v0.0.1");
    if let Err(e) = fs::create_dir_all(&out) {
        panic!("mkdir out: {e}");
    }

    let _ = fs::write(
        out.join(format!("sharbh-cli-v{version}-aarch64-apple-darwin.tar.gz")),
        [0x1F, 0x8B, 0x08, 0x00, 0x01, 0x02],
    );
    let _ = fs::write(
        out.join(format!("sharbh-v{version}-amd64.deb")),
        b"!<arch>\ndebian-binary",
    );
    let _ = fs::write(
        out.join(format!("sharbh-v{version}-x86_64.rpm")),
        [0xED, 0xAB, 0xEE, 0xDB, 0x03, 0x00],
    );
    let _ = fs::write(
        out.join(format!("sharbh-v{version}-x86_64-pc-windows-msvc.zip")),
        b"PK\x03\x04zipdata",
    );
    let _ = fs::write(
        out.join(format!(
            "sharbh-v{version}-x86_64-unknown-linux-gnu.tar.zst"
        )),
        [0x28, 0xB5, 0x2F, 0xFD, 0x00],
    );

    manifests::assemble_dir(version, &out, false)
        .unwrap_or_else(|e| panic!("assemble failed: {e}"));

    // Valid artifacts and SHA256SUMS pass non-strict verification.
    let count = verify_release_dir(&out, false, None)
        .unwrap_or_else(|e| panic!("expected valid release dir to pass: {e}"));
    assert!(count >= 5);

    // Incomplete target set leaves <SHA256_PENDING> in manifests, which --strict-all rejects.
    let strict_err = match verify_release_dir(&out, true, None) {
        Ok(_) => panic!("expected strict_all to fail on <SHA256_PENDING>"),
        Err(msg) => msg,
    };
    assert!(strict_err.contains("<SHA256_PENDING>"));

    // Tampering with an artifact fails SHA256SUMS verification.
    let deb_path = out.join(format!("sharbh-v{version}-amd64.deb"));
    let _ = fs::write(&deb_path, b"!<arch>\ntampered");
    let tamper_err = match verify_release_dir(&out, false, None) {
        Ok(_) => panic!("expected checksum mismatch on tampered .deb"),
        Err(msg) => msg,
    };
    assert!(tamper_err.contains("Checksum mismatch"));

    // Bad RPM magic bytes fail even when SHA256SUMS matches.
    let _ = fs::write(
        out.join(format!("sharbh-v{version}-x86_64.rpm")),
        b"not-an-rpm",
    );
    manifests::assemble_dir(version, &out, false)
        .unwrap_or_else(|e| panic!("re-assemble failed: {e}"));
    let magic_err = match verify_release_dir(&out, false, None) {
        Ok(_) => panic!("expected magic byte check to reject bad .rpm"),
        Err(msg) => msg,
    };
    assert!(magic_err.contains("Invalid format magic bytes"));

    // Passing only one of --signers / --principal must fail cleanly.
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.0.1\n");
    let bad_args: Vec<String> = ["verify", "--signers", "allowed_signers"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(srx_xtask::release::run(&dir, &bad_args).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn release_bundle_stamps_published_at_and_verifies_sshsig_end_to_end() {
    use srx_xtask::package::manifests;

    let version = "0.0.1";
    let dir = temp_dir("release-sshsig-handoff");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), format!("{version}\n"));

    let out = dir.join(format!("dist/v{version}"));
    if let Err(e) = fs::create_dir_all(&out) {
        panic!("mkdir out: {e}");
    }
    let _ = fs::write(
        out.join(format!("sharbh-cli-v{version}-aarch64-apple-darwin.tar.gz")),
        [0x1F, 0x8B, 0x08, 0x00, 0x01, 0x02],
    );

    manifests::stage_release_bundle_with_published_at(version, &out, Some("2026-12-21"))
        .unwrap_or_else(|e| panic!("stage_release_bundle_with_published_at failed: {e}"));

    let json_text = fs::read_to_string(out.join(format!("release-v{version}.json")))
        .unwrap_or_else(|e| panic!("read release json: {e}"));
    assert!(
        json_text.contains("\"published_at\": \"2026-12-21\""),
        "expected stamped published_at, got: {json_text}"
    );
    assert!(!json_text.contains("\"unreleased\""));

    let key_path = dir.join("ephemeral_ed25519");
    let keygen = std::process::Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(&key_path)
        .status()
        .unwrap_or_else(|e| panic!("ssh-keygen failed: {e}"));
    assert!(keygen.success());

    let pub_key = fs::read_to_string(dir.join("ephemeral_ed25519.pub"))
        .unwrap_or_default()
        .trim()
        .to_owned();
    let signers_path = dir.join("allowed_signers");
    let _ = fs::write(
        &signers_path,
        format!("sarvex@sharbh namespaces=\"file,git\" {pub_key}\n"),
    );

    let sign_status = std::process::Command::new("ssh-keygen")
        .args(["-Y", "sign", "-f"])
        .arg(&key_path)
        .args(["-n", "file"])
        .arg(out.join("SHA256SUMS"))
        .status()
        .unwrap_or_else(|e| panic!("ssh-keygen sign failed: {e}"));
    assert!(sign_status.success());

    let out_str = out.to_string_lossy().into_owned();
    let signers_str = signers_path.to_string_lossy().into_owned();
    let verify_args: Vec<String> = [
        "verify",
        "--out",
        out_str.as_str(),
        "--signers",
        signers_str.as_str(),
        "--principal",
        "sarvex@sharbh",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    srx_xtask::release::run(&dir, &verify_args)
        .unwrap_or_else(|e| panic!("release verify with SSHSIG failed: {e}"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ga_readiness_requires_zero_open_deferred_rows() {
    use srx_xtask::release::{check_deferred_zero_open_for_ga, open_deferred_ids, parse_semver};

    let md = "\
# Deferred\n\
\n\
```markdown\n\
| `DEF-999` | `specs/fake.md` | | Inside fence must be ignored. |\n\
```\n\
\n\
| ID | Spec Ref | Enforced By | Rationale |\n\
| :--- | :--- | :--- | :--- |\n\
| `DEF-001` | `specs/proto.md` | `tests/proto.rs` | Closed. |\n\
| `DEF-004` | `specs/verify.md` | | Open. |\n";
    assert_eq!(open_deferred_ids(md), vec!["DEF-004".to_owned()]);

    let dir = temp_dir("ga-deferred-zero-open");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("DEFERRED.md"), md);

    let rc = parse_semver("0.1.0-rc.1").unwrap_or_else(|e| panic!("parse rc: {e}"));
    let ga = parse_semver("0.1.0").unwrap_or_else(|e| panic!("parse ga: {e}"));
    assert!(check_deferred_zero_open_for_ga(&dir, &rc).is_ok());

    let ga_err = match check_deferred_zero_open_for_ga(&dir, &ga) {
        Ok(()) => panic!("expected GA readiness to fail when DEF-004 is open"),
        Err(msg) => msg,
    };
    assert!(ga_err.contains("DEF-004"));

    let closed_md = "| ID | Spec Ref | Enforced By | Rationale |\n| :--- | :--- | :--- | :--- |\n| `DEF-004` | `specs/verify.md` | `tests/cedar_smt.rs` | Closed. |\n";
    let _ = fs::write(dir.join("DEFERRED.md"), closed_md);
    assert!(check_deferred_zero_open_for_ga(&dir, &ga).is_ok());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn about_toml_audit_and_release_attest_dry_run() {
    use srx_xtask::attest::{audit_about_toml, run_attest};

    let dir = temp_dir("about-toml");
    let _ = fs::write(dir.join("VERSION"), "0.0.1\n");
    let _ = fs::write(
        dir.join("about.toml"),
        "accepted = [\n  \"MIT\",\n  \"Apache-2.0\",\n]\n",
    );
    let accepted = audit_about_toml(&dir).unwrap_or_else(|e| panic!("audit clean about.toml: {e}"));
    assert_eq!(accepted, vec!["MIT".to_owned(), "Apache-2.0".to_owned()]);
    assert!(run_attest(&dir, &["--dry-run".to_owned()]).is_ok());
    assert!(run_attest(&dir, &["--dry-run".to_owned(), "--pqc".to_owned()]).is_ok());

    let _ = fs::write(
        dir.join("about.toml"),
        "accepted = [\"MIT\", \"GPL-3.0-only\"]\n",
    );
    assert!(audit_about_toml(&dir).is_err());

    let _ = fs::write(dir.join("about.toml"), "accepted = [\"BSL-1.1\"]\n");
    assert!(audit_about_toml(&dir).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn desktop_wix_manifest_stages_all_14_sidecar_fonts_and_manifest() {
    use srx_xtask::package::DESKTOP_SIDECAR_FONT_FILES;

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("resolve repo root"));
    let wxs = fs::read_to_string(repo_root.join("scripts/sharbh.wxs"))
        .unwrap_or_else(|e| panic!("read scripts/sharbh.wxs: {e}"));

    assert!(wxs.contains("ComponentGroup Id=\"SharbhFontFiles\""));
    assert!(wxs.contains("ComponentGroupRef Id=\"SharbhFontFiles\""));
    assert!(wxs.contains("fonts\\MANIFEST.toml"));
    assert_eq!(DESKTOP_SIDECAR_FONT_FILES.len(), 14);
    for file in DESKTOP_SIDECAR_FONT_FILES {
        assert!(
            wxs.contains(&format!("fonts\\{file}")),
            "scripts/sharbh.wxs missing sidecar font {file}"
        );
    }
}

#[test]
fn package_fonts_tarball_manifests_and_release_verify_end_to_end() {
    use srx_xtask::package::{DESKTOP_SIDECAR_FONT_FILES, fonts, manifests};
    use srx_xtask::release::verify_release_dir;
    use srx_xtask::sha256::sha256_file;

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("resolve repo root"));

    let dir = temp_dir("fonts-release");
    let out_dir = dir.join("dist/v0.0.1");

    // Dry-run succeeds without writing archives.
    fonts::package_fonts(&repo_root, "0.0.1", &out_dir, true)
        .unwrap_or_else(|e| panic!("fonts dry-run failed: {e}"));
    assert!(!out_dir.join("sharbh-fonts-v0.0.1.tar.gz").exists());

    // Real archive build packages all 14 Apache-2.0 TTFs, MANIFEST.toml, specimen.html, LICENSE, NOTICE.
    fonts::package_fonts(&repo_root, "0.0.1", &out_dir, false)
        .unwrap_or_else(|e| panic!("fonts package failed: {e}"));
    let tar_path = out_dir.join("sharbh-fonts-v0.0.1.tar.gz");
    assert!(tar_path.is_file(), "missing sharbh-fonts-v0.0.1.tar.gz");
    let header = fs::read(&tar_path).unwrap_or_else(|e| panic!("read tarball: {e}"));
    assert!(header.len() > 2 && header[0] == 0x1F && header[1] == 0x8B);

    let tar_list_out = std::process::Command::new("tar")
        .args(["-tzf"])
        .arg(&tar_path)
        .output()
        .unwrap_or_else(|e| panic!("tar -tzf failed: {e}"));
    assert!(tar_list_out.status.success());
    let listing = String::from_utf8_lossy(&tar_list_out.stdout);
    assert!(
        !listing
            .lines()
            .any(|line| line.starts_with("._") || line.contains("/._")),
        "tarball must not contain AppleDouble ._ entries:\n{listing}"
    );
    for file in DESKTOP_SIDECAR_FONT_FILES {
        assert!(listing.contains(file), "tarball missing {file}");
    }
    for meta in [
        "MANIFEST.toml",
        "specimen.html",
        "LICENSE",
        "NOTICE",
        "README.md",
    ] {
        assert!(listing.contains(meta), "tarball missing {meta}");
    }

    manifests::stage_release_bundle_with_published_at("0.0.1", &out_dir, Some("2026-12-22"))
        .unwrap_or_else(|e| panic!("stage_release_bundle_with_published_at failed: {e}"));

    let tar_sha = sha256_file(&tar_path).unwrap_or_else(|e| panic!("sha256 tarball: {e}"));
    let sums = fs::read_to_string(out_dir.join("SHA256SUMS")).unwrap_or_default();
    assert!(sums.contains(&format!("{tar_sha}  sharbh-fonts-v0.0.1.tar.gz")));

    let rel_yaml = fs::read_to_string(out_dir.join("release-manifest.yaml")).unwrap_or_default();
    assert!(rel_yaml.contains("sharbh-fonts-v0.0.1.tar.gz"));
    assert!(rel_yaml.contains("kind: \"fonts-archive\""));
    assert!(rel_yaml.contains("target: \"all\""));
    assert!(rel_yaml.contains("manifests/homebrew/Casks/font-sharbh-nerd-font.rb"));

    for json_rel in ["release-v0.0.1.json", "releases/v0.0.1.json"] {
        let json_text = fs::read_to_string(out_dir.join(json_rel)).unwrap_or_default();
        assert!(json_text.contains("\"filename\":\"sharbh-fonts-v0.0.1.tar.gz\""));
        assert!(json_text.contains("\"os\":\"All OS\""));
        assert!(json_text.contains("\"arch\":\"noarch\""));
        assert!(json_text.contains(
            "https://github.com/SharbhDev/sharbh/releases/download/v0.0.1/sharbh-fonts-v0.0.1.tar.gz"
        ));
    }

    let font_cask =
        fs::read_to_string(out_dir.join("manifests/homebrew/Casks/font-sharbh-nerd-font.rb"))
            .unwrap_or_else(|e| panic!("read Homebrew font cask: {e}"));
    assert!(!font_cask.contains("<SHA256_PENDING>"));
    assert!(font_cask.contains(&tar_sha));
    assert!(font_cask.contains("sharbh-fonts-v0.0.1.tar.gz"));
    for file in DESKTOP_SIDECAR_FONT_FILES {
        assert!(
            font_cask.contains(&format!("font \"{file}\"")),
            "Homebrew font cask missing {file}"
        );
    }

    let verified = verify_release_dir(&out_dir, false, None)
        .unwrap_or_else(|e| panic!("verify_release_dir failed: {e}"));
    assert!(
        verified >= 5,
        "expected >= 5 verified entries, got {verified}"
    );

    // --skip-fonts is accepted by parse_opts and release dist --dry-run.
    let parsed = parse_opts(&dir, "0.0.1", &["--skip-fonts".to_owned()])
        .unwrap_or_else(|e| panic!("parse_opts --skip-fonts: {e}"));
    assert!(parsed.skip_fonts);

    let temp_repo = dir.join("repo");
    seed_valid_repo(&temp_repo);
    let dist_skip: Vec<String> = ["dist", "--dry-run", "--skip-fonts"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(srx_xtask::release::run(&temp_repo, &dist_skip).is_ok());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn desktop_wix_manifest_stages_all_v01_desktop_bins() {
    use srx_xtask::package::{DESKTOP_SIDECAR_FONT_FILES, V01_DESKTOP_BINS};

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("resolve repo root"));
    let wxs = fs::read_to_string(repo_root.join("scripts/sharbh.wxs"))
        .unwrap_or_else(|e| panic!("read scripts/sharbh.wxs: {e}"));

    for bin in V01_DESKTOP_BINS {
        let needle = format!("$(var.SourceDir)\\{bin}.exe");
        assert!(
            wxs.contains(&needle),
            "scripts/sharbh.wxs missing desktop binary {bin}.exe"
        );
    }
    assert!(
        wxs.contains("Environment Id=\"SharbhPathEnv\""),
        "scripts/sharbh.wxs missing SharbhPathEnv"
    );
    assert!(
        wxs.contains("Name=\"PATH\""),
        "scripts/sharbh.wxs missing PATH environment registration"
    );
    assert!(
        wxs.contains("Shortcut Id=\"SharbhStartMenuShortcut\""),
        "scripts/sharbh.wxs missing Start Menu shortcut"
    );
    assert!(
        wxs.contains("ComponentGroupRef Id=\"SharbhShortcuts\""),
        "scripts/sharbh.wxs missing SharbhShortcuts feature ref"
    );
    assert!(
        !wxs.contains("Guid=\"*\""),
        "scripts/sharbh.wxs must not use Guid=\"*\""
    );
    for dir_id in ["FONTSFOLDER", "INSTALLFOLDER", "ProgramsFolder"] {
        assert!(
            wxs.contains(&format!("Directory=\"{dir_id}\" On=\"uninstall\"")),
            "scripts/sharbh.wxs missing RemoveFolder for {dir_id}"
        );
    }
    assert!(
        wxs.contains("RemoveFolder Id=\"RemoveAppMenuFolder\" On=\"uninstall\""),
        "scripts/sharbh.wxs missing RemoveFolder RemoveAppMenuFolder"
    );
    let mut guids = std::collections::BTreeSet::new();
    let mut current_comp: Option<String> = None;
    let mut current_has_hkcu_keypath = false;
    let mut comp_count = 0usize;
    for line in wxs.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("<File ") {
            assert!(
                !trimmed.contains("KeyPath=\"yes\""),
                "File element must not be KeyPath in perUser MSI: {trimmed}"
            );
        }
        if trimmed.starts_with("<Component ") {
            let guid = trimmed
                .split("Guid=\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("");
            assert!(
                guid.len() == 36 && guid.chars().all(|c| c.is_ascii_hexdigit() || c == '-'),
                "scripts/sharbh.wxs component has invalid GUID '{guid}': {trimmed}"
            );
            assert!(
                guids.insert(guid.to_owned()),
                "scripts/sharbh.wxs has duplicate GUID '{guid}'"
            );
            current_comp = Some(trimmed.to_owned());
            current_has_hkcu_keypath = false;
            comp_count += 1;
        } else if trimmed.starts_with("<RegistryValue ")
            && trimmed.contains("Root=\"HKCU\"")
            && trimmed.contains("KeyPath=\"yes\"")
        {
            current_has_hkcu_keypath = true;
        } else if trimmed == "</Component>" {
            let label = current_comp.take().unwrap_or_default();
            assert!(
                current_has_hkcu_keypath,
                "scripts/sharbh.wxs component missing HKCU RegistryValue KeyPath: {label}"
            );
        }
    }
    assert!(
        comp_count >= 36,
        "expected >= 36 components in scripts/sharbh.wxs, got {comp_count}"
    );

    // Synthetic desktop repo missing one desktop binary must fail validate::run.
    let dir = temp_dir("wxs-desktop-missing-bin");
    seed_valid_repo(&dir);
    let ui_dir = dir.join("crates/srx-ui");
    fs::create_dir_all(&ui_dir).unwrap_or_else(|e| panic!("create srx-ui dir: {e}"));
    fs::write(ui_dir.join("Cargo.toml"), "[package]\nname = \"srx-ui\"\n")
        .unwrap_or_else(|e| panic!("write srx-ui Cargo.toml: {e}"));

    let mut incomplete_wxs = String::from("<Wix>\n");
    for bin in V01_DESKTOP_BINS {
        if *bin == "srx-webview" {
            continue;
        }
        incomplete_wxs.push_str(&format!("$(var.SourceDir)\\{bin}.exe\n"));
    }
    for font in DESKTOP_SIDECAR_FONT_FILES {
        incomplete_wxs.push_str(&format!("$(var.SourceDir)\\fonts\\{font}\n"));
    }
    incomplete_wxs.push_str("</Wix>\n");
    fs::write(dir.join("scripts/sharbh.wxs"), incomplete_wxs)
        .unwrap_or_else(|e| panic!("write incomplete sharbh.wxs: {e}"));

    let err = srx_xtask::validate::run(&dir)
        .err()
        .unwrap_or_else(|| panic!("expected validate::run to reject missing srx-webview.exe"));
    assert!(err.contains("error(s)"), "unexpected error: {err}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn release_workflow_crates_io_publish_order_and_provenance_are_valid() {
    use std::collections::{BTreeMap, BTreeSet};

    fn strip_toml_comment(line: &str) -> &str {
        let mut in_double = false;
        let mut in_single = false;
        let mut prev_backslash = false;
        for (idx, ch) in line.char_indices() {
            if in_double {
                if ch == '"' && !prev_backslash {
                    in_double = false;
                }
                prev_backslash = ch == '\\' && !prev_backslash;
                continue;
            }
            if in_single {
                if ch == '\'' {
                    in_single = false;
                }
                continue;
            }
            match ch {
                '"' => in_double = true,
                '\'' => in_single = true,
                '#' => return &line[..idx],
                _ => {}
            }
        }
        line
    }

    fn parse_workspace_members(toml_text: &str) -> Vec<String> {
        let mut in_workspace = false;
        let mut in_members = false;
        let mut out = Vec::new();
        for raw in toml_text.lines() {
            let line = strip_toml_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') && !in_members {
                in_workspace = line == "[workspace]";
                continue;
            }
            if !in_workspace {
                continue;
            }
            if !in_members {
                if let Some(rest) = line.strip_prefix("members")
                    && let Some(after_eq) = rest.trim_start().strip_prefix('=')
                    && after_eq.trim_start().starts_with('[')
                {
                    in_members = true;
                    let tail = after_eq.trim_start().strip_prefix('[').unwrap_or("");
                    for seg in tail.split('"').skip(1).step_by(2) {
                        out.push(seg.to_owned());
                    }
                    if tail.contains(']') {
                        break;
                    }
                }
            } else {
                for seg in line.split('"').skip(1).step_by(2) {
                    out.push(seg.to_owned());
                }
                if line.contains(']') {
                    break;
                }
            }
        }
        out
    }

    fn parse_crate_name_and_deps(toml_text: &str) -> (String, bool, BTreeSet<String>) {
        let mut section = String::new();
        let mut pkg_name = String::new();
        let mut publishable = true;
        let mut deps = BTreeSet::new();
        for raw in toml_text.lines() {
            let line = strip_toml_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_owned();
                continue;
            }
            if section == "package" {
                if let Some(rest) = line.strip_prefix("name")
                    && let Some(after_eq) = rest.trim_start().strip_prefix('=')
                    && let Some(quoted) = after_eq.trim().strip_prefix('"')
                    && let Some(end) = quoted.find('"')
                {
                    pkg_name = quoted[..end].to_owned();
                    continue;
                }
                if let Some(rest) = line.strip_prefix("publish")
                    && let Some(after_eq) = rest.trim_start().strip_prefix('=')
                    && after_eq.trim() == "false"
                {
                    publishable = false;
                    continue;
                }
            }
            let is_publish_dep_section = section == "dependencies"
                || section == "build-dependencies"
                || (section.starts_with("target.")
                    && (section.ends_with(".dependencies")
                        || section.ends_with(".build-dependencies")));
            if !is_publish_dep_section {
                continue;
            }
            if let Some((lhs, _rhs)) = line.split_once('=') {
                let raw_key = lhs.trim().trim_matches('"');
                let dep_name = raw_key.split('.').next().unwrap_or(raw_key).trim();
                if dep_name.starts_with("srx-") {
                    deps.insert(dep_name.to_owned());
                }
            }
        }
        (pkg_name, publishable, deps)
    }

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("resolve repo root"));
    let workflow = fs::read_to_string(repo_root.join(".github/workflows/release.yml"))
        .unwrap_or_else(|e| panic!("read release.yml: {e}"));

    assert!(
        workflow.contains("subject-checksums: dist/v${{ needs.plan.outputs.version }}/SHA256SUMS"),
        "release.yml must attest via subject-checksums SHA256SUMS"
    );
    assert!(
        !workflow.contains("subject-path: dist/v"),
        "release.yml must not use subject-path directory glob"
    );
    for needle in [
        "ubuntu-22.04-arm",
        "windows-11-arm",
        "x86_64-unknown-linux-musl",
        "aarch64-unknown-linux-musl",
        "cargo xtask release smoke",
        "sharbh-alpha.rb",
        "sharbh-alpha.json",
    ] {
        assert!(
            workflow.contains(needle),
            "release.yml missing required native/channel entry '{needle}'"
        );
    }

    let root_toml = fs::read_to_string(repo_root.join("Cargo.toml"))
        .unwrap_or_else(|e| panic!("read root Cargo.toml: {e}"));
    let members = parse_workspace_members(&root_toml);
    assert!(!members.is_empty(), "parsed zero workspace members");

    let mut ws_deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut unpublished: BTreeSet<String> = BTreeSet::new();
    for member in &members {
        let text = fs::read_to_string(repo_root.join(member).join("Cargo.toml"))
            .unwrap_or_else(|e| panic!("read {member}/Cargo.toml: {e}"));
        let (name, publishable, deps) = parse_crate_name_and_deps(&text);
        assert!(!name.is_empty(), "missing package name in {member}");
        if publishable {
            ws_deps.insert(name, deps);
        } else {
            unpublished.insert(name);
        }
    }
    assert!(
        unpublished.contains("srx-ui"),
        "OQ-S4 requires srx-ui to set publish = false"
    );
    assert!(
        unpublished.contains("srx-drive"),
        "OQ-S4 requires srx-drive to set publish = false"
    );
    for (crate_name, deps) in &ws_deps {
        for dep in deps {
            assert!(
                !unpublished.contains(dep),
                "publishable crate '{crate_name}' must not depend on unpublished crate '{dep}'"
            );
        }
    }

    let marker = "for crate in \\";
    let start = workflow
        .find(marker)
        .unwrap_or_else(|| panic!("missing crates.io publish loop in release.yml"));
    let after = &workflow[start + marker.len()..];
    let end = after
        .find("; do")
        .unwrap_or_else(|| panic!("missing `; do` in crates.io publish loop"));
    let order: Vec<String> = after[..end]
        .replace('\\', " ")
        .split_whitespace()
        .map(str::to_owned)
        .collect();

    let mut pos: BTreeMap<String, usize> = BTreeMap::new();
    for (idx, crate_name) in order.iter().enumerate() {
        assert!(
            pos.insert(crate_name.clone(), idx).is_none(),
            "duplicate crate '{crate_name}' in release.yml publish loop"
        );
    }

    let ws_set: BTreeSet<String> = ws_deps.keys().cloned().collect();
    let order_set: BTreeSet<String> = order.iter().cloned().collect();
    assert_eq!(
        order_set, ws_set,
        "release.yml crates.io publish loop does not match workspace members"
    );

    for (crate_name, deps) in &ws_deps {
        let crate_pos = pos
            .get(crate_name)
            .copied()
            .unwrap_or_else(|| panic!("missing {crate_name} in pos map"));
        for dep in deps {
            if let Some(&dep_pos) = pos.get(dep) {
                assert!(
                    dep_pos < crate_pos,
                    "publish order violation: '{crate_name}' (pos {crate_pos}) depends on '{dep}' (pos {dep_pos})"
                );
            }
        }
    }
}

#[test]
fn rpm_spec_for_stage_lists_all_desktop_bins_libexec_icons_desktop_and_fonts() {
    use srx_xtask::package::deb;

    let dir = temp_dir("rpm-spec-stage");
    for rel in [
        "usr/bin/srx",
        "usr/bin/srx-ui",
        "usr/libexec/sharbh/srxd",
        "usr/share/applications/sharbh.desktop",
        "usr/share/icons/hicolor/scalable/apps/sharbh.svg",
        "usr/share/fonts/sharbh/MANIFEST.toml",
        "usr/share/doc/sharbh/LICENSE",
    ] {
        let p = dir.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
        }
        fs::write(&p, b"data").unwrap_or_else(|e| panic!("write: {e}"));
    }

    let spec = deb::render_rpm_spec_for_stage("0.1.0-alpha.1", "x86_64", &dir)
        .unwrap_or_else(|e| panic!("render_rpm_spec_for_stage: {e}"));
    for expected in [
        "/usr/bin/srx",
        "/usr/bin/srx-ui",
        "/usr/libexec/sharbh/srxd",
        "/usr/share/applications/sharbh.desktop",
        "/usr/share/icons/hicolor/scalable/apps/sharbh.svg",
        "/usr/share/fonts/sharbh/MANIFEST.toml",
        "%doc /usr/share/doc/sharbh/LICENSE",
    ] {
        assert!(
            spec.contains(expected),
            "missing {expected} in spec:\n{spec}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn musl_target_selection_and_manifest_classification_work() {
    use srx_xtask::package::{
        CargoBuilder, MUSL_CLI_TRIPLES, is_musl_triple, manifests, select_cargo_builder,
    };
    use std::collections::BTreeMap;

    for triple in MUSL_CLI_TRIPLES {
        assert!(is_musl_triple(triple));
    }
    assert!(!is_musl_triple("x86_64-unknown-linux-gnu"));

    // Without rustup musl target installed, select_cargo_builder reports a helpful missing hint.
    let err = select_cargo_builder("x86_64-unknown-linux-musl", "aarch64-apple-darwin", &[])
        .err()
        .unwrap_or_else(|| panic!("expected missing musl target error"));
    assert!(err.contains("rustup target add x86_64-unknown-linux-musl"));

    // On matching Linux host with target installed and without zig, Native is accepted.
    let installed = vec!["x86_64-unknown-linux-musl".to_owned()];
    if let Ok(builder) = select_cargo_builder(
        "x86_64-unknown-linux-musl",
        "x86_64-unknown-linux-gnu",
        &installed,
    ) {
        assert!(matches!(
            builder,
            CargoBuilder::Native | CargoBuilder::Zigbuild { .. }
        ));
    }

    let mut artifacts = BTreeMap::new();
    artifacts.insert(
        "sharbh-cli-v0.1.0-alpha.1-x86_64-unknown-linux-musl.tar.gz".to_owned(),
        manifests::ArtifactEntry {
            name: "sharbh-cli-v0.1.0-alpha.1-x86_64-unknown-linux-musl.tar.gz".to_owned(),
            kind: "cli-archive".to_owned(),
            target: "x86_64-unknown-linux-musl".to_owned(),
            bytes: 123,
            sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
        },
    );
    let json = manifests::render_release_manifest_json("0.1.0-alpha.1", &artifacts, "2026-12-23");
    assert!(json.contains("\"channel\": \"alpha\""));
    assert!(json.contains("\"os\":\"Linux (musl)\""));
    assert!(json.contains("\"target\":\"x86_64-unknown-linux-musl\""));
    assert!(json.contains("\"kind\":\"cli-archive\""));
}

#[cfg(unix)]
#[test]
fn release_smoke_verifies_unix_libexec_and_symlink_layout() {
    use srx_xtask::package::{V01_CLI_BINS, create_tar_gz};
    use srx_xtask::release::smoke_test_archive;
    use std::os::unix::fs::PermissionsExt;

    let dir = temp_dir("release-smoke-unix");
    let stage = dir.join("stage");
    fs::create_dir_all(stage.join("bin")).unwrap_or_else(|e| panic!("mkdir bin: {e}"));
    fs::create_dir_all(stage.join("libexec/sharbh"))
        .unwrap_or_else(|e| panic!("mkdir libexec: {e}"));

    for bin in V01_CLI_BINS {
        let p = if *bin == "srx" {
            stage.join("bin/srx")
        } else {
            stage.join("libexec/sharbh").join(bin)
        };
        let body = if *bin == "srx" {
            "#!/bin/sh\nif [ \"$1\" = \"llm\" ]; then\n  TARGET=\"$(readlink \"$0\" || printf '%s' \"$0\")\"\n  DIR=\"$(CDPATH= cd -- \"$(dirname -- \"$TARGET\")\" && pwd)\"\n  test -x \"$DIR/../libexec/sharbh/srx-llm\"\n  exit 0\nfi\nexit 0\n"
        } else {
            "#!/bin/sh\nexit 0\n"
        };
        fs::write(&p, body).unwrap_or_else(|e| panic!("write mock bin: {e}"));
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod mock bin: {e}"));
    }

    let ok_tar = dir.join("sharbh-cli-v0.1.0-alpha.1-aarch64-apple-darwin.tar.gz");
    create_tar_gz(&stage, &ok_tar).unwrap_or_else(|e| panic!("create ok_tar: {e}"));
    smoke_test_archive(&ok_tar, false).unwrap_or_else(|e| panic!("smoke_test_archive ok: {e}"));

    // Removing a required helper must fail smoke verification.
    fs::remove_file(stage.join("libexec/sharbh/srx-llm"))
        .unwrap_or_else(|e| panic!("remove helper: {e}"));
    let bad_tar = dir.join("sharbh-cli-v0.1.0-alpha.1-missing-helper.tar.gz");
    create_tar_gz(&stage, &bad_tar).unwrap_or_else(|e| panic!("create bad_tar: {e}"));
    let err = smoke_test_archive(&bad_tar, false)
        .err()
        .unwrap_or_else(|| panic!("expected missing helper error"));
    assert!(
        err.contains("libexec/sharbh/srx-llm"),
        "unexpected error: {err}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn srx_update_default_allowed_signers_matches_repo_allowed_signers() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("resolve repo root"));
    let allowed = fs::read_to_string(repo_root.join(".srx/allowed_signers"))
        .unwrap_or_else(|e| panic!("read .srx/allowed_signers: {e}"));
    let update_src = fs::read_to_string(repo_root.join("crates/srx/src/update.rs"))
        .unwrap_or_else(|e| panic!("read crates/srx/src/update.rs: {e}"));

    let mut checked = 0usize;
    for raw in allowed.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let escaped = line.replace('"', "\\\"");
        assert!(
            update_src.contains(&escaped),
            "crates/srx/src/update.rs DEFAULT_ALLOWED_SIGNERS drifted from .srx/allowed_signers line: {line}"
        );
        checked += 1;
    }
    assert!(
        checked > 0,
        "expected at least one key in .srx/allowed_signers"
    );
}

#[test]
fn package_icons_emits_tarball_with_svgs_mobile_and_preview() {
    use srx_xtask::package::icons;

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("resolve repo root"));

    let dir = temp_dir("icons-pkg");
    let out_dir = dir.join("dist/v0.0.1");

    icons::package_icons(&repo_root, "0.0.1", &out_dir, true)
        .unwrap_or_else(|e| panic!("icons dry-run failed: {e}"));
    assert!(!out_dir.join("sharbh-icons-v0.0.1.tar.gz").exists());

    icons::package_icons(&repo_root, "0.0.1", &out_dir, false)
        .unwrap_or_else(|e| panic!("icons package failed: {e}"));
    let tar_path = out_dir.join("sharbh-icons-v0.0.1.tar.gz");
    assert!(tar_path.is_file(), "missing sharbh-icons-v0.0.1.tar.gz");
    let header = fs::read(&tar_path).unwrap_or_else(|e| panic!("read tarball: {e}"));
    assert!(header.len() > 2 && header[0] == 0x1F && header[1] == 0x8B);

    let tar_list_out = std::process::Command::new("tar")
        .args(["-tzf"])
        .arg(&tar_path)
        .output()
        .unwrap_or_else(|e| panic!("tar -tzf failed: {e}"));
    assert!(tar_list_out.status.success());
    let listing = String::from_utf8_lossy(&tar_list_out.stdout);
    for needle in [
        "preview.html",
        "LICENSE",
        "NOTICE",
        "README.md",
        "svg/sharbh-mark.svg",
        "svg/file-rust.svg",
        "mobile/android/ic_srx_sharbh_mark.xml",
        "mobile/apple/sharbh-mark.svg",
    ] {
        assert!(
            listing.contains(needle),
            "sharbh-icons tarball missing {needle}"
        );
    }

    srx_xtask::package::manifests::assemble_dir("0.0.1", &out_dir, false)
        .unwrap_or_else(|e| panic!("assemble_dir failed: {e}"));
    let manifest_yaml = fs::read_to_string(out_dir.join("release-manifest.yaml"))
        .unwrap_or_else(|e| panic!("read release-manifest.yaml: {e}"));
    assert!(
        manifest_yaml.contains("sharbh-icons-v0.0.1.tar.gz"),
        "release-manifest.yaml missing sharbh-icons-v0.0.1.tar.gz"
    );
    let tar_sha = srx_xtask::sha256::sha256_file(&tar_path)
        .unwrap_or_else(|e| panic!("sha256 icons tarball: {e}"));
    assert!(
        manifest_yaml.contains("icons-archive"),
        "release-manifest.yaml missing icons-archive kind"
    );
    assert!(
        manifest_yaml.contains("manifests/homebrew/Formula/sharbh-icons.rb"),
        "release-manifest.yaml missing sharbh-icons Homebrew formula"
    );
    let icons_formula =
        fs::read_to_string(out_dir.join("manifests/homebrew/Formula/sharbh-icons.rb"))
            .unwrap_or_else(|e| panic!("read Homebrew icons formula: {e}"));
    assert!(!icons_formula.contains("<SHA256_PENDING>"));
    assert!(icons_formula.contains(&tar_sha));
    assert!(icons_formula.contains("class SharbhIcons < Formula"));
    assert!(icons_formula.contains("sharbh-icons-v0.0.1.tar.gz"));
    assert!(icons_formula.contains("license \"Apache-2.0\""));
    assert!(icons_formula.contains("pkgshare.install \"svg\", \"mobile\", \"preview.html\""));

    let _ = fs::remove_dir_all(&dir);
}
