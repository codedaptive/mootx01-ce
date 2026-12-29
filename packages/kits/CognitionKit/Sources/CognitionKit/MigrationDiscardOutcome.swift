import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

/// One branch id's discard outcome. A value type with no live handle.
public struct MigrationDiscardOutcome: Sendable, Equatable {
    public let branchID: BranchID
    public let status: MigrationDiscardStatus

    /// - Parameters:
    ///   - branchID: the branch the outcome reports on.
    ///   - status: what the discard did to that branch.
    public init(branchID: BranchID, status: MigrationDiscardStatus) {
        self.branchID = branchID
        self.status = status
    }
}
