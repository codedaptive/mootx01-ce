// RecallSignalBudget: the resolved per-column budget and its resolution.

use std::collections::HashSet;

use crate::recall::RecallWeights;

use super::SignalColumn;

/// The resolved per-column budget.
#[derive(Debug, Clone, PartialEq)]
pub struct RecallSignalBudget {
    /// Effective budget for the locus column.
    pub locus: f32,
    /// Effective budget for the BM25 column.
    pub bm25: f32,
    /// Effective budget shared by the Hamming and dense columns (half each).
    pub vector: f32,
    /// Effective budget for the span column.
    pub span: f32,
    /// Effective budget for the cross column.
    pub cross: f32,
    /// Effective budget for the field-fit column.
    pub field_fit: f32,
    /// Effective budget shared by the coOccurrence and temporal columns (half each).
    pub matrix: f32,
    /// Effective budget for the graph column.
    pub graph: f32,
    /// Effective budget for the preference column (drawn from `weights.graph`).
    pub preference: f32,
    /// Multiplier on the fixed agreement bonus: `1.0` neutral, `0` excluded,
    /// otherwise the caller's signed scale.
    pub agreement: f32,
    /// The redistribution factor ρ = `total / included_total` every included
    /// column's budget was multiplied by: exactly 1.0 when no column is
    /// excluded (and in the all-excluded case, where nothing was scaled),
    /// greater than 1.0 otherwise. `union_best_mmr_select` multiplies the MMR
    /// similarity term by ρ so the diversity penalty keeps its pre-exclusion
    /// weight against a relevance score that redistribution grew by ρ.
    pub redistribution: f32,
    /// Columns excluded by a zero key or by absence. Scaled and suppressed
    /// columns are NOT excluded.
    pub excluded: HashSet<SignalColumn>,
}

impl RecallSignalBudget {
    /// Resolve the effective per-column budget.
    ///
    /// * `weights` — the adaptive weights step 8 produced.
    /// * `signal_weight` — resolver for a `signal:*` lane key (`1.0` when the
    ///   key is absent); the same resolver the per-lane keys use, so precedence
    ///   is identical.
    /// * `absent` — columns the coordinator found empty for this recall (an
    ///   empty signal store); excluded exactly as a zero key is.
    ///
    /// Byte-identical to `weights` when every key is neutral and `absent` is
    /// empty.
    pub fn resolve(
        weights: &RecallWeights,
        signal_weight: impl Fn(&str) -> f32,
        absent: &HashSet<SignalColumn>,
    ) -> RecallSignalBudget {
        // Adaptive budget per column, in summation order. Preference draws the
        // graph slice: the two columns share one budget.
        let base: [(SignalColumn, f32); 9] = [
            (SignalColumn::Locus, weights.locus),
            (SignalColumn::Bm25, weights.bm25),
            (SignalColumn::Vector, weights.vector),
            (SignalColumn::Span, weights.span),
            (SignalColumn::Cross, weights.cross),
            (SignalColumn::FieldFit, weights.field_fit),
            (SignalColumn::Matrix, weights.matrix),
            (SignalColumn::Graph, weights.graph),
            (SignalColumn::Preference, weights.graph),
        ];
        let mut excluded: HashSet<SignalColumn> = HashSet::new();
        let mut total: f32 = 0.0;
        let mut included_total: f32 = 0.0;
        // Signed scale per budgeted column, indexed by position in `base`.
        let mut signed: [f32; 9] = [1.0; 9];
        for (i, (column, w)) in base.iter().enumerate() {
            let s = signal_weight(column.lane_key());
            total += *w;
            if s == 0.0 || absent.contains(column) {
                excluded.insert(*column);
                signed[i] = 0.0;
            } else {
                included_total += *w;
                signed[i] = s;
            }
        }
        // Redistribution factor. `total / included_total` is exactly 1.0 when
        // nothing is excluded (IEEE: x / x == 1.0 for finite non-zero x). When
        // EVERY budgeted column is excluded there is nothing to redistribute
        // to; the factor is 1.0 and every column reads 0.
        let factor: f32 = if included_total > 0.0 { total / included_total } else { 1.0 };
        // Effective budget per budgeted column, in `base` order. The excluded
        // check is done here, before the agreement key can extend the set.
        let mut effective: [f32; 9] = [0.0; 9];
        for (i, (column, w)) in base.iter().enumerate() {
            if !excluded.contains(column) {
                effective[i] = signed[i] * *w * factor;
            }
        }
        // Agreement has no adaptive slice: its weight is the signed scale itself.
        let agreement = if absent.contains(&SignalColumn::Agreement) {
            0.0
        } else {
            signal_weight(SignalColumn::Agreement.lane_key())
        };
        if agreement == 0.0 {
            excluded.insert(SignalColumn::Agreement);
        }
        RecallSignalBudget {
            locus: effective[0],
            bm25: effective[1],
            vector: effective[2],
            span: effective[3],
            cross: effective[4],
            field_fit: effective[5],
            matrix: effective[6],
            graph: effective[7],
            preference: effective[8],
            agreement,
            redistribution: factor,
            excluded,
        }
    }
}
