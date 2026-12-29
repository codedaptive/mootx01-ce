//! Estate audit and history API.
//!
//! Two methods sit on `Estate` here: the per-row `audit_trail` and a
//! historical `bitmap_state` reconstruction. Both return `Result<T, LocusKitError>` to match
//! the verb surface error contract.
//!
//! ## Reconstruction via the audit log fold (cookbook § 5.3)
//!
//! `bitmap_state(row_id, as_of: HLC)` folds the row's sealed audit
//! events via `AuditLogFold::project_state_at`: events at or before
//! `as_of` are replayed in HLC order starting from the genesis
//! capture event, producing the projected
//! `(adjective, operational, provenance)` snapshot. State is keyed on
//! HLC, not wall-clock (single-maker HLC and event integrity:
//! wall-clock is not a fold axis).
//!
//! All three bitmap columns are reconstructed from the same fold —
//! each `AuditEvent` carries the after-snapshot for all columns; the
//! audit log is a single sequence per row, not per-column partitions.

use crate::audit_types::BitmapState;
use crate::drawer_store_inmemory::require_uuid;
use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    // -----------------------------------------------------------------------
    // audit_trail (per-row)
    // -----------------------------------------------------------------------

    /// All audit events for a single row, ordered by HLC ascending. A freshly-captured
    /// drawer's trail is non-empty: the gated capture writes a sealed genesis
    /// `AuditEvent` immediately. Subsequent mutations (`withdraw`, `mutate_adjective`,
    /// `mutate_operational`) each append one additional sealed event.
    ///
    /// # Parameters
    ///
    /// - `row_id`: the drawer's stable id.
    ///
    /// # Errors
    ///
    /// - `LocusKitError::InvalidContent` when `row_id` is not a UUID.
    /// - `LocusKitError::Storage` when the audit-log read fails.
    /// - `LocusKitError::DatabaseUnavailable` from a store that does not
    ///   override `audit_events_for_row` (the trait default).
    pub fn audit_trail(
        &self,
        row_id: &str,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        // The row's sealed audit events in HLC order, the audit-log source of truth.
        // Events are snapshots, not deltas. Wall-clock is not an ordering or fold axis (§11).
        self.store.audit_events_for_row(row_id)
    }

    // -----------------------------------------------------------------------
    // bitmap_state
    // -----------------------------------------------------------------------

    /// Reconstruct a row's bitmap state as of an HLC by folding the
    /// sealed audit log via `AuditLogFold::project_state_at`
    /// (cookbook § 5.3). State evolves in ingest-HLC order per the
    /// clock decision; `as_of` is an HLC, not wall-clock.
    pub fn bitmap_state(
        &self,
        row_id: &str,
        as_of: substrate_types::hlc::HLC,
    ) -> Result<BitmapState, LocusKitError> {
        let uuid = require_uuid(row_id, "rowID")?;
        let events = self.store.audit_events_for_row(row_id)?;
        let projected = substrate_ml::audit_log_fold::AuditLogFold::project_state_at(
            substrate_lib::verbs::RowId(uuid.as_u128()),
            substrate_lib::verbs::NounType::Drawer,
            &events,
            as_of,
        )
        .ok_or_else(|| LocusKitError::DrawerNotFound {
            id: row_id.to_string(),
        })?;

        Ok(BitmapState {
            row_id: row_id.to_string(),
            as_of,
            adjective_bitmap: projected.adjective_bitmap,
            operational_bitmap: projected.operational_bitmap,
            provenance_bitmap: projected.provenance_bitmap,
        })
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests;
