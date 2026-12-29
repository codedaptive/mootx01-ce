//! `create_contained_parent`: the vault write's parent creation and symlink
//! check, for the integration tests.

use std::path::Path;

use crate::error::VaultKitError;

/// Refuse `file_path`'s parent when it resolves outside `vault_root`, else
/// create it, through the crate's `create_contained_parent`.
pub fn create_contained_parent(vault_root: &Path, file_path: &Path) -> Result<(), VaultKitError> {
    crate::create_contained_parent::create_contained_parent(vault_root, file_path)
}
