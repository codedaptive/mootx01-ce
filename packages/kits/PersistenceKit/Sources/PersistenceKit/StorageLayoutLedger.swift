public enum StorageLayoutLedger {
    public static let kitID = "persistence-kit-layout"
    public static let version = 1

    public static func requiresMigration(storedVersion: Int) -> StorageError {
        .storageLayoutRequiresMigration(storedVersion: storedVersion, currentVersion: version)
    }
}
