use std::path::Path;

/// Whether `path` is a regular file of length zero with one hard link (the link
/// count on unix only), from its `lstat` record.
pub(super) fn is_empty_regular(path: &Path) -> bool {
    match path.symlink_metadata() {
        Ok(meta) => {
            #[cfg(unix)]
            let one_link = {
                use std::os::unix::fs::MetadataExt as _;
                meta.nlink() == 1
            };
            #[cfg(not(unix))]
            let one_link = true;
            meta.file_type().is_file() && meta.len() == 0 && one_link
        }
        Err(_) => false,
    }
}

/// Whether the `-wal` beside `file` is absent or an empty regular file with
/// one link, from `lstat` records.
pub(super) fn wal_holds_nothing(file: &Path) -> bool {
    let wal = std::path::PathBuf::from(format!("{}-wal", file.display()));
    match wal.symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        _ => is_empty_regular(&wal),
    }
}
