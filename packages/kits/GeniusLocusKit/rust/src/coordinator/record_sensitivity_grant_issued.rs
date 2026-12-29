//! `EstateCoordinator::record_sensitivity_grant_issued`: Record that a sensitivity-unlock grant was
//! approved and is now live.

use super::*;

impl EstateCoordinator {
    // MARK: - sensitivity unlock audit verbs
    //
    // Sensitivity-unlock audit verbs use dedicated `UnifiedAuditVerb` cases
    // (sensitivityGrantIssued/Denied/Revoked, sensitivityReadUnderGrant), not
    // the federation-reserved grantIssued/grantRevoked (see `audit/log.rs`'s
    // enum doc comment). `issue_grant`/`revoke_grant` append the
    // federation-reserved verbs through `append_grant_audit_entry`, a helper
    // separate from `append_sensitivity_audit_entry`; both append through the
    // same synthetic-entry encoding (`hydration::write_synthetic_audit_event`).
    // `tier` uses LocusKit's existing `AdjectiveSensitivity` rather than a new
    // type: GeniusLocusKit must not depend on a higher-layer (AriaMcpKit) tier
    // vocabulary.

    /// Record that a sensitivity-unlock grant was approved and is now
    /// live. `grant_id` is a fresh identifier the caller mints per grant;
    /// `expires_at_ms` (epoch-milliseconds) is stored in `after_value` so
    /// expiry is derivable from the log alone (out-of-band sensitivity grants: expiry is
    /// passive, no dedicated expiry-time writer).
    /// Fails with `UnderlyingEstateFailure` if durable storage is missing
    /// or the durable append fails; no in-memory entry is added on failure.
    pub fn record_sensitivity_grant_issued(
        &mut self,
        handle: &EstateHandle,
        tier: locus_kit::adjectives::AdjectiveSensitivity,
        grant_id: Uuid,
        expires_at_ms: i64,
        now_ms: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.append_sensitivity_audit_entry(
            handle,
            crate::audit::UnifiedAuditVerb::SensitivityGrantIssued,
            grant_id,
            Self::sensitivity_audit_token(tier),
            crate::audit::UnifiedAuditValue::Null,
            crate::audit::UnifiedAuditValue::Integer(expires_at_ms),
            now_ms,
        )
    }
}
