//! `EstateCoordinator::dreaming_queue_pending_count`: Returns the number of jobs pending on the
//! `"dreaming"` stream for `handle`, or `None` if the queue is not yet mounted.

use super::*;

impl EstateCoordinator {
    /// Returns the number of jobs pending on the `"dreaming"` stream for
    /// `handle`, or `None` if the queue is not yet mounted.
    /// On a frozen handle the queue is transient for the handle, so a count of 0
    /// says nothing about the durable backlog.
    ///
    /// Tests use this to assert that exactly one dreaming job is enqueued per
    /// qualifying `recall_scored` call.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn dreaming_queue_pending_count(&self, handle: &EstateHandle) -> Option<usize> {
        let map = self.dreaming_queues.borrow();
        let (queue, _) = map.get(handle)?;
        let stream = queuekit::StreamId("dreaming".to_string());
        queue.pending_count_for_stream(&stream).ok()
    }
}
