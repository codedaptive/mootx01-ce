//! The lstat of a database path, refusing a symlink.

use super::*;

pub(crate) fn lstat_refusing_symlink(
    path: impl AsRef<std::path::Path>,
) -> StorageResult<std::io::Result<std::fs::Metadata>> {
    let path = path.as_ref();
    let lstat = path.symlink_metadata();
    if let Ok(meta) = &lstat {
        if meta.file_type().is_symlink() {
            return Err(StorageError::BackendError {
                underlying: format!(
                    "sqlite open: refusing to open {:?} — path is a symbolic \
                     link. Pre-planted symlinks are a security risk.",
                    path.to_string_lossy()
                ),
            });
        }
    }
    Ok(lstat)
}
