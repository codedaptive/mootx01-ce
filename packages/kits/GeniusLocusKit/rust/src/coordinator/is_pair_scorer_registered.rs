//! `EstateCoordinator::is_pair_scorer_registered`: Whether a loaded scorer is held for `handle`
//! (registered or loaded).

use super::*;

impl EstateCoordinator {
    /// Whether a loaded scorer is held for `handle` (registered or loaded).
    /// False for a stale handle and after `close`.
    pub fn is_pair_scorer_registered(&self, handle: &EstateHandle) -> bool {
        matches!(self.pair_scorers.borrow().get(handle), Some(crate::cross_encoder_lifecycle::CrossEncoderLane::Resident { .. }))
    }
}
