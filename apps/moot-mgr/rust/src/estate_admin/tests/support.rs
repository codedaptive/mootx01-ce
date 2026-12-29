// Setup shared by the estate_admin unit tests: scratch directories, the key-backup cleanup,
// and the read API's fixed token and clock.

use std::path::Path;

/// Remove the sibling backup folder (`<estates dir>.key-backup`) that a bare engine's
/// encrypted create fills with the estates directory key's backup record.
pub(super) fn remove_key_backup(estates_dir: &Path) {
    std::fs::remove_dir_all(format!("{}.key-backup", estates_dir.display()))
        .expect("remove scratch key backup folder");
}

/// A fresh, unique scratch directory path for SQLite-backed admin estates.
pub(super) fn scratch_estates_dir() -> String {
    let dir = std::env::temp_dir().join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    dir.to_string_lossy().into_owned()
}

/// The fixed control token. The routes under test are unauthenticated GETs, so the
/// token only has to satisfy the constructor. It is 20 characters, above the
/// 16-character minimum that enables the control surface.
pub(super) const TOKEN: &str = "test-token-0123456789";

/// A fixed wall-clock epoch for the read API's uptime projection. The value does not
/// affect the admin section.
pub(super) const NOW: f64 = 1_700_000_000.0;

/// Provision instant the unit tests pass, in epoch seconds (2023-11-14T22:13:20Z).
pub(super) const TEST_NOW_SECS: i64 = 1_700_000_000;

pub(super) fn scratch_dir() -> String {
    std::env::temp_dir()
        .join(format!("moot-mgr-rs-host-{}", uuid::Uuid::new_v4()))
        .to_string_lossy()
        .into_owned()
}
