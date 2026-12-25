#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Strict RFC-3986 relay-authority and SSRF validator shared across `srxd`, `srx-collab`, and `srx-ui`.

use std::net::IpAddr;

/// Maximum accepted relay URL byte length.
pub const MAX_RELAY_URL_BYTES: usize = 2_048;

const FORBIDDEN_CLOUD_HOSTS: &[&str] = &["delta.dev", "zed.dev", "zed.industries"];

/// Validated self-hosted relay endpoint components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedRelayUrl {
    pub scheme: String,
    pub host: String,
    pub port: Option<u16>,
    pub canonical_url: String,
}

/// Reason a candidate relay URL was refused by [`validate_relay_authority`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RelayAuthorityError {
    #[error("relay URL must be 1..={MAX_RELAY_URL_BYTES} bytes")]
    EmptyOrTooLong,
    #[error("relay URL contains whitespace, control, BiDi, or disallowed delimiter characters")]
    ForbiddenCharacters,
    #[error("relay URL must use https:// or wss://")]
    UnsupportedScheme,
    #[error("invalid or credentialed relay authority")]
    InvalidAuthority,
    #[error("proprietary Zed/Delta Cloud endpoints are refused")]
    ForbiddenCloudHost,
    #[error("loopback, private, link-local, or reserved IP relay hosts are refused")]
    ForbiddenIpOrLoopback,
    #[error("invalid relay hostname")]
    InvalidHost,
}

fn is_forbidden_ipv4(ip: std::net::Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || (o[0] == 100 && (o[1] & 0xC0) == 64) // CGNAT 100.64.0.0/10
        || (o[0] == 192 && o[1] == 0 && o[2] == 0) // IETF Protocol Assignments 192.0.0.0/24
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_broadcast()
        || o[0] >= 240 // Reserved 240.0.0.0/4
}

/// Returns `true` if `ip` falls in loopback, private, CGNAT, link-local, ULA, multicast, or reserved space.
pub fn is_forbidden_relay_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_ipv4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_forbidden_ipv4(mapped);
            }
            let s = v6.segments();
            v6.is_unspecified()
                || v6.is_loopback()
                || (s[0] & 0xFE00) == 0xFC00 // ULA fc00::/7
                || (s[0] & 0xFFC0) == 0xFE80 // Link-local fe80::/10
                || v6.is_multicast()
        }
    }
}

