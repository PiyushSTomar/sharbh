//! Pure-Rust enterprise readiness suite: Pilot `#1` kit, `M4`/`G14` gates, and `OQ-B2` FIPS audit.
//!
//! Zero external dependencies (`std` only). Never fabricates LOI, hardware, or anchor-PO passes.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Required Track A `deny.toml` crypto bans preserved until `OQ-B2` closes (`ADR-0010`).
const REQUIRED_TRACK_A_BANS: [&str; 4] = ["aws-lc-rs", "aws-lc-sys", "openssl-sys", "native-tls"];

/// FIPS 180-4/202 digest allowlist targeted by `ADD-FIPS` (`ADR-0010`, `OQ-B2`).
const FIPS_DIGEST_ALLOWLIST: [&str; 5] = ["SHA-256", "SHA-384", "SHA-512", "SHA3-256", "SHAKE256"];

/// Public `Apache-2.0` seam markers required before Pilot `#1` (`design/enterprise.md` §3).
const REQUIRED_PUBLIC_SEAMS: [(&str, &str, &str); 9] = [
    ("SEAM-01", "crates/srxd/src/lib.rs", "MAX_ADVISORY_DB_BYTES"),
    (
        "SEAM-03",
        "crates/srx-proto/src/daemon_rpc.rs",
        "CMD_ORG_MDM_RELOAD",
    ),
    ("SEAM-04", "crates/srx-kernel/src/audit.rs", "FinOpsExtV1"),
    (
        "SpendLeaseV1",
        "crates/srx-proto/src/daemon_rpc.rs",
        "pub struct SpendLeaseV1",
    ),
    (
        "PricingRateCardV1",
        "crates/srx-proto/src/daemon_rpc.rs",
        "pub struct PricingRateCardV1",
    ),
    (
        "PolicyImport",
        "crates/srx/src/org.rs",
        "pub fn cmd_policy_import",
    ),
    ("ServeFinOps", "crates/srx-llm/src/main.rs", "srx_finops_v1"),
    (
        "Gate4-Repro",
        "crates/srx-xtask/src/repro.rs",
        "pub fn run_verify_repro",
    ),
    (
        "H1-Overlay-SMT",
        "crates/srx-verify/src/cedar_smt.rs",
        "pub fn verify_org_mdm_v2_overlay_formal",
    ),
];

/// Canonical `Shulni` gates tracked for `M4` and `SN-QUAL`.
const SHULNI_TRACKED_GATES: [&str; 6] = ["G0", "G1", "G2", "G5", "G8", "G14"];

