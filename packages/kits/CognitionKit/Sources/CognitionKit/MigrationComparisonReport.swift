import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

/// The plan-comparison summary. Pure value type (no live handles) so it
/// can be returned, logged, or rendered to MCP without owning substrate
/// state. `winnerPlanName` is advisory — promotion is a separate
/// confirmed call.
public struct MigrationComparisonReport: Sendable, Equatable, Codable {
    /// The top-ranked survivor's branch id, or nil if none survived.
    public let winnerBranchID: BranchID?
    /// The top-ranked survivor's plan name, or nil if none survived.
    public let winnerPlanName: String?
    /// Survivors, score-descending, ties broken by plan name ascending.
    public let rankings: [BranchRanking]
    /// Plans excluded by the C-13 gate, each with its lost concepts.
    public let disqualified: [DisqualifiedPlan]

    public init(
        winnerBranchID: BranchID?, winnerPlanName: String?,
        rankings: [BranchRanking], disqualified: [DisqualifiedPlan]
    ) {
        self.winnerBranchID = winnerBranchID
        self.winnerPlanName = winnerPlanName
        self.rankings = rankings
        self.disqualified = disqualified
    }
}
