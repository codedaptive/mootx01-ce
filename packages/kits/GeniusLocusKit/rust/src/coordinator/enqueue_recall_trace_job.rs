//! `EstateCoordinator::enqueue_recall_trace_job`: Queue one recall's trace rows on the
//! `recall-trace` stream.

use super::*;

impl EstateCoordinator {
    /// Queue one recall's trace rows as one job on the per-estate queue's
    /// `recall-trace` stream, beside the dreaming item, so the reply never
    /// waits on the estate's transaction gate for them (GENIUSLOCUSKIT_SPEC
    /// "Reward traces leave the reply path"). The background writer
    /// (`write_queued_recall_traces`) and the readers' drain insert them.
    ///
    /// `now` is the recall's instant in epoch milliseconds: the job carries it
    /// for the writer's transaction and the HLC stamps the job with it.
    ///
    /// No rows → `Skipped`. Unlike the dreaming item there is no two-id guard:
    /// a one-hit recall queues its trace. `Failed` (logged) is the only outcome
    /// `recall_scored` reports, as `recall.trace_write_failed`.
    pub(crate) fn enqueue_recall_trace_job(
        &self,
        handle: &EstateHandle,
        items: &[RecallTraceItem],
        now: i64,
    ) -> QueuedJobOutcome {
        if items.is_empty() {
            return QueuedJobOutcome::Skipped;
        }
        #[cfg(any(test, feature = "test-seams"))]
        if let Some(message) = self.test_force_recall_trace_enqueue_error.borrow_mut().take() {
            eprintln!("RecallQueue: recall-trace enqueue failed (estate {:?}): {message}", handle.estate_uuid);
            return QueuedJobOutcome::Failed;
        }
        self.send_recall_queue_job(handle, RecallTraceJob::STREAM_ID, &RecallTraceJob::new(items, now), now)
    }
}
