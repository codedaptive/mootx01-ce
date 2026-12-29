//! `EstateCoordinator::register_pair_scorer`: Register a `PairScorer` for `handle` so the stage
//! uses it instead of loading the packaged model.

use super::*;

impl EstateCoordinator {
    /// Register a `PairScorer` for `handle` so the stage uses it instead of
    /// loading the packaged model. Re-registering replaces the entry; `close`
    /// drops it. Hosts and tests use this; the product path loads at estate
    /// activation through `activate_cross_encoder`.
    pub fn register_pair_scorer(&mut self, handle: &EstateHandle, scorer: Arc<dyn PairScorer>) {
        self.pair_scorers.borrow_mut().insert(
            *handle,
            crate::cross_encoder_lifecycle::CrossEncoderLane::Resident { scorer, directory: None, last_used_millis: i64::MAX },
        );
    }
}
