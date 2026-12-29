//! Validates the backup folder, creating it owner-only when absent.

use crate::{ensure_backup_folder_with, owner_only_file, MigrationResult};
use std::path::Path;

/// Validate the backup folder, creating it when absent, owner-only from
/// creation (`owner_only_file::create_owner_only_dir`: 0700 on unix, then
/// pinned by `chmod 700`; an owner-only access list on Windows). See
/// `ensure_backup_folder_with` for the steps and every outcome.
pub(crate) fn ensure_backup_folder(folder: &Path) -> MigrationResult<()> {
    ensure_backup_folder_with(folder, owner_only_file::create_owner_only_dir)
}
