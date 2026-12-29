import CorpusKit
import Foundation
import PersistenceKit
import SynapseKit

extension ScopedLSAIndex {
    /// The caller supplies currently admitted IDs, including live wing and
    /// sensitivity checks. Admission enters VectorStore before top-k ranking.
    public func queryWingLSA(query: String, wingID: String, limit: Int,
                             currentDocuments: [ScopedLSADocument],
                             allowedIDs: Set<String>? = nil) async throws -> ScopedLSARead? {
        let modelID = try Self.modelID(wingID: wingID)
        let generation = try await servingGeneration(modelID)
        guard generation > 0,
              let row = try await basis.load(modelID: basisKey(modelID, generation),
                                             modelVersion: "1.1.0") else { return nil }
        let provider = try LsaProvider(deserializing: row.basis)
        let basisDigest = CorpusContentDigest.digest(row.basis)
        let probe = try await provider.embedFloat(query)
        guard !probe.isEmpty else { return .init(generation: basisDigest,
                                                modelID: modelID, dimensions: provider.effectiveRank,
                                                matches: []) }
        let covered = try await coverage.coveredContentIDs(
            modelID: basisKey(modelID, generation), basisDigest: basisDigest)
        let references = try await counts.references(modelID: basisKey(modelID, generation),
                                                     modelVersion: provider.modelVersion)
        let byID = Dictionary(uniqueKeysWithValues: references.map { ($0.contentID, $0) })
        let accepted = Set(currentDocuments.compactMap { document -> String? in
            guard covered.contains(document.id),
                  allowedIDs?.contains(document.id) ?? true,
                  let reference = byID[document.id],
                  reference.revision == document.revision,
                  reference.digest == document.digest else { return nil }
            return document.id
        })
        let hits = try await vectors.findNearestFloat(
            probe: probe, modelID: modelID, limit: limit,
            acceptingItemID: { accepted.contains($0) })
        guard try await servingGeneration(modelID) == generation,
              hits.allSatisfy({ $0.generation == generation }) else {
            throw ScopedLSAError.generationMismatch
        }
        return .init(generation: basisDigest, modelID: modelID,
                     dimensions: provider.effectiveRank, matches: hits)
    }
}
