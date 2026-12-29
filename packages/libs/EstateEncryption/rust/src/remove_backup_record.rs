//! Deletes a backup record.

use crate::InstallKeyBackup;
#[cfg(windows)]
use crate::windows_ffi;

/// Delete the record at `record_name`. Absent already is success. The caller
/// has confirmed the record is this directory's.
pub(crate) fn remove_backup_record(backup: &InstallKeyBackup, record_name: &str) -> Result<(), String> {
    match backup {
        InstallKeyBackup::Directory(folder) => match std::fs::remove_file(folder.join(record_name)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("remove the key backup: {e}")),
        },
        #[cfg(windows)]
        InstallKeyBackup::Registry { subkey } => windows_ffi::registry_delete(subkey, record_name),
    }
}
