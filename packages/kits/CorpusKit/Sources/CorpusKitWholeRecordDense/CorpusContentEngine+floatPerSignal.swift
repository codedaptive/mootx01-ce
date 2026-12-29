// CorpusContentEngine+floatPerSignal.swift
//
// One function of 231 lines; stays whole under the small-files conversion's no-logic-change rule.

import CorpusKit
import Foundation
import IntellectusLib
import SynapseKit

extension CorpusContentEngine {

    /// The per-signal float lane. `queryVectors` (model id → the query's
    /// embedding) lets a caller that already embedded the query skip the
    /// slot's `embedFloat`; a slot it does not name embeds `query` itself.
    /// `scope` (the `within:` reads) restricts the ranked rows to those
    /// content ids BEFORE the top-`limit` cut: a whole-content engine reads
    /// the scope's rows by id (`scopedFloatMatches`) and ranks every one of
    /// them; a passage engine's nearest read takes the admitted scan.
    /// Tombstoned ids (removed bit set) never rank. A whole-content scope drops them
    /// before its rows are read; every other read drops them after aggregation. Only
    /// an unscoped read widens its fetch (initially limit × 4, saturating at Int.max,
    /// then doubled) until `limit` live ids are found or the store runs out. An
    /// overflowing doubling is reported as storeError; a scoped read, whole-content
    /// or passage, never widens.
    func floatPerSignal(
        query: String, limit: Int, direction: SearchDirection, metric: FloatMetric = .cosine,
        selectedModelID: String? = nil, admittedContentIDs: Set<CorpusContentID>? = nil,
        queryVectors: [String: [Float]] = [:], scope: Set<CorpusContentID>? = nil
    ) async -> [(modelID: String, outcome: FloatLaneOutcome)] {
        // A passage engine's scoped nearest read is the admitted scan, which
        // maps each passage key to its content id before admitting it.
        let scopeByID = scope != nil && indexesWholeContent
        let admittedContentIDs = (scope != nil && !scopeByID && direction == .nearest) ? scope : admittedContentIDs
        // Select before probing: zero weights after a provider ran do not satisfy
        // an independent stored-signal request.
        let selectedSlots = slots.enumerated().filter {
            selectedModelID == nil || $0.element.provider.modelID == selectedModelID
        }
        guard limit > 0, !query.isEmpty else {
            return selectedSlots.map { (modelID: $0.element.provider.modelID, outcome: .emptyQuery) }
        }
        // Consume the forced-error seam for the DEFAULT slot (nearest path
        // only, as on `Corpus`).
        var forcedDefault: FloatLaneOutcome? = nil
        if direction == .nearest, selectedSlots.contains(where: { $0.offset == 0 }),
           let forced = _forcedFloatError {
            _forcedFloatError = nil
            Intellectus.report(.metric(
                name: "corpus.float_lane.store_error", value: 1.0,
                tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
            forcedDefault = .storeError(forced)
        }
        var results: [(modelID: String, outcome: FloatLaneOutcome)] = []
        results.reserveCapacity(selectedSlots.count)
        laneLoop: for (slotIndex, slot) in selectedSlots {
            if slotIndex == 0, let forced = forcedDefault {
                results.append((slot.provider.modelID, forced))
                continue
            }
            // An empty scope ranks nothing; it is not a dark lane.
            if let scope, scope.isEmpty {
                results.append((slot.provider.modelID, .hits([])))
                continue
            }
            let provider = slot.provider
            let probe: [Float]
            do {
                // A non-empty embedding the caller already made is the vector
                // `embedFloat(query)` returns for this slot; reuse it.
                let result: [Float]
                if let held = queryVectors[provider.modelID], !held.isEmpty {
                    result = held
                } else {
                    result = try await provider.embedFloat(query)
                }
                guard !result.isEmpty else {
                    Intellectus.report(.metric(
                        name: "corpus.float_lane.dark_provider", value: 1.0,
                        tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                    results.append((provider.modelID, .unavailableProviderOptOut))
                    continue
                }
                probe = result
            } catch SynapseKitError.embedFloatVocabMiss {
                Intellectus.report(.metric(
                    name: "corpus.float_lane.dark_vocab_miss", value: 1.0,
                    tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                results.append((provider.modelID, .unavailableNoVocabHit))
                continue
            } catch {
                Intellectus.report(.metric(
                    name: "corpus.float_lane.dark_provider", value: 1.0,
                    tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                results.append((provider.modelID, .unavailableProviderOptOut))
                continue
            }
            // Tombstoned ids leave a scope before its rows are read. A scope that is entirely
            // tombstoned ranks nothing, which reports the same outcome as a read with no rows.
            let liveScope: Set<CorpusContentID>?
            if let scope {
                do {
                    let removed = try await removedAmong(scope)
                    liveScope = scope.subtracting(removed)
                } catch {
                    Intellectus.report(.metric(
                        name: "corpus.float_lane.store_error", value: 1.0,
                        tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                    results.append((provider.modelID, .storeError(error)))
                    continue laneLoop
                }
            } else {
                liveScope = nil
            }
            if let liveScope, liveScope.isEmpty {
                Intellectus.report(.metric(
                    name: "corpus.float_lane.dark_no_rows", value: 1.0,
                    tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                results.append((provider.modelID, .unavailableNoFloatRows))
                continue laneLoop
            }
            // A passage engine's scoped nearest read admits the live scope; every other read
            // admits the caller's set, or every row.
            let admitted = (scope != nil && !scopeByID && direction == .nearest)
                ? liveScope : admittedContentIDs

            // One lane read of at most `k` unit matches. A whole-content scope reads every
            // in-scope row by id and takes no `k`.
            func fetch(_ k: Int) async throws -> [VectorMatch] {
                if scopeByID, let liveScope {
                    return try await scopedFloatMatches(
                        probe: probe, modelID: provider.modelID, scope: liveScope,
                        direction: direction, metric: metric)
                }
                if scope != nil, direction == .farthest {
                    throw SynapseKitError.invalidPayload(
                        "scoped farthest reads need whole-content units; this engine indexes passages")
                }
                switch direction {
                case .nearest:
                    if let representation = RIRepresentation.resolve(modelID: provider.modelID),
                       representation != .fp32_2048 {
                        guard metric == .cosine else {
                            throw SynapseKitError.invalidPayload("RI int8 profiles support cosine nearest reads only")
                        }
                        return try await vectorStore.findNearestRIRepresentation(
                            probe: probe, representation: representation, limit: k,
                            acceptingItemID: { itemID in
                                admitted?.contains(IndexUnitIdentity.contentID(fromItemKey: itemID)) ?? true
                            })
                    } else if let admitted {
                        return try await vectorStore.findNearestFloat(
                            probe: probe, modelID: provider.modelID, limit: k, metric: metric,
                            acceptingItemID: { admitted.contains(IndexUnitIdentity.contentID(fromItemKey: $0)) })
                    } else {
                        return try await vectorStore.findNearestFloat(
                            probe: probe, modelID: provider.modelID, limit: k, metric: metric)
                    }
                case .farthest:
                    if let representation = RIRepresentation.resolve(modelID: provider.modelID),
                       representation != .fp32_2048 {
                        throw SynapseKitError.invalidPayload("RI int8 profiles support cosine nearest reads only")
                    }
                    return try await vectorStore.findFarthestFloat(
                        probe: probe, modelID: provider.modelID, limit: k, metric: metric)
                }
            }

            var fetchK = CandidateWindow.initial(limit: limit, floor: 0)
            var ranked: [(itemID: String, similarity: Float)] = []
            widening: while true {
                let matches: [VectorMatch]
                do {
                    matches = try await fetch(fetchK)
                } catch {
                    Intellectus.report(.metric(
                        name: "corpus.float_lane.store_error", value: 1.0,
                        tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                    results.append((provider.modelID, .storeError(error)))
                    continue laneLoop
                }
                guard !matches.isEmpty else {
                    Intellectus.report(.metric(
                        name: "corpus.float_lane.dark_no_rows", value: 1.0,
                        tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                    results.append((provider.modelID, .unavailableNoFloatRows))
                    continue laneLoop
                }
                // Aggregate unit hits to canonical content IDs — DIRECT identity;
                // a passage key parses to its content ID, a whole-content key IS it.
                var byContent: [String: Float] = [:]
                for match in matches {
                    let id = IndexUnitIdentity.contentID(fromItemKey: match.itemID)
                    let similarity = 1.0 - Float(match.distance) / 10_000.0
                    switch direction {
                    case .nearest:
                        byContent[id] = max(byContent[id] ?? -Float.greatestFiniteMagnitude, similarity)
                    case .farthest:
                        byContent[id] = min(byContent[id] ?? Float.greatestFiniteMagnitude, similarity)
                    }
                }
                // A whole-content scope was filtered before its read. Every other read drops
                // its tombstones here, after aggregation.
                if !scopeByID {
                    let removed: Set<CorpusContentID>
                    do {
                        removed = try await removedAmong(Set(byContent.keys))
                    } catch {
                        Intellectus.report(.metric(
                            name: "corpus.float_lane.store_error", value: 1.0,
                            tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                        results.append((provider.modelID, .storeError(error)))
                        continue laneLoop
                    }
                    for id in removed { byContent[id] = nil }
                }
                ranked = byContent.map { (itemID: $0.key, similarity: $0.value) }
                ranked.sort { a, b in
                    if a.similarity != b.similarity {
                        switch direction {
                        case .nearest: return a.similarity > b.similarity
                        case .farthest: return a.similarity < b.similarity
                        }
                    }
                    return a.itemID < b.itemID
                }
                // Widen while `limit` live ids are missing and the read came back full: the store
                // may hold more rows. A short read is the whole store, so it ends the widening.
                // A scoped read never widens: its scope is the whole candidate set, so the
                // ranking it has is the answer.
                if scope != nil || ranked.count >= limit || matches.count < fetchK { break widening }
                guard let next = CandidateWindow.doubled(fetchK) else {
                    Intellectus.report(.metric(
                        name: "corpus.float_lane.store_error", value: 1.0,
                        tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                    results.append((provider.modelID, .storeError(
                        CorpusKitError.storeUnavailable(CandidateWindow.overflowMessage))))
                    continue laneLoop
                }
                fetchK = next
            }
            guard !ranked.isEmpty else {
                Intellectus.report(.metric(
                    name: "corpus.float_lane.dark_no_rows", value: 1.0,
                    tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                results.append((provider.modelID, .unavailableNoFloatRows))
                continue laneLoop
            }
            let hits = Array(ranked.prefix(limit))
            Intellectus.report(.metric(
                name: "corpus.float_lane.hit", value: Double(hits.count),
                tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
            results.append((provider.modelID, .hits(hits)))
        }
        return results
    }
}
