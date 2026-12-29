//! `VaultBridge::import_vault_filtered`: import a filtered subset of a vault.

use super::import_tail::ImportTail;
use super::notes_import_params::NotesImportParams;
use super::{ImportReport, VaultBridge};
use crate::error::VaultKitError;
use crate::lock_coordinator::lock_coordinator;
use genius_locus_kit::{handle::EstateHandle, EncodeSpeed};
use std::path::Path;

impl VaultBridge {
    pub fn import_vault_filtered(
        &mut self,
        vault_path: &Path,
        candidate_paths: &std::collections::HashSet<String>,
        handle: &EstateHandle,
        now: i64,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
        mode: EncodeSpeed,
    ) -> Result<ImportReport, VaultKitError> {
        let notes = self.adapter.vault_adapter().to_ir_filtered(vault_path, Some(candidate_paths))?;
        self.import_notes(
            lock_coordinator(&self.coordinator),
            &notes,
            handle,
            NotesImportParams {
                source: &vault_path.display().to_string(),
                now,
                progress,
                mode,
                precomputed_drawer_state: None,
                tail: ImportTail::InReply,
                window_hook: None,
                between_hook: None,
            },
        )
    }
}
