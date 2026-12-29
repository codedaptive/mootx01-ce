//! `write_contained_file`: write a file whose parent is already contained, refusing a planted symlink.

use crate::error::VaultKitError;
use std::path::Path;

/// Write `bytes` to `file_path`, whose parent `create_contained_parent` has
/// already created and checked.
///
/// The file path itself is checked for a pre-existing symlink so an attacker
/// cannot redirect an otherwise-safe write by planting a symlink at the exact
/// output path.
pub(crate) fn write_contained_file(file_path: &Path, bytes: &[u8]) -> Result<(), VaultKitError> {
    if std::fs::symlink_metadata(file_path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
    {
        return Err(VaultKitError::AdapterError(format!(
            "vault output path is a pre-existing symlink: '{}'",
            file_path.display()
        )));
    }
    std::fs::write(file_path, bytes)?;
    Ok(())
}
