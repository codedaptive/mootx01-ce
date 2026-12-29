//! `read_contained_vault_file_after_open`: the contained vault-file read with a
//! hook after the file's open, for the integration tests.

use std::path::Path;

use crate::error::VaultKitError;

/// Read the UTF-8 text of the vault-relative file `relative` under
/// `vault_root`, calling `after_open` once the file is open, through the
/// crate's `read_contained_vault_file_after_open`.
pub fn read_contained_vault_file_after_open(
    vault_root: &Path,
    relative: &str,
    after_open: &mut dyn FnMut(&Path),
) -> Result<String, VaultKitError> {
    crate::read_contained_vault_file_after_open::read_contained_vault_file_after_open(vault_root, relative, after_open)
}
