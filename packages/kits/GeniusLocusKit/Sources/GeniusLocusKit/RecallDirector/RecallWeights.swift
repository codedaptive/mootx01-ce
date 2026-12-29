/// Per-lane weights for the Recall Director's scoring combiner.
///
/// Default weights are uniform across the six primary lanes. Additional
/// fields (`fieldFit`, `diversity`, `graph`) are zero by default and are
/// raised adaptively by `RecallWeights.adaptive` when the union profile
/// indicates those signals are informative.
public struct RecallWeights: Sendable {
    /// Weight for the LocusKit bitmap lane.
    public let locus: Float
    /// Weight for the BM25 keyword lane (CorpusKit).
    public let bm25: Float
    /// Weight for the vector similarity lane.
    public let vector: Float
    /// Weight for the span column (the span encoder's best span cosine per
    /// candidate, min-max normalised over the pool by the Ranker).
    public let span: Float
    /// Weight for the cross column (the pair classifier's best logit per
    /// candidate, min-max normalised over the pool by the Ranker). The column
    /// is absent, and its slice redistributed, on every recall that did not
    /// score it.
    public let cross: Float
    /// Weight for the matrix (co-occurrence / temporal) lane.
    public let matrix: Float
    /// Weight for the matrix field-fit signal (shared field values).
    public let fieldFit: Float
    /// Weight for the diversity / redundancy-penalty term.
    public let diversity: Float
    /// Weight for the graph coherence signal.
    public let graph: Float

    /// Uniform weights — all primary lanes contribute equally at 0.25
    /// (locus, bm25, vector, span, cross, matrix).
    ///
    /// `fieldFit`, `diversity`, and `graph` are 0.0; use
    /// `RecallWeights.adaptive` to compute signal-aware weights for a
    /// given query and union profile.
    public static let uniform = RecallWeights(
        locus: 0.25, bm25: 0.25, vector: 0.25, span: 0.25, cross: 0.25, matrix: 0.25,
        fieldFit: 0, diversity: 0, graph: 0
    )

    /// Create a fully specified weight set.
    ///
    /// - Parameters:
    ///   - locus:     Weight for the LocusKit bitmap lane.
    ///   - bm25:      Weight for the BM25 keyword lane.
    ///   - vector:    Weight for the vector similarity lane.
    ///   - span:      Weight for the span column.
    ///   - cross:     Weight for the cross column.
    ///   - matrix:    Weight for the matrix lane.
    ///   - fieldFit:  Weight for the matrix field-fit signal.
    ///   - diversity: Weight for the diversity / redundancy-penalty term.
    ///   - graph:     Weight for the graph coherence signal.
    public init(
        locus: Float,
        bm25: Float,
        vector: Float,
        span: Float,
        cross: Float,
        matrix: Float,
        fieldFit: Float,
        diversity: Float,
        graph: Float
    ) {
        self.locus     = locus
        self.bm25      = bm25
        self.vector    = vector
        self.span      = span
        self.cross     = cross
        self.matrix    = matrix
        self.fieldFit  = fieldFit
        self.diversity = diversity
        self.graph     = graph
    }
}
