#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live UDS end-to-end tests for the Phase-1 Enterprise pilot CLI-to-daemon flow.

#[cfg(unix)]
mod unix_enterprise_e2e_tests {
    use serde_json::Value;
    use srx_kernel::{
        AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, ChangeId, OutboxSeq,
    };
    use srx_proto::{
        AuditExportReq, AuditExportResp, AutonomyMode, CMD_AUDIT_EXPORT, CMD_DIAG_BUNDLE, CMD_PING,
        DiagBundleDto, EgressTier, LocalRpcClient, SandboxTier, SocketPlane,
    };
    use srx_store::AuditStore;
    use srxd::{DaemonConfig, DaemonRuntime, DaemonStatus, server::serve_daemon};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::sync::Notify;
    use uuid::Uuid;

    const CANARY_OPENAI: &str = "sk-proj-e2ePilotSecretCanary9876543210abcdef";
    const CANARY_GITHUB: &str = "ghp_e2ePilotSecretCanary1234567890abcdef";

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        // Keep path well under macOS 104-byte sockaddr_un sun_path limit.
        let dir = std::env::temp_dir().join(format!("se-{tag}-{:x}", nanos & 0xFFFF_FFFF_FFFF));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn is_lower_sha256_hex(value: &str) -> bool {
        value.len() == 64
            && value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }

