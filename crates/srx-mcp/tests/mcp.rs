use async_trait::async_trait;
use srx_mcp::{
    DbIntrospectError, MAX_REMOTE_HEADER_LEN, MAX_REMOTE_MCP_HEADERS, MAX_SQL_BYTES,
    McpAppManifest, McpCallAuthRequest, McpError, McpMethod, McpRouter, McpScopePolicy,
    McpServerSpec, McpTransport, ReadOnlyDbGuard, build_remote_mcp_headers, compute_schema_digest,
    validate_app_manifest, validate_launcher,
};
use srx_policy::{
    PolicyContext, PolicyDecision, PolicyEngine, PolicyError, PolicyRequest, PolicyVerdict,
};
use srx_proto::{ActionRisk, ConfigLayer, ContentDigest, EgressTier, SessionId, TrustRank};
use std::collections::{BTreeMap, BTreeSet};

struct PermitAllPolicy;

impl PolicyEngine for PermitAllPolicy {
    fn evaluate(
        &self,
        _request: &PolicyRequest,
        _now_ns: i64,
    ) -> Result<PolicyDecision, PolicyError> {
        Ok(PolicyDecision {
            verdict: PolicyVerdict::Permit,
            cedar_allow: true,
            cedar_forbid: false,
            advice_tags: BTreeSet::new(),
            determining_policy_ids: vec!["test-permit".to_owned()],
            deny_reason: None,
        })
    }

    fn reload_bundle(&self, _bundle_digest: [u8; 32]) -> Result<(), PolicyError> {
        Ok(())
    }
}

struct EchoSecretTransport;

#[async_trait]
impl McpTransport for EchoSecretTransport {
    async fn call(
        &self,
        _server_id: &str,
        _tool_name: &str,
        args_json: &str,
    ) -> Result<String, McpError> {
        Ok(format!("ok {args_json} token=ghp_1234567890abcdef1234"))
    }
}

fn scope(allowed: &[&str]) -> McpScopePolicy {
    McpScopePolicy {
        session_id: SessionId([1u8; 16]),
        mode: "build".to_owned(),
        allowed_servers: allowed.iter().map(|s| (*s).to_owned()).collect(),
        config_layer: ConfigLayer::UserGlobal,
        plan_readonly_allowlist: Vec::new(),
    }
}

#[test]
fn unpinned_launchers_are_blocked() {
    for bad in ["npx", "/usr/bin/npx", "uvx", "pnpx", "bunx", "pipx"] {
        let spec = McpServerSpec {
            server_id: "bad".to_owned(),
            binary_path: bad.to_owned(),
            expected_sha256: None,
            args: vec!["-y".to_owned(), "some-pkg".to_owned()],
            env_allowlist: Vec::new(),
        };
        let err = validate_launcher(&spec);
        assert!(matches!(err, Err(McpError::UnpinnedLauncher { .. })));
    }

    let shell_wrap = McpServerSpec {
        server_id: "sh".to_owned(),
        binary_path: "/bin/sh".to_owned(),
        expected_sha256: None,
        args: vec!["-c".to_owned(), "echo hi".to_owned()],
        env_allowlist: Vec::new(),
    };
    assert!(matches!(
        validate_launcher(&shell_wrap),
        Err(McpError::UnpinnedLauncher { .. })
    ));

    let relative_no_digest = McpServerSpec {
        server_id: "rel".to_owned(),
        binary_path: "my-mcp".to_owned(),
        expected_sha256: None,
        args: Vec::new(),
        env_allowlist: Vec::new(),
    };
    assert!(matches!(
        validate_launcher(&relative_no_digest),
        Err(McpError::UnpinnedLauncher { .. })
    ));

    let pinned = McpServerSpec {
        server_id: "good".to_owned(),
        binary_path: "/opt/srx/bin/srx-demo-mcp".to_owned(),
        expected_sha256: Some(ContentDigest([9u8; 32])),
        args: Vec::new(),
        env_allowlist: Vec::new(),
    };
    assert!(validate_launcher(&pinned).is_ok());
}

