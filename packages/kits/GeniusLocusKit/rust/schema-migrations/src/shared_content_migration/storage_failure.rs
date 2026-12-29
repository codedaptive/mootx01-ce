// The storage-failure error, labelled with the migration state it happened in.

use super::{SharedContentMigrationError, SharedContentMigrationState};

pub(super) fn storage_failure(
    state: SharedContentMigrationState,
    e: impl std::fmt::Display,
) -> SharedContentMigrationError {
    SharedContentMigrationError::StorageFailure {
        state,
        reason: e.to_string(),
    }
}
