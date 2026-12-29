import Foundation

extension EstateEncryptionMigrator {
    /// What the reporting swap did to the plaintext original and to each
    /// sibling, one answer per file. Returned by `swapInEncryptedCopyReporting`.
    public struct SwapFiles: Sendable, Equatable {
        /// Where the seam moved the original, or nil if it did not move.
        public let trashedOriginalURL: URL?
        /// The original's aside path when it stayed beside the estate, or nil
        /// if the seam moved it. The caller MUST surface a non-nil value.
        public let untrashedOriginalPath: String?
        /// One entry per sibling the swap moved aside, in moved order (`-wal`
        /// then `-shm`). Empty when the estate had no siblings.
        public let siblings: [SiblingOutcome]
    }
}
