//! Whether a destination names the source database or one of its siblings.

use crate::{resolved_path, sibling};
use std::path::Path;

/// True when `destination` names the same file as `source`, or one of the
/// source's siblings: `source-wal`, `source-shm` or `source-journal`. The
/// resolved destination is compared with the resolved source and with each of
/// those four names, so a sibling that does not exist yet is still caught. On
/// unix the device and inode of the destination are compared with those of
/// `source` alone, after following symlinks. That catches a hard link: it has
/// its own path, so no path match. The siblings get no inode comparison here.
/// An existing sibling reached under another spelling is refused by the caller's
/// step 5 check, and an absent one by the identity check after the create. A
/// destination that resolves to nothing is not the source.
pub(crate) fn is_source_file(source: &Path, destination: &Path) -> bool {
    if let (Some(source_full), Some(destination_full)) =
        (resolved_path(source), resolved_path(destination))
    {
        for suffix in ["", "-wal", "-shm", "-journal"] {
            if destination_full == sibling(&source_full, suffix) {
                return true;
            }
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(a), Ok(b)) = (std::fs::metadata(source), std::fs::metadata(destination)) {
            return a.dev() == b.dev() && a.ino() == b.ino();
        }
    }
    false
}
