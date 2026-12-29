import Foundation

extension EstateEncryptionMigrator {
    /// The filesystem calls the swap and its unwind make. Each returns 0, or the
    /// errno the call failed with. `.system` is production. Tests inject failures
    /// by passing another value.
    struct SwapOps: Sendable {
        /// `rename(2)` of `from` onto `to`, replacing whatever is at `to`.
        var rename: @Sendable (String, String) -> Int32
        /// `link(2)`: `link` becomes a second directory entry for the file at `original`.
        var link: @Sendable (String, String) -> Int32
        /// `unlink(2)` of the entry at `path`. A symbolic link is removed, not followed.
        var unlink: @Sendable (String) -> Int32

        /// The libc calls, each returning 0 or the errno it failed with.
        static let system = SwapOps(
            rename: { Darwin.rename($0, $1) == 0 ? 0 : errno },
            link: { Darwin.link($0, $1) == 0 ? 0 : errno },
            unlink: { Darwin.unlink($0) == 0 ? 0 : errno })
    }
}
