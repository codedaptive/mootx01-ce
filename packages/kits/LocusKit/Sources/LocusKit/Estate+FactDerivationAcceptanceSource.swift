public extension Estate {
    /// Installs or replaces the store's acceptance source; nil clears it. Returns
    /// true iff a source is now installed; in-flight operations keep their snapshots.
    @discardableResult
    func installFactDerivationAcceptanceSource(_ source: (any FactDerivationAcceptanceSource)?) async -> Bool {
        await store.installFactDerivationAcceptanceSource(source)
    }

    /// Whether the store currently has an acceptance source installed.
    var hasFactDerivationAcceptanceSource: Bool { get async { await store.hasFactDerivationAcceptanceSource } }
}
