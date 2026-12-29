use super::ValidatedLoopbackUrl;

/// Validate a `--http` override as a loopback-only HTTP URL.
///
/// Accepts exactly `http://127.0.0.1`, `http://localhost`, and
/// `http://[::1]`, with an optional port and an optional path. Portless URLs
/// are accepted here because the security boundary is the host, not the port.
/// `daemon_client::port_from_url` rejects portless URLs (it requires a colon
/// after the host) and is therefore NOT reused for this guard.
///
/// A port that IS given must be a real TCP port (1…65535) — see
/// `parse_explicit_port` below for why present-but-invalid rejects the URL
/// rather than degrading to portless.
///
/// Everything else — other hosts, https, non-http schemes, 0.0.0.0,
/// unparseable strings — returns None and the caller exits 64 WITHOUT
/// constructing any request (fails CLOSED).
///
/// PATH: this function still parses and retains `path_suffix`, and its
/// callers must reject a non-root path themselves. `resolve_transport` — the
/// only caller — does exactly that. The restriction lives there rather than
/// here because the tests pin this function's path-accepting behaviour and the
/// attribution semantics built on `path_suffix`.
pub fn validate_loopback_http(s: &str) -> Option<ValidatedLoopbackUrl> {
    // Must start with http:// — rejects https and all other schemes.
    let rest = s.strip_prefix("http://")?;
    // Authority = everything before the first '/' (or end of string).
    let authority = rest.split('/').next().unwrap_or("");
    // Extract host and port, handling IPv6 bracket notation [::1].
    // host_bracketed includes brackets for IPv6 so it can be used verbatim
    // when reassembling the URL in endpoint_with_port.
    // Parse an EXPLICIT port strictly. Absent stays portless; present-but-invalid
    // (out of range, or 0, which no listener can hold) rejects the whole URL with
    // exit 64. Folding both cases into None would silently retarget the request
    // at the resolved daemon port.
    fn parse_explicit_port(text: &str) -> Option<u16> {
        match text.parse::<u16>() {
            Ok(p) if p >= 1 => Some(p),
            _ => None,
        }
    }

    let (host, host_bracketed, explicit_port) = if authority.starts_with('[') {
        // IPv6 bracketed form: "[::1]" or "[::1]:port"
        let close = authority.find(']')?;
        let host = &authority[1..close];
        let rest_after = &authority[close + 1..];
        let port = if let Some(p) = rest_after.strip_prefix(':') {
            Some(parse_explicit_port(p)?)
        } else {
            None
        };
        (host, format!("[{host}]"), port)
    } else {
        // IPv4 / hostname: "host" or "host:port"
        match authority.rsplit_once(':') {
            Some((h, p)) => (h, h.to_string(), Some(parse_explicit_port(p)?)),
            None => (authority, authority.to_string(), None),
        }
    };
    // Enforce loopback: only 127.0.0.1, localhost, and ::1 are permitted.
    // 0.0.0.0 and any other host are rejected.
    match host {
        "127.0.0.1" | "localhost" | "::1" => {}
        _ => return None,
    }
    // Path: everything after "http://{authority}", trailing slash stripped.
    // A bare "/" becomes "" (no path component); "/x/" becomes "/x".
    let authority_end = "http://".len() + authority.len();
    let path_raw = &s[authority_end..];
    let path_suffix = if path_raw == "/" {
        String::new()
    } else if path_raw.ends_with('/') {
        path_raw[..path_raw.len() - 1].to_string()
    } else {
        path_raw.to_string()
    };
    Some(ValidatedLoopbackUrl { host_bracketed, explicit_port, path_suffix })
}
