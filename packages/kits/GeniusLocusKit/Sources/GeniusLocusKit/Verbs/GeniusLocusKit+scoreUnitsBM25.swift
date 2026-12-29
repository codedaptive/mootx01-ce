// GeniusLocusKit+scoreUnitsBM25.swift
//
// One handle-scoped atomic of composed recall. The set, and the rule that
// only `hydrateUnits` reads bodies, are in GeniusLocusKit+chainWalk.swift's header.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// The `bm25` column: one CorpusKit BM25 read
    /// (`bm25TopKBySource(query:limit:within:)`) scoped to every member id,
    /// limit the member count, so every member the query's terms reach is
    /// scored; a member absent from the result scores 0. Member values are
    /// aggregated per unit by `aggregate` (`ComposedRecallOperators.scoreUnits`).
    /// Nil when the estate has no corpus registered: the column is absent.
    /// An empty query scores every member 0.
    func scoreUnitsBM25(
        _ handle: EstateHandle, units: [ComposedUnit], query: String, aggregate: ScoreAggregate
    ) async throws -> [ComposedUnit]? {
        _ = try estate(for: handle)
        guard let corpus = corpusKits[handle] else { return nil }
        let ids = Self.memberIDs(units)
        var scores: [String: Double] = [:]
        if !ids.isEmpty, !query.isEmpty {
            let hits = try await corpus.bm25TopKBySource(query: query, limit: ids.count, within: Set(ids))
            for hit in hits { scores[hit.sourceID] = Double(hit.score) }
        }
        return ComposedRecallOperators.scoreUnits(units, signal: .bm25, memberScores: scores, aggregate: aggregate)
    }
}
