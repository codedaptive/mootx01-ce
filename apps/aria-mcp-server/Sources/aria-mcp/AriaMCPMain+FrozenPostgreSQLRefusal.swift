import GeniusLocusKit

extension AriaMCPMain {
    /// The stderr text that refuses a frozen serve of a PostgreSQL record, or
    /// nil when the open may proceed. Only the combination of the frozen
    /// posture and a PostgreSQL backend is refused: the SQLite arm has its own
    /// existing-file check, and a live serve of either backend is unaffected.
    ///
    /// Kept out of `run()` so a test can pin the condition and the exact text
    /// without a PostgreSQL server or a process exit.
    static func frozenPostgreSQLRefusal(frozen: Bool, backend: EstateBackend) -> String? {
        guard frozen, case .postgresql = backend else { return nil }
        return "ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never writes, and this open writes the estate's schema, manifest defaults and recall migrations before it serves"
    }
}
