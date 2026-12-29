use super::super::*;
#[cfg(any(test, feature = "test-seams"))]
use intellectus_lib::{report, StatSample};
use synapsekit::SearchDirection;

impl Corpus {
    /// Dense float nearest-neighbour recall: embed `query` to its
    /// pooled float vector and rank stored chunks by cosine over the in-house
    /// `FloatBruteForceIndex`. Returns a `FloatLaneOutcome` that is always
    /// observable — dark lanes carry a typed reason, store errors are printed
    /// and counted via telemetry, never swallowed.
    ///
    /// **Degradation contract:** this method never panics. A dark lane is
    /// represented as `UnavailableProviderOptOut`, `UnavailableNoFloatRows`,
    /// or `EmptyQuery` — all expected. `StoreError` is NOT expected: the
    /// error is printed via `eprintln!` and emitted as
    /// `corpus.float_lane.store_error` telemetry so the failure is always
    /// observable. The query continues on other lanes.
    ///
    /// **Telemetry** (off by default — single `AtomicBool::load(Acquire)` when disabled):
    /// - `corpus.float_lane.hit`           — lane ran and returned ≥1 result.
    /// - `corpus.float_lane.dark_provider` — provider opted out.
    /// - `corpus.float_lane.dark_no_rows`  — no float rows stored.
    /// - `corpus.float_lane.store_error`   — unexpected store failure.
    pub fn float_nearest(&self, query: &str, limit: usize) -> FloatLaneOutcome {
        if limit == 0 || query.is_empty() {
            // Empty query or zero limit — no telemetry: this is a no-op call.
            return FloatLaneOutcome::EmptyQuery;
        }

        // Test-only hook: if a forced error is installed, consume it and return
        // StoreError immediately.
        // Compiled in only when the `test-seams` feature is active; the block
        // is completely absent from production builds.
        #[cfg(any(test, feature = "test-seams"))]
        {
            let mut guard = self.forced_float_error.lock()
                .unwrap_or_else(|p| p.into_inner());
            if let Some(err_str) = guard.take() {
                drop(guard);
                eprintln!("corpus.float_nearest: find_nearest_float failed (forced) — {}", err_str);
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
                return FloatLaneOutcome::StoreError(err_str);
            }
        }

        // Single-signal entry point: run the dense float lane on the DEFAULT
        // signal. The per-provider mechanics live in `float_nearest_for_slot` so
        // `float_nearest_per_signal` can reuse them unchanged.
        self.float_nearest_for_slot(self.default_slot(), query, limit, SearchDirection::Nearest)
    }
}
