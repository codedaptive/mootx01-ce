//! `create_contained_parent`: the symlink layer of `ObsidianAdapter`'s write
//! containment.

use crate::error::VaultKitError;
use std::path::Path;

const OUTSIDE_VAULT: &str = "vault export path resolves outside the vault root after symlink expansion";

/// Check that `file_path`'s parent resolves inside `vault_root`, then create it.
///
/// This is the **symlink layer** (Layer 2) of the two-layer containment check:
/// `contained_vault_path` is purely lexical; this function catches pre-existing
/// symlinks in the vault tree (e.g. `vault/link -> /tmp`) that would pass the
/// lexical check for `link/note.md` but redirect the write outside the vault.
///
/// The check runs before any directory is created: the deepest ancestor of the
/// parent that exists (a symlink counts, dangling or not) must canonicalize to
/// a path under the canonical root. Creating first would let a symlinked
/// ancestor get directories made outside the vault before the refusal. After
/// creating, the parent is canonicalized and checked again, for a symlink
/// swapped in between the check and the create.
pub(crate) fn create_contained_parent(
    vault_root: &Path,
    file_path: &Path,
) -> Result<(), VaultKitError> {
    let canonical_root = vault_root.canonicalize()?;
    let parent = file_path.parent().ok_or_else(|| {
        VaultKitError::AdapterError(format!(
            "vault output path has no parent: '{}'",
            file_path.display()
        ))
    })?;
    let ancestor_inside = deepest_existing_ancestor(parent)
        .and_then(|ancestor| ancestor.canonicalize().ok())
        .is_some_and(|resolved| resolved.starts_with(&canonical_root));
    if !ancestor_inside {
        return Err(VaultKitError::AdapterError(OUTSIDE_VAULT.to_owned()));
    }
    std::fs::create_dir_all(parent)?;
    if !parent.canonicalize()?.starts_with(&canonical_root) {
        return Err(VaultKitError::AdapterError(OUTSIDE_VAULT.to_owned()));
    }
    Ok(())
}

/// The deepest of `path` and its ancestors that exists by `lstat`, so a
/// dangling symlink is found rather than walked past.
fn deepest_existing_ancestor(path: &Path) -> Option<&Path> {
    path.ancestors().find(|ancestor| std::fs::symlink_metadata(ancestor).is_ok())
}