/// Canonical `Prangri` roadmap gates tracked for `PN-SBC` and `PN-HMI`.
const PRANGRI_ROADMAP_GATES: [&str; 5] = [
    "G14-HW-PI-ZERO",
    "G13-HW-KMS-SOAK",
    "G16-ABI-FLAT-SLAB",
    "SN-PREREQ-1-3",
    "OS-IME-DPI-SPIKE",
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct PilotAudit {
    zero_entitlement_ok: bool,
    zero_entitlement_errors: Vec<String>,
    org_mdm_ok: bool,
    org_addon_ok: bool,
    seams_present: Vec<String>,
    seams_missing: Vec<String>,
    drill_ran: bool,
    drill_ok: Option<bool>,
    drill_error: Option<String>,
}

impl PilotAudit {
    fn technical_ready(&self) -> bool {
        self.zero_entitlement_ok
            && self.org_mdm_ok
            && self.org_addon_ok
            && self.seams_missing.is_empty()
            && self.drill_ok.unwrap_or(true)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GateLedgerSummary {
    shulni_present: bool,
    shulni_gates: BTreeMap<String, String>,
    shulni_has_g0_receipt: bool,
    shulni_has_g2_receipt: bool,
    prangri_present: bool,
    prangri_live_total: usize,
    prangri_live_pass: usize,
    prangri_roadmap: BTreeMap<String, String>,
    blockers: Vec<String>,
}

impl GateLedgerSummary {
    fn gate_is_ready(status: Option<&String>) -> bool {
        matches!(
            status.map(|s| s.to_ascii_lowercase()).as_deref(),
            Some("pass" | "measured")
        )
    }

    fn m4_ready(&self) -> bool {
        self.shulni_present
            && Self::gate_is_ready(self.shulni_gates.get("G0"))
            && Self::gate_is_ready(self.shulni_gates.get("G2"))
            && Self::gate_is_ready(self.shulni_gates.get("G14"))
    }

    fn sn_qual_ready(&self) -> bool {
        self.m4_ready()
            && Self::gate_is_ready(self.shulni_gates.get("G5"))
            && Self::gate_is_ready(self.shulni_gates.get("G8"))
    }

    fn pn_sbc_ready(&self) -> bool {
        self.prangri_present && Self::gate_is_ready(self.prangri_roadmap.get("G14-HW-PI-ZERO"))
    }

    fn pn_hmi_ready(&self) -> bool {
        self.pn_sbc_ready() && self.m4_ready()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FipsAudit {
    blake3_dep_crates: Vec<String>,
    blake3_src_hits: BTreeMap<String, usize>,
    sha2_dep_crates: Vec<String>,
    sha3_dep_crates: Vec<String>,
    crypto_dep_crates: Vec<String>,
    deny_bans_present: Vec<String>,
    deny_bans_missing: Vec<String>,
}

fn print_usage() {
    println!("Usage: cargo xtask enterprise <pilot|gates|fips-audit|readiness> [flags...]");
    println!("  pilot [--json] [--skip-drill]     Check Pilot #1 kit, public seams, and drill");
    println!("  gates [--json] [--strict]         Audit Shulni M4 and Prangri G14 gate ledgers");
    println!("  fips-audit [--json]               Inventory BLAKE3/FIPS surfaces for OQ-B2");
    println!("  readiness [--json] [--skip-drill] Run pilot, gates, and fips-audit together");
}

fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn json_str_array(items: &[String]) -> String {
    let mut out = String::from("[");
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&json_escape(item));
        out.push('"');
    }
    out.push(']');
    out
}

fn json_str_map(map: &BTreeMap<String, String>) -> String {
    let mut out = String::from("{");
    for (idx, (k, v)) in map.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&json_escape(k));
        out.push_str("\":\"");
        out.push_str(&json_escape(v));
        out.push('"');
    }
    out.push('}');
    out
}

fn json_usize_map(map: &BTreeMap<String, usize>) -> String {
    let mut out = String::from("{");
    for (idx, (k, v)) in map.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&json_escape(k));
        out.push_str("\":");
        out.push_str(&v.to_string());
    }
    out.push('}');
    out
}

/// Extracts the first fenced Markdown code block tagged with `lang`.
fn extract_fenced_block<'a>(markdown: &'a str, lang: &str) -> Option<&'a str> {
    let open = format!("```{lang}");
    let mut in_block = false;
    let mut start = 0usize;
    let mut offset = 0usize;
    for line in markdown.split_inclusive('\n') {
        let trimmed = line.trim();
        if !in_block {
            if trimmed == open {
                in_block = true;
                start = offset + line.len();
            }
        } else if trimmed == "```" {
            return Some(&markdown[start..offset]);
        }
        offset += line.len();
    }
    None
}

fn validate_pilot_markdown(md: &str) -> (bool, bool) {
    let org_mdm_ok = extract_fenced_block(md, "json").is_some_and(|block| {
        block.contains("\"autonomy\"")
            && block.contains("\"sandbox\"")
            && block.contains("\"egress\"")
    });
    let org_addon_ok = extract_fenced_block(md, "cedar").is_some_and(|block| {
        let code_lines: String = block
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        let has_forbid = code_lines.contains("forbid");
        let has_permit = code_lines
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|tok| tok == "permit");
        has_forbid && !has_permit
    });
    (org_mdm_ok, org_addon_ok)
}

