//! `ResidentImportSnapshotAdapter`: the resident import's screened notes as a
//! vault adapter.

use std::path::Path;

use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::vault_adapter::VaultAdapter;

/// Import-only adapter that serves the resident screen's notes without
/// rereading vault files after the privacy and lineage checks.
pub(super) struct ResidentImportSnapshotAdapter {
    /// The notes approved for this import batch.
    pub(super) notes: Vec<NoteIR>,
}

impl VaultAdapter for ResidentImportSnapshotAdapter {
    /// The screened snapshot, without reading the file system.
    fn to_ir(&self, _vault_path: &Path) -> Result<Vec<NoteIR>, VaultKitError> {
        Ok(self.notes.clone())
    }

    /// Refuse writes: resident exports use `ResidentExportRecorderAdapter`.
    fn from_ir(&self, _notes: &[NoteIR], _vault_path: &Path) -> Result<(), VaultKitError> {
        Err(VaultKitError::AdapterError("Resident import snapshots do not support vault writes".to_owned()))
    }
}
