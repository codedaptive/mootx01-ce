use std::fs;
use std::path::Path;

use persistence_kit::{install_key_path, install_key_path_occupied};

use super::FlatLayoutMigrationError;

/// Moves the install key in `from` to `to`. Does nothing when `from` holds no
/// key file, or when something is already at the key path in `to`: `run` has
/// already refused a different key there, so it is this estate's key and both
/// copies stay.
pub(crate) fn relocate_install_key(from: &Path, to: &Path) -> Result<(), FlatLayoutMigrationError> {
    let source = install_key_path(from);
    if !source.is_file() || install_key_path_occupied(to) {
        return Ok(());
    }
    fs::rename(&source, install_key_path(to)).map_err(|error| FlatLayoutMigrationError::io(&source, error))
}
