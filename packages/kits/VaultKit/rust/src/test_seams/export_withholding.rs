//! `export_withholding`: `VaultBridge`'s export that leaves held paths
//! unwritten and unreceipted.

use std::collections::HashSet;
use std::path::Path;

use genius_locus_kit::handle::EstateHandle;

use crate::error::VaultKitError;
use crate::vault_adapter::VaultProgress;
use crate::vault_bridge::{ExportReport, VaultBridge};
use crate::vault_export_scope::VaultExportScope;

pub fn export_withholding(
    bridge: &VaultBridge,
    handle: &EstateHandle,
    vault_path: &Path,
    now: i64,
    scope: VaultExportScope,
    progress: Option<&VaultProgress<'_>>,
    withholding: &HashSet<String>,
) -> Result<ExportReport, VaultKitError> {
    bridge.export_withholding(handle, vault_path, now, scope, progress, withholding)
}
