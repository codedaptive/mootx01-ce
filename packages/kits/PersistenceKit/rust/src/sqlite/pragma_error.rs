use super::StorageError;

pub(super) fn pragma_error(e: rusqlite::Error) -> StorageError {
    StorageError::BackendError {
        underlying: format!("sqlite pragmas: {e}"),
    }
}