fn audit_pilot(repo_root: &Path, skip_drill: bool) -> PilotAudit {
    let mut zero_entitlement_errors = Vec::new();
    crate::validate::check_zero_entitlement_boundary(repo_root, &mut zero_entitlement_errors);
    let zero_entitlement_ok = zero_entitlement_errors.is_empty();

    let (org_mdm_ok, org_addon_ok) = match fs::read_to_string(repo_root.join("design/pilot.md")) {
        Ok(md) => validate_pilot_markdown(&md),
        Err(_) => (false, false),
    };

    let mut seams_present = Vec::new();
    let mut seams_missing = Vec::new();
    for (name, rel, needle) in REQUIRED_PUBLIC_SEAMS {
        match fs::read_to_string(repo_root.join(rel)) {
            Ok(text) if text.contains(needle) => seams_present.push(name.to_owned()),
            _ => seams_missing.push(format!("{name} ({rel}:{needle})")),
        }
    }

    let (drill_ran, drill_ok, drill_error) = if skip_drill {
        (false, None, None)
    } else {
        let opts = crate::bench::BenchProofOpts {
            as_json: false,
            skip_build: false,
            bin_dir: None,
            out_path: None,
            keep_evidence: None,
        };
        match crate::bench::run_bench_proof(repo_root, &opts) {
            Ok(()) => (true, Some(true), None),
            Err(e) => (true, Some(false), Some(e)),
        }
    };

    PilotAudit {
        zero_entitlement_ok,
        zero_entitlement_errors,
        org_mdm_ok,
        org_addon_ok,
        seams_present,
        seams_missing,
        drill_ran,
        drill_ok,
        drill_error,
    }
}

fn parse_yaml_quoted_or_bare(raw: &str) -> String {
    let t = raw.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        t[1..t.len() - 1].to_owned()
    } else {
        t.to_owned()
    }
}

/// Parses `(section, id, status)` entries from a `.srx/gates.yaml` ledger.
fn parse_gates_yaml(yaml: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut section = String::new();
    let mut current_id: Option<String> = None;
    let mut current_status: Option<String> = None;

    let flush = |out: &mut Vec<(String, String, String)>,
                 section: &str,
                 id: &mut Option<String>,
                 status: &mut Option<String>| {
        if let (Some(i), Some(s)) = (id.take(), status.take()) {
            out.push((section.to_owned(), i, s));
        } else {
            *id = None;
            *status = None;
        }
    };

    for raw_line in yaml.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !raw_line.starts_with(' ') && !raw_line.starts_with('\t') && trimmed.ends_with(':') {
            flush(&mut out, &section, &mut current_id, &mut current_status);
            section = trimmed.trim_end_matches(':').to_owned();
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- id:") {
            flush(&mut out, &section, &mut current_id, &mut current_status);
            current_id = Some(parse_yaml_quoted_or_bare(rest));
        } else if let Some(rest) = trimmed.strip_prefix("status:") {
            current_status = Some(parse_yaml_quoted_or_bare(rest));
        }
    }
    flush(&mut out, &section, &mut current_id, &mut current_status);
    out
}

