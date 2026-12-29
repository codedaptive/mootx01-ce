//! `EstateCoordinator::verify_audit_chain`: Verify the estate's audit chain from a freshly-replayed
//! snapshot, read-only.

use super::*;

impl EstateCoordinator {
    /// Verify the estate's audit chain from a freshly-replayed snapshot, read-only.
    ///
    /// Walks the estate's LocusKit audit trail into a `UnifiedAuditLog` and runs
    /// `AuditChainVerifier::verify` on it WITHOUT mutating the coordinator's
    /// stored log. The maintenance reader holds the coordinator by shared
    /// reference, so it uses this `&self` path. The audit-integrity monitor
    /// (NEURONKIT_SPEC § 9 C-4) consumes the report.
    pub fn verify_audit_chain(
        &self,
        handle: &EstateHandle,
    ) -> Result<crate::audit::AuditChainReport, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let log: crate::audit::UnifiedAuditLog =
            crate::hydration::feed_audit_log_from_estate(estate).map_err(|e| {
                VerbDispatchError::from(remap(
                    "verifyAuditChain",
                    &uuid_to_str(&handle.estate_uuid),
                    e,
                ))
            })?;
        Ok(crate::audit::AuditChainVerifier::verify(&log))
    }
}