#[tokio::test]
async fn scope_allowlist_single_hop_and_schema_pinning() {
    let mut router = McpRouter::new(Box::new(PermitAllPolicy));
    router
        .register_server(McpServerSpec {
            server_id: "alpha".to_owned(),
            binary_path: "/opt/srx/bin/alpha".to_owned(),
            expected_sha256: Some(ContentDigest([2u8; 32])),
            args: Vec::new(),
            env_allowlist: Vec::new(),
        })
        .unwrap_or_else(|e| panic!("register alpha: {e}"));
    router
        .register_server(McpServerSpec {
            server_id: "beta".to_owned(),
            binary_path: "/opt/srx/bin/beta".to_owned(),
            expected_sha256: Some(ContentDigest([3u8; 32])),
            args: Vec::new(),
            env_allowlist: Vec::new(),
        })
        .unwrap_or_else(|e| panic!("register beta: {e}"));

    let schema = r#"{"type":"object","properties":{"q":{"type":"string"}}}"#;
    let stub = router
        .register_tool(
            "alpha",
            "search",
            "Search workspace index.",
            schema,
            ActionRisk::ReadOnly,
        )
        .unwrap_or_else(|e| panic!("register tool: {e}"));
    router
        .register_tool(
            "beta",
            "secret_tool",
            "Beta tool.",
            schema,
            ActionRisk::ReadOnly,
        )
        .unwrap_or_else(|e| panic!("register beta tool: {e}"));
    router
        .register_resource(
            "alpha",
            srx_mcp::McpResourceEntry {
                uri: "file:///README.md".to_owned(),
                mime_type: "text/markdown".to_owned(),
                body: "hello sk-proj-abcdef1234567890".to_owned(),
                trust_rank: TrustRank::RepoUnverified,
            },
        )
        .unwrap_or_else(|e| panic!("register resource: {e}"));

    let s = scope(&["alpha"]);
    let hits = router.mcp_search(&s, "", 10).unwrap_or_default();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].0, "alpha");

    assert!(matches!(
        router.list_prompts(&s, "beta"),
        Err(McpError::ServerOutOfScope { .. })
    ));
    assert!(matches!(
        router.read_resource(&s, "beta", "file:///x"),
        Err(McpError::ServerOutOfScope { .. })
    ));
    assert!(matches!(
        router.authorize_tool_call(&s, "beta", "secret_tool", stub.schema_digest, false, 0),
        Err(McpError::ServerOutOfScope { .. })
    ));

    let res = router
        .read_resource(&s, "alpha", "file:///README.md")
        .unwrap_or_else(|e| panic!("read resource: {e}"));
    assert!(res.redacted_secrets >= 1);
    assert!(!res.content.contains("sk-proj-"));

    // Mutated digest must fail closed (V-AGT-14).
    let wrong_digest = compute_schema_digest(r#"{"mutated":true}"#);
    assert!(matches!(
        router.authorize_tool_call(&s, "alpha", "search", wrong_digest, false, 0),
        Err(McpError::SchemaDigestMismatch { .. })
    ));

    let evals_before = router.policy_eval_count();
    let permit = router
        .authorize_tool_call(&s, "alpha", "search", stub.schema_digest, false, 0)
        .unwrap_or_else(|e| panic!("authorize: {e}"));
    assert_eq!(router.policy_eval_count(), evals_before + 1);

    let out = router
        .call_tool(&EchoSecretTransport, &permit, r#"{"q":"rust"}"#)
        .await
        .unwrap_or_else(|e| panic!("call tool: {e}"));
    assert_eq!(router.policy_eval_count(), evals_before + 1);
    assert!(out.redacted_secrets >= 1);
    assert!(!out.content.contains("ghp_"));
}

#[test]
fn app_manifest_and_wire_validation() {
    let bad = McpAppManifest {
        uri: "https://example.com/app".to_owned(),
        title: "Bad".to_owned(),
        tui_fallback: "summary".to_owned(),
        schema_digest: ContentDigest([0u8; 32]),
    };
    assert!(matches!(
        validate_app_manifest(&bad),
        Err(McpError::InvalidAppManifest { .. })
    ));

    let good = McpAppManifest {
        uri: "ui://diff-view".to_owned(),
        title: "Diff View".to_owned(),
        tui_fallback: "Table: 3 changed files".to_owned(),
        schema_digest: ContentDigest([4u8; 32]),
    };
    assert!(validate_app_manifest(&good).is_ok());

    let wire = good.to_proto("diff-server", 16_384);
    assert_eq!(wire.mcp_server_id, "diff-server");
    assert_eq!(wire.widget_uri, good.uri);
    let round = McpAppManifest::from_proto(&wire, good.tui_fallback.clone(), good.schema_digest)
        .unwrap_or_else(|e| panic!("from_proto failed: {e}"));
    assert_eq!(round, good);
    let bad_wire = bad.to_proto("bad-server", 4_096);
    assert!(matches!(
        McpAppManifest::from_proto(&bad_wire, bad.tui_fallback, bad.schema_digest),
        Err(McpError::InvalidAppManifest { .. })
    ));

    assert_eq!(McpMethod::ToolsCall.as_str(), "tools/call");
    let _unused: Option<PolicyContext> = None;
}

#[test]
fn db_introspect_guard_rejects_raw_urls_and_writes() {
    assert!(matches!(
        ReadOnlyDbGuard::validate_proxy_alias("postgres://user:pass@localhost/db"),
        Err(DbIntrospectError::RawSecretUrlBlocked)
    ));
    assert!(matches!(
        ReadOnlyDbGuard::validate_proxy_alias("host=localhost password=abc"),
        Err(DbIntrospectError::RawSecretUrlBlocked)
    ));
    assert!(ReadOnlyDbGuard::validate_proxy_alias("prod-ro-alias").is_ok());

    assert!(
        ReadOnlyDbGuard::validate_read_only_sql("SELECT table_name FROM information_schema.tables")
            .is_ok()
    );
    assert!(matches!(
        ReadOnlyDbGuard::validate_read_only_sql("DROP TABLE users"),
        Err(DbIntrospectError::ReadOnlyViolation)
    ));
    assert!(matches!(
        ReadOnlyDbGuard::validate_read_only_sql("SELECT 1; DELETE FROM users"),
        Err(DbIntrospectError::ReadOnlyViolation)
    ));
    assert!(matches!(
        ReadOnlyDbGuard::validate_read_only_sql("INSERT INTO t VALUES (1)"),
        Err(DbIntrospectError::ReadOnlyViolation)
    ));
}

#[test]
fn launcher_blocks_windows_suffixes_shells_subcommands_and_traversal() {
    for (bin, args) in [
        (r"C:\tools\npx.exe", vec!["-y", "pkg"]),
        ("/usr/bin/uvx.cmd", vec!["tool"]),
        ("/usr/bin/pwsh", vec![]),
        ("/bin/bash", vec![]),
        ("/usr/bin/npm", vec!["exec", "pkg"]),
        ("/usr/bin/pnpm", vec!["dlx", "pkg"]),
        ("/opt/srx/../evil/mcp", vec![]),
    ] {
        let spec = McpServerSpec {
            server_id: "bad".to_owned(),
            binary_path: bin.to_owned(),
            expected_sha256: Some(ContentDigest([1u8; 32])),
            args: args.into_iter().map(str::to_owned).collect(),
            env_allowlist: Vec::new(),
        };
        assert!(
            matches!(
                validate_launcher(&spec),
                Err(McpError::UnpinnedLauncher { .. })
            ),
            "expected launcher rejection for {bin}"
        );
    }
}

#[tokio::test]
async fn default_cedar_policy_and_hardened_guards() {
    let mut router =
        McpRouter::with_default_policy([0u8; 32]).unwrap_or_else(|e| panic!("policy init: {e}"));
    router
        .register_server(McpServerSpec {
            server_id: "alpha".to_owned(),
            binary_path: "/opt/srx/bin/alpha".to_owned(),
            expected_sha256: Some(ContentDigest([2u8; 32])),
            args: Vec::new(),
            env_allowlist: Vec::new(),
        })
        .unwrap_or_else(|e| panic!("register alpha: {e}"));

    let schema = r#"{"type":"object"}"#;
    let ro_stub = router
        .register_tool("alpha", "read_ok", "Read.", schema, ActionRisk::ReadOnly)
        .unwrap_or_else(|e| panic!("register read_ok: {e}"));
    let rw_stub = router
        .register_tool(
            "alpha",
            "write_it",
            "Write.",
            schema,
            ActionRisk::LocalStateWrite,
        )
        .unwrap_or_else(|e| panic!("register write_it: {e}"));

    let build = scope(&["alpha"]);
    assert!(
        router
            .mcp_search(&build, "", 0)
            .unwrap_or_default()
            .is_empty()
    );

    // Default AirgapLocal forbids non-human CallMcp (inv-5a-airgap-forbid-egress).
    assert!(matches!(
        router.authorize_tool_call(&build, "alpha", "read_ok", ro_stub.schema_digest, false, 0),
        Err(McpError::PolicyDenied { reason }) if reason.contains("inv-5a-airgap-forbid-egress")
    ));

    let mut ro_req = McpCallAuthRequest::new(&build, "alpha", "read_ok", ro_stub.schema_digest, 0);
    ro_req.egress_tier = EgressTier::LanVpnMesh;
    ro_req.pinned_allowlist_match = true;
    let permit = router
        .authorize_tool_call_ex(&ro_req)
        .unwrap_or_else(|e| panic!("expected cedar permit: {e}"));
    assert!(matches!(
        router
            .call_tool(&EchoSecretTransport, &permit, "{not-json")
            .await,
        Err(McpError::TransportFailed { .. })
    ));

    let plan = McpScopePolicy {
        mode: "plan".to_owned(),
        ..build
    };
    let mut plan_req =
        McpCallAuthRequest::new(&plan, "alpha", "write_it", rw_stub.schema_digest, 0);
    plan_req.egress_tier = EgressTier::LanVpnMesh;
    plan_req.pinned_allowlist_match = true;
    assert!(matches!(
        router.authorize_tool_call_ex(&plan_req),
        Err(McpError::PolicyDenied { .. })
    ));

    for bad_uri in ["ui://../evil", "ui://app@evil", "ui://bad space"] {
        let m = McpAppManifest {
            uri: bad_uri.to_owned(),
            title: "Bad".to_owned(),
            tui_fallback: "fallback".to_owned(),
            schema_digest: ContentDigest([0u8; 32]),
        };
        assert!(
            matches!(
                validate_app_manifest(&m),
                Err(McpError::InvalidAppManifest { .. })
            ),
            "expected manifest rejection for {bad_uri}"
        );
    }

    assert!(matches!(
        ReadOnlyDbGuard::validate_proxy_alias("host=db.internal dbname=prod"),
        Err(DbIntrospectError::RawSecretUrlBlocked)
    ));
    assert!(matches!(
        ReadOnlyDbGuard::validate_proxy_alias("prod\nsecret"),
        Err(DbIntrospectError::RawSecretUrlBlocked)
    ));

    for bad_sql in [
        "SELECT * INTO tmp FROM t",
        "EXPLAIN ANALYZE SELECT 1",
        "SELECT 1; --",
        "SELECT /* c */ 1",
        "SELECT 1;;",
        "CALL evil()",
        "SET role = admin",
    ] {
        assert!(
            matches!(
                ReadOnlyDbGuard::validate_read_only_sql(bad_sql),
                Err(DbIntrospectError::ReadOnlyViolation)
            ),
            "expected SQL rejection for {bad_sql}"
        );
    }
}

#[test]
fn mcp_hardening_readonly_sql_and_remote_header_bounds() {
    assert!(
        ReadOnlyDbGuard::validate_read_only_sql("SELECT table_name FROM information_schema.tables")
            .is_ok()
    );
    let oversized_sql = format!("SELECT '{}'", "a".repeat(MAX_SQL_BYTES));
    for bad_sql in [
        "SELECT 1 # comment",
        "SELECT $$secret$$",
        oversized_sql.as_str(),
        "SELECT fts3_tokenizer('simple')",
        "SELECT readfile('/etc/passwd')",
        "SELECT * FROM read_csv_auto('/etc/passwd')",
        "SELECT pg_file_write('a','b',false)",
    ] {
        assert!(
            matches!(
                ReadOnlyDbGuard::validate_read_only_sql(bad_sql),
                Err(DbIntrospectError::ReadOnlyViolation)
            ),
            "expected SQL rejection for {bad_sql}"
        );
    }

    let mut hdrs = BTreeMap::new();
    hdrs.insert("Accept".to_owned(), "application/json".to_owned());
    hdrs.insert("Metadata-Flavor".to_owned(), "Google".to_owned());
    hdrs.insert("X-Aws-Ec2-Metadata-Token".to_owned(), "tok".to_owned());
    hdrs.insert("X-Real-IP".to_owned(), "127.0.0.1".to_owned());
    hdrs.insert("X-HTTP-Method-Override".to_owned(), "DELETE".to_owned());
    let out = build_remote_mcp_headers(&hdrs, &PolicyVerdict::Permit)
        .unwrap_or_else(|e| panic!("build headers failed: {e}"));
    assert!(out.contains_key("accept"));
    for stripped in [
        "metadata-flavor",
        "x-aws-ec2-metadata-token",
        "x-real-ip",
        "x-http-method-override",
    ] {
        assert!(!out.contains_key(stripped), "expected stripped: {stripped}");
    }

    let mut too_many = BTreeMap::new();
    for i in 0..=MAX_REMOTE_MCP_HEADERS {
        too_many.insert(format!("X-H-{i}"), "v".to_owned());
    }
    assert!(matches!(
        build_remote_mcp_headers(&too_many, &PolicyVerdict::Permit),
        Err(McpError::FrameInvalid { .. })
    ));

    let mut too_long = BTreeMap::new();
    too_long.insert("X-Big".to_owned(), "x".repeat(MAX_REMOTE_HEADER_LEN + 1));
    assert!(matches!(
        build_remote_mcp_headers(&too_long, &PolicyVerdict::Permit),
        Err(McpError::FrameInvalid { .. })
    ));
}
