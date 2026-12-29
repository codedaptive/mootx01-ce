// GeniusLocusKit+factsNearest.swift
//
// Part of the kg-fact vector reads. Their scoring, visibility and model
// rules are in FactVectorScoring.swift's header.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

public extension GeniusLocusKit {
    /// Every visible fact scored against `probe` by the best of its two
    /// halves, best first (file header: scoring and order). A `.text` probe
    /// is encoded with the registered span encoder's `encodeQuery`, watched
    /// so a lane-fatal error turns the lane off; with no encoder registered,
    /// or the lane dead for this open, a `.text` probe returns `[]`. A fact without rows
    /// under the active model (still owed its vectors) is absent. Returns
    /// `[]` for `limit <= 0`, or when the estate has no vector store or no
    /// active encoder model.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale;
    ///   storage and encoder errors propagate.
    func factsNearest(_ handle: EstateHandle, probe: FactProbe, limit: Int) async throws -> [FactVectorMatch] {
        // The open this read belongs to, read before the first await.
        let openGeneration = derivedRebuildGenerations[handle]
        let facts = try await recallKGFacts(handle)
        guard limit > 0, !facts.isEmpty,
              let store = vectorStores[handle],
              let modelID = try await factVectorModelID(handle) else { return [] }
        let u: [Float]
        switch probe {
        case .vector(let vector):
            u = vector
        case .text(let text):
            guard let encoder = spanEncoders[handle], !(encoder is DeadSpanEncoderLane) else { return [] }
            u = try await watchedSpanEncoder(encoder, for: handle, openGeneration: openGeneration).encodeQuery(text)
        }
        // Fact-keyed rows sit outside CorpusKit's content domain, so no tombstone filter.
        let rows = try await store.spanVectors(itemIDs: facts.map(\.id), modelID: modelID)
        var matches: [FactVectorMatch] = []
        for fact in facts {
            var best: (score: Float, half: FactHalf)?
            for (half, row) in FactVectorScoring.halves(rows[fact.id] ?? []) {
                guard let score = FactVectorScoring.score(probe: u, row: row) else { continue }
                if best == nil || score > best!.score { best = (score, half) }
            }
            if let best { matches.append(Self.vectorMatch(fact, score: best.score, half: best.half)) }
        }
        return Self.ranked(matches, limit: limit)
    }
}
