//! `EstateCoordinator::mark_recall_used`: Mark all recall-trace rows for `target` whose
//! `recalled_at` falls within `[since, now]` as used.

use super::*;

impl EstateCoordinator {
    // MARK: - mark_recall_used

    /// Mark all recall-trace rows for `target` whose `recalled_at` falls within
    /// `[since, now]` as used. Returns the count of rows updated.
    ///
    /// Called by the ARIA_MCP boundary after a dereference verb (withdraw,
    /// update, confirm, move) confirms that the surfaced drawer was acted upon.
    /// Bulk marks by drawer-id target within the retention window so the dreaming
    /// daemon's reward sweep sees reward 1.0 for those entries.
    ///
    /// Drains the `recall-trace` stream first, so the traces of every recall
    /// whose reply came before this call are covered, written or still queued.
    pub fn mark_recall_used(
        &self,
        handle: &EstateHandle,
        target: &str,
        since: &str,
        now: &str,
    ) -> Result<usize, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        // `now` in epoch seconds is the drain's telemetry clock only.
        let telemetry_secs = persistence_kit::timestamp::parse_iso8601(now).map_or(0.0, |ms| ms as f64 / 1000.0);
        self.drain_recall_traces(handle, telemetry_secs);
        estate
            .mark_recall_traces_used(target, since, now)
            .map_err(|e| remap("markRecallUsed", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
