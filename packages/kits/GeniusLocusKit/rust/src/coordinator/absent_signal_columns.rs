//! `EstateCoordinator::absent_signal_columns`: Name the scoring columns whose signal store is EMPTY
//! for this recall (COL-1 automatic rule).

use super::*;

impl EstateCoordinator {
    /// Name the scoring columns whose signal store is EMPTY for this recall
    /// (COL-1 automatic rule): such a column is excluded from the weighted score
    /// and its budget redistributed (`RecallSignalBudget`), instead of standing
    /// as a zero column that silently shifts weight onto the fixed agreement
    /// bonus. Read from the NORMALISED columns: `normalize_column` leaves an
    /// all-zero column at 0.0 and lifts a non-zero uniform column to 0.5, so
    /// "every slot reads 0" is exactly "no measurement was taken".
    ///   - FieldFit and Matrix are absent when no MatrixTier is registered or the
    ///     tier produced no measurement for any candidate (no matrix rows behind
    ///     the query coords).
    ///   - Graph is absent when no candidate has a graph score (no cache, or no
    ///     tunnels behind the frontier); Preference when no candidate carries a
    ///     preference mark.
    ///   - Locus is absent when the request carries query text: the column is the
    ///     candidate's RANK in the frame's eventTime DESC slice and the pool is
    ///     frame-filtered, so for a text query it measures recency, not relevance
    ///     (COL-1). Without query text the recency rank IS the requested ordering
    ///     (a structured browse), so the column stays.
    ///   - Span and cross are absent when no row was scored (the columns read
    ///     NaN throughout): no encoder, or the cross column not requested.
    /// bm25, vector and the agreement bonus are never absent by this rule: they
    /// are supply lanes, not cold-path signal stores.
    pub(super) fn absent_signal_columns(
        has_matrix: bool,
        has_query_text: bool,
        span_scored: bool,
        cross_scored: bool,
        field_fit: &[f32],
        co_occur: &[f32],
        temporal: &[f32],
        graph: &[f32],
        preference: &[f32],
        count: usize,
    ) -> std::collections::HashSet<crate::recall_signal_budget::SignalColumn> {
        use crate::recall_signal_budget::SignalColumn;
        let mut absent = std::collections::HashSet::new();
        if count == 0 {
            return absent;
        }
        let all_zero = |col: &[f32]| col.iter().take(count).all(|v| *v == 0.0);
        if has_query_text {
            absent.insert(SignalColumn::Locus);
        }
        if !span_scored {
            absent.insert(SignalColumn::Span);
        }
        if !cross_scored {
            absent.insert(SignalColumn::Cross);
        }
        if !has_matrix || all_zero(field_fit) {
            absent.insert(SignalColumn::FieldFit);
        }
        if !has_matrix || (all_zero(co_occur) && all_zero(temporal)) {
            absent.insert(SignalColumn::Matrix);
        }
        if all_zero(graph) {
            absent.insert(SignalColumn::Graph);
        }
        if all_zero(preference) {
            absent.insert(SignalColumn::Preference);
        }
        absent
    }
}
