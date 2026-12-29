//! `lock_exclusive`: the export-manifest merge's lock, for the integration
//! tests (unix only, as the lock is).

use std::fs::File;
use std::path::Path;

use crate::error::VaultKitError;

/// Open the lock file at `path` and hold `flock(LOCK_EX)` until the file is
/// dropped, through the crate's `lock_exclusive`.
pub fn lock_exclusive(path: &Path) -> Result<File, VaultKitError> {
    crate::export_manifest_disk_lock::lock_exclusive(path)
}
