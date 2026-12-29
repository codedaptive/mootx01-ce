//! Resolves a path to an absolute spelling with links removed.

use std::path::{Path, PathBuf};

/// Resolve `path` to an absolute spelling with every symlink and `.`/`..`
/// segment removed. A path that does not itself resolve (an absent file, or a
/// dangling symlink) resolves through its parent: the parent is canonicalized
/// and the file name appended. `None` when the parent does not resolve either.
pub(crate) fn resolved_path(path: &Path) -> Option<PathBuf> {
    if let Ok(full) = std::fs::canonicalize(path) {
        return Some(full);
    }
    let name = path.file_name()?;
    let parent = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    Some(std::fs::canonicalize(parent).ok()?.join(name))
}
