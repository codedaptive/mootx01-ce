//! commands/serve/check_mounted_estate.rs — `check_mounted_estate`, § 5.17 checks 4 and 5 for one mounted estate, with
//! their two typed messages.

use std::path::Path;

use genius_locus_kit::EstateRecord;

use super::live_resident::live_resident;

/// § 5.17 check 4's typed message: the mounted estate's directory is missing.
pub(super) fn mount_missing_message(directory: &Path) -> String {
    format!("no estate at {}", directory.display())
}

/// § 5.17 check 5's typed message: a live resident already serves the mounted estate.
const MOUNT_LIVE_MESSAGE: &str = "a live resident already serves it";

/// § 5.17 checks 4 and 5 for one mounted estate, run before anything opens. The
/// estate's directory must be present; one without an `estate.json` passes. A stale
/// `estate.pid` does not fail the check: the mount's host overwrites it on start. A
/// marker naming a live resident does. The error is the check's typed message, which
/// the caller reports as a skipped mount.
pub(super) fn check_mounted_estate(record: &EstateRecord) -> Result<(), String> {
    if !record.directory.is_dir() {
        return Err(mount_missing_message(&record.directory));
    }
    if live_resident(&record.pid_path()).is_some() {
        return Err(MOUNT_LIVE_MESSAGE.to_string());
    }
    Ok(())
}
