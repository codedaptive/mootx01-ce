//! Checks the backup folder with the production access check.

use crate::{backup_folder_access, check_backup_folder_with, MigrationResult};
use std::path::Path;

/// Check the backup folder (K-5). `Ok(false)` means the folder does not
/// exist. A folder that is a link or not a directory, or that other users can
/// reach (on unix any group/other bit, refused naming the `chmod 700` that
/// fixes it; on Windows an access list that names anyone but the process's
/// user or inherits from its parent), is a loud `InstallKeyUnavailable`: the
/// folder holds copies of keys. See `check_backup_folder_with` and
/// `backup_folder_access`.
pub(crate) fn check_backup_folder(folder: &Path) -> MigrationResult<bool> {
    check_backup_folder_with(folder, backup_folder_access)
}
