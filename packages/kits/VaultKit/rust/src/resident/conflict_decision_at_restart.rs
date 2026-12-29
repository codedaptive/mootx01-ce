//! `ConflictDecision::at_restart`: the import's verdict on a startup note with
//! no baseline, from `RestartDecision` (S-35, S-36).

use super::conflict_decision::ConflictDecision;
use super::is_vault_fenced::is_vault_fenced;
use super::restart_decision::RestartDecision;
use super::synced_note::SyncedNote;
use crate::canonical_index::CanonicalIndex;
use crate::note_ir::NoteIR;
use crate::vault_export_manifest::VaultExportManifest;
use locus_kit::drawer::Drawer;
use uuid::Uuid;

impl ConflictDecision {
    /// Decide a startup note with no baseline, mapped to `lineage` and reading
    /// `text`, by its stamp in `manifest` (found through `manifest_keys`, the
    /// index of its file keys) when usable, else by S-35's row
    /// rules. Returns the verdict and, for a conflict, the id of the believed
    /// row the estate version comes from, which the path's stamp names.
    ///
    /// A conflict keeps the believed row's body, sets the path's baseline to
    /// that body and `text`, and writes back when the row may cross the export
    /// privacy fence. An estate-only change awaits export; no change is
    /// skipped.
    pub(super) fn at_restart(
        note: &NoteIR,
        lineage: Uuid,
        text: &str,
        manifest: Option<&VaultExportManifest>,
        manifest_keys: &CanonicalIndex<'_>,
        drawers: &[Drawer],
    ) -> (Self, Option<String>) {
        match RestartDecision::for_note(note, lineage, text, manifest, manifest_keys, drawers) {
            RestartDecision::Conflict => match RestartDecision::believed_row(lineage, drawers) {
                Some(row) => (
                    Self::DoubleChange {
                        lineage,
                        estate_content: row.content.clone(),
                        baseline: SyncedNote {
                            estate_content: row.content.clone(),
                            vault_path: format!("{}.md", note.stable_source_key),
                            vault_text: text.to_owned(),
                        },
                        write_back: !is_vault_fenced(row.exportability()),
                    },
                    Some(row.id.clone()),
                ),
                None => (Self::Skip, None),
            },
            RestartDecision::ImportNote => (Self::Import, None),
            RestartDecision::AwaitExport => (Self::AwaitExport, None),
            RestartDecision::Unchanged => (Self::Skip, None),
            RestartDecision::ImportWithoutStamp => (Self::ImportWithoutStamp, None),
        }
    }
}
