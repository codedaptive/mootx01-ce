use super::*;

/// Attempt to remove an estate's non-key files, then its install key and backup
/// record, then its empty directory. The lexical `components()` form of
/// `directory` must pass `refuse_unless_estate_directory` before anything is
/// listed; every listing and removal uses that same path. A link there is
/// refused without removing anything or following it. Links among the entries
/// are unlinked, never followed, so their targets are left alone.
///
/// Removal stops at the first failure without undoing earlier removals. A
/// directory refusal or non-key entry-removal failure leaves the key and backup
/// record untouched. PersistenceKit's re-export of EstateEncryption's
/// `remove_install_key` also refuses while anything but `db.key` remains. Once
/// its checks pass, it removes `db.key` before the backup record and staging
/// files: a backup-unlink failure can therefore leave the key already gone. The
/// final empty-directory removal can fail after both the key and backup record
/// have gone.
pub(super) fn remove_estate_files_then_key(directory: &Path, backup: &InstallKeyBackup) -> Result<(), String> {
    let directory: PathBuf = directory.components().collect();
    // `read_dir` follows a link. Without this check a link at the directory
    // would empty the folder it points at, and only then would the final
    // `remove_dir` fail on the link.
    refuse_unless_estate_directory(&directory)?;
    let entries = std::fs::read_dir(&directory)
        .map_err(|e| format!("could not list '{}': {e}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("could not list '{}': {e}", directory.display()))?;
        if entry.file_name().to_str() == Some(INSTALL_KEY_FILE) {
            continue;
        }
        let path = entry.path();
        // `symlink_metadata` does not follow a link, so a link is never
        // mistaken for the directory it points at.
        let file_type = std::fs::symlink_metadata(&path)
            .map_err(|e| format!("could not inspect '{}': {e}", path.display()))?;
        #[cfg(test)]
        create_cleanup_hooks::before_remove_estate_entry(&path)
            .map_err(|e| format!("could not remove '{}': {e}", path.display()))?;
        let removed = if file_type.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        removed.map_err(|e| format!("could not remove '{}': {e}", path.display()))?;
    }
    #[cfg(test)]
    create_cleanup_hooks::before_remove_install_key(&directory);
    remove_install_key(&directory, backup).map_err(|e| {
        format!("the estate's files are removed, but its key could not be removed: {e}")
    })?;
    std::fs::remove_dir(&directory)
        .map_err(|e| format!("could not remove the empty directory '{}': {e}", directory.display()))
}
