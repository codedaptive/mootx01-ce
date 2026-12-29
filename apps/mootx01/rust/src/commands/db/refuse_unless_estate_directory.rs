use super::*;

/// Refuse an estate directory that is not a real directory: a symbolic link,
/// any other non-directory, or a path that cannot be inspected. The lstat runs
/// on the lexical path, `directory` with any trailing separator dropped,
/// because `symlink_metadata` on `link/` follows the link; every message names
/// that lexical path. A refusal touches nothing.
pub(super) fn refuse_unless_estate_directory(directory: &Path) -> Result<(), String> {
    let lexical: PathBuf = directory.components().collect();
    let metadata = std::fs::symlink_metadata(&lexical).map_err(|e| {
        format!("could not inspect '{}': {e}; nothing was removed", lexical.display())
    })?;
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "'{}' is a symbolic link, not an estate directory; nothing was removed and the link is left in place",
            lexical.display()
        ));
    }
    if !metadata.is_dir() {
        return Err(format!("'{}' is not a directory; nothing was removed", lexical.display()));
    }
    Ok(())
}
