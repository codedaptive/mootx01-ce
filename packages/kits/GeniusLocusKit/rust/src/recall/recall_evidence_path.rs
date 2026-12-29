// RecallEvidencePath: the evidence lane that contributed a hit.

/// The evidence lane that contributed a hit to a recall result.
///
/// Used as a bit-set key in `RecallHit.sources` and in the
/// coordinator's source-mask book-keeping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecallEvidencePath {
    /// Bitmap-index scan through LocusKit (locusOnly lane).
    LocusBitmap,
    /// Knowledge-graph traversal through LocusKit.
    LocusGraph,
    /// BM25 keyword score from CorpusKit.
    CorpusBm25,
    /// Hamming-distance vector match.
    VectorHamming,
    /// Dense float-embedding cosine match (Lane D) — the TRUE float vector
    /// lane, distinct from the 256-bit SimHash-Hamming `VectorHamming` lane.
    VectorDense,
    /// Matrix field-fit signal: the correlation mass of the field values a
    /// candidate shares with the query anchor.
    MatrixFieldPresence,
    /// Matrix co-occurrence signal.
    MatrixCorrelation,
    /// Matrix co-occurrence count.
    MatrixCoOccurrence,
    /// Matrix temporal decay signal.
    MatrixTemporal,
    /// Graph coherence across the association graph.
    GraphCoherence,
    /// Learned-preference signal from Bradley-Terry training.
    LearnedPreference,
}

impl RecallEvidencePath {
    pub fn raw_value(&self) -> &'static str {
        match self {
            Self::LocusBitmap         => "locusBitmap",
            Self::LocusGraph          => "locusGraph",
            Self::CorpusBm25          => "corpusBM25",
            Self::VectorHamming       => "vectorHamming",
            Self::VectorDense         => "vectorDense",
            Self::MatrixFieldPresence => "matrixFieldPresence",
            Self::MatrixCorrelation   => "matrixCorrelation",
            Self::MatrixCoOccurrence  => "matrixCoOccurrence",
            Self::MatrixTemporal      => "matrixTemporal",
            Self::GraphCoherence      => "graphCoherence",
            Self::LearnedPreference   => "learnedPreference",
        }
    }
}
