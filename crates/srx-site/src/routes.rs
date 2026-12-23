use crate::cli::{BuildMode, SiteTarget};
use crate::diagrams::{
    render_arch_bus_svg, render_arch_mobile_bus_svg, render_arch_watermark_svg,
    render_audit_card_silk_svg, render_budgets_wave_svg, render_compare_flow_svg,
    render_hero_gutter_left_svg, render_hero_gutter_right_svg, render_hero_stack_svg,
    render_hw_step_svg, render_ipc_topology_svg, render_subtrack_heatmap_svg,
    render_trinity_seam_svg, render_trinity_solid_svg, render_verdict_bar_svg,
};
use crate::error::SiteError;
use crate::ingest::{
    DocPage, SUBTRACK_DEFS, SiteData, ToolRow, extract_gtm_summary, strip_front_matter,
};
use crate::learn::{
    PERSONA_TRACKS, render_drill, render_games_arcade, render_home_micro_playground,
    render_learn_hub, render_persona_track, render_play_hub,
};
use crate::markdown::{
    TocItem, brand_asset_dimensions, html_escape, render_markdown_doc_with_assets,
    sanitize_external_url,
};
use crate::theme::{
    ArcadeIntegrity, THEME_FAMILIES, brand_mark_svg, brand_wordmark_svg, icon, icon_paths,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const GH_PAGES_CSP: &str = "default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; connect-src 'none'; form-action 'none'; base-uri 'none'; object-src 'none'";
const WEBSITE_HEADERS_BASE: &str = "/*\n  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n  X-Frame-Options: DENY\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n  Permissions-Policy: camera=(), microphone=(), geolocation=()\n\n/investors/*\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; media-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n\n/assets/*\n  Cache-Control: public, max-age=300, must-revalidate\n\n/assets/pitch/media/*\n  ! Cache-Control\n  Cache-Control: public, max-age=31536000, immutable\n\n/build-manifest.json\n  Cache-Control: no-cache, must-revalidate\n";
const WEBSITE_HEADERS_ARCADE: &str = "/*\n  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n  X-Frame-Options: DENY\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n  Permissions-Policy: camera=(), microphone=(), geolocation=()\n\n/investors/*\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; media-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n\n/learn/play/cedar/*\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n\n/learn/play/undo/*\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n\n/learn/play/tokens/*\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n\n/learn/play/lattice/*\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n\n/learn/play/swarm/*\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n\n/learn/play/voice/*\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'\n\n/assets/*\n  Cache-Control: public, max-age=300, must-revalidate\n\n/assets/pitch/media/*\n  ! Cache-Control\n  Cache-Control: public, max-age=31536000, immutable\n\n/build-manifest.json\n  Cache-Control: no-cache, must-revalidate\n";
const WEBSITE_REDIRECTS: &str = "/audit/* /tools/:splat 301\n/games /learn/play/ 301\n/games/* /learn/play/:splat 301\n/docs/features/matrix/ /matrix/ 301\n/docs/features/matrix /matrix/ 301\n/docs/guides/roadmap/ /roadmap/ 301\n/docs/guides/roadmap /roadmap/ 301\n";

#[derive(Debug, Clone)]
pub struct UrlResolver {
    pub origin: String,
    pub base_path: String,
    pub asset_versions: BTreeMap<String, String>,
    pub arcade_integrity: Option<ArcadeIntegrity>,
}

impl UrlResolver {
    pub fn new(origin: &str, base_path: &str) -> Self {
        let clean_origin = origin.trim_end_matches('/').to_owned();
        let trimmed = base_path.trim().trim_matches('/');
        let clean_base = if trimmed.is_empty() {
            String::new()
        } else {
            format!("/{trimmed}")
        };
        Self {
            origin: clean_origin,
            base_path: clean_base,
            asset_versions: BTreeMap::new(),
            arcade_integrity: None,
        }
    }

    pub fn with_asset_versions(mut self, versions: BTreeMap<String, String>) -> Self {
        self.asset_versions = versions;
        self
    }

    pub fn with_arcade_integrity(mut self, integrity: Option<ArcadeIntegrity>) -> Self {
        self.arcade_integrity = integrity;
        self
    }

    pub fn href(&self, route: &str) -> String {
        if route.starts_with("http://") || route.starts_with("https://") {
            return route.to_owned();
        }
        let path = if route.starts_with('/') {
            route.to_owned()
        } else {
            format!("/{route}")
        };
        if self.base_path.is_empty() {
            path
        } else {
            format!("{}{}", self.base_path, path)
        }
    }

    pub fn canonical(&self, route: &str) -> String {
        format!("{}{}", self.origin, self.href(route))
    }

    pub fn asset(&self, rel: &str) -> String {
        let clean = rel.trim_start_matches('/');
        let base = self.href(&format!("/assets/{clean}"));
        match self.asset_versions.get(clean) {
            Some(ver) => format!("{base}?v={ver}"),
            None => base,
        }
    }
}

#[derive(Debug, Clone)]
struct DocPrefix {
    guides: &'static str,
    specs: &'static str,
    adr: &'static str,
    features: &'static str,
    research: &'static str,
}

fn doc_prefix_for(target: SiteTarget) -> DocPrefix {
    match target {
        SiteTarget::Website => DocPrefix {
            guides: "/docs/guides",
            specs: "/docs/specs",
            adr: "/docs/adr",
            features: "/docs/features",
            research: "/docs/research",
        },
        SiteTarget::GhPages => DocPrefix {
            guides: "/guides",
            specs: "/specs",
            adr: "/adr",
            features: "/features",
            research: "/research",
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DossierLinkMode {
    GitHub,
    LocalAudit,
    LocalTools,
}

fn build_doc_route_map(
    data: &SiteData,
    target: SiteTarget,
    mode: BuildMode,
    p: &DocPrefix,
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for d in &data.specs_docs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.specs, d.slug));
    }
    for d in &data.adr_docs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.adr, d.slug));
    }
    for d in &data.feature_docs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.features, d.slug));
    }
    for d in &data.research_briefs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.research, d.slug));
    }
    for d in &data.guide_docs {
        map.insert(d.rel_path.clone(), format!("{}/{}/", p.guides, d.slug));
    }
    map.insert("specs/README.md".to_owned(), format!("{}/", p.specs));
    map.insert("adr/README.md".to_owned(), format!("{}/", p.adr));
    map.insert("features/README.md".to_owned(), format!("{}/", p.features));
    map.insert("research/README.md".to_owned(), format!("{}/", p.research));
    if target == SiteTarget::Website {
        map.insert("features/matrix.md".to_owned(), "/matrix/".to_owned());
        map.insert("design/roadmap.md".to_owned(), "/roadmap/".to_owned());
        map.insert("pitch/README.md".to_owned(), "/investors/".to_owned());
        for (slug, doc) in &data.learn_handbooks {
            map.insert(doc.rel_path.clone(), format!("/learn/{slug}/"));
        }
    }
    if target == SiteTarget::Website && mode == BuildMode::Full {
        for tool in &data.tools {
            map.insert(tool.dossier_path.clone(), format!("/tools/{}/", tool.slug));
        }
    }
    if target == SiteTarget::GhPages && mode == BuildMode::Full {
        for tool in &data.tools {
            map.insert(tool.dossier_path.clone(), format!("/audit/{}/", tool.slug));
        }
    }
    map
}

pub fn emit_site(
    data: &SiteData,
    target: SiteTarget,
    mode: BuildMode,
    resolver: &UrlResolver,
    git_sha: &str,
    out_dir: &Path,
) -> Result<usize, SiteError> {
    let mut pages: BTreeMap<String, String> = BTreeMap::new();
    let mut static_files: BTreeMap<String, String> = BTreeMap::new();

    match target {
        SiteTarget::GhPages => {
            static_files.insert(".nojekyll".to_owned(), String::new());
            build_gh_pages(data, mode, resolver, git_sha, &mut pages, &mut static_files)?;
        }
        SiteTarget::Website => {
            let headers = if resolver.arcade_integrity.is_some() {
                WEBSITE_HEADERS_ARCADE
            } else {
                WEBSITE_HEADERS_BASE
            };
            static_files.insert("_headers".to_owned(), headers.to_owned());
            static_files.insert("_redirects".to_owned(), WEBSITE_REDIRECTS.to_owned());
            build_website(data, mode, resolver, git_sha, &mut pages, &mut static_files)?;
        }
    }

    for route in pages.keys() {
        if route == "/r" || route == "/r/" || route.starts_with("/r/") {
            return Err(SiteError::SecurityViolation(format!(
                "Route '{route}' is reserved for app.sharbh.dev and banned on {}.",
                target.as_str()
            )));
        }
    }

    let mut sitemap_urls: Vec<String> = Vec::new();
    for (route, html) in &pages {
        if route == "/404.html" {
            fs::write(out_dir.join("404.html"), html)?;
            continue;
        }
        let rel_dir = route.trim_matches('/');
        let dir = if rel_dir.is_empty() {
            out_dir.to_path_buf()
        } else {
            out_dir.join(rel_dir)
        };
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("index.html"), html)?;
        sitemap_urls.push(resolver.canonical(route));
    }

    sitemap_urls.sort();
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for u in &sitemap_urls {
        sitemap.push_str(&format!("  <url><loc>{}</loc></url>\n", html_escape(u)));
    }
    sitemap.push_str("</urlset>\n");
    static_files.insert("sitemap.xml".to_owned(), sitemap);
    static_files.insert(
        "robots.txt".to_owned(),
        format!(
            "User-agent: *\nAllow: /\nSitemap: {}\n",
            resolver.canonical("/sitemap.xml")
        ),
    );

    for (rel, content) in &static_files {
        let dest = out_dir.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dest, content)?;
    }

    Ok(pages.len())
}

fn theme_color_meta(data: &SiteData) -> String {
    let tokens = data.facts.tokens.as_ref().and_then(|r| r.as_ref().ok());
    let dark = tokens
        .and_then(|bt| bt.themes.get("sharbh-dark"))
        .and_then(|t| t.chrome.get("bg_canvas"))
        .map(|c| c.rgb.to_hex())
        .unwrap_or_else(|| "#0D1117".to_owned());
    let light = tokens
        .and_then(|bt| bt.themes.get("sharbh-light"))
        .and_then(|t| t.chrome.get("bg_canvas"))
        .map(|c| c.rgb.to_hex())
        .unwrap_or_else(|| "#FFFFFF".to_owned());
    format!(
        "<meta name=\"theme-color\" media=\"(prefers-color-scheme: dark)\" content=\"{}\">\n\
<meta name=\"theme-color\" media=\"(prefers-color-scheme: light)\" content=\"{}\">\n",
        html_escape(&dark),
        html_escape(&light),
    )
}

struct ShellCtx<'a> {
    target: SiteTarget,
    resolver: &'a UrlResolver,
    data: &'a SiteData,
    git_sha: &'a str,
}

fn render_faq_section(
    workspace_crates: usize,
    spec_count: usize,
    dossier_total: usize,
    roadmap_href: &str,
    matrix_href: &str,
    surfaces_href: &str,
) -> String {
    let items: [(&str, String); 5] = [
        (
            "What ships today in version 0.0.1 versus version 0.1.0?",
            format!(
                "Version 0.0.1 is a source checkpoint with {workspace_crates} Rust workspace crates, Cedar policy evaluation, OS sandbox adapters, {spec_count} crate specs, and {dossier_total} tool audits. Packaged binaries and the microVM driver ship at version 0.1.0. Inspect exit gates on the <a href=\"{roadmap_href}\">release roadmap</a>."
            ),
        ),
        (
            "How does Sharbh isolate parallel code agents on one machine?",
            "Each worker runs in a dedicated Git worktree inside a native OS sandbox without Docker. Linux uses Landlock and seccomp, macOS uses Seatbelt, and <code>srx-policy</code> checks every tool call, file path, and network request against Cedar rules.".to_owned(),
        ),
        (
            "Does Sharbh wrap external CLI agents or replace the runtime?",
            format!(
                "Sharbh builds a first-party Rust daemon (<code>srxd</code>) and six native surfaces (CLI, TUI, Desktop GUI, Web, Mobile / Tablet, and TV Kiosk). It replaces Electron and Node wrappers. Read the topology on <a href=\"{surfaces_href}\">surfaces</a> or compare features in the <a href=\"{matrix_href}\">matrix</a>."
            ),
        ),
        (
            "Why does sharbh.dev ship zero JavaScript and zero telemetry?",
            "Pure Rust (<code>srx-site</code>) compiles every standard page with strict <code>script-src 'none'</code> headers, zero cookies, and zero third-party requests. Only optional arcade drills under <code>/learn/play/</code> load WebAssembly modules with SHA-256 integrity checks.".to_owned(),
        ),
        (
            "Why the name Sharbh?",
            "The name Sharbh comes from Sanskrit Sharabha, a classical symbol of measured strength that restores calm when force runs unchecked. The runtime applies that discipline to code agents: parallel workers move fast inside strict OS sandboxes, Cedar policy gates, and isolated verification lanes.".to_owned(),
        ),
    ];
    let chev = icon("chevron-right");
    let mut list = String::new();
    for (idx, (q, a_html)) in items.into_iter().enumerate() {
        let open = if idx == 0 { " open" } else { "" };
        list.push_str(&format!(
            "<details class=\"faq-item\"{open}><summary class=\"faq-q\">{chev}<span>{q}</span></summary><div class=\"faq-a\"><p>{a_html}</p></div></details>\n"
        ));
    }
    format!(
        "<div id=\"faq\" class=\"vf-faq\">\
<span class=\"sec-mark\">FAQ &middot; 5 answers</span>\
<h2 id=\"faq-heading\">Common runtime and verification questions</h2>\
<div class=\"faq-list\">\n{list}</div>\
</div>\n"
    )
}

fn page_shell_compact(
    ctx: &ShellCtx<'_>,
    route: &str,
    title: &str,
    description: &str,
    body_html: &str,
) -> String {
    let ShellCtx {
        target,
        resolver,
        data,
        git_sha,
    } = *ctx;
    let nav_items: &[(&str, &str)] = match target {
        SiteTarget::Website => &[
            ("/docs/", "Docs"),
            ("/tools/", "Tools"),
            ("/matrix/", "Matrix"),
            ("/learn/", "Learn"),
            ("/brand/", "Brand"),
        ],
        SiteTarget::GhPages => &[
            ("/docs/", "Docs"),
            ("/specs/", "Specs"),
            ("/adr/", "ADRs"),
            ("/features/", "Features"),
            ("/research/", "Research"),
            ("/audit/", "Audit"),
        ],
    };
    let mut nav_links = String::new();
    let mut mobile_links = String::new();
    for (path, label) in nav_items {
        let current = if route == *path || (path != &"/" && route.starts_with(path)) {
            " aria-current=\"page\""
        } else {
            ""
        };
        let url = html_escape(&resolver.href(path));
        nav_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
        mobile_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
    }
    if target == SiteTarget::Website {
        // Keep app.sharbh.dev unlinked until v0.3.0 Access-Gated launch.
    }
    mobile_links.push_str(
        "<a href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">Prangri (GUI)</a>\
<a href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">Shulni (.sn)</a>",
    );
    mobile_links.push_str(
        "<a href=\"https://github.com/SharbhDev/sharbh\" rel=\"noopener noreferrer\">GitHub Source</a>",
    );
    let page_title = format!("{title} — Sharbh");
    let short_sha: String = git_sha.chars().take(7).collect();
    let canonical = resolver.canonical(route);
    let body_cls = match target {
        SiteTarget::Website => "surface-flagship",
        SiteTarget::GhPages => "surface-telemetry",
    };
    let csp_meta = if target == SiteTarget::GhPages {
        format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{GH_PAGES_CSP}\">\n")
    } else {
        String::new()
    };
    let index_href = match target {
        SiteTarget::Website => ("/tools/", "Tool Explorer"),
        SiteTarget::GhPages => ("/audit/", "Audit Index"),
    };
    let theme_radios = "<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-light\">\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-auto\" checked>\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-obsidian\">\
<input class=\"theme-radio\" type=\"checkbox\" id=\"motion-pause\" aria-label=\"Pause motion\">\n";
    let mobile_nav = format!(
        "<nav id=\"mobile-nav\" class=\"mobile-nav\" popover=\"auto\" aria-label=\"Mobile\">\
<div class=\"pop-head\"><strong>Navigation</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"mobile-nav\" popovertargetaction=\"hide\">Esc</button></div>\
<div class=\"mobile-nav-list\">{mobile_links}</div>\
<div class=\"mobile-motion-row\"><label class=\"nav-btn motion-toggle\" for=\"motion-pause\"><span class=\"mp-ico-pause\">{}</span><span class=\"mp-ico-play\">{}</span><span>Pause motion</span></label></div>\
<div class=\"mobile-mode-row\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"theme-light\">{}<span>Light</span></label>\
<label class=\"mode-opt\" for=\"theme-auto\">{}<span>Auto</span></label>\
<label class=\"mode-opt\" for=\"theme-obsidian\">{}<span>Dark</span></label>\
</div>\
</nav>\n",
        icon("pause"),
        icon("play"),
        icon("sun"),
        icon("sun-moon"),
        icon("moon"),
    );
    let theme_meta = theme_color_meta(data);
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
{theme_meta}<title>{}</title>\n\
<meta name=\"description\" content=\"{}\">\n\
<link rel=\"canonical\" href=\"{}\">\n\
{csp_meta}\
<meta property=\"og:title\" content=\"{}\">\n\
<meta property=\"og:description\" content=\"{}\">\n\
<meta property=\"og:url\" content=\"{}\">\n\
<meta property=\"og:type\" content=\"article\">\n\
<meta property=\"og:image\" content=\"{}\">\n\
<meta name=\"twitter:card\" content=\"summary_large_image\">\n\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"{}\">\n\
<link rel=\"stylesheet\" href=\"{}\">\n\
</head>\n<body class=\"{body_cls}\">\n\
<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n\
{theme_radios}\
<header class=\"site-header\"><div class=\"header-inner\">\
<a class=\"brand-link\" href=\"{}\">{}{}<span class=\"sr-only\">Sharbh</span></a>\
<nav class=\"nav-primary\" aria-label=\"Primary\">{nav_links}</nav>\
<div class=\"nav-actions\">\
<label class=\"nav-icon-btn motion-toggle motion-toggle--hdr\" for=\"motion-pause\" title=\"Pause motion\"><span class=\"mp-ico-pause\">{}</span><span class=\"mp-ico-play\">{}</span><span class=\"mp-lbl mp-pause\">Pause motion</span><span class=\"mp-lbl mp-play\">Resume</span></label>\
<div class=\"mode-switch\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"theme-light\" title=\"Light mode (page preview)\">{}<span class=\"sr-only\">Light</span></label>\
<label class=\"mode-opt\" for=\"theme-auto\" title=\"Follow OS color mode\">{}<span class=\"sr-only\">Auto</span></label>\
<label class=\"mode-opt\" for=\"theme-obsidian\" title=\"Dark mode (page preview)\">{}<span class=\"sr-only\">Dark</span></label>\
</div>\
<a class=\"nav-icon-btn\" href=\"https://github.com/SharbhDev/sharbh\" rel=\"noopener noreferrer\" aria-label=\"GitHub Repository\">{}</a>\
<button type=\"button\" class=\"mobile-menu-btn\" popovertarget=\"mobile-nav\" aria-label=\"Open menu\">Menu</button>\
</div></div></header>\n\
{mobile_nav}\
<main id=\"content\"><div class=\"container\">\n{body_html}\n</div></main>\n\
<footer class=\"site-footer\"><div class=\"footer-bottom\"><div class=\"footer-inner\">\
<span class=\"footer-brand-lockup\">{}<strong class=\"sr-only\">Sharbh</strong>{}<span>v{} &middot; <code>{}</code> &middot; Apache-2.0 License</span></span>\
<span class=\"nowrap\"><a href=\"{}\">{}</a> &middot; <a href=\"{}\">Docs</a> &middot; <a href=\"https://sharbh.dev/\">sharbh.dev</a> &middot; <a href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">Prangri</a> &middot; <a href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">Shulni</a></span>\
</div></div></footer>\n</body>\n</html>\n",
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(&format!(
            "{}{}",
            resolver.origin,
            resolver.asset("brand/og-sharbh-1200x630.jpg")
        )),
        html_escape(&resolver.asset("brand/mark.svg")),
        html_escape(&resolver.asset("site.css")),
        html_escape(&resolver.href("/")),
        brand_mark_svg("brand-mark", 24),
        brand_wordmark_svg(),
        icon("pause"),
        icon("play"),
        icon("sun"),
        icon("sun-moon"),
        icon("moon"),
        icon("github"),
        brand_mark_svg("brand-mark brand-mark--sm", 16),
        brand_wordmark_svg(),
        html_escape(&data.facts.version),
        html_escape(&short_sha),
        html_escape(&resolver.href(index_href.0)),
        index_href.1,
        html_escape(&resolver.href("/docs/")),
    )
}

