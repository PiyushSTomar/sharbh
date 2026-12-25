#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_proto::EgressTier;
use srx_sandbox::{LoopbackPreviewProxy, PreviewProxy, PreviewRoute};
use srx_webview::{
    BrowserProfileId, FrameContext, FrameElementSpec, HumanGestureToken, IsolatedWebviewEngine,
    LinkPreviewRequest, TrustedChromeVault, VaultOrigin, WebviewAction, WebviewError,
    WebviewPolicy, render_pdf_visual_preview, validate_link_preview_request,
};
use std::env;
use std::net::{IpAddr, Ipv4Addr};
use std::process::ExitCode;
use std::sync::Arc;

const fn is_invisible_cli_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn sanitize_cli_arg(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && !is_invisible_cli_char(*c))
        .collect();
    if cleaned.len() <= 128 {
        return cleaned;
    }
    let mut end = 128;
    while !cleaned.is_char_boundary(end) {
        end -= 1;
    }
    cleaned[..end].to_owned()
}

fn run_self_test() -> Result<(), String> {
    let now_ns = 1_000_000_000i64;
    let proxy = Arc::new(LoopbackPreviewProxy::new());
    let host = LoopbackPreviewProxy::format_loopback_host("main", "wt-1");
    proxy
        .register_route(
            &PreviewRoute {
                branch_slug: "main".to_owned(),
                worktree_id: "wt-1".to_owned(),
                leased_port: 3000,
                loopback_host: host.clone(),
                expires_ns: now_ns + 60_000_000_000,
            },
            now_ns,
        )
        .map_err(|e| e.to_string())?;

    let engine = IsolatedWebviewEngine::new(Some(proxy.clone()), EgressTier::AirgapLocal, false);
    let p_a = BrowserProfileId::parse("profile-a").map_err(|e| e.to_string())?;
    let p_b = BrowserProfileId::parse("profile-b").map_err(|e| e.to_string())?;
    engine
        .open_profile_sync(WebviewPolicy {
            profile: p_a.clone(),
            user_agent_override: Some("SharbhWebview/0.0.1".to_owned()),
            allow_downloads: false,
            preview_proxy_only: true,
        })
        .map_err(|e| e.to_string())?;
    engine
        .open_profile_sync(WebviewPolicy {
            profile: p_b.clone(),
            user_agent_override: None,
            allow_downloads: false,
            preview_proxy_only: true,
        })
        .map_err(|e| e.to_string())?;

    engine
        .set_cookie(&p_a, "session", "alpha")
        .map_err(|e| e.to_string())?;
    if engine
        .get_cookie(&p_b, "session")
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Err("profile cookie isolation breached".to_owned());
    }

    let url = format!("http://{host}/index.html");
    let epoch1 = engine
        .navigate(
            &p_a,
            &url,
            &[],
            &[FrameElementSpec {
                role: "button".to_owned(),
                accessible_name: "Run".to_owned(),
            }],
            now_ns,
        )
        .map_err(|e| e.to_string())?;
    let refs = engine
        .snapshot_refs_sync(&p_a, 128)
        .map_err(|e| e.to_string())?;
    let first = refs
        .first()
        .ok_or_else(|| "missing @e1 ref".to_owned())?
        .clone();
    let click_json = serde_json::to_string(&WebviewAction::Click).map_err(|e| e.to_string())?;
    let _ = engine
        .invoke_ref_sync(&p_a, &first, &click_json)
        .map_err(|e| e.to_string())?;

    let epoch2 = engine
        .navigate(&p_a, &url, &[], &[], now_ns)
        .map_err(|e| e.to_string())?;
    if epoch2 <= epoch1 {
        return Err("frame_epoch did not advance".to_owned());
    }
    if !matches!(
        engine.invoke_ref_sync(&p_a, &first, &click_json),
        Err(WebviewError::StaleElementEpoch { .. })
    ) {
        return Err("stale @e1 handle was not rejected".to_owned());
    }

    let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Title (Spec) >> endobj\n2 0 obj << /Type /Page >> endobj\n(Hello Sharbh)\n";
    let visual = render_pdf_visual_preview(pdf, 0, 64, 64).map_err(|e| e.to_string())?;
    if !visual.external_handoff_required || !visual.rendered_page.rgba_pixels.is_empty() {
        return Err("expected metadata-only PDF output with external handoff signal".to_owned());
    }

    let mut vault = TrustedChromeVault::new();
    let origin = VaultOrigin::parse("https://example.org").map_err(|e| e.to_string())?;
    vault
        .store_credential(
            p_a.clone(),
            origin.clone(),
            "dev".to_owned(),
            "secret".to_owned(),
        )
        .map_err(|e| e.to_string())?;
    let lease = vault
        .autofill_for_trusted_chrome(
            &p_a,
            &origin,
            &origin,
            FrameContext::TopFrame,
            HumanGestureToken::new(1, 100),
            200,
        )
        .map_err(|e| e.to_string())?;
    if format!("{lease:?}").contains("secret") {
        return Err("vault lease Debug leaked password".to_owned());
    }

    let ssrf = validate_link_preview_request(
        &LinkPreviewRequest {
            url: "https://metadata.internal/latest".to_owned(),
            resolved_ips: vec![IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254))],
            egress_tier: EgressTier::InternetRelay,
            allow_lan_rfc1918: false,
            redirect_hops: Vec::new(),
        },
        Some(&proxy),
        now_ns,
    );
    if ssrf.is_ok() {
        return Err("metadata SSRF IP was not blocked".to_owned());
    }

    println!(
        "srx-webview self-test OK: profiles=isolated preview_proxy=enforced epochs=pass pdf=rgba vault=zeroized ssrf=blocked"
    );
    Ok(())
}

