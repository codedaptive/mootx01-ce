// EstatePosture+FrozenHTTPRefusalLine.swift — the refusal line for a frozen estate served over HTTP.

extension EstatePosture {
    /// The stderr line a host prints when it refuses the frozen
    /// posture combined with the HTTP transport, starting with `host`;
    /// `aria-mcp` refuses the combination with a line of its own
    /// (ARIA_MCP_INTERFACE §2.8). The resident HTTP
    /// daemon runs background workers, which a frozen serve never starts, so
    /// the combination is refused rather than served half-frozen.
    /// Byte-identical in both ports; Rust twin
    /// `EstatePosture::frozen_http_refusal_line`.
    public static func frozenHTTPRefusalLine(host: String) -> String {
        "\(host) fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT \u{2014} the resident daemon runs background workers. Serve a frozen estate over stdio."
    }
}
