// Corpus+FloatLanePerSignal.swift
//
// Per-signal dense float nearest and farthest recall of the legacy `Corpus`
// actor, one outcome per held provider slot.

import CorpusKit
import Foundation
import IntellectusLib
import OSLog
import SynapseKit

extension Corpus {

    /// Per-signal dense float nearest-neighbour recall, the seam for RRF fusion.
    ///
    /// Runs the dense float lane independently for EVERY held provider slot,
    /// each queried against its own modelID float index, and returns one ranked
    /// `FloatLaneOutcome` per signal tagged by that signal's `modelID`. The
    /// outcome ordering follows slot (construction) order, so `[0]` is always
    /// the default signal.
    ///
    /// Each signal's per-source similarity ranking is exposed separately,
    /// preserving the `FloatLaneOutcome` dark-lane observability per signal (a
    /// signal whose provider opted out reports `.unavailableProviderOptOut`; one
    /// with no rows reports `.unavailableNoFloatRows`; and so on). NO fusion
    /// happens here: the caller decides how to combine the per-signal lists.
    ///
    /// For N=1 this returns a single-element array whose only outcome equals what
    /// `floatNearest(query:limit:)` would return — same default-signal mechanics.
    ///
    /// - Parameters:
    ///   - query: the query text.
    ///   - limit: maximum number of matches per signal.
    /// - Returns: `(modelID, outcome)` pairs, one per held signal, in slot order.
    ///   An empty query or zero limit returns one `.emptyQuery` outcome per
    ///   signal (no store access), mirroring the single-signal no-op guard.
    public func floatNearestPerSignal(
        query: String,
        limit: Int
    ) async -> [(modelID: String, outcome: FloatLaneOutcome)] {
        // No-op guard mirrors floatNearest: an empty query / zero limit yields a
        // per-signal .emptyQuery without touching the store. Returning one entry
        // per signal keeps the result shape stable (the caller can still see
        // every signal's modelID).
        guard limit > 0, !query.isEmpty else {
            return slots.map { (modelID: $0.provider.modelID, outcome: .emptyQuery) }
        }

        // Test-only hook: a forced store error is consumed for the DEFAULT slot
        // (slot 0), mirroring the single-signal `floatNearest(query:limit:)`
        // contract. GLK's dense lane consumes this method, so the store-error dark
        // contract must remain observable through the per-signal path: the default
        // signal reports `.storeError`, other slots run normally. The seam is
        // single-use and consumed here exactly as the single-signal entry does.
        var forcedDefaultStoreError: FloatLaneOutcome? = nil
        if let forced = _forcedFloatError {
            _forcedFloatError = nil
            floatLaneLog.error("floatNearestPerSignal: findNearestFloat failed (default signal) — \(forced, privacy: .public)")
            Intellectus.report(.metric(
                name: "corpus.float_lane.store_error",
                value: 1.0,
                tags: ["kit": "CorpusKit"],
                ts: Date().timeIntervalSince1970
            ))
            forcedDefaultStoreError = .storeError(forced)
        }

        var results: [(modelID: String, outcome: FloatLaneOutcome)] = []
        results.reserveCapacity(slots.count)
        for (index, slot) in slots.enumerated() {
            let provider = slot.provider
            // Slot 0 (default signal) honours the forced-error seam if installed;
            // all other slots — and slot 0 when no seam is set — run the real lane.
            let outcome: FloatLaneOutcome
            if index == 0, let forced = forcedDefaultStoreError {
                outcome = forced
            } else {
                outcome = await floatNearest(provider: provider, query: query, limit: limit)
            }
            results.append((modelID: provider.modelID, outcome: outcome))
        }
        return results
    }

    /// Per-signal dense float FARTHEST recall — the anti-similarity sibling of
    /// `floatNearestPerSignal`.
    ///
    /// Runs the dense float lane in the FARTHEST direction independently for
    /// EVERY held provider slot: each signal surfaces the most DISSIMILAR
    /// sources for its modelID ("find things UNLIKE this"), ranked least-similar
    /// first. The outcome shape, dark-lane observability, telemetry counters,
    /// and slot ordering are identical to `floatNearestPerSignal`; only the
    /// ranking objective differs (the store returns the farthest chunks, and a
    /// source's score is its WORST chunk cosine; see `floatNearest(provider:…)`).
    ///
    /// This is the seam GLK's RecallShape `antiSimilarLanes` consumes: a dense
    /// lane marked anti-similar queries this method instead of
    /// `floatNearestPerSignal`, so the dissimilar candidates flow into the same
    /// RRF/consensus fold.
    ///
    /// The forced-error test seam is NOT consulted here. It is nearest-path
    /// test infrastructure (`floatNearest`/`floatNearestPerSignal` only), so the
    /// farthest path always runs the real lane.
    ///
    /// - Parameters:
    ///   - query: the query text.
    ///   - limit: maximum number of matches per signal.
    /// - Returns: `(modelID, outcome)` pairs, one per held signal, in slot
    ///   order. An empty query or zero limit returns one `.emptyQuery` outcome
    ///   per signal (no store access), mirroring the nearest no-op guard.
    public func floatFarthestPerSignal(
        query: String,
        limit: Int
    ) async -> [(modelID: String, outcome: FloatLaneOutcome)] {
        guard limit > 0, !query.isEmpty else {
            return slots.map { (modelID: $0.provider.modelID, outcome: .emptyQuery) }
        }

        var results: [(modelID: String, outcome: FloatLaneOutcome)] = []
        results.reserveCapacity(slots.count)
        for slot in slots {
            let provider = slot.provider
            let outcome = await floatNearest(
                provider: provider, query: query, limit: limit, direction: .farthest)
            results.append((modelID: provider.modelID, outcome: outcome))
        }
        return results
    }
}