fn audit_gates(repo_root: &Path) -> GateLedgerSummary {
    let mut shulni_gates = BTreeMap::new();
    let mut blockers = Vec::new();

    let shulni_yaml = repo_root.join("shulni/.srx/gates.yaml");
    let shulni_present = shulni_yaml.is_file();
    if shulni_present {
        if let Ok(text) = fs::read_to_string(&shulni_yaml) {
            for (section, id, status) in parse_gates_yaml(&text) {
                if section == "gates" && SHULNI_TRACKED_GATES.contains(&id.as_str()) {
                    if !GateLedgerSummary::gate_is_ready(Some(&status)) {
                        blockers.push(format!("shulni:{id}={status}"));
                    }
                    shulni_gates.insert(id, status);
                }
            }
        }
    } else {
        blockers.push("shulni:submodule_not_initialized".to_owned());
    }

    let shulni_has_g0_receipt = repo_root
        .join("shulni/crates/srx-sn/bench/blood/RESULTS.md")
        .is_file();
    let shulni_has_g2_receipt = repo_root
        .join("shulni/crates/srx-sn/bench/blood/G2_RESULTS.md")
        .is_file();

    let mut prangri_live_total = 0usize;
    let mut prangri_live_pass = 0usize;
    let mut prangri_roadmap = BTreeMap::new();
    let prangri_yaml = repo_root.join("prangri/.srx/gates.yaml");
    let prangri_present = prangri_yaml.is_file();
    if prangri_present {
        if let Ok(text) = fs::read_to_string(&prangri_yaml) {
            for (section, id, status) in parse_gates_yaml(&text) {
                if section == "live_gates" {
                    prangri_live_total += 1;
                    if GateLedgerSummary::gate_is_ready(Some(&status)) {
                        prangri_live_pass += 1;
                    }
                } else if section == "roadmap_gates" && PRANGRI_ROADMAP_GATES.contains(&id.as_str())
                {
                    if id == "G14-HW-PI-ZERO" && !GateLedgerSummary::gate_is_ready(Some(&status)) {
                        blockers.push(format!("prangri:{id}={status}"));
                    }
                    prangri_roadmap.insert(id, status);
                }
            }
        }
    } else {
        blockers.push("prangri:submodule_not_initialized".to_owned());
    }

    GateLedgerSummary {
        shulni_present,
        shulni_gates,
        shulni_has_g0_receipt,
        shulni_has_g2_receipt,
        prangri_present,
        prangri_live_total,
        prangri_live_pass,
        prangri_roadmap,
        blockers,
    }
}

fn count_blake3_hits_in_dir(dir: &Path, hits: &mut usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.file_type().is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("target") {
                continue;
            }
            count_blake3_hits_in_dir(&path, hits);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
            && let Ok(text) = fs::read_to_string(&path)
        {
            *hits += text.matches("blake3").count();
        }
    }
}

fn audit_fips(repo_root: &Path) -> FipsAudit {
    let mut blake3_dep_crates = Vec::new();
    let mut blake3_src_hits = BTreeMap::new();
    let mut sha2_dep_crates = Vec::new();
    let mut sha3_dep_crates = Vec::new();
    let mut crypto_dep_crates = Vec::new();

    if let Ok(entries) = fs::read_dir(repo_root.join("crates")) {
        let mut crate_dirs: Vec<_> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .collect();
        crate_dirs.sort_by_key(|e| e.file_name());

        for entry in crate_dirs {
            let name = entry.file_name().to_string_lossy().into_owned();
            let cargo_path = entry.path().join("Cargo.toml");
            if let Ok(toml) = fs::read_to_string(&cargo_path) {
                let mut in_deps = false;
                let mut has_b3 = false;
                let mut has_s2 = false;
                let mut has_s3 = false;
                let mut has_crypto = false;
                for raw in toml.lines() {
                    let line = raw.split('#').next().unwrap_or("").trim();
                    if line.starts_with('[') && line.ends_with(']') {
                        in_deps = line.contains("dependencies") && !line.contains("dev-");
                        continue;
                    }
                    if !in_deps {
                        continue;
                    }
                    let key = line
                        .split('=')
                        .next()
                        .unwrap_or("")
                        .split('.')
                        .next()
                        .unwrap_or("")
                        .trim();
                    match key {
                        "blake3" => has_b3 = true,
                        "sha2" => has_s2 = true,
                        "sha3" => has_s3 = true,
                        "rustls" | "ring" | "libcrux-ml-kem" | "libcrux-ml-dsa" => {
                            has_crypto = true;
                        }
                        _ => {}
                    }
                }
                if has_b3 {
                    blake3_dep_crates.push(name.clone());
                }
                if has_s2 {
                    sha2_dep_crates.push(name.clone());
                }
                if has_s3 {
                    sha3_dep_crates.push(name.clone());
                }
                if has_crypto {
                    crypto_dep_crates.push(name.clone());
                }
            }
            let src_dir = entry.path().join("src");
            if src_dir.is_dir() {
                let mut hits = 0usize;
                count_blake3_hits_in_dir(&src_dir, &mut hits);
                if hits > 0 {
                    blake3_src_hits.insert(name, hits);
                }
            }
        }
    }

    let deny_text = fs::read_to_string(repo_root.join("deny.toml")).unwrap_or_default();
    let mut deny_bans_present = Vec::new();
    let mut deny_bans_missing = Vec::new();
    for ban in REQUIRED_TRACK_A_BANS {
        let needle = format!("\"{ban}\"");
        if deny_text.contains(&needle) {
            deny_bans_present.push(ban.to_owned());
        } else {
            deny_bans_missing.push(ban.to_owned());
        }
    }

    FipsAudit {
        blake3_dep_crates,
        blake3_src_hits,
        sha2_dep_crates,
        sha3_dep_crates,
        crypto_dep_crates,
        deny_bans_present,
        deny_bans_missing,
    }
}

