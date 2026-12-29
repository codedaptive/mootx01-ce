use super::StorageError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StorageErrorClass {
    NotAPersistenceKitStore,
    BackendUnavailable,
    SchemaMismatch,
    MigrationFailed,
    StorageLayoutRequiresMigration,
    FrozenSchemaRequiresMigration,
    ConstraintViolation,
    PoolExhausted,
    TransactionConflict,
    TransactionEnded,
    TypeMismatch,
    RowNotFound,
    DuplicateKey,
    InvalidQuery,
    AppendOnlyViolation,
    BackendError,
    CorruptStoredValue,
    InvalidConfiguration,
    FeatureGated,
    InvalidIdentifier,
    UndeclaredColumn,
    SqliteInitializeFailed,
}

impl StorageError {
    pub fn error_class(&self) -> StorageErrorClass {
        match self {
            StorageError::NotAPersistenceKitStore { .. } => {
                StorageErrorClass::NotAPersistenceKitStore
            }
            StorageError::BackendUnavailable { .. } => StorageErrorClass::BackendUnavailable,
            StorageError::SchemaMismatch { .. } => StorageErrorClass::SchemaMismatch,
            StorageError::MigrationFailed { .. } => StorageErrorClass::MigrationFailed,
            StorageError::StorageLayoutRequiresMigration { .. } => {
                StorageErrorClass::StorageLayoutRequiresMigration
            }
            StorageError::FrozenSchemaRequiresMigration { .. } => {
                StorageErrorClass::FrozenSchemaRequiresMigration
            }
            StorageError::ConstraintViolation { .. } => StorageErrorClass::ConstraintViolation,
            StorageError::PoolExhausted { .. } => StorageErrorClass::PoolExhausted,
            StorageError::TransactionConflict { .. } => StorageErrorClass::TransactionConflict,
            StorageError::TransactionEnded { .. } => StorageErrorClass::TransactionEnded,
            StorageError::TypeMismatch { .. } => StorageErrorClass::TypeMismatch,
            StorageError::RowNotFound { .. } => StorageErrorClass::RowNotFound,
            StorageError::DuplicateKey { .. } => StorageErrorClass::DuplicateKey,
            StorageError::InvalidQuery { .. } => StorageErrorClass::InvalidQuery,
            StorageError::AppendOnlyViolation { .. } => StorageErrorClass::AppendOnlyViolation,
            StorageError::BackendError { .. } => StorageErrorClass::BackendError,
            StorageError::CorruptStoredValue { .. } => StorageErrorClass::CorruptStoredValue,
            StorageError::InvalidConfiguration { .. } => StorageErrorClass::InvalidConfiguration,
            StorageError::FeatureGated { .. } => StorageErrorClass::FeatureGated,
            StorageError::InvalidIdentifier { .. } => StorageErrorClass::InvalidIdentifier,
            StorageError::UndeclaredColumn { .. } => StorageErrorClass::UndeclaredColumn,
            StorageError::SqliteInitializeFailed { .. } => {
                StorageErrorClass::SqliteInitializeFailed
            }
        }
    }
}
