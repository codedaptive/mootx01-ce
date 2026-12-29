// The trash seam's type and its three seams stay together: `defaultTrash` picks one of the other two by platform.

import Foundation

extension EstateEncryptionMigrator {
    /// Trash seam. Production is `FileManager.trashItem`; tests inject a
    /// recorder or a fault thrower. Returns the item's URL in the Trash. A seam
    /// that leaves the item where it is returns its input URL.
    public typealias TrashItem = @Sendable (URL) throws -> URL

    /// The production trash seam. `FileManager.trashItem` is macOS-only, so
    /// this member is compiled only on macOS. `defaultTrash` is compiled
    /// everywhere and selects this seam on macOS, `retainOriginal` elsewhere.
    ///
    /// Returns the Trash URL that FileManager reports. When FileManager gives
    /// no `resultingItemURL`, this returns `url` itself. The swap then reports
    /// the file as untrashed at its input path (SPEC § 5.4, S-3). That is the
    /// defined answer for this case, not a defect: the caller shows the notice
    /// with that path, even when the file did move.
    #if os(macOS)
        public static func systemTrash(_ url: URL) throws -> URL {
            var resulting: NSURL?
            try FileManager.default.trashItem(at: url, resultingItemURL: &resulting)
            return (resulting as URL?) ?? url
        }
    #endif

    /// Retains the original beside the estate instead of trashing it, and
    /// reports where it stayed. This is the default where no system Trash
    /// exists.
    public static func retainOriginal(_ url: URL) throws -> URL { url }

    /// The trash seam used when a caller does not supply one: the system
    /// Trash on macOS, retention elsewhere. `migrate` and
    /// `swapInEncryptedCopyReporting` report a retaining seam's result as
    /// untrashed, so the outcome says which happened (SPEC § 5.3, S-3).
    public static var defaultTrash: TrashItem {
        #if os(macOS)
            return systemTrash
        #else
            return retainOriginal
        #endif
    }
}
