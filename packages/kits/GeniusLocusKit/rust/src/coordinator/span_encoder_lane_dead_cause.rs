//! `EstateCoordinator::span_encoder_lane_dead_cause`: whether the estate's
//! span-encoder lane is off for this open, and why.

use super::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// The cause the span-encoder lane of `handle` went off with in this
    /// open, or `None` while it is live (or no lane was made). Every read of
    /// the dead lane goes through here. The first read after a watch turned
    /// the lane off runs the teardown: the bulk lanes' encoder is dropped and
    /// the recall generation bumped, so no cached fetch from the live lane
    /// serves after it. The teardown borrows `bulk_span_encoders`,
    /// `recall_generations` and `recall_fetch_caches` mutably, so no caller
    /// holds a borrow of them across this call.
    pub(crate) fn span_encoder_lane_dead_cause(&self, handle: &EstateHandle) -> Option<String> {
        let lane = self.span_encoder_lanes.borrow().get(handle).cloned()?;
        let cause = lane.dead_cause()?;
        if lane.settle() {
            self.bulk_span_encoders.borrow_mut().remove(handle);
            self.bump_recall_generation(handle);
        }
        Some(cause)
    }
}