fn page_shell(
    ctx: &ShellCtx<'_>,
    route: &str,
    title: &str,
    description: &str,
    body_html: &str,
) -> String {
    let ShellCtx {
        target,
        resolver,
        data,
        git_sha,
    } = *ctx;
    let p = doc_prefix_for(target);
    let body_cls = match target {
        SiteTarget::Website => "surface-flagship",
        SiteTarget::GhPages => "surface-telemetry",
    };
    let nav_items: &[(&str, &str)] = match target {
        SiteTarget::Website => &[
            ("/docs/", "Docs"),
            ("/tools/", "Tools"),
            ("/matrix/", "Matrix"),
            ("/learn/", "Learn"),
            ("/brand/", "Brand"),
        ],
        SiteTarget::GhPages => &[
            ("/docs/", "Docs"),
            ("/specs/", "Specs"),
            ("/adr/", "ADRs"),
            ("/features/", "Features"),
            ("/research/", "Research"),
            ("/audit/", "Audit"),
        ],
    };
    let pill_text = if data.release_manifest.is_some() {
        format!("v{}", data.facts.version)
    } else if data.workspace_crate_count > 0 {
        format!(
            "v{} · {} Crates",
            data.facts.version, data.workspace_crate_count
        )
    } else {
        format!("v{} · Pre-GA", data.facts.version)
    };
    let pill_class = if data.release_manifest.is_some() {
        "status-pill status-pill--ok nav-pill-hide"
    } else {
        "status-pill status-pill--warn nav-pill-hide"
    };

    let mut nav_links = String::new();
    let mut mobile_links = String::new();
    for (path, label) in nav_items {
        let current = if route == *path || (path != &"/" && route.starts_with(path)) {
            " aria-current=\"page\""
        } else {
            ""
        };
        let url = html_escape(&resolver.href(path));
        nav_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
        mobile_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
    }
    mobile_links.push_str(
        "<a href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">Prangri (GUI)</a>\
<a href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">Shulni (.sn)</a>",
    );
    mobile_links.push_str(
        "<a href=\"https://github.com/SharbhDev/sharbh\" rel=\"noopener noreferrer\">GitHub Source</a>",
    );

    let csp_meta = if target == SiteTarget::GhPages {
        format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{GH_PAGES_CSP}\">\n")
    } else {
        String::new()
    };
    let home_css_link = if target == SiteTarget::Website && route == "/" {
        format!(
            "<link rel=\"stylesheet\" href=\"{}\">\n",
            html_escape(&resolver.asset("home.css"))
        )
    } else {
        String::new()
    };
    let studio_css_link = if route == "/brand/" {
        format!(
            "<link rel=\"stylesheet\" href=\"{}\">\n",
            html_escape(&resolver.asset("studio.css"))
        )
    } else {
        String::new()
    };
    let pitch_css_link = if target == SiteTarget::Website && route == "/investors/" {
        format!(
            "<link rel=\"stylesheet\" href=\"{}\">\n",
            html_escape(&resolver.asset("pitch.css"))
        )
    } else {
        String::new()
    };
    let arcade_game_id = match route {
        "/learn/play/cedar/" => Some(1u32),
        "/learn/play/undo/" => Some(2u32),
        "/learn/play/tokens/" => Some(3u32),
        "/learn/play/lattice/" => Some(4u32),
        "/learn/play/swarm/" => Some(5u32),
        "/learn/play/voice/" => Some(6u32),
        _ => None,
    };
    let (arcade_css_link, arcade_script_tag) = if target == SiteTarget::Website
        && let Some(game_id) = arcade_game_id
        && let Some(sri) = resolver.arcade_integrity.as_ref()
    {
        (
            format!(
                "<link rel=\"stylesheet\" href=\"{}\">\n",
                html_escape(&resolver.asset("arcade.css"))
            ),
            format!(
                "<script type=\"module\" src=\"{}\" integrity=\"{}\" crossorigin=\"anonymous\" data-game-id=\"{game_id}\" data-wasm-url=\"{}\" data-wasm-integrity=\"{}\"></script>\n",
                html_escape(&resolver.asset("arcade/boot.js")),
                html_escape(&sri.boot_js_sri),
                html_escape(&resolver.asset("arcade/srx_arcade.wasm")),
                html_escape(&sri.wasm_sri),
            ),
        )
    } else {
        (String::new(), String::new())
    };
    let footer_mode_note = if target == SiteTarget::Website
        && arcade_game_id.is_some()
        && resolver.arcade_integrity.is_some()
    {
        "WebGL2 WASM &middot; SHA-256 SRI"
    } else {
        "0 B JS &middot; 0 B WASM"
    };
    let page_title = if title == "Sharbh" {
        let fallback = "Run agents locally. Keep secrets contained.";
        let h = ctx
            .data
            .facts
            .narrative
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|n| n.positioning.headline.as_str())
            .unwrap_or(fallback);
        format!("Sharbh: {h}")
    } else {
        format!("{title} — Sharbh")
    };
    let short_sha: String = git_sha.chars().take(7).collect();
    let canonical = resolver.canonical(route);

    let theme_radios = "<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-light\">\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-auto\" checked>\
<input class=\"theme-radio\" type=\"radio\" name=\"srx-theme\" id=\"theme-obsidian\">\
<input class=\"theme-radio\" type=\"checkbox\" id=\"motion-pause\" aria-label=\"Pause motion\">\n";

    let footer_tools = match target {
        SiteTarget::Website => resolver.href("/tools/"),
        SiteTarget::GhPages => resolver.href("/audit/"),
    };
    let footer_matrix = match target {
        SiteTarget::Website => resolver.href("/matrix/"),
        SiteTarget::GhPages => resolver.href(&format!("{}/matrix/", p.features)),
    };
    let footer_roadmap = match target {
        SiteTarget::Website => resolver.href("/roadmap/"),
        SiteTarget::GhPages => resolver.href(&format!("{}/roadmap/", p.guides)),
    };
    let footer_learn = match target {
        SiteTarget::Website => resolver.href("/learn/"),
        SiteTarget::GhPages => resolver.href("/games/"),
    };
    let footer_brand = match target {
        SiteTarget::Website => resolver.href("/brand/"),
        SiteTarget::GhPages => resolver.href(&format!("{}/design-system/", p.guides)),
    };
    let footer_downloads = match target {
        SiteTarget::Website => resolver.href("/downloads/"),
        SiteTarget::GhPages => "https://github.com/SharbhDev/sharbh/releases".to_owned(),
    };
    let footer_benchmarks_li = match target {
        SiteTarget::Website => format!(
            "<li><a href=\"{}\">Benchmarks</a></li>",
            html_escape(&resolver.href("/benchmarks/"))
        ),
        SiteTarget::GhPages => String::new(),
    };
    let footer_labs_li = match target {
        SiteTarget::Website => format!(
            "<li><a href=\"{}\">Sharbh Labs (Act-2)</a></li>",
            html_escape(&resolver.href("/labs/"))
        ),
        SiteTarget::GhPages => String::new(),
    };
    let footer_investors_li = match target {
        SiteTarget::Website => format!(
            "<li><a href=\"{}\">Investors</a></li>",
            html_escape(&resolver.href("/investors/"))
        ),
        SiteTarget::GhPages => String::new(),
    };
    let footer_html = format!(
        "<footer class=\"site-footer\">\
<div class=\"footer-cols\">\
<div class=\"footer-col\"><h4>Platform</h4><ul>\
<li><a href=\"{}\">Overview</a></li>\
<li><a href=\"{}\">Docs Hub</a></li>\
<li><a href=\"{footer_tools}\">Tool Explorer</a></li>\
<li><a href=\"{footer_matrix}\">Cross-ADE Matrix</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Specifications</h4><ul>\
<li><a href=\"{}\">Crate Specs</a></li>\
<li><a href=\"{}\">Accepted ADRs</a></li>\
<li><a href=\"{}\">Feature Specs</a></li>\
<li><a href=\"{}\">Research Briefs</a></li>\
<li><a href=\"{}\">AGENTS.md</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Explore</h4><ul>\
<li><a href=\"{footer_learn}\">Learn &amp; Drills</a></li>\
<li><a href=\"{footer_roadmap}\">Release Roadmap</a></li>\
{footer_benchmarks_li}\
<li><a href=\"{footer_brand}\">Brand &amp; Tokens</a></li>\
<li><a href=\"{footer_downloads}\">Downloads</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Sharbh Trinity</h4><ul>\
{footer_labs_li}\
{footer_investors_li}\
<li><a href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">Prangri (GUI)</a></li>\
<li><a href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">Shulni (.sn)</a></li>\
<li><a href=\"https://github.com/SharbhDev/sharbh\" rel=\"noopener noreferrer\">GitHub Source</a></li>\
<li><a href=\"{}\">llms.txt</a></li>\
<li><a href=\"{}\">RSS Changelog</a></li>\
</ul></div>\
</div>\
<div class=\"footer-bottom\"><div class=\"footer-inner\">\
<span class=\"footer-brand-lockup\"><a class=\"footer-brand-lockup\" href=\"{}\">{}{}<span class=\"sr-only\">Sharbh</span></a><span>&middot; Apache-2.0 License &middot; NOTICE &middot; ASD-STE100 Issue 9</span></span>\
<span class=\"nowrap\">{footer_mode_note} &middot; Commit <code>{}</code></span>\
</div></div></footer>\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/docs/")),
        html_escape(&resolver.href(&format!("{}/", p.specs))),
        html_escape(&resolver.href(&format!("{}/", p.adr))),
        html_escape(&resolver.href(&format!("{}/", p.features))),
        html_escape(&resolver.href(&format!("{}/", p.research))),
        html_escape(&resolver.href(&format!("{}/agents/", p.guides))),
        html_escape(&resolver.href("/llms.txt")),
        html_escape(&resolver.href("/rss.xml")),
        html_escape(&resolver.href("/")),
        brand_mark_svg("brand-mark", 24),
        brand_wordmark_svg(),
        html_escape(&short_sha),
    );

    let mobile_nav = format!(
        "<nav id=\"mobile-nav\" class=\"mobile-nav\" popover=\"auto\" aria-label=\"Mobile\">\
<div class=\"pop-head\"><strong>Navigation</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"mobile-nav\" popovertargetaction=\"hide\">Esc</button></div>\
<div class=\"mobile-nav-list\">{mobile_links}</div>\
<div class=\"mobile-motion-row\"><label class=\"nav-btn motion-toggle\" for=\"motion-pause\"><span class=\"mp-ico-pause\">{}</span><span class=\"mp-ico-play\">{}</span><span>Pause motion</span></label></div>\
<div class=\"mobile-mode-row\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"theme-light\">{}<span>Light</span></label>\
<label class=\"mode-opt\" for=\"theme-auto\">{}<span>Auto</span></label>\
<label class=\"mode-opt\" for=\"theme-obsidian\">{}<span>Dark</span></label>\
</div>\
</nav>\n",
        icon("pause"),
        icon("play"),
        icon("sun"),
        icon("sun-moon"),
        icon("moon"),
    );

    let theme_meta = theme_color_meta(data);
    format!(
        "<!doctype html>\n\
<html lang=\"en\">\n\
<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
{theme_meta}{csp_meta}<title>{}</title>\n\
<meta name=\"description\" content=\"{}\">\n\
<link rel=\"canonical\" href=\"{}\">\n\
<meta property=\"og:title\" content=\"{}\">\n\
<meta property=\"og:description\" content=\"{}\">\n\
<meta property=\"og:url\" content=\"{}\">\n\
<meta property=\"og:type\" content=\"website\">\n\
<meta property=\"og:image\" content=\"{}\">\n\
<meta name=\"twitter:card\" content=\"summary_large_image\">\n\
<link rel=\"icon\" type=\"image/svg+xml\" href=\"{}\">\n\
<link rel=\"stylesheet\" href=\"{}\">\n\
{home_css_link}{studio_css_link}{pitch_css_link}{arcade_css_link}</head>\n\
<body class=\"{body_cls}\">\n\
<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n\
{theme_radios}\
<div class=\"page-backdrop\" aria-hidden=\"true\"></div>\n\
<header class=\"site-header\"><div class=\"header-inner\">\n\
<a class=\"brand-link\" href=\"{}\">{}{}<span class=\"sr-only\">Sharbh</span><span class=\"{pill_class}\">{}</span></a>\n\
<nav class=\"nav-primary\" aria-label=\"Primary\">{nav_links}</nav>\n\
<div class=\"nav-actions\">\n\
<label class=\"nav-icon-btn motion-toggle motion-toggle--hdr\" for=\"motion-pause\" title=\"Pause motion\"><span class=\"mp-ico-pause\">{}</span><span class=\"mp-ico-play\">{}</span><span class=\"mp-lbl mp-pause\">Pause motion</span><span class=\"mp-lbl mp-play\">Resume</span></label>\
<div class=\"mode-switch\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"theme-light\" title=\"Light mode (page preview)\">{}<span class=\"sr-only\">Light</span></label>\
<label class=\"mode-opt\" for=\"theme-auto\" title=\"Follow OS color mode\">{}<span class=\"sr-only\">Auto</span></label>\
<label class=\"mode-opt\" for=\"theme-obsidian\" title=\"Dark mode (page preview)\">{}<span class=\"sr-only\">Dark</span></label>\
</div>\n\
<a class=\"nav-icon-btn\" href=\"https://github.com/SharbhDev/sharbh\" rel=\"noopener noreferrer\" aria-label=\"GitHub Repository\">{}</a>\n\
<button type=\"button\" class=\"mobile-menu-btn\" popovertarget=\"mobile-nav\" aria-label=\"Open menu\">Menu</button>\n\
</div></div><div class=\"read-progress\" aria-hidden=\"true\"></div></header>\n\
{mobile_nav}\
{}\
{body_html}\
{}\
{footer_html}\
{arcade_script_tag}</body>\n\
</html>\n",
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(&format!(
            "{}{}",
            resolver.origin,
            resolver.asset("brand/og-sharbh-1200x630.jpg")
        )),
        html_escape(&resolver.asset("brand/mark.svg")),
        html_escape(&resolver.asset("site.css")),
        html_escape(&resolver.href("/")),
        brand_mark_svg("brand-mark", 24),
        brand_wordmark_svg(),
        html_escape(&pill_text),
        icon("pause"),
        icon("play"),
        icon("sun"),
        icon("sun-moon"),
        icon("moon"),
        icon("github"),
        if target == SiteTarget::Website && route == "/" {
            "<main id=\"content\" class=\"home\">\n"
        } else {
            "<main id=\"content\"><div class=\"container\">\n"
        },
        if target == SiteTarget::Website && route == "/" {
            "\n</main>\n"
        } else {
            "\n</div></main>\n"
        },
    )
}

fn render_workspace_verify_panel() -> &'static str {
    "<div class=\"term-cinema\">\
<span class=\"tc-line\"><span class=\"syn-fn\">$ cargo</span> xtask docs check &amp;&amp; <span class=\"syn-fn\">cargo</span> test -p srx-policy</span>\
<span class=\"tc-line tc-dim\"># Verbatim invariant from crates/srx-policy/policies/baseline.cedar</span>\
<span class=\"tc-line tc-info\">@id(&quot;inv-2-dark-factory-tier3&quot;)</span>\
<span class=\"tc-line tc-warn\">forbid (principal, action, resource) when {</span>\
<span class=\"tc-line tc-warn\">  context.axes.autonomyMode == &quot;DarkFactory&quot; &amp;&amp;</span>\
<span class=\"tc-line tc-warn\">  context.axes.sandboxTier == &quot;Tier3WorktreeOnly&quot; &amp;&amp;</span>\
<span class=\"tc-line tc-warn\">  !context.hasVerifiedTier3Override };</span>\
<span class=\"tc-line tc-ok\">[VERIFIED] Static excerpt from main — clone and run locally.</span>\
</div>\
<div class=\"term-controls\"><span>Static policy &amp; workspace verification excerpt (not a live benchmark)</span><a href=\"https://github.com/SharbhDev/sharbh/blob/main/crates/srx-policy/policies/baseline.cedar\" rel=\"noopener noreferrer\">baseline.cedar</a></div>"
}

fn doc_route(target: SiteTarget, base: &str, doc: &DocPage) -> String {
    if target == SiteTarget::Website {
        if doc.rel_path == "features/matrix.md" {
            return "/matrix/".to_owned();
        }
        if doc.rel_path == "design/roadmap.md" {
            return "/roadmap/".to_owned();
        }
    }
    format!("{base}/{}/", doc.slug)
}

fn render_doc_sidebar(
    target: SiteTarget,
    data: &SiteData,
    p: &DocPrefix,
    resolver: &UrlResolver,
    active_route: &str,
) -> String {
    let mut s = String::from("<aside class=\"doc-sidebar\" aria-label=\"Documentation\">\n");
    let groups: &[(&str, &str, &[DocPage])] = &[
        ("Core Guides", p.guides, &data.guide_docs),
        ("Crate Specs", p.specs, &data.specs_docs),
        ("ADRs", p.adr, &data.adr_docs),
        ("Features", p.features, &data.feature_docs),
        ("Research", p.research, &data.research_briefs),
    ];
    for (heading, base, docs) in groups {
        if docs.is_empty() {
            continue;
        }
        let open_attr = if active_route.starts_with(&format!("{base}/")) {
            " open"
        } else {
            ""
        };
        s.push_str(&format!(
            "<details class=\"nav-group\"{open_attr}><summary><span>{heading}</span><span>{}</span></summary>\n<ul class=\"doc-nav-list\">\n",
            docs.len()
        ));
        for d in *docs {
            let route = doc_route(target, base, d);
            let current = if route == active_route {
                " aria-current=\"page\""
            } else {
                ""
            };
            s.push_str(&format!(
                "<li><a href=\"{}\"{current}>{}</a></li>\n",
                resolver.href(&route),
                html_escape(&d.title)
            ));
        }
        s.push_str("</ul></details>\n");
    }
    s.push_str("</aside>\n");
    s
}

#[allow(clippy::too_many_arguments)]
fn emit_doc_section(
    ctx: &ShellCtx<'_>,
    data: &SiteData,
    p: &DocPrefix,
    route_map: &BTreeMap<String, String>,
    group_label: &str,
    section_base: &str,
    docs: &[DocPage],
    pages: &mut BTreeMap<String, String>,
) {
    let resolver = ctx.resolver;
    for (idx, doc) in docs.iter().enumerate() {
        if ctx.target == SiteTarget::Website
            && (doc.rel_path == "features/matrix.md" || doc.rel_path == "design/roadmap.md")
        {
            continue;
        }
        let route = format!("{section_base}/{}/", doc.slug);
        let rendered = render_markdown_doc_with_assets(
            &doc.body_md,
            &resolver.base_path,
            Some(&doc.source_dir),
            route_map,
            &resolver.asset_versions,
        );
        let sidebar = render_doc_sidebar(ctx.target, data, p, resolver, &route);
        let mut toc_html = String::new();
        if !rendered.toc.is_empty() {
            toc_html.push_str(
                "<aside class=\"doc-toc\" aria-label=\"On this page\">\n\
<div class=\"sidebar-group-title\">On This Page</div>\n<ul>\n",
            );
            for item in &rendered.toc {
                let cls = if item.level == 3 {
                    " class=\"toc-h3\""
                } else {
                    ""
                };
                toc_html.push_str(&format!(
                    "<li><a{cls} href=\"#{}\">{}</a></li>\n",
                    html_escape(&item.slug),
                    html_escape(&item.text)
                ));
            }
            toc_html.push_str("</ul>\n</aside>\n");
        }
        let mut pager =
            String::from("<nav class=\"doc-pager\" aria-label=\"Document pagination\">");
        if idx > 0 {
            let prev = &docs[idx - 1];
            pager.push_str(&format!(
                "<a href=\"{}\"><span class=\"doc-pager-dir\">Previous</span><strong>{}</strong></a>",
                resolver.href(&doc_route(ctx.target, section_base, prev)),
                html_escape(&prev.title)
            ));
        } else {
            pager.push_str("<span></span>");
        }
        if idx + 1 < docs.len() {
            let next = &docs[idx + 1];
            pager.push_str(&format!(
                "<a class=\"doc-pager-next\" href=\"{}\"><span class=\"doc-pager-dir\">Next</span><strong>{}</strong></a>",
                resolver.href(&doc_route(ctx.target, section_base, next)),
                html_escape(&next.title)
            ));
        } else {
            pager.push_str("<span></span>");
        }
        pager.push_str("</nav>\n");
        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / <a href=\"{}\">{group_label}</a> / {}</p>\n\
<div class=\"doc-layout\">\n{sidebar}\
<article class=\"doc-article\">\n\
<div class=\"doc-meta-bar\">\
<span class=\"status-pill status-pill--accent\">{group_label}</span>\
<span>{} min read</span>\
<span>Source: <a href=\"https://github.com/SharbhDev/sharbh/blob/main/{}\"><code>{}</code></a></span>\
</div>\n{}\n{pager}</article>\n{toc_html}</div>\n",
            resolver.href("/"),
            resolver.href("/docs/"),
            resolver.href(&format!("{section_base}/")),
            html_escape(&doc.title),
            rendered.read_minutes,
            html_escape(&doc.rel_path),
            html_escape(&doc.rel_path),
            rendered.html
        );
        pages.insert(
            route.clone(),
            page_shell(ctx, &route, &doc.title, &doc.summary, &body),
        );
    }
}