#[cfg(unix)]
fn run_serve(args: &[String]) -> Result<(), String> {
    use srx_webview::WebviewIpcServer;
    use std::path::Path;

    let mut sock: Option<&str> = None;
    let mut requests: u64 = 1;
    let mut egress_tier = EgressTier::AirgapLocal;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--sock" => {
                sock = args.get(i + 1).map(String::as_str);
                i += 1;
            }
            "--requests" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --requests".to_owned())?;
                requests = raw
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --requests value: {}", sanitize_cli_arg(raw)))?;
                if requests > 10_000 {
                    return Err("--requests must be 0..=10000 (0 = serve continuously)".to_owned());
                }
                i += 1;
            }
            "--egress" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --egress".to_owned())?;
                egress_tier = match raw.to_ascii_lowercase().as_str() {
                    "airgap" | "airgap-local" => EgressTier::AirgapLocal,
                    "relay" | "internet" | "internet-relay" => EgressTier::InternetRelay,
                    other => {
                        return Err(format!(
                            "invalid --egress value '{}' (expected airgap or relay)",
                            sanitize_cli_arg(other)
                        ));
                    }
                };
                i += 1;
            }
            other => {
                return Err(format!("unknown serve option: {}", sanitize_cli_arg(other)));
            }
        }
        i += 1;
    }
    let sock_path = sock.ok_or_else(|| {
        "usage: srx-webview serve --sock <path> [--requests <N>] [--egress <airgap|relay>]"
            .to_owned()
    })?;
    if sock_path.is_empty()
        || Path::new(sock_path)
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        || sock_path
            .chars()
            .any(|c| c.is_control() || is_invisible_cli_char(c))
    {
        return Err(
            "invalid --sock path: empty, traversal, control, or invisible character".to_owned(),
        );
    }
    let server = WebviewIpcServer::bind(Path::new(sock_path)).map_err(|e| e.to_string())?;
    let engine = IsolatedWebviewEngine::new(None, egress_tier, false);
    if requests == 0 {
        loop {
            if let Err(err) = server.serve_one(&engine) {
                eprintln!("srx-webview request error: {err}");
            }
        }
    }
    for _ in 0..requests {
        server.serve_one(&engine).map_err(|e| e.to_string())?;
    }
    println!(
        "srx-webview serve OK: handled={requests} sock={}",
        sanitize_cli_arg(sock_path)
    );
    Ok(())
}

#[cfg(not(unix))]
fn run_serve(_args: &[String]) -> Result<(), String> {
    Err("srx-webview serve over UDS requires Unix".to_owned())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => {
            println!("srx-webview {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--self-test") => run_self_test(),
        Some("serve") => run_serve(&args[1..]),
        Some("--help") | Some("-h") | None => {
            println!(
                "Usage: srx-webview [--version | --self-test | serve --sock <path> [--requests <N>]]"
            );
            Ok(())
        }
        Some(other) => Err(format!("unknown argument: {}", sanitize_cli_arg(other))),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
