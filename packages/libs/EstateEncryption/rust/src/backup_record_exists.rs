//! Whether any backup record exists at a record name.

use crate::{backup_record_location, check_backup_folder, InstallKeyBackup, MigrationError, MigrationResult};
#[cfg(windows)]
use crate::windows_ffi;

/// Whether ANY record exists at `record_name`, this directory's or another's.
/// `create_install_key` refuses on either: it never overwrites a record.
pub(crate) fn backup_record_exists(backup: &InstallKeyBackup, record_name: &str) -> MigrationResult<bool> {
    let location = backup_record_location(backup, record_name);
    match backup {
        InstallKeyBackup::Directory(folder) => {
            if !check_backup_folder(folder)? {
                return Ok(false);
            }
            match std::fs::symlink_metadata(folder.join(record_name)) {
                Ok(_) => Ok(true),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
                Err(e) => Err(MigrationError::InstallKeyUnavailable {
                    path: location,
                    detail: format!("inspect: {e}"),
                }),
            }
        }
        #[cfg(windows)]
        InstallKeyBackup::Registry { subkey } => {
            windows_ffi::registry_read(subkey, record_name)
                .map(|raw| raw.is_some())
                .map_err(|detail| MigrationError::InstallKeyUnavailable { path: location, detail })
        }
    }
}
