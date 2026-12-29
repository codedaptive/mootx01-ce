#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Outcome of repairing an install key from its verified backup.
    public enum InstallKeyRepair: Equatable, Sendable {
        /// A readable regular key file of the wrong length was replaced: a 0600 temp
        /// was renamed over it. A file that cannot be read is never replaced (R-237).
        case replaced
        /// An absent key file was recreated from the backup.
        case recreated
        /// The readable key file already matched the backup.
        case unchanged
    }
}
#endif
