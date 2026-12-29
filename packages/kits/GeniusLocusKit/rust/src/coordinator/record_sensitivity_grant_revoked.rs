//! `EstateCoordinator::record_sensitivity_grant_revoked`: Record a manual revocation (`mootx01
//! lock`) of a live grant.

use super::*;

impl EstateCoordinator {
    /// Record a manual revocation (`mootx01 lock`) of a live grant.
    /// `grant_id` should be the SAME id passed to
    /// `record_sensitivity_grant_issued` for the grant being revoked, so
    /// the two entries correlate by `row_id`.
    /// Fails with `UnderlyingEstateFailure` if durable storage is missing
    /// or the durable append fails; no in-memory entry is added on failure.
    pub fn record_sensitivity_grant_revoked(
        &mut self,
        handle: &EstateHandle,
        tier: locus_kit::adjectives::AdjectiveSensitivity,
        grant_id: Uuid,
        now_ms: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.append_sensitivity_audit_entry(
            handle,
            crate::audit::UnifiedAuditVerb::SensitivityGrantRevoked,
            grant_id,
            Self::sensitivity_audit_token(tier),
            crate::audit::UnifiedAuditValue::Integer(1),
            crate::audit::UnifiedAuditValue::Null,
            now_ms,
        )
    }
}
