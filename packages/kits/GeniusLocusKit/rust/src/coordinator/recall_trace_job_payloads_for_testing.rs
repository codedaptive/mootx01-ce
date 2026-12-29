use super::*;

impl EstateCoordinator {
    /// Test seam: the decoded pending jobs of the estate's `recall-trace` stream, read without claiming them; empty when the queue is not mounted or a read fails.
    pub fn recall_trace_job_payloads_for_testing(&self, handle: &EstateHandle) -> Vec<RecallTraceJob> {
        let map = self.dreaming_queues.borrow();
        let Some((queue, _)) = map.get(handle) else { return Vec::new() };
        let stream = queuekit::StreamId(RecallTraceJob::STREAM_ID.to_string());
        let (Ok(live), Ok(claimed)) = (queue.live_jobs(&stream), queue.in_flight()) else { return Vec::new() };
        live.iter()
            .filter(|job| !claimed.iter().any(|held| held.id == job.id))
            .filter_map(|job| serde_json::from_slice(&job.payload).ok())
            .collect()
    }
}
