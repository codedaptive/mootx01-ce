// GeniusLocusKit+spanScores.swift
//
// One handle-scoped atomic of composed recall. The set, and the rule that
// only `hydrateUnits` reads bodies, are in GeniusLocusKit+chainWalk.swift's header.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// The best span cosine of each of `ids` against `query`, from resident
    /// span vectors: the registered span encoder's query vector, the ids'
    /// span rows under its model (one read), and the rerank stage's
    /// arithmetic (`SpanRerankStage.score`), the reads and math the
    /// union-best span column uses. No body is read. An id with no span rows
    /// under the model is absent. Nil when no span encoder is registered for
    /// the estate: the span column cannot be read. A quiesced or draining
    /// estate throws `estateQuiesced` first, whatever the input and whether or
    /// not an encoder is registered; on a mounted estate with an encoder, an
    /// empty query or id list reads nothing and returns `[:]`.
    func spanScores(_ handle: EstateHandle, ids: [String], query: String) async throws -> [String: Double]? {
        _ = try estate(for: handle)
        try requireMountedForRead(handle)
        guard let source = spanRerankSources[handle] else { return nil }
        var seen: Set<String> = []
        let ids = ids.filter { seen.insert($0.lowercased()).inserted }
        guard !ids.isEmpty, !query.isEmpty else { return [:] }
        let vector = try await source.encoder.encodeQuery(query)
        guard !vector.isEmpty else { return [:] }
        // The ids are the boundRows members, which already dropped CorpusKit tombstones.
        let rows = try await source.store.spanVectors(itemIDs: ids, modelID: source.encoder.modelID)
        // The stage's head carries a lexical rank for its tie order; here the
        // rank is the id's position, and the result is keyed by id, so the
        // stage's order never reaches the caller.
        let head = ids.enumerated().map { SpanRerankInput(itemID: $0.element, bm25Rank: $0.offset + 1) }
        var scores: [String: Double] = [:]
        for hit in SpanRerankStage.score(head: head, queryVector: vector, rows: rows) {
            scores[hit.itemID] = Double(hit.cosine)
        }
        return scores
    }

    /// The `span` column: `spanScores` over every member, aggregated per unit
    /// by `aggregate`; a member with no span rows scores 0. Nil when no span
    /// encoder is registered: the column is absent.
    func scoreUnitsSpan(
        _ handle: EstateHandle, units: [ComposedUnit], query: String, aggregate: ScoreAggregate
    ) async throws -> [ComposedUnit]? {
        guard let scores = try await spanScores(handle, ids: Self.memberIDs(units), query: query) else { return nil }
        return ComposedRecallOperators.scoreUnits(units, signal: .span, memberScores: scores, aggregate: aggregate)
    }
}