fn is_valid_hostname(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 || host.starts_with('.') {
        return false;
    }
    host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

/// Validates a self-hosted relay URL (`https://` or `wss://`), refusing proprietary cloud hosts,
/// credentials, percent-encoded authorities, loopback, private, link-local, and SSRF IP literals.
pub fn validate_relay_authority(raw: &str) -> Result<ValidatedRelayUrl, RelayAuthorityError> {
    if raw.is_empty() || raw.len() > MAX_RELAY_URL_BYTES {
        return Err(RelayAuthorityError::EmptyOrTooLong);
    }
    if raw.chars().any(|c| {
        c.is_whitespace()
            || c.is_control()
            || crate::is_invisible_format(c)
            || matches!(c, '\\' | '?' | '#' | '&')
    }) {
        return Err(RelayAuthorityError::ForbiddenCharacters);
    }
    let Some((scheme_raw, rest)) = raw.split_once("://") else {
        return Err(RelayAuthorityError::UnsupportedScheme);
    };
    let scheme = scheme_raw.to_ascii_lowercase();
    if scheme != "https" && scheme != "wss" {
        return Err(RelayAuthorityError::UnsupportedScheme);
    }
    let (authority, path_suffix) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };
    if authority.is_empty() || authority.contains('@') || authority.contains('%') {
        return Err(RelayAuthorityError::InvalidAuthority);
    }

    let (host_raw, port, is_bracketed_v6) = if let Some(after_open) = authority.strip_prefix('[') {
        let Some((v6_str, trailing)) = after_open.split_once(']') else {
            return Err(RelayAuthorityError::InvalidAuthority);
        };
        let port = if trailing.is_empty() {
            None
        } else {
            let Some(port_str) = trailing.strip_prefix(':') else {
                return Err(RelayAuthorityError::InvalidAuthority);
            };
            if port_str.is_empty() || !port_str.bytes().all(|b| b.is_ascii_digit()) {
                return Err(RelayAuthorityError::InvalidAuthority);
            }
            let p = port_str
                .parse::<u16>()
                .ok()
                .filter(|&p| p > 0)
                .ok_or(RelayAuthorityError::InvalidAuthority)?;
            Some(p)
        };
        (v6_str, port, true)
    } else {
        match authority.split_once(':') {
            Some((h, port_str)) => {
                if h.is_empty()
                    || port_str.contains(':')
                    || port_str.is_empty()
                    || !port_str.bytes().all(|b| b.is_ascii_digit())
                {
                    return Err(RelayAuthorityError::InvalidAuthority);
                }
                let p = port_str
                    .parse::<u16>()
                    .ok()
                    .filter(|&p| p > 0)
                    .ok_or(RelayAuthorityError::InvalidAuthority)?;
                (h, Some(p), false)
            }
            None => (authority, None, false),
        }
    };

    let host = host_raw.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        return Err(RelayAuthorityError::InvalidHost);
    }

    if FORBIDDEN_CLOUD_HOSTS
        .iter()
        .any(|cloud| host == *cloud || host.ends_with(&format!(".{cloud}")))
    {
        return Err(RelayAuthorityError::ForbiddenCloudHost);
    }

    if host == "localhost" || host.ends_with(".localhost") {
        return Err(RelayAuthorityError::ForbiddenIpOrLoopback);
    }

    if is_bracketed_v6 {
        let v6 = host
            .parse::<std::net::Ipv6Addr>()
            .map_err(|_| RelayAuthorityError::InvalidHost)?;
        if is_forbidden_relay_ip(IpAddr::V6(v6)) {
            return Err(RelayAuthorityError::ForbiddenIpOrLoopback);
        }
    } else if let Ok(v4) = host.parse::<std::net::Ipv4Addr>() {
        if is_forbidden_relay_ip(IpAddr::V4(v4)) {
            return Err(RelayAuthorityError::ForbiddenIpOrLoopback);
        }
    } else if !is_valid_hostname(&host) {
        return Err(RelayAuthorityError::InvalidHost);
    }

    let formatted_host = if is_bracketed_v6 {
        format!("[{host}]")
    } else {
        host.clone()
    };
    let canonical_url = match port {
        Some(p) => format!("{scheme}://{formatted_host}:{p}{path_suffix}"),
        None => format!("{scheme}://{formatted_host}{path_suffix}"),
    };

    Ok(ValidatedRelayUrl {
        scheme,
        host,
        port,
        canonical_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_https_and_wss_relays() -> Result<(), RelayAuthorityError> {
        let a = validate_relay_authority("https://relay.example.org:8443/v1")?;
        assert_eq!(a.scheme, "https");
        assert_eq!(a.host, "relay.example.org");
        assert_eq!(a.port, Some(8443));
        assert_eq!(a.canonical_url, "https://relay.example.org:8443/v1");

        let b = validate_relay_authority("wss://relay.sharbh.local/p2p")?;
        assert_eq!(b.scheme, "wss");
        assert_eq!(b.host, "relay.sharbh.local");
        assert_eq!(b.port, None);
        assert_eq!(b.canonical_url, "wss://relay.sharbh.local/p2p");
        Ok(())
    }

    #[test]
    fn rejects_cloud_hosts_ssrf_ips_schemes_userinfo_and_bidi() {
        for bad in [
            "",
            "http://relay.example.org/p2p",
            "javascript:alert(1)",
            "https://delta.dev",
            "https://sub.delta.dev/relay",
            "https://delta.dev./relay",
            "https://zed.dev",
            "wss://collab.zed.dev/ws",
            "https://api.zed.industries",
            "https://collab.zed\u{200B}.dev/ws",
            "https://user:pass@relay.example.org/p2p",
            "https://ok@delta.dev/relay",
            "https://relay.example.org?x=1",
            "https://relay.example.org#x",
            "https://relay.example.org&inject=1",
            "https:///empty",
            "https://localhost/relay",
            "https://foo.localhost/relay",
            "https://0.0.0.0/relay",
            "https://127.0.0.1:8080/relay",
            "http://127.0.0.1:8080/relay",
            "http://[::1]:8080/relay",
            "https://[::1]:8080/relay",
            "https://10.0.0.1/relay",
            "https://172.16.0.1/relay",
            "https://192.168.1.1/relay",
            "https://100.64.0.1/relay",
            "https://169.254.169.254/latest/meta-data",
            "https://[fc00::1]/relay",
            "https://[fe80::1]/relay",
            "https://[::ffff:169.254.169.254]/relay",
            "https://[::ffff:127.0.0.1]/relay",
            "https://192.0.0.1/relay",
            "https://240.0.0.1/relay",
            "https://relay%2eexample.org/p2p",
            "https://-bad.example.org/p2p",
            "https://relay.example.org:0/p2p",
        ] {
            assert!(
                validate_relay_authority(bad).is_err(),
                "expected rejection for {bad:?}"
            );
        }
    }
}
