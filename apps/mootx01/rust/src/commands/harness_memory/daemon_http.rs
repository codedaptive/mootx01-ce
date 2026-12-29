use super::*;

/// Minimal HTTP client contract for estate MCP calls.
///
/// The real implementation delegates to `core::daemon_client`; tests inject a
/// mock so no live daemon is required for unit tests.
pub trait DaemonHttp: Send + Sync {
    /// Whether the daemon answers on the given port (fast TCP connect check).
    fn alive(&self, port: u16) -> bool;
    /// POST one JSON-RPC frame; returns `(status_code, body_bytes)`.
    fn post_frame(&self, port: u16, frame: &[u8]) -> io::Result<(u16, Vec<u8>)>;
}
