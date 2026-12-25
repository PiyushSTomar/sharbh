//! Static `0 B JS` marketing and migration pages for Sublime-grade native editor parity.

use crate::markdown::html_escape;
use crate::routes::UrlResolver;
use crate::theme::icon;

/// Renders `/editor/` on `--target website` (`sharbh.dev`).
pub fn render_editor_page(resolver: &UrlResolver, is_pre_ga: bool) -> String {
    let migrate_href = html_escape(&resolver.href("/migrate/sublime/"));
    let drill_href = html_escape(&resolver.href("/learn/play/editor/"));
    let downloads_href = html_escape(&resolver.href("/downloads/"));
    let bench_href = html_escape(&resolver.href("/benchmarks/"));
    let spec_href = html_escape(&resolver.href("/docs/features/editor/"));
    let ide_href = html_escape(&resolver.href("/ide/"));
    let ext_icon = icon("external-link");
    let arrow = icon("arrow-right");
    let web_lead_note = if is_pre_ga {
        "<code>app.sharbh.dev/editor</code> (<code>v0.3.0</code> staged &mdash; Access-Gated)"
            .to_owned()
    } else {
        format!(
            "<a href=\"https://app.sharbh.dev/editor\" rel=\"noopener noreferrer\"><code>app.sharbh.dev/editor</code> {ext_icon}</a>, <code>v0.3.0</code> staged &mdash; Access-Gated"
        )
    };
    let primary_cta = if is_pre_ga {
        format!(
            "<a class=\"btn btn-primary\" href=\"{migrate_href}\">Migrate from Sublime Text {arrow}</a>"
        )
    } else {
        format!(
            "<a class=\"btn btn-primary\" href=\"https://app.sharbh.dev/editor\" rel=\"noopener noreferrer\">Web Editor (v0.3.0 Access-Gated) {ext_icon}</a> \
<a class=\"btn\" href=\"{migrate_href}\">Migrate from Sublime Text {arrow}</a>"
        )
    };

    format!(
        "<h1>Native Editor Parity Across Six Surfaces</h1>\n\
<p class=\"lead\">Fast, fail-closed editing built in pure Rust without embedded Python, Oniguruma, or unsafe memory maps. Run the native binary locally with <code>srx edit</code>, or preview the hosted web workbench ({web_lead_note}).</p>\n\
<div class=\"grid grid-2\">\n\
<article class=\"card\"><h3>Core Speed &amp; Workflows</h3><p class=\"muted\">Multi-cursor editing, column selection, compound <code>Goto Anything</code> (<code>file@symbol:line#term</code>), bounded regex find and replace, bookmarks, macros, and atomic undo groups share one headless <code>EditorSession</code>.</p></article>\n\
<article class=\"card\"><h3>Large-File Safety</h3><p class=\"muted\">Files above the editable threshold open in read-only <code>LargeFileMode</code> with an <code>8 MiB</code> LRU pager on desktop (<code>2 MiB</code> on SSH TUI). External truncation raises a conflict banner.</p></article>\n\
<article class=\"card\"><h3>Secret-Free Hot-Exit</h3><p class=\"muted\">Atomic recovery restores dirty buffers after crashes. Every file-backed buffer passes <code>LinearSecretMatcher</code> first so tokens never write to disk.</p></article>\n\
<article class=\"card\"><h3>Zero-Slot CLI Wait</h3><p class=\"muted\">Use <code>srx edit -w</code> as <code>EDITOR</code> or <code>GIT_EDITOR</code>. A passed OS wait pipe wakes the CLI on close or GUI crash without holding <code>srxd</code> RPC slots.</p></article>\n\
</div>\n\
<h2>Six Native Surfaces</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Surface</th><th>Runtime</th><th>Editor Capabilities</th><th>Hard Boundary</th></tr></thead><tbody>\
<tr><td>Desktop GUI</td><td><code>srx-ui</code> (GPUI)</td><td>Multi-pane splits, command palette, hot-exit, <code>system-native</code> first paint</td><td>Zero Python; zero unsafe <code>mmap</code></td></tr>\
<tr><td>SSH TUI</td><td><code>srx-tui</code></td><td><code>&gt;= 100</code>-col split, Kitty keyboard protocol, <code>50 ms</code> Escape timeout, Tab isolation</td><td>Zero <code>tree-sitter</code> C linkage; <code>&lt; 30 MiB</code> RSS</td></tr>\
<tr><td>Web</td><td><code>srx-web</code> (<code>wasm32</code>)</td><td>Isolated WASM editor island, strict Document vs Worker CSP, compact hot-exit</td><td>Zero browser storage (no cookies or Web Storage)</td></tr>\
<tr><td>Mobile</td><td><code>srx-mobile</code></td><td>Thin <code>EditorFrameRequest</code> protocol, bounded viewport diffs, macro playback</td><td>Frozen 8-symbol C-ABI; zero <code>srx-editor</code> linkage</td></tr>\
<tr><td>CLI</td><td><code>srx</code></td><td><code>srx edit</code>, <code>srx edit -w</code>, <code>srx import sublime</code></td><td>Closed Git worktree allowlist; passed OS wait pipe</td></tr>\
<tr><td>TV Kiosk</td><td><code>srx-kit::tv</code></td><td>Read-only wallboard status with 5% overscan safe area</td><td>No mutable editor input or unsafe confirms</td></tr>\
</tbody></table></div>\n\
<h2>Launch &amp; Explore</h2>\n\
<p>{primary_cta} \
<a class=\"btn\" href=\"{drill_href}\">Editor Drill (0 B JS) {arrow}</a> \
<a class=\"btn\" href=\"{ide_href}\">Native IDE Parity {arrow}</a> \
<a class=\"btn\" href=\"{bench_href}\">Benchmarks {arrow}</a> \
<a class=\"btn\" href=\"{downloads_href}\">Downloads {arrow}</a> \
<a class=\"btn\" href=\"{spec_href}\">Editor Spec {arrow}</a></p>\n"
    )
}

