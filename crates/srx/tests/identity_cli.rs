#![forbid(unsafe_code)]

use srx_kit::TvEnrollmentView;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let p = std::env::temp_dir().join(format!("srx-id-cli-{tag}-{}-{nanos}", std::process::id()));
    let _ = fs::create_dir_all(&p);
    p
}

fn run_srx(args: &[&str]) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let out = Command::new(SRX_BIN).args(args).output()?;
    if !out.status.success() {
        return Err(format!(
            "srx {args:?} failed: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

#[test]
fn identity_cli_covers_cuj1_through_cuj4_and_doctor_identity()
-> Result<(), Box<dyn std::error::Error>> {
    let state_a = temp_dir("host-a");
    let state_b = temp_dir("host-b");
    let sa = state_a.to_str().ok_or("non-utf8 path")?;
    let sb = state_b.to_str().ok_or("non-utf8 path")?;

    // CUJ 1: init, status, recovery export, doctor --identity.
    let init = run_srx(&["id", "init", "--label", "Desk", "--state-dir", sa, "--json"])?;
    let srx_id = init["srx_id"].as_str().ok_or("missing srx_id")?;
    let kit = init["recovery_kit"]
        .as_str()
        .ok_or("missing recovery_kit")?;
    assert!(srx_id.starts_with("srx:id:"));
    assert!(kit.starts_with("SRX-RK1-"));

    let status = run_srx(&["id", "status", "--state-dir", sa, "--json"])?;
    assert_eq!(status["active"], serde_json::json!(true));
    assert_eq!(status["srx_id"], serde_json::json!(srx_id));

    let rec_export = run_srx(&["id", "recovery", "export", "--state-dir", sa, "--json"])?;
    assert_eq!(rec_export["key_prefix"], serde_json::json!("SRX-RK1-"));
    assert!(!rec_export.to_string().contains(kit));

    let doctor = run_srx(&["doctor", "--identity", "--state-dir", sa, "--json"])?;
    assert_eq!(doctor["active"], serde_json::json!(true));
    assert!(!doctor.to_string().contains("SRX-RK1-"));

    // CUJ 2: add laptop + link-tv ABCD-1234 + list.
    let laptop_hex = "22".repeat(32);
    let added = run_srx(&[
        "id",
        "device",
        "add",
        "--label",
        "Laptop",
        "--surface",
        "desktop",
        "--node-id",
        &laptop_hex,
        "--state-dir",
        sa,
        "--json",
    ])?;
    assert_eq!(added["vault_mask"], serde_json::json!(3));
    assert_eq!(added["read_only"], serde_json::json!(false));

    let tv = run_srx(&[
        "id",
        "link-tv",
        "ABCD-1234",
        "--label",
        "Office TV",
        "--state-dir",
        sa,
        "--json",
    ])?;
    assert_eq!(tv["vault_mask"], serde_json::json!(1));
    assert_eq!(tv["read_only"], serde_json::json!(true));

    let list = run_srx(&["id", "device", "list", "--state-dir", sa, "--json"])?;
    assert_eq!(list.as_array().map(Vec::len), Some(3));

    // CUJ 3: revoke laptop rotates both vaults.
    let rev = run_srx(&[
        "id",
        "device",
        "revoke",
        "--node-id",
        &laptop_hex,
        "--reason",
        "replaced",
        "--state-dir",
        sa,
        "--json",
    ])?;
    assert_eq!(rev["rotated_epochs"].as_array().map(Vec::len), Some(2));

    let sync = run_srx(&["id", "sync", "--state-dir", sa, "--json"])?;
    assert_eq!(sync["code"], serde_json::json!("ID_AIRGAP_BLOCKED"));

    // CUJ 1 unlink.
    let unlink = run_srx(&["id", "unlink", "--state-dir", sa, "--json"])?;
    assert_eq!(unlink["unlinked"], serde_json::json!(true));
    let inactive = run_srx(&["id", "status", "--state-dir", sa, "--json"])?;
    assert_eq!(inactive["active"], serde_json::json!(false));

    // CUJ 4: fresh host restores identical SrxId from SRX-RK1- Recovery Kit.
    let recovered = run_srx(&[
        "id",
        "recovery",
        "import",
        "--kit",
        kit,
        "--state-dir",
        sb,
        "--json",
    ])?;
    assert_eq!(recovered["srx_id"], serde_json::json!(srx_id));

    // Verify TvEnrollmentView stays distinct from StepUpChallenge (INV-SURF-10).
    let view = TvEnrollmentView::new("abcd-1234", srx_id, 120)
        .map_err(|e| format!("TvEnrollmentView: {e}"))?;
    assert!(view.is_enrollment_not_step_up);
    assert_eq!(view.pairing_code, "ABCD-1234");
    assert!(view.banner.contains("Read-Only Vault 0"));
    assert!(TvEnrollmentView::new("BAD!", srx_id, 60).is_err());

    let _ = fs::remove_dir_all(&state_a);
    let _ = fs::remove_dir_all(&state_b);
    Ok(())
}
