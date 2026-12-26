use serde::Deserialize;
use srx_policy::{
    CedarPolicyEngine, IdentityPolicyContext, PolicyEngine, PolicyRequest, PolicyVerdict,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowcaseCatalog {
    schema: String,
    disclaimer: String,
    normal_control: ShowcaseControl,
    scenarios: Vec<ShowcaseScenario>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowcaseControl {
    label: String,
    summary: String,
    request: PolicyRequest,
    expected_verdict: PolicyVerdict,
    expected_policy_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowcaseScenario {
    id: String,
    slug: String,
    rung0_title: String,
    rung0_summary: String,
    og_title: String,
    og_description: String,
    unprotected_outcome: String,
    undo_summary: String,
    replay_cmd: String,
    primary_rule_id: String,
    beat1: ShowcaseStep,
    beat2: ShowcaseStep,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowcaseStep {
    label: String,
    checkpoint_kind: String,
    checkpoint_transition: String,
    summary: String,
    #[serde(default)]
    identity_attrs: Option<IdentityPolicyContext>,
    request: PolicyRequest,
    expected_verdict: PolicyVerdict,
    expected_policy_ids: Vec<String>,
}

fn load_catalog() -> ShowcaseCatalog {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scenarios/showcase.json");
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read showcase.json: {e}"));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse showcase.json: {e}"))
}

#[test]
fn showcase_scenarios_match_baseline_cedar_exactly() {
    let catalog = load_catalog();
    assert_eq!(catalog.schema, "sharbh.showcase-scenario/v1");
    assert!(!catalog.disclaimer.trim().is_empty());
    assert!(!catalog.normal_control.label.trim().is_empty());
    assert!(!catalog.normal_control.summary.trim().is_empty());

    let expected_slugs: BTreeSet<&str> = [
        "exfil",
        "shell",
        "poison",
        "force-push",
        "mcp-rugpull",
        "voice-spoof",
        "plan-escape",
        "airgap-breakout",
        "vault-exfil",
        "mesh-airgap",
        "federation-spoof",
        "pqc-tainted-sign",
    ]
    .into_iter()
    .collect();
    assert_eq!(catalog.scenarios.len(), 12);

    let engine =
        CedarPolicyEngine::new([0u8; 32]).unwrap_or_else(|e| panic!("engine init failed: {e}"));
    let now_ns = 1_700_000_000_000_000_000_i64;

    let ctrl = &catalog.normal_control;
    let ctrl_dec = engine
        .evaluate(&ctrl.request, now_ns)
        .unwrap_or_else(|e| panic!("normal_control eval failed: {e}"));
    assert_eq!(
        ctrl_dec.verdict, ctrl.expected_verdict,
        "normal_control verdict"
    );
    assert_eq!(
        ctrl_dec.determining_policy_ids, ctrl.expected_policy_ids,
        "normal_control determining_policy_ids"
    );

    let mut seen_slugs = BTreeSet::new();
    for sc in &catalog.scenarios {
        assert!(!sc.id.trim().is_empty());
        assert!(
            seen_slugs.insert(sc.slug.as_str()),
            "duplicate slug {}",
            sc.slug
        );
        assert!(!sc.rung0_title.trim().is_empty());
        assert!(!sc.rung0_summary.trim().is_empty());
        assert!(
            sc.og_title.chars().count() <= 60,
            "{}: og_title exceeds 60 chars",
            sc.slug
        );
        assert!(
            sc.og_description.chars().count() <= 155,
            "{}: og_description exceeds 155 chars",
            sc.slug
        );
        assert!(!sc.unprotected_outcome.trim().is_empty());
        assert!(!sc.undo_summary.trim().is_empty());
        assert!(!sc.replay_cmd.trim().is_empty());
        assert!(!sc.primary_rule_id.trim().is_empty());

        for (step_name, step) in [("beat1", &sc.beat1), ("beat2", &sc.beat2)] {
            assert!(!step.label.trim().is_empty());
            assert!(!step.checkpoint_kind.trim().is_empty());
            assert!(!step.checkpoint_transition.trim().is_empty());
            assert!(!step.summary.trim().is_empty());
            assert_eq!(
                step.request.context.expected_source_digest, None,
                "{}/{step_name}: expected_source_digest must be None",
                sc.slug
            );
            let dec = match &step.identity_attrs {
                Some(attrs) => engine.evaluate_with_identity_attrs(&step.request, attrs, now_ns),
                None => engine.evaluate(&step.request, now_ns),
            }
            .unwrap_or_else(|e| panic!("{}/{step_name} eval failed: {e}", sc.slug));
            assert_eq!(
                dec.verdict, step.expected_verdict,
                "{}/{step_name}: verdict mismatch",
                sc.slug
            );
            assert_eq!(
                dec.determining_policy_ids, step.expected_policy_ids,
                "{}/{step_name}: determining_policy_ids mismatch",
                sc.slug
            );
        }
        assert!(
            sc.beat2.expected_policy_ids.contains(&sc.primary_rule_id),
            "{}: primary_rule_id absent from beat2 expected_policy_ids",
            sc.slug
        );
    }
    assert_eq!(seen_slugs, expected_slugs);
}
