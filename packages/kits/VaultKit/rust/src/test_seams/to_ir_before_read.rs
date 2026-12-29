//! `to_ir_before_read`: `ObsidianAdapter`'s import walk with a hook before each
//! note's read, for the integration tests.

use std::collections::HashSet;
use std::path::Path;

use crate::error::VaultKitError;
use crate::note_ir::NoteIR;

/// Read the notes under `vault_root` (only those in `including`, when given),
/// calling `before_read` with each note's full path just before it is read,
/// through the crate's `collect_md_files`; sorted by `stable_source_key` as
/// `ObsidianAdapter::to_ir_filtered` returns them.
pub fn to_ir_before_read(
    vault_root: &Path,
    including: Option<&HashSet<String>>,
    before_read: &mut dyn FnMut(&Path),
) -> Result<Vec<NoteIR>, VaultKitError> {
    let mut notes: Vec<NoteIR> = Vec::new();
    crate::collect_md_files::collect_md_files(vault_root, vault_root, &mut notes, including, before_read)?;
    notes.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));
    Ok(notes)
}
