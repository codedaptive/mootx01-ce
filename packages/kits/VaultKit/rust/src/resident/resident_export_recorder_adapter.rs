//! `ResidentExportRecorderAdapter`: the resident export's vault adapter, which
//! records the text it renders for each note.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use super::resident_export_record::ResidentExportRecord;
use super::resident_exported_note::ResidentExportedNote;
use super::resident_manifest_stamps::ResidentManifestStamps;
use super::resident_vault_files::ResidentVaultFiles;
use crate::canonical_batch::canonical_batch;
use crate::error::VaultKitError;
use crate::key_by_name::key_by_name;
use crate::note_ir::NoteIR;
use crate::obsidian_adapter::{render, ObsidianAdapter};
use crate::vault_adapter::{VaultAdapter, VaultProgress};
use crate::withholding_vault_adapter::WithholdingVaultAdapter;

/// Export adapter that records the text it renders for each note, then writes
/// through the service's vault files, so a resident baseline holds the bytes
/// the export wrote rather than a later read of the file.
pub(super) struct ResidentExportRecorderAdapter {
    /// Where the rendered notes are recorded for the service.
    pub(super) record: Arc<ResidentExportRecord>,
    /// The service's vault files, which write the vault and its manifest.
    pub(super) files: Arc<dyn ResidentVaultFiles>,
}

impl VaultAdapter for ResidentExportRecorderAdapter {
    /// Refuse reads: resident imports use `ResidentImportSnapshotAdapter`.
    fn to_ir(&self, _vault_path: &Path) -> Result<Vec<NoteIR>, VaultKitError> {
        Err(VaultKitError::AdapterError("Resident export recorders do not support vault reads".to_owned()))
    }

    /// Write every note, withholding none.
    fn from_ir(&self, notes: &[NoteIR], vault_path: &Path) -> Result<(), VaultKitError> {
        self.from_ir_withholding(notes, vault_path, None, &HashSet::new())
    }

    /// Write every note, withholding none.
    fn from_ir_with_progress(
        &self,
        notes: &[NoteIR],
        vault_path: &Path,
        progress: Option<&VaultProgress<'_>>,
    ) -> Result<(), VaultKitError> {
        self.from_ir_withholding(notes, vault_path, progress, &HashSet::new())
    }
}

impl WithholdingVaultAdapter for ResidentExportRecorderAdapter {
    /// Render and record only non-withheld notes that carry a lineage,
    /// pre-clear their manifest row ids at the record's instant (one
    /// `canonical_batch` in render order: equivalent paths are one entry, under
    /// the first path, holding the last text), then write
    /// through the service's vault files with the withheld paths. The full-set
    /// name map keeps links identical to an export without holds, and a withheld
    /// note never establishes a baseline. The links render as the default
    /// `ObsidianAdapter` renders them, as `VaultBridge` uses it.
    fn from_ir_withholding(
        &self,
        notes: &[NoteIR],
        _vault_path: &Path,
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<(), VaultKitError> {
        let keys = key_by_name(notes);
        let pure_obsidian_links = ObsidianAdapter::new().pure_obsidian_links;
        let rendered: Vec<ResidentExportedNote> = notes
            .iter()
            .filter_map(|note| {
                let vault_path = format!("{}.md", note.stable_source_key);
                let lineage_id = note.moot_id.filter(|_| !withholding.contains(&vault_path))?;
                Some(ResidentExportedNote {
                    lineage_id,
                    text: render(note, pure_obsidian_links, &keys),
                    estate_content: note.flattened_body(),
                    vault_path,
                })
            })
            .collect();
        let texts = canonical_batch(rendered.iter().map(|note| (note.vault_path.clone(), note.text.clone())));
        self.record.rendered(rendered);
        ResidentManifestStamps::preclear(&texts, self.files.as_ref(), self.record.stamped_at());
        self.files.write(notes, progress, withholding)?;
        self.record.mark_written();
        Ok(())
    }

    fn as_vault_adapter(&self) -> &dyn VaultAdapter {
        self
    }
}
