//! `ResidentVaultFiles`: the vault file access of the resident service and its
//! watcher.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::time::SystemTime;

use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::vault_adapter::VaultProgress;
use crate::vault_export_manifest::VaultExportManifest;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;

/// The vault file access the resident service and its watcher use, so the
/// resident logic runs against the real vault or an in-memory one with
/// identical parsing: its notes, their texts and writes, and the vault's
/// export manifest.
pub(crate) trait ResidentVaultFiles: Send + Sync {
    /// The vault root. Names the vault in logs, errors and receipts.
    fn vault_path(&self) -> &Path;

    /// True when the vault root exists and is a directory.
    fn is_directory(&self) -> bool;

    /// Every `.md` file's vault-relative path and modification time, for the
    /// watcher snapshot: hidden files and symbolic links are skipped; a time
    /// that cannot be read is `None`.
    fn markdown_modification_times(&self) -> HashMap<String, Option<SystemTime>>;

    /// The vault's notes, exactly as `ObsidianAdapter::to_ir_filtered` reads
    /// them, except that an in-memory vault still lists `index.md.md` and
    /// `log.md.md`, which it skips: `None` reads every note, `Some` only the
    /// listed vault-relative paths.
    fn notes(&self, including: Option<&HashSet<String>>) -> Result<Vec<NoteIR>, VaultKitError>;

    /// The exact UTF-8 text at a vault-relative path, never following a
    /// link.
    fn text(&self, relative: &str) -> Result<String, VaultKitError>;

    /// Write exactly as `ObsidianAdapter::from_ir_withholding` does: every note
    /// and its folder's `index.md`, leaving the withheld note paths unwritten.
    fn write(
        &self,
        notes: &[NoteIR],
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<(), VaultKitError>;

    /// The vault's export manifest (`VaultExportManifest::RELATIVE_PATH`), or
    /// `None` when there is none; refuses as `VaultExportManifest::read` does.
    fn read_manifest(&self) -> Result<Option<VaultExportManifest>, VaultKitError>;

    /// Apply `stamps` to the vault's export manifest, stamped at
    /// `stamped_at_epoch_seconds`, as `VaultExportManifest::merge` does.
    fn merge_manifest(
        &self,
        stamps: &BTreeMap<String, VaultExportManifestEntry>,
        stamped_at_epoch_seconds: i64,
    ) -> Result<(), VaultKitError>;
}
