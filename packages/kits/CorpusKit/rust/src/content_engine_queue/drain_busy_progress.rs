// drain_busy_progress.rs: the busy-failure watermark a busy drain pass sets
// and the progress check the drain waiter re-arms on.
//
// Tests: the content_engine_queue::tests unit tests busy_pass_advances_no_progress
// and late_busy_pass_invalidates_progress_until_a_clear_pass_completes.

use super::*;

impl CorpusContentEngine {
    /// Invalidate all ticks up to the pass that could not finish because the store was busy.
    pub(super) fn note_drain_busy_failure(&self) {
        self.drain_busy_failure
            .fetch_max(self.drain_progress.load(Ordering::Acquire), Ordering::Release);
    }

    /// Only new ticks after the last busy-failed pass can re-arm an expired attempt.
    pub(super) fn has_drain_progress_since(&self, mark: u64) -> bool {
        // Read progress before the failure watermark: a concurrent busy failure
        // must be able to invalidate the progress value this check observed.
        let progress = self.drain_progress.load(Ordering::Acquire);
        let busy_failure = self.drain_busy_failure.load(Ordering::Acquire);
        progress != mark && progress > busy_failure
    }
}
