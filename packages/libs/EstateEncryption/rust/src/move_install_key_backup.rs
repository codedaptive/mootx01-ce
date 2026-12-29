use crate::{
    backup_record_location, check_record_removal, fnv1a64_hex, read_backup_record,
    remove_checked_record, standardized_directory, write_backup_record, BackupRecord,
    InstallKeyBackup, MigrationError, MigrationResult,
};
use std::path::Path;

pub fn move_install_key_backup(
    from: &Path,
    to: &Path,
    backup: &InstallKeyBackup,
) -> MigrationResult<()> {
    let from_path = standardized_directory(from)?;
    let to_path = standardized_directory(to)?;
    if from_path == to_path {
        return Ok(());
    }
    let from_name = fnv1a64_hex(from_path.as_bytes());
    let to_name = fnv1a64_hex(to_path.as_bytes());
    let (from_record, from_temps) = check_record_removal(backup, &from_name, &from_path)?;
    let key = match &from_record {
        BackupRecord::Absent => {
            return remove_checked_record(backup, &from_name, &from_record, from_temps)
        }
        BackupRecord::Unusable(detail) => {
            return Err(MigrationError::InstallKeyUnavailable {
                path: backup_record_location(backup, &from_name),
                detail: detail.clone(),
            })
        }
        BackupRecord::Present(key) => key,
    };
    match read_backup_record(backup, &to_name, &to_path)? {
        BackupRecord::Absent => write_backup_record(backup, &to_name, &to_path, key)?,
        BackupRecord::Present(existing) if existing == *key => {}
        BackupRecord::Present(_) => {
            return Err(MigrationError::InstallKeyExists {
                path: backup_record_location(backup, &to_name),
            })
        }
        BackupRecord::Unusable(detail) => {
            return Err(MigrationError::InstallKeyUnavailable {
                path: backup_record_location(backup, &to_name),
                detail,
            })
        }
    }
    remove_checked_record(backup, &from_name, &from_record, from_temps)
}
