//! `EstateCoordinator::pending_recall_trace_jobs`: the `recall-trace` stream's pending job count.

use super::*;

impl EstateCoordinator {
    /// The number of jobs pending on the per-estate queue's `recall-trace`
    /// stream: 0 when the queue is not mounted or the count fails. A status
    /// and test read; it claims nothing.
    pub fn pending_recall_trace_jobs(&self, handle: &EstateHandle) -> usize {
        let map = self.dreaming_queues.borrow();
        let Some((queue, _)) = map.get(handle) else { return 0 };
        queue
            .pending_count_for_stream(&queuekit::StreamId(RecallTraceJob::STREAM_ID.to_string()))
            .unwrap_or(0)
    }
}
