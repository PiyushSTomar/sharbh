#![forbid(unsafe_code)]

//! Hardening integration tests for `srx-xtask`.

use srx_xtask::attest::audit_about_toml;
use srx_xtask::bench::{
    BenchReport, evaluate_parity, evaluate_pass, parse_args, parse_json, run_local_16gb,
};
use srx_xtask::dispatch::read_version;
use srx_xtask::package::mobile::has_16k_elf_alignment;
use srx_xtask::package::verify_sha256sums_sig;
use srx_xtask::release::{BumpKind, SemVer, bump_semver, parse_semver};
use srx_xtask::validate;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-xtask-hard-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("create_dir_all failed: {e}");
    }
    dir
}

fn seed_repo(root: &Path) {
    for sub in [
        "scripts",
        "brand/assets",
        ".srx/clippy-std",
        ".githooks",
        "crates/a",
    ] {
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
        root.join("crates/a/Cargo.toml"),
        "[package]\nname = \"a\"\nversion = \"0.0.1\"\nlicense.workspace = true\n[lints]\nworkspace = true\n",
    );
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
fn audit_about_toml_rejects_single_quoted_banned_and_comment_bracket_bypass() {
    let dir = temp_dir("about");
    let about = dir.join("about.toml");

    // Valid allowlist passes.
    let _ = fs::write(&about, "accepted = [\n  \"MIT\",\n  'BSD-3-Clause',\n]\n");
    assert!(audit_about_toml(&dir).is_ok());

    // Single-quoted banned SPDX rejected.
    let _ = fs::write(&about, "accepted = [\n  \"MIT\",\n  'GPL-3.0',\n]\n");
    assert!(audit_about_toml(&dir).is_err());

    // `# ]` inside a comment must not truncate array scanning before a banned entry.
    let _ = fs::write(&about, "accepted = [\n  \"MIT\", # ]\n  \"GPL-3.0\",\n]\n");
    assert!(audit_about_toml(&dir).is_err());

    // Missing top-level `accepted` before a section header rejected.
    let _ = fs::write(&about, "[exceptions.ring]\naccepted = [\"MIT\", \"ISC\"]\n");
    assert!(audit_about_toml(&dir).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validate_catches_multiline_toml_nested_scripts_commented_deny_and_unsafe_svg() {
    let base = temp_dir("validate");

    // Unbalanced '[' after a multiline """...""" string must fail.
    let r1 = base.join("ml");
    seed_repo(&r1);
    let _ = fs::write(
        r1.join("deny.toml"),
        "note = \"\"\"\nhello\n\"\"\"\nallow = [\"MIT\"\n",
    );
    assert!(validate::run(&r1).is_err());

    // Nested shell script in scripts/sub/evil.sh must fail.
    let r2 = base.join("script");
    seed_repo(&r2);
    let _ = fs::create_dir_all(r2.join("scripts/sub"));
    let _ = fs::write(r2.join("scripts/sub/evil.sh"), "#!/bin/sh\necho hi\n");
    assert!(validate::run(&r2).is_err());

    // Commented-out required entries in deny.toml must fail.
    let r3 = base.join("deny");
    seed_repo(&r3);
    let _ = fs::write(
        r3.join("deny.toml"),
        "[bans]\n# unknown-git = \"deny\"\n# crate = \"openssl-sys\"\n",
    );
    assert!(validate::run(&r3).is_err());

    // Commented `# unsafe_code = "forbid"` or single-quoted `'allow'` must fail.
    let r4 = base.join("lint");
    seed_repo(&r4);
    let _ = fs::write(
        r4.join("crates/a/Cargo.toml"),
        "[package]\nname = \"a\"\n# unsafe_code = \"forbid\"\n[lints.rust]\nunsafe_code = 'allow'\n",
    );
    assert!(validate::run(&r4).is_err());

    // Active script / inline event handler in brand SVG must fail.
    let r5 = base.join("svg");
    seed_repo(&r5);
    let _ = fs::write(
        r5.join("brand/assets/mark.svg"),
        "<svg onload=\"alert(1)\"><script>alert(1)</script></svg>",
    );
    assert!(validate::run(&r5).is_err());

    // Lowercase `private key` in allowed_signers must fail.
    let r6 = base.join("signers");
    seed_repo(&r6);
    let _ = fs::write(
        r6.join(".srx/allowed_signers"),
        "sarvex@sharbh namespaces=\"file,git\" ssh-ed25519 AAAA\n# private key leak\n",
    );
    assert!(validate::run(&r6).is_err());

    // Clean seeded repo passes.
    let ok = base.join("ok");
    seed_repo(&ok);
    assert!(validate::run(&ok).is_ok());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn semver_and_version_hardening() {
    for bad in [
        "01.0.0",
        "0.01.0",
        "0.0.01",
        "0.1.0-alpha.01",
        "+1.0.0",
        "1.+2.0",
        "../evil",
    ] {
        assert!(parse_semver(bad).is_err(), "expected rejection for {bad}");
    }
    let max_patch = SemVer {
        major: 0,
        minor: 0,
        patch: u64::MAX,
        pre: None,
    };
    assert!(bump_semver(&max_patch, BumpKind::Patch).is_err());
    let max_major = SemVer {
        major: u64::MAX,
        minor: 0,
        patch: 0,
        pre: None,
    };
    assert!(bump_semver(&max_major, BumpKind::Major).is_err());

    let dir = temp_dir("ver");
    let _ = fs::write(dir.join("VERSION"), "../evil\n");
    assert!(read_version(&dir).is_err());
    let _ = fs::write(dir.join("VERSION"), "0.0.1\n");
    assert_eq!(read_version(&dir), Ok("0.0.1".to_owned()));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_and_mobile_hardening() {
    let mixed = concat!(
        "  LOAD 0x000000 0x000000 0x000000 0x1000 0x1000 R E 0x4000\n",
        "  LOAD 0x001000 0x001000 0x001000 0x1000 0x1000 RW  0x1000\n"
    );
    assert!(!has_16k_elf_alignment(mixed));
    let good = concat!(
        "  LOAD 0x000000 0x000000 0x000000 0x1000 0x1000 R E 0x4000\n",
        "  LOAD 0x004000 0x004000 0x004000 0x1000 0x1000 RW  0x10000\n",
        "  LOAD 0x014000 0x014000 0x014000 0x1000 0x1000 R   align 2**14\n"
    );
    assert!(has_16k_elf_alignment(good));

    let dir = temp_dir("pkg");
    let signers = dir.join("allowed_signers");
    let _ = fs::write(&signers, "stub");
    for bad_principal in ["", "-bad", "a b", "a\nb", "a\u{202E}b"] {
        assert!(verify_sha256sums_sig(&dir, &signers, bad_principal).is_err());
    }

    #[cfg(unix)]
    {
        use srx_xtask::dispatch::prebuilt_is_fresh;
        use srx_xtask::package::{dir_size_bytes, write_sha256sums};
        use std::os::unix::fs::{PermissionsExt, symlink};
        use std::thread;
        use std::time::Duration;

        // write_sha256sums skips symlinks and hashes regular files only.
        let out = dir.join("out");
        let _ = fs::create_dir_all(&out);
        let reg = out.join("app.bin");
        let _ = fs::write(&reg, b"abc");
        let link = out.join("escape.bin");
        let _ = symlink(&reg, &link);
        if let Err(e) = write_sha256sums(&out) {
            panic!("write_sha256sums failed: {e}");
        }
        let sums = fs::read_to_string(out.join("SHA256SUMS")).unwrap_or_default();
        assert!(sums.contains("app.bin"));
        assert!(!sums.contains("escape.bin"));

        // dir_size_bytes ignores symlink loops.
        let loop_dir = dir.join("loop");
        let _ = fs::create_dir_all(&loop_dir);
        let _ = fs::write(loop_dir.join("data"), b"12345");
        let _ = symlink(&loop_dir, loop_dir.join("self"));
        assert_eq!(dir_size_bytes(&loop_dir), 5);

        // prebuilt_is_fresh rejects group/world-writable binaries.
        let cdir = dir.join("tool");
        let _ = fs::create_dir_all(cdir.join("src"));
        let _ = fs::write(cdir.join("Cargo.toml"), "[package]\nname = \"tool\"\n");
        let _ = fs::write(cdir.join("src/main.rs"), "fn main() {}\n");
        thread::sleep(Duration::from_millis(20));
        let bin = dir.join("tool-bin");
        let _ = fs::write(&bin, b"bin");
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o775));
        assert!(!prebuilt_is_fresh(&bin, &cdir));
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o777));
        assert!(!prebuilt_is_fresh(&bin, &cdir));
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
        assert!(prebuilt_is_fresh(&bin, &cdir));
    }

    let _ = fs::remove_dir_all(&dir);
}

fn spawn_raw_mock_server(response: Vec<u8>) -> (u16, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(l) => l,
        Err(e) => panic!("bind mock server: {e}"),
    };
    let port = match listener.local_addr() {
        Ok(a) => a.port(),
        Err(e) => panic!("local_addr mock server: {e}"),
    };
    let handle = thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut req_buf = [0u8; 4096];
            let _ = stream.read(&mut req_buf);
            let _ = stream.write_all(&response);
            let _ = stream.flush();
        }
    });
    (port, handle)
}