fn pilot_to_json(p: &PilotAudit) -> String {
    let drill_state = match (p.drill_ran, p.drill_ok) {
        (false, _) => "\"skipped\"",
        (true, Some(true)) => "\"pass\"",
        (true, _) => "\"fail\"",
    };
    format!(
        "{{\"technical_ready\":{},\"zero_entitlement_ok\":{},\"zero_entitlement_errors\":{},\"org_mdm_ok\":{},\"org_addon_ok\":{},\"seams_present\":{},\"seams_missing\":{},\"drill_status\":{},\"external_gate\":\"PENDING_LOI\"}}",
        p.technical_ready(),
        p.zero_entitlement_ok,
        json_str_array(&p.zero_entitlement_errors),
        p.org_mdm_ok,
        p.org_addon_ok,
        json_str_array(&p.seams_present),
        json_str_array(&p.seams_missing),
        drill_state
    )
}

fn gates_to_json(g: &GateLedgerSummary) -> String {
    format!(
        "{{\"shulni_present\":{},\"shulni_gates\":{},\"shulni_g0_receipt\":{},\"shulni_g2_receipt\":{},\"prangri_present\":{},\"prangri_live_pass\":{},\"prangri_live_total\":{},\"prangri_roadmap\":{},\"m4_ready\":{},\"sn_qual_ready\":{},\"pn_sbc_ready\":{},\"pn_hmi_ready\":{},\"blockers\":{}}}",
        g.shulni_present,
        json_str_map(&g.shulni_gates),
        g.shulni_has_g0_receipt,
        g.shulni_has_g2_receipt,
        g.prangri_present,
        g.prangri_live_pass,
        g.prangri_live_total,
        json_str_map(&g.prangri_roadmap),
        g.m4_ready(),
        g.sn_qual_ready(),
        g.pn_sbc_ready(),
        g.pn_hmi_ready(),
        json_str_array(&g.blockers),
    )
}

fn fips_to_json(f: &FipsAudit) -> String {
    let allowlist: Vec<String> = FIPS_DIGEST_ALLOWLIST
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    format!(
        "{{\"blake3_dep_count\":{},\"blake3_dep_crates\":{},\"blake3_src_hits\":{},\"sha2_dep_crates\":{},\"sha3_dep_crates\":{},\"crypto_dep_crates\":{},\"deny_bans_present\":{},\"deny_bans_missing\":{},\"fips_digest_allowlist\":{},\"external_gate\":\"PENDING_ANCHOR_PO\"}}",
        f.blake3_dep_crates.len(),
        json_str_array(&f.blake3_dep_crates),
        json_usize_map(&f.blake3_src_hits),
        json_str_array(&f.sha2_dep_crates),
        json_str_array(&f.sha3_dep_crates),
        json_str_array(&f.crypto_dep_crates),
        json_str_array(&f.deny_bans_present),
        json_str_array(&f.deny_bans_missing),
        json_str_array(&allowlist),
    )
}

