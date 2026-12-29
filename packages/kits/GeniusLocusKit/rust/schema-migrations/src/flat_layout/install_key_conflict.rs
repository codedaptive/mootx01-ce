use std::fs;
use std::path::Path;

use genius_locus_kit::estate_catalog::EstateRecord;
use persistence_kit::{install_key_path, install_key_path_occupied};

use super::FlatLayoutMigrationError;

/// The length of a well-formed install key: EstateEncryption's
/// `INSTALL_KEY_BYTE_COUNT`, which PersistenceKit does not re-export. A key of
/// any other length cannot be used, so it counts as unreadable here, as the
/// Swift probe throws `malformedKey` for it.
const INSTALL_KEY_BYTE_COUNT: usize = 32;

/// Whether the key held in the directory of `into` belongs to an estate other
/// than the flat one in `configuration_directory`. Reads only.
///
/// Nothing at the destination key path is no conflict. A key there that cannot
/// be read, or is not `INSTALL_KEY_BYTE_COUNT` bytes, is always a conflict,
/// with or without a flat key: it cannot be shown to be this estate's. With a
/// flat key, different bytes are a conflict and equal bytes are not. With no
/// flat key, a readable key is a conflict only when a database sits beside it
/// and so owns it; without one it is an interrupted run's leftover. A flat key
/// that cannot be read is `Io`.
pub(crate) fn install_key_conflict(
    configuration_directory: &Path,
    into: &EstateRecord,
) -> Result<bool, FlatLayoutMigrationError> {
    if !install_key_path_occupied(&into.directory) {
        return Ok(false);
    }
    let held = match fs::read(install_key_path(&into.directory)) {
        Ok(held) if held.len() == INSTALL_KEY_BYTE_COUNT => held,
        _ => return Ok(true),
    };
    let source = install_key_path(configuration_directory);
    if !source.is_file() {
        return Ok(into.database_path().exists());
    }
    let flat = fs::read(&source).map_err(|error| FlatLayoutMigrationError::io(&source, error))?;
    Ok(held != flat)
}

#[cfg(test)]
#[path = "install_key_conflict_tests.rs"]
mod tests;
