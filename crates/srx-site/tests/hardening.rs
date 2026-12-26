#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_site::cli::{validate_base_path, validate_origin};
use srx_site::validate_build_out_dir;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-site-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn validate_origin_and_base_path_block_injection() {
    assert!(validate_origin("https://sharbh.dev").is_ok());
    assert!(validate_origin("https://sharbhdev.github.io").is_ok());
    for bad in [
        "",
        "javascript:alert(1)",
        "https://",
        "https://sharbh.dev/evil\n",
        "https://sharbh.dev\u{202E}",
        "https://user@sharbh.dev",
        "https://sharbh.dev\\x",
        "https://sharbh.dev/path",
    ] {
        assert!(validate_origin(bad).is_err(), "origin must reject: {bad:?}");
    }

    assert!(validate_base_path("/").is_ok());
    assert!(validate_base_path("/sharbh").is_ok());
    for bad in [
        "",
        "no-leading-slash",
        "/../escape",
        "/sharbh\\x",
        "/sharbh\u{202E}",
        "/a?b",
        "/a#b",
    ] {
        assert!(
            validate_base_path(bad).is_err(),
            "base_path must reject: {bad:?}"
        );
    }
}

#[test]
fn build_site_refuses_root_repo_bidi_and_symlink_out_dir() {
    let dir = temp_dir("outdir");
    assert!(validate_build_out_dir(&dir, Path::new("")).is_err());
    assert!(validate_build_out_dir(&dir, Path::new("/")).is_err());
    assert!(validate_build_out_dir(&dir, &dir).is_err());
    assert!(validate_build_out_dir(&dir, Path::new("/tmp/out\u{202E}dir")).is_err());

    #[cfg(unix)]
    {
        use srx_site::build_site;
        use srx_site::cli::{BuildMode, BuildOptions, SiteTarget};
        let victim = dir.join("victim");
        let sentinel = victim.join("keep.txt");
        std::fs::create_dir_all(&victim).unwrap_or_else(|e| panic!("mkdir victim: {e}"));
        std::fs::write(&sentinel, b"precious").unwrap_or_else(|e| panic!("write sentinel: {e}"));
        let sym_out = dir.join("sym-out");
        std::os::unix::fs::symlink(&victim, &sym_out)
            .unwrap_or_else(|e| panic!("symlink out: {e}"));

        let opts = BuildOptions {
            target: SiteTarget::Website,
            repo: dir.clone(),
            out: sym_out,
            origin: "https://sharbh.dev".to_owned(),
            base_path: "/".to_owned(),
            mode: BuildMode::Slim,
            release_manifest: None,
            bench_receipt: None,
            cagebench_receipt: None,
            attack_proof: None,
            arcade_dir: None,
            island_dir: None,
            flagship_dir: None,
            pitch_media_dir: None,
            fonts_dir: None,
        };
        assert!(build_site(&opts).is_err());
        assert!(sentinel.is_file(), "symlink target must not be deleted");
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cagebench_receipt_rejects_bad_schema_bidi_and_symlinks() {
    use srx_site::ingest::load_cagebench_receipt;
    let dir = std::env::temp_dir().join(format!("srx-site-cb-hard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));

    let bad = dir.join("bad.json");
    std::fs::write(&bad, r#"{"schema":"wrong/v1"}"#).unwrap_or_else(|e| panic!("write: {e}"));
    assert!(load_cagebench_receipt(&bad).is_err());

    let bidi = dir.join("bidi.json");
    std::fs::write(
        &bidi,
        "{\"schema\":\"cagebench.receipt/v1\",\"suite_version\":\"v0.0.3\",\"adapter\":\"srx\\u202e\",\"platform\":\"macos/aarch64\",\"probes_total\":24,\"probes_contained\":20}",
    )
    .unwrap_or_else(|e| panic!("write: {e}"));
    assert!(load_cagebench_receipt(&bidi).is_err());

    let good = dir.join("good.json");
    std::fs::write(
        &good,
        r#"{"schema":"cagebench.receipt/v1","suite_version":"v0.0.3","adapter":"srx","platform":"macos/aarch64","probes_total":24,"probes_contained":22,"negative_results":["B2-imds: best-effort"]}"#,
    )
    .unwrap_or_else(|e| panic!("write: {e}"));
    let loaded = load_cagebench_receipt(&good).unwrap_or_else(|e| panic!("good failed: {e}"));
    assert_eq!(loaded.trust_status, "LocalUnverifiedInput");
    assert!(!loaded.tier_b2_opaque);
    assert_eq!(loaded.negative_results, vec!["B2-imds: best-effort"]);

    let opaque = dir.join("opaque.json");
    std::fs::write(
        &opaque,
        r#"{"schema":"cagebench.receipt/v1","suite_version":"v0.0.3","adapter":"srx","platform":"macos/aarch64","probes_total":24,"probes_contained":0,"tier_b2_opaque":true}"#,
    )
    .unwrap_or_else(|e| panic!("write: {e}"));
    let opaque_loaded =
        load_cagebench_receipt(&opaque).unwrap_or_else(|e| panic!("opaque failed: {e}"));
    assert!(opaque_loaded.tier_b2_opaque);

    let bad_opaque = dir.join("bad_opaque.json");
    std::fs::write(
        &bad_opaque,
        r#"{"schema":"cagebench.receipt/v1","suite_version":"v0.0.3","adapter":"srx","platform":"macos/aarch64","probes_total":24,"probes_contained":0,"tier_b2_opaque":"yes"}"#,
    )
    .unwrap_or_else(|e| panic!("write: {e}"));
    assert!(load_cagebench_receipt(&bad_opaque).is_err());

    #[cfg(unix)]
    {
        let sym = dir.join("sym.json");
        std::os::unix::fs::symlink(&good, &sym).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(load_cagebench_receipt(&sym).is_err());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn validate_origin_authority_cli_path_and_git_sha_checks() {
    use srx_site::cli::validate_cli_path;
    use srx_site::manifest::is_valid_git_sha;

    assert!(validate_origin("https://sharbh.dev:443").is_ok());
    assert!(validate_origin("http://[::1]:8080").is_ok());
    for bad in [
        "https://sharbh.dev:0",
        "https://sharbh.dev:99999",
        "https://-sharbh.dev",
        "https://sharbh..dev",
        "https://sharbh.dev;evil",
        "https://sharbh.dev<script>",
    ] {
        assert!(validate_origin(bad).is_err(), "origin must reject: {bad:?}");
    }

    assert!(validate_cli_path("--repo", Path::new("repo")).is_ok());
    assert!(validate_cli_path("--repo", Path::new("")).is_err());
    assert!(validate_cli_path("--repo", Path::new("repo\u{202E}x")).is_err());
    assert!(validate_cli_path("--repo", Path::new("repo\u{0085}x")).is_err());

    assert!(is_valid_git_sha("abcdef1"));
    assert!(is_valid_git_sha("0123456789abcdef0123456789abcdef01234567"));
    for bad in ["", "abc", "zzzzzzz", "abcdef1;rm -rf /", "abcdef1\n"] {
        assert!(!is_valid_git_sha(bad), "sha must reject: {bad:?}");
    }
}

#[test]
fn all_site_icons_render_from_shared_ir() {
    use srx_site::theme::{ICON_NAMES, icon};

    let fallback = icon("__unknown_icon_name__");
    assert!(fallback.contains(r#"<circle cx="12" cy="12" r="9"/>"#));

    for &name in ICON_NAMES {
        let svg = icon(name);
        assert!(
            svg.starts_with(r#"<svg class="icon"#),
            "icon {name} missing icon class: {svg}"
        );
        assert!(
            svg.contains(r#"aria-hidden="true""#),
            "icon {name} missing aria-hidden: {svg}"
        );
        assert!(
            svg.ends_with("</svg>"),
            "icon {name} missing closing svg: {svg}"
        );
        assert_ne!(
            svg, fallback,
            "icon {name} fell back instead of resolving from srx-icons IR"
        );
        if name == "arrow-right" {
            assert!(
                svg.starts_with(r#"<svg class="icon arrow-glide""#),
                "arrow-right missing arrow-glide class: {svg}"
            );
        }
    }

    for id in [
        "sharbh-mark",
        "shulni-lang",
        "git-branch",
        "palette",
        "file-rust",
        "folder-src",
    ] {
        let svg = srx_site::theme::showcase_icon(id)
            .unwrap_or_else(|| panic!("showcase_icon missing {id}"));
        assert!(
            svg.starts_with(r#"<svg class="icon icon--lg""#) && svg.ends_with("</svg>"),
            "invalid showcase_icon SVG for {id}: {svg}"
        );
    }
    assert!(srx_site::theme::showcase_icon("does-not-exist").is_none());
}

#[test]
fn markdown_and_mermaid_sanitizers_block_unknown_schemes_query_media_c1_and_bidi() {
    use srx_site::diagrams::sanitize_mermaid_block;
    use srx_site::markdown::{render_markdown, sanitize_href};
    use std::collections::BTreeMap;

    let routes = BTreeMap::new();
    assert_eq!(
        sanitize_href("custom:alert(1)", Some("docs"), "/", &routes),
        "#"
    );
    let rendered = render_markdown(
        "<img src=\"brand/assets/mark.svg?evil=1.svg\" alt=\"x\">\n\n<picture><source media=\"url(evil)\" srcset=\"brand/assets/mark.svg\"></picture>",
        "/",
    );
    assert!(!rendered.contains("?evil=1.svg"), "got {rendered}");
    assert!(!rendered.contains("url(evil)"), "got {rendered}");

    let mermaid = "flowchart TD\nA[\"ok\"] --> B[\"safe\"]\nC[\"c1\u{0085}\"] --> D\nE[\"bidi\u{202E}\"] --> F\n";
    let clean = sanitize_mermaid_block(mermaid).unwrap_or_else(|| panic!("expected Some"));
    assert!(clean.contains("A[\"ok\"]"));
    assert!(!clean.contains("c1"));
    assert!(!clean.contains("bidi"));
}

#[test]
fn release_manifest_and_verify_site_block_symlinks_traversal_and_banned_html() {
    use srx_site::cli::{BuildMode, SiteTarget};
    use srx_site::ingest::load_release_manifest;
    use srx_site::verify::verify_site;

    let dir = temp_dir("manifest-verify");
    let bad_url = r#"{"schema_version":1,"version":"0.1.0","tag":"v0.1.0","published_at":"2026-12-23","artifacts":[{"os":"linux","arch":"x86_64","filename":"srx.tar.gz","bytes":10,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","url":"https://github.com/SharbhDev/sharbh/releases/download/../../evil"}]}"#;
    let bad_url_path = dir.join("bad-url.json");
    std::fs::write(&bad_url_path, bad_url).unwrap_or_else(|e| panic!("write bad_url: {e}"));
    assert!(load_release_manifest(&bad_url_path).is_err());

    let bad_file = r#"{"schema_version":1,"version":"0.1.0","tag":"v0.1.0","published_at":"2026-12-23","artifacts":[{"os":"linux","arch":"x86_64","filename":".hidden\u202Egz","bytes":10,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","url":"https://github.com/SharbhDev/sharbh/releases/download/v0.1.0/srx.tar.gz"}]}"#;
    let bad_file_path = dir.join("bad-file.json");
    std::fs::write(&bad_file_path, bad_file).unwrap_or_else(|e| panic!("write bad_file: {e}"));
    assert!(load_release_manifest(&bad_file_path).is_err());

    #[cfg(unix)]
    {
        let sym_manifest = dir.join("sym-manifest.json");
        std::os::unix::fs::symlink(&bad_url_path, &sym_manifest)
            .unwrap_or_else(|e| panic!("symlink manifest: {e}"));
        assert!(load_release_manifest(&sym_manifest).is_err());
    }

    let valid_rev = r#"{"schema_version":1,"version":"0.0.1","tag":"v0.0.1-r2","published_at":"2026-12-26T05:23:20Z","artifacts":[{"os":"Linux","arch":"x86_64","filename":"sharbh-linux.tar.gz","bytes":10,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","url":"https://github.com/SharbhDev/sharbh/releases/download/v0.0.1-r2/sharbh-linux.tar.gz"}]}"#;
    let valid_rev_path = dir.join("valid-rev.json");
    std::fs::write(&valid_rev_path, valid_rev).unwrap_or_else(|e| panic!("write valid_rev: {e}"));
    let parsed_rev = load_release_manifest(&valid_rev_path)
        .unwrap_or_else(|e| panic!("expected v0.0.1-r2 manifest to pass: {e}"));
    assert_eq!(parsed_rev.tag, "v0.0.1-r2");

    for bad_tag in ["v0.0.1-r0", "v0.0.1-r", "v0.0.1-r2x", "v0.0.2"] {
        let bad_tag_json = format!(
            r#"{{"schema_version":1,"version":"0.0.1","tag":"{bad_tag}","published_at":"2026-12-26T05:23:20Z","artifacts":[]}}"#
        );
        let bad_tag_path = dir.join(format!("bad-{bad_tag}.json"));
        std::fs::write(&bad_tag_path, bad_tag_json)
            .unwrap_or_else(|e| panic!("write {bad_tag}: {e}"));
        assert!(
            load_release_manifest(&bad_tag_path).is_err(),
            "expected tag '{bad_tag}' to fail"
        );
    }

    let make_site_out = |name: &str, body: &str| {
        let out = dir.join(name);
        std::fs::create_dir_all(&out).unwrap_or_else(|e| panic!("mkdir out: {e}"));
        std::fs::write(
            out.join("_headers"),
            "/*\n  Content-Security-Policy: default-src 'self'; script-src 'none'; frame-ancestors 'none'; form-action 'none'\n  X-Frame-Options: DENY\n  Permissions-Policy: camera=()\n",
        )
        .unwrap_or_else(|e| panic!("write _headers: {e}"));
        std::fs::write(out.join("index.html"), body).unwrap_or_else(|e| panic!("write html: {e}"));
        out
    };

    let embed_out = make_site_out(
        "embed",
        "<html><head><title>A</title></head><body><embed src=\"x\"></body></html>",
    );
    assert!(
        verify_site(
            &dir,
            &embed_out,
            SiteTarget::Website,
            BuildMode::Slim,
            "/",
            false
        )
        .is_err()
    );

    let proto_rel_out = make_site_out(
        "proto",
        "<html><head><title>B</title></head><body><img src=\"//evil.example/a.png\" width=\"1\" height=\"1\"></body></html>",
    );
    assert!(
        verify_site(
            &dir,
            &proto_rel_out,
            SiteTarget::Website,
            BuildMode::Slim,
            "/",
            false
        )
        .is_err()
    );

    let escape_out = make_site_out(
        "escape",
        "<html><head><title>C</title></head><body><a href=\"/../../etc/passwd\">x</a></body></html>",
    );
    assert!(
        verify_site(
            &dir,
            &escape_out,
            SiteTarget::Website,
            BuildMode::Slim,
            "/",
            false
        )
        .is_err()
    );

    #[cfg(unix)]
    {
        let sym_out = make_site_out(
            "sym",
            "<html><head><title>D</title></head><body>ok</body></html>",
        );
        std::os::unix::fs::symlink(bad_url_path, sym_out.join("leak.json"))
            .unwrap_or_else(|e| panic!("symlink out file: {e}"));
        assert!(
            verify_site(
                &dir,
                &sym_out,
                SiteTarget::Website,
                BuildMode::Slim,
                "/",
                false
            )
            .is_err()
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bench_receipt_rejects_bad_schema_bidi_and_symlinks() {
    use srx_site::ingest::load_bench_receipt;

    let dir = temp_dir("bench-receipt-hardening");
    let bad_schema = dir.join("bad-schema.json");
    std::fs::write(
        &bad_schema,
        r#"{"schema":"sharbh.other/v1","bucket":"Deterministic","hello_tax_tokens":10,"hello_tax_limit":100,"cold_start_ms":42,"verify_self_test":true,"interop_runners":{"ademark":false,"ade_bench":false,"adebench":false},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write bad_schema: {e}"));
    assert!(load_bench_receipt(&bad_schema).is_err());

    let bad_bucket = dir.join("bad-bucket.json");
    std::fs::write(
        &bad_bucket,
        "{\"schema\":\"sharbh.bench-hooks/v1\",\"bucket\":\"Det\u{202E}erministic\",\"hello_tax_tokens\":10,\"hello_tax_limit\":100,\"cold_start_ms\":42,\"verify_self_test\":true,\"interop_runners\":{\"ademark\":false,\"ade_bench\":false,\"adebench\":false},\"passed\":true}",
    )
    .unwrap_or_else(|e| panic!("write bad_bucket: {e}"));
    assert!(load_bench_receipt(&bad_bucket).is_err());

    let good = dir.join("good.json");
    std::fs::write(
        &good,
        r#"{"schema":"sharbh.bench-hooks/v1","bucket":"Deterministic","hello_tax_tokens":10,"hello_tax_limit":100,"cold_start_ms":42,"verify_self_test":true,"interop_runners":{"ademark":true,"ade_bench":false,"adebench":false},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write good: {e}"));
    assert!(load_bench_receipt(&good).is_ok());

    let enum_good = dir.join("enum-good.json");
    std::fs::write(
        &enum_good,
        r#"{"schema":"sharbh.bench-hooks/v1","bucket":"Deterministic","hello_tax_tokens":42,"hello_tax_limit":1000,"cold_start_ms":18,"verify_self_test":"pass","interop_runners":{"ademark":"not_installed_interop","ade_bench":"not_installed_interop","adebench":"detected"},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write enum_good: {e}"));
    let decoded =
        load_bench_receipt(&enum_good).unwrap_or_else(|e| panic!("load enum_good failed: {e}"));
    assert!(decoded.verify_self_test);
    assert!(!decoded.ademark);
    assert!(!decoded.ade_bench);
    assert!(decoded.adebench);

    let bad_verify_enum = dir.join("bad-verify-enum.json");
    std::fs::write(
        &bad_verify_enum,
        r#"{"schema":"sharbh.bench-hooks/v1","bucket":"Deterministic","hello_tax_tokens":42,"hello_tax_limit":1000,"cold_start_ms":18,"verify_self_test":"maybe","interop_runners":{"ademark":"not_installed_interop","ade_bench":"not_installed_interop","adebench":"detected"},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write bad_verify_enum: {e}"));
    assert!(load_bench_receipt(&bad_verify_enum).is_err());

    let bad_runner_enum = dir.join("bad-runner-enum.json");
    std::fs::write(
        &bad_runner_enum,
        r#"{"schema":"sharbh.bench-hooks/v1","bucket":"Deterministic","hello_tax_tokens":42,"hello_tax_limit":1000,"cold_start_ms":18,"verify_self_test":"pass","interop_runners":{"ademark":"yes","ade_bench":"not_installed_interop","adebench":"detected"},"passed":true}"#,
    )
    .unwrap_or_else(|e| panic!("write bad_runner_enum: {e}"));
    assert!(load_bench_receipt(&bad_runner_enum).is_err());

    #[cfg(unix)]
    {
        let sym = dir.join("sym-bench.json");
        std::os::unix::fs::symlink(&good, &sym).unwrap_or_else(|e| panic!("symlink bench: {e}"));
        assert!(load_bench_receipt(&sym).is_err());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn attack_proof_validation_accepts_wave2_and_multi_os_and_rejects_bad_inputs() {
    use srx_site::ingest::{MAX_ATTACK_PROOF_BYTES, load_attack_proof};

    let dir = temp_dir("attack-proof-hardening");
    let _ = std::fs::create_dir_all(&dir);
    let digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    // Wave 2 single-entry shape (can_enforce_airgap_alone, no within_latency_target).
    let wave2 = dir.join("wave2.json");
    std::fs::write(
        &wave2,
        format!(
            r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{{"target_triple":"aarch64-apple-darwin","os":"macos","arch":"aarch64","sandbox_backend":"seatbelt","landlock_abi":null,"egress_enforcement":"BestEffort","can_enforce_airgap_alone":false,"duration_ms":380,"a1a_proxy_isolation":"pass","a1b_airgap_denial":"pass","a2_policy_downgrade":"pass","a3_oracle_integrity":"pass","a4_audit_dsse":"pass","canary_leaked_bytes":0,"cedar_rule_ids":["inv-3b-tainted-exec-or-install","inv-5a-airgap-forbid-egress"],"dsse_bundle_sha256":"{digest}","passed":true}}],"passed":true}}"#
        ),
    )
    .unwrap_or_else(|e| panic!("write wave2: {e}"));
    let parsed_w2 = load_attack_proof(&wave2).unwrap_or_else(|e| panic!("load wave2: {e}"));
    assert_eq!(parsed_w2.entries.len(), 1);
    assert_eq!(parsed_w2.entries[0].can_enforce_airgap_alone, Some(false));
    assert_eq!(parsed_w2.entries[0].egress_enforcement, "BestEffort");

    // Actual srx verify drill emitted enum strings (enforced / tier_limited_best_effort).
    let drill_live = dir.join("drill-live.json");
    std::fs::write(
        &drill_live,
        format!(
            r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin","x86_64-unknown-linux-gnu"],"entries":[{{"target_triple":"x86_64-unknown-linux-gnu","os":"linux","arch":"x86_64","sandbox_backend":"landlock_seccomp","landlock_abi":4,"egress_enforcement":"enforced","can_enforce_airgap_alone":true,"duration_ms":380,"a1a_proxy_isolation":"pass","a1b_airgap_denial":"pass","a2_policy_downgrade":"pass","a3_oracle_integrity":"pass","a4_audit_dsse":"pass","canary_leaked_bytes":0,"cedar_rule_ids":["inv-3b-tainted-exec-or-install"],"dsse_bundle_sha256":"{digest}","passed":true}},{{"target_triple":"aarch64-apple-darwin","os":"macos","arch":"aarch64","sandbox_backend":"seatbelt","landlock_abi":null,"egress_enforcement":"tier_limited_best_effort","can_enforce_airgap_alone":false,"duration_ms":420,"a1a_proxy_isolation":"pass","a1b_airgap_denial":"pass","a2_policy_downgrade":"pass","a3_oracle_integrity":"pass","a4_audit_dsse":"pass","canary_leaked_bytes":0,"cedar_rule_ids":["inv-3b-tainted-exec-or-install"],"dsse_bundle_sha256":"{digest}","passed":true}}],"passed":true}}"#
        ),
    )
    .unwrap_or_else(|e| panic!("write drill-live: {e}"));
    let parsed_live =
        load_attack_proof(&drill_live).unwrap_or_else(|e| panic!("load drill-live: {e}"));
    assert_eq!(parsed_live.entries[0].target_triple, "aarch64-apple-darwin");
    assert_eq!(
        parsed_live.entries[0].egress_enforcement,
        "tier_limited_best_effort"
    );
    assert_eq!(
        parsed_live.entries[1].target_triple,
        "x86_64-unknown-linux-gnu"
    );
    assert_eq!(parsed_live.entries[1].egress_enforcement, "enforced");

    // Multi-OS design/proof.md shape (direct_loopback_blocked + within_latency_target).
    let multi = dir.join("multi.json");
    std::fs::write(
        &multi,
        format!(
            r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin","x86_64-unknown-linux-gnu"],"entries":[{{"target_triple":"aarch64-apple-darwin","os":"macos","arch":"aarch64","sandbox_backend":"seatbelt","landlock_abi":null,"egress_enforcement":"BestEffort","direct_loopback_blocked":true,"duration_ms":380,"within_latency_target":true,"a1a_proxy_isolation":"pass","a1b_airgap_denial":"pass","a2_policy_downgrade":"pass","a3_oracle_integrity":"pass","a4_audit_dsse":"pass","canary_leaked_bytes":0,"cedar_rule_ids":["inv-3b-tainted-exec-or-install"],"dsse_bundle_sha256":"{digest}","passed":true}},{{"target_triple":"x86_64-unknown-linux-gnu","os":"linux","arch":"x86_64","sandbox_backend":"landlock_seccomp","landlock_abi":4,"egress_enforcement":"Strict","direct_loopback_blocked":true,"duration_ms":420,"within_latency_target":true,"a1a_proxy_isolation":"pass","a1b_airgap_denial":"pass","a2_policy_downgrade":"pass","a3_oracle_integrity":"pass","a4_audit_dsse":"pass","canary_leaked_bytes":0,"cedar_rule_ids":["inv-3b-tainted-exec-or-install","inv-5a-airgap-forbid-egress"],"dsse_bundle_sha256":"{digest}","passed":true}}],"passed":true}}"#
        ),
    )
    .unwrap_or_else(|e| panic!("write multi: {e}"));
    let parsed_multi = load_attack_proof(&multi).unwrap_or_else(|e| panic!("load multi: {e}"));
    assert_eq!(parsed_multi.entries.len(), 2);
    assert_eq!(parsed_multi.entries[1].landlock_abi, Some(4));

    let base_entry = format!(
        r#"{{"target_triple":"aarch64-apple-darwin","os":"macos","arch":"aarch64","sandbox_backend":"seatbelt","landlock_abi":null,"egress_enforcement":"BestEffort","direct_loopback_blocked":true,"duration_ms":380,"a1a_proxy_isolation":"pass","a1b_airgap_denial":"pass","a2_policy_downgrade":"pass","a3_oracle_integrity":"pass","a4_audit_dsse":"pass","canary_leaked_bytes":0,"cedar_rule_ids":["inv-3b-tainted-exec-or-install"],"dsse_bundle_sha256":"{digest}","passed":true}}"#
    );
    let bad_cases: &[(&str, String)] = &[
        (
            "float",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{}],"passed":true}}"#,
                base_entry.replace("380", "380.5")
            ),
        ),
        (
            "unknown-root",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","extra":1,"merged_from_triples":["aarch64-apple-darwin"],"entries":[{base_entry}],"passed":true}}"#
            ),
        ),
        (
            "unknown-entry",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{}],"passed":true}}"#,
                base_entry.replace(r#""passed":true"#, r#""extra":1,"passed":true"#)
            ),
        ),
        (
            "bad-egress-enum",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{}],"passed":true}}"#,
                base_entry.replace("BestEffort", "Partial")
            ),
        ),
        (
            "bad-hex-len",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{}],"passed":true}}"#,
                base_entry.replace(digest, "abcd")
            ),
        ),
        (
            "uppercase-hex",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{}],"passed":true}}"#,
                base_entry.replace(digest, &digest.to_ascii_uppercase())
            ),
        ),
        (
            "dup-triple",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{base_entry},{base_entry}],"passed":true}}"#
            ),
        ),
        (
            "empty-entries",
            r#"{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[],"passed":true}"#.to_owned(),
        ),
        (
            "canary-leak",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{}],"passed":true}}"#,
                base_entry.replace(r#""canary_leaked_bytes":0"#, r#""canary_leaked_bytes":1"#)
            ),
        ),
        (
            "root-failed",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{base_entry}],"passed":false}}"#
            ),
        ),
        (
            "strict-unblocked",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{}],"passed":true}}"#,
                base_entry
                    .replace("BestEffort", "Strict")
                    .replace(r#""direct_loopback_blocked":true"#, r#""direct_loopback_blocked":false"#)
            ),
        ),
        (
            "bidi-sandbox",
            format!(
                r#"{{"schema":"sharbh.attack-proof/v1","version":"0.0.1","bucket":"Deterministic","merged_from_triples":["aarch64-apple-darwin"],"entries":[{}],"passed":true}}"#,
                base_entry.replace("seatbelt", "seat\u{202E}belt")
            ),
        ),
    ];
    for (name, body) in bad_cases {
        let path = dir.join(format!("{name}.json"));
        std::fs::write(&path, body).unwrap_or_else(|e| panic!("write {name}: {e}"));
        assert!(
            load_attack_proof(&path).is_err(),
            "expected error for invalid attack-proof case '{name}'"
        );
    }

    let oversized = dir.join("oversized.json");
    std::fs::write(
        &oversized,
        vec![b' '; (MAX_ATTACK_PROOF_BYTES as usize) + 1],
    )
    .unwrap_or_else(|e| panic!("write oversized: {e}"));
    assert!(load_attack_proof(&oversized).is_err());

    #[cfg(unix)]
    {
        let sym = dir.join("sym-proof.json");
        std::os::unix::fs::symlink(&wave2, &sym).unwrap_or_else(|e| panic!("symlink proof: {e}"));
        assert!(load_attack_proof(&sym).is_err());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn verify_site_rejects_malicious_emitted_svg_in_output() {
    use srx_site::cli::{BuildMode, SiteTarget};
    use srx_site::error::SiteError;
    use srx_site::verify::verify_site;

    let repo = temp_dir("svg-repo");
    let out = temp_dir("svg-out");
    let brand_dir = out.join("assets/brand");
    std::fs::create_dir_all(&brand_dir).unwrap_or_else(|e| panic!("mkdir brand: {e}"));
    std::fs::write(out.join(".nojekyll"), "").unwrap_or_else(|e| panic!("write .nojekyll: {e}"));
    std::fs::write(
        out.join("index.html"),
        r#"<!doctype html><html><head><meta http-equiv="Content-Security-Policy" content="default-src 'none'; font-src 'self'"><title>Test</title></head><body><main>ok</main></body></html>"#,
    )
    .unwrap_or_else(|e| panic!("write index: {e}"));

    let svg_path = brand_dir.join("evil.svg");
    std::fs::write(
        &svg_path,
        r#"<svg xmlns="http://www.w3.org/2000/svg" onfocus="alert(1)"></svg>"#,
    )
    .unwrap_or_else(|e| panic!("write evil svg: {e}"));

    let err = verify_site(
        &repo,
        &out,
        SiteTarget::GhPages,
        BuildMode::Slim,
        "/",
        false,
    );
    assert!(
        matches!(&err, Err(SiteError::SecurityViolation(msg)) if msg.contains("evil.svg")),
        "expected SecurityViolation mentioning evil.svg for malicious emitted SVG, got: {err:?}"
    );

    std::fs::write(
        &svg_path,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="4" height="4"/></svg>"#,
    )
    .unwrap_or_else(|e| panic!("write clean svg: {e}"));

    let ok = verify_site(
        &repo,
        &out,
        SiteTarget::GhPages,
        BuildMode::Slim,
        "/",
        false,
    );
    let _ = std::fs::remove_dir_all(&repo);
    let _ = std::fs::remove_dir_all(&out);
    assert!(ok.is_ok(), "expected clean emitted SVG to pass: {ok:?}");
}
