//! `stage_and_rename` and its private `write_and_rename`; named `staged_write.rs`, not `stage_and_rename.rs`, so the folder module does not repeat its own name (clippy `module_inception`).

use super::stage_options;
use crate::error::VaultKitError;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Write `data` to `stage`, sync it to disk, and publish it at `path` without
/// ever replacing an entry there.
///
/// `stage` is created exclusively and a link at it is never followed: on unix
/// with `O_NOFOLLOW`, mode 0600 (kept by the published file); on Windows with
/// `CREATE_NEW`, which fails on any existing entry, a link included, and
/// `FILE_FLAG_OPEN_REPARSE_POINT`. A creation failure returns
/// `VaultKitError::Io` and removes nothing, because the entry already there is
/// not ours. Right before publishing, a symbolic link at `path` (live or
/// broken) is refused with `VaultKitError::ExportTargetExists`, never followed
/// or removed, and a failure to check `path` (other than no entry there) is
/// `VaultKitError::Io`. Publishing is
/// `publish_exclusive`: a hard link from `stage` to `path`, or, on a
/// filesystem without hard links, an exclusive create of `path`. Any other
/// entry at `path` is `VaultKitError::ExportTargetExists` and stays as it was.
/// Any failure after `stage` exists removes it.
pub(crate) fn stage_and_rename(path: &Path, data: &[u8], stage: &Path) -> Result<(), VaultKitError> {
    let file = stage_options().open(stage)?;
    let result = write_and_rename(file, path, data, stage);
    if result.is_err() {
        // The step already failed; a failed cleanup must not replace that error.
        let _ = std::fs::remove_file(stage);
    }
    result
}

/// Takes the file by value so it is closed before publishing and any cleanup:
/// Windows removes no file that is still open.
///
/// The check of `path` before publishing fails closed, as the Swift port does:
/// a symbolic link there (live or broken) is `VaultKitError::ExportTargetExists`,
/// not followed or removed, and an lstat error other than NotFound is
/// `VaultKitError::Io`. Only no entry, or one that is not a link, goes on to
/// `publish_exclusive`, which refuses the latter.
fn write_and_rename(mut file: File, path: &Path, data: &[u8], stage: &Path) -> Result<(), VaultKitError> {
    file.write_all(data)?;
    file.sync_all()?;
    drop(file);
    // Checked again here, not only by the caller: a link planted at `path`
    // while the stage was written is refused by lstat, without relying on how
    // each platform's hard link or exclusive create treats a link there.
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(VaultKitError::ExportTargetExists(path.display().to_string()));
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    crate::publish_exclusive::publish_exclusive(data, stage, path)
}
