extension RecallSignalBudget {
    /// Resolve the effective per-column budget.
    ///
    /// - Parameters:
    ///   - weights: the adaptive weights step 8 produced.
    ///   - signalWeight: the resolver for a `signal:*` lane key (shape-explicit,
    ///     else provisioned, else `1.0`). It is the same closure step 9 uses for
    ///     the per-lane keys, so precedence is identical.
    ///   - absentColumns: columns the director found empty for this recall.
    /// - Returns: the resolved budget; byte-identical to `weights` when every key
    ///   is neutral and `absentColumns` is empty.
    static func resolve(
        weights: RecallWeights,
        signalWeight: (String) -> Float,
        absentColumns: Set<Column>
    ) -> RecallSignalBudget {
        // Adaptive budget per column, in summation order. Preference draws the
        // graph slice (the shared-budget rule of step 9).
        let base: [(Column, Float)] = [
            (.locus, weights.locus),
            (.bm25, weights.bm25),
            (.vector, weights.vector),
            (.span, weights.span),
            (.cross, weights.cross),
            (.fieldFit, weights.fieldFit),
            (.matrix, weights.matrix),
            (.graph, weights.graph),
            (.preference, weights.graph),
        ]
        var excluded: Set<Column> = []
        var total: Float = 0
        var includedTotal: Float = 0
        var signed: [Column: Float] = [:]
        for (column, w) in base {
            let s = signalWeight(column.laneKey)
            total += w
            if s == 0 || absentColumns.contains(column) {
                excluded.insert(column)
                signed[column] = 0
            } else {
                includedTotal += w
                signed[column] = s
            }
        }
        // Redistribution factor. `total / includedTotal` is exactly 1.0 when
        // nothing is excluded (IEEE: x / x == 1.0 for finite non-zero x). When
        // EVERY budgeted column is excluded there is nothing to redistribute
        // to; the factor is 1.0 and every column reads 0.
        let factor: Float = includedTotal > 0 ? total / includedTotal : 1.0
        func effective(_ column: Column, _ w: Float) -> Float {
            excluded.contains(column) ? 0 : (signed[column] ?? 1.0) * w * factor
        }
        // Agreement has no adaptive slice: its weight is the signed scale itself.
        let agreementScale = absentColumns.contains(.agreement) ? 0 : signalWeight(Column.agreement.laneKey)
        if agreementScale == 0 { excluded.insert(.agreement) }
        return RecallSignalBudget(
            locus: effective(.locus, weights.locus),
            bm25: effective(.bm25, weights.bm25),
            vector: effective(.vector, weights.vector),
            span: effective(.span, weights.span),
            cross: effective(.cross, weights.cross),
            fieldFit: effective(.fieldFit, weights.fieldFit),
            matrix: effective(.matrix, weights.matrix),
            graph: effective(.graph, weights.graph),
            preference: effective(.preference, weights.graph),
            agreement: agreementScale,
            redistribution: factor,
            excluded: excluded
        )
    }
}
