//! `key_by_name`: the note-name to stable-source-key map that export link
//! resolution reads.

use crate::note_ir::NoteIR;
use crate::obsidian_adapter::last_path_component;
use std::collections::HashMap;

/// Map each note name (the last path component of its `stable_source_key`, the
/// note's filename) to the `stable_source_key` of the first note with that
/// name in the supplied order.
pub(crate) fn key_by_name(notes: &[NoteIR]) -> HashMap<String, String> {
    let mut keys = HashMap::new();
    for note in notes {
        keys.entry(last_path_component(&note.stable_source_key))
            .or_insert_with(|| note.stable_source_key.clone());
    }
    keys
}
