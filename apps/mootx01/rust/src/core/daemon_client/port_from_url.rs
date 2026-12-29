//! The port of a loopback daemon URL.

/// Parse "http://127.0.0.1:4242" → port. Only loopback HTTP URLs are
/// supported; non-loopback hosts are rejected so the proxy and stdio bridge
/// cannot be directed to a remote server. Fails closed on any other host.
pub fn port_from_url(url: &str) -> Option<u16> {
    let rest = url.strip_prefix("http://")?;
    let hostport = rest.split('/').next()?;
    // Split host and port on the last ':'. IPv6 hosts in brackets
    // ("[::1]") also contain colons; the last ':' is the port separator.
    let (host_raw, port_str) = hostport.rsplit_once(':')?;
    let host = host_raw.trim_matches(|c| c == '[' || c == ']');
    // Enforce loopback: only 127.0.0.1, localhost, and ::1 are permitted.
    if !matches!(host, "127.0.0.1" | "localhost" | "::1") {
        return None;
    }
    port_str.parse().ok()
}

#[cfg(test)]
#[path = "port_from_url_tests.rs"]
mod tests;
