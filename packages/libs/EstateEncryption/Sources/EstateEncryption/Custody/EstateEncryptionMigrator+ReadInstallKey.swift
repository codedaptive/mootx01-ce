import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Read `db.key` without writing: never creates or mints a key, or recreates
    /// it from a backup. Takes no backup argument and never reads, writes or
    /// creates a backup folder or record. Never creates a directory.
    ///
    /// The key path is classified with `lstat` and never followed (K-2/K-3):
    ///
    /// | key path | result |
    /// |----------|--------|
    /// | absent, including an absent key directory | `installKeyUnavailable`, `the key file is absent` |
    /// | link / directory / other | `installKeyPathOccupied` with its kind |
    /// | cannot be inspected | `installKeyUnavailable`, `inspect: <os>` |
    /// | regular, unreadable | `installKeyUnavailable`, `the key file cannot be read: <os>` |
    /// | regular, readable, not 32 bytes | `installKeyMalformed` with the byte count |
    /// | regular, readable, 32 bytes | the key bytes, whatever the backup holds |
    ///
    /// Swift PersistenceKit uses Keychain custody and does not call this. This
    /// call provides dual-port parity with Rust's `read_install_key`, which
    /// PersistenceKit Rust uses for its admission open (ruling R-266).
    public static func readInstallKey(inDirectory directory: URL) throws -> Data {
        let url = installKeyURL(inDirectory: directory)
        switch try classifyKeyPath(url) {
        case .occupied(let kind):
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: kind)
        case .absent:
            throw MigrationError.installKeyUnavailable(
                path: url.path, detail: InstallKeyPhrase.keyFileAbsent)
        case .regular:
            let bytes: Data
            do {
                bytes = try readNoFollow(url)
            } catch {
                throw MigrationError.installKeyUnavailable(
                    path: url.path,
                    detail: InstallKeyPhrase.keyFileUnreadable(osErrorText(error)))
            }
            guard bytes.count == installKeyByteCount else {
                throw MigrationError.installKeyMalformed(path: url.path, count: bytes.count)
            }
            return bytes
        }
    }
}
#endif
