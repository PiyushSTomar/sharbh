#![forbid(unsafe_code)]

//! Hardening integration tests for `srx-drive`.

use srx_drive::{
    DriveError, DriveOpcode, DriveResponse, DriveTransportGuard, HardwareTierMetadata,
    MAX_METADATA_JSON_BYTES, MAX_W5_RAW_PAYLOAD_BYTES, evaluate_android_ndk_gate,
    evaluate_font_license_manifest, evaluate_release_exclusion, evaluate_repo_config_overrides,
    measure_gzip_bytes_for_payload,
};

#[test]
fn protocol_response_and_endpoint_sanitization() {
    let guard = DriveTransportGuard::new();
    let err = guard.validate_endpoint("tcp://\x1b[31m127.0.0.1\u{202E}\n:9000");
    match err {
        Err(DriveError::ForbiddenTransport(msg)) => {
            assert!(!msg.contains('\x1b'), "ESC leaked: {msg:?}");
            assert!(!msg.contains('\u{202E}'), "RLO leaked: {msg:?}");
            assert!(!msg.contains('\n'), "LF leaked: {msg:?}");
        }
        other => panic!("expected ForbiddenTransport, got {other:?}"),
    }

    // ok=true with opcode=0 must be rejected.
    let bad_ok = DriveResponse {
        opcode: 0,
        ok: true,
        payload: Vec::new(),
        error: None,
    };
    let encoded_bad_ok = match bad_ok.encode() {
        Ok(b) => b,
        Err(e) => panic!("encode bad_ok failed: {e}"),
    };
    assert!(matches!(
        DriveResponse::decode(&encoded_bad_ok),
        Err(DriveError::InvalidOpcode(0))
    ));

    // ok=false with opcode=0 and clean error message is permitted.
    let ok_err = DriveResponse {
        opcode: 0,
        ok: false,
        payload: Vec::new(),
        error: Some("bad frame".to_owned()),
    };
    let encoded_ok_err = match ok_err.encode() {
        Ok(b) => b,
        Err(e) => panic!("encode ok_err failed: {e}"),
    };
    assert!(DriveResponse::decode(&encoded_ok_err).is_ok());

    // Control / BiDi chars in response error rejected on decode.
    let dirty_err = DriveResponse {
        opcode: DriveOpcode::Ping.as_u16(),
        ok: false,
        payload: Vec::new(),
        error: Some("boom\u{202E}\x07".to_owned()),
    };
    let encoded_dirty = match dirty_err.encode() {
        Ok(b) => b,
        Err(e) => panic!("encode dirty_err failed: {e}"),
    };
    assert!(matches!(
        DriveResponse::decode(&encoded_dirty),
        Err(DriveError::Codec(_))
    ));

    // Trailing bytes rejected on decode.
    let mut trailing = encoded_ok_err;
    trailing.push(0xAA);
    assert!(matches!(
        DriveResponse::decode(&trailing),
        Err(DriveError::Codec(_))
    ));
}

