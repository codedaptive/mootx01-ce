//! `EstateCoordinator::append_sensitivity_audit_entry`: Shared append helper for the four
//! `record_sensitivity_grant_*` methods and `record_sensitivity_read_under_grant`.

use super::*;

impl EstateCoordinator {
    /// Shared append helper for the four `record_sensitivity_grant_*` methods and
    /// `record_sensitivity_read_under_grant`. Writes durably FIRST through `storage.audit_log()` (the `_storagekit_audit` seam
    /// `feed_synthetic_audit_entries` reads back on the next hydrate). Only on
    /// success does it add the same entry to the in-memory `self.audit_logs`
    /// map (live-session read-back via `audit_log(&self, handle)`). Each entry
    /// carries one stamp drawn before the write from the estate's DrawerStore
    /// (`draw_audit_stamp(now_ms)`, `now_ms` in epoch-milliseconds), so repeated
    /// entries in one millisecond stay distinct and ordered and carry the estate
    /// generator's node id; the durable row and the in-memory entry share it.
    /// `tier` (the audit entry field) is always `Locus` since a sensitivity grant
    /// governs LocusKit-tier drawers.
    ///
    /// A handle not in the registry returns `GeniusLocusKitError::EstateNotOpen`
    /// first, as Swift's `appendSensitivityAuditEntry` does. On an open handle,
    /// missing retained storage returns `GeniusLocusKitError::UnderlyingEstateFailure`
    /// with reason "no durable storage for the sensitivity audit row", and a
    /// missing DrawerStore with reason "no drawer store to stamp the sensitivity
    /// audit row". An exhausted generator returns `CounterExhausted`; any other
    /// stamp draw failure and a durable write failure use `UnderlyingEstateFailure`.
    /// Because the draw and the durable append come first, a failure leaves no
    /// row, durable or in-memory.
    pub(super) fn append_sensitivity_audit_entry(
        &mut self,
        handle: &EstateHandle,
        verb: crate::audit::UnifiedAuditVerb,
        row_id: Uuid,
        field_path: &'static str,
        before_value: crate::audit::UnifiedAuditValue,
        after_value: crate::audit::UnifiedAuditValue,
        now_ms: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        let storage = self.storages.get(handle).ok_or_else(|| {
            GeniusLocusKitError::UnderlyingEstateFailure {
                reason: "no durable storage for the sensitivity audit row".into(),
            }
        })?;
        let store = self.recall_stores.get(handle).ok_or_else(|| {
            GeniusLocusKitError::UnderlyingEstateFailure {
                reason: "no drawer store to stamp the sensitivity audit row".into(),
            }
        })?;
        let hlc = crate::audit::draw_estate_audit_stamp::draw_estate_audit_stamp(store.as_ref(), now_ms)?;
        crate::hydration::write_synthetic_audit_event(
            storage.as_ref(),
            Uuid::from_bytes(handle.estate_uuid),
            row_id,
            verb,
            field_path,
            &before_value,
            &after_value,
            hlc,
            "sensitivity-audit",
        )
        .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
            reason: e.to_string(),
        })?;

        let entry = crate::audit::UnifiedAuditEntry::new(
            crate::audit::AuditTier::Locus,
            hlc,
            verb,
            crate::audit::EntryUUID(row_id.as_u128().to_be_bytes()),
            field_path,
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
