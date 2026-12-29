//! The body of `create_backup_temp`, with the suffix source and the create injected.

use crate::{BackupFileError, BACKUP_TEMP_ATTEMPTS};
use std::path::{Path, PathBuf};

/// The body of `create_backup_temp`, with the suffix source and the create
/// injected so a test can make every name taken. `create_temp(path)` makes the
/// temp owner-only and fails with `AlreadyExists` rather than reuse an entry.
/// A taken name is retried with a fresh suffix,
/// `BACKUP_TEMP_ATTEMPTS` attempts in all. When every attempt finds its name
/// taken the outcome is `Exists`, the case an entry at the record name gets: the
/// Swift port's `writeBackupRecordFile` reports the same exhaustion as `.exists`,
/// so both ports return `InstallKeyExists` naming the record for it. Any other
/// failure (the suffix source, the open, the owner-only pin) is `Io`.
pub(crate) fn create_backup_temp_seamed(
    folder: &Path,
    record_name: &str,
    mut fill_suffix: impl FnMut(&mut [u8; 8]) -> std::io::Result<()>,
    mut create_temp: impl FnMut(&Path) -> std::io::Result<std::fs::File>,
) -> Result<(PathBuf, std::fs::File), BackupFileError> {
    let mut attempts_left = BACKUP_TEMP_ATTEMPTS;
    loop {
        let mut suffix = [0u8; 8];
        fill_suffix(&mut suffix).map_err(BackupFileError::Io)?;
        let hex: String = suffix.iter().map(|byte| format!("{byte:02x}")).collect();
        let path = folder.join(format!(".{record_name}.{hex}.tmp"));
        match create_temp(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if attempts_left <= 1 {
                    return Err(BackupFileError::Exists);
                }
                attempts_left -= 1;
            }
            Err(e) => return Err(BackupFileError::Io(e)),
        }
    }
}
