//! `VaultAdapter` for `ExchangeAdapter`: reads and writes a single exchange export file.

use std::path::Path;

use uuid::Uuid;

use super::{ExchangeAdapter, ExchangeExport};
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::vault_adapter::VaultAdapter;

impl VaultAdapter for ExchangeAdapter {
    /// Read an export file into canonical notes.
    ///
    /// For this adapter the "vault" is a single JSON export file, so
    /// `vault_path` is the file's path, not a directory. The corpus
    /// `name` is dropped by this protocol-shaped entry point (the trait
    /// returns notes only); callers that need the name use `decode` and
    /// read `ExchangeExport::name`.
    fn to_ir(&self, vault_path: &Path) -> Result<Vec<NoteIR>, VaultKitError> {
        let data = std::fs::read(vault_path)?;
        Ok(self.decode(&data)?.notes)
    }

    /// Write canonical notes out as the external tool's export document —
    /// the programmatic exit promise.
    ///
    /// As with `to_ir`, the "vault" is a single JSON export file, so
    /// `vault_path` is the destination file's path. Intermediate
    /// directories are created as needed; the adapter writes only that
    /// one file. The trait carries no corpus name, so the document's
    /// `name` is derived from the destination filename without its
    /// extension (e.g. `…/my-estate.json` → `"my-estate"`); callers that
    /// need an explicit name use `encode` with a `ExchangeExport`.
    ///
    /// The export never replaces anything: an entry of any kind already at
    /// `vault_path`, a symbolic link included, is refused with
    /// `VaultKitError::ExportTargetExists`, and that entry is left as it was.
    ///
    /// Output is deterministic (see `encode`), and this is a pure
    /// transform of exactly the notes handed in: tier filtering and audit
    /// receipts happen upstream in `VaultBridge::export` —
    /// the adapter never re-implements tier logic.
    fn from_ir(&self, notes: &[NoteIR], vault_path: &Path) -> Result<(), VaultKitError> {
        let name = vault_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let export = ExchangeExport { name, notes: notes.to_vec() };
        let json = self.encode(&export)?;
        if let Some(parent) = vault_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Symlink guard. Reject the write with `ExportTargetExists` if
        // `vault_path` (the one file the caller names) is a pre-existing
        // symbolic link, so the publish cannot be redirected to wherever the
        // link points. `symlink_metadata` is used instead of `metadata` because
        // the latter follows symlinks and would report the target's metadata,
        // not the link itself.
        if let Ok(meta) = std::fs::symlink_metadata(vault_path) {
            if meta.file_type().is_symlink() {
                return Err(VaultKitError::ExportTargetExists(vault_path.display().to_string()));
            }
        }

        // Staged write: stage to a new file with a random name in the same
        // directory, sync it, then hard-link it to `vault_path`, which fails on
        // any existing entry, so nothing is replaced and a reader never sees a
        // partial document. Where the filesystem has no hard links, the file
        // is instead created exclusively at `vault_path` and written there
        // (a reader can then see it partly written). The
        // random name means no link can be planted at the stage in advance;
        // `stage_and_rename` also creates it exclusively without following a
        // link (owner-only on unix), and checks `vault_path` for a link again
        // right before publishing.
        let file_name = vault_path.file_name().unwrap_or_default().to_string_lossy();
        let staged = vault_path.with_file_name(format!("{}.{:X}.tmp", file_name, Uuid::new_v4()));
        crate::stage_and_rename::stage_and_rename(vault_path, json.as_bytes(), &staged)
    }
}
