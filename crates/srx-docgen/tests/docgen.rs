use srx_docgen::scan::scan_repo;
use srx_docgen::{check_all, sync_repo};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_repo(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-docgen-{name}-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).ok();
    dir
}

fn seed_minimal_repo(root: &Path) {
    for sub in [
        "design",
        "dossiers/tool-a",
        "specs",
        "adr",
        "features",
        "research",
        "scripts",
    ] {
        fs::create_dir_all(root.join(sub)).ok();
    }
    fs::write(root.join("VERSION"), "0.0.1\n").ok();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/srx-docgen\"]\n",
    )
    .ok();
    fs::write(
        root.join("design/roadmap.md"),
        "# Roadmap\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n## 3. Partition\n\n| Release | Checkpoint | Count | Crates | Scope |\n| :--- | :--- | ---: | :--- | :--- |\n| **`v0.1.0`** | `0C` | 25 | `a` | All |\n| **`v0.2.0`** | `D` | 9 | `b` | All |\n| **`v0.3.0`** | `E` | 2 | `c` | All |\n| **`v0.4.0`** | `F` | 8 | `d` | All |\n\n## 4. Next\n",
    )
    .ok();
    fs::write(
        root.join("dossiers/tool-a/README.md"),
        "# Tool A\n\n* **Sharbh Verdict:** **Supersede**\n",
    )
    .ok();
    fs::write(
        root.join("specs/proto.md"),
        "# Proto\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Normative\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(
        root.join("adr/0001-ui.md"),
        "# ADR-0001: UI\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Accepted\n* **Scope:** Desktop\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(
        root.join("features/editor.md"),
        "# Editor\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(
        root.join("features/matrix.md"),
        "# Matrix\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(
        root.join("research/papers.yaml"),
        "- id: \"2612.29125v1\"\n",
    )
    .ok();
    fs::write(
        root.join("research/agents.md"),
        "# Agents\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Verified\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::create_dir_all(root.join("crates/srx-xtask")).ok();
    fs::write(
        root.join("crates/srx-xtask/Cargo.toml"),
        "[package]\nname = \"srx-xtask\"\nversion = \"0.0.1\"\n",
    )
    .ok();
    fs::write(root.join("scripts/sharbh.wxs"), "<Wix></Wix>\n").ok();
    fs::write(
        root.join("scripts/README.md"),
        "# Scripts\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n<!-- srx:sync:start:scripts_index_summary -->\nstale\n<!-- srx:sync:end:scripts_index_summary -->\n",
    )
    .ok();
    fs::write(
        root.join("README.md"),
        "# Sharbh\n\n<!-- srx:sync:start:readme_roadmap_summary -->\nstale\n<!-- srx:sync:end:readme_roadmap_summary -->\n",
    )
    .ok();
}

