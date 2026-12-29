use crate::{
    backup_record_location, install_key_phrase, list_backup_temps, read_backup_record, BackupRecord,
    InstallKeyBackup, MigrationError, MigrationResult,
};
use std::path::PathBuf;

pub(crate) fn check_record_removal(
    backup: &InstallKeyBackup,
    record_name: &str,
    directory_path: &str,
) -> MigrationResult<(BackupRecord, Vec<PathBuf>)> {
    match read_backup_record(backup, record_name, directory_path)? {
        BackupRecord::Unusable(detail) if detail != install_key_phrase::RECORD_FOREIGN => {
            Err(MigrationError::InstallKeyUnavailable {
                path: backup_record_location(backup, record_name),
                detail,
            })
        }
        record => Ok((record, list_backup_temps(backup, record_name)?)),
    }
}
