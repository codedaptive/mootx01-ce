// AssociationRuleMining.swift
//
// Pairwise association-rule mining over the co-occurrence matrix O
// (cookbook § 6.3). The substrate accumulates `MatrixO` on every
// capture/mutate/expunge; this engine lifts inspectable single-
// antecedent → single-consequent rules off it.
//
// Pairwise-only, by the shape of `MatrixO`: `applyRow` iterates all
// ordered (i, j) field pairs of a row INCLUDING i == j, so the
// diagonal is retained — `O[(f,v),(f,v)]` is single-item support and
// `O[(fi,vi),(fj,vj)]` is 2-itemset support. That is enough for
// pairwise {A}→{B} rules. For k>2 multi-antecedent patterns such as
// {A,B}→{C}, use `AprioriMining.mine(rows:thresholds:)` in
// `AprioriMining.swift`, which implements standard Apriori over
// `RowAttributeView` row-replay data and supports configurable `maxK`
// up to any itemset depth (free-function wrapper `mineAprioriRules`
// in `mineAprioriRules.swift`).
//
// Two contract points the engine relies on (both verified against
// `SubstrateTypes/MatrixO.swift`):
//
//   1. Single-item support comes from `MatrixO`'s retained diagonal
//      (`O[A,A]`), NOT from `MatrixF` — `MatrixF` counts per-BIT
//      presence (216 cells, 36 fields × 6 bits), the wrong
//      denominator for a 6-bit field VALUE.
//   2. The diagonal is excluded when EMITTING rules: `O[A,A]` is
//      where support comes from, but an `A → A` self-rule would have
//      confidence ≡ 1 and carries no information.
//
// Metrics, with `N` = activeRowCount (injected by the caller, never
// derived from the matrix):
//
//     support(A,B)    = O[A,B] / N
//     confidence(A→B) = O[A,B] / O[A,A]
//     lift            = (O[A,B] · N) / (O[A,A] · O[B,B])
//     leverage        = O[A,B]/N − (O[A,A]/N)(O[B,B]/N)
//     conviction      = (1 − O[B,B]/N) / (1 − confidence)
//                       (+inf when confidence == 1)
//
// Pure engine: `MatrixO` + active row count + thresholds in, ranked
// `[AssociationRule]` out. No estate, no clocks, no randomness;
// invariant B-1 (no substrate access) holds.

import SubstrateTypes

/// Mines pairwise association rules from a co-occurrence matrix.
///
/// Rules are emitted only for OBSERVED co-occurrences — the
/// off-diagonal cells `MatrixO` actually stores (the matrix drops
/// zero cells, so absent pairs have no observed support and yield
/// no rule regardless of thresholds).
///
/// - Parameters:
///   - matrix: the co-occurrence matrix O. Read-only input; the
///     retained diagonal supplies single-item support.
///   - activeRowCount: `N`, the number of active rows the matrix was
///     accumulated over. Injected by the caller — the engine never
///     derives it (the matrix has no row count). `N <= 0` returns
///     empty.
///   - thresholds: minimum support and confidence gates.
/// - Returns: rules sorted ascending on the packed
///   `(antecedent, consequent)` key. The pair is unique per rule, so
///   the order is total with no residual ties.
public func mineAssociationRules(
    matrix: MatrixO,
    activeRowCount: Int64,
    thresholds: MiningThresholds
) -> [AssociationRule] {
    return AssociationRuleEngine.mine(
        matrix: matrix,
        activeRowCount: activeRowCount,
        thresholds: thresholds
    )
}
