//! ReplicationError and its conversion from StorageError.

use crate::error::StorageError;

// MARK: - ReplicationError

/// Errors specific to the replication primitive.
#[derive(Debug, PartialEq)]
pub enum ReplicationError {
    /// Source and destination schema versions differ.
    /// Upgrade both to the same version before replicating.
    SchemaMismatch {
        source_version: i32,
        destination_version: i32,
        kit_id: String,
    },
    /// A storage error surfaced during source reads or destination writes.
    StorageFailure { detail: String },
}

impl From<StorageError> for ReplicationError {
    fn from(e: StorageError) -> Self {
        ReplicationError::StorageFailure {
            detail: format!("{:?}", e),
        }
    }
}
