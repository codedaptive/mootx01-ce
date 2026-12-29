//! `EstateCoordinator::inject_embed_error`: Inject an embed error for the next `recall_scored`
//! multi-lane call.

use super::*;

impl EstateCoordinator {
    /// Inject an embed error for the next `recall_scored` multi-lane call.
    ///
    /// Sets the single-use `test_force_embed_error` seam. The next
    /// `recall_scored_multi_lane` call that attempts `Corpus::embed` will treat
    /// this string as a fatal error, record `"corpus.embed"` in `degraded_stages`,
    /// and skip the vector lane for that query. Subsequent calls behave normally.
    ///
    /// Available when `test` or `feature = "test-seams"` is active.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn inject_embed_error(&self, msg: impl Into<String>) {
        *self.test_force_embed_error.borrow_mut() = Some(msg.into());
    }
}
