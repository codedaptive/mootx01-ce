//! `EstateCoordinator::reanchor_anchor_at`: Update a drawer's lattice anchor with an explicit
//! audit identity and reason, at the caller's instant.

use super::*;

impl EstateCoordinator {
    // MARK: - reanchor_anchor_at

    /// Update a drawer's lattice anchor with an explicit audit identity and
    /// reason, rather than the generic estate-owner attribution `reanchor_at`
    /// stamps, at the instant `now`. For automated tool-driven repairs (e.g.
    /// `moot_reclassify_fdc`) that must not misattribute their audit event to
    /// the estate owner or a generic reason string.
    ///
    /// `now` is epoch milliseconds, never seconds: it goes straight to
    /// `Estate::reanchor_anchor_at`, which stamps the audit event's HLC with
    /// it. This method reads no clock.
    pub fn reanchor_anchor_at(
        &self,
        handle: &EstateHandle,
        row_id: &str,
        to_lattice: LatticeAnchor,
        changed_by: &str,
        reason: &str,
        now: i64,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        estate
            .reanchor_anchor_at(row_id, to_lattice, changed_by, reason, now)
            .map_err(|e| remap("reanchorAnchor", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
