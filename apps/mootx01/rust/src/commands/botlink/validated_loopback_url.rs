/// A `--http` override that passed the loopback guard.
///
/// Stores the parsed URL pieces separately so the endpoint string can be
/// rebuilt with the port actually used by the transport. Attribution reports
/// the hop used, never the literal flag value.
pub struct ValidatedLoopbackUrl {
    /// The host as written in the URL, including brackets for IPv6.
    /// E.g. "localhost", "127.0.0.1", "[::1]".
    pub host_bracketed: String,
    /// Explicit port extracted from the URL, or None when the URL carries no port.
    /// When None, callers resolve the port via `daemon_client::resolved_port()`.
    pub explicit_port: Option<u16>,
    /// Path portion of the URL (everything after the authority), with any
    /// trailing slash stripped. "" for "http://localhost/"; "/x" for "http://[::1]/x/".
    pub path_suffix: String,
}

impl ValidatedLoopbackUrl {
    /// Build the endpoint string inserting `port`. Call with `explicit_port.unwrap()`
    /// for URLs that carried an explicit port; call with the resolved daemon port for
    /// portless URLs. Attribution reports the hop actually used.
    pub fn endpoint_with_port(&self, port: u16) -> String {
        format!("http://{}:{}{}", self.host_bracketed, port, self.path_suffix)
    }
}
