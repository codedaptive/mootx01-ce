import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Current accepted suggestions only. A source rewrite, tombstone, state
    /// change, or profile switch hides old immutable results immediately.
    func reviewLatticeScores(_ handle: EstateHandle, sourceIDs: [String],
                             catalog: LatticeLabelCatalog, policy: LatticeScorePolicy) async throws -> [LatticeSuggestion] {
        guard catalog.catalogID == policy.catalogID else { throw LatticeScoreError.invalidPolicy }
        let storage = try openStorage(handle)
        let estate = try estate(for: handle)
        let derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        var suggestions: [LatticeSuggestion] = []
        for source in try await estate.getDrawers(ids: sourceIDs) {
            guard LatticeSuggestionAdapter.eligible(adjectiveBitmap: source.adjectiveBitmap,
                tombstoned: source.tombstonedAt != nil) else { continue }
            let revision = LatticeSuggestionAdapter.sourceRevision(estateID: estateID, source: source)
            let work = LatticeSuggestionAdapter.workKey(sourceRevision: revision, policy: policy)
            guard let accepted = try await derivations.accepted(workKey: work),
                  accepted.outcome == .completeWithResults else { continue }
            let snapshot = DerivationSourceSnapshot(revision: revision, text: source.content)
            let prepared = try await derivations.prepare(resultID: accepted.resultID,
                source: snapshot, policy: Self.derivationPolicy(policy),
                validateArtifacts: { result, artifacts, current in
                    Self.validArtifact(result, artifacts: artifacts, source: current,
                        catalog: catalog, policy: policy)
                })
            guard prepared.disposition == .ready,
                  let bytes = prepared.prepared?.artifacts[LatticeSuggestionAdapter.artifactID],
                  let score = try? ReceivedJSON.decode(LatticeScoreResult.self, from: bytes),
                  let best = score.scores.first else { continue }
            suggestions.append(.init(resultID: accepted.resultID, sourceID: source.id,
                sourceRevisionDigest: try revision.digest(), workKeyDigest: try work.digest(),
                currentCode: source.udcCode, suggestedCode: best.code,
                rawScore: best.rawScore, packageID: score.packageID,
                catalogID: score.catalogID, policyProfileID: score.policyProfileID))
        }
        return suggestions
    }
}
