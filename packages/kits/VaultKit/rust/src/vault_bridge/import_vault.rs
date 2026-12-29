//! `VaultBridge::import_vault`: import a Markdown vault into an estate.

use super::{ImportReport, VaultBridge};
use crate::error::VaultKitError;
use genius_locus_kit::{handle::EstateHandle, EncodeSpeed};
use std::path::Path;

impl VaultBridge {
    pub fn import_vault(
        &mut self,
        vault_path: &Path,
        handle: &EstateHandle,
        now: i64,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
        mode: EncodeSpeed,
    ) -> Result<ImportReport, VaultKitError> {
        self.import_vault_in_window(vault_path, handle, now, progress, mode, None, None)
    }
}
