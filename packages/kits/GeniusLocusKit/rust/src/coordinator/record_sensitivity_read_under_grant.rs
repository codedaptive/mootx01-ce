//! `EstateCoordinator::record_sensitivity_read_under_grant`: the read-under-grant
//! audit writer. Twin of Swift `GeniusLocusKit.recordSensitivityReadUnderGrant`
//! (Sources/GeniusLocusKit/Verbs/GeniusLocusKit+recordSensitivityReadUnderGrant.swift).

use uuid::Uuid;

use super::{EstateCoordinator, EstateHandle, GeniusLocusKitError};

impl EstateCoordinator {
    /// Record that a specific drawer was read only because a live
    /// sensitivity grant admitted it past the default ceiling. `row_id`
    /// here is the DRAWER's own id (parsed from `drawer_id`), not a grant
    /// id: unlike the lifecycle writers in the parent module, a
    /// read-under-grant entry is about a specific row.
    ///
    /// A closed or unknown handle returns `EstateNotOpen` first. A `drawer_id`
    /// that is not a hyphenated UUID (either case) returns `MalformedDrawerId`
    /// and appends nothing. With a valid id, missing durable storage or a
    /// failed append returns `UnderlyingEstateFailure` with no in-memory entry,
    /// and an exhausted stamp generator returns `CounterExhausted`.
    pub fn record_sensitivity_read_under_grant(
        &mut self,
        handle: &EstateHandle,
        tier: locus_kit::adjectives::AdjectiveSensitivity,
        drawer_id: &str,
        now_ms: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        let malformed = || GeniusLocusKitError::MalformedDrawerId { drawer_id: drawer_id.to_owned() };
        let row_uuid = Uuid::parse_str(drawer_id).map_err(|_| malformed())?;
        // `Uuid::parse_str` also reads braced, URN and unhyphenated spellings
        // that Swift's `UUID(uuidString:)` refuses.
        if !row_uuid.hyphenated().to_string().eq_ignore_ascii_case(drawer_id) {
            return Err(malformed());
        }
        self.append_sensitivity_audit_entry(
            handle,
            crate::audit::UnifiedAuditVerb::SensitivityReadUnderGrant,
            row_uuid,
            Self::sensitivity_audit_token(tier),
            crate::audit::UnifiedAuditValue::Null,
            crate::audit::UnifiedAuditValue::Null,
            now_ms,
        )
    }
}
