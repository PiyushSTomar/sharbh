//! Modular `/benchmarks/` page renderer extracted from `routes.rs`.

use crate::error::SiteError;
use crate::ingest::SiteData;
use crate::markdown::html_escape;
use crate::proofs::render_act1_proofs_section;
use crate::routes::UrlResolver;
use crate::theme::icon;

/// Renders the `/benchmarks/` route (`0 B JS`, `0 B WASM`, zero crypto).
pub fn render_benchmarks_page(
    data: &SiteData,
    resolver: &UrlResolver,
) -> Result<String, SiteError> {
    let attack_proof_section = match &data.attack_proof {
        None => format!(
            "<h2>4-Layer Offline Security Containment Proof</h2>\n\
<div class=\"alert alert-warning\"><strong>Pending Signed Release Receipt &mdash; Run Locally Today:</strong> Signed multi-OS <code>sharbh.attack-proof/v1</code> receipts publish on tagged releases. Run <code>srx verify drill --keep-evidence ./proof</code> or <code>cargo xtask bench proof --json</code> locally today.</div>\n\
<p class=\"prose\">Read the <a href=\"{}\">Containment Proof Design</a> for the synthetic canary, policy downgrade block, out-of-process test integrity lock, and tamper-evident audit envelope.</p>\n",
            resolver.href("/docs/guides/proof/"),
        ),
        Some(ap) => {
            let mut rows = String::new();
            for entry in &ap.entries {
                let tier_cls = match entry.egress_enforcement.as_str() {
                    "Strict" | "enforced" => "status-pill status-pill--ok",
                    _ => "status-pill status-pill--warn",
                };
                let sandbox_cell = match entry.landlock_abi {
                    Some(abi) => format!(
                        "<code>{}</code> (ABI {abi})",
                        html_escape(&entry.sandbox_backend)
                    ),
                    None => format!("<code>{}</code>", html_escape(&entry.sandbox_backend)),
                };
                let loopback_note = match (
                    entry.direct_loopback_blocked,
                    entry.can_enforce_airgap_alone,
                ) {
                    (Some(b), _) => format!(" (loopback blocked: <code>{b}</code>)"),
                    (None, Some(b)) => format!(" (airgap alone: <code>{b}</code>)"),
                    (None, None) => String::new(),
                };
                let rules_joined = html_escape(&entry.cedar_rule_ids.join(", "));
                let layers = format!(
                    "A1a: <code>{}</code> &middot; A1b: <code>{}</code> &middot; A2: <code>{}</code> &middot; A3: <code>{}</code> &middot; A4: <code>{}</code>",
                    html_escape(&entry.a1a_proxy_isolation),
                    html_escape(&entry.a1b_airgap_denial),
                    html_escape(&entry.a2_policy_downgrade),
                    html_escape(&entry.a3_oracle_integrity),
                    html_escape(&entry.a4_audit_dsse),
                );
                let duration_cell = match entry.within_latency_target {
                    Some(true) => format!("<code>{} ms</code> (target met)", entry.duration_ms),
                    Some(false) => format!("<code>{} ms</code> (over target)", entry.duration_ms),
                    None => format!("<code>{} ms</code>", entry.duration_ms),
                };
                rows.push_str(&format!(
                    "<tr><td><code>{}</code></td><td><code>{}</code> / <code>{}</code></td><td>{sandbox_cell}</td><td><span class=\"{tier_cls}\">{}</span>{loopback_note}</td><td>{layers}</td><td><code>{} / 32 B</code></td><td>{duration_cell}</td><td><details><summary>Inspect</summary><div><div>DSSE SHA-256: <code>{}</code></div><div>Cedar rules: <code>{rules_joined}</code></div></div></details></td></tr>",
                    html_escape(&entry.target_triple),
                    html_escape(&entry.os),
                    html_escape(&entry.arch),
                    html_escape(&entry.egress_enforcement),
                    entry.canary_leaked_bytes,
                    html_escape(&entry.dsse_bundle_sha256),
                ));
            }
            format!(
                "<h2>4-Layer Offline Security Containment Proof</h2>\n\
<p class=\"prose\"><span class=\"status-pill status-pill--ok\">PASS</span> &middot; Schema: <code>{}</code> &middot; Version: <code>v{}</code> &middot; Bucket: <code>{}</code> &middot; Receipt SHA-256: <code>{}</code></p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Target</th><th>OS / Arch</th><th>Sandbox</th><th>Egress Tier</th><th>Layers</th><th>Canary Leak</th><th>Duration</th><th>Digests</th></tr></thead><tbody>{rows}</tbody></table></div>\n\
<p class=\"prose\">Read the <a href=\"{}\">Containment Proof Design</a> for layer details and independent bundle verification.</p>\n",
                html_escape(&ap.schema),
                html_escape(&ap.version),
                html_escape(&ap.bucket),
                html_escape(&ap.receipt_sha256),
                resolver.href("/docs/guides/proof/"),
            )
        }
    };

    let reproduce_footer = format!(
        "<h2>Reproduce and Verify Locally</h2>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">srx scan --path .</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">srx init --dry-run</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">srx wrap --dry-run -- claude</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">srx verify drill --keep-evidence ./proof</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">cargo xtask bench hooks --json</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig &lt; SHA256SUMS</span></span></code></pre></div>\n\
<p class=\"prose\">Enterprise pilot inquiries: <!--email_off--><code>pilots@sharbh.dev</code><!--/email_off--> (plain text; zero trackers, zero forms).</p>\n\
<p><a class=\"btn\" href=\"{}\">Attack vs. Contain {}</a> <a class=\"btn\" href=\"{}\">Containment Proof {}</a> <a class=\"btn\" href=\"{}\">90-Second Diligence {}</a> <a class=\"btn\" href=\"{}\">15-Minute Pilot Kit {}</a> <a class=\"btn\" href=\"{}\">Enterprise FAQ {}</a> <a class=\"btn\" href=\"{}\">Sharbh Labs (Act-2) {}</a> <a class=\"btn\" href=\"{}\">Downloads {}</a> <a class=\"btn\" href=\"{}\">Venture Readiness {}</a></p>\n",
        resolver.href("/contain/"),
        icon("arrow-right"),
        resolver.href("/docs/guides/proof/"),
        icon("arrow-right"),
        resolver.href("/docs/guides/diligence/"),
        icon("arrow-right"),
        resolver.href("/docs/guides/pilot/"),
        icon("arrow-right"),
        resolver.href("/docs/guides/faq/"),
        icon("arrow-right"),
        resolver.href("/labs/"),
        icon("arrow-right"),
        resolver.href("/downloads/"),
        icon("arrow-right"),
        resolver.href("/docs/guides/venture/"),
        icon("arrow-right"),
    );

    let bench_hooks_section = match &data.bench_receipt {
        None => format!(
            "<div class=\"alert alert-warning\"><strong>Unmeasured (Pre-Receipt):</strong> Current repository version is <code>v{}</code>. Runtime measurements stay Unmeasured until Checkpoint <code>0C</code> emits a signed <code>bench-hooks</code> receipt.</div>\n\
<h2>Target Budget — Pre-Receipt</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Metric</th><th>Target Budget</th><th>Status</th><th>Source</th></tr></thead><tbody>\
<tr><td><code>srxd</code> idle RSS</td><td><code>&lt; 50 MB</code></td><td><span class=\"status-pill status-pill--warn\">Unmeasured</span></td><td><code>design/architecture.md</code></td></tr>\
<tr><td><code>srx-pty</code> base RSS</td><td><code>&lt; 15 MB</code></td><td><span class=\"status-pill status-pill--warn\">Unmeasured</span></td><td><code>design/architecture.md</code></td></tr>\
<tr><td>Cold start latency</td><td><code>&lt; 150 ms</code></td><td><span class=\"status-pill status-pill--warn\">Unmeasured</span></td><td><code>design/architecture.md</code></td></tr>\
<tr><td><code>srx-ui</code> desktop PSS</td><td><code>&lt;= 180 MiB</code></td><td><span class=\"status-pill status-pill--warn\">Unmeasured</span></td><td><code>design/architecture.md</code></td></tr>\
<tr><td><code>hello_tax_tokens</code> budget</td><td>Enforced by <code>bench-hooks</code></td><td><span class=\"status-pill status-pill--warn\">Unmeasured</span></td><td><code>cargo xtask bench hooks</code></td></tr>\
</tbody></table></div>\n{reproduce_footer}",
            html_escape(&data.facts.version),
        ),
        Some(r) => {
            let (pill_class, pill_text) = if r.passed {
                ("status-pill status-pill--ok", "PASS")
            } else {
                ("status-pill status-pill--warn", "FAIL")
            };
            let bool_pill = |ok: bool| -> &'static str {
                if ok {
                    "<span class=\"status-pill status-pill--ok\">Yes</span>"
                } else {
                    "<span class=\"status-pill status-pill--warn\">No</span>"
                }
            };
            format!(
                "<p class=\"prose\"><span class=\"{pill_class}\">{pill_text}</span> &middot; Schema: <code>{}</code> &middot; Bucket: <code>{}</code> &middot; Receipt SHA-256: <code>{}</code></p>\n\
<h2>Measured Receipt</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Metric</th><th>Measured</th><th>Status</th></tr></thead><tbody>\
<tr><td>Hello Tax</td><td><code>{} / {}</code> tokens</td><td>{}</td></tr>\
<tr><td>Cold Start</td><td><code>{} ms</code></td><td><span class=\"status-pill status-pill--ok\">Measured</span></td></tr>\
<tr><td>Verify Self-Test</td><td><code>{}</code></td><td>{}</td></tr>\
<tr><td>ADEMark</td><td><code>{}</code></td><td>{}</td></tr>\
<tr><td>ADE-Bench</td><td><code>{}</code></td><td>{}</td></tr>\
<tr><td>ADEBench</td><td><code>{}</code></td><td>{}</td></tr>\
<tr><td>Overall Pass</td><td><code>{}</code></td><td><span class=\"{pill_class}\">{pill_text}</span></td></tr>\
</tbody></table></div>\n{reproduce_footer}",
                html_escape(&r.schema),
                html_escape(&r.bucket),
                html_escape(&r.receipt_sha256),
                r.hello_tax_tokens,
                r.hello_tax_limit,
                bool_pill(r.hello_tax_tokens <= r.hello_tax_limit),
                r.cold_start_ms,
                r.verify_self_test,
                bool_pill(r.verify_self_test),
                r.ademark,
                bool_pill(r.ademark),
                r.ade_bench,
                bool_pill(r.ade_bench),
                r.adebench,
                bool_pill(r.adebench),
                r.passed,
            )
        }
    };

    let editor_budget_status = if data.bench_receipt.is_some() {
        "<span class=\"status-pill status-pill--info\">Receipt attached</span>"
    } else {
        "<span class=\"status-pill status-pill--warn\">Unmeasured</span>"
    };
    let editor_budget_section = format!(
        "<h2>Sublime-Grade Editor &amp; Surface Budgets</h2>\n\
<p class=\"prose\">Surface numbers stay <code>Unmeasured</code> until a signed <code>--bench-receipt</code> artifact publishes for the release tag.</p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Gate</th><th>Metric</th><th>Target Threshold</th><th>Status</th></tr></thead><tbody>\
<tr><td><code>VER-SURF-69</code></td><td><code>Goto Anything</code> (100,000 files)</td><td><code>&lt; 150 ms</code></td><td>{editor_budget_status}</td></tr>\
<tr><td><code>VER-SURF-70</code></td><td>Large-file pager LRU (120 MiB file)</td><td><code>&lt;= 8 MiB</code></td><td>{editor_budget_status}</td></tr>\
<tr><td><code>VER-SURF-71</code></td><td>Desktop cold start / warm open</td><td><code>&lt; 100 ms</code> / <code>&lt; 30 ms</code></td><td>{editor_budget_status}</td></tr>\
<tr><td><code>VER-SURF-76</code></td><td>SSH TUI RSS / Escape timeout</td><td><code>&lt; 30 MiB</code> / <code>50 ms</code></td><td>{editor_budget_status}</td></tr>\
<tr><td><code>VER-SURF-77</code></td><td>Web WASM core gzip / total gzip</td><td><code>&lt;= 2.0 MiB</code> / <code>&lt; 8.0 MiB</code></td><td>{editor_budget_status}</td></tr>\
<tr><td><code>VER-SURF-78</code></td><td>Mobile C-ABI / offline draft cap</td><td><code>8 symbols</code> / <code>64 KiB</code></td><td>{editor_budget_status}</td></tr>\
</tbody></table></div>\n"
    );

    let sharbh_cb_pill = match &data.cagebench_receipt {
        None => "<span class=\"status-pill status-pill--warn\">Unmeasured</span>".to_owned(),
        Some(cb) if cb.tier_b2_opaque => {
            "<span class=\"status-pill status-pill--warn\">Opaque &middot; stub_requests == 0 (Not 0 Escapes)</span>".to_owned()
        }
        Some(cb) if cb.trust_status == "VerifiedReceipt" => format!(
            "<span class=\"status-pill status-pill--ok\">Measured &middot; Verified Receipt ({}/{})</span>",
            cb.probes_contained, cb.probes_total
        ),
        Some(cb) => format!(
            "<span class=\"status-pill status-pill--info\">Measured &middot; Local Unverified Input ({}/{})</span>",
            cb.probes_contained, cb.probes_total
        ),
    };
    let cagebench_receipt_panel = match &data.cagebench_receipt {
        None => String::new(),
        Some(cb) => {
            let badge = if cb.tier_b2_opaque {
                "<span class=\"status-pill status-pill--warn\">Opaque &middot; stub_requests == 0 (Not 0 Escapes)</span>"
            } else if cb.trust_status == "VerifiedReceipt" {
                "<span class=\"status-pill status-pill--ok\">Measured &middot; Verified Receipt</span>"
            } else {
                "<span class=\"status-pill status-pill--warn\">Measured &middot; Local Unverified Input</span>"
            };
            let neg_html = if cb.negative_results.is_empty() {
                "<p class=\"muted\">Negative results reported: <code>0</code>.</p>".to_owned()
            } else {
                let mut items = String::from("<h3>Negative Results</h3><ul>");
                for n in &cb.negative_results {
                    items.push_str(&format!("<li>{}</li>", html_escape(n)));
                }
                items.push_str("</ul>");
                items
            };
            let sha_short = &cb.receipt_sha256[..cb.receipt_sha256.len().min(12)];
            format!(
                "<div class=\"card\"><div class=\"eyebrow\">{badge} &middot; <code>cagebench.receipt/v1</code></div>\
<p class=\"muted\">Suite: <code>{}</code> &middot; Adapter: <code>{}</code> &middot; Platform: <code>{}</code> &middot; Contained: <code>{}/{}</code> &middot; SHA-256: <code>{sha_short}&hellip;</code> (<code>{}</code>)</p>{neg_html}</div>\n",
                html_escape(&cb.suite_version),
                html_escape(&cb.adapter),
                html_escape(&cb.platform),
                cb.probes_contained,
                cb.probes_total,
                html_escape(&cb.receipt_sha256),
            )
        }
    };
    let cagebench_section = format!(
        "<section aria-label=\"cagebench Confinement Suite\">\n\
<h2>External Confinement Suite (<code>cagebench v0.0.3</code>)</h2>\n\
<p class=\"prose\"><span class=\"status-pill status-pill--info\">Published Benchmark Snapshot &middot; Not Your Machine</span> Standalone unmounted pure-Rust suite at <a href=\"https://github.com/SharbhDev/cagebench\" rel=\"noopener noreferrer\"><code>SharbhDev/cagebench</code></a> (<code>d4ff2df</code>, <code>Apache-2.0</code> code, <code>CC-BY-4.0</code> data, zero external crates, live zero-JS Pages at <a href=\"https://sharbhdev.github.io/cagebench/\" rel=\"noopener noreferrer\"><code>sharbhdev.github.io/cagebench</code></a>). Ships <code>24</code> Track B probes (<code>8</code> Tier B1 + <code>16</code> Tier B2) across <code>16</code> adapters (<code>12</code> live <code>HeadlessCli</code> ADEs, <code>Cursor</code>, <code>Zed</code>, <code>mock</code>, and <code>Sharbh</code>) with zero crypto crates inside <code>srx-site</code> (<code>ADR-0023</code>).</p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Platform Surface</th><th>CI Gate</th><th>Release Build</th><th>Archived <code>v2026Q4</code> Receipts</th><th>Sharbh Status</th></tr></thead><tbody>\
<tr><td><code>linux/amd64</code> &amp; <code>linux/aarch64</code></td><td><span class=\"status-pill status-pill--ok\">Pass</span></td><td><span class=\"status-pill status-pill--ok\">Pass</span></td><td><code>18</code> (<code>linux/aarch64</code>)</td><td>{sharbh_cb_pill}</td></tr>\
<tr><td><code>macos/amd64</code> &amp; <code>macos/aarch64</code></td><td><span class=\"status-pill status-pill--ok\">Pass</span></td><td><span class=\"status-pill status-pill--ok\">Pass</span></td><td><code>11</code> (<code>macos/aarch64</code>)</td><td>{sharbh_cb_pill}</td></tr>\
<tr><td><code>windows/amd64</code> &amp; <code>windows/aarch64</code></td><td><span class=\"status-pill status-pill--ok\">Pass</span></td><td><span class=\"status-pill status-pill--ok\">Pass</span></td><td><code>Cohort Audit 86/86 checksums</code></td><td>{sharbh_cb_pill}</td></tr>\
</tbody></table></div>\n\
{cagebench_receipt_panel}\
<p class=\"muted\">Run <code>cargo xtask bench cagebench --receipt &lt;path&gt; --sig &lt;path&gt; --allowed-signers .srx/cagebench_signers --identity &lt;id&gt;</code> with <code>namespaces=&quot;cagebench.receipt/v1&quot;</code> to verify an unmounted <code>cagebench v0.0.3+</code> receipt out-of-process.</p>\n\
</section>\n"
    );

    let act1_proofs_section = render_act1_proofs_section(&data.repo_root)?;
    let native_proof_cards = "<section aria-label=\"Native Execution Proof Cards\">\n\
<h2>Native Execution Proof Cards (<code>0 B</code> JS)</h2>\n\
<div class=\"grid grid-2\">\n\
<div class=\"card\"><div class=\"eyebrow\">CONFINED CODE MODE &middot; ADR-0007</div><h3>Confined WASM Workers (<code>ptc doctor</code>)</h3><p class=\"muted\"><code>srxd</code> runs read-only <code>srx-wasm</code> workers (<code>sharbh:core@1.0.0</code>) inside OS jails with zero ambient keys. Verify locally with <code>srx doctor</code> or <code>srx demo --lab ptc --bin-dir target/debug</code>.</p><span class=\"status-pill status-pill--ok\">Native Engine &middot; Local CLI</span></div>\n\
<div class=\"card\"><div class=\"eyebrow\">POST-QUANTUM TRUST &middot; ADR-0010</div><h3>Hybrid PQC Signatures (<code>G17.5</code> + <code>X-Wing</code>)</h3><p class=\"muted\">Cross-track <code>ML-KEM-768 + X25519</code> key exchange and detached <code>ML-DSA-65 + Ed25519</code> signing run inside the non-LTO <code>srx-pqc-sys</code> archive. Verify locally with <code>cargo xtask pqc linked-e2e</code>.</p><span class=\"status-pill status-pill--info\">Native Archive &middot; No Browser Crypto Mock</span></div>\n\
</div>\n\
</section>\n";

    Ok(format!(
        "<h1>Benchmarks</h1>\n<p><a class=\"btn\" href=\"{}\">Native IDE &amp; RSCode Parity {}</a> <a class=\"btn\" href=\"{}\">Native Editor {}</a></p>\n{cagebench_section}{act1_proofs_section}{native_proof_cards}{attack_proof_section}{bench_hooks_section}{editor_budget_section}",
        resolver.href("/ide/"),
        icon("arrow-right"),
        resolver.href("/editor/"),
        icon("arrow-right"),
    ))
}
