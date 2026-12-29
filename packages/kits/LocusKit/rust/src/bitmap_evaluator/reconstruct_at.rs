use super::*;

impl BitmapEvaluator {
    // -----------------------------------------------------------------
    // Historical reconstruction (cookbook § 5.3)
    // -----------------------------------------------------------------

    /// Reconstruct a row's full bitmap state as of `as_of` (HLC) by
    /// folding the row's audit log via
    /// `AuditLogFold::project_state_at`. Returns `None` when the row
    /// has no events at or before `as_of` (it did not exist yet at
    /// that point — the genesis capture event is the earliest fact
    /// in the log).
    pub(super) fn reconstruct_at(
        row_id: &str,
        as_of: substrate_types::hlc::HLC,
        store: &dyn DrawerStore,
    ) -> Result<Option<substrate_ml::audit_log_fold::ProjectedRowState>, LocusKitError> {
        let uuid = crate::drawer_store_inmemory::require_uuid(row_id, "rowID")?;
        let events = store.audit_events_for_row(row_id)?;
        Ok(
            substrate_ml::audit_log_fold::AuditLogFold::project_state_at(
                substrate_lib::verbs::RowId(uuid.as_u128()),
                substrate_lib::verbs::NounType::Drawer,
                &events,
                as_of,
            ),
        )
    }
}
