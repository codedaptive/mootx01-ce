//! `EstateCoordinator::audit_trail`: one row's sealed audit events. Twin of
//! Swift `GeniusLocusKit.auditTrail(in:rowID:)` (Verbs/GeniusLocusKit+auditTrail.swift).

use super::{remap, EstateCoordinator, EstateHandle, VerbDispatchError};

impl EstateCoordinator {
    /// The sealed audit events of `row_id` in HLC-ascending order; empty when
    /// the row has none. No sensitivity filtering. The scan is LocusKit's
    /// `Estate::audit_trail`.
    ///
    /// The handle check is stale-only: a quiesced or draining estate still
    /// reads, as the Swift twin does.
    ///
    /// # Errors
    /// `EstateNotOpen` when the handle is not in the registry; an estate
    /// error (a `row_id` that is not a UUID, a failed audit-log read) is
    /// returned remapped as `Verb`.
    pub fn audit_trail(
        &self,
        handle: &EstateHandle,
        row_id: &str,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, VerbDispatchError> {
        let estate = self
            .registry
            .get(handle)
            .ok_or(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        estate
            .audit_trail(row_id)
            .map_err(|e| remap("auditTrail", "", e).into())
    }
}
