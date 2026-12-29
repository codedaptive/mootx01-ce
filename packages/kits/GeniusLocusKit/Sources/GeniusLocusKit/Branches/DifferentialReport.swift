import Foundation
import LocusKit

// MARK: - DifferentialReport

/// Report describing how a branch's content differs from its parent
/// over a given time period. Produced by `BranchHandle.compareToParent`.
public struct DifferentialReport: Sendable {
    /// Branch-estate IDs of drawers added after the branch was derived —
    /// present in the branch but not in the derivation snapshot.
    public let newInBranch: [DrawerID]
    /// Branch-estate IDs of drawers whose content has been modified
    /// since derivation. Always empty: modification detection requires
    /// content hashing, which is not implemented.
    public let modifiedInBranch: [DrawerID]
    /// Snapshot IDs of drawers that were copied at derivation but are
    /// absent from the branch.
    public let withdrawnInBranch: [DrawerID]
    /// Time window this report covers.
    public let period: DateInterval

    public init(
        newInBranch: [DrawerID],
        modifiedInBranch: [DrawerID],
        withdrawnInBranch: [DrawerID],
        period: DateInterval
    ) {
        self.newInBranch = newInBranch
        self.modifiedInBranch = modifiedInBranch
        self.withdrawnInBranch = withdrawnInBranch
        self.period = period
    }
}
