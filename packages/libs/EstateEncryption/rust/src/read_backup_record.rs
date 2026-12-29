//! Reads the backup record of a key directory.

use crate::{
    check_backup_folder, decode_backup_record, install_key_phrase, read_no_follow, BackupRecord,
    InstallKeyBackup, MigrationResult,
};
#[cfg(windows)]
use crate::windows_ffi;

/// Read the backup record for `directory_path`. The directory form creates
/// nothing: a missing folder is simply no backup. The registry form opens the
/// subkey with `RegCreateKeyExW` (see `windows_ffi::open`), so a read can
/// leave an EMPTY `HKCU` subkey behind where none existed, created owner-only
/// like the write path's; no value is written, and an empty subkey reads as no
/// backup. A read refuses, creating nothing, when the owner-only list cannot
/// be built.
pub(crate) fn read_backup_record(
    backup: &InstallKeyBackup,
    record_name: &str,
    directory_path: &str,
) -> MigrationResult<BackupRecord> {
    match backup {
        InstallKeyBackup::Directory(folder) => {
            if !check_backup_folder(folder)? {
                return Ok(BackupRecord::Absent);
            }
            let record = folder.join(record_name);
            match std::fs::symlink_metadata(&record) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BackupRecord::Absent),
                Err(e) => Ok(BackupRecord::Unusable(install_key_phrase::record_uninspectable(e))),
                Ok(meta) if !meta.file_type().is_file() => Ok(BackupRecord::Unusable(
                    install_key_phrase::RECORD_NOT_REGULAR.to_string(),
                )),
                Ok(_) => match read_no_follow(&record, u64::MAX) {
                    Ok(raw) => Ok(decode_backup_record(&raw, directory_path)),
                    Err(e) => Ok(BackupRecord::Unusable(install_key_phrase::record_unreadable(e))),
                },
            }
        }
        #[cfg(windows)]
        InstallKeyBackup::Registry { subkey } => {
            match windows_ffi::registry_read(subkey, record_name) {
                Ok(None) => Ok(BackupRecord::Absent),
                Ok(Some(raw)) => Ok(decode_backup_record(&raw, directory_path)),
                Err(detail) => Ok(BackupRecord::Unusable(install_key_phrase::record_unreadable(detail))),
            }
        }
    }
}
