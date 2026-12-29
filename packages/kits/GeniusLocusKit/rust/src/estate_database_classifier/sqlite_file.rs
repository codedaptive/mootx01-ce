// sqlite_file.rs: reads a SQLite database path before any storage is built on it.

use crate::estate_format::EstateFormatError;
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};
use std::path::Path;

use super::estate_database_identity::EstateDatabaseIdentity;
use super::NewEstateDatabase;

/// SQLite, before any `Storage` is built on `path`.
///
/// - `Ok(Some(token))`: nothing is at the path, or a zero-length regular file
///   with no non-empty `-wal` or `-journal` sibling (R-38): a new database.
///   The token carries the path's identity (`EstateDatabaseIdentity`).
/// - `Ok(None)`: a non-empty regular file. Open a storage on it and call
///   `classify_existing_sqlite`.
/// - `Err(Storage)`, with nothing written and no token:
///   - the path cannot be inspected (any `lstat` failure but not-found);
///   - the path is new but its parent directory does not resolve, so there
///     is no identity to bind the token to;
///   - a directory: S-195's "new" is an absent path or a zero-length regular
///     file only;
///   - a symbolic link, whatever it points at (a directory, a regular file,
///     or nothing). PersistenceKit refuses to open a database through a link
///     (a pre-planted link is a security risk), and a dangling one would have
///     SQLite create a file at its target, so no link is new or opened;
///   - anything else that is not a regular file (a FIFO, socket or device).
pub fn sqlite_file(path: &Path) -> Result<Option<NewEstateDatabase>, EstateFormatError> {
    let at_path = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return new_sqlite_database(path),
        Err(error) => {
            return Err(EstateFormatError::Storage(format!(
                "cannot inspect the database path {}: {error}",
                path.display()
            )));
        }
    };
    if at_path.file_type().is_symlink() {
        return Err(EstateFormatError::Storage(format!(
            "the database path {} is a symbolic link, not a database file",
            path.display()
        )));
    }
    if at_path.is_dir() {
        return Err(EstateFormatError::Storage(format!(
            "the database path {} is a directory, not a database file",
            path.display()
        )));
    }
    if !at_path.is_file() {
        return Err(EstateFormatError::Storage(format!(
            "the database path {} is not a regular file",
            path.display()
        )));
    }
    match detect_estate_file_state(path) {
        EstateFileState::Absent | EstateFileState::Empty => new_sqlite_database(path),
        EstateFileState::Plaintext | EstateFileState::Ciphertext => Ok(None),
    }
}

fn new_sqlite_database(path: &Path) -> Result<Option<NewEstateDatabase>, EstateFormatError> {
    Ok(Some(NewEstateDatabase { identity: EstateDatabaseIdentity::of_sqlite_path(path)? }))
}
