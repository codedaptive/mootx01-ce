//! The backup record's file write with the production temp create.

use crate::{create_new_owner_only, write_backup_record_file_seamed, BackupFileError};
use std::path::Path;

/// `write_backup_record_file_seamed` with the production temp create
/// (`create_new_owner_only`).
pub fn write_backup_record_file(
    folder: &Path,
    record_name: &str,
    bytes: &[u8],
    stage: impl FnOnce(std::fs::File, &[u8]) -> std::io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), BackupFileError> {
    write_backup_record_file_seamed(
        folder,
        record_name,
        bytes,
        create_new_owner_only,
        stage,
        publish,
        rename,
    )
}
