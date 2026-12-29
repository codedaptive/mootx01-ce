/// The identity a served SQLite estate file (`<dir>/estate.sqlite`) is compared
/// by, so a mount in a directory of its own whose file is a served estate's file
/// is seen as a repeat. Two keys name one file when either part matches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct EstateFileKey {
    /// The file's canonical path: a symlinked `estate.sqlite` resolves to the
    /// file it points at.
    pub(super) canonical: std::path::PathBuf,
    /// The file's `(st_dev, st_ino)`: a hard link has its own path but the same
    /// device and inode. Unix only: stable std exposes no file index on Windows,
    /// so there the canonical path alone is compared and a hard link is not seen.
    #[cfg(unix)]
    pub(super) device_inode: (u64, u64),
}
