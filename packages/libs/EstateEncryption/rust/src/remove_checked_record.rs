use crate::{
    backup_record_location, remove_backup_record, unlink_backup_temps, BackupRecord,
    InstallKeyBackup, MigrationError, MigrationResult,
};
use std::path::PathBuf;

pub(crate) fn remove_checked_record(
    backup: &InstallKeyBackup,
    record_name: &str,
    record: &BackupRecord,
    temps: Vec<PathBuf>,
) -> MigrationResult<()> {
    let unavailable = |detail| MigrationError::InstallKeyUnavailable {
        path: backup_record_location(backup, record_name),
        detail,
    };
    if matches!(record, BackupRecord::Present(_)) {
        remove_backup_record(backup, record_name).map_err(unavailable)?;
    }
    unlink_backup_temps(temps).map_err(unavailable)
}
