//! `repair_install_key` with the staging and the publish injected.

use crate::{pin_owner_only, repair_install_key_seamed, InstallKeyBackup, InstallKeyRepair, MigrationResult};
use std::path::Path;

/// `repair_install_key` with the staging and the publish injected, so the
/// tests can fail either step: `stage(file, bytes)` owns the repair temp's file
/// and writes, fsyncs and closes it, and `publish` moves the staged temp onto
/// `db.key`. It passes the production owner-only pin
/// (`owner_only_file::pin_owner_only`) to `repair_install_key_seamed`, which
/// holds the body. Production passes `stage_temp`, which reports a close(2)
/// error as a failed staging, and `std::fs::rename`, through
/// `repair_install_key`.
pub fn repair_install_key_with(
    directory: &Path,
    backup: &InstallKeyBackup,
    key: &[u8],
    stage: impl FnOnce(std::fs::File, &[u8]) -> std::io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> MigrationResult<InstallKeyRepair> {
    repair_install_key_seamed(directory, backup, key, pin_owner_only, stage, publish)
}
