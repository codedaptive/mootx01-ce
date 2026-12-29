use persistence_kit::types::ColumnType;
use persistence_kit::{StorageError, StorageErrorClass};

#[test]
fn every_variant_maps_to_its_class() {
    let cases = [
        ("NotAPersistenceKitStore", StorageError::NotAPersistenceKitStore { location: "estate".into() }, StorageErrorClass::NotAPersistenceKitStore),
        ("BackendUnavailable", StorageError::BackendUnavailable { reason: "offline".into() }, StorageErrorClass::BackendUnavailable),
        ("SchemaMismatch", StorageError::SchemaMismatch { expected: 1, actual: 2 }, StorageErrorClass::SchemaMismatch),
        ("MigrationFailed", StorageError::MigrationFailed { version: 3, reason: "failed".into() }, StorageErrorClass::MigrationFailed),
        ("StorageLayoutRequiresMigration", StorageError::StorageLayoutRequiresMigration { stored_version: 1, current_version: 2 }, StorageErrorClass::StorageLayoutRequiresMigration),
        ("FrozenSchemaRequiresMigration", StorageError::FrozenSchemaRequiresMigration { kit_id: "kit".into(), stored_version: 1, declared_version: 2 }, StorageErrorClass::FrozenSchemaRequiresMigration),
        ("ConstraintViolation", StorageError::ConstraintViolation { detail: "constraint".into() }, StorageErrorClass::ConstraintViolation),
        ("PoolExhausted", StorageError::PoolExhausted { timeout_secs: 1.5 }, StorageErrorClass::PoolExhausted),
        ("TransactionConflict", StorageError::TransactionConflict { detail: "conflict".into() }, StorageErrorClass::TransactionConflict),
        ("TransactionEnded", StorageError::TransactionEnded { detail: "ended".into() }, StorageErrorClass::TransactionEnded),
        ("TypeMismatch", StorageError::TypeMismatch { column: "column".into(), expected: ColumnType::Text, actual: "int".into() }, StorageErrorClass::TypeMismatch),
        ("RowNotFound", StorageError::RowNotFound { table: "table".into(), key: "key".into() }, StorageErrorClass::RowNotFound),
        ("DuplicateKey", StorageError::DuplicateKey { table: "table".into(), key: "key".into() }, StorageErrorClass::DuplicateKey),
        ("InvalidQuery", StorageError::InvalidQuery { detail: "query".into() }, StorageErrorClass::InvalidQuery),
        ("AppendOnlyViolation", StorageError::AppendOnlyViolation { table: "table".into() }, StorageErrorClass::AppendOnlyViolation),
        ("BackendError", StorageError::BackendError { underlying: "backend".into() }, StorageErrorClass::BackendError),
        ("CorruptStoredValue", StorageError::CorruptStoredValue { table: "table".into(), column: "column".into(), stored_text: "bad".into() }, StorageErrorClass::CorruptStoredValue),
        ("InvalidConfiguration", StorageError::InvalidConfiguration { reason: "configuration".into() }, StorageErrorClass::InvalidConfiguration),
        ("FeatureGated", StorageError::FeatureGated { feature: "feature".into() }, StorageErrorClass::FeatureGated),
        ("InvalidIdentifier", StorageError::InvalidIdentifier { name: "identifier".into() }, StorageErrorClass::InvalidIdentifier),
        ("UndeclaredColumn", StorageError::UndeclaredColumn { table: "table".into(), column: "column".into() }, StorageErrorClass::UndeclaredColumn),
        ("SqliteInitializeFailed", StorageError::SqliteInitializeFailed { rc: 1 }, StorageErrorClass::SqliteInitializeFailed),
    ];

    for (name, error, expected) in cases {
        assert_eq!(error.error_class(), expected, "{name}");
    }
}
