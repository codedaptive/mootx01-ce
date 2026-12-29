//! `EstateCoordinator::recall`: Recall rows from the estate addressed by `handle`, draining the
//! stream into a materialized array.

use super::*;

impl EstateCoordinator {
    // MARK: - recall

    /// Recall rows from the estate addressed by `handle`, draining the
    /// stream into a materialized array.
    ///
    /// Internal reads — dreaming, standing signals, recipes/lenses, migration,
    /// benchmarks — must NOT write recall-trace rows (B-10a).
    ///
    /// This plain `recall` variant is used by internal callers and the legacy
    /// compatibility path; it leaves `trace_limit` None so no trace rows are
    /// written (B-10a compliant).
    ///
    /// Frame-size cap: when no explicit limit is set, results are capped at 50.
    /// Callers that need the full estate (e.g. VaultBridge) must set an explicit
    /// `frame.limit` before calling.
    pub fn recall(
        &self,
        handle: &EstateHandle,
        frame: RecallFrame,
        now: i64,
    ) -> Result<Vec<Drawer>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        // trace_limit intentionally None — internal caller, no trace rows (B-10a).
        // Default cap of 50 when the frame sets no limit.
        let cap = frame.limit.unwrap_or(50);
        let all = estate.recall(frame, now).collect_all();
        Ok(all.into_iter().take(cap).collect())
    }
}
