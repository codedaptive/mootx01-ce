use crate::{
    backup_record_location, install_key_phrase, is_backup_temp_name, InstallKeyBackup,
    MigrationError, MigrationResult,
};
use std::path::PathBuf;

pub(crate) fn list_backup_temps(
    backup: &InstallKeyBackup,
    record_name: &str,
) -> MigrationResult<Vec<PathBuf>> {
    let folder = match backup {
        InstallKeyBackup::Directory(folder) => folder,
        #[cfg(windows)]
        InstallKeyBackup::Registry { .. } => return Ok(Vec::new()),
    };
    let listing_failed = |e: std::io::Error| MigrationError::InstallKeyUnavailable {
        path: backup_record_location(backup, record_name),
        detail: format!("remove the key backup: {e}"),
    };
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(listing_failed(e)),
    };
    let mut temps = Vec::new();
    for entry in entries {
        let entry = entry.map_err(listing_failed)?;
        if !is_backup_temp_name(entry.file_name().as_encoded_bytes(), record_name) {
            continue;
        }
        let temp = entry.path();
        match std::fs::symlink_metadata(&temp) {
            Ok(meta) if meta.file_type().is_file() => temps.push(temp),
            Ok(_) => {
                return Err(MigrationError::InstallKeyUnavailable {
                    path: temp.display().to_string(),
                    detail: install_key_phrase::STAGING_TEMP_NOT_REGULAR.to_string(),
                })
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(MigrationError::InstallKeyUnavailable {
                    path: temp.display().to_string(),
                    detail: install_key_phrase::staging_temp_uninspectable(e),
                })
            }
        }
    }
    Ok(temps)
}
