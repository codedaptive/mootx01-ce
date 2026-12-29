//! `EstateCoordinator::register_span_encoder`: Register a `SpanEncoder` for `handle` so the recall
//! rerank stage and the `spanEncode` duty read the same instance.

use super::*;

impl EstateCoordinator {
    /// Register a `SpanEncoder` for `handle` so the recall rerank stage and
    /// the `spanEncode` duty read the same instance. Re-registering replaces
    /// the entry; `close` drops it. Registers as given, unwatched. Once the
    /// encoder is stored this marks the `SpanEncode` duty's census dirty and
    /// clears every duty's calm entry, so the duty pays the debt the new
    /// encoder can serve. Does nothing (no
    /// census mark either) while the span-encoder lane is dead for this open
    /// (`span_encoder_lane_dead_cause`): nothing encodes again until the
    /// estate reopens.
    pub fn register_span_encoder(&mut self, handle: &EstateHandle, encoder: Arc<dyn SpanEncoder>) {
        if self.span_encoder_lane_dead_cause(handle).is_some() {
            return;
        }
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        self.span_encoders.insert(*handle, encoder);
        self.duty_batch_ran(handle, crate::brain::duty_queue::DutyKind::SpanEncode);
        if let Some(census) = self.duty_census.borrow_mut().get_mut(handle) {
            census.calm.clear();
        }
    }
}
