//! Classifies one trash-seam answer.

use std::path::{Path, PathBuf};

/// Classifies one trash-seam answer for the file at `path`, by the rules in
/// `swap_in_encrypted_copy_reporting`. Returns `(trashed, untrashed)`, with
/// exactly one set.
///
/// A seam can answer `Ok` with a path that is not `path` and still leave the file
/// where it was. The usual case is another spelling of the same location, such as
/// one reached through `..`. `Path` equality compares components and does not
/// resolve `..`, so the comparison against `path` cannot see that case. The lstat
/// on `path` does: a file that is still there was not trashed, whatever the seam
/// answered. Only NotFound proves the file moved. Any other lstat failure is also
/// reported untrashed, so an unexpected error never claims a file was trashed.
pub(crate) fn classify_seam_answer(
    path: &Path,
    answer: std::io::Result<PathBuf>,
) -> (Option<PathBuf>, Option<String>) {
    let untrashed = || -> (Option<PathBuf>, Option<String>) {
        (None, Some(path.display().to_string()))
    };
    match answer {
        Err(_) => untrashed(),
        Ok(dest) if dest.as_path() == path => untrashed(),
        Ok(dest) => match std::fs::symlink_metadata(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Some(dest), None),
            _ => untrashed(),
        },
    }
}
