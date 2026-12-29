// FoldResult.swift
//
// Part of the T-matrix temporal causality fold; the overview is in TemporalCausalityFold.swift.

import Foundation
import SubstrateTypes

// MARK: - Output types

/// Result of a `TemporalCausalityFold.fold` pass.
public struct FoldResult: Sendable {
    /// Aggregated per-key deltas in first-seen insertion order.
    /// Caller adds each delta to the T matrix.
    public let deltas: [(TemporalCausalityKey, Int64)]
    /// HLC of the last new entry processed, or `startWatermark`
    /// when no new entries were found.
    public let newWatermark: HLC
    /// DECAYED per-key weights (§6.8): each pair occurrence
    /// contributes exp(−age·ln2/τ) where age is measured from the pair's
    /// NEWER entry (the observation moment) to `decayNowMs`. Empty unless
    /// the fold was called with a decay clock — counts stay the canonical
    /// output; this projection is the arm surface beside them.
    public let weightedDeltas: [TemporalCausalityKey: Double]

    public init(deltas: [(TemporalCausalityKey, Int64)], newWatermark: HLC,
                weightedDeltas: [TemporalCausalityKey: Double] = [:]) {
        self.deltas = deltas
        self.newWatermark = newWatermark
        self.weightedDeltas = weightedDeltas
    }
}
