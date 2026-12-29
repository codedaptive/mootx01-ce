// intake/reindex_limits.rs — the per-pass reindex job cap and the small-delta
// classification of a reindex sweep.
use crate::coordinator::EstateCoordinator;

impl EstateCoordinator {
    // MARK: - reindexMissing

    /// Default per-pass cap on the number of jobs one `collect_reindex_jobs` call
    /// collects.
    ///
    /// Why 10,000: it bounds one pass's drain so the encode queue is not flooded
    /// and live captures are not starved behind a single burst. Enqueuing a whole
    /// corpus in one pass would stall the encode.
    ///
    /// The caller owns how many passes it runs. This constant sets only the size
    /// of each pass; it does not by itself give full coverage at any corpus size.
    ///
    /// It is the default of each coordinator's `reindex_max_jobs`.
    #[cfg(not(feature = "test-seams"))]
    pub(crate) const REINDEX_MAX_JOBS: usize = 10_000;

    /// Test-seam visibility of `REINDEX_MAX_JOBS`: `pub` so the integration test
    /// (a separate crate) can assert the 10k default. `pub(crate)` in normal
    /// builds. It is the default of each coordinator's `reindex_max_jobs`.
    #[cfg(feature = "test-seams")]
    pub const REINDEX_MAX_JOBS: usize = 10_000;

    /// The production default of the per-pass limit, `REINDEX_MAX_JOBS`,
    /// callable regardless of the `test-seams` feature flag. It is not the
    /// per-coordinator value (`reindex_max_jobs`), which a test can lower.
    /// AriaMcpKit's `run_reindex_missing_drawers` and `import_json_seed` read
    /// it to bound `sweep_reindex_missing`'s uncapped missing-job list per
    /// pass. `enqueue_missing_drawers` reads the per-coordinator
    /// `reindex_max_jobs()` instead.
    pub fn reindex_max_jobs_cap() -> usize {
        Self::REINDEX_MAX_JOBS
    }

    /// A reindex sweep whose missing set is under this percentage of the
    /// already-indexed sources is a SMALL DELTA: its drawers ride the encode
    /// stream (embedded through the live basis at drain, like any live
    /// capture) and the O(corpus) full-retrain tail is skipped. 5% of a 50k
    /// estate is 2,500 drawers — comfortably inside what the encode drain
    /// handles in near-realtime, while the skipped tail costs tens of minutes
    /// of full-corpus FDC re-encode. Basis freshness for the delta's new
    /// vocabulary arrives with the next large import, explicit `moot_reindex`,
    /// or scheduled maintenance. An empty corpus is never a small delta (cold
    /// initial loads always take the full train-once+embed-once path).
    pub const DELTA_REINDEX_THRESHOLD_PERCENT: usize = 5;

    /// Classify a reindex sweep as a SMALL DELTA (see
    /// `DELTA_REINDEX_THRESHOLD_PERCENT` for the policy and rationale).
    ///
    /// `missing` is the WHOLE missing count, as `sweep_reindex_missing`
    /// returns it, not one capped pass; `indexed` is the number of live indexed
    /// sources. No per-pass limit enters the classification, so a large corpus
    /// with a missing count above `REINDEX_MAX_JOBS` can still be a small
    /// delta (Swift parity: `EncodeIntake.reindexMissing` classifies the
    /// whole `uncappedBatch` count the same way, with no cap guard).
    pub fn is_small_reindex_delta(missing: usize, indexed: usize) -> bool {
        indexed > 0 && missing * 100 < indexed * Self::DELTA_REINDEX_THRESHOLD_PERCENT
    }
}
