//! `VaultBridge::export`: project an estate to a Markdown vault.

use super::{ExportReport, VaultBridge};
use crate::error::VaultKitError;
use crate::vault_export_scope::VaultExportScope;
use genius_locus_kit::handle::EstateHandle;
use std::collections::HashSet;
use std::path::Path;

impl VaultBridge {
    pub fn export(
        &self,
        handle: &EstateHandle,
        vault_path: &Path,
        now: i64,
        scope: VaultExportScope,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
    ) -> Result<ExportReport, VaultKitError> {
        self.export_withholding(handle, vault_path, now, scope, progress, &HashSet::new())
    }
}
