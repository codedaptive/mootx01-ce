//! `EstateCoordinator::verify_audit_chain_with_rejections`: Verify the estate's audit chain AND
//! surface the ingress-rejected entry count from the SAME freshly-replayed snapshot, read-only.

use super::*;

impl EstateCoordinator {
    /// Verify the estate's audit chain AND surface the ingress-rejected
    /// entry count from the SAME freshly-replayed snapshot, read-only.
    ///
    /// Additive sibling of `verify_audit_chain`: same replay, same verifier call,
    /// plus `UnifiedAuditLog::rejected_count()` off the SAME log build (no
    /// second O(N) replay). This method exists because the maintenance
    /// reader adapter (`estate_maintenance_reader.rs`) needs both values
    /// to build the daemon's `AuditVerdict` and a second full replay per
    /// audit-check cycle would double the read cost for no benefit.
    pub fn verify_audit_chain_with_rejections(
        &self,
        handle: &EstateHandle,
    ) -> Result<(crate::audit::AuditChainReport, usize), VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let log: crate::audit::UnifiedAuditLog =
            crate::hydration::feed_audit_log_from_estate(estate).map_err(|e| {
                VerbDispatchError::from(remap(
                    "verifyAuditChainWithRejections",
                    &uuid_to_str(&handle.estate_uuid),
                    e,
                ))
            })?;
        let report = crate::audit::AuditChainVerifier::verify(&log);
        Ok((report, log.rejected_count()))
    }
}
