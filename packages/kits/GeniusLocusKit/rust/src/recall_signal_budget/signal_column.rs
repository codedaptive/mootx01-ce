// SignalColumn: the ten steerable columns, in the budget's summation order.

/// The ten steerable columns, in the fixed order the budget sums them. The
/// order is load-bearing for byte-identical results: `total` and
/// `included_total` accumulate in this exact order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalColumn {
    /// The locus (bitmap-lane) column.
    Locus,
    /// The BM25 column.
    Bm25,
    /// The vector budget shared half/half by the Hamming and dense columns.
    Vector,
    /// The span column (the span encoder's best span cosine, normalised over
    /// the pool by the Ranker); absent when no row was scored.
    Span,
    /// The cross column (the pair classifier's best logit, normalised over
    /// the pool by the Ranker); absent on a recall that did not score it.
    Cross,
    /// The field-fit column.
    FieldFit,
    /// The matrix budget shared half/half by coOccurrence and temporal.
    Matrix,
    /// The graph column.
    Graph,
    /// The preference column (draws the same `weights.graph` slice as graph).
    Preference,
    /// The fixed signal-agreement bonus (no budget slice).
    Agreement,
}

impl SignalColumn {
    /// Every budgeted column in summation order (agreement is not budgeted).
    pub const BUDGETED: [SignalColumn; 9] = [
        SignalColumn::Locus,
        SignalColumn::Bm25,
        SignalColumn::Vector,
        SignalColumn::Span,
        SignalColumn::Cross,
        SignalColumn::FieldFit,
        SignalColumn::Matrix,
        SignalColumn::Graph,
        SignalColumn::Preference,
    ];

    /// The `RecallShape` lane key that steers this column.
    pub fn lane_key(self) -> &'static str {
        match self {
            SignalColumn::Locus => "signal:locus",
            SignalColumn::Bm25 => "signal:bm25",
            SignalColumn::Vector => "signal:vector",
            SignalColumn::Span => "signal:span",
            SignalColumn::Cross => "signal:cross",
            SignalColumn::FieldFit => "signal:fieldFit",
            SignalColumn::Matrix => "signal:matrix",
            SignalColumn::Graph => "signal:graph",
            SignalColumn::Preference => "signal:preference",
            SignalColumn::Agreement => "signal:agreement",
        }
    }

    /// The stable short name used in logs and the explainer.
    pub fn name(self) -> &'static str {
        // The key without its `signal:` prefix.
        &self.lane_key()[7..]
    }
}
