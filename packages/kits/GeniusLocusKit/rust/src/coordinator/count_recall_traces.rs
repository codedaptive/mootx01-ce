//! `EstateCoordinator::count_recall_traces`: Return the total number of recall-trace rows in the
//! estate.

use super::*;

impl EstateCoordinator {
    // MARK: - count_recall_traces

    /// Return the total number of recall-trace rows in the estate.
    ///
    /// Used by `moot_estate_status` to report the trace table size. Drains the
    /// `recall-trace` stream first, so queued traces are counted.
    pub fn count_recall_traces(
        &self,
        handle: &EstateHandle,
    ) -> Result<usize, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        // This read has no clock; 0.0 only affects the drain's telemetry.
        self.drain_recall_traces(handle, 0.0);
        estate
            .count_recall_traces()
            .map_err(|e| remap("countRecallTraces", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
