import Foundation

extension EstateEncryptionMigrator {
    /// What the swap did, as the seam reported it. `untrashedOriginalPath` is
    /// non-nil when the plaintext original could NOT be moved to the Trash
    /// and is still sitting beside the estate — the caller MUST surface it.
    /// `migrate` reports a retaining seam's result there, not in
    /// `trashedOriginalURL` (SPEC § 5.3, S-3). `siblings` holds the outcome of
    /// each `-wal`/`-shm` sibling the swap moved aside (SPEC § 5.3, S-2a).
    public struct SwapOutcome: Sendable, Equatable {
        public let daemonWasRunning: Bool
        public let daemonRestarted: Bool
        public let trashedOriginalURL: URL?
        public let untrashedOriginalPath: String?
        /// One entry per sibling the swap moved aside, in moved order. Empty
        /// when the estate had no siblings.
        public let siblings: [SiblingOutcome]
    }
}
