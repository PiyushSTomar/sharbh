//! CLI integration tests for `ADR-0018` (`srx proximity`).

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
    let p = std::env::temp_dir().join(format!("srx-prox-cli-{tag}-{}-{nanos}", std::process::id()));
    let _ = fs::create_dir_all(&p);
    p
}

#[test]
fn proximity_help_lists_expected_subcommands() -> Result<(), String> {
    let out = Command::new(SRX_BIN)
        .args(["proximity", "--help"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    for sub in ["enable", "disable", "status", "pair", "enqueue"] {
        assert!(
            text.contains(sub),
            "proximity --help missing `{sub}`: {text}"
        );
    }
    Ok(())
}

#[test]
fn proximity_lifecycle_ttl_caps_and_privacy_safe_status() -> Result<(), String> {
    let base = temp_dir("lifecycle");
    let state = base.join("state");

    // AirgapLocal and >24h TTL must fail closed.
    let airgap = Command::new(SRX_BIN)
        .args(["proximity", "enable", "--egress", "airgap", "--state-dir"])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!airgap.status.success());

    let bad_ttl = Command::new(SRX_BIN)
        .args(["proximity", "enable", "--ttl", "25h", "--state-dir"])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_ttl.status.success());

    // Enable 4h foreground session on LAN tier.
    let en = Command::new(SRX_BIN)
        .args([
            "proximity",
            "enable",
            "--ttl",
            "4h",
            "--egress",
            "lan",
            "--json",
            "--state-dir",
        ])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        en.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&en.stderr)
    );
    let en_json: serde_json::Value =
        serde_json::from_slice(&en.stdout).map_err(|e| format!("invalid enable JSON: {e}"))?;
    assert_eq!(en_json["active"], true);
    assert_eq!(en_json["badge"], "BLE:ACTIVE");
    let disc = en_json["disclosure"].as_str().unwrap_or("");
    assert!(disc.contains("0x2A00"));
    assert!(disc.contains("controller power"));

    // Pair validation.
    let bad_pair = Command::new(SRX_BIN)
        .args([
            "proximity",
            "pair",
            "--peer-id",
            "short",
            "--label",
            "dev",
            "--state-dir",
        ])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_pair.status.success());

    let good_peer = "ab".repeat(32);
    let ok_pair = Command::new(SRX_BIN)
        .args([
            "proximity",
            "pair",
            "--peer-id",
            &good_peer,
            "--label",
            "peer-laptop",
            "--json",
            "--state-dir",
        ])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(ok_pair.status.success());

    // 80 KiB payload requires --confirm-large.
    let medium = base.join("medium.bin");
    fs::write(&medium, vec![0x77u8; 80 * 1024]).map_err(|e| e.to_string())?;
    let no_confirm = Command::new(SRX_BIN)
        .args(["proximity", "enqueue", "--state-dir"])
        .arg(&state)
        .arg(&medium)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!no_confirm.status.success());

    let with_confirm = Command::new(SRX_BIN)
        .args([
            "proximity",
            "enqueue",
            "--confirm-large",
            "--json",
            "--state-dir",
        ])
        .arg(&state)
        .arg(&medium)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(with_confirm.status.success());

    // 2 MiB payload fails closed with `srx bundle export --change chg-2m`.
    let big = base.join("big.bin");
    fs::write(&big, vec![0x99u8; 2 * 1024 * 1024]).map_err(|e| e.to_string())?;
    let big_out = Command::new(SRX_BIN)
        .args([
            "proximity",
            "enqueue",
            "--confirm-large",
            "--change",
            "chg-2m",
            "--state-dir",
        ])
        .arg(&state)
        .arg(&big)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!big_out.status.success());
    let big_err = String::from_utf8_lossy(&big_out.stderr);
    assert!(
        big_err.contains("srx bundle export --change chg-2m"),
        "expected bundle export hint, got: {big_err}"
    );

    // Privacy-safe status emits zero secret contents or MAC addresses.
    let status = Command::new(SRX_BIN)
        .args(["proximity", "status", "--json", "--state-dir"])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(status.status.success());
    let st_text = String::from_utf8_lossy(&status.stdout);
    assert!(!st_text.contains("mac_addr"));
    assert!(!st_text.contains("aa:bb:cc"));
    let st_json: serde_json::Value =
        serde_json::from_str(&st_text).map_err(|e| format!("invalid status JSON: {e}"))?;
    assert_eq!(st_json["active"], true);
    assert_eq!(st_json["queued_payloads"], 1);

    // Simulated wake-up past 4h TTL auto-stops session.
    let future_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(0)
        .saturating_add(5 * 3_600 * 1_000_000_000);
    let expired = Command::new(SRX_BIN)
        .args(["proximity", "status", "--now-unix-ns"])
        .arg(future_ns.to_string())
        .args(["--json", "--state-dir"])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(expired.status.success());
    let exp_json: serde_json::Value = serde_json::from_slice(&expired.stdout)
        .map_err(|e| format!("invalid expired JSON: {e}"))?;
    assert_eq!(exp_json["active"], false);
    assert_eq!(exp_json["remaining_ttl_secs"], 0);

    // Disable clears session cleanly.
    let dis = Command::new(SRX_BIN)
        .args(["proximity", "disable", "--json", "--state-dir"])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(dis.status.success());
    let dis_json: serde_json::Value =
        serde_json::from_slice(&dis.stdout).map_err(|e| format!("invalid disable JSON: {e}"))?;
    assert_eq!(dis_json["active"], false);

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn proximity_probe_fails_closed_on_bad_override_and_reports_cleanly() -> Result<(), String> {
    let base = temp_dir("probe");
    let _ = fs::create_dir_all(&base);

    // Nonexistent override fails closed.
    let bad = Command::new(SRX_BIN)
        .args(["proximity", "probe", "--json"])
        .env("SRX_PROXIMITY_BIN", "/nonexistent/srx-proximity")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad.status.success());

    // Symlink override fails closed on Unix.
    #[cfg(unix)]
    {
        let link = base.join("sym-proximity");
        std::os::unix::fs::symlink(SRX_BIN, &link).map_err(|e| e.to_string())?;
        let sym_out = Command::new(SRX_BIN)
            .args(["proximity", "probe", "--json"])
            .env("SRX_PROXIMITY_BIN", &link)
            .output()
            .map_err(|e| e.to_string())?;
        assert!(!sym_out.status.success());
    }

    // Valid worker override (if provided) or absent worker emits disclosure and boolean worker_available.
    let mut cmd = Command::new(SRX_BIN);
    cmd.args(["proximity", "probe", "--json"]);
    let has_override = std::env::var_os("SRX_PROXIMITY_BIN").is_some_and(|v| !v.is_empty());
    let out = cmd.output().map_err(|e| e.to_string())?;
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("invalid probe JSON: {e}"))?;
    assert!(json["worker_available"].is_boolean());
    if has_override {
        assert_eq!(json["worker_available"], true);
    }
    assert!(json["disclosure"].as_str().unwrap_or("").contains("0x2A00"));

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn proximity_cli_pair_and_unpair_roundtrip_and_fail_closed() -> Result<(), String> {
    let base = temp_dir("unpair");
    let state = base.join("state");
    let peer = "cd".repeat(32);

    // Pair one valid peer.
    let pair = Command::new(SRX_BIN)
        .args([
            "proximity",
            "pair",
            "--peer-id",
            &peer,
            "--label",
            "peer-tablet",
            "--json",
            "--state-dir",
        ])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(pair.status.success());

    let st1 = Command::new(SRX_BIN)
        .args(["proximity", "status", "--json", "--state-dir"])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(st1.status.success());
    let st1_json: serde_json::Value =
        serde_json::from_slice(&st1.stdout).map_err(|e| format!("invalid status JSON: {e}"))?;
    assert_eq!(st1_json["paired_peers"], 1);

    // Malformed and unknown peer IDs fail closed.
    let bad = Command::new(SRX_BIN)
        .args(["proximity", "unpair", "--peer-id", "short", "--state-dir"])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad.status.success());

    let missing = Command::new(SRX_BIN)
        .args([
            "proximity",
            "unpair",
            "--peer-id",
            &"ef".repeat(32),
            "--state-dir",
        ])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!missing.status.success());

    // Valid unpair removes peer and leaves paired_peers == 0.
    let unpair = Command::new(SRX_BIN)
        .args([
            "proximity",
            "unpair",
            "--peer-id",
            &peer,
            "--json",
            "--state-dir",
        ])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        unpair.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&unpair.stderr)
    );
    let up_json: serde_json::Value =
        serde_json::from_slice(&unpair.stdout).map_err(|e| format!("invalid unpair JSON: {e}"))?;
    assert_eq!(up_json["unpaired"], true);
    assert_eq!(up_json["peer_id"], peer);
    assert_eq!(up_json["remaining_paired_peers"], 0);

    let st2 = Command::new(SRX_BIN)
        .args(["proximity", "status", "--json", "--state-dir"])
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(st2.status.success());
    let st2_json: serde_json::Value =
        serde_json::from_slice(&st2.stdout).map_err(|e| format!("invalid status JSON: {e}"))?;
    assert_eq!(st2_json["paired_peers"], 0);

    let _ = fs::remove_dir_all(&base);
    Ok(())
}
