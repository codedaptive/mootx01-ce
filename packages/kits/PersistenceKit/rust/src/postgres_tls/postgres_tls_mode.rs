//! `PostgresTlsMode`: the TLS mode read from `ARIA_MCP_POSTGRES_TLS`.

/// Desired TLS behaviour for PostgreSQL connections.
///
/// Parsed from the `ARIA_MCP_POSTGRES_TLS` environment variable by
/// `PostgresTlsMode::from_env`. Used by `Pool::open_connection` (via
/// `effective_sslmode`) to select the transport at connect time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresTlsMode {
    /// No TLS. Appropriate for loopback (127.0.0.1 / ::1) or Unix-socket
    /// connections where the OS provides process isolation. Never use over
    /// a network or when the server is on a different host.
    Disable,
    /// Attempt TLS negotiation; accept a plaintext connection if the server
    /// does not offer TLS. Suitable when connecting to an older or
    /// misconfigured server where TLS is unavailable, and the network path
    /// is otherwise trusted (e.g. private VPC subnet).
    Prefer,
    /// TLS mandatory. The connection is refused if the server does not
    /// offer TLS. Use for production connections over untrusted networks.
    Require,
}

impl PostgresTlsMode {
    /// Read the TLS mode from the `ARIA_MCP_POSTGRES_TLS` env var.
    ///
    /// Returns `Prefer` when the variable is absent or contains an
    /// unrecognised value. Unknown values are NOT mapped to `Disable` —
    /// a misconfigured value defaults safe, not open.
    pub fn from_env() -> Self {
        match std::env::var("ARIA_MCP_POSTGRES_TLS")
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Ok("disable") => Self::Disable,
            Ok("require") => Self::Require,
            // "prefer", absent, or any unrecognised value → Prefer.
            _ => Self::Prefer,
        }
    }
}