fn render_docs_hub(
    target: SiteTarget,
    data: &SiteData,
    p: &DocPrefix,
    resolver: &UrlResolver,
) -> String {
    let total_docs = data.guide_docs.len()
        + data.specs_docs.len()
        + data.adr_docs.len()
        + data.feature_docs.len()
        + data.research_briefs.len();
    let search_route = match target {
        SiteTarget::Website => "/docs/search/",
        SiteTarget::GhPages => "/search/",
    };
    let mut s = format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Docs</p>\n\
<div class=\"eyebrow\">{} FULL IN-SITE DOCUMENTATION &middot; {total_docs} RENDERED PAGES</div>\n\
<h1>Sharbh Documentation Hub</h1>\n\
<p class=\"lead\">Filter by role lens below. Every guide, crate spec, ADR, feature spec, and research brief renders in-site with syntax highlighting, compiled Mermaid SVGs, and TOC sidebars.</p>\n\
<div class=\"btn-row docs-search-cta\"><a class=\"btn btn-primary\" href=\"{}\">{} Search All Corpora</a></div>\n\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-all\" checked>\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-intern\">\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-dev\">\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-arch\">\
<input class=\"filter-input\" type=\"radio\" name=\"rl\" id=\"rl-pm\">\
<div class=\"filter-bar\">\
<label class=\"filter-pill\" for=\"rl-all\">All ({total_docs})</label>\
<label class=\"filter-pill\" for=\"rl-intern\">Intern</label>\
<label class=\"filter-pill\" for=\"rl-dev\">Developer</label>\
<label class=\"filter-pill\" for=\"rl-arch\">Architect</label>\
<label class=\"filter-pill\" for=\"rl-pm\">Product Manager</label>\
</div>\n<div class=\"grid grid-3 docs-lens-grid spotlight-grid\">\n",
        resolver.href("/"),
        icon("book-open"),
        resolver.href(search_route),
        icon("search")
    );
    let sections: &[(&str, &str, &str, &[DocPage])] = &[
        ("Guide", p.guides, "intern dev arch pm", &data.guide_docs),
        ("Spec", p.specs, "dev arch", &data.specs_docs),
        ("ADR", p.adr, "arch dev", &data.adr_docs),
        ("Feature", p.features, "dev pm intern", &data.feature_docs),
        ("Research", p.research, "arch pm", &data.research_briefs),
    ];
    for (badge, base, roles, docs) in sections {
        for d in *docs {
            let eyebrow = match (*badge, d.slug.as_str()) {
                ("Guide", "gtm") => "Guide &middot; GTM Strategy",
                ("Guide", "business") => "Guide &middot; Business Model",
                ("Guide", "platforms") => "Guide &middot; Dedicated Platforms",
                ("Guide", "marketplace") => "Guide &middot; Marketplace",
                ("Guide", "plugins") => "Guide &middot; Plugin Ecosystem",
                ("Guide", "blobs") => "Guide &middot; Verified Blobs",
                ("Guide", "inference") => "Guide &middot; Local Inference",
                ("Guide", "venture") => "Guide &middot; Venture Readiness",
                ("Guide", "sovereignty") => "Guide &middot; Sovereignty",
                ("Guide", "airgap") => "Guide &middot; Air-Gap Bundles",
                ("Guide", "proximity") => "Guide &middot; Proximity Mesh",
                ("Guide", "swarm") => "Guide &middot; Swarm Lifecycle",
                ("Guide", "settings") => "Guide &middot; Settings Matrix",
                ("Guide", "journeys") => "Guide &middot; Dev Journeys",
                ("Guide", "portal") => "Guide &middot; Web Platform",
                ("Guide", "arcade") => "Guide &middot; Developer Arcade",
                ("Guide", "icons") => "Guide &middot; Icon System",
                ("Guide", "workbench") => "Guide &middot; Desktop Workbench",
                ("Guide", "diligence") => "Guide &middot; Diligence Brief",
                ("Guide", "proof") => "Guide &middot; Containment Proof",
                ("Guide", "mesh") => "Guide &middot; Compute Mesh",
                ("Guide", "narrative") => "Guide &middot; Narrative Playbook",
                ("Guide", "pitch") => "Guide &middot; Pitch Deck",
                ("Guide", "sublime") => "Guide &middot; Sublime Parity",
                ("Guide", "morph") => "Guide &middot; Morphing UI",
                ("Guide", "voice") => "Guide &middot; Verbal Identity",
                _ => badge,
            };
            s.push_str(&format!(
                "<a class=\"card-link\" data-roles=\"{roles}\" href=\"{}\"><div><div class=\"eyebrow\">{eyebrow}</div><h3>{}</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">Read Doc {}</span></a>\n",
                resolver.href(&doc_route(target, base, d)),
                html_escape(&d.title),
                html_escape(&d.summary),
                icon("arrow-right")
            ));
        }
    }
    s.push_str("</div>\n");
    s
}

fn render_doc_index_table(
    target: SiteTarget,
    title: &str,
    lead: &str,
    docs: &[DocPage],
    base: &str,
    resolver: &UrlResolver,
) -> String {
    let mut s = format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / {}</p>\n\
<h1>{} ({})</h1>\n<p class=\"lead\">{}</p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Document</th><th>Summary</th><th>Source</th></tr></thead><tbody>\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        html_escape(title),
        html_escape(title),
        docs.len(),
        html_escape(lead)
    );
    for d in docs {
        s.push_str(&format!(
            "<tr><td><a href=\"{}\"><strong>{}</strong></a><br><code class=\"muted\">{}</code></td><td>{}</td><td class=\"nowrap\"><a href=\"https://github.com/SharbhDev/sharbh/blob/main/{}\">GitHub</a></td></tr>\n",
            resolver.href(&doc_route(target, base, d)),
            html_escape(&d.title),
            html_escape(&d.slug),
            html_escape(&d.summary),
            html_escape(&d.rel_path)
        ));
    }
    s.push_str("</tbody></table></div>\n");
    s
}

fn render_research_index(data: &SiteData, p: &DocPrefix, resolver: &UrlResolver) -> String {
    let bib_route = format!("{}/references.bib", p.research);
    let mut res_body = format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / Research</p>\n\
<h1>Verified Research Catalog ({} Papers, {} Domain Briefs)</h1>\n\
<p class=\"lead\">Read full domain briefs in-site below, download <a href=\"{}\"><code>references.bib</code></a>, or filter verified papers with pure CSS.</p>\n\
<div class=\"grid grid-3 spotlight-grid\">\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        data.catalog.papers.len(),
        data.research_briefs.len(),
        resolver.href(&bib_route)
    );
    for b in &data.research_briefs {
        res_body.push_str(&format!(
            "<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">DOMAIN BRIEF</div><h3>{}</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">Read Brief {}</span></a>\n",
            resolver.href(&format!("{}/{}/", p.research, b.slug)),
            html_escape(&b.title),
            html_escape(&b.summary),
            icon("arrow-right")
        ));
    }
    res_body.push_str("</div>\n<h2>Verified Paper Catalog</h2>\n<input class=\"filter-input\" type=\"radio\" name=\"d\" id=\"d-all\" checked>");
    for dom in &data.catalog.domains {
        res_body.push_str(&format!(
            "<input class=\"filter-input\" type=\"radio\" name=\"d\" id=\"d-{}\">",
            html_escape(&dom.slug)
        ));
    }
    res_body.push_str(
        "<div class=\"filter-bar\"><label class=\"filter-pill\" for=\"d-all\">All</label>",
    );
    for dom in &data.catalog.domains {
        res_body.push_str(&format!(
            "<label class=\"filter-pill\" for=\"d-{}\">{}</label>",
            html_escape(&dom.slug),
            html_escape(&dom.slug)
        ));
    }
    res_body.push_str("</div>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Title</th><th>Domain</th><th>Tier</th><th>Published</th><th>Link</th></tr></thead><tbody>\n");
    for paper in &data.catalog.papers {
        res_body.push_str(&format!(
            "<tr data-d=\"{}\"><td>{}</td><td><code>{}</code></td><td>{}</td><td class=\"nowrap\">{}</td><td><a href=\"{}\" rel=\"noopener noreferrer\">Source</a></td></tr>\n",
            html_escape(&paper.domain),
            html_escape(&paper.title),
            html_escape(&paper.domain),
            html_escape(paper.trust_tier.as_str()),
            html_escape(&paper.published),
            html_escape(&sanitize_external_url(&paper.abs_url))
        ));
    }
    res_body.push_str("</tbody></table></div>\n");
    res_body
}

fn build_references_bib(data: &SiteData) -> String {
    if data.catalog.papers.is_empty() {
        return String::new();
    }
    let mut bib = String::new();
    for paper in &data.catalog.papers {
        bib.push_str(&format!(
            "@misc{{{},\n  title = {{{}}},\n  year = {{{}}},\n  url = {{{}}}\n}}\n\n",
            paper.bibtex_key(),
            paper.title,
            paper.published.chars().take(4).collect::<String>(),
            paper.abs_url
        ));
    }
    bib
}

fn build_llms_txt(data: &SiteData, p: &DocPrefix, resolver: &UrlResolver) -> String {
    let tagline = data
        .facts
        .narrative
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .map(|n| n.positioning.tagline.as_str())
        .unwrap_or("Local-first pure-Rust runtime that isolates code agents with OS sandboxes, Cedar policies, scoped credential proxies, and instant /undo rollback.");
    let mut llms = format!(
        "# Sharbh\n\n> {tagline} Version: {}.\n\n## Normative Specs\n",
        data.facts.version
    );
    for d in &data.specs_docs {
        llms.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("{}/{}/", p.specs, d.slug))
        ));
    }
    llms.push_str("\n## ADRs\n");
    for d in &data.adr_docs {
        llms.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("{}/{}/", p.adr, d.slug))
        ));
    }
    llms.push_str("\n## Sharbh Trinity Websites\n- [Sharbh (sharbh.dev)](https://sharbh.dev/)\n- [Prangri (prangri.dev)](https://prangri.dev/)\n- [Shulni (shulni.dev)](https://shulni.dev/)\n");
    llms
}

fn build_llms_full_txt(data: &SiteData) -> String {
    let mut llms_full = format!(
        "# Sharbh Normative Corpus (v{})\n\n> Normative guides, crate specs, ADRs, feature specs, and persona handbooks. Excludes competitor dossiers.\n",
        data.facts.version
    );
    let groups: &[&[DocPage]] = &[
        &data.guide_docs,
        &data.specs_docs,
        &data.adr_docs,
        &data.feature_docs,
    ];
    for docs in groups {
        for d in *docs {
            if d.rel_path == "features/unified.md" {
                continue;
            }
            llms_full.push_str(&format!(
                "\n---\n\n<!-- source: {} -->\n{}\n",
                d.rel_path,
                strip_front_matter(&d.body_md).trim()
            ));
        }
    }
    for d in data.learn_handbooks.values() {
        llms_full.push_str(&format!(
            "\n---\n\n<!-- source: {} -->\n{}\n",
            d.rel_path,
            strip_front_matter(&d.body_md).trim()
        ));
    }
    llms_full
}

fn build_gh_pages(
    data: &SiteData,
    mode: BuildMode,
    resolver: &UrlResolver,
    git_sha: &str,
    pages: &mut BTreeMap<String, String>,
    static_files: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    let p = doc_prefix_for(SiteTarget::GhPages);
    let route_map = build_doc_route_map(data, SiteTarget::GhPages, mode, &p);
    let dossier_link_mode = if mode == BuildMode::Full {
        DossierLinkMode::LocalAudit
    } else {
        DossierLinkMode::GitHub
    };
    let ctx = ShellCtx {
        target: SiteTarget::GhPages,
        resolver,
        data,
        git_sha,
    };
    let mut insert = |route: &str, title: &str, desc: &str, body: &str| {
        pages.insert(route.to_owned(), page_shell(&ctx, route, title, desc, body));
    };

    let total_docs = data.guide_docs.len()
        + data.specs_docs.len()
        + data.adr_docs.len()
        + data.feature_docs.len()
        + data.research_briefs.len();
    let verdict_svg = render_verdict_bar_svg(
        data.facts.dossiers.supersede,
        data.facts.dossiers.foundation,
        data.facts.dossiers.interop,
        data.facts.dossiers.disqualified,
    );
    let heatmap_svg = render_subtrack_heatmap_svg(&data.tools, "/audit", &|r| resolver.href(r));
    let short_sha: String = git_sha.chars().take(7).collect();

    let home = format!(
        "<section class=\"hero-split\">\n\
<div>\n\
<div class=\"hero-pills\">\
<span class=\"status-pill\"><span class=\"beacon-dot\"></span>Telemetry Deck · v{} · <code>{}</code></span>\
</div>\n\
<h1 class=\"clip-title\"><span class=\"gradient-text\">Engineering &amp; Specification Deck</span></h1>\n\
<p class=\"lead\">Canonical Sharbh repository corpus: <strong>{total_docs} syntax-highlighted docs</strong>, {} verified papers, {}-tool clean-room audit, and <code>/llms.txt</code>.</p>\n\
<div class=\"btn-row\">\
<a class=\"btn btn-primary\" href=\"{}\">{} Browse {total_docs} Docs {}</a>\
<a class=\"btn\" href=\"{}\">{} Audit ({})</a>\
<a class=\"btn\" href=\"{}\"><code>/llms.txt</code></a>\
</div>\n\
</div>\n\
<div class=\"forge-beam\"><div class=\"ade-stage\">{}</div></div>\n\
</section>\n\
<section class=\"telemetry-rail\"><div class=\"rail-grid\">\
<div class=\"rail-cell\"><span class=\"rail-num\">{total_docs}</span><span class=\"rail-lbl\">Rendered Docs</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Tool Dossiers</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Verified Papers</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Crate Partition</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Specs + ADRs</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">0 B</span><span class=\"rail-lbl\">JS / WASM</span></div>\
</div></section>\n\
<section class=\"verdict-card reveal-item\">\n\
<div class=\"eyebrow\">{} CLEAN-ROOM VERDICT DISTRIBUTION</div>\n\
<h3>{} Analyzed Tools Across Four Verdict Tiers</h3>\n\
{verdict_svg}\n\
<div class=\"verdict-legend\">\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--sup\"></span><strong>{}</strong> Supersede</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--fnd\"></span><strong>{}</strong> Foundation</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--int\"></span><strong>{}</strong> Interop</a>\
<a class=\"legend-item\" href=\"{}\"><span class=\"legend-dot legend-dot--dis\"></span><strong>{}</strong> Disqualified</a>\
</div>\n\
<p class=\"muted gtm-home-note\"><strong>{}/{} tools</strong> audited across 6 strategic frameworks (SWOT, STRIDE, TCO, JTBD, FMEA, GTM). <a href=\"{}\">Master GTM Strategy {}</a></p>\n\
</section>\n\
<section class=\"verdict-card reveal-item\">\n\
<div class=\"eyebrow\">CLICKABLE 20-SUBTRACK HEATMAP</div>\n\
<h3>Click Any Track Row to Inspect Filtered Dossiers</h3>\n\
<div class=\"diagram-wrap\">{heatmap_svg}</div>\n\
</section>\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">SPECIFICATION INDEX</div><h2>Explore Every Section In-Site</h2></div><a class=\"btn\" href=\"{}\">Open Docs Hub {}</a></div>\n\
<div class=\"grid grid-3 spotlight-grid reveal-item\">\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip\">{}</div><h3>Core Guides ({})</h3><p>Architecture, concept brief, renderer, roadmap, and design system.</p></div><span class=\"card-foot\">Read Guides {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--info\">{}</div><h3>Crate Specs ({})</h3><p>Normative kernel, proto, PTY, sandbox, agent, and collab specs.</p></div><span class=\"card-foot\">Read Specs {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip\">{}</div><h3>Accepted ADRs ({})</h3><p>UI, CRDTs, search, VT, transport, sandbox, and microVMs.</p></div><span class=\"card-foot\">Read ADRs {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--ok\">{}</div><h3>Feature Specs ({})</h3><p>Terminal, editor, tokens, VCS, voice, and auth specs.</p></div><span class=\"card-foot\">Read Features {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--info\">{}</div><h3>Research ({} Papers)</h3><p>{} domain briefs plus pure-CSS filter and BibTeX export.</p></div><span class=\"card-foot\">Browse Research {}</span></a>\
<a class=\"card-link\" href=\"{}\"><div><div class=\"icon-chip icon-chip--danger\">{}</div><h3>Interactive Games (4)</h3><p>Cedar Gatekeeper, Token Golf, Trishula Lattice, and CAS /undo.</p></div><span class=\"card-foot\">Launch Arcade {}</span></a>\
</div>\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">SHARBH TRINITY ARTWORK</div><h2>Shulni, Sharbh, and Prangri</h2></div><a class=\"btn\" href=\"{}\">Iconography {}</a></div>\n\
<div class=\"cinema-frame\"><img class=\"cinema-img\" src=\"{}\" alt=\"Sharbh Trinity banner showing Shulni, Sharbh, and Prangri\" width=\"1280\" height=\"720\" loading=\"lazy\"></div>\n\
<div class=\"grid grid-3\">\
<div class=\"gallery-card\"><img class=\"gallery-img--wide\" src=\"{}\" alt=\"Sharbh flagship hero artwork\" width=\"1344\" height=\"756\" loading=\"lazy\"><div class=\"gallery-label\"><span>Sharbh (sr / srx)</span><a href=\"{}\">hero.jpg</a></div></div>\
<div class=\"gallery-card\"><img class=\"gallery-img--portrait\" src=\"{}\" alt=\"Sharbh dark-oil face card portrait\" width=\"864\" height=\"1152\" loading=\"lazy\"><div class=\"gallery-label\"><span>Face Card</span><a href=\"{}\">face.jpg</a></div></div>\
<div class=\"gallery-card\"><img class=\"gallery-img--square\" src=\"{}\" alt=\"Sharbh emblem crest\" width=\"1024\" height=\"1024\" loading=\"lazy\"><div class=\"gallery-label\"><span>Crest Emblem</span><a href=\"{}\">emblem.jpg</a></div></div>\
</div>\n",
        html_escape(&data.facts.version),
        html_escape(&short_sha),
        data.catalog.papers.len(),
        data.facts.dossiers.total,
        resolver.href("/docs/"),
        icon("book-open"),
        icon("arrow-right"),
        resolver.href("/audit/"),
        icon("search"),
        data.facts.dossiers.total,
        resolver.href("/llms.txt"),
        render_workspace_verify_panel(),
        data.facts.dossiers.total,
        data.catalog.papers.len(),
        data.facts.roadmap.total,
        data.specs_docs.len() + data.adr_docs.len(),
        icon("shield"),
        data.facts.dossiers.total,
        resolver.href("/audit/verdict/supersede/"),
        data.facts.dossiers.supersede,
        resolver.href("/audit/verdict/foundation/"),
        data.facts.dossiers.foundation,
        resolver.href("/audit/verdict/interop/"),
        data.facts.dossiers.interop,
        resolver.href("/audit/verdict/disqualified/"),
        data.facts.dossiers.disqualified,
        data.six_framework_tool_count,
        data.tools.len(),
        resolver.href("/guides/gtm/"),
        icon("arrow-right"),
        resolver.href("/docs/"),
        icon("arrow-right"),
        resolver.href("/guides/"),
        icon("compass"),
        data.guide_docs.len(),
        icon("arrow-right"),
        resolver.href("/specs/"),
        icon("cpu"),
        data.specs_docs.len(),
        icon("arrow-right"),
        resolver.href("/adr/"),
        icon("file-text"),
        data.adr_docs.len(),
        icon("arrow-right"),
        resolver.href("/features/"),
        icon("layers"),
        data.feature_docs.len(),
        icon("arrow-right"),
        resolver.href("/research/"),
        icon("sparkles"),
        data.catalog.papers.len(),
        data.research_briefs.len(),
        icon("arrow-right"),
        resolver.href("/games/"),
        icon("gamepad-2"),
        icon("arrow-right"),
        resolver.href("/guides/iconography/"),
        icon("arrow-right"),
        resolver.asset("brand/trinity-banner.jpg"),
        resolver.asset("brand/hero.jpg"),
        resolver.asset("brand/hero.jpg"),
        resolver.asset("brand/face.jpg"),
        resolver.asset("brand/face.jpg"),
        resolver.asset("brand/emblem.jpg"),
        resolver.asset("brand/emblem.jpg"),
    );
    insert(
        "/",
        "Engineering Docs",
        "Sharbh engineering telemetry deck, specs, ADRs, research, audit, and games.",
        &home,
    );
    insert(
        "/docs/",
        "Documentation Hub",
        "Full rendered Sharbh documentation hub.",
        &render_docs_hub(SiteTarget::GhPages, data, &p, resolver),
    );
    insert(
        "/guides/",
        "Core Guides",
        "Core architecture guides.",
        &render_doc_index_table(
            SiteTarget::GhPages,
            "Core Architecture Guides",
            "Essential overview, architecture, roadmap, brand system, and rules.",
            &data.guide_docs,
            p.guides,
            resolver,
        ),
    );
    insert(
        "/specs/",
        "Crate Specs",
        "Normative Rust crate specifications.",
        &render_doc_index_table(
            SiteTarget::GhPages,
            "Normative Crate Specifications",
            "Security invariants, kernel design, protocol contracts, and surfaces.",
            &data.specs_docs,
            p.specs,
            resolver,
        ),
    );
    insert(
        "/adr/",
        "ADRs",
        "Accepted Sharbh ADRs.",
        &render_doc_index_table(
            SiteTarget::GhPages,
            "Architecture Decision Records",
            "All accepted architectural decisions with rationale and trade-offs.",
            &data.adr_docs,
            p.adr,
            resolver,
        ),
    );
    insert(
        "/features/",
        "Feature Specs",
        "Sharbh feature specs.",
        &render_doc_index_table(
            SiteTarget::GhPages,
            "Feature Specifications",
            "Complete subsystem specs across terminal, editor, tokens, VCS, and voice.",
            &data.feature_docs,
            p.features,
            resolver,
        ),
    );

    insert(
        "/research/",
        "Research Catalog",
        "Verified academic paper catalog and full in-site domain briefs.",
        &render_research_index(data, &p, resolver),
    );
    static_files.insert(
        "research/references.bib".to_owned(),
        build_references_bib(data),
    );
    insert(
        "/search/",
        "Search Directory",
        "Zero-JavaScript cross-corpus directory across dossiers, ADRs, specs, guides, features, and verified papers.",
        &render_search_directory(SiteTarget::GhPages, data, &p, resolver, dossier_link_mode),
    );

    let audit_body = render_tool_explorer(
        data,
        resolver,
        "/audit",
        "/guides/gtm/",
        "Clean-Room Tool Audit",
        "All analyzed tools grouped by verdict tier and 20 canonical sub-tracks.",
        dossier_link_mode,
    );
    insert(
        "/audit/",
        "Clean-Room Audit",
        "Sharbh clean-room tool repository audit.",
        &audit_body,
    );

    let href_fn = |r: &str| resolver.href(r);
    let prefix = format!("<a href=\"{}\">Home</a> / ", resolver.href("/"));
    insert(
        "/games/",
        "Interactive Games",
        "Four pure-HTML/CSS Sharbh simulators.",
        &render_games_arcade(&data.scenarios, &href_fn, "/games", &prefix),
    );
    for sc in &data.scenarios {
        let html = render_drill(sc, &data.scenarios, &route_map, &href_fn, "/games", false);
        insert(
            &format!("/games/{}/", sc.game),
            &sc.title,
            &sc.subtitle,
            &html,
        );
    }

    let full_links = if mode == BuildMode::Full {
        format!(
            "<li><a href=\"{}\">llms-full.txt</a> — Full normative Markdown corpus (excludes competitor dossiers).</li>\n\
<li><a href=\"{}\">rss.xml</a> — Changelog RSS 2.0 feed.</li>\n",
            resolver.href("/llms-full.txt"),
            resolver.href("/rss.xml")
        )
    } else {
        String::new()
    };
    let ref_body = format!(
        "<h1>Repository Reference and Governance</h1>\n<ul>\n\
<li><a href=\"{}\">AGENTS.md (in-site)</a> — Workspace rules and ASD-STE100 standard.</li>\n\
<li><a href=\"{}\">Brand Design System (in-site)</a> — 7 polarity themes and CVD floors.</li>\n\
{full_links}\
<li><a href=\"https://github.com/SharbhDev/sharbh/blob/main/CONTRIBUTING.md\">CONTRIBUTING.md</a> — Signed commit policy.</li>\n\
<li><a href=\"https://github.com/SharbhDev/sharbh/blob/main/SECURITY.md\">SECURITY.md</a> — Disclosure policy.</li>\n\
</ul>\n",
        resolver.href("/guides/agents/"),
        resolver.href("/guides/design-system/")
    );
    insert(
        "/reference/",
        "Reference",
        "Governance and security reference.",
        &ref_body,
    );

    static_files.insert("llms.txt".to_owned(), build_llms_txt(data, &p, resolver));
    static_files.insert(
        "rss.xml".to_owned(),
        render_changelog_rss(&data.changelog_md, resolver, &data.facts.version),
    );

    let not_found = format!(
        "<h1>404 — Page Not Found</h1>\n<p>Return to <a href=\"{}\">Telemetry Home</a>, <a href=\"{}\">Docs Hub</a>, or <a href=\"{}\">Games</a>.</p>\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        resolver.href("/games/")
    );
    insert("/404.html", "Not Found", "Page not found.", &not_found);

    if mode == BuildMode::Full {
        static_files.insert("llms-full.txt".to_owned(), build_llms_full_txt(data));
    }

    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Guides",
        p.guides,
        &data.guide_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Specs",
        p.specs,
        &data.specs_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "ADRs",
        p.adr,
        &data.adr_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Features",
        p.features,
        &data.feature_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Research",
        p.research,
        &data.research_briefs,
        pages,
    );
    insert_facet_pages(
        data,
        SiteTarget::GhPages,
        resolver,
        git_sha,
        "/audit",
        dossier_link_mode,
        pages,
    );
    if mode == BuildMode::Full {
        emit_audit_dossiers(&ctx, data, &route_map, "/audit", "/guides/gtm/", pages)?;
    }
    Ok(())
}

