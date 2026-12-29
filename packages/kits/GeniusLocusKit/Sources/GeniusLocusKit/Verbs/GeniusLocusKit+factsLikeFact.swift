// GeniusLocusKit+factsLikeFact.swift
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
    /// The same thing said elsewhere: the fact's two stored halves, each
    /// dequantised as a probe, against every OTHER visible fact's halves;
    /// one match per fact, its best pair (probe half outer, target half
    /// inner), reporting the half of the returned fact. The fact itself is
    /// excluded. `[]` when the fact is not visible or has no rows under the
    /// active model, and for `limit <= 0`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func factsLikeFact(_ handle: EstateHandle, factID: String, limit: Int) async throws -> [FactVectorMatch] {
        let facts = try await recallKGFacts(handle)
        guard limit > 0, facts.contains(where: { $0.id == factID }),
              let store = vectorStores[handle],
              let modelID = try await factVectorModelID(handle) else { return [] }
        // Fact-keyed rows sit outside CorpusKit's content domain, so no tombstone filter.
        let rows = try await store.spanVectors(itemIDs: facts.map(\.id), modelID: modelID)
        let probes = FactVectorScoring.halves(rows[factID] ?? []).map { FactVectorScoring.dequantise($0.row) }
        guard !probes.isEmpty else { return [] }

        var matches: [FactVectorMatch] = []
        for fact in facts where fact.id != factID {
            let targets = FactVectorScoring.halves(rows[fact.id] ?? [])
            var best: (score: Float, half: FactHalf)?
            for u in probes {
                for (half, row) in targets {
                    guard let score = FactVectorScoring.score(probe: u, row: row) else { continue }
                    if best == nil || score > best!.score { best = (score, half) }
                }
            }
            if let best { matches.append(Self.vectorMatch(fact, score: best.score, half: best.half)) }
        }
        return Self.ranked(matches, limit: limit)
    }
}
