import Foundation
import LatticeLib
import LocusKit
import PersistenceKit

/// A filing-only qualified profile. A score is never interpreted with another
/// profile's threshold, and a fact-filter profile cannot qualify FDC work.
public struct LatticeScorePolicy: Sendable {
    public let catalogID: String
    public let policyRevision: String
    public let qualityRanks: [String: Int]
    public let minimumScoreByProfile: [String: Double]
    public init(catalogID: String, policyRevision: String, qualityRanks: [String: Int],
                minimumScoreByProfile: [String: Double]) {
        self.catalogID = catalogID; self.policyRevision = policyRevision
        self.qualityRanks = qualityRanks; self.minimumScoreByProfile = minimumScoreByProfile
    }
    public func approves(_ result: LatticeScoreResult) -> Bool {
        guard result.disposition == .scored, result.catalogID == catalogID,
              qualityRanks[result.policyProfileID] != nil,
              let threshold = minimumScoreByProfile[result.policyProfileID],
              threshold.isFinite, (0...1).contains(threshold),
              let best = result.scores.first,
              best.scoreKind == .sigmoid, best.rawScore.isFinite else { return false }
        return best.rawScore >= threshold
    }
}