fn build_website(
    data: &SiteData,
    mode: BuildMode,
    resolver: &UrlResolver,
    git_sha: &str,
    pages: &mut BTreeMap<String, String>,
    static_files: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    let p = doc_prefix_for(SiteTarget::Website);
    let route_map = build_doc_route_map(data, SiteTarget::Website, mode, &p);
    let dossier_link_mode = if mode == BuildMode::Full {
        DossierLinkMode::LocalTools
    } else {
        DossierLinkMode::GitHub
    };
    let ctx = ShellCtx {
        target: SiteTarget::Website,
        resolver,
        data,
        git_sha,
    };
    let mut insert = |route: &str, title: &str, desc: &str, body: &str| {
        pages.insert(route.to_owned(), page_shell(&ctx, route, title, desc, body));
    };

    let verdict_svg = render_verdict_bar_svg(
        data.facts.dossiers.supersede,
        data.facts.dossiers.foundation,
        data.facts.dossiers.interop,
        data.facts.dossiers.disqualified,
    );

    let stage_badge = if data.release_manifest.is_some() {
        format!(
            "<div class=\"hero-badge hero-badge--ok\"><span class=\"beacon-dot\"></span><span>SHARBH</span><span class=\"hero-sep\" aria-hidden=\"true\">&middot;</span><span>v{}</span><span class=\"hero-sep\" aria-hidden=\"true\">&middot;</span><span>Signed Release Active</span></div>",
            html_escape(&data.facts.version)
        )
    } else {
        format!(
            "<div class=\"hero-badge\"><span class=\"beacon-dot\"></span><span>SHARBH</span><span class=\"hero-sep\" aria-hidden=\"true\">&middot;</span><span>PURE-RUST ADE</span><span class=\"hero-sep\" aria-hidden=\"true\">&middot;</span><span>v{} Pre-GA</span></div>",
            html_escape(&data.facts.version)
        )
    };

    let roadmap_href = resolver.href("/roadmap/");
    let matrix_href = resolver.href("/matrix/");
    let surfaces_href = resolver.href("/surfaces/");
    let tools_href = resolver.href("/tools/");
    let gtm_href = resolver.href("/docs/guides/gtm/");
    let learn_play_href = resolver.href("/learn/play/");
    let specs_href = resolver.href(&format!("{}/", p.specs));
    let collab_spec_href = resolver.href(&format!("{}/collab/", p.specs));
    let kernel_spec_href = resolver.href(&format!("{}/kernel/", p.specs));
    let sandbox_spec_href = resolver.href(&format!("{}/sandbox/", p.specs));
    let verify_spec_href = resolver.href(&format!("{}/verify/", p.specs));
    let adr_arcade_href = resolver.href(&format!("{}/0013-arcade/", p.adr));
    let faq_html = render_faq_section(
        data.workspace_crate_count,
        data.specs_docs.len(),
        data.facts.dossiers.total,
        &roadmap_href,
        &matrix_href,
        &surfaces_href,
    );
    let pg_html = render_home_micro_playground(&|r| resolver.href(r));
    let seal_svg = |icon_name: &str| -> String {
        format!(
            "<svg class=\"seal-svg\" viewBox=\"0 0 88 88\" width=\"88\" height=\"88\" aria-hidden=\"true\">\
<circle class=\"seal-ring\" cx=\"44\" cy=\"44\" r=\"40\"/>\
<circle class=\"seal-dash\" cx=\"44\" cy=\"44\" r=\"33\" pathLength=\"208\"/>\
<g transform=\"translate(32 32)\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</g>\
</svg>",
            icon_paths(icon_name)
        )
    };
    let pol_icon = |icon_name: &str| -> String {
        format!(
            "<svg class=\"pf-pol-ico\" viewBox=\"0 0 24 24\" width=\"16\" height=\"16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">{}</svg>",
            icon_paths(icon_name)
        )
    };
    let default_narrative = srx_docgen::narrative::NarrativeLedger::default();
    let nar = data
        .facts
        .narrative
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .unwrap_or(&default_narrative);

    let home = format!(
        "<section id=\"hero\" class=\"sec sec--grid hero-v4\" aria-labelledby=\"hero-heading\">\n\
<div class=\"silk--hero\" aria-hidden=\"true\"></div>\
<div class=\"wrap\">\
<div class=\"hero-grid\">\
<div>{stage_badge}<h1 id=\"hero-heading\" class=\"hero-h1 t-hero\">Run agents locally.<br><span class=\"h1-quiet\">Keep secrets contained.</span></h1></div>\
<div class=\"hero-side\">\
<p class=\"hero-lead\">One local Rust daemon isolates each agent, checks each tool call, and verifies each patch before merge.</p>\
<div class=\"btn-row\">\
<a class=\"btn btn-primary\" href=\"{}\">Inspect architecture</a>\
<a class=\"btn btn-secondary\" href=\"{learn_play_href}\">Try interactive drills</a>\
</div>\
<p class=\"hero-proof\">{} crates &middot; 6 native surfaces &middot; {} specs &middot; {} tool audits &middot; {} papers &middot; 0 B JS &middot; Apache-2.0</p>\
</div>\
</div>\
<div class=\"stage hstage\">\
<ul class=\"hstage-col\" aria-label=\"Client surfaces\">\
<li class=\"hstage-item\"><strong>CLI &middot; TUI</strong><span>Local UDS</span></li>\
<li class=\"hstage-item\"><strong>Desktop GUI</strong><span>Native SHM</span></li>\
<li class=\"hstage-item\"><strong>Web &middot; Mobile</strong><span>Zero Trust</span></li>\
<li class=\"hstage-item\"><strong>TV Kiosk</strong><span>Read-only LAN</span></li>\
</ul>\
<div class=\"hstage-gutter\" aria-hidden=\"true\">{}</div>\
<div class=\"hstage-center\">{}\
<ol class=\"hstage-planes\" aria-label=\"Runtime planes\">\
<li><b>P4</b> Surfaces</li><li><b>P3</b> Cedar gate</li>\
<li><b>P2</b> Worktrees</li><li><b>P1</b> CAS store</li>\
</ol></div>\
<div class=\"hstage-gutter\" aria-hidden=\"true\">{}</div>\
<ul class=\"hstage-col\" aria-label=\"Runtime outcomes\">\
<li class=\"hstage-item\"><strong>Isolated lane</strong><span class=\"chip chip--ok\">ALLOWED</span></li>\
<li class=\"hstage-item\"><strong>Verified patch</strong><span class=\"chip chip--info\">HOLDOUT</span></li>\
<li class=\"hstage-item\"><strong>Blocked egress</strong><span class=\"chip chip--danger\">DENIED</span></li>\
<li class=\"hstage-item\"><strong>Atomic /undo</strong><span class=\"chip\">SHA-256</span></li>\
</ul>\
</div>\
<div class=\"proto-rail\">\
<div><span class=\"sec-mark\">Specifications</span><h2>Protocol foundations</h2></div>\
<dl class=\"proto-dl\">\
<div class=\"proto-cell\"><dt>MCP Apps</dt><dd>Tool protocol</dd></div>\
<div class=\"proto-cell\"><dt>ACP</dt><dd>Built wire &middot; v2 draft</dd></div>\
<div class=\"proto-cell\"><dt>iroh</dt><dd>Planned</dd></div>\
<div class=\"proto-cell\"><dt>LSP</dt><dd>Language server</dd></div>\
<div class=\"proto-cell\"><dt>SCIP</dt><dd>Code index</dd></div>\
<div class=\"proto-cell\"><dt>WASI 0.3</dt><dd>Plugin host</dd></div>\
</dl>\
</div>\
</div></section>\n\
<section id=\"platform\" class=\"sec sec--band schematic-section-deferred\" aria-labelledby=\"pf-heading\">\n\
<div class=\"silk--platform\" aria-hidden=\"true\"></div>\
<div class=\"wrap\">\
<div class=\"sec-head\">\
<div><span class=\"sec-mark\">Illustration &middot; v0.1.0 design target</span><h2 id=\"pf-heading\">Parallel agent speed with deterministic limits.</h2>\
<p>Three runtime mechanisms coordinate parallel worktrees, fail-closed policy checks, and blind holdout verification on one machine.</p></div>\
</div>\
<div class=\"pf-row\">\
<div class=\"pf-copy\">\
<span class=\"chip\">Plane 2 &middot; Worktree kernel</span>\
<h3>Fenced leases and port slots</h3>\
<p>Each worker holds an isolated Git worktree and dedicated port range. Symbol conflicts pause at a visible fence before merge.</p>\
<div class=\"pf-links\"><a href=\"{collab_spec_href}\">Read collab spec</a><a href=\"{kernel_spec_href}\">Read kernel spec</a></div>\
</div>\
<div class=\"stage\" aria-label=\"Worktree lane illustration\">\
<div class=\"pf-stage-head\"><span>srx-kernel &middot; CoW lanes</span><span>3 worktrees</span></div>\
<ul class=\"pf-lanes\">\
<li class=\"pf-lane\"><div class=\"pf-lane-top\"><span>wt-01 &middot; auth.rs</span><span class=\"chip chip--ok\">DONE</span></div><div class=\"pf-bar\"><div class=\"pf-fill pf-fill--ok\"></div></div></li>\
<li class=\"pf-lane\"><div class=\"pf-lane-top\"><span>wt-02 &middot; router.rs</span><span class=\"chip chip--info\">ACTIVE</span></div><div class=\"pf-bar\"><div class=\"pf-fill pf-fill--run\"></div></div></li>\
<li class=\"pf-lane\"><div class=\"pf-lane-top\"><span>wt-03 &middot; schema.rs</span><span class=\"chip chip--warn\">FENCED</span></div><div class=\"pf-bar\"><div class=\"pf-fill pf-fill--fence\"></div></div></li>\
</ul></div>\
</div>\
<hr class=\"hair\">\
<div class=\"pf-row pf-row--flip\">\
<div class=\"pf-copy\">\
<span class=\"chip\">Plane 3 &middot; Policy and holdouts</span>\
<h3>Fail-closed tool policy and holdouts</h3>\
<p>Cedar forbid rules inspect every tool call and network request before spawn. Hidden holdout suites verify diffs before release.</p>\
<div class=\"pf-links\"><a href=\"{sandbox_spec_href}\">Read sandbox spec</a><a href=\"{verify_spec_href}\">Read verify spec</a></div>\
</div>\
<div class=\"stage\" aria-label=\"Policy inspection illustration\">\
<div class=\"pf-stage-head\"><span>srx-policy &middot; baseline.cedar</span><span>Fail-closed</span></div>\
<div class=\"pf-pol-wrap\">\
<ul class=\"pf-pol\">\
<li class=\"pf-pol-row\">{}<span>read_file src/lib.rs</span><span class=\"chip chip--ok\">ALLOW</span></li>\
<li class=\"pf-pol-row\">{}<span>cargo test -p srx-policy</span><span class=\"chip chip--ok\">ALLOW</span></li>\
<li class=\"pf-pol-row\">{}<span>https://api.provider</span><span class=\"chip chip--ok\">ALLOW</span></li>\
<li class=\"pf-pol-row pf-pol-row--deny\">{}<span>169.254.169.254</span><span class=\"chip chip--danger\">DENY &middot; IMDS</span></li>\
</ul>\
<div class=\"pf-scan\" aria-hidden=\"true\"></div>\
</div></div>\
</div>\
</div></section>\n\
<section id=\"how-it-works\" class=\"sec sec--grid schematic-section-deferred\" aria-labelledby=\"how-h2\">\n\
<div class=\"wrap\">\
<div class=\"sec-head\"><div><span class=\"sec-mark\">Workflow &middot; 4 stages</span><h2 id=\"how-h2\">How Sharbh works</h2><p>One local Rust daemon moves each task through four stages, from dispatch to verified merge or atomic undo.</p></div></div>\
<ol class=\"hw-grid\">\
<li class=\"hw-cell\">{}<span class=\"hw-num\">01</span><h3>Dispatch</h3><p>Assign a fenced worker lease from any native client.</p><code class=\"hw-cmd\">srx work</code></li>\
<li class=\"hw-cell\">{}<span class=\"hw-num\">02</span><h3>Isolate</h3><p>Edit inside a separate Git worktree and OS sandbox.</p><code class=\"hw-cmd\">srx worktree</code></li>\
<li class=\"hw-cell\">{}<span class=\"hw-num\">03</span><h3>Gate and verify</h3><p>Deny unsafe calls and pass hidden holdout checks.</p><code class=\"hw-cmd\">srx gate</code></li>\
<li class=\"hw-cell\">{}<span class=\"hw-num\">04</span><h3>Land or undo</h3><p>Approve clean patches or restore a clean CAS snapshot.</p><code class=\"hw-cmd\">/undo</code></li>\
</ol>\
</div></section>\n\
<section id=\"compare\" class=\"sec sec--band cmp-sec schematic-section-deferred\" aria-labelledby=\"cmp-heading\">\n\
<div class=\"wrap\">\
<input class=\"pg-radio\" type=\"radio\" name=\"cmp-mode\" autocomplete=\"off\" id=\"cmp-with\" checked>\
<input class=\"pg-radio\" type=\"radio\" name=\"cmp-mode\" autocomplete=\"off\" id=\"cmp-without\">\
<div class=\"sec-head\"><div><span class=\"sec-mark\">Trade-offs</span><h2 id=\"cmp-heading\">With Sharbh versus unmanaged wrappers</h2></div></div>\
<div class=\"cmp-controls\">\
<div class=\"seg\" role=\"group\" aria-label=\"Runtime mode\">\
<label class=\"cmp-opt\" for=\"cmp-with\">With Sharbh</label>\
<label class=\"cmp-opt\" for=\"cmp-without\">Without Sharbh</label>\
</div>\
<span class=\"seal cmp-scope-a\">Planned v0.1.0 target</span>\
<span class=\"seal cmp-scope-b\">Industry baseline</span>\
</div>\
<div class=\"stage cmp-stage\"><div class=\"cmp-stack\">\
<div class=\"cmp-pane cmp-pane--with\">{}<ol class=\"cmp-grid\">\
<li class=\"cmp-card\"><span class=\"cmp-dim\">01 Memory</span><span class=\"cmp-val\">BOUNDED</span><span class=\"cmp-note\">&lt;50 MiB daemon target.</span></li>\
<li class=\"cmp-card\"><span class=\"cmp-dim\">02 Keys</span><span class=\"cmp-val\">OUTSIDE AGENT</span><span class=\"cmp-note\">Host secrets never enter env.</span></li>\
<li class=\"cmp-card\"><span class=\"cmp-dim\">03 Network</span><span class=\"cmp-val\">DEFAULT DENY</span><span class=\"cmp-note\">Cedar proxy checks egress.</span></li>\
<li class=\"cmp-card\"><span class=\"cmp-dim\">04 Diffs</span><span class=\"cmp-val\">BLIND HOLDOUT</span><span class=\"cmp-note\">Hidden suite gates merge.</span></li>\
<li class=\"cmp-card\"><span class=\"cmp-dim\">05 Recovery</span><span class=\"cmp-val\">CAS /undo</span><span class=\"cmp-note\">SHA-256 snapshot restore.</span></li>\
</ol></div>\
<div class=\"cmp-pane cmp-pane--without\">{}<ol class=\"cmp-grid\">\
<li class=\"cmp-card\"><span class=\"cmp-dim\">01 Memory</span><span class=\"cmp-val\">HEAVY</span><span class=\"cmp-note\">Multi-process Node and Chromium.</span></li>\
<li class=\"cmp-card\"><span class=\"cmp-dim\">02 Keys</span><span class=\"cmp-val\">IN ENV</span><span class=\"cmp-note\">Inherited shell credentials.</span></li>\
<li class=\"cmp-card\"><span class=\"cmp-dim\">03 Network</span><span class=\"cmp-val\">OPEN EGRESS</span><span class=\"cmp-note\">Unfiltered outbound HTTP.</span></li>\
<li class=\"cmp-card\"><span class=\"cmp-dim\">04 Diffs</span><span class=\"cmp-val\">SELF-REPORTED</span><span class=\"cmp-note\">Agent writes its own test.</span></li>\
<li class=\"cmp-card\"><span class=\"cmp-dim\">05 Recovery</span><span class=\"cmp-val\">MANUAL REVERT</span><span class=\"cmp-note\">Dirty tree after partial run.</span></li>\
</ol></div>\
</div></div>\
</div></section>\n\
<section id=\"architecture\" class=\"sec sec--grid arch-sec schematic-section-deferred\" aria-labelledby=\"arch-heading\">\n\
<div class=\"wrap\">\
<div class=\"sec-head\"><div><span class=\"sec-mark\">Architecture &middot; 4 planes</span><h2 id=\"arch-heading\">Local runtime layers and assurance rail</h2></div><a class=\"btn btn-secondary\" href=\"{surfaces_href}\">Inspect six surfaces</a></div>\
<div class=\"arch-frame\">\
<input class=\"pg-radio\" type=\"radio\" name=\"arch-mode\" autocomplete=\"off\" id=\"arch-all\" checked>\
<input class=\"pg-radio\" type=\"radio\" name=\"arch-mode\" autocomplete=\"off\" id=\"arch-allow\">\
<input class=\"pg-radio\" type=\"radio\" name=\"arch-mode\" autocomplete=\"off\" id=\"arch-block\">\
<input class=\"pg-radio\" type=\"radio\" name=\"arch-mode\" autocomplete=\"off\" id=\"arch-undo\">\
<div class=\"arch-top\">\
<p class=\"arch-frame-lbl\">SRXD LOCAL RUNTIME &middot; SYMMETRIC IPC</p>\
<div class=\"seg arch-ctrl\" role=\"group\" aria-label=\"Runtime flow trace\">\
<label class=\"cmp-opt\" for=\"arch-all\">All layers</label>\
<label class=\"cmp-opt\" for=\"arch-allow\">Allow an edit</label>\
<label class=\"cmp-opt\" for=\"arch-block\">Block a command</label>\
<label class=\"cmp-opt\" for=\"arch-undo\">Undo a change</label>\
</div></div>\
<div class=\"arch-caps\">\
<p class=\"arch-cap arch-cap--all\">Planned &middot; v0.1.0: Four runtime planes connect over symmetric IPC beside verify, compress, and audit rails.</p>\
<p class=\"arch-cap arch-cap--allow\">Planned &middot; v0.1.0: An allowed edit passes Plane 3 policy, updates Plane 1 storage, runs srx-oracle checks, and appends to srx-audit.db.</p>\
<p class=\"arch-cap arch-cap--block\">Planned &middot; v0.1.0: Plane 3 policy halts a denied command above Planes 2 and 1 and flushes a record to srx-audit.db.</p>\
<p class=\"arch-cap arch-cap--undo\">Planned &middot; v0.1.0: Plane 1 CAS restores prior state upward while srx-audit.db appends a new forward record without PreCompressSnapshot.</p>\
</div>\
<ol class=\"arch-rows\">\
<li class=\"arch-row\">\
<div class=\"arch-plane arch-plane--top arch-p4\"><p class=\"arch-plane-lbl\">Plane 4 &middot; Six native surfaces</p>\
<div class=\"arch-surfs\">\
<div class=\"arch-surf\"><strong>CLI</strong><span>v0.1.0</span></div>\
<div class=\"arch-surf\"><strong>TUI</strong><span>v0.1.0</span></div>\
<div class=\"arch-surf\"><strong>Desktop GUI</strong><span>v0.1.0</span></div>\
<div class=\"arch-surf\"><strong>Web</strong><span>v0.3.0 staged</span></div>\
<div class=\"arch-surf\"><strong>Mobile / Tablet</strong><span>v0.3.0</span></div>\
<div class=\"arch-surf\"><strong>TV Kiosk</strong><span>v0.3.0 read-only</span></div>\
</div>{}</div>\
<div class=\"arch-conn\" aria-hidden=\"true\">{}{}</div>\
<div class=\"arch-rail arch-a-verify\"><strong>Assurance &middot; Verify</strong><span><code>srx-oracle</code> blind holdouts</span></div>\
</li>\
<li class=\"arch-row\">\
<div class=\"arch-plane arch-p3\"><p class=\"arch-plane-lbl\">Plane 3 &middot; Policy and sandbox</p>\
<div class=\"arch-crates\"><span class=\"chip\">srx-policy</span><span class=\"chip\">srx-sandbox</span><span class=\"chip chip--ok\">Cedar + OS sandbox</span></div>{}</div>\
<div class=\"arch-conn\" aria-hidden=\"true\">{}{}</div>\
<div class=\"arch-rail arch-a-compress\"><strong>Assurance &middot; Compress</strong><span><code>srx-agent</code> PreCompressSnapshot</span></div>\
</li>\
<li class=\"arch-row\">\
<div class=\"arch-plane arch-p2\"><p class=\"arch-plane-lbl\">Plane 2 &middot; Wire protocol and relay</p>\
<div class=\"arch-crates\"><span class=\"chip\">srx-proto</span><span class=\"chip\">srx-relay</span><span class=\"chip chip--info\">iroh Planned</span></div>{}</div>\
<div class=\"arch-conn\" aria-hidden=\"true\">{}{}</div>\
<div class=\"arch-rail arch-a-audit\"><strong>Assurance &middot; Audit</strong><span><code>srx-store</code> srx-audit.db SHA-256 hash-chained</span></div>\
</li>\
<li class=\"arch-row\">\
<div class=\"arch-plane arch-p1\"><p class=\"arch-plane-lbl\">Plane 1 &middot; Storage and worktrees</p>\
<div class=\"arch-crates\"><span class=\"chip\">srx-vcs</span><span class=\"chip\">srx-kernel</span><span class=\"chip\">srx-store</span><span class=\"chip\">SHA-256 CAS /undo v0.1.0</span></div>{}</div>\
<div class=\"arch-conn\" aria-hidden=\"true\">{}{}</div>\
<div class=\"arch-rail arch-a-local\"><strong>Local State</strong><span>Zero cloud keys on disk</span></div>\
</li>\
</ol>\
<p class=\"arch-ipc-rule\">Symmetric IPC: every client connects over typed local UDS, named pipe, or zero-trust relay frames.</p>\
</div>\
</div></section>\n\
<section id=\"budgets\" class=\"sec sec--band schematic-section-deferred\" aria-labelledby=\"bgt-heading\">\n\
<div class=\"wrap\">\
<div class=\"sec-head\"><div><span class=\"sec-mark\">Engineering targets</span><h2 id=\"bgt-heading\">Memory and prompt budgets</h2>\
<p>v0.1.0 CI exit budgets. Pre-binary targets, not measurements.</p></div><a class=\"btn btn-secondary\" href=\"{roadmap_href}\">Release roadmap</a></div>\
<dl class=\"hair ticks bud-grid\">\
<div class=\"bud-item\"><dt>srx-pty idle RAM</dt><dd>&lt;15<span class=\"bgt-unit\">MiB</span></dd></div>\
<div class=\"bud-item\"><dt>srxd daemon RAM</dt><dd>&lt;50<span class=\"bgt-unit\">MiB</span></dd></div>\
<div class=\"bud-item\"><dt>srx-ui desktop PSS</dt><dd>&lt;=180<span class=\"bgt-unit\">MiB</span></dd></div>\
<div class=\"bud-item\"><dt>Base prompt overhead</dt><dd>&lt;1K<span class=\"bgt-unit\">tokens</span></dd></div>\
</dl>\
<div class=\"stage bud-stage\">\
<div class=\"bar-list\">\
<div class=\"bar-row\"><span>srx-pty idle</span><div class=\"bar-track\"><div class=\"bar-fill bar-w-2\"></div></div><span class=\"bar-num\">&lt;15 MiB</span></div>\
<div class=\"bar-row\"><span>srxd daemon</span><div class=\"bar-track\"><div class=\"bar-fill bar-w-7\"></div></div><span class=\"bar-num\">&lt;50 MiB</span></div>\
<div class=\"bar-row\"><span>srx-ui desktop</span><div class=\"bar-track\"><div class=\"bar-fill bar-w-24\"></div></div><span class=\"bar-num\">&lt;=180 MiB</span></div>\
<div class=\"bar-row\"><span>Baseline scale</span><div class=\"bar-track\"><div class=\"bar-fill bar-fill--base bar-w-100\"></div></div><span class=\"bar-num\">741 MiB ref</span></div>\
</div>\
<p class=\"bar-note muted\">True linear scale against a 741 MiB multi-process IDE reference.</p>\
</div>\
{}\
</div></section>\n\
<section id=\"audit\" class=\"sec sec--grid schematic-section-deferred\" aria-labelledby=\"audit-heading\">\n\
<div class=\"wrap\">\
<div class=\"sec-head\"><div><span class=\"sec-mark\">Clean-room audit</span><h2 id=\"audit-heading\">Every tool assigned one verdict tier</h2></div><a class=\"btn btn-secondary\" href=\"{tools_href}\">Browse all {} tools</a></div>\
{verdict_svg}\
<div class=\"audit-tiers\">\
<a class=\"audit-tier\" href=\"{}\"><span>Supersede</span><strong>{}</strong></a>\
<a class=\"audit-tier\" href=\"{}\"><span>Foundation</span><strong>{}</strong></a>\
<a class=\"audit-tier\" href=\"{}\"><span>Interop</span><strong>{}</strong></a>\
<a class=\"audit-tier\" href=\"{}\"><span>Disqualified</span><strong>{}</strong></a>\
</div>\
<p class=\"proof-disclaimer\"><a href=\"{gtm_href}\">Go-to-Market Strategy</a> &mdash; {}/{} tools include six analytical frameworks.</p>\
<div class=\"audit-cards\">\
<article class=\"audit-card\">{}<div class=\"audit-card-body\"><span class=\"audit-card-num\">{}</span><h3>Workspace crates</h3><p>Pure-Rust core, policy, sandbox, protocol, and tooling crates in Cargo.toml.</p></div></article>\
<article class=\"audit-card\">{}<div class=\"audit-card-body\"><span class=\"audit-card-num\">{}</span><h3>Tool dossiers</h3><p>Clean-room architecture audits with explicit license and runtime verdicts.</p></div></article>\
<article class=\"audit-card\">{}<div class=\"audit-card-body\"><span class=\"audit-card-num\">{}</span><h3>Specifications</h3><p>Normative crate contracts plus the <code>specs/sn.md</code> active pointer.</p></div></article>\
</div>\
</div></section>\n\
<section id=\"live-playground\" class=\"sec sec--band schematic-section-deferred\" aria-labelledby=\"pg-heading\">\n\
<div class=\"wrap\">\
<div class=\"sec-head\"><div><span class=\"sec-mark\">Interactive preview &middot; 0 B JS</span><h2 id=\"pg-heading\">Test policy, budget, and recovery rules</h2></div><a class=\"btn btn-secondary\" href=\"{learn_play_href}\">Open all drills</a></div>\
{pg_html}\
</div></section>\n\
<section id=\"proof\" class=\"sec sec--grid schematic-section-deferred\" aria-labelledby=\"proof-heading\">\n\
<div class=\"wrap\">\
<div class=\"sec-head\"><div><span class=\"sec-mark\">Verification &middot; Version {}</span><h2 id=\"proof-heading\">Built with evidence you can inspect</h2></div><a class=\"btn btn-secondary\" href=\"{roadmap_href}\">Release roadmap {}</a></div>\
<ul class=\"seal-grid\">\
<li><a class=\"seal-tile\" href=\"https://github.com/SharbhDev/sharbh/blob/main/LICENSE\" rel=\"noopener noreferrer\">{}<span class=\"seal-label\">Apache-2.0 Licensed</span></a></li>\
<li><a class=\"seal-tile\" href=\"{adr_arcade_href}\">{}<span class=\"seal-label\">0 B Homepage JavaScript</span></a></li>\
<li><a class=\"seal-tile\" href=\"https://github.com/SharbhDev/sharbh/blob/main/crates/srx-policy/policies/baseline.cedar\" rel=\"noopener noreferrer\">{}<span class=\"seal-label\">Cedar Forbid Rules</span></a></li>\
<li><a class=\"seal-tile\" href=\"{sandbox_spec_href}\">{}<span class=\"seal-label\">OS Sandbox Adapters</span></a></li>\
<li><a class=\"seal-tile\" href=\"{tools_href}\">{}<span class=\"seal-label\">Clean-Room Tool Audit</span></a></li>\
</ul>\
<p class=\"proof-disclaimer\">Engineering properties verified in repository, not third-party certifications.</p>\
<ul class=\"guar-grid\">\
<li><h3>Keys stay outside agents</h3><p>Host SSH keys and API tokens never enter child worker environments.</p></li>\
<li><h3>No Electron or Node runtime</h3><p>Pure-Rust daemon and native clients keep idle memory bounded.</p></li>\
<li><h3>Clean-room Apache-2.0 core</h3><p>Maintainer commits are SSH-signed today. Signed binaries ship at v0.1.0.</p></li>\
</ul>\
<h3 class=\"proof-subhead\">Built today versus planned v0.1.0</h3>\
<ul class=\"proof-ledger hair\">\
<li class=\"proof-row\"><span class=\"proof-cap\">Workspace and specs</span><span><span class=\"status-pill status-pill--ok\">Built Today</span></span><span class=\"proof-detail\">{} pure Rust crates in <code>Cargo.toml</code>, {} crate specs, {} tool audits, and {} verified papers.</span></li>\
<li class=\"proof-row\"><span class=\"proof-cap\">Policy and OS sandboxes</span><span><span class=\"status-pill status-pill--ok\">Built Today</span></span><span class=\"proof-detail\">The <code>srx-policy</code> and <code>srx-sandbox</code> crates compile and pass tests today. Integrated <code>srxd</code> ships at <code>v0.1.0</code>.</span></li>\
<li class=\"proof-row\"><span class=\"proof-cap\">Web workspace (<code>app.sharbh.dev</code>)</span><span><span class=\"status-pill status-pill--info\">Access-Gated</span></span><span class=\"proof-detail\">Pure Rust <code>srx-web</code> staged for <code>v0.3.0</code> behind Cloudflare Zero Trust Access and blind E2EE relay.</span></li>\
<li class=\"proof-row\"><span class=\"proof-cap\">Binaries, holdouts, and <code>/undo</code></span><span><span class=\"status-pill status-pill--warn\">Planned &middot; v0.1.0</span></span><span class=\"proof-detail\">Signed multi-OS binaries, isolated <code>srx-oracle</code> holdouts, CAS <code>/undo</code> checkpoints, and Windows parity.</span></li>\
</ul>\
</div></section>\n\
<section id=\"trinity\" class=\"sec sec--band trin-sec schematic-section-deferred\" aria-labelledby=\"trin-heading\">\n\
<div class=\"wrap\">\
<div class=\"sec-head\"><div><span class=\"sec-mark\">Sharbh Trinity</span><h2 id=\"trin-heading\">Three repositories, strict module seams</h2><p>Sharbh builds, tests, and ships in pure Rust when the other two repositories are absent.</p></div></div>\
<div class=\"trin-grid\">\
<article class=\"trin-col\">{}<span class=\"sec-mark\">SHARBH LABS &middot; ACT-2 R&amp;D &middot; pn</span><h3>Prangri</h3><p>UI toolkit for desktop, web, TV, and 512 MiB boards behind StranglerSeam.</p><dl class=\"trin-dl\"><div><dt>Seam</dt><dd>Optional Rust trait adapter</dd></div><div><dt>Track A build</dt><dd>Zero required dependency</dd></div></dl><a class=\"trin-link\" href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">Visit prangri.dev</a></article>\
<div class=\"trin-seam trin-seam--opt\" aria-label=\"Optional trait seam\">{}<span class=\"trin-seam-lbl\">Optional trait seam</span></div>\
<article class=\"trin-col trin-col--center\">{}<span class=\"sec-mark\">ACT-1 PRODUCT &middot; sr / srx</span><h3>Sharbh</h3><p>Core local Rust daemon, Cedar policy gate, worktree kernel, and six ADE surfaces.</p><dl class=\"trin-dl\"><div><dt>Seam</dt><dd>Core local runtime</dd></div><div><dt>Track A build</dt><dd>Pure Rust Apache-2.0 workspace</dd></div></dl><a class=\"trin-link\" href=\"{specs_href}\">Inspect Sharbh specs</a></article>\
<div class=\"trin-seam trin-seam--gap\" aria-label=\"Zero Track A link\">{}<span class=\"trin-seam-lbl\">Zero Track A link</span></div>\
<article class=\"trin-col\">{}<span class=\"sec-mark\">SHARBH LABS &middot; ACT-2 R&amp;D &middot; sn / .sn</span><h3>Shulni</h3><p>Systems language compiler emitting strict ISO C11 and WASI 0.3 outside Track A builds.</p><dl class=\"trin-dl\"><div><dt>Seam</dt><dd>Excluded Track B submodule</dd></div><div><dt>Track A build</dt><dd>Zero build or runtime link</dd></div></dl><a class=\"trin-link\" href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">Visit shulni.dev</a></article>\
</div>\
</div></section>\n\
<section id=\"verify-faq\" class=\"sec sec--grid vf-sec schematic-section-deferred\" aria-labelledby=\"verify-heading\">\n\
<div class=\"wrap vf-grid\">\
<div id=\"verify\" class=\"vf-verify\">\
<span class=\"sec-mark\">Verify locally</span>\
<h2 id=\"verify-heading\">Reproduce checks on your machine</h2>\
<p class=\"vf-lead\">Clone the repository. Run documentation checks and Cedar policy tests with Git and Rust 1.92.0 or later.</p>\
<div class=\"btn-row\"><a class=\"btn btn-primary\" href=\"https://github.com/SharbhDev/sharbh\" rel=\"noopener noreferrer\">View source on GitHub</a><a class=\"btn btn-secondary\" href=\"{specs_href}\">Inspect crate specs</a></div>\
<div class=\"code-frame cli-card\">\
<div class=\"code-head\"><span class=\"code-lang\">Shell</span><span class=\"cli-hint\">Click a line to select</span></div>\
<pre tabindex=\"0\" role=\"region\" aria-label=\"Local verification commands\"><code><span class=\"cli-line\"><span class=\"cli-cmd\">git clone https://github.com/SharbhDev/sharbh.git</span></span><span class=\"cli-line\"><span class=\"cli-cmd\">cd sharbh</span></span><span class=\"cli-line\"><span class=\"cli-cmd\">cargo xtask docs check &amp;&amp; cargo test -p srx-policy</span></span></code></pre>\
</div></div>\
{faq_html}\
</div></section>\n",
        resolver.href("/docs/"),
        data.workspace_crate_count,
        data.specs_docs.len(),
        data.facts.dossiers.total,
        data.catalog.papers.len(),
        render_hero_gutter_left_svg(),
        render_hero_stack_svg(),
        render_hero_gutter_right_svg(),
        pol_icon("book-open"),
        pol_icon("check"),
        pol_icon("layers"),
        pol_icon("shield"),
        render_hw_step_svg(1),
        render_hw_step_svg(2),
        render_hw_step_svg(3),
        render_hw_step_svg(4),
        render_compare_flow_svg(true),
        render_compare_flow_svg(false),
        render_arch_watermark_svg(0),
        render_arch_bus_svg(1),
        render_arch_mobile_bus_svg(1),
        render_arch_watermark_svg(1),
        render_arch_bus_svg(2),
        render_arch_mobile_bus_svg(2),
        render_arch_watermark_svg(2),
        render_arch_bus_svg(3),
        render_arch_mobile_bus_svg(3),
        render_arch_watermark_svg(3),
        render_arch_bus_svg(4),
        render_arch_mobile_bus_svg(4),
        render_budgets_wave_svg(),
        data.facts.dossiers.total,
        resolver.href("/tools/verdict/supersede/"),
        data.facts.dossiers.supersede,
        resolver.href("/tools/verdict/foundation/"),
        data.facts.dossiers.foundation,
        resolver.href("/tools/verdict/interop/"),
        data.facts.dossiers.interop,
        resolver.href("/tools/verdict/disqualified/"),
        data.facts.dossiers.disqualified,
        data.six_framework_tool_count,
        data.tools.len(),
        render_audit_card_silk_svg("accent"),
        data.workspace_crate_count,
        render_audit_card_silk_svg("info"),
        data.facts.dossiers.total,
        render_audit_card_silk_svg("ok"),
        data.specs_docs.len(),
        html_escape(&data.facts.version),
        icon("arrow-right"),
        seal_svg("check"),
        seal_svg("shield"),
        seal_svg("lock"),
        seal_svg("layers"),
        seal_svg("book-open"),
        data.workspace_crate_count,
        data.specs_docs.len(),
        data.facts.dossiers.total,
        data.catalog.papers.len(),
        render_trinity_solid_svg(0),
        render_trinity_seam_svg(true),
        render_trinity_solid_svg(1),
        render_trinity_seam_svg(false),
        render_trinity_solid_svg(2),
    );
    insert("/", "Sharbh", &nar.positioning.tagline, &home);

    insert(
        "/docs/",
        "Documentation Hub",
        "Read every Sharbh guide, spec, ADR, feature doc, and research brief in-site.",
        &render_docs_hub(SiteTarget::Website, data, &p, resolver),
    );
    insert(
        "/docs/search/",
        "Search Directory",
        "Zero-JavaScript cross-corpus directory across dossiers, ADRs, specs, guides, features, and verified papers.",
        &render_search_directory(SiteTarget::Website, data, &p, resolver, dossier_link_mode),
    );
    insert(
        &format!("{}/", p.guides),
        "Core Guides",
        "Core Sharbh guides.",
        &render_doc_index_table(
            SiteTarget::Website,
            "Core Architecture Guides",
            "Essential overview, architecture, renderer, roadmap, brand system, and rules.",
            &data.guide_docs,
            p.guides,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.specs),
        "Crate Specs",
        "Normative Rust crate specs.",
        &render_doc_index_table(
            SiteTarget::Website,
            "Normative Crate Specifications",
            "Security invariants, kernel design, protocol contracts, and surfaces.",
            &data.specs_docs,
            p.specs,
            resolver,
        ),
    );
    insert(
        &format!("{}/", p.adr),
        "ADRs",
        "Accepted Sharbh ADRs.",
        &render_doc_index_table(
            SiteTarget::Website,
            "Architecture Decision Records",
            "All accepted architectural decisions with rationale and trade-offs.",
            &data.adr_docs,
            p.adr,
            resolver,
        ),
    );
    let mut features_index = render_doc_index_table(
        SiteTarget::Website,
        "Feature Specifications",
        "Subsystem specs across terminal, editor, tokens, VCS, voice, and collab.",
        &data.feature_docs,
        p.features,
        resolver,
    );
    features_index.push_str(
        "<p class=\"muted\">Note: The generated unified specification archive lives on GitHub at \
<a href=\"https://github.com/SharbhDev/sharbh/blob/main/features/unified.md\" rel=\"noopener noreferrer\"><code>features/unified.md</code></a>.</p>\n",
    );
    insert(
        &format!("{}/", p.features),
        "Feature Specs",
        "Sharbh feature specs.",
        &features_index,
    );
    insert(
        &format!("{}/", p.research),
        "Research Briefs",
        "Verified academic paper catalog and full in-site domain briefs.",
        &render_research_index(data, &p, resolver),
    );
    static_files.insert(
        format!("{}/references.bib", p.research.trim_start_matches('/')),
        build_references_bib(data),
    );

    let href_fn = |r: &str| resolver.href(r);

    let surfaces_body = format!(
        "<h1>Six Native Surfaces and Security Boundary</h1>\n\
<p class=\"lead\">Every surface speaks to user-owned <code>srxd</code> over typed IPC. Unauthenticated static websites never connect to <code>srxd</code> or mount <code>/r/</code>.</p>\n\
<div class=\"topo-wrap\">{}</div>\n\
<p class=\"muted topo-scroll-hint\">Scroll horizontally to trace all six surface conduits.</p>\n\
<div class=\"btn-row\"><a class=\"btn btn-primary\" href=\"{}\">Read Surfaces Spec {}</a></div>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Surface</th><th>Transport</th><th>Isolation</th></tr></thead><tbody>\n\
<tr><td>CLI and TUI</td><td>Local UDS / Named Pipe</td><td>OS user boundary</td></tr>\n\
<tr><td>Desktop GUI</td><td>Local IPC</td><td>Sandbox Tier 1–3</td></tr>\n\
<tr><td>Web (<code>app.sharbh.dev</code> &mdash; <code>v0.3.0</code> staged &mdash; Access-Gated)</td><td>Pure-Rust <code>srx-web</code> via Zero Trust Tunnel (blind relay in v0.3.0)</td><td>Isolated origin, same-origin CSRF, zero stored secrets</td></tr>\n\
<tr><td>Mobile and Tablet</td><td>iroh QUIC / blind relay</td><td>Single-use QR pairing</td></tr>\n\
<tr><td>TV Kiosk</td><td>Read-only LAN stream</td><td>Zero write authority</td></tr>\n\
</tbody></table></div>\n",
        render_ipc_topology_svg(),
        resolver.href(&format!("{}/surfaces/", p.specs)),
        icon("arrow-right")
    );
    insert(
        "/surfaces/",
        "Surfaces",
        "Sharbh six native surfaces and srxd isolation boundary.",
        &surfaces_body,
    );

    let tools_body = render_tool_explorer(
        data,
        resolver,
        "/tools",
        "/docs/guides/gtm/",
        "Tool Verdict Explorer",
        "Filter analyzed tools by verdict tier or sub-track with pure CSS.",
        dossier_link_mode,
    );
    insert(
        "/tools/",
        "Tool Explorer",
        "Filter analyzed developer tools by verdict and sub-track.",
        &tools_body,
    );

    let matrix_doc = render_markdown_doc_with_assets(
        &data.matrix_md,
        &resolver.base_path,
        Some("features"),
        &route_map,
        &resolver.asset_versions,
    );
    insert(
        "/matrix/",
        "Cross-ADE Matrix",
        "Feature, token-saving, and auth-rotation comparison matrix.",
        &format!(
            "<article class=\"doc-article doc-article--wide\">{}</article>\n",
            matrix_doc.html
        ),
    );
    let roadmap_doc = render_markdown_doc_with_assets(
        &data.roadmap_md,
        &resolver.base_path,
        Some("design"),
        &route_map,
        &resolver.asset_versions,
    );
    insert(
        "/roadmap/",
        "Roadmap",
        &format!(
            "Sharbh {} crate release roadmap.",
            data.facts.roadmap.partition_label()
        ),
        &format!(
            "<article class=\"doc-article\">{}</article>\n",
            roadmap_doc.html
        ),
    );

    let downloads_body = match &data.release_manifest {
        None => {
            let stage_label = if data.facts.version.starts_with("0.0.") {
                "Pre-ADE Status"
            } else {
                "Pre-GA Status"
            };
            format!(
                "<h1>Downloads</h1>\n<div class=\"alert alert-warning\"><strong>{stage_label}:</strong> Current repository version is <code>v{}</code> ({} workspace crates). Signed multi-OS installers activate when a verified release manifest publishes.</div>\n\
<h2>Build From Source</h2>\n\
<p class=\"prose\">Compile the CLI and daemon directly with stable Rust (no Node/npm toolchain):</p>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">git clone https://github.com/SharbhDev/sharbh.git &amp;&amp; cd sharbh</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">cargo build --release -p srx -p srxd</span></span></code></pre></div>\n\
<h2>Planned Signed Release Targets (<code>v0.1.0</code>)</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Platform</th><th>Target Triple</th><th>Format</th><th>Verification</th></tr></thead><tbody>\
<tr><td>macOS (Apple Silicon)</td><td><code>aarch64-apple-darwin</code></td><td><code>tar.gz</code> / DMG</td><td>SHA-256 + SSHSIG</td></tr>\
<tr><td>macOS (Intel)</td><td><code>x86_64-apple-darwin</code></td><td><code>tar.gz</code> / DMG</td><td>SHA-256 + SSHSIG</td></tr>\
<tr><td>Linux (x86_64)</td><td><code>x86_64-unknown-linux-gnu</code></td><td><code>tar.gz</code></td><td>SHA-256 + SSHSIG</td></tr>\
<tr><td>Linux (ARM64)</td><td><code>aarch64-unknown-linux-gnu</code></td><td><code>tar.gz</code></td><td>SHA-256 + SSHSIG</td></tr>\
<tr><td>Windows (x86_64)</td><td><code>x86_64-pc-windows-msvc</code></td><td><code>zip</code> / MSI</td><td>SHA-256 + SSHSIG</td></tr>\
</tbody></table></div>\n\
<h2>Verify Signatures</h2>\n\
<p class=\"prose\">Download <code>SHA256SUMS</code>, <code>SHA256SUMS.sig</code>, and <a href=\"https://github.com/SharbhDev/sharbh/blob/main/.srx/allowed_signers\"><code>.srx/allowed_signers</code></a>, then run:</p>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">sha256sum -c SHA256SUMS</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig &lt; SHA256SUMS</span></span></code></pre></div>\n\
<p><a class=\"btn\" href=\"{}\">View Release Roadmap {}</a></p>\n",
                html_escape(&data.facts.version),
                data.workspace_crate_count,
                resolver.href("/roadmap/"),
                icon("arrow-right")
            )
        }
        Some(rel) => {
            let mut s = format!(
                "<h1>Downloads — {}</h1>\n<p class=\"prose\">Published {} &middot; Manifest SHA-256: <code>{}</code></p>\n<div class=\"grid grid-2\">\n",
                html_escape(&rel.tag),
                html_escape(&rel.published_at),
                html_escape(&rel.manifest_sha256)
            );
            for a in &rel.artifacts {
                s.push_str(&format!(
                    "<article class=\"card\"><h3>{} {} ({})</h3><p><code>{}</code> ({} bytes)</p><p class=\"muted\">SHA-256: <code>{}</code></p><p><a class=\"btn btn-primary\" href=\"{}\">{} Download</a></p></article>\n",
                    icon("download"),
                    html_escape(&a.os),
                    html_escape(&a.arch),
                    html_escape(&a.filename),
                    a.bytes,
                    html_escape(&a.sha256),
                    html_escape(&a.url),
                    icon("download")
                ));
            }
            s.push_str(
                "</div>\n<h2>Verify Signatures</h2>\n\
<p class=\"prose\">Download <code>SHA256SUMS</code>, <code>SHA256SUMS.sig</code>, and <a href=\"https://github.com/SharbhDev/sharbh/blob/main/.srx/allowed_signers\"><code>.srx/allowed_signers</code></a>, then run:</p>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">sha256sum -c SHA256SUMS</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig &lt; SHA256SUMS</span></span></code></pre></div>\n",
            );
            s
        }
    };
    insert(
        "/downloads/",
        "Downloads",
        "Signed Sharbh release installers and verification commands.",
        &downloads_body,
    );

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
                    "BestEffort" | "tier_limited_best_effort" | "None" => {
                        "status-pill status-pill--warn"
                    }
                    _ => "status-pill status-pill--warn",
                };
                let sandbox_cell = match entry.landlock_abi {
                    Some(abi) => {
                        format!(
                            "<code>{}</code> (ABI {abi})",
                            html_escape(&entry.sandbox_backend)
                        )
                    }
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
</tbody></table></div>\n\
<h2>Reproduce and Verify Locally</h2>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">srx verify drill --keep-evidence ./proof</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">cargo xtask bench hooks --json</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig &lt; SHA256SUMS</span></span></code></pre></div>\n\
<p class=\"prose\">Enterprise pilot inquiries: <!--email_off--><code>pilots@sharbh.dev</code><!--/email_off--> (plain text; zero trackers, zero forms).</p>\n\
<p><a class=\"btn\" href=\"{}\">Containment Proof {}</a> <a class=\"btn\" href=\"{}\">Sharbh Labs (Act-2) {}</a> <a class=\"btn\" href=\"{}\">Downloads {}</a> <a class=\"btn\" href=\"{}\">Venture Readiness {}</a></p>\n",
            html_escape(&data.facts.version),
            resolver.href("/docs/guides/proof/"),
            icon("arrow-right"),
            resolver.href("/labs/"),
            icon("arrow-right"),
            resolver.href("/downloads/"),
            icon("arrow-right"),
            resolver.href("/docs/guides/venture/"),
            icon("arrow-right"),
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
</tbody></table></div>\n\
<h2>Reproduce and Verify Locally</h2>\n\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">srx verify drill --keep-evidence ./proof</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">cargo xtask bench hooks --json</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig &lt; SHA256SUMS</span></span></code></pre></div>\n\
<p class=\"prose\">Enterprise pilot inquiries: <!--email_off--><code>pilots@sharbh.dev</code><!--/email_off--> (plain text; zero trackers, zero forms).</p>\n\
<p><a class=\"btn\" href=\"{}\">Containment Proof {}</a> <a class=\"btn\" href=\"{}\">Sharbh Labs (Act-2) {}</a> <a class=\"btn\" href=\"{}\">Downloads {}</a> <a class=\"btn\" href=\"{}\">Venture Readiness {}</a></p>\n",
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
                resolver.href("/docs/guides/proof/"),
                icon("arrow-right"),
                resolver.href("/labs/"),
                icon("arrow-right"),
                resolver.href("/downloads/"),
                icon("arrow-right"),
                resolver.href("/docs/guides/venture/"),
                icon("arrow-right"),
            )
        }
    };
    let benchmarks_body =
        format!("<h1>Benchmarks</h1>\n{attack_proof_section}{bench_hooks_section}");
    insert(
        "/benchmarks/",
        "Benchmarks",
        "Sharbh target budgets, signed bench-hooks receipts, and local verification commands.",
        &benchmarks_body,
    );

    let labs_body = format!(
        "<h1>Sharbh Labs (Act-2 R&amp;D)</h1>\n\
<p class=\"lead\">Sharbh follows a 90/10 Trinity boundary: Act-1 <code>Sharbh</code> owns primary delivery, while gated Act-2 submodules stay isolated behind strict stop-loss gates.</p>\n\
<h2>Act-1 Permanent Pure-Rust Core (<code>Sharbh</code>)</h2>\n\
<p class=\"prose\">The <code>44</code>-crate <code>SharbhDev/sharbh</code> workspace stays permanently in stable Rust (<code>ADR-0009</code>, <code>P-11</code>). Host security crates (<code>srxd</code>, <code>srx-kernel</code>, <code>srx-sandbox</code>, <code>srx-pty</code>, and <code>srx-mobile</code>) keep zero Cargo edges to Track B, enforced by the blocking CI <code>K-INV-15</code> check.</p>\n\
<h2>Gated Act-2 Submodules</h2>\n\
<div class=\"grid grid-2\">\n\
<article class=\"card\"><h3>Prangri (<code>pn</code>)</h3><p class=\"muted\"><code>SharbhDev/prangri</code> &mdash; Shulni-exclusive (<code>.sn</code>) UI toolkit (<code>ADR-0003</code>) and <code>512 MiB</code> SBC framebuffer engine across <code>20</code> gates. Zero Track A Cargo edges.</p><p><a class=\"btn\" href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">prangri.dev {}</a></p></article>\n\
<article class=\"card\"><h3>Shulni (<code>sn</code> / <code>.sn</code>)</h3><p class=\"muted\"><code>SharbhDev/shulni</code> &mdash; Shulni compiles explicit effects and lexical arenas to strict ISO C11 and <code>WASI 0.3</code>. It powers Prangri UIs, constrained boards, MCUs, and local AI workflows (<code>ADR-0009</code>, <code>G0</code>&ndash;<code>G17</code>). Zero Track A Cargo edges.</p><p><a class=\"btn\" href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">shulni.dev {}</a></p></article>\n\
</div>\n\
<h2>Wave 0 Stop-Loss and Tri-State Gates</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Gate</th><th>Scope</th><th>Strict Runner Command</th><th>Tri-State Output</th></tr></thead><tbody>\
<tr><td><code>G0</code></td><td><code>Blood</code> ARM64 / Cortex-M33 overhead</td><td><code>cargo xtask sn probe --require-hardware</code></td><td><code>Measured | Blocked_MissingPrereq | Failed</code></td></tr>\
<tr><td><code>G2</code></td><td>3-arm <code>7B</code>/<code>14B</code> quarterly eval (<code>N &gt;= 3</code>)</td><td><code>cargo xtask sn bench --require-models</code></td><td><code>Measured | Blocked_MissingPrereq | Failed</code></td></tr>\
<tr><td><code>G14</code></td><td><code>512 MiB</code> Pi Zero 2 W (<code>&lt;= 32 MiB</code> RSS)</td><td><code>cargo xtask sn probe --require-hardware</code></td><td><code>Measured | Blocked_MissingPrereq | Failed</code></td></tr>\
</tbody></table></div>\n\
<p class=\"prose\">Two missed quarterly cycles or a failed Wave 0 gate trigger public archival per <code>ADR-0009</code> without affecting Act-1 <code>Sharbh</code>.</p>\n\
<p class=\"prose\">Enterprise pilot inquiries: <!--email_off--><code>pilots@sharbh.dev</code><!--/email_off--> (plain text; zero trackers, zero forms).</p>\n\
<p><a class=\"btn\" href=\"{}\">Benchmarks {}</a> <a class=\"btn\" href=\"{}\">Downloads {}</a> <a class=\"btn\" href=\"{}\">Venture Readiness {}</a></p>\n",
        icon("external-link"),
        icon("external-link"),
        resolver.href("/benchmarks/"),
        icon("arrow-right"),
        resolver.href("/downloads/"),
        icon("arrow-right"),
        resolver.href("/docs/guides/venture/"),
        icon("arrow-right"),
    );
    insert(
        "/labs/",
        "Sharbh Labs (Act-2)",
        "90/10 Trinity posture, permanent Track A Rust boundary, and Wave 0 stop-loss gates.",
        &labs_body,
    );

    if let Some(deck) = data.pitch_deck.as_ref() {
        let investors_body = render_investors_page(deck, data, resolver, git_sha);
        insert(
            "/investors/",
            "Investors",
            "Informational Sharbh Trinity thesis deck and 16:9 print view (0 B JS).",
            &investors_body,
        );
    }

    let brand_body = render_brand_page(resolver, &p, ctx.target);
    insert(
        "/brand/",
        "Brand Kit",
        "Sharbh Precision Foundry tokens, 10-family Trinity studio, and visual asset gallery.",
        &brand_body,
    );

    insert(
        "/learn/",
        "Learn Sharbh",
        "Role-based onboarding tracks and interactive pure-HTML/CSS drills.",
        &render_learn_hub(&data.scenarios, &href_fn, "/learn/play"),
    );
    for track in PERSONA_TRACKS {
        let rendered_hb = data.learn_handbooks.get(track.slug).map(|doc| {
            (
                doc,
                render_markdown_doc_with_assets(
                    &doc.body_md,
                    &resolver.base_path,
                    Some("learn"),
                    &route_map,
                    &resolver.asset_versions,
                ),
            )
        });
        let hb_ref = rendered_hb.as_ref().map(|(doc, ren)| (*doc, ren));
        let html = render_persona_track(
            track,
            &data.scenarios,
            &route_map,
            &href_fn,
            "/learn/play",
            hb_ref,
        );
        insert(
            &format!("/learn/{}/", track.slug),
            track.title,
            track.summary,
            &html,
        );
    }
    insert(
        "/learn/play/",
        "Interactive Drills",
        "Pure-HTML/CSS Sharbh learning drills.",
        &render_play_hub(&data.scenarios, &href_fn, "/learn/play"),
    );
    let arcade_on = resolver.arcade_integrity.is_some();
    for sc in &data.scenarios {
        let html = render_drill(
            sc,
            &data.scenarios,
            &route_map,
            &href_fn,
            "/learn/play",
            arcade_on,
        );
        insert(
            &format!("/learn/play/{}/", sc.game),
            &sc.title,
            &sc.subtitle,
            &html,
        );
    }

    static_files.insert("llms.txt".to_owned(), build_llms_txt(data, &p, resolver));
    static_files.insert(
        "rss.xml".to_owned(),
        render_changelog_rss(&data.changelog_md, resolver, &data.facts.version),
    );
    if mode == BuildMode::Full {
        static_files.insert("llms-full.txt".to_owned(), build_llms_full_txt(data));
    }

    let not_found = format!(
        "<h1>404 — Page Not Found</h1>\n<p>Return to <a href=\"{}\">Home</a>, <a href=\"{}\">Docs Hub</a>, <a href=\"{}\">Interactive Drills</a>, or <a href=\"{}\">Tool Explorer</a>.</p>\n",
        resolver.href("/"),
        resolver.href("/docs/"),
        resolver.href("/learn/play/"),
        resolver.href("/tools/")
    );
    insert("/404.html", "Not Found", "Page not found.", &not_found);

    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Guides",
        p.guides,
        &data.guide_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Specs",
        p.specs,
        &data.specs_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "ADRs",
        p.adr,
        &data.adr_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Features",
        p.features,
        &data.feature_docs,
        pages,
    );
    emit_doc_section(
        &ctx,
        data,
        &p,
        &route_map,
        "Research",
        p.research,
        &data.research_briefs,
        pages,
    );
    insert_facet_pages(
        data,
        SiteTarget::Website,
        resolver,
        git_sha,
        "/tools",
        dossier_link_mode,
        pages,
    );
    if mode == BuildMode::Full {
        emit_audit_dossiers(&ctx, data, &route_map, "/tools", "/docs/guides/gtm/", pages)?;
    }
    Ok(())
}

