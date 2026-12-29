#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Where a loaded key came from.
    public enum InstallKeySource: Equatable, Sendable {
        /// The key file, readable and 32 bytes.
        case keyFile
        /// The key file is present but unreadable or the wrong length; the
        /// backup key was used and the file was left untouched (K-2, K-6).
        case restoredFromBackup
        /// The key file was absent; it was recreated from the backup (K-6).
        case recreatedFromBackup
    }
}
#endif
