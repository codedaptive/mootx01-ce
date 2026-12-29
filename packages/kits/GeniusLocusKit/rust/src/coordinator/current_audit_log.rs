//! `EstateCoordinator::current_audit_log`: Pull audit rows from the estate's LocusKit tier, bridge
//! them into `UnifiedAuditEntry` values, and return them as a transient log for `handle`.

use super::*;

impl EstateCoordinator {
    /// Pull audit rows from the estate's LocusKit tier, bridge them into
    /// `UnifiedAuditEntry` values, and return them as a transient log for
    /// `handle`.
    ///
    /// Idempotent: entries are content-addressed, so re-feeding the same rows
    /// is a G-Set no-op. The pull is unbounded over the estate's stored audit
    /// history, so no wall-clock read happens here and the result is determined
    /// entirely by the estate's contents.
    ///
    /// The log is not stored on the coordinator, so each call pays O(N) once
    /// (a per-drawer audit walk) and leaves no permanent residue. A direct
    /// `AuditLog::iterate` walk would skip the per-drawer reads, but needs
    /// `Estate.store` exposed publicly.
    pub fn current_audit_log(
        &self,
        handle: &EstateHandle,
    ) -> Result<crate::audit::UnifiedAuditLog, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        crate::hydration::feed_audit_log_from_estate(estate).map_err(|e| {
            VerbDispatchError::from(remap(
                "currentAuditLog",
                &uuid_to_str(&handle.estate_uuid),
                e,
            ))
        })
    }
}
