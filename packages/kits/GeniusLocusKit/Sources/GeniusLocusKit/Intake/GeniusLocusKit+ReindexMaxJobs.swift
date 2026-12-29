// The reindex per-pass limit test seam: lowers this coordinator's
// `reindexMaxJobs` so a small estate can cross several `reindexMissing`
// passes, which the default of 10,000 drawers per pass makes too costly to
// reach in a test.

extension GeniusLocusKit {
    /// Test seam: sets this coordinator's `reindexMaxJobs`, the most drawers
    /// one `reindexMissing` pass enqueues. `reindexMissing`'s per-pass slicing
    /// uses the value. Other coordinators keep the default
    /// `reindexMaxJobsDefault`. AriaMcpKit tests reach it with
    /// `@testable import GeniusLocusKit`.
    ///
    /// - Precondition: `jobs >= 1`; a limit of 0 would never advance the pass
    ///   loop.
    func setReindexMaxJobsForTests(_ jobs: Int) {
        precondition(jobs >= 1, "reindex per-pass limit must be at least 1 (a limit of 0 never advances the pass loop)")
        reindexMaxJobs = jobs
    }
}