fn print_pilot(p: &PilotAudit, as_json: bool) -> Result<(), String> {
    if as_json {
        println!("{}", pilot_to_json(p));
    } else {
        println!(
            "Pilot #1 kit: technical_ready={} zero_entitlement={} org_mdm={} org_addon={} seams={}/{} external_gate=PENDING_LOI",
            p.technical_ready(),
            p.zero_entitlement_ok,
            p.org_mdm_ok,
            p.org_addon_ok,
            p.seams_present.len(),
            REQUIRED_PUBLIC_SEAMS.len()
        );
        if let Some(err) = &p.drill_error {
            println!("  drill_error: {err}");
        }
    }
    if !p.technical_ready() {
        return Err(format!(
            "Pilot #1 technical readiness check failed (missing seams: {:?}, entitlement errors: {:?}).",
            p.seams_missing, p.zero_entitlement_errors
        ));
    }
    Ok(())
}

fn print_gates(g: &GateLedgerSummary, as_json: bool, strict: bool) -> Result<(), String> {
    if as_json {
        println!("{}", gates_to_json(g));
    } else {
        println!(
            "Act-2 gates: m4_ready={} sn_qual_ready={} pn_sbc_ready={} pn_hmi_ready={} prangri_live={}/{} blockers={}",
            g.m4_ready(),
            g.sn_qual_ready(),
            g.pn_sbc_ready(),
            g.pn_hmi_ready(),
            g.prangri_live_pass,
            g.prangri_live_total,
            g.blockers.len()
        );
        for b in &g.blockers {
            println!("  blocker: {b}");
        }
    }
    if strict && !g.blockers.is_empty() {
        return Err(format!(
            "Act-2 gate check failed in --strict mode: {}",
            g.blockers.join(", ")
        ));
    }
    Ok(())
}

fn print_fips(f: &FipsAudit, as_json: bool) -> Result<(), String> {
    if as_json {
        println!("{}", fips_to_json(f));
    } else {
        println!(
            "OQ-B2 FIPS audit: blake3_deps={} blake3_src_crates={} sha2_deps={} sha3_deps={} crypto_deps={} deny_bans={}/{} external_gate=PENDING_ANCHOR_PO",
            f.blake3_dep_crates.len(),
            f.blake3_src_hits.len(),
            f.sha2_dep_crates.len(),
            f.sha3_dep_crates.len(),
            f.crypto_dep_crates.len(),
            f.deny_bans_present.len(),
            REQUIRED_TRACK_A_BANS.len()
        );
    }
    if !f.deny_bans_missing.is_empty() {
        return Err(format!(
            "deny.toml is missing required ADR-0010 bans: {}",
            f.deny_bans_missing.join(", ")
        ));
    }
    Ok(())
}

