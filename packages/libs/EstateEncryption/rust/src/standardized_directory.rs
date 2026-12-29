//! The key directory's path as the backup record names and matches it.

use crate::{install_key_path, MigrationError, MigrationResult};
use std::path::{Path, PathBuf};

/// The key directory's path as the backup record names and matches it:
/// absolute (relative paths are joined to the current directory), with `.`
/// and `..` components removed lexically and no trailing separator. It is
/// deliberately NOT resolved through symbolic links, so the same directory
/// reached through two link paths gets two records: resolving would make the
/// record name depend on filesystem state the user did not name. The fold is
/// over path components only and never touches the filesystem, so the result
/// is the same whether or not the directory exists.
///
/// A path that is not valid UTF-8 is refused: the record stores the path as
/// UTF-8 and the record name is hashed from those same bytes.
pub(crate) fn standardized_directory(directory: &Path) -> MigrationResult<String> {
    use std::path::Component;
    let absolute = if directory.is_absolute() {
        directory.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| MigrationError::InstallKeyUnavailable {
                path: install_key_path(directory).display().to_string(),
                detail: format!("cannot resolve the relative key directory: {e}"),
            })?
            .join(directory)
    };
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            // Lexical: `..` drops the previous component, never consults the
            // filesystem. `pop` at the root leaves the root in place.
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out.to_str()
        .map(str::to_string)
        .ok_or_else(|| MigrationError::InstallKeyUnavailable {
            path: install_key_path(directory).display().to_string(),
            detail: "the key directory path is not valid UTF-8".to_string(),
        })
}
