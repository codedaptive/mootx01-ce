import LocusKit

extension RecallCandidateBuffer {
    /// Min-max normalise every score column to [0, 1] across the `count` populated slots.
    ///
    /// For each column, finds the minimum and maximum across slots 0..<count, then
    /// scales each slot value to (value - min) / (max - min).
    ///
    /// When all values are identical (range == 0), the treatment depends on the value:
    ///   - All-zero column (lo == 0): no cache was registered; no measurement was taken.
    ///     Slots remain 0.0 — absent evidence contributes nothing to scoring.
    ///   - Non-zero uniform column (lo != 0): real measurements exist but produce no
    ///     relative ordering. Slots are set to 0.5 — "measured but informationally flat."
    ///
    /// NaN values are treated as 0 before normalisation so a pathological embed
    /// failure does not poison the MMR pass.
    ///
    /// Each column is normalised by an extracted copy to avoid Swift's exclusivity
    /// checker rejecting inout on stored properties accessed via `self`.
    mutating func normalizeFinals() {
        guard count > 0 else { return }
        #if MOOTX01_DEVELOPER
        magnitudes = ["locus": locus, "bm25": bm25, "vector": vector, "dense": dense, "fieldFit": fieldFit,
                      "coOccurrence": coOccurrence, "temporal": temporal, "graph": graph,
                      "preference": preference, "final": final]
        #endif
        locus        = normalizedCopy(of: locus)
        bm25         = normalizedCopy(of: bm25)
        vector       = normalizedCopy(of: vector)
        fieldFit     = normalizedCopy(of: fieldFit)
        coOccurrence = normalizedCopy(of: coOccurrence)
        temporal     = normalizedCopy(of: temporal)
        graph        = normalizedCopy(of: graph)
        preference   = normalizedCopy(of: preference)
        dense        = normalizedCopy(of: dense)
        final        = normalizedCopy(of: final)
    }

    /// Return a min-max scaled copy of `col` over the first `count` elements.
    ///
    /// - Replaces NaN with 0 before computing min/max.
    /// - All-zero column (absent signal): slots remain 0.0. No cache was registered;
    ///   contributing 0.0 is the correct neutral value for scoring.
    /// - Non-zero uniform column (measured-uniform signal): slots are set to 0.5,
    ///   conveying "measured but no relative ordering information."
    /// - Varying column: standard min-max scale to [0, 1].
    /// - Elements beyond `count` are copied unchanged (they are unpopulated slots).
    private func normalizedCopy(of col: [Float]) -> [Float] {
        var copy = col
        for i in 0..<count {
            if copy[i].isNaN { copy[i] = 0 }
        }
        var lo = copy[0]
        var hi = copy[0]
        for i in 1..<count {
            if copy[i] < lo { lo = copy[i] }
            if copy[i] > hi { hi = copy[i] }
        }
        let range = hi - lo
        if range == 0 {
            if lo == 0 {
                // All-zero column: no cache was registered; no measurement was taken.
                // Leave at 0.0 — absent evidence contributes nothing to scoring.
            } else {
                // Measured-uniform column: real measurements, no relative ordering.
                // Use 0.5 to convey "measured but informationally flat."
                for i in 0..<count { copy[i] = 0.5 }
            }
        } else {
            for i in 0..<count {
                copy[i] = (copy[i] - lo) / range
            }
        }
        return copy
    }
}
