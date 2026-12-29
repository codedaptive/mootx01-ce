// reindex_publish_seams.rs: `CorpusContentEngine::reindex_publish_seams`, the
// test-only kill and hook a reindex pass meets just before its publish commit.

use super::*;

impl CorpusContentEngine {
    /// The reindex publish seams, in order: an armed kill takes this pass
    /// (disarming it, marking the pass killed so its entry point skips the
    /// settle step, returning `true`, and running no hook); otherwise the
    /// before-publish hook runs and the pass goes on (`false`).
    pub(super) fn reindex_publish_seams(&self) -> bool {
        if self.reindex_kill_before_publish.swap(false, Ordering::AcqRel) {
            self.reindex_killed.store(true, Ordering::Release);
            return true;
        }
        if let Ok(hook) = self.before_reindex_publish.lock() {
            if let Some(hook) = hook.as_ref() {
                hook();
            }
        }
        false
    }

    /// Test seam: the next reindex pass stops after its re-embed, just before
    /// the publish transaction, with no publish, no abandon of the shadows it
    /// began, no restore of the serving bases and no `mark_current`. The pass
    /// returns `Ok` with a report naming no completed and no skipped model, so
    /// `reindex` returns `Ok(())`, and its entry point skips the settle step,
    /// so every shadow the pass began or resumed is left building, as a
    /// SIGKILL at that point leaves it. One-shot.
    #[cfg(feature = "test-seams")]
    pub fn arm_reindex_kill_before_publish(&self) {
        self.reindex_kill_before_publish.store(true, Ordering::Release);
    }
    /// Test seam: `hook` runs in every reindex pass that reaches the end of its
    /// re-embed, just before the publish transaction, unless an armed kill took
    /// the pass first. `None` clears it.
    #[cfg(feature = "test-seams")]
    pub fn set_before_reindex_publish(&self, hook: Option<Box<dyn Fn() + Send + Sync>>) {
        if let Ok(mut slot) = self.before_reindex_publish.lock() {
            *slot = hook;
        }
    }
}
