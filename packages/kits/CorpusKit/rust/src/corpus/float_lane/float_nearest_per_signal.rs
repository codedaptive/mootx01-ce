use super::super::*;
#[cfg(any(test, feature = "test-seams"))]
use intellectus_lib::{report, StatSample};
use synapsekit::SearchDirection;

impl Corpus {
    /// Per-signal dense float nearest-neighbour recall.
    ///
    /// Runs the dense float lane independently for EVERY held provider slot, each
    /// queried against its own model_id float index, and returns one ranked
    /// `FloatLaneOutcome` per signal tagged by that signal's `model_id`. The
    /// outcome ordering follows slot (construction) order, so `[0]` is always the
    /// default signal.
    ///
    /// Each signal's per-source similarity ranking is exposed separately, preserving
    /// the `FloatLaneOutcome` dark-lane observability per signal. The per-signal
    /// lists are the input to the caller's rank fusion (RRF/consensus). NO fusion
    /// happens here — the caller decides how to combine the per-signal lists.
    ///
    /// For N=1 this returns a single-element vec whose only outcome equals what
    /// `float_nearest(query, limit)` would return — same default-signal mechanics.
    /// An empty query or zero limit returns one `EmptyQuery` outcome per signal
    /// (no store access), mirroring the single-signal no-op guard. In test/test-seams
    /// builds, an installed forced store error is consumed for slot 0, which reports
    /// `StoreError`; other slots run normally.
    ///
    /// - Returns: `(model_id, outcome)` pairs, one per held signal, in slot order.
    pub fn float_nearest_per_signal(
        &self,
        query: &str,
        limit: usize,
    ) -> Vec<(String, FloatLaneOutcome)> {
        // No-op guard mirrors float_nearest: an empty query / zero limit yields a
        // per-signal EmptyQuery without touching the store. One entry per signal
        // keeps the result shape stable (the caller can still see every model_id).
        if limit == 0 || query.is_empty() {
            return self
                .slots
                .iter()
                .map(|s| (s.model_id.clone(), FloatLaneOutcome::EmptyQuery))
                .collect();
        }

        // Test-only hook: a forced store error is consumed for the DEFAULT slot
        // (slot 0), mirroring the single-signal `float_nearest` contract. GLK's dense lane consumes
        // this method, so the store-error dark contract must stay observable through the
        // per-signal path: the default signal reports StoreError, other slots run normally.
        // Single-use; consumed here exactly as the single-signal entry.
        // `FloatLaneOutcome` is not `Clone`, so the forced error description is held
        // as a `String` and a fresh `StoreError` is constructed for slot 0 below.
        #[cfg(any(test, feature = "test-seams"))]
        let forced_default_store_error: Option<String> = {
            let mut guard = self.forced_float_error.lock()
                .unwrap_or_else(|p| p.into_inner());
            if let Some(err_str) = guard.take() {
                drop(guard);
                eprintln!("corpus.float_nearest_per_signal: find_nearest_float failed (default signal, forced) — {}", err_str);
                report!(StatSample::metric(
                    "corpus.float_lane.store_error".to_string(),
                    1.0,
                    [("kit".to_string(), "CorpusKit".to_string())]
                        .into_iter().collect(),
                    {
                        use std::time::{SystemTime, UNIX_EPOCH};
                        SystemTime::now().duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs_f64()).unwrap_or(0.0)
                    },
                ));
                Some(err_str)
            } else {
                None
            }
        };

        let mut results: Vec<(String, FloatLaneOutcome)> = Vec::with_capacity(self.slots.len());
        for (_index, slot) in self.slots.iter().enumerate() {
            // Slot 0 honours the forced-error seam if installed; all other slots —
            // and slot 0 when no seam is set — run the real lane.
            #[cfg(any(test, feature = "test-seams"))]
            if _index == 0 {
                if let Some(ref err_str) = forced_default_store_error {
                    results.push((slot.model_id.clone(),
                                  FloatLaneOutcome::StoreError(err_str.clone())));
                    continue;
                }
            }
            let outcome = self.float_nearest_for_slot(slot, query, limit, SearchDirection::Nearest);
            results.push((slot.model_id.clone(), outcome));
        }
        results
    }
}
