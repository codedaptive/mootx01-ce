//! Where a loaded install key came from.

/// Where the key `load_install_key` returned came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKeySource {
    /// Read from the key file; the backup holds the same bytes (or was just
    /// written from them).
    KeyFile,
    /// The key file is present but unreadable or the wrong length; the key was
    /// taken from the backup and the file was left exactly as found (K-2, K-6).
    RestoredFromBackup,
    /// The key file was absent; it was recreated from the backup (K-6).
    RecreatedFromBackup,
}