#[test]
fn bench_http_json_and_file_hardening() {
    // 1. parse_json rejects trailing garbage and overflowing/non-finite numbers.
    assert!(parse_json("{\"edit\":\"ok\"} trailing").is_err());
    assert!(parse_json("1e9999").is_err());
    assert!(parse_json("{\"x\":-1e9999}").is_err());

    // 2. evaluate_pass and evaluate_parity fail closed on NaN and Infinity metrics.
    let base_report = BenchReport {
        host_ram_gib: 16,
        duration_secs: 1,
        peak_rss_mib: Some(500.0),
        swap_in_mib_per_s_1m_mean_max: 0.1,
        oom_kills: 0,
        ttft_p95_ms: 100.0,
        warm_ttft_p95_ms: Some(50.0),
        prefix_hit_pct: Some(50.0),
        cancel_p95_ms: Some(20.0),
        decode_tok_per_s: 40.0,
        soft_unload_p95_ms: Some(100.0),
        reap_max_ms: Some(200.0),
        valid_tool_json_pct: 100.0,
        semantic_accuracy_pct: 100.0,
        kv_quant: None,
        kv_cache_mib: None,
        per_intent: Default::default(),
        passed: false,
        peak_footprint_mib: None,
        settings: Default::default(),
    };
    assert!(evaluate_pass(&base_report));
    assert!(evaluate_parity(&base_report, &base_report).passed);

    let mut nan_swap = base_report.clone();
    nan_swap.swap_in_mib_per_s_1m_mean_max = f64::NAN;
    assert!(!evaluate_pass(&nan_swap));

    let mut inf_ttft = base_report.clone();
    inf_ttft.ttft_p95_ms = f64::INFINITY;
    assert!(!evaluate_pass(&inf_ttft));

    let mut nan_rss = base_report.clone();
    nan_rss.peak_rss_mib = Some(f64::NAN);
    assert!(!evaluate_pass(&nan_rss));
    assert!(!evaluate_parity(&nan_rss, &base_report).passed);

    let mut nan_kv = base_report.clone();
    nan_kv.kv_cache_mib = Some(f64::NAN);
    assert!(!evaluate_pass(&nan_kv));
    assert!(!evaluate_parity(&nan_kv, &base_report).passed);

    let mut neg_kv = base_report.clone();
    neg_kv.kv_cache_mib = Some(-1.0);
    assert!(!evaluate_pass(&neg_kv));
    assert!(!evaluate_parity(&neg_kv, &base_report).passed);

    let mut nan_decode = base_report.clone();
    nan_decode.decode_tok_per_s = f64::NAN;
    assert!(!evaluate_pass(&nan_decode));
    assert!(!evaluate_parity(&nan_decode, &base_report).passed);

    let mut nan_json_pct = base_report.clone();
    nan_json_pct.valid_tool_json_pct = f64::NAN;
    assert!(!evaluate_parity(&nan_json_pct, &base_report).passed);

    // 3. Mock loopback TCP servers for oversized header line, chunk size, and cumulative SSE.
    let mut big_hdr = b"HTTP/1.1 200 OK\r\nX-Huge: ".to_vec();
    big_hdr.extend(std::iter::repeat_n(b'A', 70 * 1024));
    let (hdr_port, hdr_thr) = spawn_raw_mock_server(big_hdr);
    let hdr_cfg = match parse_args(
        Path::new("."),
        &[
            "--endpoint".to_owned(),
            format!("http://127.0.0.1:{hdr_port}"),
            "--duration-secs".to_owned(),
            "0".to_owned(),
            "--no-cargo-check".to_owned(),
        ],
    ) {
        Ok(c) => c,
        Err(e) => panic!("parse_args hdr: {e}"),
    };
    assert!(run_local_16gb(Path::new("."), &hdr_cfg).is_err());
    let _ = hdr_thr.join();

    let big_chunk = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffff\r\n".to_vec();
    let (chk_port, chk_thr) = spawn_raw_mock_server(big_chunk);
    let chk_cfg = match parse_args(
        Path::new("."),
        &[
            "--endpoint".to_owned(),
            format!("http://127.0.0.1:{chk_port}"),
            "--duration-secs".to_owned(),
            "0".to_owned(),
            "--no-cargo-check".to_owned(),
        ],
    ) {
        Ok(c) => c,
        Err(e) => panic!("parse_args chk: {e}"),
    };
    assert!(run_local_16gb(Path::new("."), &chk_cfg).is_err());
    let _ = chk_thr.join();

    let sse_line = "data: {\"choices\":[{\"delta\":{\"content\":\"aaaaaaaaaa\"}}]}\n\n";
    let mut big_sse = b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n".to_vec();
    let mut sent = 0usize;
    while sent <= 4 * 1024 * 1024 + 4096 {
        big_sse.extend_from_slice(sse_line.as_bytes());
        sent += sse_line.len();
    }
    let (sse_port, sse_thr) = spawn_raw_mock_server(big_sse);
    let sse_cfg = match parse_args(
        Path::new("."),
        &[
            "--endpoint".to_owned(),
            format!("http://127.0.0.1:{sse_port}"),
            "--duration-secs".to_owned(),
            "0".to_owned(),
            "--no-cargo-check".to_owned(),
        ],
    ) {
        Ok(c) => c,
        Err(e) => panic!("parse_args sse: {e}"),
    };
    assert!(run_local_16gb(Path::new("."), &sse_cfg).is_err());
    let _ = sse_thr.join();

    // 4. Reject non-loopback, control-char, port-0 endpoints, and symlinked --corpus on Unix.
    for bad_ep in [
        "http://example.com:8080",
        "http://127.0.0.1:8080\r\nX-Injected: 1",
        "http://user@127.0.0.1:8080",
        "http://127.0.0.1:0",
    ] {
        let cfg = match parse_args(
            Path::new("."),
            &[
                "--endpoint".to_owned(),
                bad_ep.to_owned(),
                "--duration-secs".to_owned(),
                "0".to_owned(),
                "--no-cargo-check".to_owned(),
            ],
        ) {
            Ok(c) => c,
            Err(e) => panic!("parse_args bad_ep: {e}"),
        };
        assert!(
            run_local_16gb(Path::new("."), &cfg).is_err(),
            "expected error for endpoint `{bad_ep}`"
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let dir = temp_dir("corpus");
        let real = dir.join("real.json");
        let link = dir.join("link.json");
        let _ = fs::write(
            &real,
            "[{\"id\":\"1\",\"intent\":\"Quick\",\"prompt\":\"hi\",\"expected_json_keys\":[]}]",
        );
        let _ = symlink(&real, &link);
        let cfg = match parse_args(
            Path::new("."),
            &[
                "--endpoint".to_owned(),
                "http://127.0.0.1:1".to_owned(),
                "--corpus".to_owned(),
                link.to_string_lossy().into_owned(),
                "--duration-secs".to_owned(),
                "0".to_owned(),
                "--no-cargo-check".to_owned(),
            ],
        ) {
            Ok(c) => c,
            Err(e) => panic!("parse_args corpus: {e}"),
        };
        assert!(run_local_16gb(Path::new("."), &cfg).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn package_deb_and_rpm_hardening() {
    use srx_xtask::package::deb::{build_deb, write_ar_archive};
    use srx_xtask::package::rpm::build_rpm_pure_rust;

    let dir = temp_dir("deb-rpm");
    let ar_out = dir.join("test.ar");
    for bad_name in ["", "this-name-is-way-too-long", "bad name", "a\nb", "café"] {
        assert!(
            write_ar_archive(&ar_out, &[(bad_name, b"ok")]).is_err(),
            "expected ar member rejection for {bad_name:?}"
        );
    }
    if let Err(e) = write_ar_archive(&ar_out, &[("debian-binary", b"2.0\n"), ("odd", b"1")]) {
        panic!("valid write_ar_archive failed: {e}");
    }
    let ar_bytes = fs::read(&ar_out).unwrap_or_default();
    // 8-byte magic + (60 + 4) + (60 + 1 + 1 pad) = 134
    assert_eq!(ar_bytes.len(), 134);
    assert_eq!(&ar_bytes[..8], b"!<arch>\n");
    assert_eq!(&ar_bytes[66..68], b"`\n");
    assert_eq!(&ar_bytes[130..132], b"`\n");

    let stage = dir.join("stage");
    let _ = fs::create_dir_all(stage.join("usr/bin"));
    let _ = fs::write(stage.join("usr/bin/srx"), b"binary-bytes");

    for bad_ver in ["0.0.1\nEvil: 1", "0.0.1\"foo", " 0.0.1", "01.0.0"] {
        assert!(build_deb(&stage, &dir.join("bad.deb"), bad_ver, "amd64").is_err());
        assert!(build_rpm_pure_rust(&stage, &dir.join("bad.rpm"), bad_ver, "x86_64").is_err());
    }
    for bad_arch in ["", "-evil", "amd64\nProvides: root", "x86 64"] {
        assert!(build_deb(&stage, &dir.join("bad.deb"), "0.0.1", bad_arch).is_err());
        assert!(build_rpm_pure_rust(&stage, &dir.join("bad.rpm"), "0.0.1", bad_arch).is_err());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let secret = dir.join("SECRET_SENTINEL");
        let _ = fs::write(&secret, b"TOP_SECRET_VALUE");
        let _ = symlink(&secret, stage.join("usr/bin/leaked"));

        let rpm_out = dir.join("clean.rpm");
        if let Err(e) = build_rpm_pure_rust(&stage, &rpm_out, "0.0.1", "x86_64") {
            panic!("build_rpm_pure_rust failed: {e}");
        }
        let rpm_bytes = fs::read(&rpm_out).unwrap_or_default();
        assert!(!rpm_bytes.windows(6).any(|w| w == b"leaked"));

        let deb_out = dir.join("clean.deb");
        if let Err(e) = build_deb(&stage, &deb_out, "0.0.1", "amd64") {
            panic!("build_deb failed: {e}");
        }
        assert!(deb_out.is_file());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_linux_macos_tv_web_hardening() {
    use srx_xtask::package::linux::{has_forbidden_ldd_libs, parse_glibc_violations};
    use srx_xtask::package::macos::validate_tar_listing;
    use srx_xtask::package::tv::rustc_meets_min_version;
    use srx_xtask::package::web::has_forbidden_web_deps;

    let bad_glibc = parse_glibc_violations("GLIBC_2.35 GLIBC_2.35.0 GLIBC_2.35.1 GLIBC_3.0");
    assert_eq!(
        bad_glibc,
        vec!["GLIBC_2.35.1".to_owned(), "GLIBC_3.0".to_owned()]
    );
    assert!(parse_glibc_violations("GLIBC_2.17 GLIBC_2.35 GLIBC_2.35.0").is_empty());

    assert!(has_forbidden_ldd_libs(
        "libcrypto.so.3 => /lib/libcrypto.so.3"
    ));
    assert!(has_forbidden_ldd_libs("LibSSL.so.3 => /lib/LibSSL.so.3"));
    assert!(!has_forbidden_ldd_libs("libc.so.6 => /lib/libc.so.6"));

    assert!(validate_tar_listing("srx\nshare/doc/NOTICE\n").is_ok());
    assert!(validate_tar_listing("srxd.exe\nbin/srx.exe\n./srx.exe\n").is_ok());
    for bad_tar in [
        "/etc/passwd\n",
        "../evil\n",
        "a/../../b\n",
        "ok\x00evil\n",
        "C:\\evil.exe\n",
        "c:/evil.exe\n",
        "D:rel.exe\n",
    ] {
        assert!(
            validate_tar_listing(bad_tar).is_err(),
            "expected tar rejection for {bad_tar:?}"
        );
    }

    let bsdtar_root = temp_dir("windows-bsdtar-resolver");
    assert_eq!(
        srx_xtask::package::windows_bsdtar_path_from(None),
        PathBuf::from("tar")
    );
    assert_eq!(
        srx_xtask::package::windows_bsdtar_path_from(Some(bsdtar_root.as_os_str())),
        PathBuf::from("tar")
    );
    let sys32 = bsdtar_root.join("System32");
    fs::create_dir_all(&sys32).unwrap_or_else(|e| panic!("create System32: {e}"));
    let fake_tar = sys32.join("tar.exe");
    fs::write(&fake_tar, b"").unwrap_or_else(|e| panic!("write fake tar.exe: {e}"));
    assert_eq!(
        srx_xtask::package::windows_bsdtar_path_from(Some(bsdtar_root.as_os_str())),
        fake_tar
    );
    let _ = fs::remove_dir_all(&bsdtar_root);

    assert!(rustc_meets_min_version(
        "rustc 1.95.0 (abcd 2026-01-01)",
        1,
        95
    ));
    assert!(rustc_meets_min_version("rustc 1.96.0-nightly", 1, 95));
    assert!(rustc_meets_min_version("rustc 2.0.0", 1, 95));
    assert!(!rustc_meets_min_version("rustc 1.94.9", 1, 95));
    assert!(!rustc_meets_min_version("invalid output", 1, 95));

    assert!(has_forbidden_web_deps("wgpu-core v24.0.0\n"));
    assert!(has_forbidden_web_deps("tree-sitter-rust v0.23.0\n"));
    assert!(has_forbidden_web_deps("vello_encoding v0.1.0\n"));
    assert!(!has_forbidden_web_deps("web-sys v0.3.77\nsrx-web v0.0.1\n"));

    #[cfg(unix)]
    {
        use srx_xtask::package::web::measure_gzip_payload;
        use std::os::unix::fs::symlink;

        let dir = temp_dir("web-symlink");
        let real = dir.join("real.js");
        let _ = fs::write(&real, b"console.log('ok');");
        let _ = symlink(&real, dir.join("evil.js"));
        assert!(measure_gzip_payload(&dir).is_err());

        let wasm_dir = temp_dir("web-wasm-symlink");
        let real_w = wasm_dir.join("real.wasm");
        let _ = fs::write(&real_w, b"\x00asm\x01\x00\x00\x00");
        let _ = symlink(&real_w, wasm_dir.join("evil.wasm"));
        assert!(measure_gzip_payload(&wasm_dir).is_err());

        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&wasm_dir);
    }
}

#[test]
fn package_manifests_escaping_and_symlink_hardening() {
    use srx_xtask::package::manifests::{
        ArtifactEntry, assemble_dir_with_published_at, render_release_manifest_json,
        render_release_manifest_yaml,
    };
    use std::collections::BTreeMap;

    let mut artifacts = BTreeMap::new();
    artifacts.insert(
        "evil".to_owned(),
        ArtifactEntry {
            name: "srx\"\n\x00\x1b\x08\u{2028}\\.tar.gz".to_owned(),
            kind: "cli-archive".to_owned(),
            target: "x86_64-unknown-linux-gnu".to_owned(),
            bytes: 42,
            sha256: "abc123".to_owned(),
        },
    );

    let json = render_release_manifest_json("0.0.1", &artifacts, "2026-12-23\x1b\u{2028}");
    assert!(json.contains("\\u0000"));
    assert!(json.contains("\\u001b"));
    assert!(json.contains("\\u0008"));
    assert!(json.contains("\\u2028"));
    assert!(json.contains("\\\""));
    assert!(json.contains("\\\\"));
    assert!(!json.contains('\x00'));
    assert!(!json.contains('\x1b'));

    let yaml = render_release_manifest_yaml("0.0.1", &artifacts, &["manifests/\"bad\n\\path"]);
    assert!(yaml.contains("\\\""));
    assert!(yaml.contains("\\\\"));
    assert!(yaml.contains("\\n"));
    assert!(yaml.contains("\\x00"));
    assert!(yaml.contains("\\x1b"));

    let dir = temp_dir("manifests");
    assert!(
        assemble_dir_with_published_at("0.0.1\"\nRUN evil", &dir, false, Some("2026-12-23"))
            .is_err()
    );
    assert!(
        assemble_dir_with_published_at("0.0.1", &dir, false, Some("2026-12-23\x1b[31m")).is_err()
    );

    #[cfg(unix)]
    {
        use srx_xtask::package::manifests::scan_artifacts;
        use std::os::unix::fs::symlink;

        let scan_dir = dir.join("scan");
        let _ = fs::create_dir_all(&scan_dir);
        let reg = scan_dir.join("sharbh-cli-v0.0.1-x86_64-unknown-linux-gnu.tar.gz");
        let _ = fs::write(&reg, b"archive");
        let _ = symlink(&reg, scan_dir.join("escaped.tar.gz"));

        let scanned = match scan_artifacts(&scan_dir) {
            Ok(s) => s,
            Err(e) => panic!("scan_artifacts failed: {e}"),
        };
        assert!(scanned.contains_key("sharbh-cli-v0.0.1-x86_64-unknown-linux-gnu.tar.gz"));
        assert!(!scanned.contains_key("escaped.tar.gz"));
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn backlog_hardening_rejects_bad_toml_and_symlinks() {
    let dir = temp_dir("backlog-harden");
    // Unterminated string in array and unescaped control char must fail parsing.
    let tasks = dir.join("plan/tasks");
    let _ = fs::create_dir_all(&tasks);
    let bad_toml = "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01950000-0000-7000-8000-000000000001\"\nkey = \"bad-task\"\nkind = \"task\"\ntitle = \"Bad\"\nstatus = \"todo\"\npriority = \"p1\"\nlabels = [\"unterminated]\n```\n\n# Bad\n";
    let _ = fs::write(tasks.join("bad-task.md"), bad_toml);
    assert!(srx_xtask::backlog::load_all_items(&dir).is_err());

    // cmd_add rejects invalid epic key and control characters in title.
    assert!(
        srx_xtask::backlog::run(
            &dir,
            &[
                "add".to_owned(),
                "--key".to_owned(),
                "good-task".to_owned(),
                "--title".to_owned(),
                "Bad\u{202E}Title".to_owned(),
            ],
        )
        .is_err()
    );
    assert!(
        srx_xtask::backlog::run(
            &dir,
            &[
                "add".to_owned(),
                "--key".to_owned(),
                "good-task".to_owned(),
                "--title".to_owned(),
                "Good Title".to_owned(),
                "--epic".to_owned(),
                "../escape".to_owned(),
            ],
        )
        .is_err()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let outside = dir.join("outside.md");
        let _ = fs::write(&outside, "outside");
        let sym_dir = temp_dir("backlog-sym");
        let sym_tasks = sym_dir.join("plan/tasks");
        let _ = fs::create_dir_all(&sym_tasks);
        let _ = symlink(&outside, sym_tasks.join("linked-task.md"));
        assert!(srx_xtask::backlog::load_all_items(&sym_dir).is_err());
        let _ = fs::remove_dir_all(&sym_dir);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_reset_dir_and_sha256sums_hardening() {
    assert!(srx_xtask::package::reset_dir(Path::new("/")).is_err());
    assert!(srx_xtask::package::reset_dir(Path::new(".")).is_err());
    assert!(srx_xtask::package::reset_dir(Path::new("a/../b")).is_err());

    let dir = temp_dir("pkg-reset");
    let fake_repo = dir.join("fake-repo");
    let _ = fs::create_dir_all(fake_repo.join(".git"));
    assert!(srx_xtask::package::reset_dir(&fake_repo).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let outside = dir.join("outside-dir");
        let _ = fs::create_dir_all(&outside);
        let sym_stage = dir.join("sym-stage");
        let _ = symlink(&outside, &sym_stage);
        assert!(srx_xtask::package::reset_dir(&sym_stage).is_err());

        let out_file = dir.join("outside-sums.txt");
        let _ = fs::write(&out_file, "untouched\n");
        let dist = dir.join("dist");
        let _ = fs::create_dir_all(&dist);
        let _ = symlink(&out_file, dist.join("SHA256SUMS"));
        assert!(srx_xtask::package::write_sha256sums(&dist).is_err());
        assert_eq!(
            fs::read_to_string(&out_file).unwrap_or_default(),
            "untouched\n"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn hook_install_refuses_symlinked_hook() {
    use std::os::unix::fs::symlink;
    use std::process::Command;

    let dir = temp_dir("hook-sym");
    let init = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&dir)
        .status();
    if !init.is_ok_and(|s| s.success()) {
        let _ = fs::remove_dir_all(&dir);
        return;
    }
    let hooks = dir.join(".githooks");
    let _ = fs::create_dir_all(&hooks);
    let outside = dir.join("outside-hook");
    let _ = fs::write(&outside, "#!/bin/sh\n");
    let _ = symlink(&outside, hooks.join("pre-commit"));

    assert!(srx_xtask::hook::install_hooks(&dir).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validate_fails_closed_when_allowed_signers_is_missing() {
    let dir = temp_dir("missing-signers");
    seed_repo(&dir);
    let _ = fs::remove_file(dir.join(".srx/allowed_signers"));
    assert!(validate::run(&dir).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn linux_arm64_o_nofollow_constants_are_never_o_direct_or_unsplit()
-> Result<(), Box<dyn std::error::Error>> {
    fn walk_rs(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
        let meta = fs::symlink_metadata(dir)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Ok(());
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let ft = entry.file_type()?;
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                if path.file_name().and_then(|n| n.to_str()) == Some("target") {
                    continue;
                }
                walk_rs(&path, out)?;
            } else if ft.is_file() && path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(path);
            }
        }
        Ok(())
    }

    let crates_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("missing crates parent directory")?
        .to_path_buf();
    let mut rs_files = Vec::new();
    for entry in fs::read_dir(&crates_dir)? {
        let entry = entry?;
        let src_dir = entry.path().join("src");
        if src_dir.is_dir() {
            walk_rs(&src_dir, &mut rs_files)?;
        }
    }
    rs_files.sort();
    assert!(
        !rs_files.is_empty(),
        "expected Rust source files under crates/"
    );

    let mut violations = Vec::new();
    for file in rs_files {
        let text = match fs::read_to_string(&file) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let lines: Vec<&str> = text.lines().collect();
        for (idx, raw) in lines.iter().enumerate() {
            let t = raw.trim();
            if t.contains("O_NOFOLLOW")
                && t.contains("const ")
                && (t.contains("0x10000") || t.contains("0o200000"))
            {
                violations.push(format!(
                    "{}:{}: O_DIRECT used as O_NOFOLLOW ({t})",
                    file.display(),
                    idx + 1
                ));
            }
            if t == "#[cfg(target_os = \"linux\")]" {
                for next in &lines[idx + 1..] {
                    let nt = next.trim();
                    if nt.is_empty() || nt.starts_with("//") {
                        continue;
                    }
                    if nt.contains("O_NOFOLLOW") && nt.contains("const ") {
                        violations.push(format!(
                            "{}:{}: unsplit Linux O_NOFOLLOW constant ({nt})",
                            file.display(),
                            idx + 1
                        ));
                    }
                    break;
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Linux ARM64 O_NOFOLLOW violations:\n{}",
        violations.join("\n")
    );
    Ok(())
}
