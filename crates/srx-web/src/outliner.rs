//! Zero-storage SSR Outliner views and sandboxed asset guards (`FF-185`, `design/outliner.md` Wave 3).
//!
//! All SSR routes render strictly `0 B JS` HTML obeying `DOCUMENT_CSP` (`script-src 'none'`),
//! zero `localStorage`/`indexedDB`/`ServiceWorker`, and HTML-escape every untrusted string.

use crate::error::WebError;
use srx_kit::NeighborTreeModel;
use srx_proto::{GraphBacklinksResp, GraphPageListResp, GraphQueryResp, GraphStatusResp};

/// Maximum input bytes permitted for sandboxed Outliner asset serving (`10 MiB`).
pub const MAX_WEB_OUTLINER_ASSET_BYTES: usize = 10 * 1024 * 1024;

/// Escapes HTML special characters to prevent markup injection.
fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}

fn ssr_shell(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{} — Sharbh Outliner</title></head><body><header><nav><a href=\"/notes\">Notes</a> · <a href=\"/journal\">Journal</a> · <a href=\"/agenda\">Agenda</a> · <a href=\"/neighbors\">Neighbors</a> · <a href=\"/outliner\">Editor</a></nav></header><main>{}</main></body></html>",
        html_escape(title),
        body
    )
}

/// Renders the `0 B JS` SSR `/notes` page catalog (`DOCUMENT_CSP`).
pub fn render_notes_page(pages: &GraphPageListResp, status: Option<&GraphStatusResp>) -> String {
    let mut body = String::from("<h1>Notes</h1>");
    if let Some(st) = status {
        body.push_str(&format!(
            "<p data-graph-rev=\"{}\">{} pages · {} blocks · bullet {} · prose {} · worker {}</p>",
            st.graph_rev,
            st.page_count,
            st.block_count,
            st.bullet_page_count,
            st.prose_page_count,
            if st.worker_active {
                "active"
            } else {
                "dormant"
            }
        ));
    } else {
        body.push_str("<p>Graph worker dormant (0 B browser storage).</p>");
    }
    body.push_str("<ul>");
    for page in &pages.pages {
        let grammar = if page.grammar == 0 { "bullet" } else { "prose" };
        body.push_str(&format!(
            "<li><a href=\"/journal?path={}\">{}</a> <small>({})</small></li>",
            html_escape(&page.rel_path),
            html_escape(&page.title),
            grammar
        ));
    }
    if pages.pages.is_empty() {
        body.push_str("<li>No indexed pages in this vault.</li>");
    }
    body.push_str("</ul>");
    ssr_shell("Notes", &body)
}

/// Renders the `0 B JS` SSR `/journal` view with optional linked/unlinked backlinks.
pub fn render_journal_page(
    rel_path: &str,
    markdown: &str,
    backlinks: Option<&GraphBacklinksResp>,
) -> String {
    let mut body = format!(
        "<h1>{}</h1><pre>{}</pre>",
        html_escape(rel_path),
        html_escape(markdown)
    );
    if let Some(bl) = backlinks {
        body.push_str(&format!(
            "<section><h2>Backlinks ({})</h2><ul>",
            bl.hits.len()
        ));
        for hit in &bl.hits {
            let kind = if hit.linked { "linked" } else { "unlinked" };
            body.push_str(&format!(
                "<li><strong>{}</strong> [{}]: {}</li>",
                html_escape(&hit.src_slug),
                kind,
                html_escape(&hit.snippet_redacted)
            ));
        }
        body.push_str("</ul></section>");
    }
    ssr_shell(rel_path, &body)
}

/// Renders the `0 B JS` SSR `/agenda` flat query view (`DOCUMENT_CSP`).
pub fn render_agenda_page(query: &GraphQueryResp) -> String {
    let mut body = String::from("<h1>Agenda</h1>");
    if let Some(diag) = &query.diagnostic {
        body.push_str(&format!(
            "<p role=\"alert\">[{}] {}</p>",
            html_escape(&diag.code),
            html_escape(&diag.message)
        ));
    }
    body.push_str("<ul>");
    for row in &query.rows {
        let state = row.task_state.as_deref().unwrap_or("NOTE");
        body.push_str(&format!(
            "<li><strong>{}</strong> · {} — {}</li>",
            html_escape(state),
            html_escape(&row.slug),
            html_escape(&row.body_redacted)
        ));
    }
    if query.rows.is_empty() {
        body.push_str("<li>No matching tasks.</li>");
    }
    body.push_str("</ul>");
    ssr_shell("Agenda", &body)
}

/// Renders the `0 B JS` SSR `/neighbors` 1–2 hop explorer tree (`DOCUMENT_CSP`).
pub fn render_neighbors_page(model: &NeighborTreeModel) -> String {
    let mut body = format!(
        "<h1>Neighbors: {}</h1><p>Depth: {} hop(s) · {} node(s) · {} edge(s)</p><ul>",
        html_escape(&model.center_slug),
        model.max_depth,
        model.nodes.len(),
        model.edges.len()
    );
    for node in &model.nodes {
        body.push_str(&format!(
            "<li>h{} <strong>{}</strong> ({})</li>",
            node.hop,
            html_escape(&node.title),
            html_escape(&node.slug)
        ));
    }
    body.push_str("</ul>");
    ssr_shell("Neighbors", &body)
}