/// Renders `/migrate/sublime/` on `--target website` (`sharbh.dev`).
pub fn render_migrate_sublime_page(resolver: &UrlResolver) -> String {
    let editor_href = html_escape(&resolver.href("/editor/"));
    let drill_href = html_escape(&resolver.href("/learn/play/editor/"));
    let downloads_href = html_escape(&resolver.href("/downloads/"));
    let bench_href = html_escape(&resolver.href("/benchmarks/"));
    let arrow = icon("arrow-right");

    format!(
        "<h1>Migrate from Sublime Text</h1>\n\
<p class=\"lead\">Import familiar keymaps, projects, and declarative macros passively into <code>sublime.toml</code> without executing untrusted scripts or weakening fail-closed defaults.</p>\n\
<h2>1. Import Existing Configuration</h2>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">srx import sublime --keymap Default.sublime-keymap --project app.sublime-project --macro trim.sublime-macro</span></span></code></pre></div>\n\
<p class=\"prose\">Sharbh writes the imported layer to <code>&lt;config_dir&gt;/sublime.toml</code> below <code>UserGlobal</code> precedence. Review skipped commands, rejected paths, and blocked chords in the structured import report.</p>\n\
<h2>2. Use Sharbh as Your CLI and Git Editor</h2>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">EDITOR=&quot;srx edit -w&quot; git commit</span></span></code></pre></div>\n\
<p class=\"prose\">The wait pipe wakes <code>git</code> as soon as the buffer closes or the GUI exits. Linked worktrees verify canonical <code>gitdir:</code> back-pointers and allow only transient Git edit targets.</p>\n\
<h2>3. Passive Safety Boundaries</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Sublime Text Artifact</th><th>Sharbh Behavior</th><th>Reason</th></tr></thead><tbody>\
<tr><td><code>.sublime-keymap</code></td><td>Imported passively</td><td>Unknown commands are listed and skipped; <code>SafetyCapsuleLock</code> chords stay protected</td></tr>\
<tr><td><code>.sublime-project</code></td><td>Imported passively</td><td>Rejects symlinks, external roots, deep JSON, and sensitive paths</td></tr>\
<tr><td><code>.sublime-macro</code></td><td>Converted to bounded declarative ops</td><td>Enforces <code>MAX_MACRO_STEPS</code>; zero arbitrary code execution</td></tr>\
<tr><td><code>.sublime-build</code></td><td>Rejected</td><td>Untrusted shell build tasks never run during import</td></tr>\
<tr><td>Python 3.8 plugins</td><td>Excluded</td><td>Replaced by capability-sandboxed <code>WASI 0.3</code> plugins</td></tr>\
</tbody></table></div>\n\
<h2>Next Steps</h2>\n\
<p><a class=\"btn btn-primary\" href=\"{editor_href}\">Editor Overview {arrow}</a> \
<a class=\"btn\" href=\"{drill_href}\">Editor Drill (0 B JS) {arrow}</a> \
<a class=\"btn\" href=\"{bench_href}\">Benchmarks {arrow}</a> \
<a class=\"btn\" href=\"{downloads_href}\">Downloads {arrow}</a></p>\n"
    )
}
