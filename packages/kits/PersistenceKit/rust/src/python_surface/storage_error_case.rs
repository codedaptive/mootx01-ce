use crate::StorageError;

pub(crate) fn storage_error_case(error: &StorageError) -> &'static str {
    match error {
        StorageError::BackendUnavailable { .. } => "BackendUnavailable",
        StorageError::SchemaMismatch { .. } => "SchemaMismatch",
        StorageError::MigrationFailed { .. } => "MigrationFailed",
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
        StorageError::NotAPersistenceKitStore { .. } => "NotAPersistenceKitStore",
        StorageError::SqliteInitializeFailed { .. } => "SqliteInitializeFailed",
        StorageError::StorageLayoutRequiresMigration { .. } => "StorageLayoutRequiresMigration",
        StorageError::FrozenSchemaRequiresMigration { .. } => "FrozenSchemaRequiresMigration",
    }
}
