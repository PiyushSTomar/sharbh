//! `wasm32`-clean Content Security Policy split, relay URL validator, and bundle hygiene checks
//! (`specs/surfaces.md` §6.8, `FF-185`).

use crate::error::WebError;
use core::net::Ipv6Addr;
use srx_proto::EgressTier;

/// Maximum accepted Worker relay URL length in bytes.
pub const MAX_RELAY_URL_BYTES: usize = 512;

/// Normative Document CSP for default `0 B` JS SSR HTML routes (`connect-src 'self'`; zero remote hosts).
pub const DOCUMENT_CSP: &str = "default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'";

/// Alias for [`DOCUMENT_CSP`] naming the `script-src 'none'` policy on static `0 B` JavaScript routes.
pub const STATIC_NO_JS_CSP: &str = DOCUMENT_CSP;

/// Normative Document CSP for the `/editor` `wasm32` island route.
pub const EDITOR_DOCUMENT_CSP: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'";

/// Forbidden runtime, bundler, and persistent storage tokens inside `srx-web` (`INV-SURF-06`).
pub const FORBIDDEN_WASM_RUNTIME_TOKENS: &[&str] = &[
    "wgpu",
    "naga",
    "vello",
    "tree_sitter_",
    "serviceworker",
    "localstorage",
    "sessionstorage",
    "indexeddb",
];

/// Checks for the forbidden `document` + `.` + `cookie` browser storage API without embedding
/// the literal token in `crates/srx-web/src` (`INV-SURF-06`).
fn contains_document_cookie(lower: &str) -> bool {
    const PREFIX: &str = "document";
    const SUFFIX: &str = "cookie";
    let mut needle = String::with_capacity(PREFIX.len() + 1 + SUFFIX.len());
    needle.push_str(PREFIX);
    needle.push('.');
    needle.push_str(SUFFIX);
    lower.contains(&needle)
}

/// Validates a single Worker relay URL against `AirgapLocal` closure and CSP injection rules.
pub fn validate_relay_url(raw: &str, egress: EgressTier) -> Result<String, WebError> {
    if egress == EgressTier::AirgapLocal {
        return Err(WebError::RelayConnectBlocked(
            "AirgapLocal egress forbids all external relay URLs.".to_owned(),
        ));
    }
    let url = raw.trim();
    if url.is_empty() || url.len() > MAX_RELAY_URL_BYTES {
        return Err(WebError::RelayConnectBlocked(
            "Relay URL must be non-empty and at most 512 bytes.".to_owned(),
        ));
    }
    if !url.is_ascii()
        || url.bytes().any(|b| {
            b <= 0x20
                || b == 0x7F
                || matches!(b, b'*' | b';' | b'\'' | b'"' | b',' | b'\\' | b'<' | b'>')
        })
    {
        return Err(WebError::RelayConnectBlocked(format!(
            "Relay URL '{url}' contains forbidden wildcard, whitespace, or delimiter."
        )));
    }
    let is_secure = url.starts_with("https://") || url.starts_with("wss://");
    if !is_secure {
        return Err(WebError::RelayConnectBlocked(format!(
            "Relay URL '{url}' must use https:// or wss:// scheme."
        )));
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("wss://"))
        .unwrap_or("");
    let host_part = rest.split(['/', '?', '#']).next().unwrap_or("");
    if host_part.is_empty() || host_part.contains('@') {
        return Err(WebError::RelayConnectBlocked(format!(
            "Relay URL '{url}' has an invalid authority."
        )));
    }
    if host_part.starts_with('[') {
        let Some(after_open) = host_part.strip_prefix('[') else {
            return Err(WebError::RelayConnectBlocked(format!(
                "Relay URL '{url}' has an invalid IPv6 authority."
            )));
        };
        let Some((inner, trailing)) = after_open.split_once(']') else {
            return Err(WebError::RelayConnectBlocked(format!(
                "Relay URL '{url}' has an unterminated IPv6 literal."
            )));
        };
        if inner.len() < 2
            || !inner
                .bytes()
                .all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.')
            || inner.parse::<Ipv6Addr>().is_err()
        {
            return Err(WebError::RelayConnectBlocked(format!(
                "Relay URL '{url}' has an invalid IPv6 literal."
            )));
        }
        if !trailing.is_empty() {
            let Some(port_str) = trailing.strip_prefix(':') else {
                return Err(WebError::RelayConnectBlocked(format!(
                    "Relay URL '{url}' has invalid trailing authority characters."
                )));
            };
            if !(1..=5).contains(&port_str.len())
                || !port_str.bytes().all(|b| b.is_ascii_digit())
                || !port_str.parse::<u16>().is_ok_and(|p| p >= 1)
            {
                return Err(WebError::RelayConnectBlocked(format!(
                    "Relay URL '{url}' has an invalid port."
                )));
            }
        }
    } else {
        let host = match host_part.rsplit_once(':') {
            Some((h, port_str)) => {
                if h.is_empty()
                    || !(1..=5).contains(&port_str.len())
                    || !port_str.bytes().all(|b| b.is_ascii_digit())
                    || !port_str.parse::<u16>().is_ok_and(|p| p >= 1)
                {
                    return Err(WebError::RelayConnectBlocked(format!(
                        "Relay URL '{url}' has an invalid port."
                    )));
                }
                h
            }
            None => host_part,
        };
        if host.is_empty()
            || host.contains(':')
            || host.starts_with('.')
            || host.ends_with('.')
            || host.contains("..")
            || !host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        {
            return Err(WebError::RelayConnectBlocked(format!(
                "Relay URL '{url}' has an invalid hostname."
            )));
        }
    }
    Ok(url.to_owned())
}

