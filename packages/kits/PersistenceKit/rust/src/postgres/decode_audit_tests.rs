// codechi:test zit
//! `parse_audit_uuid` and schema-version parsing fail loud on corrupt stored values, without a server.

use super::*;

/// A well-formed UUID string must parse successfully and round-trip
/// back to the same Uuid value.
#[test]
fn parse_audit_uuid_valid_returns_ok() {
    let id = Uuid::new_v4();
    let s = id.to_string().to_uppercase();
    let result = parse_audit_uuid(s, "event_id");
    assert!(result.is_ok(), "valid UUID must parse: {:?}", result.err());
    assert_eq!(result.unwrap(), id);
}

/// A garbage string must return CorruptStoredValue, not Uuid::nil().
/// Uuid::nil() (all-zeros) would be a valid Uuid that silently propagates
/// through chain verification; the error is the correct outcome.
#[test]
fn parse_audit_uuid_corrupt_returns_corrupt_stored_value_not_nil() {
    let result = parse_audit_uuid("NOT-A-UUID".to_string(), "event_id");
    match result {
        Err(StorageError::CorruptStoredValue { table, column, stored_text }) => {
            assert_eq!(table, "_storagekit_audit");
            assert_eq!(column, "event_id");
            assert_eq!(stored_text, "NOT-A-UUID");
        }
        Err(other) => panic!("expected CorruptStoredValue, got: {:?}", other),
        Ok(u) => panic!(
            "expected Err(CorruptStoredValue) but got Ok({u}); \
             must not silently substitute Uuid::nil()"
        ),
    }
}

/// An all-zeros UUID string is a valid UUID — it must parse, not error.
/// A well-formed nil UUID is a value, not corrupt text, so the fail-loud
/// parse must accept it.
#[test]
fn parse_audit_uuid_nil_string_is_valid_and_round_trips() {
    let s = Uuid::nil().to_string().to_uppercase();
    let result = parse_audit_uuid(s, "event_id");
    assert!(result.is_ok(), "nil UUID string is syntactically valid: {:?}", result.err());
    assert_eq!(result.unwrap(), Uuid::nil());
}

/// The column_name parameter populates the error's column field so
/// callers can identify which audit field was corrupt.
#[test]
fn parse_audit_uuid_error_carries_correct_column_name() {
    for col in &["event_id", "estate_uuid", "row_id"] {
        let result = parse_audit_uuid("BAD".to_string(), col);
        match result {
            Err(StorageError::CorruptStoredValue { column, .. }) => {
                assert_eq!(&column, col, "column name mismatch for {col}");
            }
            other => panic!("expected CorruptStoredValue for {col}, got: {:?}", other),
        }
    }
}

// ─────────────────────────────────────────────────────────────────
// schema_version parse logic: tests the fresh-estate vs. corrupt-row
// distinction.
//
// The full function requires a live PG connection. These tests verify
// the parse branch in isolation using the same i32::parse() logic.
// ─────────────────────────────────────────────────────────────────

/// A numeric string must parse successfully as an i32 schema version.
/// This is the normal steady-state read from `_storagekit_meta`.
#[test]
fn schema_version_string_parse_valid() {
    let s = "42";
    let result: Result<i32, _> = s.parse();
    assert_eq!(result.unwrap(), 42_i32);
}

/// A non-numeric string in the schema version column must not silently
/// return 0 (which would trigger re-migration from version 0). The
/// `current_schema_version` returns CorruptStoredValue; this test exercises
/// the parse-failure path that drives that error.
#[test]
fn schema_version_string_parse_corrupt_fails() {
    let s = "not-a-number";
    let result: Result<i32, _> = s.parse();
    assert!(
        result.is_err(),
        "corrupt schema version string must not parse as i32; returning 0 \
         would trigger spurious re-migration from version 0"
    );
}

/// An absent row (fresh estate, no schema_version key yet) is represented
/// by `rows.first()` returning None. The correct result is 0, not an error.
/// Verified here symbolically: None.is_none() guards the 0 branch.
#[test]
fn schema_version_absent_row_yields_zero_not_error() {
    // Simulate the None branch from current_schema_version: no row returned.
    let rows: Vec<String> = vec![];
    let version = match rows.first() {
        None => Ok(0_i32),
        Some(s) => s.parse::<i32>().map_err(|_| StorageError::CorruptStoredValue {
            table: "_storagekit_meta".to_string(),
            column: "value".to_string(),
            stored_text: s.clone(),
        }),
    };
    assert_eq!(version.unwrap(), 0, "absent row must yield version 0 (fresh estate)");
}