fn render_tool_explorer(
    data: &SiteData,
    resolver: &UrlResolver,
    prefix: &str,
    gtm_guide_route: &str,
    heading: &str,
    lead: &str,
    link_mode: DossierLinkMode,
) -> String {
    let mut s = format!(
        "<h1>{} ({} Tools)</h1>\n<p class=\"lead\">{}</p>\n",
        html_escape(heading),
        data.tools.len(),
        html_escape(lead)
    );
    s.push_str("<div class=\"grid grid-4\">\n\
<div class=\"card\"><span class=\"status-pill status-pill--accent\">Supersede</span><p class=\"muted\">Build first-party Rust replacement.</p></div>\n\
<div class=\"card\"><span class=\"status-pill status-pill--info\">Foundation</span><p class=\"muted\">Reuse permissive crate or open spec.</p></div>\n\
<div class=\"card\"><span class=\"status-pill status-pill--ok\">Interop</span><p class=\"muted\">Optional external target only.</p></div>\n\
<div class=\"card\"><span class=\"status-pill status-pill--danger\">Disqualified</span><p class=\"muted\">Excluded from code/runtime linkage.</p></div>\n\
</div>\n");
    s.push_str(&format!(
        "<div class=\"card gtm-banner\">\
<div><strong>{}/{} Tools Audited Across 6 Strategic Frameworks</strong>\
<p class=\"muted\">SWOT, STRIDE, TCO, JTBD, FMEA, and Go-to-Market (GTM).</p></div>\
<a class=\"btn\" href=\"{}\">Master GTM Strategy {}</a>\
</div>\n",
        data.six_framework_tool_count,
        data.tools.len(),
        resolver.href(gtm_guide_route),
        icon("arrow-right"),
    ));
    s.push_str("<div class=\"tools-stage\">\n");
    s.push_str("<input class=\"filter-input\" type=\"radio\" name=\"v\" id=\"v-all\" checked>");
    for id in ["sup", "fnd", "int", "dis"] {
        s.push_str(&format!(
            "<input class=\"filter-input\" type=\"radio\" name=\"v\" id=\"v-{id}\">"
        ));
    }
    s.push_str(
        "<div class=\"filter-bar\">\
<label class=\"filter-pill\" for=\"v-all\">All</label>\
<label class=\"filter-pill\" for=\"v-sup\">Supersede</label>\
<label class=\"filter-pill\" for=\"v-fnd\">Foundation</label>\
<label class=\"filter-pill\" for=\"v-int\">Interop</label>\
<label class=\"filter-pill\" for=\"v-dis\">Disqualified</label></div>\n",
    );
    s.push_str("<input class=\"filter-input\" type=\"radio\" name=\"t\" id=\"t-all\" checked>");
    for (id, _) in SUBTRACK_DEFS {
        s.push_str(&format!(
            "<input class=\"filter-input\" type=\"radio\" name=\"t\" id=\"t-{id}\">"
        ));
    }
    s.push_str("<details class=\"track-filter-drawer\"><summary>Filter by sub-track (20 tracks)</summary><div class=\"filter-bar filter-bar-tracks\"><label class=\"filter-pill\" for=\"t-all\">All Tracks</label>");
    for (id, label) in SUBTRACK_DEFS {
        s.push_str(&format!(
            "<label class=\"filter-pill\" for=\"t-{id}\">{}</label>",
            html_escape(label)
        ));
    }
    s.push_str("</div></details>\n");
    let (table_html, letters) = render_tools_table_indexed(&data.tools, resolver, link_mode, true);
    s.push_str(&table_html);
    s.push_str("<div class=\"tools-match-bar\"><span>Showing <span class=\"tools-match-val\"></span> tools</span><nav class=\"az-strip\" aria-label=\"Jump by letter\">");
    for ch in letters {
        s.push_str(&format!(
            "<a class=\"az-link\" href=\"#letter-{ch}\">{}</a>",
            ch.to_ascii_uppercase()
        ));
    }
    s.push_str("</nav></div>\n</div>\n");
    s.push_str("<h2>Static Facet Permalinks</h2>\n<div class=\"filter-bar\">");
    for tier in ["supersede", "foundation", "interop", "disqualified"] {
        s.push_str(&format!(
            "<a class=\"badge-pill\" href=\"{}\">{tier}</a>",
            resolver.href(&format!("{prefix}/verdict/{tier}/"))
        ));
    }
    for (id, _) in SUBTRACK_DEFS {
        s.push_str(&format!(
            "<a class=\"badge-pill\" href=\"{}\">track-{id}</a>",
            resolver.href(&format!("{prefix}/track/{id}/"))
        ));
    }
    s.push_str("</div>\n");
    s
}

