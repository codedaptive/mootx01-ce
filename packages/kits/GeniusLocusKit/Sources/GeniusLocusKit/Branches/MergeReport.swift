import Foundation
import LocusKit

// MARK: - MergeReport

/// Report returned by `glkMergeDrawers` describing the outcome of a
/// selective merge from a branch into the parent estate.
public struct MergeReport: Sendable {
    /// Branch-estate IDs of drawers that were successfully merged into
    /// the parent. A new drawer is created in the parent for each; the
    /// branch-estate ID is preserved here for correlation.
    public let merged: [DrawerID]
    /// Branch-estate IDs of drawers that could not be merged due to
    /// conflicts with existing parent content. Reserved for future use;
    /// always empty in the current implementation.
    public let conflicts: [DrawerID]
    /// Branch-estate IDs that were requested but skipped — not found
    /// in the branch or already in a terminal state.
    public let skipped: [DrawerID]

    public init(merged: [DrawerID], conflicts: [DrawerID], skipped: [DrawerID]) {
        self.merged = merged
        self.conflicts = conflicts
        self.skipped = skipped
    }
}
