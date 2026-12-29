use crate::{
    check_record_removal, classify_key_path, first_entry_other_than_key, fnv1a64_hex,
    install_key_path, path_occupied, remove_checked_record, standardized_directory,
    InstallKeyBackup, KeyPathEntry, MigrationError, MigrationResult,
};
use std::path::Path;

pub fn remove_install_key(directory: &Path, backup: &InstallKeyBackup) -> MigrationResult<()> {
    let path = install_key_path(directory);

    let key_present = match classify_key_path(&path) {
        Ok(KeyPathEntry::Occupied(kind)) => return Err(path_occupied(&path, kind)),
        Ok(KeyPathEntry::Absent) => false,
        Ok(KeyPathEntry::Regular) => true,
        Err(e) => {
            return Err(MigrationError::InstallKeyUnavailable {
                path: path.display().to_string(),
                detail: format!("inspect: {e}"),
            })
        }
    };
    if let Some(entry) = first_entry_other_than_key(directory)? {
        return Err(MigrationError::InstallKeyDirectoryInUse {
            path: path.display().to_string(),
            entry,
        });
    }
    let directory_path = standardized_directory(directory)?;
    let record_name = fnv1a64_hex(directory_path.as_bytes());
    let (record, temps) = check_record_removal(backup, &record_name, &directory_path)?;

    if key_present {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(MigrationError::InstallKeyUnavailable {
                    path: path.display().to_string(),
                    detail: format!("remove the key file: {e}"),
                })
            }
        }
    }
    remove_checked_record(backup, &record_name, &record, temps)
}
