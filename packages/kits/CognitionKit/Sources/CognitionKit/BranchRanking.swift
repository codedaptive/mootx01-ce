import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

/// A surviving plan's rank line. Value type — id-only, MCP-serializable.
public struct BranchRanking: Sendable, Equatable, Codable {
    public let branchID: BranchID
    public let planName: String
    public let recallOverlap: Float
    public let meanReciprocalRank: Float
    /// `recallOverlap × meanReciprocalRank` — the tournament product.
    public let combinedScore: Float

    public init(
        branchID: BranchID, planName: String,
        recallOverlap: Float, meanReciprocalRank: Float, combinedScore: Float
    ) {
        self.branchID = branchID
        self.planName = planName
        self.recallOverlap = recallOverlap
        self.meanReciprocalRank = meanReciprocalRank
        self.combinedScore = combinedScore
    }
}
