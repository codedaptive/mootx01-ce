//! `export_withholding_observing`: `VaultBridge`'s withholding export that
//! hands its projection to the caller before the adapter writes and withholds
//! the paths the caller returns.

use std::collections::HashSet;
use std::path::Path;

use genius_locus_kit::handle::EstateHandle;

use crate::drawer_mapping::ExportProjection;
use crate::error::VaultKitError;
use crate::vault_adapter::VaultProgress;
use crate::vault_bridge::{ExportReport, VaultBridge};
use crate::vault_export_scope::VaultExportScope;

#[allow(clippy::too_many_arguments)]
pub fn export_withholding_observing(
    bridge: &VaultBridge,
    handle: &EstateHandle,
    vault_path: &Path,
    now: i64,
    scope: VaultExportScope,
    progress: Option<&VaultProgress<'_>>,
    withholding: &HashSet<String>,
    on_projection: &dyn Fn(&ExportProjection) -> HashSet<String>,
) -> Result<ExportReport, VaultKitError> {
    bridge.export_withholding_observing(handle, vault_path, now, scope, progress, withholding, on_projection)
}
