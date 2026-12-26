//! CLI integration tests for adaptive fidelity flags, `TERM=dumb` routing, and doctor probes.

use std::process::Command;

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");

#[test]
fn doctor_json_reports_adaptive_fidelity_flags_and_env_override() -> Result<(), String> {
    let out = Command::new(SRX_BIN)
        .args([
            "--fidelity-profile",
            "flat",
            "--backdrop-mode",
            "opaque",
            "doctor",
            "--json",
        ])
        .env_remove("SRX_RENDER_PROFILE")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let af = doc
        .get("adaptive_fidelity")
        .ok_or_else(|| "missing adaptive_fidelity object".to_owned())?;
    assert_eq!(af["requested_profile"], "flat");
    assert!(af["effective_profile"].is_string());
    assert!(af["clamp_reason"].is_null() || af["clamp_reason"].is_string());
    assert_eq!(af["shader_pass"], "none");
    assert_eq!(af["shader_breaker_tripped"], false);
    assert_eq!(af["offscreen_targets_allocated"], 0);
    assert_eq!(af["backdrop_mode"], "opaque");
    assert!(af["cpu_cores"].as_u64().is_some_and(|c| c >= 1));
    assert!(af["power_state"].is_string());
    assert!(af["thermal_state"].is_string());
    for key in [
        "display",
        "gpu",
        "memory",
        "power",
        "thermal",
        "remote",
        "accessibility",
    ] {
        let val = af["probe_health"][key]
            .as_str()
            .ok_or_else(|| format!("missing probe_health.{key}"))?;
        assert!(
            matches!(val, "live" | "degraded" | "unsupported"),
            "unexpected probe_health.{key}: {val}"
        );
    }

    let env_out = Command::new(SRX_BIN)
        .args(["doctor", "--json"])
        .env("SRX_RENDER_PROFILE", "balanced")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        env_out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&env_out.stderr)
    );
    let env_doc: serde_json::Value =
        serde_json::from_slice(&env_out.stdout).map_err(|e| e.to_string())?;
    assert_eq!(
        env_doc["adaptive_fidelity"]["requested_profile"],
        "balanced"
    );

    // Legacy v0.0.1 alias "full" resolves to canonical "layered"; "f5" resolves to "optical".
    let full_out = Command::new(SRX_BIN)
        .args(["--fidelity-profile", "full", "doctor", "--json"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(full_out.status.success());
    let full_doc: serde_json::Value =
        serde_json::from_slice(&full_out.stdout).map_err(|e| e.to_string())?;
    assert_eq!(
        full_doc["adaptive_fidelity"]["requested_profile"],
        "layered"
    );
    let opt_out = Command::new(SRX_BIN)
        .args(["--fidelity-profile", "f5", "doctor", "--json"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(opt_out.status.success());
    let opt_doc: serde_json::Value =
        serde_json::from_slice(&opt_out.stdout).map_err(|e| e.to_string())?;
    assert_eq!(opt_doc["adaptive_fidelity"]["requested_profile"], "optical");

    let bad = Command::new(SRX_BIN)
        .args(["--fidelity-profile", "bogus", "doctor", "--json"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad.status.success());
    Ok(())
}

#[test]
fn surface_json_honors_term_dumb_and_explicit_tui() -> Result<(), String> {
    let dumb = Command::new(SRX_BIN)
        .args(["surface", "--json"])
        .env("TERM", "dumb")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        dumb.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&dumb.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&dumb.stdout).map_err(|e| e.to_string())?;
    assert_eq!(doc["term_dumb"], true);
    assert_ne!(doc["selected"], "Gui");
    assert!(doc["remote_session"].is_string());

    let tui = Command::new(SRX_BIN)
        .args(["surface", "--tui", "--json"])
        .env("TERM", "dumb")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        tui.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&tui.stderr)
    );
    let tui_doc: serde_json::Value =
        serde_json::from_slice(&tui.stdout).map_err(|e| e.to_string())?;
    assert_eq!(tui_doc["selected"], "Tui");
    assert_eq!(tui_doc["term_dumb"], true);
    Ok(())
}

#[test]
fn doctor_json_loads_user_global_surface_config_and_respects_cli_override() -> Result<(), String> {
    let xdg = std::env::temp_dir().join(format!("srx-cli-xdg-surface-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&xdg);
    let cfg_dir = xdg.join("srx");
    std::fs::create_dir_all(&cfg_dir).map_err(|e| e.to_string())?;
    let cfg_path = cfg_dir.join("config.toml");
    std::fs::write(
        &cfg_path,
        "[surface]\nprofile = \"flat\"\nlevel_pct = 40\nbackdrop_mode = \"opaque\"\n",
    )
    .map_err(|e| e.to_string())?;

    let from_cfg = Command::new(SRX_BIN)
        .args(["doctor", "--json"])
        .env("XDG_CONFIG_HOME", &xdg)
        .env_remove("SRX_RENDER_PROFILE")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        from_cfg.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&from_cfg.stderr)
    );
    let cfg_doc: serde_json::Value =
        serde_json::from_slice(&from_cfg.stdout).map_err(|e| e.to_string())?;
    assert_eq!(cfg_doc["adaptive_fidelity"]["requested_profile"], "flat");
    assert_eq!(cfg_doc["adaptive_fidelity"]["backdrop_mode"], "opaque");

    let overridden = Command::new(SRX_BIN)
        .args([
            "--fidelity-profile",
            "balanced",
            "--backdrop-mode",
            "vibrancy",
            "doctor",
            "--json",
        ])
        .env("XDG_CONFIG_HOME", &xdg)
        .env_remove("SRX_RENDER_PROFILE")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        overridden.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&overridden.stderr)
    );
    let ov_doc: serde_json::Value =
        serde_json::from_slice(&overridden.stdout).map_err(|e| e.to_string())?;
    assert_eq!(ov_doc["adaptive_fidelity"]["requested_profile"], "balanced");
    assert_eq!(ov_doc["adaptive_fidelity"]["backdrop_mode"], "vibrancy");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let real = xdg.join("real.toml");
        std::fs::rename(&cfg_path, &real).map_err(|e| e.to_string())?;
        symlink(&real, &cfg_path).map_err(|e| e.to_string())?;
        let sym_out = Command::new(SRX_BIN)
            .args(["doctor", "--json"])
            .env("XDG_CONFIG_HOME", &xdg)
            .env_remove("SRX_RENDER_PROFILE")
            .output()
            .map_err(|e| e.to_string())?;
        assert!(sym_out.status.success());
        let sym_doc: serde_json::Value =
            serde_json::from_slice(&sym_out.stdout).map_err(|e| e.to_string())?;
        assert_eq!(sym_doc["adaptive_fidelity"]["backdrop_mode"], "auto");
    }

    let _ = std::fs::remove_dir_all(&xdg);
    Ok(())
}
