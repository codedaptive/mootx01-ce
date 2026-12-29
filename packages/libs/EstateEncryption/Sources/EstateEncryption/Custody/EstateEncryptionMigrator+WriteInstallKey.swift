import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// HARNESS: write `key` as the install key for `directory`.
    ///
    /// Only an absent path is written (`createKeyFile`, 0600). A regular
    /// file already there is `installKeyExists`; a link, directory or other
    /// entry is `installKeyPathOccupied`. Nothing at the path is deleted or
    /// replaced, so a harness that reuses a directory removes its own scratch
    /// directory first.
    public static func writeInstallKey(_ key: Data, inDirectory directory: URL) throws {
        let url = installKeyURL(inDirectory: directory)
        guard key.count == installKeyByteCount else {
            throw MigrationError.installKeyMalformed(path: url.path, count: key.count)
        }
        switch try classifyKeyPath(url) {
        case .occupied(let kind):
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: kind)
        case .regular:
            throw MigrationError.installKeyExists(path: url.path)
        case .absent:
            try createKeyFile(key, inDirectory: directory)
        }
    }
}
#endif
