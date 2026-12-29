import Foundation
import LocusKit

// MARK: - Branch identity

/// Unique identifier for a COW branch. Minted by `glkDeriveBranch` and
/// opaque to callers; stable for the lifetime of the branch.
public typealias BranchID = UUID
