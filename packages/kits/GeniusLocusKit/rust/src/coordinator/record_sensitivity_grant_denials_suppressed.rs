//! `EstateCoordinator::record_sensitivity_grant_denials_suppressed`: Record the start of a window
//! in which denial rows are suppressed.

use super::*;

impl EstateCoordinator {
    /// Record the start of a window in which denial rows are suppressed.
    /// Uses `SensitivityGrantDenied` with a fresh row id, the tier token,
    /// null `before_value`, and integer `after_value = window_ends_at_ms`;
    /// an ordinary denial keeps `after_value` null.
    ///
    /// Fails with `UnderlyingEstateFailure` if durable storage is missing
    /// or the durable append fails; no in-memory entry is added on failure.
    pub fn record_sensitivity_grant_denials_suppressed(
        &mut self,
        handle: &EstateHandle,
        tier: locus_kit::adjectives::AdjectiveSensitivity,
        window_ends_at_ms: i64,
        now_ms: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.append_sensitivity_audit_entry(
            handle,
            crate::audit::UnifiedAuditVerb::SensitivityGrantDenied,
            Uuid::new_v4(),
            Self::sensitivity_audit_token(tier),
            crate::audit::UnifiedAuditValue::Null,
            crate::audit::UnifiedAuditValue::Integer(window_ends_at_ms),
            now_ms,
        )
    }
}
