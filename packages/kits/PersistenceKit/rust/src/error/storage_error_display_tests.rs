// codechi:test zut
use super::StorageError;
use crate::types::ColumnType;
use std::collections::HashSet;

fn decode(cell: &str) -> String {
    let mut bytes = Vec::new();
    let mut input = cell.bytes();
    while let Some(byte) = input.next() {
        if byte == b'%' {
            let hex = [input.next().unwrap(), input.next().unwrap()];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).unwrap(), 16).unwrap());
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).unwrap()
}

fn column_type(name: &str) -> ColumnType {
    match name {
        "uuid" => ColumnType::Uuid,
        "bitmap" => ColumnType::Bitmap,
        "text" => ColumnType::Text,
        "timestamp" => ColumnType::Timestamp,
        "float" => ColumnType::Float,
        "int" => ColumnType::Int,
        "bool" => ColumnType::Bool,
        "blob" => ColumnType::Blob,
        "json" => ColumnType::Json,
        "hlc" => ColumnType::Hlc,
        "fingerprint" => ColumnType::Fingerprint,
        _ => panic!("unknown column type: {name}"),
    }
}

#[test]
fn storage_error_text_matches_the_shared_vector() {
    let fixture = include_str!("../../../Tests/Conformance/storage_error_text.tsv");
    let rows: Vec<_> = fixture.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect();
    assert_eq!(rows.len(), 48);
    let mut cases = HashSet::new();
    let mut failures = Vec::new();
    for row in rows {
        let cells: Vec<_> = row.split('\t').map(decode).collect();
        assert_eq!(cells.len(), 5, "row: {row}");
        let [name, a, b, c, expected] = &cells[..] else { unreachable!() };
        cases.insert(name.clone());
        let err = match name.as_str() {
            "notAPersistenceKitStore" => StorageError::NotAPersistenceKitStore { location: a.clone() },
            "backendUnavailable" => StorageError::BackendUnavailable { reason: a.clone() },
            "schemaMismatch" => StorageError::SchemaMismatch { expected: a.parse().unwrap(), actual: b.parse().unwrap() },
            "migrationFailed" => StorageError::MigrationFailed { version: a.parse().unwrap(), reason: b.clone() },
            "storageLayoutRequiresMigration" => StorageError::StorageLayoutRequiresMigration { stored_version: a.parse().unwrap(), current_version: b.parse().unwrap() },
            "frozenSchemaRequiresMigration" => StorageError::FrozenSchemaRequiresMigration { kit_id: a.clone(), stored_version: b.parse().unwrap(), declared_version: c.parse().unwrap() },
            "constraintViolation" => StorageError::ConstraintViolation { detail: a.clone() },
            "poolExhausted" => StorageError::PoolExhausted { timeout_secs: a.parse().unwrap() },
            "transactionConflict" => StorageError::TransactionConflict { detail: a.clone() },
            "transactionEnded" => StorageError::TransactionEnded { detail: a.clone() },
            "typeMismatch" => StorageError::TypeMismatch { column: a.clone(), expected: column_type(b), actual: c.clone() },
            "rowNotFound" => StorageError::RowNotFound { table: a.clone(), key: b.clone() },
            "duplicateKey" => StorageError::DuplicateKey { table: a.clone(), key: b.clone() },
            "invalidQuery" => StorageError::InvalidQuery { detail: a.clone() },
            "appendOnlyViolation" => StorageError::AppendOnlyViolation { table: a.clone() },
            "backendError" => StorageError::BackendError { underlying: a.clone() },
            "corruptStoredValue" => StorageError::CorruptStoredValue { table: a.clone(), column: b.clone(), stored_text: c.clone() },
            "invalidConfiguration" => StorageError::InvalidConfiguration { reason: a.clone() },
            "featureGated" => StorageError::FeatureGated { feature: a.clone() },
            "invalidIdentifier" => StorageError::InvalidIdentifier { name: a.clone() },
            "undeclaredColumn" => StorageError::UndeclaredColumn { table: a.clone(), column: b.clone() },
            "sqliteInitializeFailed" => StorageError::SqliteInitializeFailed { rc: a.parse().unwrap() },
            _ => panic!("unknown case: {row}"),
        };
        let actual = err.to_string();
        if actual != *expected {
            failures.push(format!("row: {row}\nactual: {actual:?}\nexpected: {expected:?}"));
        }
    }
    assert_eq!(cases.len(), 22);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
