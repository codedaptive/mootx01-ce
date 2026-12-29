//! `EstateCoordinator::send_recall_queue_job`: Send one recall-driven job (the dreaming item or
//! the trace job) on the per-estate queue.

use super::*;

impl EstateCoordinator {
    /// Send `item`, JSON-encoded, as one job on `stream` of the per-estate
    /// queue, priority 50, stamped by the queue's HLC at `now`.
    ///
    /// Both recall enqueues call this, so the dreaming item and the trace job
    /// share one queue and one HLC: jobs sent at one instant carry strictly
    /// increasing stamps whatever their stream.
    ///
    /// `now` goes to `send_stamp` without conversion: it is the HLC's physical
    /// unit, epoch milliseconds, the same unit `recall_scored` takes.
    ///
    /// Mounts the queue first (`ensure_dreaming_queue`), then holds the
    /// `dreaming_queues` borrow only for the stamp and the send; nothing in
    /// between borrows the map again.
    ///
    /// Returns `Failed`, logged to stderr, when the payload does not encode,
    /// the handle has no queue (closed or never opened), the HLC refuses a
    /// stamp (S-673) or the send fails; `Queued` otherwise.
    pub(crate) fn send_recall_queue_job<T: serde::Serialize>(
        &self,
        handle: &EstateHandle,
        stream: &str,
        item: &T,
        now: i64,
    ) -> QueuedJobOutcome {
        let payload = match serde_json::to_vec(item) {
            Ok(payload) => payload,
            Err(e) => {
                eprintln!("RecallQueue: {stream} payload did not encode (estate {:?}): {e:?}", handle.estate_uuid);
                return QueuedJobOutcome::Failed;
            }
        };
        self.ensure_dreaming_queue(handle);
        let mut map = self.dreaming_queues.borrow_mut();
        // ensure_dreaming_queue mounts a queue for every open estate and none
        // for a stale handle, so a missing entry means there is no queue.
        let Some((queue, hlc)) = map.get_mut(handle) else {
            eprintln!("RecallQueue: no queue for {stream} job (estate {:?})", handle.estate_uuid);
            return QueuedJobOutcome::Failed;
        };
        let submitted_at = match crate::brain::send_stamp::send_stamp(hlc, now) {
            Ok(stamp) => stamp,
            Err(e) => {
                eprintln!("RecallQueue: {stream} job withheld, HLC refused a stamp (estate {:?}): {e:?}", handle.estate_uuid);
                return QueuedJobOutcome::Failed;
            }
        };
        let job = queuekit::Job {
            // 32-hex UUID (no hyphens), the JobId shape the signal lane uses.
            id: queuekit::JobId(uuid::Uuid::new_v4().simple().to_string()),
            stream_id: queuekit::StreamId(stream.to_string()),
            submitted_at,
            priority: 50,
            payload,
            extensions: serde_json::Map::new(),
        };
        match queue.send(&job) {
            Ok(()) => QueuedJobOutcome::Queued,
            Err(e) => {
                eprintln!("RecallQueue: {stream} enqueue failed (estate {:?}): {e:?}", handle.estate_uuid);
                QueuedJobOutcome::Failed
            }
        }
    }
}
