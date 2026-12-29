extension RecallScoreVector {
    /// Create a score vector representing a pure locus-lane hit at full confidence.
    ///
    /// Used by the `locusOnly` lane where ordering is determined by
    /// LocusKit's own `RecallFrame` ordering, not by scoring math.
    /// All non-locus fields are 0.0; `final` equals the supplied `value`.
    ///
    /// - Parameter value: The locus-lane confidence score (typically 1.0).
    public static func locus(_ value: Float) -> RecallScoreVector {
        RecallScoreVector(
            locus: value,
            bm25: 0,
            vector: 0,
            fieldFit: 0,
            coOccurrence: 0,
            temporal: 0,
            graph: 0,
            preference: 0,
            redundancyPenalty: 0,
            final: value
        )
    }
}
