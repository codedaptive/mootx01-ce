import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Bounded diagnostics from the current accepted typed artifact. Older artifacts return no counts.
    public func acceptedFactRejectionReasonCounts(_ handle: EstateHandle, sourceID: String) async throws -> [String: Int] {
        guard let result = try await acceptedFactDerivation(handle, sourceID: sourceID),
              result.workKey.semanticRecipeID == FactDerivationAdapter.typedSemanticRecipeID,
              registry[handle] != nil, let storage = storages[handle],
              let source = try await estate(for: handle).getDrawers(ids: [sourceID]).first else { return [:] }
        let work = result.workKey
        let preparation = try await DerivationStore(storage: storage).prepare(resultID: result.resultID,
            source: .init(revision: work.sourceRevision, text: source.content, eligible: source.isFactExtractionSource),
            policy: .init(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID,
                catalogID: work.catalogID, targetPolicyRevision: work.targetPolicyRevision,
                qualityRanks: [result.qualityProfileID: 1]),
            validateArtifacts: { _, artifacts, _ in
                guard let bytes = artifacts["canonical-facts-v1"] else { return false }
                return (try? JSONDecoder().decode(TypedFactArtifact.self, from: bytes)) != nil
            })
        guard let bytes = preparation.prepared?.artifacts["canonical-facts-v1"] else { return [:] }
        let artifact = try JSONDecoder().decode(TypedFactArtifact.self, from: bytes)
        var counts: [String: Int] = [:]
        for (key, value) in artifact.rejectionReasonCounts ?? [:] where value > 0 {
            let code = FactRejectionDiagnostics.code(key)
            counts[code] = min(1_000_000, (counts[code] ?? 0) + min(1_000_000, value))
        }
        return counts
    }
}
