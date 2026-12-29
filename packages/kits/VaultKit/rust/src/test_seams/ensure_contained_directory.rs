//! `ensure_contained_directory`: the `.moot` containment check, for the
//! integration tests.

use std::path::Path;

use crate::error::VaultKitError;

/// Refuse `moot` unless it is a directory inside `vault_path`, through the
/// crate's `ensure_contained_directory`.
pub fn ensure_contained_directory(moot: &Path, vault_path: &Path) -> Result<(), VaultKitError> {
    crate::ensure_contained_directory::ensure_contained_directory(moot, vault_path)
}
