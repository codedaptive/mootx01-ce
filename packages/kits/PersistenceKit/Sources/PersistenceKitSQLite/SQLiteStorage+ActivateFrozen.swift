extension SQLiteStorage {
    public func activateFrozen() async throws {
        try await backend.activateFrozen()
    }
}
