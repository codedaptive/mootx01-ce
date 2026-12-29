//! Creating the key backup folder (K-5), with the folder's create injected so
//! the tests can fail it on any host.

use crate::{check_backup_folder, MigrationError, MigrationResult};
use std::io;
use std::path::Path;

pub fn ensure_backup_folder_with<'p>(
    folder: &'p Path,
    create_dir: impl FnOnce(&'p Path) -> io::Result<()>,
) -> MigrationResult<()> {
    if check_backup_folder(folder)? {
        return Ok(());
    }
    let unavailable = |step: &str, e: io::Error| MigrationError::InstallKeyUnavailable {
        path: folder.display().to_string(),
        detail: format!("{step} the key backup folder: {e}"),
    };
    if let Some(parent) = folder.parent() {
        std::fs::create_dir_all(parent).map_err(|e| unavailable("create the parent of", e))?;
    }
    match create_dir(folder) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            return if check_backup_folder(folder)? {
                Ok(())
            } else {
                Err(unavailable("create", e))
            };
        }
        Err(e) => return Err(unavailable("create", e)),
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))
            .map_err(|e| unavailable("chmod 700", e))?;
    }
    Ok(())
}
