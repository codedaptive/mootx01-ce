//! `VaultBridge::import_mem_palace`: import one MemPalace palace into an estate.

use super::import_tail::ImportTail;
use super::notes_import_params::NotesImportParams;
use super::{ImportReport, VaultBridge};
use crate::error::VaultKitError;
use crate::lock_coordinator::lock_coordinator;
use crate::vault_adapter::VaultAdapter;
use genius_locus_kit::{handle::EstateHandle, EncodeSpeed};
use std::path::Path;

impl VaultBridge {
    pub fn import_mem_palace(
        &mut self,
        palace_root: &Path,
        handle: &EstateHandle,
        now: i64,
        adapter: &crate::mem_palace_chroma_adapter::MemPalaceChromaAdapter,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
        mode: EncodeSpeed,
    ) -> Result<ImportReport, VaultKitError> {
        let notes = adapter.to_ir(palace_root)?;
        self.import_notes(
            lock_coordinator(&self.coordinator),
            &notes,
            handle,
            NotesImportParams {
                source: &palace_root.display().to_string(),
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
