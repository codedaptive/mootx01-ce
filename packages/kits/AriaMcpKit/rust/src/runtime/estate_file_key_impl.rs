//! `EstateFileKey`'s inherent impl: building a key and comparing two.

use super::EstateFileKey;

impl EstateFileKey {
    /// The key of the file at `path`, or `None` when it does not exist yet (or
    /// cannot be read): such a file has no identity, so no mount is skipped on
    /// that ground and its own open decides.
    pub(super) fn of(path: &std::path::Path) -> Option<Self> {
        let canonical = std::fs::canonicalize(path).ok()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let metadata = std::fs::metadata(&canonical).ok()?;
            Some(EstateFileKey { canonical, device_inode: (metadata.dev(), metadata.ino()) })
        }
        #[cfg(not(unix))]
        {
            Some(EstateFileKey { canonical })
        }
    }

    /// Whether `self` and `other` name one file.
    pub(super) fn names_same_file(&self, other: &EstateFileKey) -> bool {
        #[cfg(unix)]
        if self.device_inode == other.device_inode {
            return true;
        }
        self.canonical == other.canonical
    }
}
