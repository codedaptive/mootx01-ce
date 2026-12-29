//! `EstateCoordinator::audit_events`: Estate-wide audit page in HLC order, strictly after `after`
//! (None = from the beginning), capped at `limit` — the paging seam for the timing derivation
//! behind `moot_timing_report`.

use super::*;

impl EstateCoordinator {
    /// Estate-wide audit page in HLC order, strictly after `after` (None =
    /// from the beginning), capped at `limit` — the paging seam for the timing
    /// derivation behind `moot_timing_report`. GLK adds handle
    /// validation only; the scan is LocusKit's `Estate::audit_events`.
    pub fn audit_events(
        &self,
        handle: &EstateHandle,
        after: Option<substrate_types::hlc::HLC>,
        limit: usize,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .audit_events(after, limit)
            .map_err(|e| remap("auditEvents", "", e).into())
    }
}
