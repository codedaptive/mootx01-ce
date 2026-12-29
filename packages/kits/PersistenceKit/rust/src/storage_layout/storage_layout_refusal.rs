use super::STORAGE_LAYOUT_VERSION;
use crate::error::StorageError;

pub(crate) fn storage_layout_refusal(stored: i32) -> StorageError {
    StorageError::StorageLayoutRequiresMigration {
        stored_version: stored,
        current_version: STORAGE_LAYOUT_VERSION,
    }
}
