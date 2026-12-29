//! `export_entry_exists`: whether an export target already has an entry
//! (Swift twin `exportEntryExists(at:)`).
//!
//! No unit test file of its own: its tests touch the real filesystem, and
//! tests/integration/community_transfer/destination_exists.rs checks it.

use std::path::Path;

/// True when anything is at `path`: a file, a directory, or a symlink, a
/// dangling one included. Reads only, and does not follow a link, as Swift's
/// `lstat` does.
pub(super) fn export_entry_exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}
