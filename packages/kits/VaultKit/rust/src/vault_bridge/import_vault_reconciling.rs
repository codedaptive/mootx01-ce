//! `VaultBridge::import_vault_reconciling`: import a reconcile's candidates plus the notes the estate lacks.

use super::import_tail::ImportTail;
use super::missing_paths::missing_paths;
use super::notes_import_params::NotesImportParams;
use super::{ImportReport, VaultBridge};
use crate::error::VaultKitError;
use crate::lock_coordinator::lock_coordinator;
use genius_locus_kit::{handle::EstateHandle, EncodeSpeed};
use std::collections::HashSet;
use std::path::Path;

impl VaultBridge {
    pub fn import_vault_reconciling(
        &mut self,
        vault_path: &Path,
        all_paths: &std::collections::HashSet<String>,
        candidate_paths: &std::collections::HashSet<String>,
        handle: &EstateHandle,
        now: i64,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
        mode: EncodeSpeed,
    ) -> Result<(ImportReport, HashSet<String>), VaultKitError> {
        let coordinator = lock_coordinator(&self.coordinator);
        let drawer_state = self.existing_drawer_state(&coordinator, handle, now)?;
        let missing = missing_paths(all_paths, candidate_paths, &drawer_state);
        let selected: HashSet<String> = candidate_paths.union(&missing).cloned().collect();
        let notes = self.adapter.vault_adapter().to_ir_filtered(vault_path, Some(&selected))?;
        let report = self.import_notes(
            coordinator,
            &notes,
            handle,
            NotesImportParams {
                source: &vault_path.display().to_string(),
                now,
                progress,
                mode,
                precomputed_drawer_state: Some(drawer_state),
                tail: ImportTail::EnqueueOnly,
                window_hook: None,
                between_hook: None,
            },
        )?;
        Ok((report, selected))
    }
}
