//! `write_backup_record` with the directory form's stage, publish and rename injected.

use crate::{create_new_owner_only, write_backup_record_seamed, InstallKeyBackup, MigrationResult};
use std::path::Path;

/// `write_backup_record` with the directory form's stage, publish and rename
/// injected and the production temp create (`create_new_owner_only`); see
/// `write_backup_record_seamed` for every outcome.
pub fn write_backup_record_with(
    backup: &InstallKeyBackup,
    record_name: &str,
    directory_path: &str,
    key: &[u8],
    stage: impl FnOnce(std::fs::File, &[u8]) -> std::io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> MigrationResult<()> {
    write_backup_record_seamed(
        backup,
        record_name,
        directory_path,
        key,
        create_new_owner_only,
        stage,
        publish,
        rename,
    )
}
