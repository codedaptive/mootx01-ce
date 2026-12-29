use super::super::*;

impl Corpus {
    /// Per-signal dense float nearest recall WITH per-query discrimination signal.
    ///
    /// Same semantics
    /// and return shape as `float_nearest_per_signal`, but each entry carries an
    /// optional `FloatDiscriminationSignal` alongside the outcome. Discrimination is
    /// `Some` exactly when the outcome is `Hits` with at least one result.
    ///
    /// **Measurement only:** no behaviour change inside `Corpus`.
    /// The coordinator (GLK) consumes the signal to discount the dense contribution
    /// when the lane self-reports degeneracy. Standalone consumers may use the signal
    /// for their own fusion decisions.
    ///
    /// See `FloatDiscriminationSignal` for the statistic definition.
    pub fn float_nearest_per_signal_with_discrimination(
        &self,
        query: &str,
        limit: usize,
    ) -> Vec<(String, FloatLaneOutcome, Option<FloatDiscriminationSignal>)> {
        // Delegate to the existing per-signal call, then compute discrimination from
        // each `Hits` outcome's already-sorted similarity list. The existing function
        // handles the forced-error seam and all dark-lane paths.
        self.float_nearest_per_signal(query, limit)
            .into_iter()
            .map(|(model_id, outcome)| {
                let disc = discrimination_signal_from_outcome(&outcome);
                (model_id, outcome, disc)
            })
            .collect()
    }
}
