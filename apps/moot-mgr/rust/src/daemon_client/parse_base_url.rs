/// Parse a `http://host:port` URL into a `(host, port)` pair.
///
/// Only HTTP (not HTTPS); the daemon is loopback-only. `None` on any parse failure.
/// `resolved_addr` falls back on `None`; an explicit per-instance base degrades (`manager/daemon_addr.rs`).
pub fn parse_base_url(url: &str) -> Option<(String, u16)> {
    let rest = url.strip_prefix("http://")?;
    // Drop any trailing path component (e.g. "http://127.0.0.1:4242/foo").
    let hostport = rest.split('/').next()?;
    // Split host:port.  IPv4 only — the daemon binds loopback.
    let (host, port_str) = hostport.rsplit_once(':')?;
    let port: u16 = port_str.parse().ok()?;
    if host.is_empty() || port == 0 {
        return None;
    }
    Some((host.to_string(), port))
}
