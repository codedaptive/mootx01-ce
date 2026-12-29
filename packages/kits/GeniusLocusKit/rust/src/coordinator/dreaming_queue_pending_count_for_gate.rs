//! `EstateCoordinator::dreaming_queue_pending_count_for_gate`: Production dreaming-queue
//! pending-count probe.

use super::*;

impl EstateCoordinator {
    /// Production dreaming-queue pending-count probe.
    ///
    /// Returns the number of jobs pending on the `"dreaming"` stream for
    /// `handle`, or `None` if no caller has mounted the queue for this estate.
    /// On a frozen handle the queue is transient for the handle, so a count of 0
    /// says nothing about the durable backlog.
    ///
    /// This is the cheap trigger used by the autonomic governor before
    /// building an `EstateDreamingReader` snapshot: `None` or `Some(0)` ⇒
    /// skip the dreaming cycle entirely — no reader, no scan, no drain.
    /// Only `Some(n)` where `n > 0` proceeds to the full cycle.
    ///
    /// Non-claiming: does NOT drain or acknowledge any jobs. The probe is a
    /// lightweight `borrow()` + `pending_count_for_stream` call — no lock
    /// contention beyond the RefCell borrow itself, and no queue-state change.
    pub fn dreaming_queue_pending_count_for_gate(&self, handle: &EstateHandle) -> Option<usize> {
        let map = self.dreaming_queues.borrow();
        let (queue, _) = map.get(handle)?;
        let stream = queuekit::StreamId("dreaming".to_string());
        queue.pending_count_for_stream(&stream).ok()
    }
}
