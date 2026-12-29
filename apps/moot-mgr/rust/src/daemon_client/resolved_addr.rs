use super::parse_base_url;
use super::parse_port_file_contents::parse_port_file_contents;

/// Resolve the daemon's `(host, port)`.
///
/// Priority: explicit `ARIA_MCP_API_BASE` override → the port the daemon actually
/// bound, read from `daemon.port` in the configuration directory
/// (`resident_host::daemon_port_file_path`) → `127.0.0.1:4242`. Reading the real
/// port matters because the daemon hunts
/// upward off 4242 with `--http auto`, so a hardcoded 4242 misses it and the
/// console never connects.
pub fn resolved_addr() -> (String, u16) {
    if let Some(addr) = std::env::var("ARIA_MCP_API_BASE")
        .ok()
        .as_deref()
        .and_then(parse_base_url)
    {
        return addr;
    }
    if let Some(port) = read_daemon_port() {
        return ("127.0.0.1".to_string(), port);
    }
    ("127.0.0.1".to_string(), 4242)
}

/// Read the daemon's bound port from `daemon.port` in the configuration
/// directory. `None` when the file
/// is absent or unparseable (daemon not running, or it hasn't written the port
/// yet) — callers then fall back to the default 4242.
fn read_daemon_port() -> Option<u16> {
    let path = crate::resident_host::daemon_port_file_path();
    parse_port_file_contents(&std::fs::read_to_string(path).ok()?)
}