    fn hex_lower(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            out.push_str(&format!("{b:02x}"));
        }
        out
    }

    fn find_srx_bin() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        for ancestor in exe.ancestors() {
            let candidate = ancestor.join("srx");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }

    fn seed_canary_audit_row(state_dir: &Path, change_id: ChangeId) -> TestResult {
        let db_path = state_dir.join("srx-audit.db");
        let change_hex = hex_lower(&change_id.0);
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        store.append_idempotent(&AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "pilot-e2e-agent".to_owned(),
            payload_jcs: format!(
                r#"{{"change_id":"{change_hex}","openai":"{CANARY_OPENAI}","gh":"{CANARY_GITHUB}"}}"#
            ),
            created_ns: 1_000_000,
        })?;
        Ok(())
    }

    async fn wait_for_client_sock(
        sock: &Path,
        server_task: &mut tokio::task::JoinHandle<Result<(), srxd::DaemonError>>,
    ) -> TestResult {
        for _ in 0..40 {
            if sock.exists() {
                return Ok(());
            }
            if server_task.is_finished() {
                let res = server_task.await?;
                return Err(format!("serve_daemon exited before binding socket: {res:?}").into());
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        Err(format!("timed out waiting for client socket {}", sock.display()).into())
    }

    #[tokio::test]
    async fn live_uds_enterprise_audit_and_diag_rpc_roundtrip() -> TestResult {
        let base = temp_dir("r")?;
        let state_dir = base.join("s");
        let work_dir = base.join("w");
        fs::create_dir_all(&work_dir)?;

        let rt = Arc::new(DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir,
        ))?);
        seed_canary_audit_row(&state_dir, ChangeId([0x5a; 16]))?;

        let client_sock = rt.client_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let mut server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));

        wait_for_client_sock(&client_sock, &mut server_task).await?;

        let rpc_result = tokio::task::spawn_blocking(move || -> Result<(), String> {
            let mut client = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
                .map_err(|e| format!("connect client: {e}"))?;

            // 1. CMD_PING returns valid 64-hex active policy_bundle_sha256.
            let ping_bytes = client
                .call_raw(CMD_PING, Vec::new())
                .map_err(|e| format!("CMD_PING failed: {e}"))?;
            let status: DaemonStatus = serde_json::from_slice(&ping_bytes)
                .map_err(|e| format!("decode DaemonStatus: {e}"))?;
            if !is_lower_sha256_hex(&status.policy_bundle_sha256) {
                return Err(format!(
                    "invalid policy_bundle_sha256: {}",
                    status.policy_bundle_sha256
                ));
            }

            // 2. CMD_AUDIT_EXPORT (0x0076) verifies hash chains and scrubs secrets.
            let export_req = serde_json::to_vec(&AuditExportReq {
                tables: Vec::new(),
                since_seq: 1,
                until_seq: None,
                change_id_hex: None,
                max_rows: 100,
            })
            .map_err(|e| format!("encode AuditExportReq: {e}"))?;
            let export_bytes = client
                .call_raw(CMD_AUDIT_EXPORT, export_req)
                .map_err(|e| format!("CMD_AUDIT_EXPORT failed: {e}"))?;
            let export_text = String::from_utf8_lossy(&export_bytes);
            if export_text.contains(CANARY_OPENAI) || export_text.contains(CANARY_GITHUB) {
                return Err("CMD_AUDIT_EXPORT leaked canary secret".to_owned());
            }
            let export: AuditExportResp = serde_json::from_slice(&export_bytes)
                .map_err(|e| format!("decode AuditExportResp: {e}"))?;
            if export.tables.is_empty() || export.rows.is_empty() {
                return Err(format!(
                    "expected non-empty audit tables and rows (tables={}, rows={})",
                    export.tables.len(),
                    export.rows.len()
                ));
            }

            // 3. CMD_DIAG_BUNDLE (0x0077) matches active digest and scrubs secrets.
            let diag_bytes = client
                .call_raw(CMD_DIAG_BUNDLE, Vec::new())
                .map_err(|e| format!("CMD_DIAG_BUNDLE failed: {e}"))?;
            let diag_text = String::from_utf8_lossy(&diag_bytes);
            if diag_text.contains(CANARY_OPENAI) || diag_text.contains(CANARY_GITHUB) {
                return Err("CMD_DIAG_BUNDLE leaked canary secret".to_owned());
            }
            let diag: DiagBundleDto = serde_json::from_slice(&diag_bytes)
                .map_err(|e| format!("decode DiagBundleDto: {e}"))?;
            if !diag.audit_db_present || !diag.audit_chain_ok {
                return Err(format!(
                    "expected healthy audit db in diag bundle (present={}, chain_ok={})",
                    diag.audit_db_present, diag.audit_chain_ok
                ));
            }
            if diag.policy_bundle_sha256 != status.policy_bundle_sha256 {
                return Err(format!(
                    "policy_bundle_sha256 mismatch (diag={}, status={})",
                    diag.policy_bundle_sha256, status.policy_bundle_sha256
                ));
            }
            Ok(())
        })
        .await?;

        shutdown.notify_waiters();
        let _ = server_task.await?;
        let _ = fs::remove_dir_all(&base);
        rpc_result.map_err(|e| e.into())
    }

    #[tokio::test]
    async fn live_cli_to_daemon_enterprise_pilot_cuj_e2e() -> TestResult {
        let Some(srx_bin) = find_srx_bin() else {
            println!("SKIP: sibling srx binary not built (run `cargo build -p srx --bin srx`).");
            return Ok(());
        };

        let base = temp_dir("c")?;
        let state_dir = base.join("s");
        let work_dir = base.join("w");
        fs::create_dir_all(&work_dir)?;

        let rt = Arc::new(DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir,
        ))?);
        seed_canary_audit_row(&state_dir, ChangeId([0x7c; 16]))?;

        let client_sock = rt.client_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let mut server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));

        wait_for_client_sock(&client_sock, &mut server_task).await?;

        let base_t = base.clone();
        let state_dir_t = state_dir.clone();
        let cli_result = tokio::task::spawn_blocking(move || -> Result<(), String> {
            // 1. srx audit report --via-daemon --state-dir <dir> --json
            let rep_out = Command::new(&srx_bin)
                .args(["audit", "report", "--via-daemon", "--state-dir"])
                .arg(&state_dir_t)
                .args(["--json"])
                .output()
                .map_err(|e| format!("spawn audit report: {e}"))?;
            if !rep_out.status.success() {
                return Err(format!(
                    "audit report --via-daemon failed: {}",
                    String::from_utf8_lossy(&rep_out.stderr)
                ));
            }
            let rep_text = String::from_utf8_lossy(&rep_out.stdout);
            if rep_text.contains(CANARY_OPENAI) || rep_text.contains(CANARY_GITHUB) {
                return Err("audit report --via-daemon leaked canary secret".to_owned());
            }
            let rep_json: Value = serde_json::from_slice(&rep_out.stdout)
                .map_err(|e| format!("decode audit report json: {e}"))?;
            if rep_json["source"] != "daemon" {
                return Err(format!(
                    "expected source=daemon, got {}",
                    rep_json["source"]
                ));
            }
            if rep_json["audit_db_present"] != true || rep_json["audit_chain_ok"] != true {
                return Err(format!(
                    "expected healthy audit flags in report: {rep_json}"
                ));
            }
            let digest = rep_json["policy_bundle_sha256"]
                .as_str()
                .ok_or_else(|| "missing policy_bundle_sha256".to_owned())?;
            if !is_lower_sha256_hex(digest) {
                return Err(format!("invalid policy_bundle_sha256: {digest}"));
            }

            // 2. srx diag bundle --via-daemon --state-dir <dir> --out <diag.json>
            let diag_path = base_t.join("diag.json");
            let diag_out = Command::new(&srx_bin)
                .args(["diag", "bundle", "--via-daemon", "--state-dir"])
                .arg(&state_dir_t)
                .args(["--out"])
                .arg(&diag_path)
                .output()
                .map_err(|e| format!("spawn diag bundle: {e}"))?;
            if !diag_out.status.success() {
                return Err(format!(
                    "diag bundle --via-daemon failed: {}",
                    String::from_utf8_lossy(&diag_out.stderr)
                ));
            }
            let diag_mode = fs::metadata(&diag_path)
                .map_err(|e| format!("stat diag.json: {e}"))?
                .permissions()
                .mode()
                & 0o777;
            if diag_mode != 0o600 {
                return Err(format!("expected diag.json mode 0600, got {diag_mode:o}"));
            }
            let diag_raw =
                fs::read_to_string(&diag_path).map_err(|e| format!("read diag.json: {e}"))?;
            if diag_raw.contains(CANARY_OPENAI) || diag_raw.contains(CANARY_GITHUB) {
                return Err("diag.json leaked canary secret".to_owned());
            }
            let diag_json: Value =
                serde_json::from_str(&diag_raw).map_err(|e| format!("decode diag.json: {e}"))?;
            if diag_json["audit_chain_ok"] != true {
                return Err(format!("expected audit_chain_ok=true in diag: {diag_json}"));
            }

            // 3. srx audit export --via-daemon --format dsse-bundle --signing-key <key> --out <proof.json>
            let key_path = base_t.join("pilot-ed25519.seed");
            fs::write(&key_path, "37".repeat(32)).map_err(|e| format!("write signing key: {e}"))?;
            fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600))
                .map_err(|e| format!("chmod signing key: {e}"))?;

            let proof_path = base_t.join("proof.json");
            let exp_out = Command::new(&srx_bin)
                .args(["audit", "export", "--via-daemon", "--state-dir"])
                .arg(&state_dir_t)
                .args(["--format", "dsse-bundle", "--signing-key"])
                .arg(&key_path)
                .args(["--key-id", "pilot-e2e", "--out"])
                .arg(&proof_path)
                .output()
                .map_err(|e| format!("spawn audit export: {e}"))?;
            if !exp_out.status.success() {
                return Err(format!(
                    "audit export --via-daemon failed: {}",
                    String::from_utf8_lossy(&exp_out.stderr)
                ));
            }
            let proof_raw =
                fs::read_to_string(&proof_path).map_err(|e| format!("read proof.json: {e}"))?;
            if proof_raw.contains(CANARY_OPENAI) || proof_raw.contains(CANARY_GITHUB) {
                return Err("proof.json leaked canary secret".to_owned());
            }
            let proof_json: Value =
                serde_json::from_str(&proof_raw).map_err(|e| format!("decode proof.json: {e}"))?;
            if proof_json["offline_only"] != true {
                return Err(format!("expected offline_only=true: {proof_json}"));
            }
            if proof_json["envelope"]["payloadType"] != "application/vnd.in-toto+json" {
                return Err(format!(
                    "unexpected DSSE payloadType: {}",
                    proof_json["envelope"]["payloadType"]
                ));
            }
            let vk_hex = proof_json["verifying_key_hex"]
                .as_str()
                .ok_or_else(|| "missing verifying_key_hex".to_owned())?
                .to_owned();

            // 4. srx audit verify-bundle <proof.json> --verifying-key-hex <vk> --json
            let ver_out = Command::new(&srx_bin)
                .args(["audit", "verify-bundle"])
                .arg(&proof_path)
                .args(["--verifying-key-hex", &vk_hex, "--json"])
                .output()
                .map_err(|e| format!("spawn audit verify-bundle: {e}"))?;
            if !ver_out.status.success() {
                return Err(format!(
                    "audit verify-bundle failed: {}",
                    String::from_utf8_lossy(&ver_out.stderr)
                ));
            }
            let ver_json: Value = serde_json::from_slice(&ver_out.stdout)
                .map_err(|e| format!("decode verify-bundle json: {e}"))?;
            if ver_json["ok"] != true || ver_json["pinned_key_verified"] != true {
                return Err(format!("unexpected verify-bundle output: {ver_json}"));
            }
            let row_count = ver_json["exported_row_count"]
                .as_u64()
                .ok_or_else(|| "missing exported_row_count".to_owned())?;
            if row_count < 1 {
                return Err(format!("expected exported_row_count >= 1, got {row_count}"));
            }
            Ok(())
        })
        .await?;

        shutdown.notify_waiters();
        let _ = server_task.await?;
        let _ = fs::remove_dir_all(&base);
        cli_result.map_err(|e| e.into())
    }

    struct StubMdmLoader(String);

    impl srx_kernel::MdmPolicyLoader for StubMdmLoader {
        fn load_org_policy(&self) -> Result<Option<String>, srx_kernel::KernelError> {
            Ok(Some(self.0.clone()))
        }
    }

    #[tokio::test]
    async fn live_cli_to_daemon_org_mdm_advisory_and_tamper_e2e() -> TestResult {
        let Some(srx_bin) = find_srx_bin() else {
            println!("SKIP: sibling srx binary not built (run `cargo build -p srx --bin srx`).");
            return Ok(());
        };

        let base = temp_dir("m")?;
        let state_dir = base.join("s");
        let work_dir = base.join("w");
        fs::create_dir_all(&work_dir)?;

        let mdm_json = r#"{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal"}"#;
        let expected_mdm_sha = srx_policy::sha256_hex_lower(mdm_json.as_bytes());
        let adv_bytes = b"srx-advisory-e2e-fixture-v1";
        let expected_adv_sha = srx_policy::sha256_hex_lower(adv_bytes);

        let rt = Arc::new(DaemonRuntime::open_with_mdm(
            DaemonConfig::zero_config(state_dir.clone(), work_dir),
            &StubMdmLoader(mdm_json.to_owned()),
        )?);
        let expected_policy_sha = rt.status()?.policy_bundle_sha256;
        fs::write(state_dir.join("srx-advisory.db"), adv_bytes)?;
        seed_canary_audit_row(&state_dir, ChangeId([0x9e; 16]))?;

        let client_sock = rt.client_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let mut server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));

        wait_for_client_sock(&client_sock, &mut server_task).await?;

        let base_t = base.clone();
        let state_dir_t = state_dir.clone();
        let cli_result = tokio::task::spawn_blocking(move || -> Result<(), String> {
            // 1. srx audit report --via-daemon surfaces active OrgMdm, advisory DB, and axes.
            let rep_out = Command::new(&srx_bin)
                .args(["audit", "report", "--via-daemon", "--state-dir"])
                .arg(&state_dir_t)
                .args(["--json"])
                .output()
                .map_err(|e| format!("spawn audit report: {e}"))?;
            if !rep_out.status.success() {
                return Err(format!(
                    "audit report --via-daemon failed: {}",
                    String::from_utf8_lossy(&rep_out.stderr)
                ));
            }
            let rep_json: Value = serde_json::from_slice(&rep_out.stdout)
                .map_err(|e| format!("decode audit report json: {e}"))?;
            let expected_autonomy = serde_json::to_value(AutonomyMode::Manual)
                .map_err(|e| format!("encode AutonomyMode: {e}"))?;
            let expected_sandbox = serde_json::to_value(SandboxTier::Tier1MicroVm)
                .map_err(|e| format!("encode SandboxTier: {e}"))?;
            let expected_egress = serde_json::to_value(EgressTier::AirgapLocal)
                .map_err(|e| format!("encode EgressTier: {e}"))?;
            if rep_json["source"] != "daemon"
                || rep_json["org_mdm_active"] != true
                || rep_json["org_mdm_sha256"] != expected_mdm_sha
                || rep_json["advisory_db_sha256"] != expected_adv_sha
                || rep_json["policy_bundle_sha256"] != expected_policy_sha
                || rep_json["autonomy_mode"] != expected_autonomy
                || rep_json["sandbox_tier"] != expected_sandbox
                || rep_json["egress_tier"] != expected_egress
            {
                return Err(format!("unexpected audit report json: {rep_json}"));
            }

            // 2. srx diag bundle --via-daemon --out writes mode 0600 with matching digests.
            let diag_path = base_t.join("diag.json");
            let diag_out = Command::new(&srx_bin)
                .args(["diag", "bundle", "--via-daemon", "--state-dir"])
                .arg(&state_dir_t)
                .args(["--out"])
                .arg(&diag_path)
                .output()
                .map_err(|e| format!("spawn diag bundle: {e}"))?;
            if !diag_out.status.success() {
                return Err(format!(
                    "diag bundle --via-daemon failed: {}",
                    String::from_utf8_lossy(&diag_out.stderr)
                ));
            }
            let diag_mode = fs::metadata(&diag_path)
                .map_err(|e| format!("stat diag.json: {e}"))?
                .permissions()
                .mode()
                & 0o777;
            if diag_mode != 0o600 {
                return Err(format!("expected diag.json mode 0600, got {diag_mode:o}"));
            }
            let diag_raw =
                fs::read_to_string(&diag_path).map_err(|e| format!("read diag.json: {e}"))?;
            if diag_raw.contains(CANARY_OPENAI) || diag_raw.contains(CANARY_GITHUB) {
                return Err("diag.json leaked canary secret".to_owned());
            }
            let diag_json: Value =
                serde_json::from_str(&diag_raw).map_err(|e| format!("decode diag.json: {e}"))?;
            if diag_json["org_mdm_active"] != true
                || diag_json["org_mdm_sha256"] != expected_mdm_sha
                || diag_json["advisory_db_sha256"] != expected_adv_sha
                || diag_json["policy_bundle_sha256"] != expected_policy_sha
            {
                return Err(format!("unexpected diag.json digests: {diag_json}"));
            }

            // 3. srx audit export --via-daemon --format dsse-bundle records daemon digests.
            let key_path = base_t.join("pilot-mdm.seed");
            fs::write(&key_path, "51".repeat(32)).map_err(|e| format!("write signing key: {e}"))?;
            fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600))
                .map_err(|e| format!("chmod signing key: {e}"))?;

            let proof_path = base_t.join("proof.json");
            let exp_out = Command::new(&srx_bin)
                .args(["audit", "export", "--via-daemon", "--state-dir"])
                .arg(&state_dir_t)
                .args(["--format", "dsse-bundle", "--signing-key"])
                .arg(&key_path)
                .args(["--key-id", "pilot-mdm", "--out"])
                .arg(&proof_path)
                .output()
                .map_err(|e| format!("spawn audit export: {e}"))?;
            if !exp_out.status.success() {
                return Err(format!(
                    "audit export --via-daemon failed: {}",
                    String::from_utf8_lossy(&exp_out.stderr)
                ));
            }
            let proof_raw =
                fs::read_to_string(&proof_path).map_err(|e| format!("read proof.json: {e}"))?;
            if proof_raw.contains(CANARY_OPENAI) || proof_raw.contains(CANARY_GITHUB) {
                return Err("proof.json leaked canary secret".to_owned());
            }
            let proof_json: Value =
                serde_json::from_str(&proof_raw).map_err(|e| format!("decode proof.json: {e}"))?;
            if proof_json["offline_only"] != true {
                return Err(format!("expected offline_only=true: {proof_json}"));
            }
            let vk_hex = proof_json["verifying_key_hex"]
                .as_str()
                .ok_or_else(|| "missing verifying_key_hex".to_owned())?
                .to_owned();

            // 4. srx audit verify-bundle surfaces verified daemon digests.
            let ver_out = Command::new(&srx_bin)
                .args(["audit", "verify-bundle"])
                .arg(&proof_path)
                .args(["--verifying-key-hex", &vk_hex, "--json"])
                .output()
                .map_err(|e| format!("spawn audit verify-bundle: {e}"))?;
            if !ver_out.status.success() {
                return Err(format!(
                    "audit verify-bundle failed: {}",
                    String::from_utf8_lossy(&ver_out.stderr)
                ));
            }
            let ver_json: Value = serde_json::from_slice(&ver_out.stdout)
                .map_err(|e| format!("decode verify-bundle json: {e}"))?;
            let row_count = ver_json["exported_row_count"]
                .as_u64()
                .ok_or_else(|| "missing exported_row_count".to_owned())?;
            if ver_json["ok"] != true
                || ver_json["pinned_key_verified"] != true
                || row_count < 1
                || ver_json["org_mdm_sha256"] != expected_mdm_sha
                || ver_json["advisory_db_sha256"] != expected_adv_sha
                || ver_json["policy_bundle_sha256"] != expected_policy_sha
            {
                return Err(format!("unexpected verify-bundle output: {ver_json}"));
            }

            // 5. Wrong pinned key fails closed.
            let wrong_vk = "00".repeat(32);
            let wrong_out = Command::new(&srx_bin)
                .args(["audit", "verify-bundle"])
                .arg(&proof_path)
                .args(["--verifying-key-hex", &wrong_vk])
                .output()
                .map_err(|e| format!("spawn verify-bundle wrong key: {e}"))?;
            if wrong_out.status.success() {
                return Err("verify-bundle accepted wrong pinned key".to_owned());
            }

            // 6. Mutating 1 char of envelope.payload fails closed.
            let mut tampered = proof_json;
            let payload_b64 = tampered["envelope"]["payload"]
                .as_str()
                .ok_or_else(|| "missing envelope.payload".to_owned())?
                .to_owned();
            let flipped = if let Some(rest) = payload_b64.strip_prefix('A') {
                format!("B{rest}")
            } else {
                let rest = payload_b64
                    .get(1..)
                    .ok_or_else(|| "envelope.payload too short".to_owned())?;
                format!("A{rest}")
            };
            tampered["envelope"]["payload"] = Value::String(flipped);
            let tampered_path = base_t.join("proof-tampered.json");
            let tampered_bytes = serde_json::to_vec(&tampered)
                .map_err(|e| format!("encode tampered bundle: {e}"))?;
            fs::write(&tampered_path, tampered_bytes)
                .map_err(|e| format!("write tampered bundle: {e}"))?;
            let tampered_out = Command::new(&srx_bin)
                .args(["audit", "verify-bundle"])
                .arg(&tampered_path)
                .args(["--verifying-key-hex", &vk_hex])
                .output()
                .map_err(|e| format!("spawn verify-bundle tampered: {e}"))?;
            if tampered_out.status.success() {
                return Err("verify-bundle accepted tampered payload".to_owned());
            }
            Ok(())
        })
        .await?;

        shutdown.notify_waiters();
        let _ = server_task.await?;
        let _ = fs::remove_dir_all(&base);
        cli_result.map_err(|e| e.into())
    }

    #[tokio::test]
    async fn advisory_db_streaming_over_32mib_and_atomic_swap() -> TestResult {
        let base = temp_dir("a")?;
        let state_dir = base.join("s");
        let work_dir = base.join("w");
        fs::create_dir_all(&work_dir)?;
        fs::create_dir_all(&state_dir)?;

        // Build a 33 MiB synthetic advisory fixture (> legacy 16 MiB cap).
        let src_v1 = base.join("adv-v1.db");
        let chunk = vec![0xA5u8; 1024 * 1024];
        {
            use std::io::Write;
            let mut f = fs::File::create(&src_v1)?;
            for _ in 0..33 {
                f.write_all(&chunk)?;
            }
            f.sync_all()?;
        }

        let (cas_v1, sha_v1) = srxd::import_advisory_db_atomic(&state_dir, &src_v1)?;
        let cas_mode = fs::metadata(&cas_v1)?.permissions().mode() & 0o777;
        assert_eq!(cas_mode, 0o400, "CAS advisory file must be mode 0400");

        let rt = Arc::new(DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir,
        ))?);
        let client_sock = rt.client_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let mut server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));
        wait_for_client_sock(&client_sock, &mut server_task).await?;

        let sha_v1_expected = sha_v1.clone();
        let sock_v1 = client_sock.clone();
        tokio::task::spawn_blocking(move || -> Result<(), String> {
            let mut client = LocalRpcClient::connect(&sock_v1, SocketPlane::Client)
                .map_err(|e| format!("connect v1: {e}"))?;
            let ping: DaemonStatus = serde_json::from_slice(
                &client
                    .call_raw(CMD_PING, Vec::new())
                    .map_err(|e| format!("ping v1: {e}"))?,
            )
            .map_err(|e| format!("decode ping v1: {e}"))?;
            if ping.advisory_db_sha256.as_deref() != Some(sha_v1_expected.as_str()) {
                return Err(format!(
                    "expected v1 advisory digest {sha_v1_expected}, got {:?}",
                    ping.advisory_db_sha256
                ));
            }
            let diag: DiagBundleDto = serde_json::from_slice(
                &client
                    .call_raw(CMD_DIAG_BUNDLE, Vec::new())
                    .map_err(|e| format!("diag v1: {e}"))?,
            )
            .map_err(|e| format!("decode diag v1: {e}"))?;
            if diag.advisory_db_sha256.as_deref() != Some(sha_v1_expected.as_str()) {
                return Err(format!(
                    "expected diag v1 digest {sha_v1_expected}, got {:?}",
                    diag.advisory_db_sha256
                ));
            }
            Ok(())
        })
        .await??;

        // Atomic swap to a second advisory fixture updates the reported digest.
        let src_v2 = base.join("adv-v2.db");
        fs::write(&src_v2, b"srx-advisory-v2-fixture")?;
        let (_, sha_v2) = srxd::import_advisory_db_atomic(&state_dir, &src_v2)?;
        assert_ne!(sha_v1, sha_v2);
        let status_v2 = rt.status()?;
        assert_eq!(
            status_v2.advisory_db_sha256.as_deref(),
            Some(sha_v2.as_str())
        );

        shutdown.notify_waiters();
        let _ = server_task.await?;
        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn advisory_db_rejects_symlink_and_fifo() -> TestResult {
        let base = temp_dir("f")?;
        let state_dir = base.join("s");
        let work_dir = base.join("w");
        fs::create_dir_all(&work_dir)?;
        fs::create_dir_all(&state_dir)?;

        let rt = DaemonRuntime::open(DaemonConfig::zero_config(state_dir.clone(), work_dir))?;
        let adv_path = state_dir.join("srx-advisory.db");

        // Symlink target fails closed.
        let real_file = base.join("real.db");
        fs::write(&real_file, b"symlink-target")?;
        std::os::unix::fs::symlink(&real_file, &adv_path)?;
        assert!(
            rt.status().is_err(),
            "symlink srx-advisory.db must fail closed"
        );
        let _ = fs::remove_file(&adv_path);

        // Unix FIFO fails closed without blocking.
        let mkfifo_ok = Command::new("mkfifo").arg(&adv_path).status()?.success();
        assert!(mkfifo_ok, "mkfifo failed");
        assert!(
            rt.status().is_err(),
            "FIFO srx-advisory.db must fail closed"
        );

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[tokio::test]
    async fn live_cli_srx_org_admin_sock_roundtrip() -> TestResult {
        use ed25519_dalek::SigningKey;
        use srx_policy::{
            PolicyContext, PolicyDecision, PolicyRequest, PolicyVerdict, sign_org_freeze_clear_v1,
            sign_org_freeze_v1, sign_org_mdm_v2, sign_org_quorum_rotate_v1,
        };
        use srx_proto::{
            ActionRisk, AgentMode, CMD_POLICY_EVAL, CMD_SHUTDOWN, EmergencyFreezeFrameV1,
            OrgFreezeClearReq, OrgKeySig, OrgMdmEnvelopeV2, OrgQuorumRotateReq, SessionId,
            SurfaceKind, TrustRank,
        };

        let Some(srx_bin) = find_srx_bin() else {
            return Err(
                "srx binary not built next to test; run cargo build -p srx --bin srx".into(),
            );
        };

        let base = temp_dir("org")?;
        let state_dir = base.join("st");
        let work_dir = base.join("wk");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;

        let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
        let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
        let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
        let k4 = SigningKey::from_bytes(&[0x44u8; 32]);
        let roots_json = serde_json::json!({
            "schema_ver": 1,
            "roots": {
                "acme": {
                    "signer_set_epoch": 1,
                    "keys": {
                        "k1": hex_lower(&k1.verifying_key().to_bytes()),
                        "k2": hex_lower(&k2.verifying_key().to_bytes()),
                        "k3": hex_lower(&k3.verifying_key().to_bytes()),
                    }
                }
            }
        });
        fs::write(
            state_dir.join("org-quorum-roots.json"),
            serde_json::to_vec(&roots_json)?,
        )?;

        let runtime = Arc::new(DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?);
        let notify = Arc::new(Notify::new());
        let rt_srv = Arc::clone(&runtime);
        let n_srv = Arc::clone(&notify);
        let mut server_task = tokio::spawn(async move { serve_daemon(rt_srv, n_srv).await });

        let client_sock = state_dir.join("client.sock");
        let admin_sock = state_dir.join("admin.sock");
        wait_for_client_sock(&client_sock, &mut server_task).await?;
        wait_for_client_sock(&admin_sock, &mut server_task).await?;

        let base_t = base.clone();
        let state_dir_t = state_dir.clone();
        let cli_result = tokio::task::spawn_blocking(move || -> Result<(), String> {
            let eval_action = |action: &str| -> Result<PolicyDecision, String> {
                let mut client = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
                    .map_err(|e| format!("connect client.sock: {e}"))?;
                let req = PolicyRequest {
                    principal_type: "Agent".to_owned(),
                    principal_id: "agent-1".to_owned(),
                    action: action.to_owned(),
                    resource_type: "File".to_owned(),
                    resource_id: "src/lib.rs".to_owned(),
                    context: PolicyContext {
                        session_id: SessionId([0x07; 16]),
                        autonomy_mode: AutonomyMode::SupervisedWave,
                        sandbox_tier: SandboxTier::Tier2OsSandbox,
                        egress_tier: EgressTier::AirgapLocal,
                        agent_mode: AgentMode::Build,
                        tainted_by_untrusted_read: false,
                        action_consumes_tainted_input: false,
                        target_is_pinned_llm_provider: false,
                        source_trust_rank: TrustRank::OperatorSigned,
                        action_risk: ActionRisk::LocalStateWrite,
                        human_approved: false,
                        hardware_biometric_verified: false,
                        voice_confirmed: false,
                        has_verified_tier3_override: false,
                        pinned_allowlist_match: true,
                        room_shared: false,
                        scrubbed_clean: true,
                        surface_kind: SurfaceKind::Cli,
                        peer_role: String::new(),
                        peer_verified: false,
                        peer_revoked: false,
                        target_url_scheme: None,
                        target_url_host: None,
                        target_url_path: None,
                        expected_source_digest: None,
                        declassification: None,
                    },
                };
                let body = serde_json::to_vec(&req).map_err(|e| e.to_string())?;
                let raw = client
                    .call_raw(CMD_POLICY_EVAL, body)
                    .map_err(|e| format!("CMD_POLICY_EVAL {action}: {e}"))?;
                serde_json::from_slice(&raw).map_err(|e| e.to_string())
            };

            let run_srx_org = |args: &[&str], file: Option<&Path>| -> Result<Value, String> {
                let mut cmd = Command::new(&srx_bin);
                cmd.arg("org").args(args);
                if let Some(p) = file {
                    cmd.arg("--file").arg(p);
                }
                cmd.arg("--state-dir").arg(&state_dir_t).arg("--json");
                let out = cmd.output().map_err(|e| format!("spawn srx org: {e}"))?;
                if !out.status.success() {
                    return Err(format!(
                        "srx org {:?} failed: {}",
                        args,
                        String::from_utf8_lossy(&out.stderr)
                    ));
                }
                serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
            };

            let future_ns = i64::MAX / 4;
            // 1. Live 2-of-3 reload forbidding WriteFile.
            let mut reload = OrgMdmEnvelopeV2 {
                schema_ver: 2,
                org_scope: "acme".to_owned(),
                signer_set_epoch: 1,
                policy_epoch: 1,
                not_after_ns: future_ns,
                max_wall_ns: 86_400_000_000_000,
                cedar_payload: r#"forbid (principal, action == Srx::Action::"WriteFile", resource) when { principal is Srx::Agent };"#.to_owned(),
                signatures: Vec::new(),
            };
            reload.signatures = vec![
                sign_org_mdm_v2(&reload, "k1", &k1),
                sign_org_mdm_v2(&reload, "k2", &k2),
            ];
            let reload_file = base_t.join("reload.json");
            fs::write(
                &reload_file,
                serde_json::to_vec(&reload).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            let r_resp = run_srx_org(&["reload"], Some(&reload_file))?;
            if r_resp["active_policy_epoch"] != 1 {
                return Err(format!("unexpected reload response: {r_resp}"));
            }
            if !matches!(
                eval_action("WriteFile")?.verdict,
                PolicyVerdict::Forbid { .. }
            ) {
                return Err("expected WriteFile forbid after reload".to_owned());
            }
            if !matches!(eval_action("ReadFile")?.verdict, PolicyVerdict::Permit) {
                return Err("expected ReadFile permit after reload".to_owned());
            }

            // 2. Live 1-of-3 emergency freeze blocks ReadFile too.
            let mut freeze = EmergencyFreezeFrameV1 {
                schema_ver: 1,
                org_scope: "acme".to_owned(),
                signer_set_epoch: 1,
                policy_epoch: 2,
                selector_scope: "global".to_owned(),
                selector_value: String::new(),
                reason_code: 42,
                issued_ns: 1_000,
                expires_ns: future_ns,
                signature: OrgKeySig {
                    key_id: String::new(),
                    signature_hex: String::new(),
                },
            };
            freeze.signature = sign_org_freeze_v1(&freeze, "k3", &k3);
            let freeze_file = base_t.join("freeze.json");
            fs::write(
                &freeze_file,
                serde_json::to_vec(&freeze).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            let f_resp = run_srx_org(&["freeze"], Some(&freeze_file))?;
            if f_resp["frozen"] != true {
                return Err(format!("unexpected freeze response: {f_resp}"));
            }
            if !matches!(
                eval_action("ReadFile")?.verdict,
                PolicyVerdict::Forbid { rule_id } if rule_id == "org_emergency_freeze:acme"
            ) {
                return Err("expected ReadFile emergency freeze".to_owned());
            }

            // 3. `srx org status` reports frozen.
            let s_resp = run_srx_org(&["status"], None)?;
            if s_resp["states"][0]["grace_mode"] != "frozen" {
                return Err(format!("unexpected status response: {s_resp}"));
            }

            // 4. Live 2-of-3 thaw restores ReadFile while WriteFile stays forbidden.
            let mut thaw = OrgFreezeClearReq {
                schema_ver: 1,
                org_scope: "acme".to_owned(),
                signer_set_epoch: 1,
                clear_epoch: 2,
                issued_ns: 2_000,
                signatures: Vec::new(),
            };
            thaw.signatures = vec![
                sign_org_freeze_clear_v1(&thaw, "k1", &k1),
                sign_org_freeze_clear_v1(&thaw, "k2", &k2),
            ];
            let thaw_file = base_t.join("thaw.json");
            fs::write(
                &thaw_file,
                serde_json::to_vec(&thaw).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            let t_resp = run_srx_org(&["thaw"], Some(&thaw_file))?;
            if t_resp["frozen"] != false {
                return Err(format!("unexpected thaw response: {t_resp}"));
            }
            if !matches!(eval_action("ReadFile")?.verdict, PolicyVerdict::Permit) {
                return Err("expected ReadFile permit after thaw".to_owned());
            }
            if !matches!(
                eval_action("WriteFile")?.verdict,
                PolicyVerdict::Forbid { .. }
            ) {
                return Err("expected WriteFile forbid after thaw".to_owned());
            }

            // 5. Live 3-of-3 rotate advances signer_set_epoch to 2.
            let mut rotate = OrgQuorumRotateReq {
                schema_ver: 1,
                org_scope: "acme".to_owned(),
                signer_set_epoch: 2,
                remove_key_id: "k3".to_owned(),
                add_key_id: "k4".to_owned(),
                add_verifying_key_hex: hex_lower(&k4.verifying_key().to_bytes()),
                effective_after_ns: 1,
                signatures: Vec::new(),
            };
            rotate.signatures = vec![
                sign_org_quorum_rotate_v1(&rotate, "k1", &k1),
                sign_org_quorum_rotate_v1(&rotate, "k2", &k2),
                sign_org_quorum_rotate_v1(&rotate, "k3", &k3),
            ];
            let rotate_file = base_t.join("rotate.json");
            fs::write(
                &rotate_file,
                serde_json::to_vec(&rotate).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            let rot_resp = run_srx_org(&["rotate"], Some(&rotate_file))?;
            if rot_resp["signer_set_epoch"] != 2 {
                return Err(format!("unexpected rotate response: {rot_resp}"));
            }

            // Shut down cleanly via admin.sock.
            let mut admin = LocalRpcClient::connect(&admin_sock, SocketPlane::Admin)
                .map_err(|e| format!("connect admin.sock: {e}"))?;
            let _ = admin
                .call_raw(CMD_SHUTDOWN, b"{}".to_vec())
                .map_err(|e| format!("CMD_SHUTDOWN: {e}"))?;
            Ok(())
        })
        .await?;

        notify.notify_waiters();
        let _ = server_task.await?;
        let _ = fs::remove_dir_all(&base);
        cli_result.map_err(Into::into)
    }
}

mod cross_platform_seam01_tests {
    use sha2::{Digest, Sha256};
    use srx_proto::{CMD_DIAG_BUNDLE, CMD_PING, DiagBundleDto, RpcEnvelope, SocketPlane};
    use srxd::{DAEMON_PROTO_VERSION, DaemonConfig, DaemonRuntime, DaemonStatus};
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;
    use uuid::Uuid;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn make_temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("srxd-xplat-{tag}-{}", Uuid::now_v7()));
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn hex_lower(bytes: &[u8]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
        out
    }

    #[test]
    fn advisory_db_streaming_33mib_rpc_dispatch_and_atomic_swap_cross_platform() -> TestResult {
        let base = make_temp_dir("seam01")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;

        let src_v1 = base.join("adv-v1.db");
        let total_bytes: usize = 33 * 1024 * 1024;
        let chunk = vec![0x3cu8; 64 * 1024];
        let mut hasher = Sha256::new();
        {
            let mut out = fs::File::create(&src_v1)?;
            let mut written = 0usize;
            while written < total_bytes {
                let take = (total_bytes - written).min(chunk.len());
                out.write_all(&chunk[..take])?;
                hasher.update(&chunk[..take]);
                written += take;
            }
            out.flush()?;
        }
        let expected_v1 = hex_lower(&hasher.finalize());

        let (cas_v1, sha_v1) = srxd::import_advisory_db_atomic(&state_dir, &src_v1)?;
        assert_eq!(sha_v1, expected_v1);
        assert!(cas_v1.is_file());

        let rt = DaemonRuntime::open(DaemonConfig::zero_config(state_dir.clone(), work_dir))?;

        let ping_req = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind: CMD_PING,
            body_bytes: Vec::new(),
            ext_bytes: Vec::new(),
        };
        let diag_req = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind: CMD_DIAG_BUNDLE,
            body_bytes: Vec::new(),
            ext_bytes: Vec::new(),
        };

        let (ping_bytes_v1, stop) = rt.handle_rpc(SocketPlane::Client, &ping_req)?;
        assert!(!stop);
        let ping_v1: DaemonStatus = serde_json::from_slice(&ping_bytes_v1)?;
        assert_eq!(ping_v1.advisory_db_sha256.as_deref(), Some(sha_v1.as_str()));

        let (diag_bytes_v1, _) = rt.handle_rpc(SocketPlane::Client, &diag_req)?;
        let diag_v1: DiagBundleDto = serde_json::from_slice(&diag_bytes_v1)?;
        assert_eq!(diag_v1.advisory_db_sha256.as_deref(), Some(sha_v1.as_str()));

        let src_v2 = base.join("adv-v2.db");
        fs::write(&src_v2, b"srx-advisory-cross-platform-v2")?;
        let (cas_v2, sha_v2) = srxd::import_advisory_db_atomic(&state_dir, &src_v2)?;
        assert_ne!(sha_v2, sha_v1);
        assert!(cas_v2.is_file());

        let (ping_bytes_v2, _) = rt.handle_rpc(SocketPlane::Client, &ping_req)?;
        let ping_v2: DaemonStatus = serde_json::from_slice(&ping_bytes_v2)?;
        assert_eq!(ping_v2.advisory_db_sha256.as_deref(), Some(sha_v2.as_str()));

        let (diag_bytes_v2, _) = rt.handle_rpc(SocketPlane::Client, &diag_req)?;
        let diag_v2: DiagBundleDto = serde_json::from_slice(&diag_bytes_v2)?;
        assert_eq!(diag_v2.advisory_db_sha256.as_deref(), Some(sha_v2.as_str()));

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }
}

mod cross_platform_seam03_tests {
    use ed25519_dalek::SigningKey;
    use srx_policy::{
        OrgQuorumTrustRoot, sign_org_freeze_clear_v1, sign_org_freeze_v1, sign_org_mdm_v2,
        sign_org_quorum_rotate_v1,
    };
    use srx_proto::{
        CMD_ORG_FREEZE, CMD_ORG_FREEZE_CLEAR, CMD_ORG_MDM_RELOAD, CMD_ORG_QUORUM_ROTATE,
        EmergencyFreezeFrameV1, OrgFreezeClearReq, OrgFreezeStatusResp, OrgKeySig,
        OrgMdmEnvelopeV2, OrgQuorumRotateReq, RpcEnvelope, SocketPlane,
    };
    use srx_store::KernelStore;
    use srxd::{DAEMON_PROTO_VERSION, DaemonConfig, DaemonError, DaemonRuntime};
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;
    use uuid::Uuid;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const FORBID_CEDAR: &str = r#"
forbid (
    principal,
    action == Srx::Action::"ForcePush",
    resource
) when {
    principal is Srx::Agent
};
"#;

    const PERMIT_CEDAR: &str = r#"
permit (
    principal,
    action == Srx::Action::"ForcePush",
    resource
) when {
    principal is Srx::Agent
};
"#;

    fn make_temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("srxd-seam03-{tag}-{}", Uuid::now_v7()));
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn hex_lower(bytes: &[u8]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
        out
    }

    fn env_json<T: serde::Serialize>(
        kind: u16,
        payload: &T,
    ) -> Result<RpcEnvelope, Box<dyn std::error::Error>> {
        Ok(RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind,
            body_bytes: serde_json::to_vec(payload)?,
            ext_bytes: Vec::new(),
        })
    }

    #[test]
    fn org_quorum_rpcs_enforce_worker_wall_sticky_freeze_and_v8_persistence() -> TestResult {
        let base = make_temp_dir("rpcs")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;

        let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
        let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
        let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
        let k4 = SigningKey::from_bytes(&[0x44u8; 32]);
        let mut keys = BTreeMap::new();
        keys.insert("k1".to_owned(), k1.verifying_key().to_bytes());
        keys.insert("k2".to_owned(), k2.verifying_key().to_bytes());
        keys.insert("k3".to_owned(), k3.verifying_key().to_bytes());
        let root = OrgQuorumTrustRoot {
            signer_set_epoch: 1,
            keys,
        };

        let rt = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?;
        rt.register_org_quorum_root("acme", root)?;

        // Worker and Client planes rejected on all 4 opcodes (Admin-only wall).
        let empty = |kind: u16| RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind,
            body_bytes: b"{}".to_vec(),
            ext_bytes: Vec::new(),
        };
        for plane in [SocketPlane::Worker, SocketPlane::Client] {
            for opcode in [
                CMD_ORG_MDM_RELOAD,
                CMD_ORG_FREEZE,
                CMD_ORG_FREEZE_CLEAR,
                CMD_ORG_QUORUM_ROTATE,
            ] {
                assert!(matches!(
                    rt.handle_rpc(plane, &empty(opcode)),
                    Err(DaemonError::UnauthorizedPlane(code)) if code == opcode
                ));
            }
        }

        let future_ns = i64::MAX / 4;
        let mut reload = OrgMdmEnvelopeV2 {
            schema_ver: 2,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 5,
            not_after_ns: future_ns,
            max_wall_ns: 86_400_000_000_000,
            cedar_payload: FORBID_CEDAR.to_owned(),
            signatures: Vec::new(),
        };
        // 1-of-3 fails.
        reload.signatures = vec![sign_org_mdm_v2(&reload, "k1", &k1)];
        assert!(
            rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_MDM_RELOAD, &reload)?)
                .is_err()
        );

        // Permit payload fails even with 2-of-3.
        let mut permit_reload = reload.clone();
        permit_reload.cedar_payload = PERMIT_CEDAR.to_owned();
        permit_reload.signatures = vec![
            sign_org_mdm_v2(&permit_reload, "k1", &k1),
            sign_org_mdm_v2(&permit_reload, "k2", &k2),
        ];
        assert!(
            rt.handle_rpc(
                SocketPlane::Admin,
                &env_json(CMD_ORG_MDM_RELOAD, &permit_reload)?
            )
            .is_err()
        );

        // Valid 2-of-3 reload succeeds.
        reload.signatures = vec![
            sign_org_mdm_v2(&reload, "k1", &k1),
            sign_org_mdm_v2(&reload, "k2", &k2),
        ];
        let (resp_bytes, _) =
            rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_MDM_RELOAD, &reload)?)?;
        let status: OrgFreezeStatusResp = serde_json::from_slice(&resp_bytes)?;
        assert!(!status.frozen);
        assert_eq!(status.active_policy_epoch, 5);

        // 1-of-3 emergency freeze activates sticky freeze.
        let mut freeze = EmergencyFreezeFrameV1 {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 7,
            selector_scope: "global".to_owned(),
            selector_value: String::new(),
            reason_code: 99,
            issued_ns: 1_000,
            expires_ns: future_ns,
            signature: OrgKeySig {
                key_id: String::new(),
                signature_hex: String::new(),
            },
        };
        freeze.signature = sign_org_freeze_v1(&freeze, "k3", &k3);
        let (f_bytes, _) =
            rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_FREEZE, &freeze)?)?;
        let f_status: OrgFreezeStatusResp = serde_json::from_slice(&f_bytes)?;
        assert!(f_status.frozen);
        assert_eq!(f_status.grace_mode, "frozen");

        // Subsequent valid 2-of-3 reload preserves sticky freeze.
        reload.policy_epoch = 8;
        reload.signatures = vec![
            sign_org_mdm_v2(&reload, "k1", &k1),
            sign_org_mdm_v2(&reload, "k2", &k2),
        ];
        let (r2_bytes, _) =
            rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_MDM_RELOAD, &reload)?)?;
        let r2_status: OrgFreezeStatusResp = serde_json::from_slice(&r2_bytes)?;
        assert!(r2_status.frozen);
        assert_eq!(r2_status.active_policy_epoch, 8);

        // 1-of-3 clear fails; 2-of-3 clear clears sticky freeze.
        let mut clear = OrgFreezeClearReq {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            clear_epoch: 8,
            issued_ns: 2_000,
            signatures: Vec::new(),
        };
        clear.signatures = vec![sign_org_freeze_clear_v1(&clear, "k1", &k1)];
        assert!(
            rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_FREEZE_CLEAR, &clear)?)
                .is_err()
        );

        clear.signatures = vec![
            sign_org_freeze_clear_v1(&clear, "k1", &k1),
            sign_org_freeze_clear_v1(&clear, "k2", &k2),
        ];
        let (c_bytes, _) =
            rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_FREEZE_CLEAR, &clear)?)?;
        let c_status: OrgFreezeStatusResp = serde_json::from_slice(&c_bytes)?;
        assert!(!c_status.frozen);

        // 3-of-3 rotation advances signer_set_epoch immediately and persists across reopen.
        let mut rotate = OrgQuorumRotateReq {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 2,
            remove_key_id: "k3".to_owned(),
            add_key_id: "k4".to_owned(),
            add_verifying_key_hex: hex_lower(&k4.verifying_key().to_bytes()),
            effective_after_ns: 1,
            signatures: Vec::new(),
        };
        rotate.signatures = vec![
            sign_org_quorum_rotate_v1(&rotate, "k1", &k1),
            sign_org_quorum_rotate_v1(&rotate, "k2", &k2),
            sign_org_quorum_rotate_v1(&rotate, "k3", &k3),
        ];
        let (rot_bytes, _) = rt.handle_rpc(
            SocketPlane::Admin,
            &env_json(CMD_ORG_QUORUM_ROTATE, &rotate)?,
        )?;
        let rot_status: OrgFreezeStatusResp = serde_json::from_slice(&rot_bytes)?;
        assert_eq!(rot_status.signer_set_epoch, 2);
        drop(rt);

        let store = KernelStore::open(&state_dir.join("srx-kernel.db"))?;
        let persisted = store
            .get_org_policy_state("acme")?
            .ok_or("expected persisted org_policy_state")?;
        assert_eq!(persisted.signer_set_epoch, 2);
        assert_eq!(persisted.policy_epoch, 8);
        assert!(!persisted.freeze_active);
        drop(store);

        // Reopen daemon: rotated trust root {k1, k2, k4} at epoch 2 loads automatically.
        let rt2 = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?;
        let mut stale_reload = OrgMdmEnvelopeV2 {
            schema_ver: 2,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 2,
            policy_epoch: 9,
            not_after_ns: future_ns,
            max_wall_ns: 86_400_000_000_000,
            cedar_payload: FORBID_CEDAR.to_owned(),
            signatures: Vec::new(),
        };
        stale_reload.signatures = vec![
            sign_org_mdm_v2(&stale_reload, "k1", &k1),
            sign_org_mdm_v2(&stale_reload, "k3", &k3),
        ];
        assert!(
            rt2.handle_rpc(
                SocketPlane::Admin,
                &env_json(CMD_ORG_MDM_RELOAD, &stale_reload)?
            )
            .is_err(),
            "revoked key k3 must be rejected after daemon reopen"
        );

        let mut rotated_reload = stale_reload;
        rotated_reload.signatures = vec![
            sign_org_mdm_v2(&rotated_reload, "k1", &k1),
            sign_org_mdm_v2(&rotated_reload, "k4", &k4),
        ];
        let (r3_bytes, _) = rt2.handle_rpc(
            SocketPlane::Admin,
            &env_json(CMD_ORG_MDM_RELOAD, &rotated_reload)?,
        )?;
        let r3_status: OrgFreezeStatusResp = serde_json::from_slice(&r3_bytes)?;
        assert_eq!(r3_status.signer_set_epoch, 2);
        assert_eq!(r3_status.active_policy_epoch, 9);
        drop(rt2);

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn org_quorum_roots_symlink_fails_closed_on_open() -> TestResult {
        let base = make_temp_dir("symlink-roots")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;
        let target = base.join("outside.json");
        fs::write(&target, br#"{"schema_ver":1,"roots":{}}"#)?;
        std::os::unix::fs::symlink(&target, state_dir.join("org-quorum-roots.json"))?;

        assert!(
            DaemonRuntime::open(DaemonConfig::zero_config(state_dir, work_dir)).is_err(),
            "symlinked org-quorum-roots.json must fail closed"
        );
        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn org_seam03_enforces_forbid_overlay_sticky_freeze_lease_grace_and_elapsed_wall() -> TestResult
    {
        use srx_policy::{PolicyContext, PolicyRequest, PolicyVerdict};
        use srx_proto::{
            ActionRisk, AgentMode, AutonomyMode, EgressTier, SandboxTier, SessionId, SurfaceKind,
            TrustRank,
        };

        let base = make_temp_dir("enforce")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;

        let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
        let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
        let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
        let mut keys = BTreeMap::new();
        keys.insert("k1".to_owned(), k1.verifying_key().to_bytes());
        keys.insert("k2".to_owned(), k2.verifying_key().to_bytes());
        keys.insert("k3".to_owned(), k3.verifying_key().to_bytes());
        let root = OrgQuorumTrustRoot {
            signer_set_epoch: 1,
            keys,
        };

        let make_req = |action: &str| PolicyRequest {
            principal_type: "Agent".to_owned(),
            principal_id: "agent-1".to_owned(),
            action: action.to_owned(),
            resource_type: "File".to_owned(),
            resource_id: "src/main.rs".to_owned(),
            context: PolicyContext {
                session_id: SessionId([0x02; 16]),
                autonomy_mode: AutonomyMode::SupervisedWave,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier: EgressTier::AirgapLocal,
                agent_mode: AgentMode::Build,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                target_is_pinned_llm_provider: false,
                source_trust_rank: TrustRank::OperatorSigned,
                action_risk: ActionRisk::LocalStateWrite,
                human_approved: false,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: true,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: SurfaceKind::Cli,
                peer_role: String::new(),
                peer_verified: false,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        };

        let rt = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?;
        rt.register_org_quorum_root("acme", root.clone())?;

        // Baseline allows both ReadFile and WriteFile.
        assert!(matches!(
            rt.evaluate_and_audit(&make_req("ReadFile"))?.verdict,
            PolicyVerdict::Permit
        ));
        assert!(matches!(
            rt.evaluate_and_audit(&make_req("WriteFile"))?.verdict,
            PolicyVerdict::Permit
        ));

        // 2-of-3 reload forbidding WriteFile enforces immediately while ReadFile stays permitted.
        let future_ns = i64::MAX / 4;
        let mut reload = OrgMdmEnvelopeV2 {
            schema_ver: 2,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 1,
            not_after_ns: future_ns,
            max_wall_ns: 86_400_000_000_000,
            cedar_payload: r#"forbid (principal, action == Srx::Action::"WriteFile", resource) when { principal is Srx::Agent };"#.to_owned(),
            signatures: Vec::new(),
        };
        reload.signatures = vec![
            sign_org_mdm_v2(&reload, "k1", &k1),
            sign_org_mdm_v2(&reload, "k2", &k2),
        ];
        rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_MDM_RELOAD, &reload)?)?;
        assert!(matches!(
            rt.evaluate_and_audit(&make_req("WriteFile"))?.verdict,
            PolicyVerdict::Forbid { .. }
        ));
        assert!(matches!(
            rt.evaluate_and_audit(&make_req("ReadFile"))?.verdict,
            PolicyVerdict::Permit
        ));

        // 1-of-3 emergency freeze forbids even ReadFile.
        let mut freeze = EmergencyFreezeFrameV1 {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 2,
            selector_scope: "global".to_owned(),
            selector_value: String::new(),
            reason_code: 77,
            issued_ns: 1_000,
            expires_ns: future_ns,
            signature: OrgKeySig {
                key_id: String::new(),
                signature_hex: String::new(),
            },
        };
        freeze.signature = sign_org_freeze_v1(&freeze, "k3", &k3);
        rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_FREEZE, &freeze)?)?;
        assert!(matches!(
            rt.evaluate_and_audit(&make_req("ReadFile"))?.verdict,
            PolicyVerdict::Forbid { rule_id } if rule_id == "org_emergency_freeze:acme"
        ));

        // Drop flushes elapsed_wall_ns > 0; reopen reloads org-overlays.json and sticky freeze.
        std::thread::sleep(std::time::Duration::from_millis(2));
        drop(rt);

        let store = KernelStore::open(&state_dir.join("srx-kernel.db"))?;
        let row = store
            .get_org_policy_state("acme")?
            .ok_or("expected org_policy_state row")?;
        assert!(row.elapsed_wall_ns > 0, "Drop must flush elapsed_wall_ns");
        assert!(row.freeze_active);
        drop(store);

        let rt2 = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?;
        rt2.register_org_quorum_root("acme", root)?;
        assert!(matches!(
            rt2.evaluate_and_audit(&make_req("ReadFile"))?.verdict,
            PolicyVerdict::Forbid { rule_id } if rule_id == "org_emergency_freeze:acme"
        ));

        // 2-of-3 thaw restores ReadFile while persisted WriteFile overlay remains forbidden.
        let mut clear = OrgFreezeClearReq {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            clear_epoch: 2,
            issued_ns: 2_000,
            signatures: Vec::new(),
        };
        clear.signatures = vec![
            sign_org_freeze_clear_v1(&clear, "k1", &k1),
            sign_org_freeze_clear_v1(&clear, "k2", &k2),
        ];
        rt2.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_FREEZE_CLEAR, &clear)?)?;
        assert!(matches!(
            rt2.evaluate_and_audit(&make_req("ReadFile"))?.verdict,
            PolicyVerdict::Permit
        ));
        assert!(matches!(
            rt2.evaluate_and_audit(&make_req("WriteFile"))?.verdict,
            PolicyVerdict::Forbid { .. }
        ));

        // Expired dual-anchor lease tightens EgressHttp/InjectSecret while keeping ReadFile active.
        reload.policy_epoch = 3;
        reload.not_after_ns = 1;
        reload.signatures = vec![
            sign_org_mdm_v2(&reload, "k1", &k1),
            sign_org_mdm_v2(&reload, "k2", &k2),
        ];
        rt2.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_MDM_RELOAD, &reload)?)?;
        assert!(matches!(
            rt2.evaluate_and_audit(&make_req("EgressHttp"))?.verdict,
            PolicyVerdict::Forbid { rule_id } if rule_id == "org_lease_grace_tightened:acme"
        ));
        assert!(matches!(
            rt2.evaluate_and_audit(&make_req("InjectSecret"))?.verdict,
            PolicyVerdict::Forbid { rule_id } if rule_id == "org_lease_grace_tightened:acme"
        ));
        assert!(matches!(
            rt2.evaluate_and_audit(&make_req("ReadFile"))?.verdict,
            PolicyVerdict::Permit
        ));
        drop(rt2);

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn org_overlays_symlink_fails_closed_on_open() -> TestResult {
        let base = make_temp_dir("symlink-overlays")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;
        let target = base.join("outside.json");
        fs::write(&target, br#"{"schema_ver":1,"overlays":{}}"#)?;
        std::os::unix::fs::symlink(&target, state_dir.join("org-overlays.json"))?;

        assert!(
            DaemonRuntime::open(DaemonConfig::zero_config(state_dir, work_dir)).is_err(),
            "symlinked org-overlays.json must fail closed"
        );
        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn org_seam03_blocks_blob_fetch_seed_under_freeze_and_grace() -> TestResult {
        use srx_proto::{BlobFetchRequest, BlobSeedRequest, rpc_kind};

        let base = make_temp_dir("blob-gates")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;

        let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
        let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
        let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
        let mut keys = BTreeMap::new();
        keys.insert("k1".to_owned(), k1.verifying_key().to_bytes());
        keys.insert("k2".to_owned(), k2.verifying_key().to_bytes());
        keys.insert("k3".to_owned(), k3.verifying_key().to_bytes());
        let root = OrgQuorumTrustRoot {
            signer_set_epoch: 1,
            keys,
        };

        let rt = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?;
        rt.register_org_quorum_root("acme", root)?;

        let fetch_req = BlobFetchRequest {
            target: "hf://example/model".to_owned(),
            to_model: false,
            seed_after: false,
            approval_receipt_id: None,
            peer_addr_json: None,
            manifest: None,
        };
        let seed_req = BlobSeedRequest {
            name: "demo-seed".to_owned(),
            oneshot: true,
            idle_timeout_s: 10,
            public: false,
        };

        // 1-of-3 freeze blocks both FetchBlob and SeedBlob before worker dispatch.
        let future_ns = i64::MAX / 4;
        let mut freeze = EmergencyFreezeFrameV1 {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 1,
            selector_scope: "global".to_owned(),
            selector_value: String::new(),
            reason_code: 12,
            issued_ns: 1_000,
            expires_ns: future_ns,
            signature: OrgKeySig {
                key_id: String::new(),
                signature_hex: String::new(),
            },
        };
        freeze.signature = sign_org_freeze_v1(&freeze, "k3", &k3);
        rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_FREEZE, &freeze)?)?;

        let fetch_err = rt.handle_rpc(
            SocketPlane::Admin,
            &env_json(rpc_kind::CMD_BLOB_FETCH, &fetch_req)?,
        );
        assert!(matches!(
            fetch_err,
            Err(DaemonError::Policy(msg)) if msg.contains("emergency freeze")
        ));
        let seed_err = rt.handle_rpc(
            SocketPlane::Admin,
            &env_json(rpc_kind::CMD_BLOB_SEED, &seed_req)?,
        );
        assert!(matches!(
            seed_err,
            Err(DaemonError::Policy(msg)) if msg.contains("emergency freeze")
        ));

        // Thaw, then expire lease: FetchBlob and SeedBlob stay blocked under GraceTightened.
        let mut clear = OrgFreezeClearReq {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            clear_epoch: 1,
            issued_ns: 2_000,
            signatures: Vec::new(),
        };
        clear.signatures = vec![
            sign_org_freeze_clear_v1(&clear, "k1", &k1),
            sign_org_freeze_clear_v1(&clear, "k2", &k2),
        ];
        rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_FREEZE_CLEAR, &clear)?)?;

        let mut expired = OrgMdmEnvelopeV2 {
            schema_ver: 2,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 2,
            not_after_ns: 1,
            max_wall_ns: 86_400_000_000_000,
            cedar_payload: FORBID_CEDAR.to_owned(),
            signatures: Vec::new(),
        };
        expired.signatures = vec![
            sign_org_mdm_v2(&expired, "k1", &k1),
            sign_org_mdm_v2(&expired, "k2", &k2),
        ];
        rt.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_MDM_RELOAD, &expired)?)?;

        let fetch_grace = rt.handle_rpc(
            SocketPlane::Admin,
            &env_json(rpc_kind::CMD_BLOB_FETCH, &fetch_req)?,
        );
        assert!(matches!(
            fetch_grace,
            Err(DaemonError::Policy(msg)) if msg.contains("lease expired")
        ));
        let seed_grace = rt.handle_rpc(
            SocketPlane::Admin,
            &env_json(rpc_kind::CMD_BLOB_SEED, &seed_req)?,
        );
        assert!(matches!(
            seed_grace,
            Err(DaemonError::Policy(msg)) if msg.contains("lease expired")
        ));

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn org_quorum_2of3_cooldown_persists_across_restart_and_activates_at_deadline() -> TestResult {
        use srx_policy::ORG_QUORUM_COOLDOWN_NS;
        use std::time::{SystemTime, UNIX_EPOCH};

        let base = make_temp_dir("cooldown")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;

        let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
        let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
        let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
        let k4 = SigningKey::from_bytes(&[0x44u8; 32]);
        let mut keys = BTreeMap::new();
        keys.insert("k1".to_owned(), k1.verifying_key().to_bytes());
        keys.insert("k2".to_owned(), k2.verifying_key().to_bytes());
        keys.insert("k3".to_owned(), k3.verifying_key().to_bytes());
        let root = OrgQuorumTrustRoot {
            signer_set_epoch: 1,
            keys,
        };

        let rt = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?;
        rt.register_org_quorum_root("acme", root.clone())?;
        // Persist epoch-1 root so reopening starts from the pinned trust root.
        let roots_json = serde_json::json!({
            "schema_ver": 1,
            "roots": {
                "acme": {
                    "signer_set_epoch": 1,
                    "keys": {
                        "k1": hex_lower(&k1.verifying_key().to_bytes()),
                        "k2": hex_lower(&k2.verifying_key().to_bytes()),
                        "k3": hex_lower(&k3.verifying_key().to_bytes()),
                    }
                }
            }
        });
        fs::write(
            state_dir.join("org-quorum-roots.json"),
            serde_json::to_vec(&roots_json)?,
        )?;

        let now_ns = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as i64;
        let deadline_ns = now_ns
            .saturating_add(ORG_QUORUM_COOLDOWN_NS)
            .saturating_add(60_000_000_000);
        let mut rotate = OrgQuorumRotateReq {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 2,
            remove_key_id: "k3".to_owned(),
            add_key_id: "k4".to_owned(),
            add_verifying_key_hex: hex_lower(&k4.verifying_key().to_bytes()),
            effective_after_ns: deadline_ns,
            signatures: Vec::new(),
        };
        rotate.signatures = vec![
            sign_org_quorum_rotate_v1(&rotate, "k1", &k1),
            sign_org_quorum_rotate_v1(&rotate, "k2", &k2),
        ];
        let (rot_bytes, _) = rt.handle_rpc(
            SocketPlane::Admin,
            &env_json(CMD_ORG_QUORUM_ROTATE, &rotate)?,
        )?;
        let rot_status: OrgFreezeStatusResp = serde_json::from_slice(&rot_bytes)?;
        assert_eq!(rot_status.signer_set_epoch, 1);
        drop(rt);

        let rt2 = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))?;
        assert_eq!(rt2.activate_due_org_rotations(deadline_ns - 1)?, 0);
        assert_eq!(rt2.activate_due_org_rotations(deadline_ns)?, 1);

        let future_ns = i64::MAX / 4;
        let mut stale = OrgMdmEnvelopeV2 {
            schema_ver: 2,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 2,
            policy_epoch: 1,
            not_after_ns: future_ns,
            max_wall_ns: 86_400_000_000_000,
            cedar_payload: FORBID_CEDAR.to_owned(),
            signatures: Vec::new(),
        };
        stale.signatures = vec![
            sign_org_mdm_v2(&stale, "k1", &k1),
            sign_org_mdm_v2(&stale, "k3", &k3),
        ];
        assert!(
            rt2.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_MDM_RELOAD, &stale)?)
                .is_err()
        );

        let mut valid = stale;
        valid.signatures = vec![
            sign_org_mdm_v2(&valid, "k1", &k1),
            sign_org_mdm_v2(&valid, "k4", &k4),
        ];
        let (ok_bytes, _) =
            rt2.handle_rpc(SocketPlane::Admin, &env_json(CMD_ORG_MDM_RELOAD, &valid)?)?;
        let ok_status: OrgFreezeStatusResp = serde_json::from_slice(&ok_bytes)?;
        assert_eq!(ok_status.signer_set_epoch, 2);
        drop(rt2);

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn org_quorum_pending_symlink_fails_closed_on_open() -> TestResult {
        let base = make_temp_dir("symlink-pending")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;
        let target = base.join("outside.json");
        fs::write(&target, br#"{"schema_ver":1,"pending":{}}"#)?;
        std::os::unix::fs::symlink(&target, state_dir.join("org-quorum-pending.json"))?;

        assert!(
            DaemonRuntime::open(DaemonConfig::zero_config(state_dir, work_dir)).is_err(),
            "symlinked org-quorum-pending.json must fail closed"
        );
        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn cmd_audit_envelope_persists_seam04_finops_and_rejects_unknown_fields() -> TestResult {
        use srx_kernel::FinOpsExtV1;
        use srx_proto::ComputeReceiptDto;
        use srx_proto::rpc_kind::CMD_AUDIT_ENVELOPE;
        use srx_store::{AuditExportQuery, AuditStore, AuditTable};

        let base = make_temp_dir("seam04-envelope")?;
        let state_dir = base.join("state");
        let work_dir = base.join("work");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&work_dir)?;

        let rt = DaemonRuntime::open(DaemonConfig::zero_config(state_dir.clone(), work_dir))?;
        let rev_hex = "a".repeat(64);
        let att_hex = "b".repeat(64);
        let lease_id = "01900000-0000-7000-8000-000000000001";
        let traceparent = "00-11000000000000000000000000000000-2200000000000000-00";
        let valid_ext = serde_json::json!({
            "srx_finops_v1": {
                "schema_ver": 1,
                "bucket": "llm",
                "estimated": false,
                "cost_center": "eng-101",
                "pricing_rev": rev_hex,
                "route_attestation_sha256": att_hex,
                "spend_lease_id": lease_id,
                "traceparent": traceparent,
            },
            "finops": {
                "model_id": "gpt-5",
                "mesh_local_offloaded_input_tokens": 10_000,
                "mesh_local_offloaded_output_tokens": 2_000,
                "prefix_cache_hit_tokens": 5_000,
            }
        })
        .to_string();

        let dto = ComputeReceiptDto {
            receipt_id: [0x61; 16],
            idempotency_key: [0x62; 16],
            request_digest: [0x63; 32],
            change_id: [0x64; 16],
            target_id: "quick".to_owned(),
            input_digest: [0x65; 32],
            duration_ms: 42,
            llm_ms: 40,
            cost_micro_usd: 0,
            ext_jcs: valid_ext,
            created_ns: 1_000,
        };
        let valid_req = serde_json::json!({
            "category": "ComputeReceipt",
            "payload_json": serde_json::to_string(&dto)?,
        });
        rt.handle_rpc(
            SocketPlane::Worker,
            &env_json(CMD_AUDIT_ENVELOPE, &valid_req)?,
        )?;

        // Unknown field inside srx_finops_v1 must fail closed.
        let mut bad_dto = dto;
        bad_dto.receipt_id = [0x66; 16];
        bad_dto.idempotency_key = [0x67; 16];
        bad_dto.ext_jcs = serde_json::json!({
            "srx_finops_v1": {
                "schema_ver": 1,
                "bucket": "llm",
                "estimated": false,
                "extra": true,
            }
        })
        .to_string();
        let bad_req = serde_json::json!({
            "category": "ComputeReceipt",
            "payload_json": serde_json::to_string(&bad_dto)?,
        });
        assert!(
            rt.handle_rpc(
                SocketPlane::Worker,
                &env_json(CMD_AUDIT_ENVELOPE, &bad_req)?
            )
            .is_err()
        );
        drop(rt);

        let audit = AuditStore::open_read_only(&state_dir.join("srx-audit.db"))?;
        audit.verify_all_chains()?;
        let export = audit.export_verified(&AuditExportQuery {
            tables: vec![AuditTable::ComputeReceipts],
            since_seq: 1,
            until_seq: None,
            change_id_hex: None,
            max_rows: 10,
        })?;
        assert_eq!(export.rows.len(), 1);
        let ext_raw = export.rows[0]
            .record
            .get("ext_jcs")
            .and_then(serde_json::Value::as_str)
            .ok_or("missing ext_jcs")?;
        let extracted =
            FinOpsExtV1::extract_from_ext_jcs(ext_raw)?.ok_or("missing srx_finops_v1")?;
        assert_eq!(extracted.cost_center.as_deref(), Some("eng-101"));
        assert_eq!(extracted.pricing_rev.as_deref(), Some(rev_hex.as_str()));
        assert_eq!(
            extracted.route_attestation_sha256.as_deref(),
            Some(att_hex.as_str())
        );
        assert_eq!(extracted.spend_lease_id.as_deref(), Some(lease_id));
        assert_eq!(extracted.traceparent.as_deref(), Some(traceparent));

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }
}