#[test]
fn sync_is_idempotent_and_clears_drift() {
    let dir = temp_repo("sync");
    seed_minimal_repo(&dir);

    let (_facts, before) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(before.iter().any(|v| v.code == "SYNC_DRIFT"));

    let (_facts, modified_first) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    assert_eq!(modified_first.len(), 2);

    let (_facts, modified_second) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync2 failed: {e}"));
    assert!(modified_second.is_empty());

    let (facts, after) = check_all(&dir).unwrap_or_else(|e| panic!("check2 failed: {e}"));
    assert!(after.is_empty(), "unexpected violations: {after:?}");
    assert_eq!(facts.roadmap.total, 44);
    assert_eq!(facts.dossiers.supersede, 1);

    let _ = fs::write(dir.join("scripts/legacy.sh"), "#!/usr/bin/env bash\n");
    let (_facts, with_sh) = check_all(&dir).unwrap_or_else(|e| panic!("check3 failed: {e}"));
    assert!(with_sh.iter().any(|v| v.code == "SHELL_SCRIPT_FORBIDDEN"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_catches_all_violation_codes() {
    let dir = temp_repo("violations");
    seed_minimal_repo(&dir);
    let _ = sync_repo(&dir);

    // Missing dossier verdict.
    fs::create_dir_all(dir.join("dossiers/bad-tool")).ok();
    fs::write(dir.join("dossiers/bad-tool/README.md"), "# Bad Tool\n").ok();

    // Crate version drift.
    fs::create_dir_all(dir.join("crates/srx-bad")).ok();
    fs::write(
        dir.join("crates/srx-bad/Cargo.toml"),
        "[package]\nname = \"srx-bad\"\nversion = \"9.9.9\"\n",
    )
    .ok();

    // Header missing & stale.
    fs::write(
        dir.join("specs/bad.md"),
        "# Bad\n\n* **Version:** `9.9.9`\nFull Vision Induction (release slicing deferred)\n",
    )
    .ok();

    // Broken link, broken anchor, bad mermaid, bare arXiv, public jargon, forbidden style.
    fs::write(
        dir.join("README.md"),
        "# Sharbh\n\n\
         [Missing](./nope.md)\n\
         [BadAnchor](#does-not-exist)\n\
         Bare 2612.29125v1 here.\n\
         Internal egm goldfish jargon.\n\
         We utilize this and don't fail.\n\
         ```mermaid\n\
         sequenceDiagram\n\
         A[\"bad <tag>\"] --> B\n\
         ```\n",
    )
    .ok();

    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    let codes: Vec<&str> = violations.iter().map(|v| v.code).collect();
    for expected in [
        "DOSSIER_VERDICT",
        "CRATE_VERSION_DRIFT",
        "HEADER_MISSING",
        "HEADER_STALE",
        "BROKEN_LINK",
        "BROKEN_ANCHOR",
        "BARE_ARXIV_ID",
        "PUBLIC_JARGON",
        "FORBIDDEN_STYLE",
        "MERMAID_INVALID",
    ] {
        assert!(
            codes.contains(&expected),
            "expected {expected} in {codes:?}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_catches_invalid_version_and_root_cargo_drift() {
    let dir = temp_repo("ver-root-drift");
    seed_minimal_repo(&dir);
    let _ = sync_repo(&dir);

    // Invalid SemVer in VERSION.
    fs::write(dir.join("VERSION"), "0.1.0-foo.1\n").ok();
    let (_facts, v_bad) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(
        v_bad.iter().any(|v| v.code == "VERSION_INVALID"),
        "expected VERSION_INVALID in {v_bad:?}"
    );

    // Root Cargo.toml drift in [workspace.package] and [workspace.dependencies].
    fs::write(dir.join("VERSION"), "0.0.1\n").ok();
    fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/srx-a\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n\n[workspace.dependencies]\nsrx-a = { path = \"crates/srx-a\", version = \"0.1.0-alpha.2\" }\n",
    )
    .ok();
    let (_facts, v_drift) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    let root_drift_count = v_drift
        .iter()
        .filter(|v| v.code == "CRATE_VERSION_DRIFT" && v.file == "Cargo.toml")
        .count();
    assert_eq!(root_drift_count, 2, "unexpected drift: {v_drift:?}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn live_workspace_scans_all_dossiers_cleanly() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or(&manifest_dir);
    let facts = scan_repo(root).unwrap_or_else(|e| panic!("scan failed: {e}"));
    assert!(
        facts.dossiers.missing_verdict_paths.is_empty(),
        "missing verdicts: {:?}",
        facts.dossiers.missing_verdict_paths
    );
    assert!(facts.dossiers.total >= 364);
    assert_eq!(facts.roadmap.total, 44);
    assert!(facts.paper_count >= 70);
}

#[test]
fn plan_files_skip_fenced_markers_and_header_version_sync() {
    let dir = temp_repo("plan-guard");
    seed_minimal_repo(&dir);
    fs::create_dir_all(dir.join("plan/tasks")).ok();
    let plan_doc = "# Task Example\n\n\
        * **Version:** `v0.2.0`\n\n\
        <!-- srx:plan:start:dag -->\n\
        ```mermaid\n\
        flowchart TD\n\
        A[\"Task\"] --> B[\"Done\"]\n\
        ```\n\
        <!-- srx:plan:end:dag -->\n\n\
        ```markdown\n\
        <!-- srx:sync:start:example_only -->\n\
        ignored inside fence\n\
        <!-- srx:sync:end:example_only -->\n\
        ```\n";
    fs::write(dir.join("plan/tasks/t-1a2b3c.md"), plan_doc).ok();

    let (_facts, _modified) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    let after_text = fs::read_to_string(dir.join("plan/tasks/t-1a2b3c.md"))
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    assert!(
        after_text.contains("* **Version:** `v0.2.0`"),
        "plan doc version must not be overwritten: {after_text}"
    );
    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn nested_fences_and_longer_close_and_plan_dir_are_handled() {
    let dir = temp_repo("fences");
    seed_minimal_repo(&dir);

    let nested_doc = "# Editor\n\n\
        * **Author:** Test\n\
        * **Version:** `0.0.1`\n\
        * **Status:** Active\n\
        * **Standard:** ASD-STE100 Issue 9\n\n\
        ````markdown\n\
        ```toml\n\
        title = \"example\"\n\
        ```\n\
        <!-- srx:sync:start:unknown_nested -->\n\
        ```mermaid\n\
        sequenceDiagram\n\
        A[\"bad <tag>\"] --> B\n\
        ```\n\
        ````\n\n\
        ```mermaid\n\
        flowchart LR\n\
        X[\"Ok\"] --> Y[\"Done\"]\n\
        ````\n";
    fs::write(dir.join("features/editor.md"), nested_doc).ok();

    fs::create_dir_all(dir.join("plan/tasks")).ok();
    fs::write(
        dir.join("plan/tasks/t-demo.md"),
        "# Task Demo\n\nMention <!-- srx:sync:start:unknown --> in plain text.\n",
    )
    .ok();

    let (_facts, modified) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    assert!(
        !modified.iter().any(|p| p.contains("features/editor.md")),
        "nested fences must stay untouched: {modified:?}"
    );
    let after_editor = fs::read_to_string(dir.join("features/editor.md"))
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    assert_eq!(after_editor, nested_doc);

    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ste_glossary_loads_banned_terms_and_suggests_replacements() {
    let dir = temp_repo("glossary");
    seed_minimal_repo(&dir);
    let _ = sync_repo(&dir);
    fs::create_dir_all(dir.join(".srx")).ok();
    fs::write(
        dir.join(".srx/ste-glossary.toml"),
        "schema_version = 1\n\
         banned_terms = [\n  \"commence\",\n  \"utilize\",\n]\n\n\
         [[preferred_replacements]]\n\
         forbidden = \"commence\"\n\
         replacement = \"start\"\n",
    )
    .ok();
    fs::write(
        dir.join("README.md"),
        "# Sharbh\n\nPlease commence the build.\n\n\
         <!-- srx:sync:start:readme_roadmap_summary -->\n\
         All `44` crates map across four releases (`25 + 9 + 2 + 8 = 44`). Sharbh self-hosts at Checkpoint `0C` (`18` crates).\n\
         <!-- srx:sync:end:readme_roadmap_summary -->\n",
    )
    .ok();

    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    let style_hit = violations.iter().find(|v| v.code == "FORBIDDEN_STYLE");
    assert!(
        style_hit.is_some(),
        "expected FORBIDDEN_STYLE: {violations:?}"
    );
    let msg = style_hit.map(|v| v.message.as_str()).unwrap_or("");
    assert!(
        msg.contains("commence") && msg.contains("start"),
        "expected replacement suggestion, got: {msg}"
    );

    fs::write(
        dir.join("README.md"),
        "# Sharbh\n\nPlease start the build.\n\n\
         <!-- srx:sync:start:readme_roadmap_summary -->\n\
         All `44` crates map across four releases (`25 + 9 + 2 + 8 = 44`). Sharbh self-hosts at Checkpoint `0C` (`18` crates).\n\
         <!-- srx:sync:end:readme_roadmap_summary -->\n",
    )
    .ok();
    let _ = sync_repo(&dir);
    let (_facts, after) = check_all(&dir).unwrap_or_else(|e| panic!("check2 failed: {e}"));
    assert!(
        after.is_empty(),
        "unexpected violations after fix: {after:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn deferred_register_tracks_open_rows_and_blocks_regression() {
    let dir = temp_repo("deferred");
    seed_minimal_repo(&dir);
    let _ = sync_repo(&dir);

    let deferred_ok = "# Deferred\n\n\
        * **Author:** Test\n\
        * **Version:** `0.0.1`\n\
        * **Status:** Active\n\
        * **Standard:** ASD-STE100 Issue 9\n\n\
        | ID | Spec Ref | Enforced By | Rationale |\n\
        | :--- | :--- | :--- | :--- |\n\
        | `DEF-001` | `specs/proto.md` | | Pending 0A. |\n\
        | `DEF-002` | `specs/kernel.md` | `tests/audit.rs` | Done. |\n\
        | `DEF-003` | `specs/verify.md` | | Pending 0F. |\n";
    fs::write(dir.join("DEFERRED.md"), deferred_ok).ok();

    let (report, issues) = srx_docgen::deferred::parse_deferred_md(deferred_ok);
    assert!(issues.is_empty(), "unexpected issues: {issues:?}");
    assert_eq!(report.total_rows, 3);
    assert_eq!(report.open_rows, 2);
    assert_eq!(report.closed_rows, 1);

    let regressed = srx_docgen::deferred::check_deferred_gate(&dir, None, Some(1))
        .unwrap_or_else(|e| panic!("gate failed: {e}"));
    assert!(!regressed.passed, "expected regression failure");
    assert_eq!(regressed.baseline_open, 1);
    assert_eq!(regressed.current.open_rows, 2);

    let passing = srx_docgen::deferred::check_deferred_gate(&dir, None, Some(2))
        .unwrap_or_else(|e| panic!("gate2 failed: {e}"));
    assert!(passing.passed, "expected pass at equal baseline");

    let dup_doc = format!("{deferred_ok}| `DEF-001` | `specs/proto.md` | | Duplicate. |\n");
    fs::write(dir.join("DEFERRED.md"), dup_doc).ok();
    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(
        violations.iter().any(|v| v.code == "DEFERRED_FORMAT"),
        "expected DEFERRED_FORMAT for duplicate ID: {violations:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn public_jargon_text_helper_flags_prose_and_skips_fences() {
    let sample = "Drafted with EGM\n```\nEGM inside fence\n```\n";
    let violations = srx_docgen::check::check_public_jargon_text("index.html", sample);
    assert_eq!(violations.len(), 1, "expected 1 violation: {violations:?}");
    assert_eq!(violations[0].code, "PUBLIC_JARGON");
    assert_eq!(violations[0].line, 1);
}

#[test]
fn adr_numbering_rejects_unnumbered_mismatched_and_gapped_adrs() {
    let dir = temp_repo("adr-numbering");
    seed_minimal_repo(&dir);
    let _ = sync_repo(&dir);

    // 1. Unnumbered ADR filename emits ADR_NUMBERING.
    fs::write(
        dir.join("adr/unnumbered.md"),
        "# ADR-0002: Unnumbered\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Accepted\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    let (_f, v1) = check_all(&dir).unwrap_or_else(|e| panic!("check1 failed: {e}"));
    assert!(
        v1.iter()
            .any(|v| v.code == "ADR_NUMBERING" && v.file == "adr/unnumbered.md"),
        "expected ADR_NUMBERING for unnumbered file: {v1:?}"
    );
    let _ = fs::remove_file(dir.join("adr/unnumbered.md"));

    // 2. Heading/filename mismatch emits ADR_NUMBERING.
    fs::write(
        dir.join("adr/0002-crdt.md"),
        "# ADR-0003: CRDT Engine\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Accepted\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    let (_f, v2) = check_all(&dir).unwrap_or_else(|e| panic!("check2 failed: {e}"));
    assert!(
        v2.iter()
            .any(|v| v.code == "ADR_NUMBERING" && v.message.contains("does not match")),
        "expected ADR_NUMBERING mismatch: {v2:?}"
    );
    let _ = fs::remove_file(dir.join("adr/0002-crdt.md"));

    // 3. Numbering gap emits ADR_NUMBERING.
    fs::write(
        dir.join("adr/0003-search.md"),
        "# ADR-0003: Local Search\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Accepted\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    let (_f, v3) = check_all(&dir).unwrap_or_else(|e| panic!("check3 failed: {e}"));
    assert!(
        v3.iter()
            .any(|v| v.code == "ADR_NUMBERING" && v.message.contains("missing `ADR-0002`")),
        "expected ADR_NUMBERING gap: {v3:?}"
    );
    let _ = fs::remove_file(dir.join("adr/0003-search.md"));

    // 4. Contiguous 0001 + 0002 passes with zero ADR_NUMBERING violations.
    fs::write(
        dir.join("adr/0002-crdt.md"),
        "# ADR-0002: CRDT Engine\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Accepted\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    let (_f, v4) = check_all(&dir).unwrap_or_else(|e| panic!("check4 failed: {e}"));
    assert!(
        !v4.iter().any(|v| v.code == "ADR_NUMBERING"),
        "unexpected ADR_NUMBERING violation on contiguous ADRs: {v4:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn principles_validation_sync_and_style_exemption() {
    let dir = temp_repo("principles-validation");
    seed_minimal_repo(&dir);
    let _ = fs::create_dir_all(dir.join("principles"));
    fs::write(
        dir.join("principles/README.md"),
        "# Sharbh Core Principles\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n<!-- srx:sync:start:principles_index_summary -->\n<!-- srx:sync:end:principles_index_summary -->\n",
    )
    .ok();
    fs::write(
        dir.join("DEFERRED.md"),
        "# Deferred\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n| ID | Spec Ref | Enforced By | Rationale |\n| :--- | :--- | :--- | :--- |\n| `DEF-001` | `specs/proto.md` | `tests/ok.rs` | Closed. |\n",
    )
    .ok();
    fs::write(
        dir.join("principles/cleanroom.md"),
        "# P-01: Clean Room\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Normative\n* **Standard:** ASD-STE100 Issue 9\n* **Precedence:** Rank 1 — Hard Boundary\n* **Scope:** MIT core boundary.\n\n## 1. Normative Rule\n\nKeep core code MIT.\n\n## 2. Mechanism and Current Bindings\n\nUse `deny.toml`.\n\n## 3. Enforcement Gates\n\n| Gate | Status | Owner / Check |\n| :--- | :--- | :--- |\n| SPDX allowlist | Live | `deny.toml` (`DEF-001`) |\n\n## 4. Refused Anti-Patterns\n\n* No copyleft in core.\n\n## 5. Trade-Offs and Conflict Precedence\n\nRank 1 beats Rank 2.\n\n## 6. Evidence Base\n\n### 6.1 Supporting Literature\n\n| Paper | Note |\n| :--- | :--- |\n| [`s`](https://doi.org/10.1/s) | Supports clean-room boundary. |\n\n### 6.2 Counter-Evidence and Limits\n\n| Paper | Note |\n| :--- | :--- |\n| [`p`](https://doi.org/10.1/a) | Merge what you can, fork what you can't |\n\n## 7. Cross-References\n\nSee [principles/README.md](./README.md).\n",
    )
    .ok();

    let (_facts, modified) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    assert!(modified.iter().any(|p| p == "principles/README.md"));
    let readme = fs::read_to_string(dir.join("principles/README.md")).unwrap_or_default();
    assert!(readme.contains("* **Normative Principles:** 1"));
    assert!(readme.contains("| [P-01](./cleanroom.md) | Clean Room | Rank 1 — Hard Boundary |"));

    let (_f, v_ok) = check_all(&dir).unwrap_or_else(|e| panic!("check ok failed: {e}"));
    assert!(
        v_ok.iter().all(|v| !v.file.starts_with("principles/")),
        "unexpected violations on valid principle: {v_ok:?}"
    );

    // Bad filename, missing Rank precedence, numbering gap, missing sections/evidence, unknown DEF, and forbidden prose outside §6.
    fs::write(
        dir.join("principles/bad-name.md"),
        "# P-03: Bad\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Normative\n* **Standard:** ASD-STE100 Issue 9\n* **Precedence:** Tier 1\n\nWe utilize this (`DEF-999`).\n",
    )
    .ok();
    let (_f, v_bad) = check_all(&dir).unwrap_or_else(|e| panic!("check bad failed: {e}"));
    assert!(v_bad.iter().any(|v| v.code == "PRINCIPLE_FILENAME"));
    assert!(v_bad.iter().any(|v| v.code == "PRINCIPLE_PRECEDENCE"));
    assert!(v_bad.iter().any(|v| v.code == "PRINCIPLE_NUMBERING"));
    assert!(
        v_bad
            .iter()
            .any(|v| v.code == "PRINCIPLE_SECTION" && v.file == "principles/bad-name.md")
    );
    assert!(
        v_bad
            .iter()
            .any(|v| v.code == "PRINCIPLE_DEFERRED_REF" && v.file == "principles/bad-name.md")
    );
    assert!(
        v_bad
            .iter()
            .any(|v| v.code == "FORBIDDEN_STYLE" && v.file == "principles/bad-name.md")
    );
    let _ = fs::remove_file(dir.join("principles/bad-name.md"));

    // Non-monotonic rank order and missing counter-evidence row.
    fs::write(
        dir.join("principles/confinement.md"),
        "# P-02: Confinement\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Normative\n* **Standard:** ASD-STE100 Issue 9\n* **Precedence:** Rank 2 — Epistemic Integrity\n* **Scope:** Test.\n\n## 1. Normative Rule\n\nRule.\n\n## 2. Mechanism and Current Bindings\n\nMech.\n\n## 3. Enforcement Gates\n\n| Gate | Status | Owner / Check |\n| :--- | :--- | :--- |\n| Check | Live | `tests` |\n\n## 4. Refused Anti-Patterns\n\n* None.\n\n## 5. Trade-Offs and Conflict Precedence\n\nNone.\n\n## 6. Evidence Base\n\n### 6.1 Supporting Literature\n\n| Paper | Note |\n| :--- | :--- |\n| [`a`](https://doi.org/10.1/b) | Ok. |\n\n### 6.2 Counter-Evidence and Limits\n\nNone yet.\n\n## 7. Cross-References\n\nNone.\n",
    )
    .ok();
    fs::write(
        dir.join("principles/consent.md"),
        "# P-03: Consent\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Normative\n* **Standard:** ASD-STE100 Issue 9\n* **Precedence:** Rank 1 — Hard Boundary\n* **Scope:** Test.\n\n## 1. Normative Rule\n\nRule.\n\n## 2. Mechanism and Current Bindings\n\nMech.\n\n## 3. Enforcement Gates\n\n| Gate | Status | Owner / Check |\n| :--- | :--- | :--- |\n| Check | Live | `tests` |\n\n## 4. Refused Anti-Patterns\n\n* None.\n\n## 5. Trade-Offs and Conflict Precedence\n\nNone.\n\n## 6. Evidence Base\n\n### 6.1 Supporting Literature\n\n| Paper | Note |\n| :--- | :--- |\n| [`a`](https://doi.org/10.1/c) | Ok. |\n\n### 6.2 Counter-Evidence and Limits\n\n| Paper | Note |\n| :--- | :--- |\n| [`b`](https://doi.org/10.1/d) | Ok. |\n\n## 7. Cross-References\n\nNone.\n",
    )
    .ok();
    let (_f, v_rank) = check_all(&dir).unwrap_or_else(|e| panic!("check rank failed: {e}"));
    assert!(
        v_rank
            .iter()
            .any(|v| v.code == "PRINCIPLE_RANK_ORDER" && v.file == "principles/consent.md"),
        "expected PRINCIPLE_RANK_ORDER: {v_rank:?}"
    );
    assert!(
        v_rank
            .iter()
            .any(|v| v.code == "PRINCIPLE_EVIDENCE" && v.file == "principles/confinement.md"),
        "expected PRINCIPLE_EVIDENCE: {v_rank:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn agent_doors_summary_syncs_and_catches_stale_block() {
    let dir = temp_repo("agent-doors");
    seed_minimal_repo(&dir);
    fs::create_dir_all(dir.join(".agents/doors")).ok();
    fs::write(
        dir.join(".agents/doors/brainstorm.md"),
        "---\ndescription: Run ideation.\nmanual: true\n---\n\nBody.\n",
    )
    .ok();
    fs::write(
        dir.join(".agents/doors/hyperplan.md"),
        "---\ndescription: Run swarm planning.\nmanual: true\n---\n\nBody.\n",
    )
    .ok();
    fs::write(
        dir.join(".agents/doors/map.md"),
        "---\ndescription: Build codebase map.\nmanual: true\n---\n\nBody.\n",
    )
    .ok();
    fs::write(
        dir.join(".agents/README.md"),
        "# Agents\n\n<!-- srx:sync:start:agent_doors_summary -->\nstale\n<!-- srx:sync:end:agent_doors_summary -->\n",
    )
    .ok();

    let (_facts, before) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(
        before
            .iter()
            .any(|v| v.code == "SYNC_DRIFT" && v.file == ".agents/README.md"),
        "expected SYNC_DRIFT for stale agent_doors_summary: {before:?}"
    );

    let _ = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    let synced = fs::read_to_string(dir.join(".agents/README.md")).unwrap_or_default();
    assert!(synced.contains("`3` front-door command templates (`.agents/doors/*.md`):"));
    assert!(synced.contains("| `/brainstorm` | Run ideation. |"));
    assert!(synced.contains("| `/hyperplan` | Run swarm planning. |"));
    assert!(synced.contains("| `/map` | Build codebase map. |"));
    assert!(
        !synced.contains("]("),
        "block must stay link-free: {synced}"
    );

    let (_facts, after) = check_all(&dir).unwrap_or_else(|e| panic!("check2 failed: {e}"));
    assert!(
        !after
            .iter()
            .any(|v| v.code == "SYNC_DRIFT" && v.file == ".agents/README.md"),
        "unexpected SYNC_DRIFT after sync: {after:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn principle_deferred_stale_catches_closed_and_missing_def_ids() {
    let dir = temp_repo("principle-deferred-stale");
    seed_minimal_repo(&dir);
    let _ = fs::create_dir_all(dir.join("principles"));
    fs::write(
        dir.join("principles/README.md"),
        "# Sharbh Core Principles\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n<!-- srx:sync:start:principles_index_summary -->\n<!-- srx:sync:end:principles_index_summary -->\n",
    )
    .ok();
    fs::write(
        dir.join("DEFERRED.md"),
        "# Deferred\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n| ID | Spec Ref | Enforced By | Rationale |\n| :--- | :--- | :--- | :--- |\n| `DEF-001` | `specs/proto.md` | `tests/ok.rs` | Closed. |\n| `DEF-002` | `specs/verify.md` | | Open. |\n",
    )
    .ok();
    fs::write(
        dir.join("principles/cleanroom.md"),
        "# P-01: Clean Room\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Normative\n* **Standard:** ASD-STE100 Issue 9\n* **Precedence:** Rank 1 — Hard Boundary\n* **Scope:** Test.\n\n## 1. Normative Rule\n\nRule.\n\n## 2. Mechanism and Current Bindings\n\nMech.\n\n## 3. Enforcement Gates\n\n| Gate | Status | Owner / Check |\n| :--- | :--- | :--- |\n| Closed ref in live row | Live | `tests/ok.rs` (`DEF-001`) |\n| Open deferred row | Deferred (`DEF-002`) | `srx-verify` |\n| Stale deferred row | Deferred (`DEF-001`) | `srx-verify` |\n| Uncited deferred row | Deferred (pending) | `srx-verify` |\n\n## 4. Refused Anti-Patterns\n\n* None.\n\n## 5. Trade-Offs and Conflict Precedence\n\nNone.\n\n## 6. Evidence Base\n\n### 6.1 Supporting Literature\n\n| Paper | Note |\n| :--- | :--- |\n| [`a`](https://doi.org/10.1/a) | Ok. |\n\n### 6.2 Counter-Evidence and Limits\n\n| Paper | Note |\n| :--- | :--- |\n| [`b`](https://doi.org/10.1/b) | Ok. |\n\n## 7. Cross-References\n\nNone.\n",
    )
    .ok();

    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    let stale: Vec<_> = violations
        .iter()
        .filter(|v| v.code == "PRINCIPLE_DEFERRED_STALE" && v.file == "principles/cleanroom.md")
        .collect();
    assert_eq!(
        stale.len(),
        2,
        "expected 2 stale deferred violations: {stale:?}"
    );
    assert!(stale.iter().any(|v| v.message.contains("DEF-001")));
    assert!(
        stale
            .iter()
            .any(|v| v.message.contains("must cite an open DEF-xxx"))
    );
    assert!(
        !stale.iter().any(|v| v.message.contains("DEF-002")),
        "open DEF-002 must not trigger PRINCIPLE_DEFERRED_STALE: {stale:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_gtm_strategy() {
    let dir = temp_repo("gtm-links");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    assert!(
        readme_drawer.contains("[design/gtm.md](./design/gtm.md)"),
        "readme_research_drawer missing design/gtm.md link: {readme_drawer}"
    );

    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));
    assert!(
        support_docs.contains("[design/gtm.md](./design/gtm.md)"),
        "support_docs missing design/gtm.md link: {support_docs}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_business_model() {
    let dir = temp_repo("business-links");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    assert!(
        readme_drawer.contains("[design/business.md](./design/business.md)"),
        "readme_research_drawer missing design/business.md link: {readme_drawer}"
    );

    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));
    assert!(
        support_docs.contains("[design/business.md](./design/business.md)"),
        "support_docs missing design/business.md link: {support_docs}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_venture_readiness() {
    let dir = temp_repo("venture-links");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    assert!(
        readme_drawer.contains("[design/venture.md](./design/venture.md)"),
        "readme_research_drawer missing design/venture.md link: {readme_drawer}"
    );

    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));
    assert!(
        support_docs.contains("[design/venture.md](./design/venture.md)"),
        "support_docs missing design/venture.md link: {support_docs}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_dedicated_platforms() {
    let dir = temp_repo("platforms-links");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    assert!(
        readme_drawer.contains("[design/platforms.md](./design/platforms.md)"),
        "readme_research_drawer missing design/platforms.md link: {readme_drawer}"
    );

    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));
    assert!(
        support_docs.contains("[design/platforms.md](./design/platforms.md)"),
        "support_docs missing design/platforms.md link: {support_docs}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_extended_design_specs() {
    let dir = temp_repo("extended-design-links");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));

    for doc in [
        "design/marketplace.md",
        "design/plugins.md",
        "design/blobs.md",
        "design/inference.md",
        "design/venture.md",
        "design/sovereignty.md",
    ] {
        let needle = format!("[{doc}](./{doc})");
        assert!(
            readme_drawer.contains(&needle),
            "readme_research_drawer missing {needle}: {readme_drawer}"
        );
        assert!(
            support_docs.contains(&needle),
            "support_docs missing {needle}: {support_docs}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_adr_drawer_and_docs_table_sync_with_facts() {
    let dir = temp_repo("readme-adr-sync");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let drawer = srx_docgen::render::render_block("readme_adr_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_adr_drawer"));
    assert!(
        drawer.contains("Accepted Architecture Decisions (1 ADRs)"),
        "unexpected drawer header: {drawer}"
    );
    assert!(
        drawer.contains("[ADR-0001](./adr/0001-ui.md)"),
        "drawer missing ADR-0001 link: {drawer}"
    );
    assert!(drawer.ends_with("</details>"));

    let table = srx_docgen::render::render_block("readme_docs_table", &facts)
        .unwrap_or_else(|| panic!("missing readme_docs_table"));
    assert!(
        table.contains("1 accepted Architecture Decision Records"),
        "docs table missing live ADR count: {table}"
    );
    assert!(
        table.contains("25 + 9 + 2 + 8 = 44"),
        "docs table missing roadmap partition: {table}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_remaining_design_specs() {
    let dir = temp_repo("remaining-design-links");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));

    for doc in [
        "design/airgap.md",
        "design/proximity.md",
        "design/swarm.md",
        "design/settings.md",
        "design/journeys.md",
        "design/portal.md",
        "design/pillars.md",
        "design/arcade.md",
        "design/flagship.md",
        "design/icons.md",
        "design/workbench.md",
        "design/shell.md",
        "design/view.md",
        "design/opencode.md",
        "design/antigravity.md",
        "design/codemode.md",
        "design/quota.md",
        "design/outliner.md",
    ] {
        let needle = format!("[{doc}](./{doc})");
        assert!(
            readme_drawer.contains(&needle),
            "readme_research_drawer missing {needle}: {readme_drawer}"
        );
        assert!(
            support_docs.contains(&needle),
            "support_docs missing {needle}: {support_docs}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_latest_design_guides() {
    let dir = temp_repo("latest-design-links");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));

    for doc in [
        "design/diligence.md",
        "design/mesh.md",
        "design/narrative.md",
        "design/pitch.md",
        "design/sublime.md",
        "design/t3code.md",
    ] {
        let needle = format!("[{doc}](./{doc})");
        assert!(
            readme_drawer.contains(&needle),
            "readme_research_drawer missing {needle}: {readme_drawer}"
        );
        assert!(
            support_docs.contains(&needle),
            "support_docs missing {needle}: {support_docs}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_morph_and_voice_guides() {
    let dir = temp_repo("morph-voice-links");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));

    for doc in ["design/morph.md", "design/voice.md"] {
        let needle = format!("[{doc}](./{doc})");
        assert!(
            readme_drawer.contains(&needle),
            "readme_research_drawer missing {needle}: {readme_drawer}"
        );
        assert!(
            support_docs.contains(&needle),
            "support_docs missing {needle}: {support_docs}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn readme_and_support_sync_blocks_link_faq_proof_showcase_testing_and_deduplicate_narrative() {
    let dir = temp_repo("faq-proof-showcase-testing");
    seed_minimal_repo(&dir);
    let facts = scan_repo(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));

    for doc in [
        "design/faq.md",
        "design/proof.md",
        "design/showcase.md",
        "design/testing.md",
    ] {
        let needle = format!("[{doc}](./{doc})");
        assert!(
            readme_drawer.contains(&needle),
            "readme_research_drawer missing {needle}: {readme_drawer}"
        );
        assert!(
            support_docs.contains(&needle),
            "support_docs missing {needle}: {support_docs}"
        );
    }

    let narrative = "[design/narrative.md](./design/narrative.md)";
    assert_eq!(
        readme_drawer.matches(narrative).count(),
        1,
        "expected exactly one narrative link in readme_research_drawer: {readme_drawer}"
    );
    assert_eq!(
        support_docs.matches(narrative).count(),
        1,
        "expected exactly one narrative link in support_docs: {support_docs}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_catches_unindexed_design_doc() {
    let dir = temp_repo("design-index");
    seed_minimal_repo(&dir);
    let _ = sync_repo(&dir);

    let header = "* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n";
    fs::write(
        dir.join("design/README.md"),
        format!(
            "# Design Index\n\n{header}\n| Document | Role |\n| :--- | :--- |\n| [roadmap.md](./roadmap.md) | Roadmap |\n"
        ),
    )
    .ok();
    fs::write(
        dir.join("design/orphan.md"),
        format!("# Orphan\n\n{header}\n"),
    )
    .ok();

    let (_facts, before) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    let missing: Vec<_> = before
        .iter()
        .filter(|v| v.code == "DESIGN_INDEX_MISSING")
        .collect();
    assert_eq!(
        missing.len(),
        1,
        "expected 1 missing design doc: {missing:?}"
    );
    assert_eq!(missing[0].file, "design/README.md");
    assert!(
        missing[0].message.contains("orphan.md"),
        "expected orphan.md in message: {}",
        missing[0].message
    );

    fs::write(
        dir.join("design/README.md"),
        format!(
            "# Design Index\n\n{header}\n| Document | Role |\n| :--- | :--- |\n| [roadmap.md](./roadmap.md) | Roadmap |\n| [orphan.md](./orphan.md) | Test |\n"
        ),
    )
    .ok();

    let (_facts, after) = check_all(&dir).unwrap_or_else(|e| panic!("check2 failed: {e}"));
    assert!(
        !after.iter().any(|v| v.code == "DESIGN_INDEX_MISSING"),
        "unexpected DESIGN_INDEX_MISSING after indexing: {after:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn roadmap_partition_drift_catches_stale_and_accepts_canonical() {
    let dir = temp_repo("partition-drift");
    seed_minimal_repo(&dir);
    let header = "* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n";
    fs::write(
        dir.join("design/roadmap.md"),
        format!(
            "# Roadmap\n\n{header}\n## 3. Partition\n\n| Release | Checkpoint | Count | Crates | Scope |\n| :--- | :--- | ---: | :--- | :--- |\n| **`v0.1.0`** | `0C` | 38 | `a` | All |\n| **`v0.2.0`** | `D` | 3 | `b` | All |\n| **`v0.3.0`** | `E` | 0 | `c` | All |\n| **`v0.4.0`** | `F` | 3 | `d` | All |\n\n## 4. Next\n"
        ),
    )
    .ok();
    fs::write(
        dir.join("design/README.md"),
        format!(
            "# Design Index\n\n{header}\n| [roadmap.md](./roadmap.md) | Roadmap |\n| [sample.md](./sample.md) | Sample |\n"
        ),
    )
    .ok();
    fs::write(
        dir.join("design/sample.md"),
        format!("# Sample\n\n{header}\nStale partition `36 + 3 + 1 + 4 = 44`.\n"),
    )
    .ok();
    fs::write(
        dir.join("CHANGELOG.md"),
        "# Changelog\n\nHistorical note: `36 + 3 + 1 + 4 = 44`.\n",
    )
    .ok();

    let (_facts, before) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    let drifts: Vec<_> = before
        .iter()
        .filter(|v| v.code == "ROADMAP_PARTITION_DRIFT")
        .collect();
    assert_eq!(drifts.len(), 1, "expected 1 partition drift: {drifts:?}");
    assert_eq!(drifts[0].file, "design/sample.md");

    fs::write(
        dir.join("design/sample.md"),
        format!("# Sample\n\n{header}\nCurrent partition `38 + 3 + 0 + 3 = 44`.\n"),
    )
    .ok();
    let (_facts, after) = check_all(&dir).unwrap_or_else(|e| panic!("check2 failed: {e}"));
    assert!(
        !after.iter().any(|v| v.code == "ROADMAP_PARTITION_DRIFT"),
        "unexpected ROADMAP_PARTITION_DRIFT after fix: {after:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pitch_solicitation_lint_allows_safe_compounds_and_blocks_offering_terms() {
    let safe_copy = "A memory-safe, type-safe, fail-safe, CVD-safe, thread-safe runtime.";
    let ok = srx_docgen::check::check_public_jargon_text("investors/index.html", safe_copy);
    assert!(
        ok.is_empty(),
        "expected safe compounds to pass, got: {ok:?}"
    );

    let readme_ok = srx_docgen::check::check_public_jargon_text("pitch/README.md", safe_copy);
    assert!(
        readme_ok.is_empty(),
        "expected safe compounds in pitch/README.md to pass, got: {readme_ok:?}"
    );

    for bad in [
        "Signed a SAFE with angels.",
        "Standard valuation cap applies.",
        "Issued a convertible note yesterday.",
        "Open seed round now.",
        "Reg D notice pending.",
    ] {
        let hits = srx_docgen::check::check_public_jargon_text("investors/index.html", bad);
        assert!(
            hits.iter().any(|v| v.code == "PITCH_SOLICITATION_TERM"),
            "expected PITCH_SOLICITATION_TERM for '{bad}', got: {hits:?}"
        );
    }

    let non_investor = srx_docgen::check::check_public_jargon_text(
        "design/business.md",
        "Optional SAFE terms remain private.",
    );
    assert!(
        non_investor.is_empty(),
        "expected non-investor docs to skip pitch solicitation lint: {non_investor:?}"
    );

    for rel in ["design/venture.md", "design/investors.md"] {
        for bad in [
            "Signed a SAFE with angels.",
            "Standard valuation cap applies.",
            "```yaml\ninstrument: SAFE\n```",
            "```text\nwire instructions: send funds\n```",
            "Planned fundraise opens next quarter.",
        ] {
            let hits = srx_docgen::check::check_public_jargon_text(rel, bad);
            assert!(
                hits.iter().any(|v| v.code == "PITCH_SOLICITATION_TERM"),
                "expected PITCH_SOLICITATION_TERM for '{bad}' in {rel}, got: {hits:?}"
            );
        }
    }
}

fn extract_rel_links(block: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = block;
    while let Some(pos) = rest.find("](") {
        let after = &rest[pos + 2..];
        let Some(end) = after.find(')') else {
            break;
        };
        let target = &after[..end];
        if target.starts_with("./") {
            out.push(target.to_owned());
        }
        rest = &after[end + 1..];
    }
    out
}

fn is_active_pointer(path: &Path) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    text.lines().take(15).any(|line| {
        line.contains("**Status:** Active Pointer") || line.contains("Status: Active Pointer")
    })
}

#[test]
fn readme_and_support_sync_blocks_have_no_duplicate_links() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facts = scan_repo(&root).unwrap_or_else(|e| panic!("scan failed: {e}"));

    for block_id in [
        "readme_docs_table",
        "readme_research_drawer",
        "contributing_start",
        "support_docs",
        "adr_index_summary",
        "readme_adr_drawer",
        "principles_index_summary",
    ] {
        let rendered = srx_docgen::render::render_block(block_id, &facts)
            .unwrap_or_else(|| panic!("missing block {block_id}"));
        let mut seen = std::collections::BTreeSet::new();
        for link in extract_rel_links(&rendered) {
            assert!(
                seen.insert(link.clone()),
                "duplicate relative link '{link}' in block '{block_id}'"
            );
        }
    }
}

#[test]
fn readme_and_support_cover_all_active_design_docs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facts = scan_repo(&root).unwrap_or_else(|e| panic!("scan failed: {e}"));

    let readme_table = srx_docgen::render::render_block("readme_docs_table", &facts)
        .unwrap_or_else(|| panic!("missing readme_docs_table"));
    let readme_drawer = srx_docgen::render::render_block("readme_research_drawer", &facts)
        .unwrap_or_else(|| panic!("missing readme_research_drawer"));
    let readme_combined = format!("{readme_table}\n{readme_drawer}");
    let support_docs = srx_docgen::render::render_block("support_docs", &facts)
        .unwrap_or_else(|| panic!("missing support_docs"));

    let entries =
        fs::read_dir(root.join("design")).unwrap_or_else(|e| panic!("read design/ failed: {e}"));
    let mut missing_readme = Vec::new();
    let mut missing_support = Vec::new();
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("dir entry error: {e}"));
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if matches!(name, "README.md" | "principles.md") || is_active_pointer(&path) {
            continue;
        }
        let needle = format!("(./design/{name})");
        if !readme_combined.contains(&needle) {
            missing_readme.push(format!("design/{name}"));
        }
        if !support_docs.contains(&needle) {
            missing_support.push(format!("design/{name}"));
        }
    }
    missing_readme.sort();
    missing_support.sort();
    assert!(
        missing_readme.is_empty(),
        "active design docs missing from README sync blocks: {missing_readme:?}"
    );
    assert!(
        missing_support.is_empty(),
        "active design docs missing from SUPPORT sync block: {missing_support:?}"
    );
    for rel in [
        "brand/DESIGN.md",
        "brand/ICONOGRAPHY.md",
        "brand/VOICE.md",
        "brand/fonts/README.md",
    ] {
        let needle = format!("(./{rel})");
        assert!(
            readme_combined.contains(&needle),
            "canonical brand doc '{rel}' missing from README sync blocks"
        );
        assert!(
            support_docs.contains(&needle),
            "canonical brand doc '{rel}' missing from SUPPORT sync block"
        );
    }
}

fn slice_between<'a>(text: &'a str, start_marker: &str, end_marker: &str) -> &'a str {
    let Some(start) = text.find(start_marker) else {
        panic!("missing start marker '{start_marker}'");
    };
    let rest = &text[start + start_marker.len()..];
    let end = rest.find(end_marker).unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn specs_adr_features_and_principles_indexes_cover_all_docs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases: &[(&str, &str, &str, &str, bool)] = &[
        (
            "specs",
            "specs/README.md",
            "## 1. Normative Specification Catalog",
            "## 2.",
            false,
        ),
        (
            "adr",
            "adr/README.md",
            "<!-- srx:sync:start:adr_index_summary -->",
            "<!-- srx:sync:end:adr_index_summary -->",
            true,
        ),
        (
            "features",
            "features/README.md",
            "## Feature Catalog",
            "## Feature Architecture Map",
            false,
        ),
        (
            "principles",
            "principles/README.md",
            "<!-- srx:sync:start:principles_index_summary -->",
            "<!-- srx:sync:end:principles_index_summary -->",
            false,
        ),
        (
            "research",
            "research/README.md",
            "## Domain Registry and Coverage",
            "## Mechanism and Data Files",
            false,
        ),
    ];

    for &(dir, index_rel, start_marker, end_marker, only_numbered_adr) in cases {
        let index_text = fs::read_to_string(root.join(index_rel))
            .unwrap_or_else(|e| panic!("read {index_rel} failed: {e}"));
        let section = slice_between(&index_text, start_marker, end_marker);
        let rel_links = extract_rel_links(section);
        let mut seen = std::collections::BTreeSet::new();
        for link in &rel_links {
            assert!(
                seen.insert(link.clone()),
                "duplicate catalog link '{link}' in {index_rel}"
            );
        }

        let mut missing = Vec::new();
        let entries =
            fs::read_dir(root.join(dir)).unwrap_or_else(|e| panic!("read {dir}/ failed: {e}"));
        for entry in entries {
            let entry = entry.unwrap_or_else(|e| panic!("dir entry error: {e}"));
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("md") {
                continue;
            }
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if name == "README.md" {
                continue;
            }
            if only_numbered_adr && !name.starts_with('0') {
                continue;
            }
            if dir == "research" && name == "protocol.md" {
                continue;
            }
            let needle = format!("./{name}");
            if !seen.contains(&needle) {
                missing.push(format!("{dir}/{name}"));
            }
        }
        missing.sort();
        assert!(
            missing.is_empty(),
            "{index_rel} missing catalog entries: {missing:?}"
        );
    }
}

#[test]
fn adr_readme_decision_tradeoffs_and_mermaid_cover_all_adrs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let readme = fs::read_to_string(root.join("adr/README.md"))
        .unwrap_or_else(|e| panic!("read adr/README.md failed: {e}"));

    let mut adrs = Vec::new();
    let entries =
        fs::read_dir(root.join("adr")).unwrap_or_else(|e| panic!("read adr/ failed: {e}"));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("dir entry error: {e}"));
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.starts_with('0') {
            continue;
        }
        let num = name.split('-').next().unwrap_or(name);
        adrs.push((name.to_owned(), format!("ADR-{num}:")));
    }
    adrs.sort();
    assert!(!adrs.is_empty(), "expected numbered ADRs in adr/");

    let decision = slice_between(
        &readme,
        "## Decision Summary",
        "## Trade-offs and Future Enhancements Matrix",
    );
    let tradeoffs = slice_between(
        &readme,
        "## Trade-offs and Future Enhancements Matrix",
        "## Dependency Map to Normative Specs",
    );
    let dep_map = slice_between(
        &readme,
        "## Dependency Map to Normative Specs",
        "## Cross-References",
    );

    for (label, section) in [
        ("Decision Summary", decision),
        ("Trade-offs and Future Enhancements Matrix", tradeoffs),
    ] {
        let mut counts = std::collections::BTreeMap::<String, usize>::new();
        for link in extract_rel_links(section) {
            if link.starts_with("./") {
                *counts.entry(link).or_insert(0) += 1;
            }
        }
        for (name, _) in &adrs {
            let needle = format!("./{name}");
            let count = counts.get(&needle).copied().unwrap_or(0);
            assert_eq!(
                count, 1,
                "adr/README.md section '{label}' must link '{needle}' exactly once (found {count})"
            );
        }
    }

    for (name, adr_prefix) in &adrs {
        assert!(
            dep_map.contains(adr_prefix.as_str()),
            "adr/README.md Dependency Map missing '{adr_prefix}' for adr/{name}"
        );
    }
}

#[test]
fn dossiers_readme_covers_all_dossiers_without_duplicates() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let readme = fs::read_to_string(root.join("dossiers/README.md"))
        .unwrap_or_else(|e| panic!("read dossiers/README.md failed: {e}"));
    let Some(start) = readme.find("## All 16 Research Tracks") else {
        panic!("missing '## All 16 Research Tracks' section in dossiers/README.md");
    };
    let tracks = &readme[start..];

    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for link in extract_rel_links(tracks) {
        let Some(rest) = link.strip_prefix("./") else {
            continue;
        };
        let Some(slug) = rest.strip_suffix("/README.md") else {
            continue;
        };
        if !slug.is_empty() && !slug.contains('/') {
            *counts.entry(slug.to_owned()).or_insert(0) += 1;
        }
    }

    let duplicates: Vec<(&str, usize)> = counts
        .iter()
        .filter(|&(_, c)| *c > 1)
        .map(|(k, c)| (k.as_str(), *c))
        .collect();
    assert!(
        duplicates.is_empty(),
        "duplicate dossier links in dossiers/README.md 'All 16 Research Tracks': {duplicates:?}"
    );

    let mut on_disk = std::collections::BTreeSet::new();
    let entries = fs::read_dir(root.join("dossiers"))
        .unwrap_or_else(|e| panic!("read dossiers/ failed: {e}"));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("dir entry error: {e}"));
        let path = entry.path();
        if !path.is_dir() || !path.join("README.md").is_file() {
            continue;
        }
        if let Some(slug) = path.file_name().and_then(|s| s.to_str()) {
            on_disk.insert(slug.to_owned());
        }
    }

    let missing: Vec<&String> = on_disk
        .iter()
        .filter(|slug| !counts.contains_key(*slug))
        .collect();
    let stale: Vec<&String> = counts
        .keys()
        .filter(|slug| !on_disk.contains(*slug))
        .collect();
    assert!(
        missing.is_empty(),
        "dossiers missing from dossiers/README.md 'All 16 Research Tracks': {missing:?}"
    );
    assert!(
        stale.is_empty(),
        "stale dossier links in dossiers/README.md 'All 16 Research Tracks': {stale:?}"
    );
}

#[test]
fn contributing_covers_all_agent_doors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facts = scan_repo(&root).unwrap_or_else(|e| panic!("scan failed: {e}"));
    assert!(!facts.doors.is_empty(), "expected doors in .agents/doors/");
    let contributing = fs::read_to_string(root.join("CONTRIBUTING.md"))
        .unwrap_or_else(|e| panic!("read CONTRIBUTING.md failed: {e}"));
    let missing: Vec<String> = facts
        .doors
        .iter()
        .filter(|door| !contributing.contains(&format!("`/{}`", door.stem)))
        .map(|door| door.stem.clone())
        .collect();
    assert!(
        missing.is_empty(),
        "CONTRIBUTING.md missing .agents/doors/*.md entries: {missing:?}"
    );
}

#[test]
fn public_root_docs_and_narrative_match_current_version() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facts = scan_repo(&root).unwrap_or_else(|e| panic!("scan failed: {e}"));
    let v_tag = format!("v{}", facts.version);
    let ver_inline = format!("version `{}`", facts.version);

    let readme =
        fs::read_to_string(root.join("README.md")).unwrap_or_else(|e| panic!("read README: {e}"));
    let support =
        fs::read_to_string(root.join("SUPPORT.md")).unwrap_or_else(|e| panic!("read SUPPORT: {e}"));
    let narrative = fs::read_to_string(root.join("brand/narrative.yaml"))
        .unwrap_or_else(|e| panic!("read brand/narrative.yaml: {e}"));
    let voice = fs::read_to_string(root.join("brand/VOICE.md"))
        .unwrap_or_else(|e| panic!("read brand/VOICE.md: {e}"));

    assert!(
        narrative.contains(&v_tag),
        "brand/narrative.yaml missing current version tag '{v_tag}'"
    );
    assert!(
        voice.contains(&v_tag),
        "brand/VOICE.md missing current version tag '{v_tag}'"
    );
    assert!(
        support.contains(&ver_inline),
        "SUPPORT.md missing '{ver_inline}'"
    );

    if facts.version != "0.0.1" {
        assert!(
            !readme.contains("VERSION 0.0.1"),
            "README.md retains stale 'VERSION 0.0.1'"
        );
        assert!(
            !readme.contains("at `0.0.1`"),
            "README.md retains stale 'at `0.0.1`'"
        );
        assert!(
            !support.contains("version `0.0.1`"),
            "SUPPORT.md retains stale 'version `0.0.1`'"
        );
        assert!(
            !narrative.contains("v0.0.1"),
            "brand/narrative.yaml retains stale 'v0.0.1'"
        );
        assert!(
            !voice.contains("v0.0.1"),
            "brand/VOICE.md retains stale 'v0.0.1'"
        );
    }
}

#[test]
fn nested_brand_readmes_are_header_checked_and_synced() {
    for rel in [
        "brand/fonts/README.md",
        "brand/print/README.md",
        "brand/social/README.md",
        "brand/wallpapers/README.md",
    ] {
        assert!(
            srx_docgen::check::is_header_required(rel),
            "expected is_header_required({rel}) to be true"
        );
    }

    let dir = temp_repo("brand-nested-readme");
    seed_minimal_repo(&dir);
    let _ = sync_repo(&dir);
    fs::create_dir_all(dir.join("brand/social")).ok();
    fs::write(
        dir.join("brand/social/README.md"),
        "# Social\n\n* **Author:** Test\n* **Version:** `0.0.0`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();

    let (_facts, before) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(
        before
            .iter()
            .any(|v| v.code == "HEADER_STALE" && v.file == "brand/social/README.md"),
        "expected HEADER_STALE for brand/social/README.md: {before:?}"
    );

    let (_facts, modified) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    assert!(
        modified.iter().any(|p| p == "brand/social/README.md"),
        "expected sync_repo to update brand/social/README.md: {modified:?}"
    );
    let synced = fs::read_to_string(dir.join("brand/social/README.md")).unwrap_or_default();
    assert!(synced.contains("* **Version:** `0.0.1`"));

    let (_facts, after) = check_all(&dir).unwrap_or_else(|e| panic!("check2 failed: {e}"));
    assert!(
        !after
            .iter()
            .any(|v| v.code == "HEADER_STALE" && v.file == "brand/social/README.md"),
        "unexpected HEADER_STALE after sync: {after:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn design_readme_adr_refs_do_not_collide_with_existing_adrs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut existing: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    for entry in fs::read_dir(root.join("adr")).unwrap_or_else(|e| panic!("read adr/: {e}")) {
        let entry = entry.unwrap_or_else(|e| panic!("adr dir entry: {e}"));
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.len() > 8
            && name.ends_with(".md")
            && name.as_bytes()[..4].iter().all(u8::is_ascii_digit)
            && name.as_bytes()[4] == b'-'
        {
            existing.insert(name[..4].to_owned(), name);
        }
    }

    let text = fs::read_to_string(root.join("design/README.md"))
        .unwrap_or_else(|e| panic!("read design/README.md: {e}"));
    let mut collisions = Vec::new();
    let mut search_from = 0;
    while let Some(rel_idx) = text[search_from..].find("adr/") {
        let idx = search_from + rel_idx;
        let prefix = &text[..idx];
        search_from = idx + 4;
        if prefix.ends_with("prangri/") || prefix.ends_with("shulni/") {
            continue;
        }
        let rest = &text[search_from..];
        if rest.len() <= 5
            || !rest.as_bytes()[..4].iter().all(u8::is_ascii_digit)
            || rest.as_bytes()[4] != b'-'
        {
            continue;
        }
        let Some(end_slug) = rest[5..]
            .bytes()
            .position(|b| !(b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
        else {
            continue;
        };
        let tail = &rest[5 + end_slug..];
        if !tail.starts_with(".md") {
            continue;
        }
        let filename = &rest[..5 + end_slug + 3];
        let num = &filename[..4];
        if let Some(actual) = existing.get(num)
            && actual != filename
        {
            collisions.push(format!("adr/{filename} collides with adr/{actual}"));
        }
    }
    assert!(
        collisions.is_empty(),
        "design/README.md references colliding ADR filenames: {collisions:?}"
    );
}
