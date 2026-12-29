//! `EstateCoordinator::recent_recall_traces`: Recall-trace rows whose `recalled_at` falls in
//! `[since, now]`.

use super::*;

impl EstateCoordinator {
    // MARK: - recent_recall_traces

    /// Recall-trace rows whose `recalled_at` falls in `[since, now]`.
    ///
    /// Both bounds are inclusive RFC 3339 strings, compared in the millisecond
    /// form (`Estate::recent_recall_traces`, LOCUSKIT_SPEC I-7). Used by the
    /// dreaming reader to build the reward map for one cycle tick (B-1
    /// compliance). Drains the `recall-trace` stream first, so queued traces
    /// are read.
    pub fn recent_recall_traces(
        &self,
        handle: &EstateHandle,
        since: &str,
        now: &str,
    ) -> Result<Vec<RecallTraceItem>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        // `now` in epoch seconds is the drain's telemetry clock only.
        let telemetry_secs = persistence_kit::timestamp::parse_iso8601(now).map_or(0.0, |ms| ms as f64 / 1000.0);
        self.drain_recall_traces(handle, telemetry_secs);
        estate.recent_recall_traces(since, now).map_err(|e| remap("recentRecallTraces", "", e).into())
    }
}
