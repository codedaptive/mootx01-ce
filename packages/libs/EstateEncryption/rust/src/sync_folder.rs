//! fsyncs a folder so a new directory entry survives a crash.

use std::path::Path;

/// fsync a folder, the backup folder or the key directory, so a new directory
/// entry survives a crash. Unix only: `File::open` on a directory fails on
/// Windows, so there is no folder handle to sync there and this returns `Ok`
/// without doing anything.
pub(crate) fn sync_folder(folder: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        // The directory handle's close is deliberately not observed: it is a
        // read-only directory descriptor, no bytes were written through it, and
        // the fsync's result is the one that says whether the entry is on disk.
        // The Swift port's folder fsync does the same.
        std::fs::File::open(folder)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = folder;
        Ok(())
    }
}
