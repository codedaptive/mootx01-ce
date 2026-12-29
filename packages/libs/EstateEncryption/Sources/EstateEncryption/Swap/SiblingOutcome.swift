import Foundation

extension EstateEncryptionMigrator {
    /// A `-wal` or `-shm` sibling of the plaintext original, as the swap
    /// reported it. The swap sidelines each sibling that exists, then hands it
    /// to the trash seam. Exactly one of `trashedURL` and `untrashedPath` is
    /// non-nil: `trashedURL` when the seam moved the file, `untrashedPath` when
    /// the file stayed where the swap put it (the seam threw, returned its
    /// input, or returned a URL while the file was still at its sidelined path).
    public struct SiblingOutcome: Sendable, Equatable {
        /// The suffix the sibling carries on the estate name: `"-wal"` or `"-shm"`.
        public let suffix: String
        /// Where the seam moved the sidelined sibling, or nil if it did not move.
        public let trashedURL: URL?
        /// The sidelined sibling's path, or nil if the seam moved it.
        public let untrashedPath: String?
    }
}
