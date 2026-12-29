import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public extension GeniusLocusKit {
    internal static func derivationPolicy(_ policy: LatticeScorePolicy) -> DerivationAcceptancePolicy {
        .init(taskID: LatticeSuggestionAdapter.taskID,
            semanticRecipeID: LatticeSuggestionAdapter.semanticRecipeID,
            catalogID: policy.catalogID, targetPolicyRevision: policy.policyRevision,
            qualityRanks: policy.qualityRanks)
    }
    internal static func validLatticeScore(_ score: LatticeScoreResult,
                                          catalog: LatticeLabelCatalog, policy: LatticeScorePolicy) -> Bool {
        let known = Set(catalog.labels.map(\.code))
        let ids = Set(catalog.labels.map(\.labelID))
        return policy.approves(score) && score.coverage.requestedLabels == catalog.labels.count
            && !score.coverage.inputTruncated && Set(score.coverage.coveredLabelIDs) == ids
            && !score.scores.isEmpty && score.scores.allSatisfy {
                known.contains($0.code) && $0.rawScore.isFinite && (0...1).contains($0.rawScore)
            }
    }
    internal static func validArtifact(_ result: DerivationResult, artifacts: [String: Data],
                                      source: DerivationSourceSnapshot, catalog: LatticeLabelCatalog,
                                      policy: LatticeScorePolicy) -> Bool {
        guard result.artifactRefs.count == 1,
              result.artifactRefs[0].artifactID == LatticeSuggestionAdapter.artifactID,
              result.artifactRefs[0].kind == LatticeSuggestionAdapter.artifactKind,
              let bytes = artifacts[LatticeSuggestionAdapter.artifactID],
              let score = try? ReceivedJSON.decode(LatticeScoreResult.self, from: bytes),
              score.sourceRevision == (try? source.revision.digest()),
              score.packageID == result.packageID,
              score.providerRecipeID == result.providerRecipeID,
              score.policyProfileID == result.qualityProfileID,
              validLatticeScore(score, catalog: catalog, policy: policy) else { return false }
        return (try? DerivationIdentity.canonicalData(score)) == bytes
    }
}
