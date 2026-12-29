//! The lexical depth: how many BM25 hits one union-best recall's lexical lane
//! reads, held per coordinator.
//!
//! The plan proposes the lexical lane at this depth and the fetch reads it from
//! the plan. It starts at `LEXICAL_DEPTH` (1,000), which makes a row past the
//! depth cost more than 1,000 rows to reach in a test; only the test seam
//! changes it.
use crate::EstateCoordinator;
use std::sync::atomic::Ordering;

impl EstateCoordinator {
    /// The lexical lane's depth: `LEXICAL_DEPTH` unless a test lowered it.
    pub(crate) fn lexical_depth(&self) -> usize {
        self.lexical_depth.load(Ordering::Relaxed)
    }

    /// Test seam: sets this coordinator's lexical depth, which recall's plan and
    /// lexical read then use. Compiled only under `cfg(test)` or the
    /// `test-seams` feature: the integration program reaches it through
    /// `test-seams`.
    ///
    /// Panics if `depth` is below 1: a depth of 0 reads no lexical hit.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_lexical_depth_for_tests(&self, depth: usize) {
        assert!(depth >= 1, "lexical depth must be at least 1 hit, got {depth}");
        self.lexical_depth.store(depth, Ordering::Relaxed);
    }
}

#[cfg(test)]
#[path = "lexical_depth_tests.rs"]
mod tests;
