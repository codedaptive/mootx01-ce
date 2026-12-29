// codechi:test zut
use super::{postgres_configuration_host, redact_postgres_secrets, PostgresSecretForms};
use crate::error::StorageError;
use crate::types::ColumnType;

fn vectors(fixture: &str) -> Vec<serde_json::Value> {
    let parsed: serde_json::Value = serde_json::from_str(fixture).unwrap();
    parsed["vectors"].as_array().unwrap().clone()
}

#[test]
fn redact_postgres_secrets_shared_vectors() {
    let vectors = vectors(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../Tests/Conformance/redact_postgres_secrets_vectors.json"
    )));
    assert!(!vectors.is_empty());
    for vector in vectors {
        let name = vector["name"].as_str().unwrap();
        let text = vector["text"].as_str().unwrap();
        let connection = vector["connection_string"].as_str().unwrap();
        let expected = vector["expected"].as_str().unwrap();
        assert_eq!(redact_postgres_secrets(text, connection), expected, "{name}");
    }
    assert_eq!(redact_postgres_secrets("open failed: pw here", ""), "open failed: pw here");
}

#[test]
fn postgres_configuration_host_shared_vectors() {
    let vectors = vectors(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../Tests/Conformance/postgres_configuration_host_vectors.json"
    )));
    assert!(!vectors.is_empty());
    for vector in vectors {
        let name = vector["name"].as_str().unwrap();
        let connection = vector["connection_string"].as_str().unwrap();
        let expected = vector["expected"].as_str().unwrap();
        assert_eq!(postgres_configuration_host(connection), expected, "{name}");
    }
}

#[test]
fn storage_error_redacted() {
    let forms = PostgresSecretForms::new("postgres://u:pw9@h/db");
    let s = |text: &str| text.to_owned();
    let rows = [
        (
            StorageError::BackendUnavailable { reason: s("reason pw9") },
            StorageError::BackendUnavailable { reason: s("reason [REDACTED]") },
        ),
        (
            StorageError::NotAPersistenceKitStore { location: s("location pw9") },
            StorageError::NotAPersistenceKitStore { location: s("location [REDACTED]") },
        ),
        (
            StorageError::MigrationFailed { version: 7, reason: s("reason pw9") },
            StorageError::MigrationFailed { version: 7, reason: s("reason [REDACTED]") },
        ),
        (
            StorageError::ConstraintViolation { detail: s("detail pw9") },
            StorageError::ConstraintViolation { detail: s("detail [REDACTED]") },
        ),
        (
            StorageError::TransactionConflict { detail: s("detail pw9") },
            StorageError::TransactionConflict { detail: s("detail [REDACTED]") },
        ),
        (
            StorageError::TransactionEnded { detail: s("detail pw9") },
            StorageError::TransactionEnded { detail: s("detail [REDACTED]") },
        ),
        (
            StorageError::TypeMismatch { column: s("column pw9"), expected: ColumnType::Text, actual: s("actual pw9") },
            StorageError::TypeMismatch {
                column: s("column [REDACTED]"),
                expected: ColumnType::Text,
                actual: s("actual [REDACTED]"),
            },
        ),
        (
            StorageError::RowNotFound { table: s("table pw9"), key: s("key pw9") },
            StorageError::RowNotFound { table: s("table [REDACTED]"), key: s("key [REDACTED]") },
        ),
        (
            StorageError::DuplicateKey { table: s("table pw9"), key: s("key pw9") },
            StorageError::DuplicateKey { table: s("table [REDACTED]"), key: s("key [REDACTED]") },
        ),
        (
            StorageError::InvalidQuery { detail: s("detail pw9") },
            StorageError::InvalidQuery { detail: s("detail [REDACTED]") },
        ),
        (
            StorageError::AppendOnlyViolation { table: s("table pw9") },
            StorageError::AppendOnlyViolation { table: s("table [REDACTED]") },
        ),
        (
            StorageError::BackendError { underlying: s("underlying pw9") },
            StorageError::BackendError { underlying: s("underlying [REDACTED]") },
        ),
        (
            StorageError::CorruptStoredValue { table: s("table pw9"), column: s("column pw9"), stored_text: s("stored pw9") },
            StorageError::CorruptStoredValue {
                table: s("table [REDACTED]"),
                column: s("column [REDACTED]"),
                stored_text: s("stored [REDACTED]"),
            },
        ),
        (
            StorageError::InvalidConfiguration { reason: s("reason pw9") },
            StorageError::InvalidConfiguration { reason: s("reason [REDACTED]") },
        ),
        (
            StorageError::FeatureGated { feature: s("feature pw9") },
            StorageError::FeatureGated { feature: s("feature [REDACTED]") },
        ),
        (
            StorageError::InvalidIdentifier { name: s("name pw9") },
            StorageError::InvalidIdentifier { name: s("name [REDACTED]") },
        ),
        (
            StorageError::UndeclaredColumn { table: s("table pw9"), column: s("column pw9") },
            StorageError::UndeclaredColumn { table: s("table [REDACTED]"), column: s("column [REDACTED]") },
        ),
        (
            StorageError::FrozenSchemaRequiresMigration { kit_id: s("kit pw9"), stored_version: 2, declared_version: 3 },
            StorageError::FrozenSchemaRequiresMigration {
                kit_id: s("kit [REDACTED]"),
                stored_version: 2,
                declared_version: 3,
            },
        ),
        (
            StorageError::SchemaMismatch { expected: 4, actual: 5 },
            StorageError::SchemaMismatch { expected: 4, actual: 5 },
        ),
    ];
    for (input, expected) in rows {
        assert_eq!(input.redacted(&forms), expected);
    }
}
