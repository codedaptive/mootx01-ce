//! `EstateCoordinator::prune_recall_traces`: Delete recall-trace rows whose `recalled_at` is
//! strictly before `cutoff`.

use super::*;

impl EstateCoordinator {
    // MARK: - prune_recall_traces

    /// Delete recall-trace rows whose `recalled_at` is strictly before
    /// `cutoff`. Returns the number of rows deleted.
    ///
    /// `cutoff` is an ISO8601 string derived from the caller's deterministic
    /// `now`. Called after the dreaming daemon's reward sweep to keep the
    /// recall_trace table bounded (B-1 compliance). Delegates to
    /// `Estate::prune_recall_traces`, after draining the `recall-trace` stream
    /// so queued traces are pruned like written ones.
    pub fn prune_recall_traces(
        &self,
        handle: &EstateHandle,
        cutoff: &str,
    ) -> Result<usize, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        // `cutoff` in epoch seconds is the drain's telemetry clock only.
        let telemetry_secs = persistence_kit::timestamp::parse_iso8601(cutoff).map_or(0.0, |ms| ms as f64 / 1000.0);
        self.drain_recall_traces(handle, telemetry_secs);
        estate.prune_recall_traces(cutoff).map_err(|e| remap("pruneRecallTraces", "", e).into())
    }
}
