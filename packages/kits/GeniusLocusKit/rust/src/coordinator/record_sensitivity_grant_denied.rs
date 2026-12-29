//! `EstateCoordinator::record_sensitivity_grant_denied`: Record that a sensitivity-unlock grant
//! request was DENIED (a failed `UnlockAuthority` verification).

use super::*;

impl EstateCoordinator {
    /// Record that a sensitivity-unlock grant request was DENIED (a
    /// failed `UnlockAuthority` verification). A fresh id is minted for
    /// the denial event itself — there is no persisted grant to
    /// correlate. `after_value` remains null.
    /// Fails with `UnderlyingEstateFailure` if durable storage is missing
    /// or the durable append fails; no in-memory entry is added on failure.
    pub fn record_sensitivity_grant_denied(
        &mut self,
        handle: &EstateHandle,
        tier: locus_kit::adjectives::AdjectiveSensitivity,
        now_ms: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.append_sensitivity_audit_entry(
            handle,
            crate::audit::UnifiedAuditVerb::SensitivityGrantDenied,
            Uuid::new_v4(),
            Self::sensitivity_audit_token(tier),
            crate::audit::UnifiedAuditValue::Null,
            crate::audit::UnifiedAuditValue::Null,
            now_ms,
        )
    }
}
