/// The per-column weight budget the unionBest `.matrixAware` weighted score
/// (RecallDirector step 9) applies AFTER `signal:*` exclusion and
/// redistribution.
///
/// `RecallWeights.adaptive` hands step 9 a budget per scoring column. A column
/// that carries no signal would still consume its budget: the term evaluates to
/// `weight × 0` and the mass the optimizer assigned to it is silently lost. The
/// agreement and pinned bonuses are FIXED magnitudes (0.05) outside the
/// normalised budget, so every lost slice makes those constants relatively
/// heavier. This type makes the loss explicit: an EXCLUDED column drops out of
/// the budget and the budget it held is redistributed proportionally over the
/// columns that remain, so the included columns always sum to the same total
/// the optimizer assigned. The factor the included columns grew by is exposed as
/// `redistribution`: step 10 scales the MMR similarity term by it, so column
/// exclusion changes the score's magnitude but never the relevance-versus-
/// diversity balance the MMR admits candidates on.
///
/// ## Column keys (`RecallShape` lane keys, namespace `signal:`)
///
/// Every weighted column of step 9 has one key; a key steers the WHOLE column
/// (both halves of a shared budget):
///
///   - `signal:locus`      — `weights.locus` × the locus column.
///   - `signal:bm25`       — `weights.bm25` × the BM25 column.
///   - `signal:vector`     — `weights.vector`, shared half/half by the Hamming
///                           column and the dense float column.
///   - `signal:span`       — `weights.span` × the span column (the span
///                           encoder's best span cosine, normalised over the
///                           pool by the Ranker); absent when no row was scored.
///   - `signal:cross`      — `weights.cross` × the cross column (the pair
///                           classifier's best logit, normalised over the pool
///                           by the Ranker); absent on a recall that did not
///                           score it, which is every recall without a
///                           directive, a configured signal log or a formula
///                           that reads the column.
///   - `signal:fieldFit`   — `weights.fieldFit` × the field-fit column.
///   - `signal:matrix`     — `weights.matrix`, shared half/half by the
///                           coOccurrence and temporal columns.
///   - `signal:graph`      — `weights.graph` × the graph column.
///   - `signal:preference` — the preference column, which draws the SAME
///                           `weights.graph` slice as graph (RecallWeights has
///                           no preference field; the two cold-path signals
///                           share one budget).
///   - `signal:agreement`  — the fixed signal-agreement bonus. It has no slice
///                           in `RecallWeights`, so excluding it removes the
///                           bonus and redistributes nothing.
///
/// ## Semantics of a `signal:*` weight `s`
///
///   - key absent, or `s == 1.0` — NEUTRAL. The column keeps its adaptive
///     budget exactly. With every key neutral and no absent column the
///     resolved budget is BYTE-IDENTICAL to `RecallWeights` (the back-compat
///     contract: `total / total` is exactly 1.0 in IEEE arithmetic and
///     `1.0 × w × 1.0` is exactly `w`).
///   - `s == 0` — EXCLUDE. The column's budget is removed from the included
///     total and the remaining included columns are scaled by
///     `total / includedTotal` so they still sum to `total`.
///   - `s < 0`  — SUPPRESS. The column's contribution is SUBTRACTED (the same
///     demotion semantics the per-lane keys carry). A suppressed column stays
///     IN the included total; suppression never triggers redistribution.
///   - any other `s > 0` — SCALE. The column's budget is multiplied by `s`.
///     Scaling never triggers redistribution either; only exclusion does.
///
/// The per-lane keys (`locus`, `bm25`, `hamming`, `dense`, `fieldFit`,
/// `coOccurrence`, `temporal`, `graph`, `preference`) scale a column's term
/// WITHOUT redistribution and compose multiplicatively on top of this budget.
///
/// ## Absent columns (automatic rule)
///
/// `absentColumns` names columns whose signal store is empty for this
/// recall: no MatrixTier rows behind fieldFit/coOccurrence/temporal, no graph
/// cache entry for any candidate, no preference mark for any candidate, no
/// span or cross value scored for any candidate (NaN throughout). An
/// absent column is excluded exactly as `s == 0` is, without any shape
/// having asked for it. The director decides absence; this type only applies
/// it, so the arithmetic stays a pure function the conformance vectors can
/// pin.
struct RecallSignalBudget: Equatable, Sendable {

    /// The ten steerable columns, in the fixed order the budget sums them; the
    /// order is load-bearing for byte-identical sums of `total` and `includedTotal`.
    enum Column: String, CaseIterable, Sendable {
        case locus, bm25, vector, span, cross, fieldFit, matrix, graph, preference, agreement

        /// The `RecallShape` lane key that steers this column.
        var laneKey: String { "signal:\(rawValue)" }
    }

    /// The lane-key prefix every column key carries.
    static let keyPrefix = "signal:"

    /// Effective budget for the locus column.
    var locus: Float
    /// Effective budget for the BM25 column.
    var bm25: Float
    /// Effective budget shared by the Hamming and dense columns (each takes half).
    var vector: Float
    /// Effective budget for the span column.
    var span: Float
    /// Effective budget for the cross column.
    var cross: Float
    /// Effective budget for the field-fit column.
    var fieldFit: Float
    /// Effective budget shared by the coOccurrence and temporal columns (each takes half).
    var matrix: Float
    /// Effective budget for the graph column.
    var graph: Float
    /// Effective budget for the preference column (drawn from `weights.graph`).
    var preference: Float
    /// Multiplier on the fixed signal-agreement bonus: `1.0` neutral, `0` excluded,
    /// otherwise the caller's signed scale.
    var agreement: Float

    /// The redistribution factor ρ = `total / includedTotal` every included
    /// column's budget was multiplied by: exactly 1.0 when no column is
    /// excluded (and in the all-excluded case, where nothing was scaled),
    /// greater than 1.0 otherwise. RecallDirector step 10 multiplies the MMR
    /// similarity term by ρ so the diversity penalty keeps its weight against
    /// a relevance score that redistribution grew by ρ. Unscaled, ρ = 2.67 on
    /// the MMR-2 fixture admitted two near-duplicates of the query into a
    /// three-hit result.
    var redistribution: Float

    /// Whether the column is excluded (budget zero by exclusion or absence),
    /// used by the director to decide which columns the explainer reports as
    /// dropped. Scaled and suppressed columns are NOT excluded.
    var excluded: Set<Column>
}
