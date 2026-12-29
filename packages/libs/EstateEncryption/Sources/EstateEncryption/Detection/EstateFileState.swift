extension EstateEncryptionMigrator {
    /// What a file at a given path is.
    public enum EstateFileState: Equatable, Sendable {
        /// No file at that path. A first run: the caller provisions a key and
        /// creates an encrypted estate. Before it creates one, the caller calls
        /// `checkPreEncryptionOrphan(at:)` (R-93). An absent estate with a
        /// `<estate>.pre-encryption` aside beside it is not a first run, and that
        /// check refuses it.
        case absent
        /// A zero-length regular file at the path itself (never through a
        /// link, R-46) with one link (R-55). Each `-wal` and `-journal` sibling
        /// is absent or itself a zero-length regular file with one link. It
        /// holds no data, and SQLite opens it as a fresh database, so a caller
        /// opens it as a NEW estate: keyed when the install has a key,
        /// plaintext otherwise (R-38, R-32), unless `checkPreEncryptionOrphan(at:)`
        /// refuses it because a `.pre-encryption` aside sits beside it (R-93).
        case empty
        /// A readable plaintext SQLite database. Must keep opening as plaintext;
        /// migration is user-initiated through `mootx01 upgrade`.
        case plaintext
        /// Not a plaintext SQLite database. For an existing estate this means
        /// SQLCipher, whose page 1 — including the header — is encrypted.
        case ciphertext
    }
}
