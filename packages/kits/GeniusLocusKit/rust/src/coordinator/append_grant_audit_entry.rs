//! `EstateCoordinator::append_grant_audit_entry`: Shared append helper for
//! `issue_grant`/`revoke_grant`'s grant-lifecycle audit entries.

use super::*;

impl EstateCoordinator {
    /// Shared append helper for `issue_grant`/`revoke_grant`'s grant-lifecycle
    /// audit entries. Same durable-write + in-memory-map double-write shape as
    /// `append_sensitivity_audit_entry`; both FAIL-CLOSED on missing storage,
    /// since every grant-lifecycle and sensitivity audit entry must land durably.
    /// Each entry carries one stamp drawn before the write from the estate's
    /// DrawerStore (`draw_audit_stamp(now_ms)`), shared by the durable row and
    /// the in-memory entry. A missing storage or DrawerStore reports
    /// `GrantError::GrantNotFound(grant_id)` (no estate surface for the handle);
    /// an exhausted generator reports `GrantError::CounterExhausted`, and any
    /// other stamp draw error or a write error `GrantError::StorageFailure` with
    /// the error's text, as `issue_grant` and `revoke_grant` do; nothing is written.
    pub(super) fn append_grant_audit_entry(
        &mut self,
        handle: &EstateHandle,
        verb: crate::audit::UnifiedAuditVerb,
        grant_id: Uuid,
        custody_token: &'static str,
        before_value: crate::audit::UnifiedAuditValue,
        after_value: crate::audit::UnifiedAuditValue,
        now_ms: i64,
    ) -> Result<(), GrantError> {
        let storage = self.storages.get(handle)
            .cloned()
            .ok_or(GrantError::GrantNotFound(grant_id))?;
        let store = self.recall_stores.get(handle)
            .ok_or(GrantError::GrantNotFound(grant_id))?;
        let hlc = crate::audit::draw_estate_audit_stamp::draw_estate_audit_stamp(store.as_ref(), now_ms)
            .map_err(|e| match e {
                GeniusLocusKitError::CounterExhausted => GrantError::CounterExhausted,
                other => GrantError::StorageFailure(other.to_string()),
            })?;
        crate::hydration::write_synthetic_audit_event(
            storage.as_ref(),
            Uuid::from_bytes(handle.estate_uuid),
            grant_id,
            verb,
            custody_token,
            &before_value,
            &after_value,
            hlc,
            "grant-audit",
        )
        .map_err(|e| GrantError::StorageFailure(e.to_string()))?;

        let entry = crate::audit::UnifiedAuditEntry::new(
            crate::audit::AuditTier::Locus,
            hlc,
            verb,
            crate::audit::EntryUUID(grant_id.as_u128().to_be_bytes()),
            custody_token,
            before_value,
            after_value,
            None,
        );
        self.audit_logs
            .entry(*handle)
            .or_default()
            .add(entry);
        Ok(())
    }
}
