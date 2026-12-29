//! `replace_export_manifest`: the export manifest's atomic replace, for the
//! integration tests (built on unix only).

use std::path::Path;

use crate::error::VaultKitError;

/// Write `data` through a temporary file in `directory` renamed over `path`,
/// through the crate's `export_manifest_disk_replace::replace`.
pub fn replace_export_manifest(path: &Path, data: &[u8], directory: &Path) -> Result<(), VaultKitError> {
    crate::export_manifest_disk_replace::replace(path, data, directory)
}
