//! `contained_vault_path`: the lexical check that keeps a vault-relative path inside the vault.

use crate::error::VaultKitError;
use std::path::{Component, Path, PathBuf};

// MARK: - Vault containment helpers

/// Resolve a vault-relative output path to an absolute `PathBuf` that remains
/// inside `vault_path`. Used for both note writes and index-file generation.
///
/// **Layer 1 — lexical**: embedded backslashes, absolute paths, a drive or UNC
/// prefix component, a leading `~` and the empty string are rejected, then
/// `relative` is split on `/` keeping empty fields. A field that is empty
/// (`a//b`, a trailing `/`), `.` or `..` is rejected, as is a field containing
/// `:` anywhere. On Windows a drive-relative name such as `C:secret.md` parses
/// as a prefix, and pushing or joining it replaces the whole buffer, leaving
/// the vault; `:` also names an NTFS alternate data stream. No filesystem
/// access happens here.
///
/// This function builds the target path but does NOT create directories or
/// write files. `create_contained_parent` performs the symlink-layer check
/// (Layer 2) on the parent directory, then creates it.
pub(crate) fn contained_vault_path(
    vault_path: &Path,
    relative: &str,
) -> Result<PathBuf, VaultKitError> {
    // Backslash is a path separator on Windows but valid in POSIX filenames.
    // Reject it unconditionally so imported Windows metadata cannot sneak a
    // traversal through a POSIX build.
    if relative.contains('\\') {
        return Err(VaultKitError::AdapterError(format!(
            "vault-relative path must use '/' separators only: '{relative}'"
        )));
    }
    if Path::new(relative).is_absolute() {
        return Err(VaultKitError::AdapterError(format!(
            "vault-relative path must be relative, not absolute: '{relative}'"
        )));
    }
    // Before the ':' gate, so on Windows `C:secret.md` is refused here as a
    // drive prefix; on unix `components()` never yields a prefix.
    if Path::new(relative).components().any(|component| matches!(component, Component::Prefix(_))) {
        return Err(VaultKitError::AdapterError(format!(
            "vault-relative path must not carry a drive or UNC prefix: '{relative}'"
        )));
    }
    // A leading '~' (shell home expansion) is refused, checked on the first char (Unicode scalar) so a
    // following combining mark does not hide it; Swift `containedVaultURL` checks the first scalar too.
    if relative.starts_with('~') {
        return Err(VaultKitError::AdapterError(format!(
            "vault-relative path must not start with '~': '{relative}'"
        )));
    }
    if relative.is_empty() {
        return Err(VaultKitError::AdapterError(format!(
            "vault-relative path is empty after normalization: '{relative}'"
        )));
    }
    // Split the string itself rather than use `Path::components()`, which
    // normalizes away repeated `/`, a trailing `/` and interior `.` fields:
    // every field must be a plain name, not empty, `.` or `..`, as in Swift
    // `containedVaultURL`.
    let mut clean = PathBuf::new();
    for field in relative.split('/') {
        if field.is_empty() || field == "." || field == ".." {
            return Err(VaultKitError::AdapterError(format!(
                "vault-relative path contains a forbidden component: '{relative}'"
            )));
        }
        if field.contains(':') {
            return Err(VaultKitError::AdapterError(format!(
                "vault-relative path component must not contain ':': '{relative}'"
            )));
        }
        clean.push(field);
    }
    Ok(vault_path.join(clean))
}
