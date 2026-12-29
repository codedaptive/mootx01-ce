use super::*;

pub(super) fn read_error_kind(error: &StorageError) -> &'static str {
    match error {
        StorageError::NotAPersistenceKitStore { .. } => "NotAPersistenceKitStore",
        StorageError::BackendUnavailable { .. } => "BackendUnavailable",
        StorageError::SchemaMismatch { .. } => "SchemaMismatch",
        StorageError::MigrationFailed { .. } => "MigrationFailed",
        StorageError::StorageLayoutRequiresMigration { .. } => "StorageLayoutRequiresMigration",
        StorageError::FrozenSchemaRequiresMigration { .. } => "FrozenSchemaRequiresMigration",
        StorageError::ConstraintViolation { .. } => "ConstraintViolation",
        StorageError::PoolExhausted { .. } => "PoolExhausted",
        StorageError::TransactionConflict { .. } => "TransactionConflict",
        StorageError::TransactionEnded { .. } => "TransactionEnded",
        StorageError::TypeMismatch { .. } => "TypeMismatch",
        StorageError::RowNotFound { .. } => "RowNotFound",
        StorageError::DuplicateKey { .. } => "DuplicateKey",
        StorageError::InvalidQuery { .. } => "InvalidQuery",
        StorageError::AppendOnlyViolation { .. } => "AppendOnlyViolation",
        StorageError::BackendError { .. } => "BackendError",
        StorageError::CorruptStoredValue { .. } => "CorruptStoredValue",
        StorageError::InvalidConfiguration { .. } => "InvalidConfiguration",
        StorageError::FeatureGated { .. } => "FeatureGated",
        StorageError::InvalidIdentifier { .. } => "InvalidIdentifier",
        StorageError::UndeclaredColumn { .. } => "UndeclaredColumn",
        StorageError::SqliteInitializeFailed { .. } => "SqliteInitializeFailed",
    }
}
