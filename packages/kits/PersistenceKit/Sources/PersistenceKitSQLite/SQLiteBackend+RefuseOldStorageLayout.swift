extension SQLiteBackend {
    func refuseOldStorageLayout() throws {
        guard try refuseNonPersistenceKitStore() else { return }
        try requireCurrentStorageLayout()
    }
}
