// GeniusLocusKit+memoriesForFacts.swift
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
    /// The memories that state each of several facts, in ONE pass over the
    /// drawers: the visible span-indexed drawer set and its span rows are
    /// read once (the span store's chunks of 900 ids), and every requested
    /// fact's two halves are scored against every drawer's spans. Per fact,
    /// exactly what `memoriesForFact` returns for it: one match per drawer,
    /// its best pair (fact half outer, span index inner, strictly greater
    /// replaces), best first, ties by drawer id, the first `limit`.
    ///
    /// Keyed by fact id. A fact that is not visible, or has no rows under the
    /// active model, is absent; so is every fact for `limit <= 0`. Repeated
    /// ids are read once. This is the read the scoped recall's fact-match
    /// stage uses for all its seed facts, so the drawer scan is paid once per
    /// recall rather than once per seed fact.
    ///
    /// - Parameter now: the caller's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   drawer recall runs at it.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale;
    ///   `GeniusLocusKitError.underlyingEstateFailure` when the drawer read
    ///   degraded (a partial drawer set is never scored).
    func memoriesForFacts(
        _ handle: EstateHandle, factIDs: [String], limit: Int, now: Date
    ) async throws -> [String: [FactMemoryMatch]] {
        let facts = try await recallKGFacts(handle)
        let visible = Set(facts.map(\.id))
        var wanted: [String] = []
        var seenIDs: Set<String> = []
        for id in factIDs where visible.contains(id) && seenIDs.insert(id).inserted { wanted.append(id) }
        guard limit > 0, !wanted.isEmpty,
              let store = vectorStores[handle],
              let modelID = try await factVectorModelID(handle) else { return [:] }
        // Fact-keyed rows sit outside CorpusKit's content domain, so no tombstone filter.
        let factRows = try await store.spanVectors(itemIDs: wanted, modelID: modelID)
        var probeSets: [(factID: String, probes: [(half: FactHalf, u: [Float])])] = []
        for id in wanted {
            let probes: [(half: FactHalf, u: [Float])] = FactVectorScoring.halves(factRows[id] ?? [])
                .map { (half: $0.half, u: FactVectorScoring.dequantise($0.row)) }
            if !probes.isEmpty { probeSets.append((factID: id, probes: probes)) }
        }
        guard !probeSets.isEmpty else { return [:] }

        // CorpusKit tombstones drop here, before the span read and the scoring: a
        // tombstoned drawer keeps its LocusKit visibility but gets no match.
        let candidateDrawerIDs = try await spanIndexedReadableDrawerIDs(handle, filter: [], now: now)
        let drawerIDs = try await liveContentFilter(for: handle).live(candidateDrawerIDs)
        let spans = try await store.spanVectors(itemIDs: drawerIDs, modelID: modelID)
        var matches: [[FactMemoryMatch]] = Array(repeating: [], count: probeSets.count)
        for drawerID in drawerIDs {
            let rows = (spans[drawerID] ?? []).sorted { $0.index < $1.index }
            guard !rows.isEmpty else { continue }
            for (slot, set) in probeSets.enumerated() {
                var best: FactMemoryMatch?
                for probe in set.probes {
                    for row in rows {
                        guard let score = FactVectorScoring.score(probe: probe.u, row: row) else { continue }
                        if best == nil || score > best!.score {
                            best = FactMemoryMatch(drawerID: drawerID, score: score, half: probe.half, spanIndex: row.index)
                        }
                    }
                }
                if let best { matches[slot].append(best) }
            }
        }
        var result: [String: [FactMemoryMatch]] = [:]
        for (slot, set) in probeSets.enumerated() {
            result[set.factID] = Array(matches[slot].sorted {
                FactVectorScoring.ranks(($0.score, $0.drawerID), before: ($1.score, $1.drawerID))
            }.prefix(limit))
        }
        return result
    }
}
