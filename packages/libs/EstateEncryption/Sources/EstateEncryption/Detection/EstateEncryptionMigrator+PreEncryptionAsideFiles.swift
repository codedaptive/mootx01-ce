extension EstateEncryptionMigrator {
    public static func preEncryptionAsideFiles(for path: String) -> PreEncryptionAsideFiles? {
        guard let aside = preEncryptionAsidePath(for: path) else { return nil }
        return PreEncryptionAsideFiles(aside: aside, wal: aside + "-wal", shm: aside + "-shm")
    }
}
