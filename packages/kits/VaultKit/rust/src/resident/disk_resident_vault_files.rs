//! `DiskResidentVaultFiles`: the resident vault files on disk.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::resident_vault_files::ResidentVaultFiles;
use super::vault_snapshot::vault_snapshot;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::obsidian_adapter::ObsidianAdapter;
use crate::read_contained_vault_file::read_contained_vault_file;
use crate::vault_adapter::{VaultAdapter, VaultProgress};
use crate::vault_export_manifest::VaultExportManifest;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;
use crate::withholding_vault_adapter::WithholdingVaultAdapter;

/// The resident vault files on disk: notes go through `ObsidianAdapter` and
/// the file system under `vault_path`, the export manifest through
/// `VaultExportManifest::read` and `merge`.
pub(crate) struct DiskResidentVaultFiles {
    pub(crate) vault_path: PathBuf,
}

impl ResidentVaultFiles for DiskResidentVaultFiles {
    fn vault_path(&self) -> &Path {
        &self.vault_path
    }

    fn is_directory(&self) -> bool {
        std::fs::metadata(&self.vault_path).is_ok_and(|metadata| metadata.is_dir())
    }

    fn markdown_modification_times(&self) -> HashMap<String, Option<SystemTime>> {
        vault_snapshot(&self.vault_path)
    }

    fn notes(&self, including: Option<&HashSet<String>>) -> Result<Vec<NoteIR>, VaultKitError> {
        ObsidianAdapter::new().to_ir_filtered(&self.vault_path, including)
    }

    fn text(&self, relative: &str) -> Result<String, VaultKitError> {
        read_contained_vault_file(&self.vault_path, relative)
    }

    fn write(
        &self,
        notes: &[NoteIR],
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<(), VaultKitError> {
        ObsidianAdapter::new().from_ir_withholding(notes, &self.vault_path, progress, withholding)
    }

    fn read_manifest(&self) -> Result<Option<VaultExportManifest>, VaultKitError> {
        VaultExportManifest::read(&self.vault_path)
    }

    fn merge_manifest(
        &self,
        stamps: &BTreeMap<String, VaultExportManifestEntry>,
        stamped_at_epoch_seconds: i64,
    ) -> Result<(), VaultKitError> {
        VaultExportManifest::merge(stamps, stamped_at_epoch_seconds, &self.vault_path).map(drop)
    }
}
