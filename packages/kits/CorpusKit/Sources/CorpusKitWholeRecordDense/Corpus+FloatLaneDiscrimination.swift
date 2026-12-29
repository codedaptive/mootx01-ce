// Corpus+FloatLaneDiscrimination.swift
//
// The per-signal discrimination signal of the legacy `Corpus` actor's dense
// float lane.

import CorpusKit
import Foundation

extension Corpus {

    /// Compute a `FloatDiscriminationSignal` from a `FloatLaneOutcome`.
    ///
    /// Returns non-nil only for `.hits` with at least one result. The relative spread
    /// `(maxSim − minSim) / max(maxSim, 0.001)` is computed from the FIRST and LAST
    /// elements of the already-sorted similarity list — O(1), zero extra I/O.
    ///
    /// This helper is shared by `floatNearestPerSignalWithDiscrimination` on both
    /// `Corpus` and `CorpusContentEngine` so the measurement is defined once.
    nonisolated internal static func discriminationSignal(
        from outcome: FloatLaneOutcome
    ) -> FloatDiscriminationSignal? {
        guard case .hits(let hits) = outcome, !hits.isEmpty else { return nil }
        // `.hits` is sorted nearest-first (highest cosine first) for nearest recall.
        // maxSim is hits[0].similarity; minSim is hits.last!.similarity.
        let maxSim = hits[0].similarity
        let minSim = hits[hits.endIndex - 1].similarity
        // Guard against non-positive maxSim: cosines can be negative on an
        // insufficiently trained basis; treat that regime as saturated (spread = 0).
        let spread = maxSim > 0.001 ? (maxSim - minSim) / maxSim : 0.0
        return FloatDiscriminationSignal(
            relativeSpread: max(0.0, spread),
            hitCount: hits.count)
    }

    /// Per-signal dense float nearest recall WITH per-query discrimination signal.
    ///
    /// Same semantics and return shape as `floatNearestPerSignal`, but each entry
    /// carries an optional `FloatDiscriminationSignal` alongside the outcome.
    /// The discrimination signal is non-nil exactly when the outcome is `.hits` with
    /// at least one result; it is `nil` for all dark-lane outcomes.
    ///
    /// **Discrimination computation:**
    /// For each `.hits` outcome, `relativeSpread = (maxSim − minSim) / max(maxSim, 0.001)`
    /// where `maxSim` and `minSim` are the first and last cosines of the already-sorted
    /// ranked list. This is O(1) and adds no store access or embed calls.
    ///
    /// **Policy boundary:** CorpusKit computes and exposes; calling code decides.
    /// No behaviour change inside this method or anywhere in CorpusKit — measurement only.
    /// RecallDirector (GLK) is the policy consumer: it discounts the dense contribution
    /// when the lane self-reports degeneracy. Standalone CorpusKit consumers may use
    /// the signal for their own fusion decisions.
    ///
    /// - Parameters:
    ///   - query: the query text.
    ///   - limit: maximum number of matches per signal.
    /// - Returns: `(modelID, outcome, discrimination)` triples, one per held signal,
    ///   in slot order. `discrimination` is nil for non-`.hits` outcomes.
    public func floatNearestPerSignalWithDiscrimination(
        query: String,
        limit: Int
    ) async -> [(modelID: String, outcome: FloatLaneOutcome, discrimination: FloatDiscriminationSignal?)] {
        // Delegate to the existing per-signal call, then compute discrimination from
        // each `.hits` outcome's already-sorted similarity list. The existing function
        // handles the forced-error test seam and all dark-lane paths, so this wrapper
        // stays thin and does not duplicate that logic.
        let perSignal = await floatNearestPerSignal(query: query, limit: limit)
        return perSignal.map { entry in
            let discrimination: FloatDiscriminationSignal? = Self.discriminationSignal(from: entry.outcome)
            return (modelID: entry.modelID, outcome: entry.outcome, discrimination: discrimination)
        }
    }
}
