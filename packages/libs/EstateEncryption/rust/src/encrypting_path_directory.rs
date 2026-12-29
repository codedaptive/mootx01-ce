//! The directory guard `migrate` runs before anything is removed.

use crate::sibling;
use std::path::{Path, PathBuf};

/// The directory guard `migrate` runs before anything is removed. Returns the
/// first of `<estate>.encrypting`, `<estate>.encrypting-journal`,
/// `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` and
/// `<estate>.pre-encryption-shm` that is a directory, checking in that order.
/// The last three are the names the swap sets the original and its `-wal` and
/// `-shm` siblings aside to; they are checked whether or not the estate has that
/// sibling. The check is lstat (`symlink_metadata`), never stat: a symlink is not
/// followed, so a symlink, even one that points at a directory, is not refused
/// here. The removal unlinks a link at `<estate>.encrypting`, and the swap unlinks
/// one at a swap name when it reaches that name. An entry that cannot be inspected
/// is not refused either; the removal, export and swap that follow report whatever
/// they then hit.
pub(crate) fn encrypting_path_directory(estate_path: &Path) -> Option<PathBuf> {
    [
        ".encrypting",
        ".encrypting-journal",
        ".pre-encryption",
        ".pre-encryption-wal",
        ".pre-encryption-shm",
    ]
    .into_iter()
    .map(|suffix| sibling(estate_path, suffix))
    .find(|candidate| {
        std::fs::symlink_metadata(candidate)
            .map(|meta| meta.is_dir())
            .unwrap_or(false)
    })
}