/// Entry point for `cargo xtask enterprise`.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        print_usage();
        return Err("Missing enterprise subcommand.".to_owned());
    };
    let rest = &args[1..];
    let mut as_json = false;
    let mut skip_drill = false;
    let mut strict = false;
    for flag in rest {
        match flag.as_str() {
            "--json" => as_json = true,
            "--skip-drill" => skip_drill = true,
            "--strict" => strict = true,
            "-h" | "--help" | "help" => {
                print_usage();
                return Ok(());
            }
            other => return Err(format!("Unknown enterprise flag '{other}'.")),
        }
    }

    match sub {
        "pilot" => {
            let p = audit_pilot(repo_root, skip_drill);
            print_pilot(&p, as_json)
        }
        "gates" => {
            let g = audit_gates(repo_root);
            print_gates(&g, as_json, strict)
        }
        "fips-audit" => {
            let f = audit_fips(repo_root);
            print_fips(&f, as_json)
        }
        "readiness" => {
            let p = audit_pilot(repo_root, skip_drill);
            let g = audit_gates(repo_root);
            let f = audit_fips(repo_root);
            if as_json {
                println!(
                    "{{\"pilot\":{},\"gates\":{},\"fips_audit\":{}}}",
                    pilot_to_json(&p),
                    gates_to_json(&g),
                    fips_to_json(&f)
                );
            } else {
                let _ = print_pilot(&p, false);
                let _ = print_gates(&g, false, false);
                let _ = print_fips(&f, false);
            }
            if !p.technical_ready() {
                return Err("Enterprise readiness failed: pilot kit check failed.".to_owned());
            }
            if !f.deny_bans_missing.is_empty() {
                return Err(format!(
                    "Enterprise readiness failed: deny.toml missing bans {:?}.",
                    f.deny_bans_missing
                ));
            }
            Ok(())
        }
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("Unknown enterprise subcommand '{other}'."))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(tag: &str) -> Result<std::path::PathBuf, String> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-xtask-ent-{tag}-{stamp}"));
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(dir)
    }

    #[test]
    fn pilot_markdown_validator_accepts_forbid_and_rejects_permit() {
        let good = r#"
```json
{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal"}
```
```cedar
// comment mentioning permit
forbid (principal, action == Srx::Action::"ForcePush", resource);
```
"#;
        assert_eq!(validate_pilot_markdown(good), (true, true));

        let bad_permit = r#"
```json
{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal"}
```
```cedar
forbid (principal, action == Srx::Action::"ForcePush", resource);
permit (principal, action == Srx::Action::"EgressHttp", resource);
```
"#;
        assert_eq!(validate_pilot_markdown(bad_permit), (true, false));
    }

    #[test]
    fn gates_ledger_parser_reports_blockers_and_strict_mode_fails() -> Result<(), String> {
        let dir = tmp_dir("gates")?;
        fs::create_dir_all(dir.join("shulni/.srx")).map_err(|e| e.to_string())?;
        fs::create_dir_all(dir.join("prangri/.srx")).map_err(|e| e.to_string())?;
        fs::write(
            dir.join("shulni/.srx/gates.yaml"),
            "gates:\n  - id: \"G0\"\n    status: \"harness_ready\"\n  - id: \"G2\"\n    status: \"harness_ready\"\n  - id: \"G14\"\n    status: \"planned\"\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            dir.join("prangri/.srx/gates.yaml"),
            "live_gates:\n  - id: \"W1\"\n    status: \"pass\"\nroadmap_gates:\n  - id: \"G14-HW-PI-ZERO\"\n    status: \"harness_ready\"\n",
        )
        .map_err(|e| e.to_string())?;

        let summary = audit_gates(&dir);
        assert!(summary.shulni_present);
        assert!(summary.prangri_present);
        assert_eq!(summary.prangri_live_pass, 1);
        assert!(!summary.m4_ready());
        assert!(!summary.pn_sbc_ready());
        assert!(summary.blockers.iter().any(|b| b == "shulni:G14=planned"));
        assert!(
            summary
                .blockers
                .iter()
                .any(|b| b == "prangri:G14-HW-PI-ZERO=harness_ready")
        );
        assert!(print_gates(&summary, false, true).is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn fips_audit_scans_blake3_and_fails_on_missing_deny_ban() -> Result<(), String> {
        let dir = tmp_dir("fips")?;
        fs::create_dir_all(dir.join("crates/demo/src")).map_err(|e| e.to_string())?;
        fs::write(
            dir.join("crates/demo/Cargo.toml"),
            "[package]\nname = \"demo\"\n[dependencies]\nblake3.workspace = true\nsha2 = \"0.10\"\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            dir.join("crates/demo/src/lib.rs"),
            "pub fn f(b: &[u8]) { let _ = blake3::hash(b); }\n",
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            dir.join("deny.toml"),
            "deny = [\"openssl-sys\", \"native-tls\", \"aws-lc-rs\"]\n",
        )
        .map_err(|e| e.to_string())?;

        let audit = audit_fips(&dir);
        assert_eq!(audit.blake3_dep_crates, vec!["demo".to_owned()]);
        assert_eq!(audit.blake3_src_hits.get("demo").copied(), Some(1));
        assert_eq!(audit.sha2_dep_crates, vec!["demo".to_owned()]);
        assert_eq!(audit.deny_bans_missing, vec!["aws-lc-sys".to_owned()]);
        assert!(print_fips(&audit, false).is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
