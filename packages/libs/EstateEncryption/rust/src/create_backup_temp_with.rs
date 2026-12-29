//! The backup temp's create with the production create and an injected suffix source.

use crate::{create_backup_temp_seamed, create_new_owner_only, BackupFileError};
use std::path::{Path, PathBuf};

/// `create_backup_temp_seamed` with the production create
/// (`create_new_owner_only`), the suffix source injected.
pub fn create_backup_temp_with(
    folder: &Path,
    record_name: &str,
    fill_suffix: impl FnMut(&mut [u8; 8]) -> std::io::Result<()>,
) -> Result<(PathBuf, std::fs::File), BackupFileError> {
    create_backup_temp_seamed(folder, record_name, fill_suffix, create_new_owner_only)
}