fn render_tools_table(
    rows: &[ToolRow],
    resolver: &UrlResolver,
    link_mode: DossierLinkMode,
) -> String {
    render_tools_table_indexed(rows, resolver, link_mode, false).0
}

fn truncate_chars(raw: &str, max: usize) -> String {
    let trimmed = raw.trim();
    if trimmed.chars().count() > max {
        let mut out: String = trimmed.chars().take(max).collect();
        out.push_str("...");
        out
    } else {
        trimmed.to_owned()
    }
}

struct SearchEntry {
    kind_code: &'static str,
    kind_label: &'static str,
    pill_class: &'static str,
    title: String,
    meta: String,
    href: String,
    external: bool,
}

fn render_search_directory(
    target: SiteTarget,
    data: &SiteData,
    p: &DocPrefix,
    resolver: &UrlResolver,
    link_mode: DossierLinkMode,
) -> String {
    let mut entries = Vec::with_capacity(
        data.tools.len()
            + data.adr_docs.len()
            + data.specs_docs.len()
            + data.guide_docs.len()
            + data.feature_docs.len()
            + data.research_briefs.len()
            + data.catalog.papers.len(),
    );

    for r in &data.tools {
        let (href, external) = match link_mode {
            DossierLinkMode::GitHub => (
                format!(
                    "https://github.com/SharbhDev/sharbh/blob/main/{}",
                    r.dossier_path
                ),
                true,
            ),
            DossierLinkMode::LocalAudit => (resolver.href(&format!("/audit/{}/", r.slug)), false),
            DossierLinkMode::LocalTools => (resolver.href(&format!("/tools/{}/", r.slug)), false),
        };
        entries.push(SearchEntry {
            kind_code: "dos",
            kind_label: "Dossier",
            pill_class: "status-pill--accent",
            title: r.name.clone(),
            meta: format!("{} · {}", r.verdict, r.subtrack_id),
            href,
            external,
        });
    }
    for d in &data.adr_docs {
        entries.push(SearchEntry {
            kind_code: "adr",
            kind_label: "ADR",
            pill_class: "status-pill--info",
            title: d.title.clone(),
            meta: truncate_chars(&d.summary, 64),
            href: resolver.href(&format!("{}/{}/", p.adr, d.slug)),
            external: false,
        });
    }
    for d in &data.specs_docs {
        entries.push(SearchEntry {
            kind_code: "spc",
            kind_label: "Spec",
            pill_class: "status-pill--ok",
            title: d.title.clone(),
            meta: truncate_chars(&d.summary, 64),
            href: resolver.href(&format!("{}/{}/", p.specs, d.slug)),
            external: false,
        });
    }
    for d in &data.guide_docs {
        let route = if target == SiteTarget::Website && d.slug == "roadmap" {
            "/roadmap/".to_owned()
        } else {
            format!("{}/{}/", p.guides, d.slug)
        };
        entries.push(SearchEntry {
            kind_code: "gui",
            kind_label: "Guide",
            pill_class: "status-pill--info",
            title: d.title.clone(),
            meta: truncate_chars(&d.summary, 64),
            href: resolver.href(&route),
            external: false,
        });
    }
    for d in &data.feature_docs {
        let route = if target == SiteTarget::Website && d.slug == "matrix" {
            "/matrix/".to_owned()
        } else {
            format!("{}/{}/", p.features, d.slug)
        };
        entries.push(SearchEntry {
            kind_code: "fea",
            kind_label: "Feature",
            pill_class: "status-pill--ok",
            title: d.title.clone(),
            meta: truncate_chars(&d.summary, 64),
            href: resolver.href(&route),
            external: false,
        });
    }
    for d in &data.research_briefs {
        entries.push(SearchEntry {
            kind_code: "res",
            kind_label: "Brief",
            pill_class: "status-pill--info",
            title: d.title.clone(),
            meta: truncate_chars(&d.summary, 64),
            href: resolver.href(&format!("{}/{}/", p.research, d.slug)),
            external: false,
        });
    }
    for paper in &data.catalog.papers {
        let year: String = paper.published.chars().take(4).collect();
        entries.push(SearchEntry {
            kind_code: "pap",
            kind_label: "Paper",
            pill_class: "status-pill--info",
            title: paper.title.clone(),
            meta: format!("{} · {year}", paper.domain),
            href: sanitize_external_url(&paper.abs_url),
            external: true,
        });
    }

    entries.sort_by(|a, b| {
        a.title
            .to_ascii_lowercase()
            .cmp(&b.title.to_ascii_lowercase())
            .then_with(|| a.kind_code.cmp(b.kind_code))
            .then_with(|| a.href.cmp(&b.href))
    });

    let total = entries.len();
    let breadcrumb = match target {
        SiteTarget::Website => format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / Search</p>\n",
            resolver.href("/"),
            resolver.href("/docs/")
        ),
        SiteTarget::GhPages => format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Search</p>\n",
            resolver.href("/")
        ),
    };

    let mut s = format!(
        "{breadcrumb}\
<h1>Unified Corpus Search Directory ({total} Items)</h1>\n\
<p class=\"lead\">Filter across dossiers, ADRs, specs, guides, features, and verified papers with pure CSS and zero JavaScript. Use browser find (Ctrl+F or Cmd+F) for instant text search.</p>\n\
<div class=\"search-stage\">\n"
    );

    let filters: [(&str, &str, usize); 8] = [
        ("all", "All", total),
        ("dos", "Dossiers", data.tools.len()),
        ("adr", "ADRs", data.adr_docs.len()),
        ("spc", "Specs", data.specs_docs.len()),
        ("gui", "Guides", data.guide_docs.len()),
        ("fea", "Features", data.feature_docs.len()),
        ("res", "Briefs", data.research_briefs.len()),
        ("pap", "Papers", data.catalog.papers.len()),
    ];
    for (idx, (code, _, _)) in filters.iter().enumerate() {
        let checked = if idx == 0 { " checked" } else { "" };
        s.push_str(&format!(
            "<input class=\"filter-input\" type=\"radio\" name=\"sk\" id=\"sk-{code}\"{checked}>"
        ));
    }
    s.push_str("<div class=\"filter-bar\">");
    for (code, label, count) in filters {
        s.push_str(&format!(
            "<label class=\"filter-pill\" for=\"sk-{code}\">{label} ({count})</label>"
        ));
    }
    s.push_str("</div>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Kind</th><th>Title</th><th>Summary</th></tr></thead><tbody>\n");

    let mut seen_letters = std::collections::BTreeSet::new();
    for e in &entries {
        let row_id = e
            .title
            .chars()
            .find(|c| c.is_ascii_alphabetic())
            .map(|c| c.to_ascii_lowercase())
            .filter(|c| seen_letters.insert(*c))
            .map(|c| format!(" id=\"letter-{c}\""))
            .unwrap_or_default();
        let rel = if e.external {
            " rel=\"noopener noreferrer\""
        } else {
            ""
        };
        s.push_str(&format!(
            "<tr{row_id} data-k=\"{}\"><td><span class=\"status-pill {}\">{}</span></td><td><a href=\"{}\"{rel}>{}</a></td><td>{}</td></tr>\n",
            e.kind_code,
            e.pill_class,
            e.kind_label,
            html_escape(&e.href),
            html_escape(&e.title),
            html_escape(&e.meta)
        ));
    }
    s.push_str("</tbody></table></div>\n");
    s.push_str("<div class=\"tools-match-bar\"><span>Showing <span class=\"search-match-val\"></span> items &middot; Press Ctrl+F or Cmd+F to filter</span><nav class=\"az-strip\" aria-label=\"Jump by letter\">");
    for ch in seen_letters {
        s.push_str(&format!(
            "<a class=\"az-link\" href=\"#letter-{ch}\">{}</a>",
            ch.to_ascii_uppercase()
        ));
    }
    s.push_str("</nav></div>\n</div>\n");
    s
}

