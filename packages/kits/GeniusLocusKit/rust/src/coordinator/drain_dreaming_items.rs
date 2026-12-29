//! `EstateCoordinator::drain_dreaming_items`: Production dreaming-queue drain: returns one Vec of
//! drawer IDs per drained `DreamingItem`, consuming the jobs (replies Done to each).

use super::*;

impl EstateCoordinator {
    /// Production dreaming-queue drain: returns one Vec of drawer IDs per
    /// drained `DreamingItem`, consuming the jobs (replies Done to each).
    ///
    /// Called by the `EstateDreamingReader.drain_dreaming_window` adapter.
    ///
    /// Returns an empty Vec when the queue is not mounted for `handle` (no
    /// recall has fired yet) or when there are no pending jobs. Corrupt
    /// payloads are silently skipped and replied Blocked — non-fatal.
    ///
    /// `now_epoch_secs` is the caller-injected drain timestamp (determinism
    /// rule — no SystemTime reads inside this method). Used for drain telemetry.
    pub fn drain_dreaming_items(
        &self,
        handle: &EstateHandle,
        now_epoch_secs: f64,
    ) -> Result<Vec<Vec<String>>, ()> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        // If the queue is not mounted, there are no items to drain.
        let map = self.dreaming_queues.borrow();
        let (queue, _) = match map.get(handle) {
            Some(entry) => entry,
            None => return Ok(vec![]),
        };

        let stream = queuekit::StreamId("dreaming".to_string());
        let leases = match queue.drain_for_stream(&stream, queuekit::DEFAULT_CLAIM_BATCH_LIMIT, now_epoch_secs) {
            Ok(l) => l,
            Err(_) => return Ok(vec![]),
        };

        if leases.is_empty() {
            return Ok(vec![]);
        }

        let mut windows: Vec<Vec<String>> = Vec::with_capacity(leases.len());
        for (job, _session_id) in &leases {
            match serde_json::from_slice::<DreamingItem>(&job.payload) {
                Ok(item) => windows.push(item.drawer_ids),
                Err(_) => {
                    // Corrupt payload: reply Blocked (does not disappear) and skip.
                    let _ = queue.reply(&job.id, queuekit::ObservationStatus::Blocked, vec![]);
                    continue;
                }
            }
            // Reply Done to consume the job — drain-once semantics.
            let _ = queue.reply(&job.id, queuekit::ObservationStatus::Done, vec![]);
        }

        Ok(windows)
    }
}
