
extension VaultResidentService {

    // MARK: - Test hooks

    /// Import suspension points exposed only to the resident concurrency tests.
    enum ImportStage: Sendable, Equatable {
        case beforeLineageLookup
        case beforeImport
    }

    /// Install a test observer that can park an import at a named suspension point.
    func setImportHook(_ hook: (@Sendable (ImportStage) async -> Void)?) {
        importHook = hook
    }
}
