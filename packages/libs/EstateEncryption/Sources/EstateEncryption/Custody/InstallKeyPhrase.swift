#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// THE PHRASE TABLE. The pinned details of the install-key operations: every
    /// detail a load gives for the state of the key file or of the backup
    /// record, the staging-temp details of a removal, the refusal of a create in
    /// a key directory that cannot hold a hard link, and the refusal of a backup
    /// record write in a folder that offers no atomic publish. `os` is the OS's
    /// own error text (`osErrorText`). Both ports assert only some of these
    /// phrases (SPEC ER-2 lists which).
    enum InstallKeyPhrase {
        static let keyFileAbsent = "the key file is absent"
        static func keyFileLength(_ count: Int) -> String {
            "the key file is \(count) bytes, expected \(installKeyByteCount)"
        }
        static func keyFileUnreadable(_ os: String) -> String {
            "the key file cannot be read: \(os)"
        }
        static let recordAbsent = "the backup record is absent"
        static func recordUninspectable(_ os: String) -> String {
            "the backup record cannot be inspected: \(os)"
        }
        static let recordNotRegular = "the backup record is not a regular file"
        static func recordUnreadable(_ os: String) -> String {
            "the backup record cannot be read: \(os)"
        }
        static func recordShort(_ count: Int) -> String {
            "the backup record is \(count) bytes, shorter than a key"
        }
        static let recordForeign = "the backup record belongs to another directory"
        /// A staging temp of this directory's record that is not a regular file
        /// (a directory, a link, a fifo). The removal is refused and nothing is
        /// deleted.
        static let stagingTempNotRegular = "the key backup staging temp is not a regular file"
        static func stagingTempUninspectable(_ os: String) -> String {
            "inspect the key backup staging temp: \(os)"
        }
        /// The create's refusal when the no-replace hard link that publishes the
        /// key is refused with EPERM, EXDEV, ENOTSUP or EOPNOTSUPP. Byte-identical
        /// to the Rust `install_key_phrase::key_links_unsupported`.
        static func keyLinksUnsupported(_ os: String) -> String {
            "the key directory cannot hold a hard link, which the atomic key write needs: \(os)"
        }
        /// The backup record write's refusal when the hard link that publishes the
        /// record is refused as unsupported and the no-replace rename after it is
        /// refused as unsupported too (`BackupFileOutcome.noAtomicPublish`); `os`
        /// is the rename's OS text. Byte-identical to the Rust
        /// `install_key_phrase::backup_links_unsupported`.
        static func backupLinksUnsupported(_ os: String) -> String {
            "the key backup folder can hold neither a hard link nor a no-replace rename, which the atomic backup write needs: \(os)"
        }
    }
}
#endif
