#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI integration tests for the `srx demo` alias over `srx verify drill`.

use std::path::PathBuf;
use std::process::Command;

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");

fn empty_temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-demo-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn demo_help_matches_verify_drill_flags() {
    let demo_out = Command::new(SRX_BIN)
        .args(["demo", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --help failed: {e}"));
    let drill_out = Command::new(SRX_BIN)
        .args(["verify", "drill", "--help"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx verify drill --help failed: {e}"));

    assert!(
        demo_out.status.success(),
        "demo --help failed: {}",
        String::from_utf8_lossy(&demo_out.stderr)
    );
    assert!(
        drill_out.status.success(),
        "verify drill --help failed: {}",
        String::from_utf8_lossy(&drill_out.stderr)
    );

    let demo_help = String::from_utf8_lossy(&demo_out.stdout);
    let drill_help = String::from_utf8_lossy(&drill_out.stdout);

    for flag in [
        "--bin-dir",
        "--out",
        "--keep-evidence",
        "--card",
        "--live",
        "--share-url",
        "--report",
        "--lab",
        "--json",
    ] {
        assert!(
            demo_help.contains(flag),
            "demo --help missing {flag}:\n{demo_help}"
        );
        assert!(
            drill_help.contains(flag),
            "verify drill --help missing {flag}:\n{drill_help}"
        );
    }
    assert!(
        demo_help.contains("srx verify drill"),
        "demo --help must mention srx verify drill:\n{demo_help}"
    );
}

#[test]
fn demo_delegates_to_verify_drill_missing_bin_dir_error() {
    let dir = empty_temp_dir("missing-bin");

    let demo_out = Command::new(SRX_BIN)
        .args(["demo", "--bin-dir"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo failed: {e}"));
    let drill_out = Command::new(SRX_BIN)
        .args(["verify", "drill", "--bin-dir"])
        .arg(&dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx verify drill failed: {e}"));

    let _ = std::fs::remove_dir_all(&dir);

    assert!(
        !demo_out.status.success(),
        "srx demo must fail without sibling binaries"
    );
    assert!(
        !drill_out.status.success(),
        "srx verify drill must fail without sibling binaries"
    );

    let demo_err = String::from_utf8_lossy(&demo_out.stderr);
    let drill_err = String::from_utf8_lossy(&drill_out.stderr);
    assert!(
        demo_err.contains("missing sibling binary 'srx-proxy'"),
        "unexpected srx demo stderr: {demo_err}"
    );
    assert_eq!(
        demo_err, drill_err,
        "srx demo stderr must match srx verify drill"
    );
}

#[test]
fn demo_lab_org_mdm_and_optical_run_offline_without_sibling_bins() {
    let org_out = Command::new(SRX_BIN)
        .args(["demo", "--lab", "org-mdm", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --lab org-mdm failed: {e}"));
    assert!(
        org_out.status.success(),
        "demo --lab org-mdm failed: {}",
        String::from_utf8_lossy(&org_out.stderr)
    );
    let org_json = String::from_utf8_lossy(&org_out.stdout);
    assert!(org_json.contains("\"lab\": \"org-mdm\""));
    assert!(org_json.contains("\"provenance\": \"Local Engine · Lab Fixture\""));
    assert!(org_json.contains("\"passed\": true"));

    let opt_out = Command::new(SRX_BIN)
        .args(["demo", "--lab", "optical", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --lab optical failed: {e}"));
    assert!(
        opt_out.status.success(),
        "demo --lab optical failed: {}",
        String::from_utf8_lossy(&opt_out.stderr)
    );
    let opt_json = String::from_utf8_lossy(&opt_out.stdout);
    assert!(opt_json.contains("\"lab\": \"optical\""));
    assert!(opt_json.contains("\"tamper_detected\": true"));
    assert!(opt_json.contains("\"passed\": true"));

    let bad_mix = Command::new(SRX_BIN)
        .args(["demo", "--lab", "org-mdm", "--share-url"])
        .output()
        .unwrap_or_else(|e| panic!("spawn invalid --lab mix failed: {e}"));
    assert!(!bad_mix.status.success());
    assert!(String::from_utf8_lossy(&bad_mix.stderr).contains("--lab cannot be combined"));

    let empty = empty_temp_dir("missing-llm");
    let gram_out = Command::new(SRX_BIN)
        .args(["demo", "--lab", "grammar", "--bin-dir"])
        .arg(&empty)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --lab grammar failed: {e}"));
    let _ = std::fs::remove_dir_all(&empty);
    assert!(!gram_out.status.success());
    let gram_json = String::from_utf8_lossy(&gram_out.stdout);
    assert!(gram_json.contains("\"lab\": \"grammar\""));
    assert!(gram_json.contains("\"status\": \"Blocked_MissingPrereq\""));
    assert!(gram_json.contains("\"passed\": false"));
    assert!(gram_json.contains("--features local-infer"));

    let scrub_out = Command::new(SRX_BIN)
        .args(["demo", "--lab", "scrub", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --lab scrub failed: {e}"));
    assert!(
        scrub_out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&scrub_out.stderr)
    );
    let scrub_json = String::from_utf8_lossy(&scrub_out.stdout);
    assert!(scrub_json.contains("\"lab\": \"scrub\""));
    assert!(scrub_json.contains("\"inv16e_policy_write_no_receipt_denied\": true"));
    assert!(scrub_json.contains("\"inv16f_secrets_read_unattested_denied\": true"));
    assert!(scrub_json.contains("\"passed\": true"));

    let fin_out = Command::new(SRX_BIN)
        .args(["demo", "--lab", "finops", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --lab finops failed: {e}"));
    assert!(
        fin_out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&fin_out.stderr)
    );
    let fin_json = String::from_utf8_lossy(&fin_out.stdout);
    assert!(fin_json.contains("\"lab\": \"finops\""));
    assert!(fin_json.contains("\"signature_verified\": true"));
    assert!(fin_json.contains("\"tamper_rejected\": true"));
    assert!(fin_json.contains("\"passed\": true"));

    let empty_wasm = empty_temp_dir("missing-wasm");
    let ptc_out = Command::new(SRX_BIN)
        .args(["demo", "--lab", "ptc", "--bin-dir"])
        .arg(&empty_wasm)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --lab ptc failed: {e}"));
    let _ = std::fs::remove_dir_all(&empty_wasm);
    assert!(!ptc_out.status.success());
    let ptc_json = String::from_utf8_lossy(&ptc_out.stdout);
    assert!(ptc_json.contains("\"lab\": \"ptc\""));
    assert!(ptc_json.contains("\"status\": \"Blocked_MissingPrereq\""));
    assert!(ptc_json.contains("\"passed\": false"));
}

#[test]
fn demo_pack_writes_offline_zero_js_bundle_and_rejects_conflicts() {
    let pack_dir = empty_temp_dir("compliance-pack");
    let conflict = Command::new(SRX_BIN)
        .args(["demo", "--pack"])
        .arg(&pack_dir)
        .args(["--lab", "finops"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --pack conflict failed: {e}"));
    assert!(!conflict.status.success());

    let out = Command::new(SRX_BIN)
        .args(["demo", "--pack"])
        .arg(&pack_dir)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx demo --pack failed: {e}"));
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"schema\": \"sharbh.compliance-pack/v1\""));
    assert!(stdout.contains("\"provenance\": \"Local Demo Pack · Ephemeral Key\""));
    assert!(stdout.contains("\"passed\": true"));

    let manifest_raw = std::fs::read_to_string(pack_dir.join("pack-manifest.json"))
        .unwrap_or_else(|e| panic!("read pack-manifest.json: {e}"));
    assert!(manifest_raw.contains("\"passed\": true"));

    for bad_pack in [
        format!("{}/bad\u{3164}pack", pack_dir.display()),
        format!("{}/bad\u{E0001}pack", pack_dir.display()),
    ] {
        let bad_out = Command::new(SRX_BIN)
            .args(["demo", "--pack", &bad_pack])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx demo --pack bad path failed: {e}"));
        assert!(
            !bad_out.status.success(),
            "must reject invisible char in --pack path: {bad_pack}"
        );
    }

    #[cfg(unix)]
    {
        let link_root = empty_temp_dir("pack-sym-parent");
        let real_dir = link_root.join("real");
        let sym_dir = link_root.join("link");
        let _ = std::fs::create_dir_all(&real_dir);
        let sym_res = std::os::unix::fs::symlink(&real_dir, &sym_dir);
        assert!(sym_res.is_ok(), "create symlink failed: {sym_res:?}");
        let nested_pack = sym_dir.join("nested").join("pack");
        let sym_out = Command::new(SRX_BIN)
            .args(["demo", "--pack"])
            .arg(&nested_pack)
            .output()
            .unwrap_or_else(|e| panic!("spawn srx demo --pack nested symlink failed: {e}"));
        let _ = std::fs::remove_dir_all(&link_root);
        assert!(
            !sym_out.status.success(),
            "must reject nested symlink ancestor in --pack path"
        );
    }

    let expected = [
        "finops.dsse.json",
        "approval-toctou.dsse.json",
        "vault-scrub.json",
        "pqc-status.json",
        "verifying-key.hex",
        "pack-manifest.json",
        "index.html",
    ];
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir_mode = std::fs::metadata(&pack_dir)
            .unwrap_or_else(|e| panic!("stat pack_dir: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(dir_mode, 0o700, "pack dir must be 0700");
    }
    for name in expected {
        let p = pack_dir.join(name);
        assert!(p.is_file(), "missing pack file: {name}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let f_mode = std::fs::metadata(&p)
                .unwrap_or_else(|e| panic!("stat {name}: {e}"))
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(f_mode, 0o600, "{name} must be 0600");
        }
    }
    let html = std::fs::read_to_string(pack_dir.join("index.html"))
        .unwrap_or_else(|e| panic!("read index.html: {e}"));
    let lower = html.to_ascii_lowercase();
    assert!(lower.contains("<meta http-equiv=\"content-security-policy\""));
    assert!(!lower.contains("<script"));
    assert!(html.contains("Local Demo Pack · Ephemeral Key"));
    let _ = std::fs::remove_dir_all(&pack_dir);
}

#[test]
fn demo_rejects_unsupported_card_extension_and_traversal() {
    for bad_path in ["/tmp/proof.jpg", "../proof.png"] {
        let out = Command::new(SRX_BIN)
            .args(["demo", "--card", bad_path])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx demo --card {bad_path} failed: {e}"));
        assert!(!out.status.success(), "--card {bad_path} must be rejected");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("card path"),
            "unexpected stderr for {bad_path}: {stderr}"
        );
    }
}

#[test]
fn demo_rejects_unsupported_report_extension_and_traversal() {
    for bad_path in ["/tmp/report.htm", "/tmp/report.svg", "../report.html"] {
        let out = Command::new(SRX_BIN)
            .args(["demo", "--report", bad_path])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx demo --report {bad_path} failed: {e}"));
        assert!(
            !out.status.success(),
            "--report {bad_path} must be rejected"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("report path"),
            "unexpected stderr for {bad_path}: {stderr}"
        );
    }
}
