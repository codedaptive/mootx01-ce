// CorpusContentEngine+FloatLane.swift
//
// The whole-record dense float surface of `CorpusContentEngine`: the
// per-signal nearest and farthest recall the RecallDirector's whole-record
// lane consumes, the selected stored-signal read, the query embedding per
// signal and the forced store-error test seam.

import CorpusKit
import Foundation
import IntellectusLib
import SynapseKit

extension CorpusContentEngine {

    // MARK: - Per-signal dense float lanes (the RecallDirector seam)

    /// Per-signal dense float nearest recall. Returns one `(modelID, outcome)`
    /// pair per held slot, in slot order. Hit item IDs are canonical content
    /// IDs: passage keys aggregate to their content ID before ranking.
    ///
    /// - Parameters:
    ///   - query: the natural-language query string.
    ///   - limit: the candidate-pool depth per signal.
    ///   - metric: the distance function to use. Defaults to `.cosine`.
    public func floatNearestPerSignal(
        query: String, limit: Int, metric: FloatMetric = .cosine
    ) async -> [(modelID: String, outcome: FloatLaneOutcome)] {
        await floatPerSignal(query: query, limit: limit, direction: .nearest, metric: metric)
    }

    /// Single-signal dense float nearest recall — the DEFAULT slot's
    /// outcome (compatibility convenience over `floatNearestPerSignal`).
    public func floatNearest(query: String, limit: Int) async -> FloatLaneOutcome {
        await floatNearestPerSignal(query: query, limit: limit).first?.outcome ?? .emptyQuery
    }

    /// Read one registered whole-record dense producer without invoking any other
    /// provider. A missing model returns nil; dark outcomes remain explicit.
    /// `within` contains GLK's admissible canonical source IDs. Both that set and
    /// current-basis coverage are applied inside vector ranking before top-k.
    /// The generation is the engine's actual current basis digest, never an
    /// identity invented from the external alias.
    public func queryStoredSignal(query: String, modelID: String, limit: Int,
                                  within: Set<CorpusContentID>) async throws
        -> (generation: String?, outcome: FloatLaneOutcome, incompleteGeneration: Bool)? {
        guard let coverage = try await currentProviderCoverage(modelID: modelID) else { return nil }
        let generation = coverage.basisDigest
        let admitted = within.intersection(coverage.contentIDs)
        let incompleteGeneration = !within.isSubset(of: coverage.contentIDs)
        if admitted.isEmpty {
            guard providerGenerations().first(where: { $0.modelID == modelID })?.basisDigest == generation else {
                throw StoredSignalReadError.generationChanged
            }
            return (generation.isEmpty ? nil : generation,
                    within.isEmpty ? .hits([]) : .unavailableNoFloatRows, incompleteGeneration)
        }
        let result = await floatPerSignal(
            query: query, limit: limit, direction: .nearest, selectedModelID: modelID,
            admittedContentIDs: admitted)
        guard providerGenerations().first(where: { $0.modelID == modelID })?.basisDigest == generation else {
            throw StoredSignalReadError.generationChanged
        }
        guard let outcome = result.first?.outcome else { return nil }
        return (generation.isEmpty ? nil : generation, outcome, incompleteGeneration)
    }

    /// Per-signal dense float FARTHEST (anti-similarity) recall.
    ///
    /// - Parameters:
    ///   - query: the natural-language query string.
    ///   - limit: the candidate-pool depth per signal.
    ///   - metric: the distance function to use. Defaults to `.cosine`.
    public func floatFarthestPerSignal(
        query: String, limit: Int, metric: FloatMetric = .cosine
    ) async -> [(modelID: String, outcome: FloatLaneOutcome)] {
        await floatPerSignal(query: query, limit: limit, direction: .farthest, metric: metric)
    }

    /// Per-signal dense float FARTHEST recall ranked over the content ids in
    /// `scope` only: the bottom `limit` of the scope's own stored rows,
    /// farthest first, ties by content id. Reads and values as
    /// `floatNearestPerSignalWithDiscrimination(query:queryVectors:limit:metric:within:)`.
    /// An engine indexing passage units reports `.storeError`: the farthest
    /// scan has no admitted form.
    ///
    /// - Parameters:
    ///   - query: the natural-language query string.
    ///   - limit: the candidate-pool depth per signal.
    ///   - metric: the distance function to use.
    ///   - scope: the content ids the lane may rank.
    public func floatFarthestPerSignal(
        query: String, limit: Int, metric: FloatMetric = .cosine, within scope: Set<CorpusContentID>
    ) async -> [(modelID: String, outcome: FloatLaneOutcome)] {
        await floatPerSignal(query: query, limit: limit, direction: .farthest, metric: metric, scope: scope)
    }

    /// The query embedded once per held signal: model id → the vector
    /// `provider.embedFloat(query)` returns, in the slot's model id. A slot
    /// whose embedding throws or comes back empty is absent (its lanes are
    /// dark for this query). Empty query → empty map. The recall director
    /// embeds the question here once and hands the map to the nearest lane
    /// and to `floatSimilarityPerSignal(queryVectors:contentIDs:metric:)`.
    public func embedQueryPerSignal(_ query: String) async -> [String: [Float]] {
        guard !query.isEmpty else { return [:] }
        var vectors: [String: [Float]] = [:]
        for slot in slots {
            guard let probe = try? await slot.provider.embedFloat(query), !probe.isEmpty else { continue }
            vectors[slot.provider.modelID] = probe
        }
        return vectors
    }

    /// Install the single-use forced float store error (test seam).
    public func _testForceFloatStoreError(_ error: Error) {
        _forcedFloatError = error
    }
}
