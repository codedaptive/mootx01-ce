extension AriaMCPMain {
    /// The stderr text that refuses frozen with `--in-memory` or a non-empty
    /// HTTP port, without a trailing newline; nil when the open may proceed.
    /// Frozen is stdio-only and needs an existing estate (ARIA_MCP_SERVER_SPEC
    /// §7 items 1-2), so `run()` checks this before opening the catalog.
    static func frozenInMemoryOrHTTPRefusal(frozen: Bool, inMemory: Bool, httpPort: String?) -> String? {
        guard frozen, inMemory || !(httpPort ?? "").isEmpty else { return nil }
        return "ARIA_MCP fatal: frozen mode requires an existing estate over stdio."
    }
}