/// Renders the opt-in `/outliner` shell paired with `EDITOR_DOCUMENT_CSP` (0 B storage).
pub fn render_outliner_island_page(rel_path: &str) -> String {
    let body = format!(
        "<h1>Outliner Editor</h1><p>Target: {}</p><p>Zero persistent browser storage (FF-185).</p>",
        html_escape(rel_path)
    );
    ssr_shell("Outliner Editor", &body)
}

/// Validates a sandboxed Outliner media asset (`<= 10 MiB`, no `.svg`/`.svgz`, safe vault path).
///
/// Returns the verified MIME type suitable for serving with `Content-Security-Policy: sandbox`
/// and `X-Content-Type-Options: nosniff`.
pub fn validate_web_outliner_asset(rel_path: &str, bytes: &[u8]) -> Result<&'static str, WebError> {
    if !srx_policy::is_safe_vault_rel_path(rel_path) {
        return Err(WebError::Forbidden(
            "Unsafe vault asset path rejected.".to_owned(),
        ));
    }
    let lower = rel_path.trim().to_ascii_lowercase();
    if lower.ends_with(".svg") || lower.ends_with(".svgz") {
        return Err(WebError::BadRequest(
            "SVG embeds are disabled in v0.1.0 outliner.".to_owned(),
        ));
    }
    if bytes.len() > MAX_WEB_OUTLINER_ASSET_BYTES {
        return Err(WebError::BadRequest(
            "Asset exceeds 10 MiB limit.".to_owned(),
        ));
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(64)]).to_ascii_lowercase();
    if head.contains("<svg") {
        return Err(WebError::BadRequest(
            "SVG payloads are disabled in v0.1.0 outliner.".to_owned(),
        ));
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Ok("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        Ok("image/jpeg")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Ok("image/webp")
    } else {
        Err(WebError::BadRequest(
            "Unsupported outliner asset format.".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::{GraphPageSummary, GraphQueryRow, TrustRank};

    fn assert_zero_js_zero_storage(html: &str) {
        let lower = html.to_ascii_lowercase();
        assert!(!lower.contains("<script"), "SSR must emit zero <script>");
        assert!(!lower.contains("localstorage"));
        assert!(!lower.contains("indexeddb"));
        assert!(!lower.contains("serviceworker"));
    }

    #[test]
    fn ssr_pages_escape_markup_and_emit_zero_js_or_storage() {
        let pages = GraphPageListResp {
            graph_rev: 3,
            pages: vec![GraphPageSummary {
                slug: "xss".to_owned(),
                title: "<script>alert(1)</script>".to_owned(),
                namespace: None,
                grammar: 0,
                rel_path: "pages/xss.md".to_owned(),
                trust_rank: TrustRank::RepoUnverified,
                blake3: [0u8; 32],
            }],
            next_cursor: None,
            has_more: false,
            cas_overflow_digest: None,
        };
        let notes = render_notes_page(&pages, None);
        assert_zero_js_zero_storage(&notes);
        assert!(notes.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));

        let journal = render_journal_page("journals/today.md", "- <img src=x onerror=1>", None);
        assert_zero_js_zero_storage(&journal);
        assert!(journal.contains("&lt;img src=x onerror=1&gt;"));

        let agenda = render_agenda_page(&GraphQueryResp {
            graph_rev: 1,
            rows: vec![GraphQueryRow {
                slug: "daily".to_owned(),
                rel_path: "journals/today.md".to_owned(),
                ord: 0,
                body_redacted: "Ship <b>web</b>".to_owned(),
                task_state: Some("TODO".to_owned()),
                priority: Some(1),
                due_ns: None,
                trust_rank: TrustRank::OperatorSigned,
            }],
            next_cursor: None,
            has_more: false,
            cas_overflow_digest: None,
            diagnostic: None,
        });
        assert_zero_js_zero_storage(&agenda);
        assert!(agenda.contains("Ship &lt;b&gt;web&lt;/b&gt;"));

        let neighbors = render_neighbors_page(&NeighborTreeModel {
            center_slug: "alpha".to_owned(),
            max_depth: 1,
            nodes: Vec::new(),
            edges: Vec::new(),
            truncated: false,
        });
        assert_zero_js_zero_storage(&neighbors);

        let island = render_outliner_island_page("journals/today.md");
        assert_zero_js_zero_storage(&island);
    }

    #[test]
    fn asset_guard_rejects_svg_traversal_and_accepts_png() {
        assert!(validate_web_outliner_asset("../escape.png", b"\x89PNG\r\n\x1a\n").is_err());
        assert!(validate_web_outliner_asset("assets/a.svg", b"<svg></svg>").is_err());
        assert!(validate_web_outliner_asset("assets/a.png", b"<svg xmlns='x'/>").is_err());
        assert_eq!(
            validate_web_outliner_asset("assets/ok.png", b"\x89PNG\r\n\x1a\n\x00").ok(),
            Some("image/png")
        );
    }
}