fn render_tools_table_indexed(
    rows: &[ToolRow],
    resolver: &UrlResolver,
    link_mode: DossierLinkMode,
    emit_anchors: bool,
) -> (String, Vec<char>) {
    let mut s = String::from(
        "<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Tool</th><th>Verdict</th><th>Track</th><th>Frameworks</th><th>License</th><th>Dossier</th></tr></thead><tbody>\n",
    );
    let mut seen_letters = std::collections::BTreeSet::new();
    for r in rows {
        let pill = match r.verdict_code {
            "sup" => "status-pill--accent",
            "fnd" => "status-pill--info",
            "int" => "status-pill--ok",
            _ => "status-pill--danger",
        };
        let (href, label) = match link_mode {
            DossierLinkMode::GitHub => (
                format!(
                    "https://github.com/SharbhDev/sharbh/blob/main/{}",
                    r.dossier_path
                ),
                "README",
            ),
            DossierLinkMode::LocalAudit => {
                (resolver.href(&format!("/audit/{}/", r.slug)), "Dossier")
            }
            DossierLinkMode::LocalTools => {
                (resolver.href(&format!("/tools/{}/", r.slug)), "Dossier")
            }
        };
        let row_id = if emit_anchors {
            r.slug
                .chars()
                .find(|c| c.is_ascii_alphabetic())
                .map(|c| c.to_ascii_lowercase())
                .filter(|c| seen_letters.insert(*c))
                .map(|c| format!(" id=\"letter-{c}\""))
                .unwrap_or_default()
        } else {
            String::new()
        };
        s.push_str(&format!(
            "<tr{row_id} data-v=\"{}\" data-t=\"{}\"><td>{}</td><td><span class=\"status-pill {pill}\">{}</span></td><td>{}</td><td class=\"nowrap\">{}/6</td><td>{}</td><td><a href=\"{}\">{label}</a></td></tr>\n",
            r.verdict_code,
            r.subtrack_id,
            html_escape(&r.name),
            html_escape(&r.verdict),
            html_escape(r.subtrack_id),
            r.framework_count,
            html_escape(&r.license),
            html_escape(&href)
        ));
    }
    s.push_str("</tbody></table></div>\n");
    (s, seen_letters.into_iter().collect())
}

fn insert_facet_pages(
    data: &SiteData,
    target: SiteTarget,
    resolver: &UrlResolver,
    git_sha: &str,
    prefix: &str,
    link_mode: DossierLinkMode,
    pages: &mut BTreeMap<String, String>,
) {
    let ctx = ShellCtx {
        target,
        resolver,
        data,
        git_sha,
    };
    for (tier_slug, code, label) in [
        ("supersede", "sup", "Supersede"),
        ("foundation", "fnd", "Foundation"),
        ("interop", "int", "Interop"),
        ("disqualified", "dis", "Disqualified"),
    ] {
        let filtered: Vec<ToolRow> = data
            .tools
            .iter()
            .filter(|t| t.verdict_code == code)
            .cloned()
            .collect();
        let route = format!("{prefix}/verdict/{tier_slug}/");
        let title = format!("{label} Tools — Clean-Room Verdict");
        let desc = format!(
            "All {} tools classified as {label} in the Sharbh clean-room audit.",
            filtered.len()
        );
        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">All Tools</a> / {label}</p>\n<h1>{label} Tools ({})</h1>\n{}",
            resolver.href(&format!("{prefix}/")),
            filtered.len(),
            render_tools_table(&filtered, resolver, link_mode)
        );
        pages.insert(
            route.clone(),
            page_shell(&ctx, &route, &title, &desc, &body),
        );
    }
    for (id, label) in SUBTRACK_DEFS {
        let filtered: Vec<ToolRow> = data
            .tools
            .iter()
            .filter(|t| t.subtrack_id == *id)
            .cloned()
            .collect();
        let route = format!("{prefix}/track/{id}/");
        let title = format!("{label} — Tool Sub-Track");
        let desc = format!(
            "All {} tools in Sharbh clean-room sub-track {label}.",
            filtered.len()
        );
        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">All Tools</a> / {}</p>\n<h1>{} ({} Tools)</h1>\n{}",
            resolver.href(&format!("{prefix}/")),
            html_escape(label),
            html_escape(label),
            filtered.len(),
            render_tools_table(&filtered, resolver, link_mode)
        );
        pages.insert(
            route.clone(),
            page_shell(&ctx, &route, &title, &desc, &body),
        );
    }
}

fn render_dossier_framework_header(toc: &[TocItem], md: &str, gtm_guide_href: &str) -> String {
    let mut swot_slug: Option<&str> = None;
    let mut stride_slug: Option<&str> = None;
    let mut tco_slug: Option<&str> = None;
    let mut jtbd_slug: Option<&str> = None;
    let mut fmea_slug: Option<&str> = None;
    let mut gtm_slug: Option<&str> = None;

    for item in toc {
        if item.level != 2 {
            continue;
        }
        let lower = item.text.to_ascii_lowercase();
        if swot_slug.is_none() && lower.contains("swot") {
            swot_slug = Some(&item.slug);
        }
        if stride_slug.is_none() && (lower.contains("stride") || lower.contains("threat model")) {
            stride_slug = Some(&item.slug);
        }
        if tco_slug.is_none()
            && (lower.contains("competitive positioning")
                || lower.contains("unit economics")
                || lower.contains("tco"))
        {
            tco_slug = Some(&item.slug);
        }
        if jtbd_slug.is_none()
            && (lower.contains("jobs-to-be-done")
                || lower.contains("jtbd")
                || lower.contains("switching cost")
                || lower.contains("personas"))
        {
            jtbd_slug = Some(&item.slug);
        }
        if fmea_slug.is_none()
            && (lower.contains("failure-mode")
                || lower.contains("failure mode")
                || lower.contains("fmea")
                || lower.contains("risk matrix"))
        {
            fmea_slug = Some(&item.slug);
        }
        if gtm_slug.is_none()
            && (lower.contains("go-to-market")
                || lower.contains("gtm strategy")
                || lower.contains("gtm"))
        {
            gtm_slug = Some(&item.slug);
        }
    }

    let matched = [
        ("SWOT", swot_slug),
        ("STRIDE", stride_slug),
        ("TCO", tco_slug),
        ("JTBD", jtbd_slug),
        ("FMEA", fmea_slug),
        ("GTM", gtm_slug),
    ];
    let count = matched.iter().filter(|(_, s)| s.is_some()).count();
    let count_pill = if count == 6 {
        "status-pill--ok"
    } else {
        "status-pill--warn"
    };

    let mut out = format!(
        "<div class=\"framework-strip\" aria-label=\"Strategic frameworks\">\
<span class=\"status-pill {count_pill}\">{count}/6 Frameworks</span>"
    );
    for (label, slug) in matched {
        if let Some(s) = slug {
            out.push_str(&format!(
                "<a class=\"badge-pill framework-pill\" href=\"#{}\">{label}</a>",
                html_escape(s)
            ));
        }
    }
    out.push_str("</div>\n");

    if let Some(slug) = gtm_slug {
        let gtm = extract_gtm_summary(md);
        out.push_str("<aside class=\"gtm-callout\" aria-label=\"Go-to-Market summary\">\n");
        out.push_str("<div class=\"gtm-callout-head\">GO-TO-MARKET (GTM) SUMMARY</div>\n");
        if gtm.icp_or_positioning.is_some() || gtm.counter_playbook.is_some() {
            out.push_str("<ul class=\"gtm-callout-list\">");
            if let Some(pos) = gtm.icp_or_positioning {
                out.push_str(&format!(
                    "<li><strong>Positioning:</strong> {}</li>",
                    html_escape(&pos)
                ));
            }
            if let Some(counter) = gtm.counter_playbook {
                out.push_str(&format!(
                    "<li><strong>Sharbh Counter-GTM:</strong> {}</li>",
                    html_escape(&counter)
                ));
            }
            out.push_str("</ul>\n");
        }
        out.push_str(&format!(
            "<div class=\"gtm-callout-links\">\
<a href=\"#{}\">Read full GTM section</a>\
<a href=\"{}\">Master GTM Strategy {}</a>\
</div>\n</aside>\n",
            html_escape(slug),
            html_escape(gtm_guide_href),
            icon("arrow-right"),
        ));
    }
    out
}

fn emit_audit_dossiers(
    ctx: &ShellCtx<'_>,
    data: &SiteData,
    route_map: &BTreeMap<String, String>,
    prefix: &str,
    gtm_guide_route: &str,
    pages: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    let resolver = ctx.resolver;
    let gtm_guide_href = resolver.href(gtm_guide_route);
    let index_label = if prefix == "/tools" { "Tools" } else { "Audit" };
    for tool in &data.tools {
        let path = data.repo_root.join(&tool.dossier_path);
        if !path.is_file() {
            continue;
        }
        let md = fs::read_to_string(&path)?;
        let src_dir = Path::new(&tool.dossier_path)
            .parent()
            .and_then(Path::to_str)
            .unwrap_or("dossiers");
        let rendered = render_markdown_doc_with_assets(
            &md,
            &resolver.base_path,
            Some(src_dir),
            route_map,
            &resolver.asset_versions,
        );
        let pill = match tool.verdict_code {
            "sup" => "status-pill--accent",
            "fnd" => "status-pill--info",
            "int" => "status-pill--ok",
            _ => "status-pill--danger",
        };
        let framework_header = render_dossier_framework_header(&rendered.toc, &md, &gtm_guide_href);
        let route = format!("{prefix}/{}/", tool.slug);
        let desc = format!(
            "Clean-room audit dossier for {} ({}, {}).",
            tool.name, tool.verdict, tool.license
        );
        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">{index_label}</a> / {}</p>\n\
<article class=\"doc-article\">\n\
<div class=\"doc-meta-bar\">\
<span class=\"status-pill {pill}\">{}</span>\
<span class=\"badge-pill\">{}</span>\
<span class=\"badge-pill\">{}</span>\
<span>{} min read</span>\
<span>Source: <a href=\"https://github.com/SharbhDev/sharbh/blob/main/{}\"><code>{}</code></a></span>\
</div>\n{framework_header}{}\n</article>\n",
            resolver.href("/"),
            resolver.href(&format!("{prefix}/")),
            html_escape(&tool.name),
            html_escape(&tool.verdict),
            html_escape(tool.subtrack_label),
            html_escape(&tool.license),
            rendered.read_minutes,
            html_escape(&tool.dossier_path),
            html_escape(&tool.dossier_path),
            rendered.html
        );
        pages.insert(
            route.clone(),
            page_shell_compact(ctx, &route, &tool.name, &desc, &body),
        );
    }
    Ok(())
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn rfc2822_date(iso: &str) -> Option<String> {
    let mut parts = iso.trim().split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: usize = parts.next()?.parse().ok()?;
    let day: i32 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let dow = ((y + y / 4 - y / 100 + y / 400 + OFFSETS[month - 1] + day).rem_euclid(7)) as usize;
    Some(format!(
        "{}, {:02} {} {:04} 00:00:00 +0000",
        DAYS[dow],
        day,
        MONTHS[month - 1],
        year
    ))
}

fn render_changelog_rss(changelog_md: &str, resolver: &UrlResolver, version: &str) -> String {
    let mut sections: Vec<(String, Option<String>, String)> = Vec::new();
    let mut cur_title: Option<String> = None;
    let mut cur_date: Option<String> = None;
    let mut cur_body = String::new();
    for line in changelog_md.lines() {
        if let Some(heading) = line.strip_prefix("## [") {
            if let Some(t) = cur_title.take() {
                sections.push((t, cur_date.take(), std::mem::take(&mut cur_body)));
            }
            let title = format!("[{heading}");
            let date = heading
                .split_once("] - ")
                .map(|(_, d)| d.trim().to_owned())
                .filter(|d| d.len() == 10);
            cur_title = Some(title);
            cur_date = date;
        } else if cur_title.is_some() {
            cur_body.push_str(line);
            cur_body.push('\n');
        }
    }
    if let Some(t) = cur_title {
        sections.push((t, cur_date, cur_body));
    }

    let site_url = resolver.canonical("/");
    let changelog_url = "https://github.com/SharbhDev/sharbh/blob/main/CHANGELOG.md";
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<rss version=\"2.0\">\n\
  <channel>\n\
    <title>Sharbh Changelog (v{})</title>\n\
    <link>{}</link>\n\
    <description>Sharbh releases and repository changes.</description>\n",
        xml_escape(version),
        xml_escape(&site_url)
    );
    for (idx, (title, date_opt, body)) in sections.iter().enumerate() {
        let trimmed = body.trim();
        let desc: String = if trimmed.chars().count() > 1200 {
            let prefix: String = trimmed.chars().take(1197).collect();
            format!("{prefix}...")
        } else {
            trimmed.to_owned()
        };
        let guid = format!("sharbh-changelog-{idx}-{}", title.replace(' ', "-"));
        xml.push_str("    <item>\n");
        xml.push_str(&format!("      <title>{}</title>\n", xml_escape(title)));
        xml.push_str(&format!(
            "      <link>{}</link>\n",
            xml_escape(changelog_url)
        ));
        xml.push_str(&format!(
            "      <guid isPermaLink=\"false\">{}</guid>\n",
            xml_escape(&guid)
        ));
        if let Some(d) = date_opt.as_deref().and_then(rfc2822_date) {
            xml.push_str(&format!("      <pubDate>{d}</pubDate>\n"));
        }
        xml.push_str(&format!(
            "      <description>{}</description>\n",
            xml_escape(&desc)
        ));
        xml.push_str("    </item>\n");
    }
    xml.push_str("  </channel>\n</rss>\n");
    xml
}

fn format_epistemic_label(tier: &str) -> &'static str {
    match tier {
        "shipped_001" => "Shipped 0.0.1",
        "target_budget" => "Target Budget",
        "target_model_pre_revenue" => "Target Model — Pre-Revenue",
        "product_concept" => "Product Concept",
        "gated_rd" => "Gated R&D",
        _ => "Target Model",
    }
}

fn resolve_pitch_fact(key: &str, data: &SiteData, git_sha: &str) -> (&'static str, String) {
    match key {
        "facts.version" => ("Version", data.facts.version.clone()),
        "facts.dossier_count" => ("Tool Audits", data.facts.dossiers.total.to_string()),
        "facts.adr_count" => ("ADRs", data.facts.adrs.len().to_string()),
        "facts.paper_count" => ("Papers", data.facts.paper_count.to_string()),
        "facts.crate_total" => ("Planned Crates", data.facts.roadmap.total.to_string()),
        "facts.git_sha" => ("Snapshot", git_sha.chars().take(7).collect::<String>()),
        _ => ("Metric", "N/A".to_owned()),
    }
}

