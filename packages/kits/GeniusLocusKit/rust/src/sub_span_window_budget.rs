//! The sub-span window budget: the aggregate window count one recall's
//! sub-span scoring may embed, held per coordinator.
//!
//! Step 5.8 of `recall_union_best` scores sub-spans under `sub_span_budget`.
//! Its window count starts at `SubSpanBudget::DEFAULT_MAX_WINDOWS` (1,024),
//! which makes the over-budget path cost more than 1,024 windows of text to
//! reach in a test; only the test seam changes it. The record-byte cap stays at the
//! CorpusKit default.
use crate::EstateCoordinator;
use corpus_kit::SubSpanBudget;
use std::sync::atomic::Ordering;

impl EstateCoordinator {
    /// The sub-span budget recall scores under: the CorpusKit default unless a
    /// test lowered the window count.
    pub(crate) fn sub_span_budget(&self) -> SubSpanBudget {
        SubSpanBudget {
            max_record_bytes: SubSpanBudget::DEFAULT_MAX_RECORD_BYTES,
            max_windows: self.sub_span_window_budget.load(Ordering::Relaxed),
        }
    }

    /// Test seam: sets this coordinator's sub-span window budget, which recall's
    /// sub-span scoring then uses. Compiled only under `cfg(test)` or the
    /// `test-seams` feature: the integration program reaches it through
    /// `test-seams`.
    ///
    /// Panics if `windows` is below 1: a budget of 0 scores no candidate.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_sub_span_window_budget_for_tests(&self, windows: usize) {
        assert!(windows >= 1, "sub-span window budget must be at least 1 window, got {windows}");
        self.sub_span_window_budget.store(windows, Ordering::Relaxed);
    }
}

#[cfg(test)]
#[path = "sub_span_window_budget_tests.rs"]
mod tests;
