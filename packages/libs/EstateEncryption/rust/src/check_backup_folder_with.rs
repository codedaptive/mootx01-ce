//! The backup folder's check (K-5), with the platform's access check injected
//! so the tests can refuse or pass it on any host.

use crate::{MigrationError, MigrationResult};
use std::fs::Metadata;
use std::path::Path;

/// The body of `check_backup_folder`. `Ok(false)` means the folder does not
/// exist, and `access` is not called. An entry that cannot be inspected, or
/// that is a link or not a directory, is a loud `InstallKeyUnavailable`. For a
/// directory, `access(folder, &metadata)` decides (production:
/// `backup_folder_access`): its `Err(detail)` is `InstallKeyUnavailable` at the
/// folder with that detail, since the folder holds copies of keys.
///
/// Public at the crate root only under the test-only `test-seams` feature, for tests.
pub fn check_backup_folder_with(
    folder: &Path,
    access: impl FnOnce(&Path, &Metadata) -> Result<(), String>,
) -> MigrationResult<bool> {
    let unavailable = |detail: String| MigrationError::InstallKeyUnavailable {
        path: folder.display().to_string(),
        detail,
    };
    let meta = match std::fs::symlink_metadata(folder) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(unavailable(format!("cannot inspect the key backup folder: {e}"))),
    };
    if !meta.file_type().is_dir() {
        // `chmod 700` names the folder the user must end up with once the entry
        // is moved aside.
        return Err(unavailable(format!(
            "the key backup location is not a directory (links are not followed); move it \
             aside, or replace it with a folder only you can reach (`chmod 700 {}`), and \
             start again",
            folder.display()
        )));
    }
    access(folder, &meta).map_err(unavailable)?;
    Ok(true)
}

/// The production access check on an existing backup folder. On unix any
/// group or other bit in its mode refuses, naming the `chmod 700` that fixes
/// it. On Windows its access list must name only the process's user, with
/// inheritance off (`owner_only_file::dir_is_owner_only`), the list
/// `ensure_backup_folder` gives a folder it creates. Other targets have no
/// access check.
pub(crate) fn backup_folder_access(folder: &Path, meta: &Metadata) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = meta.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            return Err(format!(
                "the key backup folder has mode {mode:03o} and other users can reach it; \
                 run `chmod 700 {}` and start again",
                folder.display()
            ));
        }
        Ok(())
    }
    #[cfg(windows)]
    {
        let _ = meta;
        match crate::owner_only_file::dir_is_owner_only(folder) {
            Ok(true) => Ok(()),
            Ok(false) => Err("the key backup folder's access list lets other users reach it; give it a \
                              list that names only you, with inheritance off, and start again"
                .to_string()),
            Err(e) => Err(format!("cannot inspect the key backup folder's access list: {e}")),
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (folder, meta);
        Ok(())
    }
}
