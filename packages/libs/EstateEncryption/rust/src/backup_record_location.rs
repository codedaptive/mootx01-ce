//! The human-readable location of a backup record.

use crate::InstallKeyBackup;

/// Human-readable location of the record for `record_name`, as error messages
/// and the K-7 fix-it text name it.
pub(crate) fn backup_record_location(backup: &InstallKeyBackup, record_name: &str) -> String {
    match backup {
        InstallKeyBackup::Directory(folder) => folder.join(record_name).display().to_string(),
        #[cfg(windows)]
        InstallKeyBackup::Registry { subkey } => {
            format!("HKEY_CURRENT_USER\\{subkey}\\{record_name}")
        }
    }
}
