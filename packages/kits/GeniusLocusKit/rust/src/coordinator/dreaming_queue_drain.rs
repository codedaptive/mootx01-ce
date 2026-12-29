//! `EstateCoordinator::dreaming_queue_drain`: Drains the `"dreaming"` stream for `handle` and
//! returns the leases, or `None` if the queue is not mounted.

use super::*;

impl EstateCoordinator {
    /// Drains the `"dreaming"` stream for `handle` and returns the leases, or
    /// `None` if the queue is not mounted.
    ///
    /// Tests use this to inspect the `DreamingItem` payload that
    /// `enqueue_dreaming_item` serialised.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn dreaming_queue_drain(
        &self,
        handle: &EstateHandle,
        now_epoch_secs: f64,
    ) -> Option<Vec<(queuekit::Job, queuekit::SessionId)>> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let map = self.dreaming_queues.borrow();
        let (queue, _) = map.get(handle)?;
        let stream = queuekit::StreamId("dreaming".to_string());
        queue.drain_for_stream(&stream, queuekit::DEFAULT_CLAIM_BATCH_LIMIT, now_epoch_secs).ok()
    }
}
