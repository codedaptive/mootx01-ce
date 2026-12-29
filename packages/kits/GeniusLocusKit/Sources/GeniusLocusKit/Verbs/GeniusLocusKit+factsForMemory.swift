// GeniusLocusKit+factsForMemory.swift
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
    /// The facts a memory supports: the drawer's span rows, each dequantised
    /// as a probe, against every visible fact's two halves; one match per
    /// fact, its best pair (pairs visited fact-half-major, see the file
    /// header), reporting the fact half. `[]` when the drawer is not visible,
    /// its bit 27 is clear, it has no span rows under the active model, and
    /// for `limit <= 0`.
    ///
    /// This is the WEAKER direction of the relation: a memory's spans are
    /// windows of running text scored against a fact's short halves, so a
    /// span that merely mentions the subject can score a fact the memory
    /// does not assert. Prefer `memoriesForFact` when the fact is known.
    ///
    /// - Parameter now: the caller's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   drawer recall runs at it.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale;
    ///   `GeniusLocusKitError.underlyingEstateFailure` when the drawer read
    ///   degraded.
    func factsForMemory(
        _ handle: EstateHandle, drawerID: String, limit: Int, now: Date
    ) async throws -> [FactVectorMatch] {
        guard limit > 0,
              let store = vectorStores[handle],
              let modelID = try await factVectorModelID(handle),
              try await spanIndexedReadableDrawerIDs(handle, filter: [.idIn([drawerID])], now: now).contains(drawerID),
              // The drawer's own spans are the probes, so a CorpusKit tombstone stops here,
              // before the probe read.
              try await liveContentFilter(for: handle).live([drawerID]).contains(drawerID)
        else { return [] }
        let probes = ((try await store.spanVectors(itemIDs: [drawerID], modelID: modelID))[drawerID] ?? [])
            .sorted { $0.index < $1.index }
            .map { FactVectorScoring.dequantise($0) }
        guard !probes.isEmpty else { return [] }

        let facts = try await recallKGFacts(handle)
        // Fact-keyed rows sit outside CorpusKit's content domain, so no tombstone filter.
        let rows = try await store.spanVectors(itemIDs: facts.map(\.id), modelID: modelID)
        var matches: [FactVectorMatch] = []
        for fact in facts {
            var best: (score: Float, half: FactHalf)?
            for (half, row) in FactVectorScoring.halves(rows[fact.id] ?? []) {
                for u in probes {
                    guard let score = FactVectorScoring.score(probe: u, row: row) else { continue }
                    if best == nil || score > best!.score { best = (score, half) }
                }
            }
            if let best { matches.append(Self.vectorMatch(fact, score: best.score, half: best.half)) }
        }
        return Self.ranked(matches, limit: limit)
    }
}
