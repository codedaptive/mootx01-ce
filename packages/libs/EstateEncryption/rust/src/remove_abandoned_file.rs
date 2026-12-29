//! Removes a staging temp a write is abandoning, best effort.

use std::path::Path;

/// Remove a staging temp this write created and is abandoning: a backup-record
/// temp, a key-file create temp or a repair temp. Never the key path (K-2) and
/// never a record name: every write publishes a complete temp by a link or a
/// rename, so there is no partial file at a published name to remove. Best
/// effort: the error the caller returns is the one that stopped the write, so a
/// failed removal is not reported over it. A temp that survives is dot-named and
/// no load reads it.
pub(crate) fn remove_abandoned_file(path: &Path) {
    let _ = std::fs::remove_file(path);
}