fn render_investors_page(
    deck: &crate::ingest::PitchDeck,
    data: &SiteData,
    resolver: &UrlResolver,
    git_sha: &str,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "<div class=\"eyebrow\">SHARBH TRINITY &middot; INFORMATIONAL THESIS</div>\n\
<h1>Investors</h1>\n\
<div class=\"pitch-banner\" role=\"note\">\n\
<p><strong>Notice:</strong> {}</p>\n\
<p class=\"pitch-legal\"><strong>Legal Scope Note:</strong> {}</p>\n\
</div>\n\
<input id=\"memo-toggle\" class=\"pitch-memo-toggle\" type=\"checkbox\">\n\
<div class=\"pitch-controls\">\n\
<label class=\"pitch-toggle-label\" for=\"memo-toggle\">Memo &amp; 16:9 Print View</label>\n\
<nav class=\"pitch-nav-links\" aria-label=\"Slides\">",
        html_escape(&deck.disclaimer),
        html_escape(&deck.legal_scope_note),
    ));
    for (idx, slide) in deck.slides.iter().enumerate() {
        out.push_str(&format!(
            "<a href=\"#{}\">{:02}</a>",
            html_escape(&slide.id),
            idx + 1,
        ));
    }
    out.push_str("</nav>\n</div>\n<div class=\"pitch-deck\">\n");

    let total = deck.slides.len();
    for (idx, slide) in deck.slides.iter().enumerate() {
        let visual_rel = slide
            .hero_visual
            .strip_prefix("assets/")
            .unwrap_or(&slide.hero_visual);
        let visual_src = resolver.asset(visual_rel);
        let tier_label = format_epistemic_label(&slide.epistemic_tier);
        out.push_str(&format!(
            "<section id=\"{}\" class=\"pitch-slide pitch-layout-{}\">\n\
<div class=\"pitch-hero\">\n\
<div class=\"pitch-slide-meta\"><span>Slide {:02} / {:02}</span></div>\n\
<h2>{}</h2>\n\
<p class=\"pitch-lead\">{}</p>\n\
<img class=\"pitch-visual\" src=\"{}\" width=\"1280\" height=\"720\" alt=\"{}\" loading=\"lazy\">\n\
<ul class=\"pitch-bullets\">",
            html_escape(&slide.id),
            html_escape(&slide.layout),
            idx + 1,
            total,
            html_escape(&slide.title),
            html_escape(&slide.lead),
            html_escape(&visual_src),
            html_escape(&slide.hero_alt),
        ));
        for b in &slide.bullets {
            out.push_str(&format!("<li>{}</li>", html_escape(b)));
        }
        out.push_str("</ul>\n");
        if !slide.diligence_refs.is_empty() {
            out.push_str(
                "<details class=\"pitch-diligence\"><summary>Diligence References</summary><ul>",
            );
            for r in &slide.diligence_refs {
                out.push_str(&format!(
                    "<li><a href=\"{}\">{}</a></li>",
                    html_escape(&resolver.href(&r.href)),
                    html_escape(&r.label),
                ));
            }
            out.push_str("</ul></details>\n");
        }
        out.push_str(&format!(
            "</div>\n<aside class=\"pitch-rail\" aria-label=\"Provenance Rail\">\n\
<p class=\"pitch-rail-title\">Provenance Rail</p>\n\
<span class=\"pitch-tier pitch-tier--{}\">{}</span>\n\
<ul class=\"pitch-facts\">",
            html_escape(&slide.epistemic_tier),
            html_escape(tier_label),
        ));
        for key in &slide.telemetry_refs {
            let (label, value) = resolve_pitch_fact(key, data, git_sha);
            out.push_str(&format!(
                "<li><span class=\"pitch-fact-label\">{}</span><span class=\"pitch-fact-value\">{}</span></li>",
                html_escape(label),
                html_escape(&value),
            ));
        }
        out.push_str("</ul>\n</aside>\n</section>\n");
    }

    out.push_str("</div>\n");
    if let Some(rel) = data.pitch_release.as_ref() {
        let base_rel = format!(
            "https://github.com/SharbhDev/sharbh/releases/download/{}",
            html_escape(&rel.tag)
        );
        out.push_str(&format!(
            "<section class=\"pitch-downloads\" aria-label=\"Downloads and Walkthrough\">\n\
<h2>Downloads &amp; Walkthrough</h2>\n\
<p class=\"prose\">Signed release <code>{}</code> (<code>SHA256SUMS</code> digest <code>{}</code>):</p>\n\
<ul class=\"pitch-download-links\">\n\
<li><a href=\"{base_rel}/{}\">PowerPoint Deck (.pptx)</a></li>\n\
<li><a href=\"{base_rel}/{}\">Standalone Tagged PDF (.pdf)</a></li>\n\
<li><a href=\"{base_rel}/SHA256SUMS\">SHA256SUMS</a></li>\n\
<li><a href=\"{base_rel}/SHA256SUMS.sig\">SHA256SUMS.sig</a></li>\n\
</ul>\n",
            html_escape(&rel.tag),
            html_escape(&rel.sha256sums_digest[..12]),
            html_escape(&rel.pptx_file),
            html_escape(&rel.pdf_file),
        ));
        if let Some(src) = rel.narration_source.as_deref() {
            out.push_str(&format!(
                "<p class=\"pitch-legal\"><strong>Audio provenance:</strong> {}.</p>\n",
                html_escape(src),
            ));
        }
        let staged_path = |name: &str| -> Option<String> {
            let key = format!("pitch/media/{name}");
            if resolver.asset_versions.contains_key(&key) {
                Some(resolver.href(&format!("/assets/{key}")))
            } else {
                None
            }
        };
        if let (Some(mp4_name), Some(poster_name), Some(vtt_name)) = (
            rel.video_mp4.as_deref(),
            rel.poster_png.as_deref(),
            rel.captions_vtt.as_deref(),
        ) && let (Some(mp4_href), Some(poster_href), Some(vtt_href)) = (
            staged_path(mp4_name),
            staged_path(poster_name),
            staged_path(vtt_name),
        ) {
            out.push_str(&format!(
                "<figure class=\"pitch-media\">\n\
<video class=\"pitch-video\" controls preload=\"none\" poster=\"{}\">\n\
<source src=\"{}\" type=\"video/mp4\">\n\
<track kind=\"captions\" src=\"{}\" srclang=\"en\" label=\"English\" default>\n\
</video>\n\
</figure>\n",
                html_escape(&poster_href),
                html_escape(&mp4_href),
                html_escape(&vtt_href),
            ));
        }
        if let (Some(m4a_name), Some(opus_name)) =
            (rel.audio_m4a.as_deref(), rel.audio_opus.as_deref())
            && let (Some(m4a_href), Some(opus_href)) =
                (staged_path(m4a_name), staged_path(opus_name))
        {
            out.push_str(&format!(
                "<div class=\"pitch-media\">\n\
<audio class=\"pitch-audio\" controls preload=\"none\">\n\
<source src=\"{}\" type=\"audio/mp4\">\n\
<source src=\"{}\" type=\"audio/ogg; codecs=opus\">\n\
</audio>\n\
</div>\n",
                html_escape(&m4a_href),
                html_escape(&opus_href),
            ));
        }
        out.push_str("</section>\n");
    }
    out.push_str(&format!(
        "<section class=\"pitch-contact\">\n\
<h2>Contact</h2>\n\
<p class=\"prose\">Informational questions: <!--email_off--><code>{}</code><!--/email_off--> (plain text; zero forms, zero trackers). Do not send source code, API keys, or confidential data.</p>\n\
</section>\n",
        html_escape(&deck.contact_email),
    ));
    out
}

fn render_brand_page(resolver: &UrlResolver, p: &DocPrefix, target: SiteTarget) -> String {
    let tokens = [
        (
            "obsidian-canvas",
            "--srx-bg",
            "swatch--bg-d",
            "#0D1117",
            "swatch--bg-l",
            "#FFFFFF",
            "Canvas surface",
        ),
        (
            "slate-panel",
            "--srx-panel",
            "swatch--panel-d",
            "#161D29",
            "swatch--panel-l",
            "#EEF2F6",
            "Panel and reader surface",
        ),
        (
            "forged-rust",
            "--srx-accent",
            "swatch--accent-d",
            "#EA580C",
            "swatch--accent-l",
            "#C2410C",
            "Primary brand accent",
        ),
        (
            "molten-amber",
            "--srx-warn",
            "swatch--warn-d",
            "#F59E0B",
            "swatch--warn-l",
            "#92400E",
            "Warning and caution signal",
        ),
        (
            "focus-gold",
            "--srx-focus",
            "swatch--focus-d",
            "#FDE68A",
            "swatch--focus-l",
            "#0369A1",
            "2 px keyboard focus ring",
        ),
        (
            "signal-red",
            "--srx-danger",
            "swatch--danger-d",
            "#F87171",
            "swatch--danger-l",
            "#B91C1C",
            "Fail, Blocked, Disqualified",
        ),
        (
            "precision-sky",
            "--srx-info",
            "swatch--info-d",
            "#38BDF8",
            "swatch--info-l",
            "#0369A1",
            "Info and Foundation signal",
        ),
        (
            "verified-green",
            "--srx-ok",
            "swatch--ok-d",
            "#4ADE80",
            "swatch--ok-l",
            "#166534",
            "Pass, Interop, Airgap-Local",
        ),
        (
            "ink-primary",
            "--srx-ink",
            "swatch--ink-d",
            "#F8FAFC",
            "swatch--ink-l",
            "#0F172A",
            "Primary headline ink",
        ),
        (
            "slate-muted",
            "--srx-muted",
            "swatch--muted-d",
            "#94A3B8",
            "swatch--muted-l",
            "#475569",
            "Secondary captions",
        ),
    ];
    let mut s = format!(
        "<div class=\"eyebrow\">{} DESIGN SYSTEM &amp; VISUAL GALLERY</div>\n\
<h1>Brand Kit &amp; 10-Family Trinity Studio</h1>\n\
<p class=\"lead\">Preview every Trinity theme family and the CVD-Safe overlay from <code>brand/tokens.toml</code> (10 symmetric families plus High Contrast, 22 themes, 44 states) strictly on this studio page.</p>\n\
<div class=\"btn-row\"><a class=\"btn btn-primary\" href=\"{}\">Design System Spec {}</a><a class=\"btn\" href=\"{}\">Iconography Spec {}</a><a class=\"btn\" href=\"{}\">Icon System Spec {}</a><a class=\"btn\" href=\"{}\">Font Guide {}</a></div>\n\
<input class=\"filter-input\" type=\"checkbox\" id=\"brand-preview-light\">\
<label class=\"btn\" for=\"brand-preview-light\">Toggle Light / Dark Card Preview</label>\
<div class=\"brand-preview-box\"><strong>Sharbh Preview Card</strong><p>Primary CTA contrast passes WCAG AA/AAA in both modes.</p><span class=\"preview-cta\">Explore Tools</span></div>\n\
<h2>Live 10-Family Trinity Switcher</h2>\n\
<p class=\"muted\">Select any family card below to preview it live across this page, then toggle Light, Auto, or Dark in the header.</p>\n",
        icon("palette"),
        resolver.href(&format!("{}/design-system/", p.guides)),
        icon("arrow-right"),
        resolver.href(&format!("{}/iconography/", p.guides)),
        icon("arrow-right"),
        resolver.href(&format!("{}/icons/", p.guides)),
        icon("arrow-right"),
        resolver.href(&format!("{}/fonts/", p.guides)),
        icon("arrow-right")
    );
    for (idx, &(radio_id, _, _, _, _, _)) in THEME_FAMILIES.iter().enumerate() {
        let checked = if idx == 0 { " checked" } else { "" };
        s.push_str(&format!(
            "<input class=\"theme-radio\" type=\"radio\" name=\"srx-fam\" id=\"{radio_id}\"{checked}>"
        ));
    }
    s.push_str(
        "<input class=\"theme-radio\" type=\"checkbox\" id=\"cvd-safe\">\n<div class=\"grid-5\">\n",
    );
    for &(radio_id, slug, name, subtitle, _, _) in &THEME_FAMILIES[..THEME_FAMILIES.len() - 1] {
        s.push_str(&format!(
            "<label class=\"card family-card\" for=\"{radio_id}\"><span class=\"family-card-head\"><span class=\"theme-dot theme-dot--{slug}\"></span><span>{name}</span></span><span class=\"family-card-sub\">{subtitle}</span></label>\n"
        ));
    }
    s.push_str("</div>\n");
    if let Some(&(hc_id, hc_slug, hc_name, hc_sub, _, _)) = THEME_FAMILIES.last() {
        s.push_str(&format!(
            "<div class=\"a11y-baseline-bar\">\
<label class=\"family-card\" for=\"{hc_id}\"><span class=\"family-card-head\"><span class=\"theme-dot theme-dot--{hc_slug}\"></span><span>{hc_name}</span></span><span class=\"family-card-sub\">{hc_sub}</span></label>\
<label class=\"filter-pill\" for=\"cvd-safe\">Toggle CVD-Safe Overlay</label>\
</div>\n"
        ));
    }
    s.push_str(
        "<h2>Core Token Table</h2>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Token</th><th>CSS Variable</th><th>Dark</th><th>Light</th><th>Role</th></tr></thead><tbody>\n",
    );
    for (name, var, dc, dark, lc, light, role) in tokens {
        s.push_str(&format!(
            "<tr><td><code>{name}</code></td><td><code>{var}</code></td><td class=\"nowrap\"><span class=\"swatch {dc}\"></span><code>{dark}</code></td><td class=\"nowrap\"><span class=\"swatch {lc}\"></span><code>{light}</code></td><td>{role}</td></tr>\n"
        ));
    }
    s.push_str(
        "</tbody></table></div>\n\
<h2>Sharbh Nerd Font Typography</h2>\n\
<p class=\"muted\">First-party clean-room <code>Apache-2.0</code> font suite (14 TrueType variants across Normal UI sans, Mono coding ligatures, and Symbols fallback). Zero web font binaries are bundled (<code>0 B</code> over the wire); install locally with <code>cargo xtask font install</code>.</p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Profile Slug</th><th>Source</th><th>SPDX</th><th>UI Family</th><th>Monospace Family</th></tr></thead><tbody>\n\
<tr><td><code>sharbh-nf</code></td><td><code>first-party-sidecar</code></td><td><code>Apache-2.0</code></td><td><code>Sharbh Nerd Font</code></td><td><code>Sharbh Mono Nerd Font</code></td></tr>\n\
<tr><td><code>sharbh-nf-mono</code></td><td><code>first-party-sidecar</code></td><td><code>Apache-2.0</code></td><td><code>Sharbh Nerd Font</code></td><td><code>Sharbh Mono Nerd Font Mono</code></td></tr>\n\
<tr><td><code>sharbh-go</code></td><td><code>desktop-sidecar</code></td><td><code>BSD-3-Clause</code></td><td><code>Go</code></td><td><code>Go Mono</code></td></tr>\n\
<tr><td><code>system-native</code></td><td><code>os</code></td><td><code>Host OS</code></td><td><code>system-ui</code></td><td><code>ui-monospace</code></td></tr>\n\
</tbody></table></div>\n\
<div class=\"brand-preview-box font-specimen-sans\"><strong>Sharbh Nerd Font — Normal UI Sans</strong><p>Regular, <strong>Bold</strong>, and <em>Italic</em> proportional text with OpenType <code>GDEF</code> + <code>GPOS</code> (<code>kern</code> + <code>mark</code> + <code>mkmk</code>), per-glyph bytecode hinting, <code>1,210</code> / <code>1,229</code> glyphs, and <code>516</code> PUA icons.</p><p><code class=\"font-specimen-mono\">fn main() -&gt; Result&lt;(), Error&gt; { a != b &amp;&amp; c &gt;= d }</code></p><p class=\"muted\">Devanagari <code>GSUB</code> <code>dev2</code>/<code>deva</code> (<code>akhn</code>, <code>rphf</code>, <code>blwf</code>, <code>half</code>, <code>vatu</code>, <code>cjct</code>, <code>pres</code>): शर्भ · धर्म · धर्में · स्वि · अग्नि · प्रत्यङ्गिरा</p></div>\n\
<h2>Sharbh Clean-Room Apache-2.0 Icon System</h2>\n\
<p class=\"muted\">First-party clean-room <code>Apache-2.0</code> icon system (<code>734</code> total icons: <code>55</code> Trinity <code>U+E900..=U+E936</code>, <code>158</code> ADE UI, <code>100</code> File/Folder, and <code>421</code> Nerd v3 in <code>14.8 KiB</code> zero-dependency <code>0.25 px</code> packed vector IR; zero third-party Lucide assets). Preview locally with <code>cargo xtask icons preview</code>.</p>\n\
<div class=\"grid-5\">\n",
    );
    let showcase_icons: &[(&str, &str)] = &[
        ("sharbh-mark", "Trinity"),
        ("sharbh-trishula", "Trinity"),
        ("shulni-lang", "Trinity"),
        ("prangri-gui", "Trinity"),
        ("sharbh-checkpoint", "Trinity"),
        ("git-branch", "ADE UI"),
        ("terminal", "ADE UI"),
        ("shield", "ADE UI"),
        ("palette", "ADE UI"),
        ("sun-moon", "ADE UI"),
        ("file-rust", "File"),
        ("file-shulni", "File"),
        ("folder-src", "Folder"),
        ("file-markdown", "File"),
        ("file-toml", "File"),
    ];
    for &(id, tier) in showcase_icons {
        if let Some(svg) = crate::theme::showcase_icon(id) {
            s.push_str(&format!(
                "<div class=\"icon-tile\">{svg}<div class=\"icon-tile-meta\"><code>{id}</code><span class=\"icon-tile-tier\">{tier}</span></div></div>\n"
            ));
        }
    }
    s.push_str("</div>\n<h2>Brand Asset Gallery</h2>\n<div class=\"grid grid-2\">\n");
    let wide_gallery: &[(&str, &str, &str, bool)] = &[
        (
            "trinity-banner.jpg",
            "Trinity Panoramic Banner",
            "gallery-img--wide",
            true,
        ),
        (
            "social-banner.jpg",
            "Trinity Social Card",
            "gallery-img--wide",
            false,
        ),
        (
            "social-preview.png",
            "GitHub Social Preview",
            "gallery-img--banner",
            false,
        ),
        (
            "hero.jpg",
            "Sharbh Flagship Hero",
            "gallery-img--wide",
            false,
        ),
        ("demo.gif", "Animated Hero Demo", "gallery-img--wide", false),
        (
            "terminal-dark.svg",
            "Terminal Preview",
            "gallery-img--svg",
            false,
        ),
        (
            "topology-dark.svg",
            "Platform Topology",
            "gallery-img--svg",
            false,
        ),
        (
            "budgets-dark.svg",
            "Target Budgets",
            "gallery-img--svg",
            false,
        ),
        (
            "typography-dark.svg",
            "Sharbh Nerd Font Specimen",
            "gallery-img--svg",
            false,
        ),
    ];
    for (file, label, img_cls, full_width) in wide_gallery {
        let url = resolver.asset(&format!("brand/{file}"));
        let (w, h) = brand_asset_dimensions(&format!("brand/{file}"));
        let card_cls = if *full_width {
            "gallery-card gallery-card--full"
        } else {
            "gallery-card"
        };
        s.push_str(&format!(
            "<div class=\"{card_cls}\"><img class=\"{img_cls}\" src=\"{url}\" alt=\"{label}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"><div class=\"gallery-label\"><span>{label}</span><a href=\"{url}\">{file}</a></div></div>\n"
        ));
    }
    s.push_str("</div>\n<h3>Emblems &amp; Marks</h3>\n<div class=\"grid-5\">\n");
    let marks_gallery: &[(&str, &str, &str)] = &[
        ("face.jpg", "Sharbh Face Card", "gallery-img--portrait"),
        ("emblem.jpg", "Sharbh Emblem", "gallery-img--square"),
        ("icon.jpg", "Sharbh App Icon", "gallery-img--square"),
        ("mark.svg", "Sharbh Mark", "gallery-img--square"),
        ("mono.svg", "Sharbh Monochrome", "gallery-img--mono"),
    ];
    for (file, label, img_cls) in marks_gallery {
        let url = resolver.asset(&format!("brand/{file}"));
        let (w, h) = brand_asset_dimensions(&format!("brand/{file}"));
        s.push_str(&format!(
            "<div class=\"gallery-card\"><img class=\"{img_cls}\" src=\"{url}\" alt=\"{label}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"><div class=\"gallery-label\"><span>{label}</span><a href=\"{url}\">{file}</a></div></div>\n"
        ));
    }
    let wm_url = resolver.asset("brand/wordmark.svg");
    s.push_str(&format!(
        "<div class=\"gallery-card\"><div class=\"gallery-img--wm\">{}</div><div class=\"gallery-label\"><span>Sharbh Wordmark</span><a href=\"{wm_url}\">wordmark.svg</a></div></div>\n",
        brand_wordmark_svg()
    ));
    s.push_str("</div>\n<h3>Wallpapers</h3>\n");
    s.push_str(
        "<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Device</th><th>Resolution</th><th>Artwork</th><th>Download</th></tr></thead><tbody>\n",
    );
    let wallpapers: &[(&str, &str, &str, &str)] = &[
        (
            "Desktop (16:9)",
            "2560&times;1440",
            "Trinity Banner v6c",
            "desktop-trinity-2560x1440.jpg",
        ),
        (
            "Desktop (16:9)",
            "2560&times;1440",
            "Sharbh v19",
            "desktop-sharbh-2560x1440.jpg",
        ),
        (
            "Ultrawide (21:9)",
            "3440&times;1440",
            "Trinity Banner v6c",
            "ultrawide-trinity-3440x1440.jpg",
        ),
        (
            "Ultrawide (21:9)",
            "3440&times;1440",
            "Sharbh v19",
            "ultrawide-sharbh-3440x1440.jpg",
        ),
        (
            "Mobile (9:19.5)",
            "1290&times;2796",
            "Trinity Banner v6c",
            "mobile-trinity-1290x2796.jpg",
        ),
        (
            "Mobile (9:19.5)",
            "1290&times;2796",
            "Sharbh v19",
            "mobile-sharbh-1290x2796.jpg",
        ),
    ];
    for (device, res, artwork, file) in wallpapers {
        let link = match target {
            SiteTarget::Website => {
                let url = resolver.asset(&format!("wallpapers/{file}"));
                format!("<a href=\"{url}\" download=\"{file}\">{file}</a>")
            }
            SiteTarget::GhPages => {
                format!(
                    "<a href=\"https://sharbh.dev/assets/wallpapers/{file}\" rel=\"noopener noreferrer\">{file}</a>"
                )
            }
        };
        s.push_str(&format!(
            "<tr><td>{device}</td><td class=\"nowrap\"><code>{res}</code></td><td>{artwork}</td><td>{link}</td></tr>\n"
        ));
    }
    s.push_str("</tbody></table></div>\n");
    s
}
