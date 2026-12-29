use crate::SchemaMigrationError;
use persistence_kit::StorageError;

impl From<StorageError> for SchemaMigrationError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}
