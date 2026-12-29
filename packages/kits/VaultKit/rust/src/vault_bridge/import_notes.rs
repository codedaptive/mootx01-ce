//! `VaultBridge::import_notes`: the shared import core.
//!
//! Over the 150-line limit: `import_notes` is kept whole because cutting it needs a new
//! helper, which is a logic edit.

use super::import_tail::ImportTail;
use super::notes_import_params::NotesImportParams;
use super::per_item_import_state::PerItemImportState;
use super::{ImportReport, VaultBridge};
use crate::drawer_mapping::{discipline_violation_reason, ms_to_iso8601};
use crate::error::{verb_dispatch_failure, VaultKitError};
use crate::json_string::json_string;
use crate::lock_coordinator::lock_coordinator;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::frames::CaptureFrame;
use std::sync::MutexGuard;

impl VaultBridge {
    pub(super) fn import_notes(
        &self,
        mut coordinator: MutexGuard<'_, EstateCoordinator>,
        notes: &[crate::note_ir::NoteIR],
        handle: &EstateHandle,
        params: NotesImportParams<'_>,
    ) -> Result<ImportReport, VaultKitError> {
        let NotesImportParams {
            source,
            now,
            progress,
            mode,
            precomputed_drawer_state,
            tail,
            window_hook,
            between_hook,
        } = params;
        let _ = progress;
        coordinator.set_encode_speed(handle, mode);
        let (existing_lineage_ids, existing_wings, existing_content_by_lineage, existing_stable_source_key_by_lineage) =
            match precomputed_drawer_state {
                Some(state) => state,
                None => self.existing_drawer_state(&coordinator, handle, now)?,
            };
        let existing_sensitivity = self.existing_sensitivity_by_lineage(&coordinator, handle, now)?;
        let tombstoned_lineage_ids =
            self.existing_tombstoned_lineage_ids(&coordinator, handle, now, &existing_lineage_ids)?;
        let mut existing_tunnel_sigs = self.existing_tunnel_signatures(&coordinator, handle, &existing_wings)?;
        if let Some(hook) = window_hook {
            hook();
        }

        let mut report = ImportReport::default();
        let (keyless, notes): (Vec<&crate::note_ir::NoteIR>, Vec<&crate::note_ir::NoteIR>) =
            notes.iter().partition(|note| {
                matches!(note.kind.as_str(), "kg_entity" | "kg_triple") && note.stable_source_key.is_empty()
            });
        report.items_skipped += keyless.len();
        let mut per_item_state = PerItemImportState {
            existing_lineage_ids: &existing_lineage_ids,
            existing_sensitivity: &existing_sensitivity,
            tombstoned_lineage_ids: &tombstoned_lineage_ids,
            existing_content_by_lineage: &existing_content_by_lineage,
            existing_stable_source_key_by_lineage: &existing_stable_source_key_by_lineage,
            existing_tunnel_signatures: &mut existing_tunnel_sigs,
        };

        // Size gate (automatic — NOT user-controlled), single-sourced in
        // import_policy; only this NoteIR path consults it. PalaceBridge and
        // JsonImportBridge always write in BULK_WINDOW windows. A source at
        // or below the threshold is written in one bulk capture_batch transaction;
        // a larger one streams per-item.
        let use_bulk = crate::import_policy::use_bulk(notes.len());
        if use_bulk {
            // Bulk path: collect qualified (note, frame, is_update, classified)
            // tuples, submit all frames in one transaction via capture_batch,
            // then apply post-capture work (KG facts, tunnels) per-note.
            // Guard-skipped notes update report counters inside build_note_frame.
            let mut qualified: Vec<(&crate::note_ir::NoteIR, CaptureFrame, bool, bool)> = Vec::new();
            for note in notes {
                if let Some((frame, is_update, classified)) = self.mapping.build_note_frame(
                    note,
                    &existing_lineage_ids,
                    &existing_sensitivity,
                    &tombstoned_lineage_ids,
                    &existing_content_by_lineage,
                    &existing_stable_source_key_by_lineage,
                    &mut report.items_skipped,
                    &mut report.drawers_skipped_unchanged,
                    &mut report.drawers_skipped_tombstoned,
                ) {
                    qualified.push((note, frame, is_update, classified));
                }
            }
            if !qualified.is_empty() {
                let frames: Vec<CaptureFrame> = qualified.iter().map(|(_, f, _, _)| f.clone()).collect();
                match coordinator.capture_batch(handle, frames, now) {
                    Ok(drawers) => {
                        for ((note, frame, is_update, classified), drawer) in qualified.iter().zip(drawers.iter()) {
                            let tunnels = self.mapping.apply_note_post_capture(
                                note,
                                frame,
                                drawer,
                                &mut coordinator,
                                handle,
                                per_item_state.existing_tunnel_signatures,
                                now,
                            )?;
                            if *is_update { report.drawers_updated += 1; } else { report.drawers_written += 1; }
                            report.tunnels_created += tunnels;
                            if *classified { report.fdc_classified += 1; } else { report.fdc_unclassified += 1; }
                            Self::record_dropped_fields(note, &mut report);
                        }
                    }
                    Err(e) if discipline_violation_reason(&e).is_some() => {
                        self.import_notes_per_item(
                            &mut coordinator,
                            qualified.iter().map(|(note, ..)| *note),
                            handle,
                            &mut per_item_state,
                            &mut report,
                            now,
                        )?;
                    }
                    Err(e) => return Err(verb_dispatch_failure(e)),
                }
            }
        } else {
            self.import_notes_per_item(
                &mut coordinator,
                notes,
                handle,
                &mut per_item_state,
                &mut report,
                now,
            )?;
        }
        drop(coordinator);
        report.enqueued_for_encode = match between_hook {
            Some(hook) => crate::enqueue_missing_drawers_between::enqueue_missing_drawers_between(
                &self.coordinator,
                handle,
                None,
                now,
                hook,
            )?,
            None => crate::enqueue_missing_drawers::enqueue_missing_drawers(&self.coordinator, handle, None, now)?,
        };
        let mut coordinator = lock_coordinator(&self.coordinator);
        if tail == ImportTail::InReply {
            let facts_paid = coordinator
                .encode_owed_fact_vectors(handle, now)
                .map_err(|e| VaultKitError::VerbError(format!("fact vector pass failed: {e}")))?;
            if facts_paid > 0 {
                eprintln!("[vault-import] {facts_paid} facts given their span vectors");
            }
        }
        if report.enqueued_for_encode > 0 {
            coordinator.request_retrain_if_resident(handle, now);
        }

        let entry = format!(
            "{{\"operation\":\"vault-import\",\"source\":{},\"drawersWritten\":{},\"drawersUpdated\":{},\"itemsSkipped\":{},\"tunnelsCreated\":{},\"drawersSkippedPartialWrite\":{},\"occurredAt\":\"{}\"}}",
            json_string(source),
            report.drawers_written,
            report.drawers_updated,
            report.items_skipped,
            report.tunnels_created,
            report.drawers_skipped_partial_write,
            ms_to_iso8601(now),
        );
        self.write_receipt(&coordinator, &entry, handle, now)?;
        Ok(report)
    }
}
