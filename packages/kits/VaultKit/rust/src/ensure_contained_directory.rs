//! `ensure_contained_directory`: the export manifest's `.moot` containment
//! check. Messages match Swift's `VaultExportManifest+Disk`, except `Cannot
//! resolve the vault path`, which only Rust can raise.

use crate::error::VaultKitError;
use crate::io_error::io_error;
use std::path::Path;

/// Refuse `moot` unless it is a directory (after following links) whose
/// resolved path is the resolved vault root or lies under it.
pub(crate) fn ensure_contained_directory(moot: &Path, vault_path: &Path) -> Result<(), VaultKitError> {
    if !std::fs::metadata(moot).map(|metadata| metadata.is_dir()).unwrap_or(false) {
        return Err(VaultKitError::AdapterError(".moot is not a directory inside the vault".to_owned()));
    }
    // Swift's `resolvingSymlinksInPath` cannot fail; `canonicalize` can, if the
    // tree changes between the check above and here.
    let resolve = |path: &Path| path.canonicalize().map_err(|error| io_error("Cannot resolve the vault path", &error));
    if !resolve(moot)?.starts_with(resolve(vault_path)?) {
        return Err(VaultKitError::AdapterError(
            "vault export path resolves outside the vault root after symlink expansion".to_owned(),
        ));
    }
    Ok(())
}
