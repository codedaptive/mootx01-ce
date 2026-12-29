//! `read_contained_vault_file`: the contained vault-file read, for the
//! integration tests.

use std::path::Path;

use crate::error::VaultKitError;

/// Read the UTF-8 text of the vault-relative file `relative` under
/// `vault_root`, through the crate's `read_contained_vault_file`.
pub fn read_contained_vault_file(vault_root: &Path, relative: &str) -> Result<String, VaultKitError> {
    crate::read_contained_vault_file::read_contained_vault_file(vault_root, relative)
}
