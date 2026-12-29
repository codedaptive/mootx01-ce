//! Creates a backup record's staging temp with a CSPRNG suffix.

use crate::{create_backup_temp_seamed, getrandom_bytes, BackupFileError};
use std::path::{Path, PathBuf};

/// Create the temp file for `record_name` in `folder`, named
/// `.<record_name>.<16 lowercase hex>.tmp`, owner-only, and never reusing an
/// existing name. The leading dot keeps it out of the record namespace: a record
/// name is 16 lowercase hex digits and never starts with a dot, so a temp left
/// by a crash is never read as a record. The suffix comes from the OS CSPRNG
/// (`getrandom_bytes`); `create_temp` makes each candidate. See
/// `create_backup_temp_seamed` for the outcomes.
pub(crate) fn create_backup_temp(
    folder: &Path,
    record_name: &str,
    create_temp: impl FnMut(&Path) -> std::io::Result<std::fs::File>,
) -> Result<(PathBuf, std::fs::File), BackupFileError> {
    create_backup_temp_seamed(
        folder,
        record_name,
        |suffix| getrandom_bytes(suffix).map_err(std::io::Error::other),
        create_temp,
    )
}
