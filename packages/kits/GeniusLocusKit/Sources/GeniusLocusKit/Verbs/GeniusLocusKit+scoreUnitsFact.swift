// GeniusLocusKit+scoreUnitsFact.swift
//
// One handle-scoped atomic of composed recall. The set, and the rule that
// only `hydrateUnits` reads bodies, are in GeniusLocusKit+chainWalk.swift's header.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// The `fact` column: the facts the query matches
    /// (`factsMatchingText`, the first `factSeedDepth`), then the memories
    /// that state them (`memoriesForFacts`, `factMatchesPerFact` per fact).
    /// A member that is one of those memories has value 1, any other member
    /// 0; the values are aggregated per unit by `aggregate` (so `.max` is
    /// "some member states a matched fact", `.sum` counts such members,
    /// `.mean` is their share).
    /// `now` is the caller's instant, passed to the fact-to-memory read's drawer recall (SPEC I-8); the recall
    /// only stamps it on trace rows, and none are written here.
    func scoreUnitsFact(
        _ handle: EstateHandle, units: [ComposedUnit], query: String, aggregate: ScoreAggregate, now: Date
    ) async throws -> [ComposedUnit] {
        _ = try estate(for: handle)
        var scores: [String: Double] = [:]
        if !Self.memberIDs(units).isEmpty {
            let matched = try await factsMatchingText(
                handle, text: query, limit: ComposedRecallOperators.factSeedDepth)
            if !matched.isEmpty {
                let stated = try await memoriesForFacts(
                    handle, factIDs: matched.map(\.factID), limit: ComposedRecallOperators.factMatchesPerFact,
                    now: now)
                for matches in stated.values {
                    for match in matches { scores[match.drawerID] = 1 }
                }
            }
        }
        return ComposedRecallOperators.scoreUnits(units, signal: .fact, memberScores: scores, aggregate: aggregate)
    }
}
