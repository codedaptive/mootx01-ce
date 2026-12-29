//! The reindex per-pass job limit, held per coordinator.
//!
//! `enqueue_missing_drawers` slices each pass at `reindex_max_jobs`, and
//! `collect_reindex_jobs` truncates at it. It starts at `REINDEX_MAX_JOBS`
//! (10,000); only the test seam changes it, so a test can
//! cross the limit with a few drawers instead of ten thousand.
use crate::EstateCoordinator;
use std::sync::atomic::Ordering;

impl EstateCoordinator {
    /// The per-pass limit `enqueue_missing_drawers` slices at and
    /// `collect_reindex_jobs` truncates at: `REINDEX_MAX_JOBS` (10,000) unless
    /// a test lowered it. VaultKit's import passes read it too; AriaMcpKit
    /// reads the static default (`reindex_max_jobs_cap`).
    pub fn reindex_max_jobs(&self) -> usize {
        self.reindex_max_jobs.load(Ordering::Relaxed)
    }

    /// Test seam: sets this coordinator's per-pass reindex job limit, which
    /// `enqueue_missing_drawers` and `collect_reindex_jobs` then use. Compiled only under
    /// `cfg(test)` or the `test-seams` feature: AriaMcpKit's test builds reach
    /// it through the genius-locus-kit entry in its `[dev-dependencies]`
    /// (`AriaMcpKit/rust/Cargo.toml:147`), which enables `test-seams`;
    /// VaultKit's does not.
    ///
    /// Panics if `jobs` is below 1: a 0 limit never advances a pass loop and
    /// makes `chunks(0)` panic.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_reindex_max_jobs_for_tests(&self, jobs: usize) {
        assert!(jobs >= 1, "reindex max jobs must be at least 1, got {jobs}");
        self.reindex_max_jobs.store(jobs, Ordering::Relaxed);
    }
}
