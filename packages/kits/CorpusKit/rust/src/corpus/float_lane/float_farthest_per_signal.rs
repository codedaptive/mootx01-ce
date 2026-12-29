use super::super::*;
use synapsekit::SearchDirection;

impl Corpus {
    /// Per-signal dense float FARTHEST recall — the anti-similarity sibling of
    /// `float_nearest_per_signal`.
    ///
    /// Runs the dense float lane in the FARTHEST direction independently for
    /// EVERY held provider slot: each signal surfaces the most DISSIMILAR
    /// sources for its model_id ("find things UNLIKE this"), ranked least-similar
    /// first. The outcome shape, dark-lane observability, telemetry counters, and
    /// slot ordering are identical to `float_nearest_per_signal`; only the
    /// ranking objective differs (the store returns farthest chunks, and a
    /// source's score is its WORST chunk cosine — see `float_nearest_for_slot`).
    ///
    /// This is the seam GLK's RecallShape `anti_similar_lanes` consumes. The
    /// forced-error test hook is NOT consulted here (it is nearest-path
    /// infrastructure), so the farthest path always runs the real lane.
    ///
    /// An empty query or zero limit returns one `EmptyQuery` outcome per signal
    /// (no store access), mirroring the nearest no-op guard.
    pub fn float_farthest_per_signal(
        &self,
        query: &str,
        limit: usize,
    ) -> Vec<(String, FloatLaneOutcome)> {
        if limit == 0 || query.is_empty() {
            return self
                .slots
                .iter()
                .map(|s| (s.model_id.clone(), FloatLaneOutcome::EmptyQuery))
                .collect();
        }

        let mut results: Vec<(String, FloatLaneOutcome)> = Vec::with_capacity(self.slots.len());
        for slot in self.slots.iter() {
            let outcome = self.float_nearest_for_slot(slot, query, limit, SearchDirection::Farthest);
            results.push((slot.model_id.clone(), outcome));
        }
        results
    }
}
