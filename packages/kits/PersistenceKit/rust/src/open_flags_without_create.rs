//! The open flags for a connection that must never create its file.

use rusqlite::OpenFlags;

/// `OpenFlags::default()` minus `SQLITE_OPEN_CREATE`, so an absent file is never
/// created: the admission open, and the short-lived open
/// `attach_with_install_key` classifies a shard through.
pub(crate) fn open_flags_without_create() -> OpenFlags {
    OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX | OpenFlags::SQLITE_OPEN_URI
}
