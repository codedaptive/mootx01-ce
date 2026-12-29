//! `EstateCoordinator::inject_vector_hamming_error`: Inject a Hamming vector lane error for the
//! next `recall_scored` call.

use super::*;

impl EstateCoordinator {
    // ── Test seam injection helpers (P1 fail-loud contract) ──
    //
    // Active in `test` builds and when the `test-seams` feature is enabled; never call in production code.

    /// Inject a Hamming vector lane error for the next `recall_scored` call.
    ///
    /// Sets the single-use `test_force_vector_hamming_error` seam. The next
    /// `recall_scored_multi_lane` call that attempts `VectorStore::find_nearest`
    /// will treat this string as a fatal error, record `"vectorHamming.findNearest"`
    /// in `degraded_stages`, and return empty vector candidates. Subsequent calls
    /// behave normally. Uses `RefCell` so the seam can be consumed from a `&self`
    /// context without requiring callers to hold `&mut EstateCoordinator`.
    ///
    /// Available when `test` or `feature = "test-seams"` is active.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn inject_vector_hamming_error(&self, msg: impl Into<String>) {
        *self.test_force_vector_hamming_error.borrow_mut() = Some(msg.into());
    }
}
