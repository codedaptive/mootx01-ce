import Foundation
import LatticeLib
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Opt-in, review-only activation. Registration performs no model load and
    /// does not reclassify a deterministic capture. A stale handle throws
    /// `GeniusLocusKitError.estateNotOpen` before the policy is checked.
    func activateLatticeScorer(_ activation: LatticeScorerActivation,
                               for handle: EstateHandle) throws {
        _ = try estate(for: handle)
        guard activation.catalog.catalogID == activation.policy.catalogID,
              activation.policy.qualityRanks[activation.scorer.policyProfileID] != nil,
              let threshold = activation.policy.minimumScoreByProfile[activation.scorer.policyProfileID],
              threshold.isFinite, (0...1).contains(threshold),
              activation.scorer.labelLimit > 0 else { throw LatticeScoreError.invalidPolicy }
        // The scorer's package id is every filing envelope's `packageId`.
        try GeniusLocusKitError.requireASCII(activation.scorer.packageID, setting: "packageId")
        // Its recipe and profile ids are every filing envelope's
        // `providerRecipeId` and `qualityProfileId` (ruling Q3 A).
        try GeniusLocusKitError.requireASCII(activation.scorer.providerRecipeID, setting: "providerRecipeId")
        try GeniusLocusKitError.requireASCII(activation.scorer.policyProfileID, setting: "policyProfileId")
        // The policy's catalog id and revision are every filing work key's
        // `catalogId` and `targetPolicyRevision` (ruling Q3 reach A).
        try GeniusLocusKitError.requireASCII(activation.policy.catalogID, setting: "catalogId")
        try GeniusLocusKitError.requireASCII(activation.policy.policyRevision, setting: "policyRevision")
        latticeScorers[handle] = activation
    }
}
