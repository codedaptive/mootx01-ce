use std::path::Path;

use super::chroma_adapter::MemPalaceChromaAdapter;
use super::chroma_note::chroma_note;
use super::mem_palace_import_budget::MemPalaceImportBudget;
use super::metadata_rows::metadata_rows;
use super::metadata_segment_id::metadata_segment_id;
use super::open_read_only;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;

impl MemPalaceChromaAdapter {
    // MARK: - Store 1: chroma.sqlite3

    /// Read both collections from the ChromaDB file into notes.
    pub(super) fn chroma_notes(
        &self,
        db_path: &Path,
        budget: &mut MemPalaceImportBudget,
    ) -> Result<Vec<NoteIR>, VaultKitError> {
        let db = open_read_only(db_path, budget)?;
        let mut notes = Vec::new();
        for (collection, is_closet) in [
            (self.drawers_collection.as_str(), false),
            (self.closets_collection.as_str(), true),
        ] {
            // A palace may legitimately lack a collection (e.g. closets
            // never built); absence yields zero notes from it, not an error.
            let Some(segment_id) = metadata_segment_id(&db, collection, budget)? else {
                continue;
            };
            for (embedding_id, metadata) in metadata_rows(&db, &segment_id, budget)? {
                notes.push(chroma_note(&embedding_id, metadata, is_closet));
            }
        }
        Ok(notes)
    }
}
