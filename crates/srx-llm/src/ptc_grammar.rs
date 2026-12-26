//! Static syntax-only `ptc-js/v1` Lark grammar for local `llguidance` decoding (`v0.2.0`, `NG-4`).
//!
//! Grammar constraints only reduce `PTC_E001_UNSUPPORTED_SYNTAX` fallback turns.
//! Security remains enforced by `srx-ptc`, `srx-jail`, and `Cedar` `AgentPolicyGate`.

use crate::GrammarConstraint;

/// Canonical identifier for the `ptc-js/v1` decoding grammar.
pub const PTC_JS_V1_GRAMMAR_ID: &str = "ptc-js/v1";

/// Embedded static Lark grammar matching `crates/srx-wasm/src/ptc/ast.rs`.
pub const PTC_JS_V1_LARK_GRAMMAR: &str = include_str!("ptc_grammar.lark");

/// Representative valid `ptc-js/v1` scripts shared by `srx-llm` and `srx-wasm` parity tests.
pub const PTC_JS_V1_PARITY_CORPUS: &[&str] = &[
    r#"const r = await tools.call("read_file", { path: "src/lib.rs" });
return { ok: r.ok };"#,
    r#"const files = ["a.rs", "b.rs"];
const { length: count } = files;
let total = 0;
for (const f of files) {
  const tag = `file:${f}`;
  if (tag?.length > 0 ?? false) {
    total += 1;
  }
}
const out = await Promise.all(files.map(f => tools.call("read_file", { path: f })));
const mapped = out.map(r => r.tool).filter(t => t === "read_file");
return { count, total, hits: mapped.length };"#,
    r#"let sum = 0;
for (let i = 0; i < 4; i += 1) {
  if (i === 2) {
    continue;
  }
  sum += i;
}
return sum;"#,
    r#"const base = { a: 1 };
const merged = { ...base, b: 2 };
const list = [1, 2, ...[3]];
return { merged, list };"#,
    r#"const a = await tools.call("edit_file", { path: "existing.txt", target: "old", replacement: "new" });
const b = await tools.call("write_file", { path: "created.txt", content: "ok" });
return { a: a.ok, b: b.ok };"#,
    r#"try { return 1; } catch (e) { return 2; }"#,
];

/// Representative disallowed scripts rejected by both `ptc_grammar.lark` and `srx-ptc`.
pub const PTC_JS_V1_REJECT_CORPUS: &[&str] = &[
    r#"const x: number = 1;
return x;"#,
    r#"if (a == b) {
  return 1;
}"#,
    r#"if (a != b) {
  return 1;
}"#,
    r#"const r = await tools[name]({});
return r;"#,
    r#"const x = a as any;
return x;"#,
    r#"var x = 1;
return x;"#,
    r#"class Evil {}
return 1;"#,
    r#"function f() { return 1; }
return f();"#,
    r#"import fs from "fs";
return 1;"#,
    r#"try { return 1; } finally { return 2; }"#,
    r#"throw "boom";"#,
    r#"const d = new Date();
return d;"#,
    r#"const r = await tools["read_file"]({});
return r;"#,
    r#"const r = await tools?.call("read_file", {});
return r;"#,
];

/// Returns the static `GrammarConstraint::Ebnf` carrying `ptc-js/v1` Lark rules.
#[must_use]
pub fn ptc_js_v1_grammar_constraint() -> GrammarConstraint {
    GrammarConstraint::Ebnf(PTC_JS_V1_LARK_GRAMMAR.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ptc_grammar_exports_non_empty_ebnf_and_corpus() {
        assert!(!PTC_JS_V1_LARK_GRAMMAR.trim().is_empty());
        assert_eq!(
            ptc_js_v1_grammar_constraint(),
            GrammarConstraint::Ebnf(PTC_JS_V1_LARK_GRAMMAR.to_owned())
        );
        assert!(PTC_JS_V1_PARITY_CORPUS.len() >= 5);
        assert!(PTC_JS_V1_REJECT_CORPUS.len() >= 4);
    }
}