#[test]
fn gates_metadata_gzip_repo_config_release_ndk_and_font_hardening() {
    // HardwareTierMetadata: deny_unknown_fields, size cap, control/BiDi rejection.
    let base_json = r#"{"tier":"ci-software","os":"linux","arch":"x86_64","cpu_cores":4,"gpu_backend":"headless","software_fallback":true,"is_4k_display":false,"rustc_version":"1.92.0","git_rev":"abc123"}"#;
    assert!(HardwareTierMetadata::parse_json(base_json).is_ok());

    let extra_field = r#"{"tier":"ci-software","os":"linux","arch":"x86_64","cpu_cores":4,"gpu_backend":"headless","software_fallback":true,"is_4k_display":false,"rustc_version":"1.92.0","git_rev":"abc123","extra":1}"#;
    assert!(matches!(
        HardwareTierMetadata::parse_json(extra_field),
        Err(DriveError::Codec(_))
    ));

    let oversize_json = format!(
        r#"{{"tier":"ci-software","os":"linux","arch":"x86_64","cpu_cores":4,"gpu_backend":"headless","software_fallback":true,"is_4k_display":false,"rustc_version":"1.92.0","git_rev":"{}"}}"#,
        "a".repeat(MAX_METADATA_JSON_BYTES)
    );
    assert!(matches!(
        HardwareTierMetadata::parse_json(&oversize_json),
        Err(DriveError::Codec(_))
    ));

    let bidi_meta = r#"{"tier":"ci-software","os":"linux","arch":"x86_64","cpu_cores":4,"gpu_backend":"headless","software_fallback":true,"is_4k_display":false,"rustc_version":"1.92.0","git_rev":"abc\u202e123"}"#;
    assert!(matches!(
        HardwareTierMetadata::parse_json(bidi_meta),
        Err(DriveError::Surface(_))
    ));

    // gzip payload bounds.
    assert!(matches!(
        measure_gzip_bytes_for_payload(&[]),
        Err(DriveError::Surface(_))
    ));
    let huge = vec![0u8; MAX_W5_RAW_PAYLOAD_BYTES + 1];
    assert!(matches!(
        measure_gzip_bytes_for_payload(&huge),
        Err(DriveError::Surface(_))
    ));

    // Repo config overrides: quoted, dotted, inline tables, and table headers.
    assert!(evaluate_repo_config_overrides("default_branch = \"main\"\n").is_ok());
    assert!(matches!(
        evaluate_repo_config_overrides("theme = \"sharbh-dark\"\n"),
        Err(v) if v == vec!["theme".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("[theme]\ntheme = \"light\"\n"),
        Err(v) if v == vec!["theme".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("theme.theme = \"hc-dark\"\n"),
        Err(v) if v == vec!["theme".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("theme.cvd_safe = false\n"),
        Err(v) if v == vec!["theme".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("\"theme.theme\" = \"light\"\n"),
        Err(v) if v == vec!["theme.theme".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("style = { theme = \"sharbh-dark\" }\n"),
        Err(v) if v == vec!["theme".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("'auto_approve' = true\n"),
        Err(v) if v == vec!["auto_approve".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("security.sandbox_tier = \"none\"\n"),
        Err(v) if v == vec!["sandbox_tier".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("policy = { auto_approve = true, allowed_hosts = [\"*\"] }\n"),
        Err(v) if v == vec!["allowed_hosts".to_owned(), "auto_approve".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("[allowed_hosts]\nlist = [\"*\"]\n"),
        Err(v) if v == vec!["allowed_hosts".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("[surface]\ndensity = \"compact\"\n"),
        Err(v) if v == vec!["surface".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("surface.density = \"compact\"\n"),
        Err(v) if v == vec!["surface".to_owned()]
    ));

    // Release exclusion: subtable, quoted, renamed package, target build-dependencies; dev-deps allowed.
    for manifest in [
        "[dependencies.srx-drive]\nworkspace = true\n",
        "[dependencies]\n\"srx-drive\" = \"0.0.1\"\n",
        "[dependencies]\ndrv = { package = \"srx-drive\", version = \"0.0.1\" }\n",
        "[target.'cfg(unix)'.build-dependencies]\nsrx-drive = \"0.0.1\"\n",
    ] {
        assert_eq!(
            evaluate_release_exclusion(&[("srx-ui", manifest)]),
            Err(vec!["srx-ui".to_owned()]),
            "expected rejection for manifest:\n{manifest}"
        );
    }
    assert!(
        evaluate_release_exclusion(&[(
            "srx-ui",
            "[dev-dependencies]\nsrx-drive = { workspace = true }\n"
        )])
        .is_ok()
    );

    // Android NDK gate: every LOAD segment must be >= 16 KiB.
    let mixed = concat!(
        "  LOAD 0x000000 0x000000 0x000000 0x1000 0x1000 R E 0x4000\n",
        "  LOAD 0x001000 0x001000 0x001000 0x1000 0x1000 RW  0x1000\n"
    );
    assert!(evaluate_android_ndk_gate(mixed, &["arm64-v8a"]).is_err());
    let good_multi = concat!(
        "  LOAD 0x000000 0x000000 0x000000 0x1000 0x1000 R E 0x4000\n",
        "  LOAD 0x004000 0x004000 0x004000 0x1000 0x1000 RW  0x10000\n",
        "  LOAD 0x014000 0x014000 0x014000 0x1000 0x1000 R   align 2**14\n"
    );
    assert!(evaluate_android_ndk_gate(good_multi, &["arm64-v8a"]).is_ok());

    // Font license manifest: comment spoof and copyleft rejected.
    assert!(evaluate_font_license_manifest("# BSD-3-Clause\nspdx = \"MIT\"\n").is_err());
    assert!(evaluate_font_license_manifest("spdx = \"GPL-3.0\"\n# BSD-3-Clause\n").is_err());
    assert!(
        evaluate_font_license_manifest("spdx = \"BSD-3-Clause\"\nfamily = \"Go Mono\"\n").is_ok()
    );
}

#[cfg(unix)]
#[test]
fn uds_mutual_peer_auth_round_trip_and_rejections() {
    use srx_drive::{DriveRequest, DriveUdsClient, DriveUdsServer};
    use srx_icons::theme::ThemeId;
    use srx_ui::{DesktopShell, HeadlessDesktopBackend};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-drv-h-{}-{nanos}", std::process::id()));
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("create_dir_all failed: {e}");
    }
    if let Err(e) = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)) {
        panic!("chmod 0700 failed: {e}");
    }
    let sock_path = dir.join("d.sock");
    let sock_str = match sock_path.to_str() {
        Some(s) => s.to_owned(),
        None => panic!("non-utf8 socket path"),
    };

    // Refuse symlink/regular file path.
    let reg = dir.join("reg");
    if let Err(e) = fs::write(&reg, b"x") {
        panic!("write reg failed: {e}");
    }
    if let Some(reg_str) = reg.to_str() {
        assert!(matches!(
            DriveUdsServer::bind(reg_str),
            Err(DriveError::ForbiddenTransport(_))
        ));
    }

    let server = match DriveUdsServer::bind(&sock_str) {
        Ok(s) => s,
        Err(e) => panic!("bind failed: {e}"),
    };
    let handle = thread::spawn(move || {
        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            false,
            ThemeId::SharbhDark,
        );
        server.serve_one(&mut shell)
    });
    let resp = DriveUdsClient::send(
        &sock_str,
        &DriveRequest {
            opcode: DriveOpcode::Ping.as_u16(),
            payload: Vec::new(),
        },
    );
    let served = handle.join();
    let _ = fs::remove_dir_all(&dir);
    match resp {
        Ok(r) => {
            assert!(r.ok);
            assert_eq!(r.payload, b"pong");
        }
        Err(e) => panic!("client send failed: {e}"),
    }
    assert!(matches!(served, Ok(Ok(DriveOpcode::Ping))));
}

#[test]
fn deep_drive_invisible_toml_escapes_vmrss_ndk_font_and_cli_hardening() {
    use srx_drive::{
        HardwareTierMetadata, W5GateInput, evaluate_forbidden_linkage, evaluate_w5_gate,
        parse_proc_status_vmrss_bytes,
    };
    use std::process::Command;

    // Invisible format chars rejected in endpoint, DriveResponse, and metadata.
    let guard = DriveTransportGuard::new();
    for bad in [
        "/tmp/srx\u{200B}.sock",
        "/tmp/srx\u{FEFF}.sock",
        "/tmp/srx\u{E0001}.sock",
    ] {
        assert!(matches!(
            guard.validate_endpoint(bad),
            Err(DriveError::ForbiddenTransport(_))
        ));
    }

    // Contradictory ok=true + error=Some rejected on decode.
    let contradictory = DriveResponse {
        opcode: DriveOpcode::Ping.as_u16(),
        ok: true,
        payload: Vec::new(),
        error: Some("err".to_owned()),
    };
    let enc_contra = match contradictory.encode() {
        Ok(b) => b,
        Err(e) => panic!("encode contradictory failed: {e}"),
    };
    assert!(matches!(
        DriveResponse::decode(&enc_contra),
        Err(DriveError::Codec(_))
    ));

    let invis_err = DriveResponse {
        opcode: DriveOpcode::Ping.as_u16(),
        ok: false,
        payload: Vec::new(),
        error: Some("boom\u{200B}x".to_owned()),
    };
    let enc_invis = match invis_err.encode() {
        Ok(b) => b,
        Err(e) => panic!("encode invis_err failed: {e}"),
    };
    assert!(matches!(
        DriveResponse::decode(&enc_invis),
        Err(DriveError::Codec(_))
    ));

    let invis_meta = r#"{"tier":"ci-software","os":"linux","arch":"x86_64","cpu_cores":4,"gpu_backend":"headless","software_fallback":true,"is_4k_display":false,"rustc_version":"1.92.0","git_rev":"abc\u200b123"}"#;
    assert!(matches!(
        HardwareTierMetadata::parse_json(invis_meta),
        Err(DriveError::Surface(_))
    ));
    let huge_cores = r#"{"tier":"ci-software","os":"linux","arch":"x86_64","cpu_cores":99999,"gpu_backend":"headless","software_fallback":true,"is_4k_display":false,"rustc_version":"1.92.0","git_rev":"abc123"}"#;
    assert!(matches!(
        HardwareTierMetadata::parse_json(huge_cores),
        Err(DriveError::Surface(_))
    ));

    // Invisible chars stripped before forbidden web/linkage scans.
    let w5 = match evaluate_w5_gate(&W5GateInput {
        payload_bytes: b"<header></header><main>canvas2d</main>".to_vec(),
        bundle_text: "<header></header><main>canvas2d w\u{200B}gpu</main>".to_owned(),
        gpu_lost_count: 2,
        failover_elapsed_ms: 50,
    }) {
        Ok(r) => r,
        Err(e) => panic!("w5 eval failed: {e}"),
    };
    assert!(!w5.passed);
    assert_eq!(w5.forbidden_tokens_found, vec!["wgpu".to_owned()]);
    assert!(evaluate_forbidden_linkage("libweb\u{200B}kit2gtk-4.1.so").is_err());

    // Release exclusion catches dotted, renamed subtable, workspace.dependencies, spaced header, and \uXXXX escape.
    for manifest in [
        "[dependencies]\nsrx-drive.workspace = true\n",
        "[dependencies]\nfoo.package = \"srx-drive\"\n",
        "[dependencies.foo]\npackage = \"srx-drive\"\n",
        "[workspace.dependencies]\nsrx-drive = \"0.0.1\"\n",
        "[dependencies . \"srx-drive\"]\nworkspace = true\n",
        "[dependencies]\n\"\\u0073rx-drive\" = \"0.0.1\"\n",
    ] {
        assert_eq!(
            evaluate_release_exclusion(&[("srx-ui", manifest)]),
            Err(vec!["srx-ui".to_owned()]),
            "expected rejection for manifest:\n{manifest}"
        );
    }

    // Repo config overrides catches [[array-of-tables]], \uXXXX escapes, and commas inside quoted inline table values.
    assert!(matches!(
        evaluate_repo_config_overrides("[[allowed_hosts]]\nhost = \"*\"\n"),
        Err(v) if v == vec!["allowed_hosts".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("\"\\u0061uto_approve\" = true\n"),
        Err(v) if v == vec!["auto_approve".to_owned()]
    ));
    assert!(matches!(
        evaluate_repo_config_overrides("policy = { note = \"a,b\", auto_approve = true }\n"),
        Err(v) if v == vec!["auto_approve".to_owned()]
    ));

    // Font license manifest rejects unrelated field spoof and invisible-split OFL.
    assert!(evaluate_font_license_manifest("family = \"BSD-3-Clause\"\nspdx = \"MIT\"\n").is_err());
    assert!(evaluate_font_license_manifest("spdx = \"O\u{200B}FL-1.1\"\n").is_err());
    assert!(
        evaluate_font_license_manifest("spdx = \"BSD-3-Clause\"\nfamily = \"Go Mono\"\n").is_ok()
    );

    // VmRSS parser rejects non-kB units.
    assert_eq!(parse_proc_status_vmrss_bytes("VmRSS:\t1024 MB\n"), None);
    assert_eq!(
        parse_proc_status_vmrss_bytes("VmRSS:\t1024 kB\n"),
        Some(1024 * 1024)
    );

    // Android NDK gate rejects absurd 2**exp, legacy armeabi, and invisible ABI chars.
    let huge_align = "  LOAD 0x0 0x0 0x0 0x1000 0x1000 R E align 2**999\n";
    assert!(evaluate_android_ndk_gate(huge_align, &["arm64-v8a"]).is_err());
    let good_align = "  LOAD 0x0 0x0 0x0 0x1000 0x1000 R E align 2**14\n";
    assert!(evaluate_android_ndk_gate(good_align, &["arm64-v8a", "armeabi"]).is_err());
    assert!(evaluate_android_ndk_gate(good_align, &["arm64-v8a\u{200B}"]).is_err());

    // CLI rejects extra arg on smoke and sanitizes ANSI/ZWSP from stderr.
    let output = match Command::new(env!("CARGO_BIN_EXE_srx-drive"))
        .args(["smoke", "--ex\x1b[31mtra\u{200B}"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("spawn srx-drive failed: {e}"),
    };
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains('\x1b'), "ESC leaked in stderr: {stderr:?}");
    assert!(
        !stderr.contains('\u{200B}'),
        "ZWSP leaked in stderr: {stderr:?}"
    );
}

#[cfg(unix)]
#[test]
fn uds_server_drop_does_not_unlink_replacement_socket() {
    use srx_drive::{DriveRequest, DriveUdsClient, DriveUdsServer};
    use srx_icons::theme::ThemeId;
    use srx_ui::{DesktopShell, HeadlessDesktopBackend};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = format!(
        "/tmp/srx-drv-ino-{}-{}",
        std::process::id(),
        nanos % 1_000_000
    );
    let _ = fs::remove_dir_all(&dir);
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("create_dir_all failed: {e}");
    }
    if let Err(e) = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)) {
        panic!("chmod 0700 failed: {e}");
    }
    let sock_str = format!("{dir}/d.sock");

    let server1 = match DriveUdsServer::bind(&sock_str) {
        Ok(s) => s,
        Err(e) => panic!("bind server1 failed: {e}"),
    };
    if let Err(e) = fs::remove_file(&sock_str) {
        panic!("remove_file failed: {e}");
    }
    let server2 = match DriveUdsServer::bind(&sock_str) {
        Ok(s) => s,
        Err(e) => panic!("bind server2 failed: {e}"),
    };
    // Dropping server1 must NOT remove server2's replacement socket inode.
    drop(server1);
    assert!(std::path::Path::new(&sock_str).exists());

    let handle = thread::spawn(move || {
        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            false,
            ThemeId::SharbhDark,
        );
        server2.serve_one(&mut shell)
    });
    let resp = DriveUdsClient::send(
        &sock_str,
        &DriveRequest {
            opcode: DriveOpcode::Ping.as_u16(),
            payload: Vec::new(),
        },
    );
    let served = handle.join();
    let _ = fs::remove_dir_all(&dir);
    match resp {
        Ok(r) => {
            assert!(r.ok);
            assert_eq!(r.payload, b"pong");
        }
        Err(e) => panic!("client send to server2 failed: {e}"),
    }
    assert!(matches!(served, Ok(Ok(DriveOpcode::Ping))));
}
