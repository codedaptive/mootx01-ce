import Foundation
import LocusKit

// MARK: - BranchStatus

/// Lifecycle state of a COW branch.
///
/// Valid transitions: `.active → .won | .merged | .discarded`.
/// Terminal transitions release the branch estate's copied rows; the
/// parent is never modified (GLK SPEC I-7).
///
/// Disqualification is not a status. A disqualified branch stays `.active`
/// and carries a reason in `BranchHandle.disqualificationReason`. No case
/// here represents it, because a new case would break every exhaustive
/// switch over `BranchStatus`.
public enum BranchStatus: String, Sendable, Codable, Equatable {
    /// Branch is open and accepting captures.
    case active
    /// Branch was fully promoted into the parent via `glkPromoteBranch`.
    case won
    /// One or more drawers were selectively merged into the parent
    /// via `glkMergeDrawers`.
    case merged
    /// Branch was discarded without any promotion.
    case discarded
}
