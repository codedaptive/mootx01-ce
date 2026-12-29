import Foundation
import LocusKit

// MARK: - BranchScore

/// Scoring metadata for a branch — used by the Brain layer to rank
/// competing branches before promotion. Fields are advisory; the
/// substrate does not enforce or derive them automatically.
public struct BranchScore: Sendable {
    /// A 0.0–1.0 score reflecting the net signal quality of drawers
    /// in the branch relative to those in the parent.
    public let quality: Double
    /// Count of drawers present in the branch but not the parent.
    public let newDrawerCount: Int

    public init(quality: Double, newDrawerCount: Int) {
        self.quality = quality
        self.newDrawerCount = newDrawerCount
    }
}
