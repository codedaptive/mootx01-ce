use super::PostgresSecretForms;
use crate::error::StorageError;

impl StorageError {
    pub(crate) fn redacted(self, forms: &PostgresSecretForms) -> StorageError {
        let r = |text: String| forms.redact(&text);
        match self {
            StorageError::BackendUnavailable { reason } => StorageError::BackendUnavailable { reason: r(reason) },
            StorageError::NotAPersistenceKitStore { location } => {
                StorageError::NotAPersistenceKitStore { location: r(location) }
            }
            StorageError::MigrationFailed { version, reason } => {
                StorageError::MigrationFailed { version, reason: r(reason) }
            }
            StorageError::ConstraintViolation { detail } => StorageError::ConstraintViolation { detail: r(detail) },
            StorageError::TransactionConflict { detail } => StorageError::TransactionConflict { detail: r(detail) },
            StorageError::TransactionEnded { detail } => StorageError::TransactionEnded { detail: r(detail) },
            StorageError::TypeMismatch { column, expected, actual } => {
                StorageError::TypeMismatch { column: r(column), expected, actual: r(actual) }
            }
            StorageError::RowNotFound { table, key } => StorageError::RowNotFound { table: r(table), key: r(key) },
            StorageError::DuplicateKey { table, key } => StorageError::DuplicateKey { table: r(table), key: r(key) },
            StorageError::InvalidQuery { detail } => StorageError::InvalidQuery { detail: r(detail) },
            StorageError::AppendOnlyViolation { table } => StorageError::AppendOnlyViolation { table: r(table) },
            StorageError::BackendError { underlying } => StorageError::BackendError { underlying: r(underlying) },
            StorageError::CorruptStoredValue { table, column, stored_text } => StorageError::CorruptStoredValue {
                table: r(table),
                column: r(column),
                stored_text: r(stored_text),
            },
            StorageError::InvalidConfiguration { reason } => StorageError::InvalidConfiguration { reason: r(reason) },
            StorageError::FeatureGated { feature } => StorageError::FeatureGated { feature: r(feature) },
            StorageError::InvalidIdentifier { name } => StorageError::InvalidIdentifier { name: r(name) },
            StorageError::UndeclaredColumn { table, column } => {
                StorageError::UndeclaredColumn { table: r(table), column: r(column) }
            }
            StorageError::FrozenSchemaRequiresMigration { kit_id, stored_version, declared_version } => {
                StorageError::FrozenSchemaRequiresMigration { kit_id: r(kit_id), stored_version, declared_version }
            }
            unchanged @ (StorageError::SchemaMismatch { .. }
            | StorageError::PoolExhausted { .. }
            | StorageError::SqliteInitializeFailed { .. }
            | StorageError::StorageLayoutRequiresMigration { .. }) => unchanged,
        }
    }
}
