extension GeniusLocusKit {
    func setReindexPassStartHookForTests(_ hook: (@Sendable () async throws -> Void)?) {
        reindexPassStartHookForTests = hook
    }
}
