/// The evidence lane that contributed a hit to a recall result.
public enum RecallEvidencePath: String, Sendable, Codable, CaseIterable {
    /// Bitmap-index scan through LocusKit (locusOnly lane).
    case locusBitmap
    /// Knowledge-graph traversal through LocusKit.
    case locusGraph
    /// BM25 keyword score from CorpusKit.
    case corpusBM25
    /// Hamming-distance vector match.
    case vectorHamming
    /// Dense float-embedding cosine match (Lane D) — the TRUE float vector
    /// lane, distinct from the 256-bit SimHash-Hamming `vectorHamming` lane.
    case vectorDense
    /// Matrix field-fit signal: the correlation mass (C = F / liveRowCount per
    /// cell) of the bitmap field values a candidate shares with the query
    /// anchor. Populated by RecallDirector step 5.6 when scoring is
    /// `.matrixAware` and a MatrixTier is registered. Contributes to the
    /// `fieldFit` buffer column.
    case matrixFieldPresence
    /// Matrix correlation signal (C = F / liveRowCount), the per-cell weight
    /// the field-fit score sums in the matrixAware weighted pipeline.
    case matrixCorrelation
    /// Matrix co-occurrence count. The O[query, candidate] score summed over all
    /// (queryCoord, candidateCoord) pairs and normalised by liveRowCount.
    /// Populated by RecallDirector step 5.6 into the `coOccurrence` buffer column.
    case matrixCoOccurrence
    /// Matrix temporal decay signal. The T[source, target, lag] score summed over
    /// active lag buckets and normalised by liveRowCount. Populated by
    /// RecallDirector step 5.6 into the `temporal` buffer column.
    case matrixTemporal
    /// Graph coherence across the association graph.
    case graphCoherence
    /// Learned-preference signal from Bradley-Terry training.
    case learnedPreference
}
