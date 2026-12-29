//! Removes what `create_destination` made after a failed export.

use crate::{CreatedDestination, sibling};
use std::path::Path;

/// Remove what `create_destination` made, after a failed export: the main file,
/// and each sibling that was absent when the destination was created. Anything
/// present before the call is left as it was.
///
/// The removal is by path, after the create. That is racy only against a process
/// that already has write access to the destination directory and can replace
/// the file between the create and the unlink. That is an accepted risk: such a
/// process could already delete or rewrite any file the export made.
pub(crate) fn remove_created_destination(destination: &Path, created: CreatedDestination) {
    let _ = std::fs::remove_file(destination);
    if created.wal_was_absent {
        let _ = std::fs::remove_file(sibling(destination, "-wal"));
    }
    if created.shm_was_absent {
        let _ = std::fs::remove_file(sibling(destination, "-shm"));
    }
    if created.journal_was_absent {
        let _ = std::fs::remove_file(sibling(destination, "-journal"));
    }
}