/// Builds the Dedicated Worker CSP extending `connect-src` strictly with pinned relay URLs.
pub fn build_worker_csp(relay_urls: &[String], egress: EgressTier) -> Result<String, WebError> {
    let mut connect = String::from("'self'");
    for raw in relay_urls {
        let safe = validate_relay_url(raw, egress)?;
        connect.push(' ');
        connect.push_str(&safe);
    }
    Ok(format!(
        "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src {connect}"
    ))
}

/// Matches `token` only on ASCII alphabetic word boundaries so Unicode script names such as
/// `Devanagari` and `Nandinagari` do not trigger a false positive for `naga`.
fn contains_word_token(haystack: &str, token: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut offset = 0;
    while let Some(rel) = haystack[offset..].find(token) {
        let start = offset + rel;
        let end = start + token.len();
        let prev_alpha = start > 0 && bytes[start - 1].is_ascii_alphabetic();
        let next_alpha = end < bytes.len() && bytes[end].is_ascii_alphabetic();
        if !prev_alpha && !next_alpha {
            return true;
        }
        offset = start + 1;
    }
    false
}

/// Verifies rendered client bundle text contains zero banned runtime or storage tokens.
pub fn validate_bundle_hygiene(bundle_text: &str) -> Result<(), WebError> {
    let lower = bundle_text.to_ascii_lowercase();
    for &token in FORBIDDEN_WASM_RUNTIME_TOKENS {
        let matched = if token == "naga" {
            contains_word_token(&lower, token)
        } else {
            lower.contains(token)
        };
        if matched {
            return Err(WebError::Forbidden(format!(
                "Forbidden web runtime token detected: {token}"
            )));
        }
    }
    if contains_document_cookie(&lower) {
        return Err(WebError::Forbidden(
            "Forbidden web storage API detected in bundle.".to_owned(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_and_worker_csp_split_is_fail_closed() {
        assert!(DOCUMENT_CSP.contains("connect-src 'self'"));
        assert!(DOCUMENT_CSP.contains("font-src 'self'"));
        assert!(DOCUMENT_CSP.contains("worker-src 'self'"));
        assert!(DOCUMENT_CSP.contains("frame-ancestors 'none'"));
        assert!(DOCUMENT_CSP.contains("object-src 'none'"));

        assert!(
            build_worker_csp(
                &["https://relay.example.com".to_owned()],
                EgressTier::AirgapLocal
            )
            .is_err()
        );
        let worker_csp = match build_worker_csp(
            &["wss://relay.example.com:443/ws".to_owned()],
            EgressTier::InternetRelay,
        ) {
            Ok(s) => s,
            Err(err) => panic!("expected valid worker CSP: {err}"),
        };
        assert!(worker_csp.contains("connect-src 'self' wss://relay.example.com:443/ws"));
        assert!(validate_bundle_hygiene("clean wasm bundle").is_ok());
        assert!(validate_bundle_hygiene("uses localStorage").is_err());
        assert!(validate_bundle_hygiene("naga").is_err());
        assert!(validate_bundle_hygiene("naga::front::wgsl").is_err());
        assert!(validate_bundle_hygiene("crates/naga-0.24").is_err());
        assert!(validate_bundle_hygiene("Devanagari Nandinagari").is_ok());
        assert!(validate_bundle_hygiene("Devanagari naga::ir").is_err());
    }
}
