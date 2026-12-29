//! `EstateCoordinator::inject_pool_get_drawers_error`: Inject a failure into the next scored
//! recall's by-id candidate load: the union-best pool load (`pool.getDrawers`) or the
//! Hybrid/CorpusOnly extra-id load (`hybrid.getDrawers` / `corpusOnly.getDrawers`).

use super::*;

impl EstateCoordinator {
    /// Inject a failure into the next scored recall's by-id candidate load:
    /// the union-best pool load (`pool.getDrawers`) or the Hybrid/CorpusOnly
    /// extra-id load (`hybrid.getDrawers` / `corpusOnly.getDrawers`). The
    /// rows it was for stay in the result without a drawer (GLK B-16).
    /// Single-use.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn inject_pool_get_drawers_error(&self, msg: impl Into<String>) {
        *self.test_force_pool_get_drawers_error.borrow_mut() = Some(msg.into());
    }
}
