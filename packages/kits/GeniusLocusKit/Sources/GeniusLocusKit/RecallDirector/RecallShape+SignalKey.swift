extension RecallShape {
    // MARK: - Column-budget keys

    /// The `signal:*` lane keys that exclude or scale a WHOLE scoring
    /// column of the unionBest `.matrixAware` weighted score with budget
    /// redistribution. Spelled once here so a preset or an optimizer emission
    /// cannot mistype a key into a silent no-op. Each key names a
    /// `RecallSignalBudget.Column`.
    public enum SignalKey {
        /// The locus (bitmap-lane) column budget.
        public static let locus = "signal:locus"
        /// The BM25 column budget.
        public static let bm25 = "signal:bm25"
        /// The vector budget shared by the Hamming and dense columns.
        public static let vector = "signal:vector"
        /// The span column budget (the span encoder's best span cosine).
        /// Distinct from `encoder`, which switches the column's scoring off.
        public static let span = "signal:span"
        /// The cross column budget (the pair classifier's best logit).
        public static let cross = "signal:cross"
        /// The field-fit column budget.
        public static let fieldFit = "signal:fieldFit"
        /// The matrix budget shared by the coOccurrence and temporal columns.
        public static let matrix = "signal:matrix"
        /// The graph column budget.
        public static let graph = "signal:graph"
        /// The preference column budget (drawn from the graph slice).
        public static let preference = "signal:preference"
        /// The fixed signal-agreement bonus.
        public static let agreement = "signal:agreement"
        /// The span column switch (contract sheet §8): `0` leaves the column
        /// unscored, any other value scores it. Not a scoring column — it has no
        /// budget slice and never redistributes — so it is not in `all`.
        public static let encoder = "signal:encoder"
        /// The fact-vector recall signal's stage switch, keyed by the signal id
        /// `facts.vectors`. Like `encoder` it is a stage switch, not a scoring
        /// column: no budget slice, never redistributes, not in `all`. No
        /// recall stage reads it yet; its consumer is the recall signal
        /// registry, which is not built.
        public static let facts = "signal:facts"
        /// Every column-budget key, in step-9 column order.
        public static let all: [String] = [locus, bm25, vector, span, cross, fieldFit, matrix, graph, preference, agreement]
    }
}
