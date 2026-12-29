//! What the file at an estate path is.

/// What the file at an estate path is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateFileState {
    /// No file at that path. This holds whether or not a `.pre-encryption` aside
    /// sits beside it, so a caller about to create an estate here calls
    /// `check_pre_encryption_orphan` first (R-93).
    Absent,
    /// A zero-length regular file at the path itself (never through a link,
    /// R-46) with exactly one hard link on unix (R-55: another name for the same
    /// inode could reach a key written into it; Windows `std` exposes no stable
    /// link count, so the check is not made there), and no `-wal` or `-journal`
    /// that is anything but absent or a zero-length regular file with one hard
    /// link (the same unix-only link count). It holds no data, and SQLite opens
    /// it as a fresh database, so a caller opens it as a NEW estate: keyed when
    /// the install has a key, plaintext otherwise (R-38, R-32).
    Empty,
    /// A readable plaintext SQLite database — the conversion's only
    /// acceptable source.
    Plaintext,
    /// Not a plaintext SQLite database. For an existing estate this means
    /// SQLCipher, whose page 1 — including the header — is encrypted.
    Ciphertext,
}
