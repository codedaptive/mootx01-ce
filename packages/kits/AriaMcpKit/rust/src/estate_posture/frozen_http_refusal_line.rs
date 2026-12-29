//! frozen_http_refusal_line.rs — the host's stderr line refusing a frozen serve over HTTP.

use super::EstatePosture;

impl EstatePosture {
    /// The stderr line a host prints when it refuses the frozen
    /// posture combined with the HTTP transport, starting with `host`;
    /// `aria-mcp` refuses the combination with a line of its own
    /// (ARIA_MCP_INTERFACE §2.8). Byte-identical in both ports: twin of Swift
    /// `EstatePosture.frozenHTTPRefusalLine(host:)`
    /// (Sources/AriaMCP/EstatePosture+FrozenHTTPRefusalLine.swift). Refused
    /// because the resident HTTP daemon runs background workers, which a
    /// frozen serve never starts. This is not the runtime's own guard line,
    /// `crate::runtime::frozen_http_refusal_message`, which names only the
    /// environment variables.
    pub fn frozen_http_refusal_line(host: &str) -> String {
        format!(
            "{host} fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT \u{2014} the resident daemon runs background workers. Serve a frozen estate over stdio."
        )
    }
}
