use super::import_tail::ImportTail;
use super::notes_import_params::NotesImportParams;
use super::{ImportReport, VaultBridge};
use crate::error::VaultKitError;
use crate::lock_coordinator::lock_coordinator;
use genius_locus_kit::{handle::EstateHandle, EncodeSpeed};
use std::path::Path;

impl VaultBridge {
    pub(crate) fn import_vault_in_window(
        &mut self,
        vault_path: &Path,
        handle: &EstateHandle,
        now: i64,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
        mode: EncodeSpeed,
        mut window_hook: Option<&mut dyn FnMut()>,
        mut between_hook: Option<&mut dyn FnMut()>,
    ) -> Result<ImportReport, VaultKitError> {
        let notes = self.adapter.vault_adapter().to_ir(vault_path)?;
        let window_hook: Option<&mut dyn FnMut()> = match window_hook.as_mut() {
            Some(hook) => Some(&mut **hook),
            None => None,
        };
        let between_hook: Option<&mut dyn FnMut()> = match between_hook.as_mut() {
            Some(hook) => Some(&mut **hook),
            None => None,
        };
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
                window_hook,
                between_hook,
            },
        )
    }
}
