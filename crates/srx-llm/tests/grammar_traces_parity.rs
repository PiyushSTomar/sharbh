#![cfg(feature = "local-infer")]

//! Cross-crate CI parity test locking `scenarios/grammar.yaml` to live `llguidance` execution.

use srx_llm::gguf_engine::trace_json_schema_bytes;
use std::fs;
use std::path::PathBuf;

fn unquote_yaml(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
    {
        return inner.replace("''", "'");
    }
    if let Some(inner) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return inner.replace("\\\"", "\"");
    }
    trimmed.to_owned()
}

#[test]
fn grammar_yaml_matches_live_llguidance_token_masks() {
    let yaml_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scenarios/grammar.yaml");
    let raw = fs::read_to_string(&yaml_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", yaml_path.display()));

    let mut schema = String::new();
    let mut cases: Vec<(String, String, bool, usize)> = Vec::new();
    let mut cur_id = String::new();
    let mut cur_input = String::new();
    let mut cur_acc: Option<bool> = None;
    let mut cur_bytes: Option<usize> = None;

    let flush = |id: &mut String,
                 inp: &mut String,
                 acc: &mut Option<bool>,
                 bytes: &mut Option<usize>,
                 out: &mut Vec<(String, String, bool, usize)>| {
        if !id.is_empty() {
            out.push((
                std::mem::take(id),
                std::mem::take(inp),
                acc.take()
                    .unwrap_or_else(|| panic!("missing expected_accepted")),
                bytes
                    .take()
                    .unwrap_or_else(|| panic!("missing expected_accepted_bytes")),
            ));
        }
    };

    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some(rest) = t.strip_prefix("json_schema:") {
            schema = unquote_yaml(rest);
        } else if let Some(rest) = t.strip_prefix("- id:") {
            flush(
                &mut cur_id,
                &mut cur_input,
                &mut cur_acc,
                &mut cur_bytes,
                &mut cases,
            );
            cur_id = unquote_yaml(rest);
        } else if let Some(rest) = t.strip_prefix("input:") {
            cur_input = unquote_yaml(rest);
        } else if let Some(rest) = t.strip_prefix("expected_accepted:") {
            cur_acc = Some(rest.trim() == "true");
        } else if let Some(rest) = t.strip_prefix("expected_accepted_bytes:") {
            cur_bytes = Some(
                rest.trim()
                    .parse::<usize>()
                    .unwrap_or_else(|e| panic!("invalid bytes '{rest}': {e}")),
            );
        }
    }
    flush(
        &mut cur_id,
        &mut cur_input,
        &mut cur_acc,
        &mut cur_bytes,
        &mut cases,
    );

    assert!(!schema.is_empty(), "missing json_schema in grammar.yaml");
    assert!(cases.len() >= 3, "expected at least 3 grammar cases");

    for (id, input, expected_accepted, expected_bytes) in cases {
        let outcome = trace_json_schema_bytes(&schema, input.as_bytes())
            .unwrap_or_else(|e| panic!("case {id} failed: {e}"));
        assert_eq!(
            outcome.accepted, expected_accepted,
            "case {id} accepted mismatch: got {outcome:?}"
        );
        assert_eq!(
            outcome.accepted_bytes,
            expected_bytes,
            "case {id} accepted_bytes mismatch: got {outcome:?} (input len={})",
            input.len()
        );
    }
}
