//! `EstateCoordinator::enqueue_dreaming_item`: Enqueue a dreaming item for the surfaced drawer set,
//! if the set qualifies.

use super::*;

impl EstateCoordinator {
    /// Enqueue a dreaming item for the surfaced drawer set, if the set qualifies.
    ///
    /// Guard (spec §12.2): enqueue only when the deduplicated drawer id set has
    /// ≥ 2 distinct ids. Fewer than 2 → `Skipped`, no job.
    ///
    /// Payload: `DreamingItem` encoded as JSON — `recall_event_id` (fresh UUID,
    /// 32-hex) and `drawer_ids` (surfaced ids in result order). Sent on
    /// `stream_id = "dreaming"` through `send_recall_queue_job`, which stamps
    /// it with the queue's HLC at `now` (epoch milliseconds).
    ///
    /// Failures are non-fatal: `send_recall_queue_job` logs them and returns
    /// `Failed`; the recall's reply does not change for it.
    pub(crate) fn enqueue_dreaming_item(
        &self,
        handle: &EstateHandle,
        drawers: &[Drawer],
        now: i64,
    ) -> QueuedJobOutcome {
        // Deduplicate ids while preserving result order (first occurrence wins).
        let mut seen = std::collections::HashSet::new();
        let distinct_ids: Vec<String> = drawers
            .iter()
            .filter(|d| seen.insert(d.id.clone()))
            .map(|d| d.id.clone())
            .collect();

        // Guard: fewer than 2 distinct ids → no pair possible, skip enqueue.
        if distinct_ids.len() < 2 {
            return QueuedJobOutcome::Skipped;
        }

        let item = DreamingItem {
            // 32-hex UUID (no hyphens), matching the JobId shape convention used
            // by the signal lane (uuid::Uuid::new_v4().simple().to_string()).
            recall_event_id: uuid::Uuid::new_v4().simple().to_string(),
            drawer_ids: distinct_ids,
        };
        self.send_recall_queue_job(handle, "dreaming", &item, now)
    }
}
