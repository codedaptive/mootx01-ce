//! `EstateCoordinator::append_reindex_complete_marker`: Append a reindex-completion marker — the
//! CYCLE tier-3 boundary.

use super::*;

impl EstateCoordinator {
    /// Append a reindex-completion marker — the CYCLE tier-3 boundary.
    /// `completed_at_ms` is epoch milliseconds, the HLC boundary's own unit;
    /// it passes to LocusKit unchanged as the wall time the marker's HLC
    /// stamp is drawn at.
    pub fn append_reindex_complete_marker(
        &self,
        handle: &EstateHandle,
        row_count: usize,
        session_id: &str,
        completed_at_ms: i64,
    ) -> Result<(), VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .append_reindex_complete_marker(row_count, session_id, completed_at_ms)
            .map_err(|e| remap("appendReindexCompleteMarker", session_id, e).into())
    }
}
