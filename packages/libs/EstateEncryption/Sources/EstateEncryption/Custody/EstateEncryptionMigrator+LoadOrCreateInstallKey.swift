import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// HARNESS: read the install key for `directory`, creating it if absent.
    ///
    /// The key path is classified with `lstat` and never followed. A link,
    /// directory or other entry is `installKeyPathOccupied`. A regular file is
    /// read: a read error is `installKeyUnavailable` and a wrong length is
    /// `installKeyMalformed` — an existing key is never regenerated (K-1). An
    /// absent path gets a fresh CSPRNG key, written by `createKeyFile` (0600,
    /// never replacing an entry).
    /// No backup is kept: scratch estates are deleted minutes later.
    public static func loadOrCreateInstallKey(inDirectory directory: URL) throws -> Data {
        let url = installKeyURL(inDirectory: directory)
        switch try classifyKeyPath(url) {
        case .occupied(let kind):
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: kind)
        case .regular:
            let bytes: Data
            do {
                bytes = try readNoFollow(url)
            } catch {
                throw MigrationError.installKeyUnavailable(
                    path: url.path, detail: "read: \(osErrorText(error))")
            }
            guard bytes.count == installKeyByteCount else {
                throw MigrationError.installKeyMalformed(path: url.path, count: bytes.count)
            }
            return bytes
        case .absent:
            let key = generateInstallKey()
            try createKeyFile(key, inDirectory: directory)
            return key
        }
    }
}
#endif
