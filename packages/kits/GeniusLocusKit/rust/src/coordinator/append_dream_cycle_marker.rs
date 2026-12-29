//! `EstateCoordinator::append_dream_cycle_marker`: Append a dream-cycle bracket marker to the
//! estate audit log.

use super::*;

impl EstateCoordinator {
    /// Append a dream-cycle bracket marker to the estate audit log. `verb` is
    /// `dreamStart` or `dreamEnd`; both ends of a cycle carry the same session
    /// id. Flag-gated with the encode markers (`MOOTX01_ENCODE_MARKERS=off`
    /// disables both — one recording facility). `marked_at` is epoch
    /// MILLISECONDS (the HLC boundary's unit).
    pub fn append_dream_cycle_marker(
        &self,
        handle: &EstateHandle,
        verb: &str,
        session_id: &str,
        marked_at: i64,
    ) -> Result<(), VerbDispatchError> {
        if !encode_markers_enabled() {
            return Ok(());
        }
        let estate = self.estate_for_verb(handle)?;
        estate
            .append_dream_cycle_marker(verb, session_id, marked_at)
            .map_err(|e| remap("appendDreamCycleMarker", session_id, e).into())
    }
}
