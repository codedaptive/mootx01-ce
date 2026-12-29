import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

/// A plan disqualified by the zero-silent-loss gate (C-13), with the
/// origin concept ids it failed to migrate.
public struct DisqualifiedPlan: Sendable, Equatable, Codable {
    public let branchID: BranchID
    public let planName: String
    /// Origin `ExternalEntry.id` values lost: never captured (e.g. empty
    /// content) or captured-but-unrecallable. Sorted, deterministic.
    public let lostConcepts: [String]

    public init(branchID: BranchID, planName: String, lostConcepts: [String]) {
        self.branchID = branchID
        self.planName = planName
        self.lostConcepts = lostConcepts
    }

    /// The disqualification reason. It is the same text the plan's branch is
    /// marked with. Computed from `lostConcepts`, never stored, and not a
    /// Codable key.
    public var reason: String {
        MigrationOrchestration.disqualificationReason(lostConcepts: lostConcepts)
    }
}
