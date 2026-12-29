use crate::{
    check_record_removal, fnv1a64_hex, remove_checked_record, standardized_directory,
    InstallKeyBackup, MigrationResult,
};
use std::path::Path;

pub fn remove_install_key_backup(directory: &Path, backup: &InstallKeyBackup) -> MigrationResult<()> {
    let directory_path = standardized_directory(directory)?;
    let record_name = fnv1a64_hex(directory_path.as_bytes());
    let (record, temps) = check_record_removal(backup, &record_name, &directory_path)?;
    remove_checked_record(backup, &record_name, &record, temps)
}
