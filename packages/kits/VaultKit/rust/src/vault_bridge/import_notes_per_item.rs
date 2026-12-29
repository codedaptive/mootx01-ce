//! `VaultBridge::import_notes_per_item`: per-item import with outcome accounting.

use super::per_item_import_state::PerItemImportState;
use super::{ImportReport, VaultBridge};
use crate::drawer_mapping::ImportOutcome;
use crate::error::VaultKitError;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

impl VaultBridge {
    pub(super) fn import_notes_per_item<'note>(
        &self,
        coordinator: &mut EstateCoordinator,
        notes: impl IntoIterator<Item = &'note crate::note_ir::NoteIR>,
        handle: &EstateHandle,
        state: &mut PerItemImportState<'_>,
        report: &mut ImportReport,
        now: i64,
    ) -> Result<(), VaultKitError> {
        for note in notes {
            let outcome = self.mapping.import_note(
                note,
                coordinator,
                handle,
                state.existing_lineage_ids,
                state.existing_sensitivity,
                state.tombstoned_lineage_ids,
                state.existing_content_by_lineage,
                state.existing_stable_source_key_by_lineage,
                state.existing_tunnel_signatures,
                now,
            )?;
            match outcome {
                ImportOutcome::Written { tunnels_created, fdc_classified } => {
                    report.drawers_written += 1;
                    report.tunnels_created += tunnels_created;
                    if fdc_classified { report.fdc_classified += 1; } else { report.fdc_unclassified += 1; }
                    Self::record_dropped_fields(note, report);
                }
                ImportOutcome::Updated { tunnels_created, fdc_classified } => {
                    report.drawers_updated += 1;
                    report.tunnels_created += tunnels_created;
                    if fdc_classified { report.fdc_classified += 1; } else { report.fdc_unclassified += 1; }
                    Self::record_dropped_fields(note, report);
                }
                ImportOutcome::Skipped { .. } => {
                    report.items_skipped += 1;
                }
                ImportOutcome::SkippedUnchanged => {
                    // Content-idempotent no-op: lineage active, content unchanged.
                    // No substrate write occurs; the count is surfaced for observability.
                    report.drawers_skipped_unchanged += 1;
                }
                ImportOutcome::SkippedTombstoned => {
                    // Tombstone respected: lineage was erased, not resurrected.
                    // Surfaced in the report so callers know which notes were blocked.
                    report.drawers_skipped_tombstoned += 1;
                }
                ImportOutcome::SkippedWithPartialWrite { .. } => {
                    // A typed discipline refusal rolled back an existing-lineage
                    // update. S-38 counts it separately and continues to the
                    // encode sweep and receipt, never absorbing it into items_skipped.
                    report.drawers_skipped_partial_write += 1;
                }
            }
        }
        Ok(())
    }
}
