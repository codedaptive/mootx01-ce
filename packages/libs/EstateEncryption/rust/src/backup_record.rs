//! What reading a backup record found.

/// What reading a backup record found.
pub(crate) enum BackupRecord {
    /// Nothing at this directory's record name.
    Absent,
    /// Something is at the record name but it is not usable as this
    /// directory's backup: it cannot be inspected or read, it is not a regular
    /// file, or it is not exactly 32 key bytes followed by this directory's
    /// path (another directory's record, or a truncated one). The string is a
    /// complete phrase for the error detail.
    Unusable(String),
    /// This directory's backed-up key.
    Present(Vec<u8>),
}
