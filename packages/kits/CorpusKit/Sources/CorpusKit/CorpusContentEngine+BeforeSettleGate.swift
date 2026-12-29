// The before-settle-gate test seam: a hook a young-basis settle awaits just
// before its attempt at the reindex gate, so a test can change the corpus
// while the settle is held there. Used by
// Tests/Integration/CorpusKitIntegrationTests/SettleGateRecheckTests.swift.
extension CorpusContentEngine {
    /// Sets the hook stored in `_beforeSettleGate`. Nil clears it.
    func _setBeforeSettleGate(_ hook: (@Sendable () async -> Void)?) {
        _beforeSettleGate = hook
    }
}
