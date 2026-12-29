//! `VaultDir`: an open vault folder, the parent the import walk and the
//! contained read open each entry under, so a folder swapped for a link after
//! it was opened is never followed.

/// An open vault folder.
///
/// On unix it is the folder's descriptor: entries are opened and inspected
/// relative to it (`openat`, `fstatat`), never by path. On Windows it is the
/// folder's path plus the folder opened as itself without `FILE_SHARE_DELETE`,
/// so the folder cannot be renamed or removed while it is held and the path
/// keeps naming it. On other platforms it is the path alone.
pub(crate) struct VaultDir {
    #[cfg(unix)]
    pub(crate) fd: std::os::fd::OwnedFd,
    #[cfg(not(unix))]
    pub(crate) path: std::path::PathBuf,
    // Held only to keep the folder from being renamed or removed.
    #[cfg(windows)]
    #[allow(dead_code)]
    pub(crate) handle: std::fs::File,
}
