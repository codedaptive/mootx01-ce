use std::path::Path;

use rusqlite::Connection;

use crate::open_flags_without_create::open_flags_without_create;
use crate::{StorageError, StorageResult};

/// Whether an `lstat` error means nothing is at the path: no entry, or a
/// component of the parent is not a directory.
pub(super) fn names_nothing(e: &std::io::Error) -> bool {
    if e.kind() == std::io::ErrorKind::NotFound {
        return true;
    }
    #[cfg(unix)]
    if e.raw_os_error() == Some(libc::ENOTDIR) {
        return true;
    }
    false
}

/// Open `path` read-write WITHOUT create through the R-261 entry point.
/// `Ok(None)` when the open fails and nothing is at the path any more (the
/// file vanished after the caller's `lstat`); any other failure is
/// `BackendError`.
pub(super) fn open_without_create(path: &str) -> StorageResult<Option<Connection>> {
    match crate::sqlite_open_v2(path, open_flags_without_create())? {
        Ok(conn) => Ok(Some(conn)),
        Err(e) => match Path::new(path).symlink_metadata() {
            Err(stat) if names_nothing(&stat) => Ok(None),
            _ => Err(StorageError::BackendError {
                underlying: format!("sqlite open: {e}"),
            }),
        },
    }
}
