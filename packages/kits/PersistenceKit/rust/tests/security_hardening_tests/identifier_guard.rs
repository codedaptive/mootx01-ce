// codechi:test zit
//! The shared SQL identifier guard, and the PostgreSQL injection guard built on it.

use persistence_kit::error::{StorageError, validate_sql_identifier};

// ─────────────────────────────────────────────────────────────────
// validate_sql_identifier (shared util, also called by the SQLite backend (`sqlite/`) and the postgres/ backend files)
// ─────────────────────────────────────────────────────────────────

#[test]
fn identifier_guard_rejects_double_quote_in_identifier() {
    let bad = r#"id" FROM items; --"#;
    assert!(
        matches!(
            validate_sql_identifier(bad),
            Err(StorageError::InvalidIdentifier { .. })
        ),
        "double-quote in column name must be rejected"
    );
}

#[test]
fn identifier_guard_rejects_semicolon_in_identifier() {
    let bad = "id; DROP TABLE items; --";
    assert!(
        matches!(
            validate_sql_identifier(bad),
            Err(StorageError::InvalidIdentifier { .. })
        ),
        "semicolon in column name must be rejected"
    );
}

#[test]
fn identifier_guard_rejects_space_in_identifier() {
    assert!(
        matches!(
            validate_sql_identifier("my column"),
            Err(StorageError::InvalidIdentifier { .. })
        ),
        "space in column name must be rejected"
    );
}

#[test]
fn identifier_guard_rejects_empty_identifier() {
    assert!(
        matches!(
            validate_sql_identifier(""),
            Err(StorageError::InvalidIdentifier { .. })
        ),
        "empty string must be rejected as an identifier"
    );
}

#[test]
fn identifier_guard_rejects_digit_leading_identifier() {
    assert!(
        matches!(
            validate_sql_identifier("1id"),
            Err(StorageError::InvalidIdentifier { .. })
        ),
        "digit-leading identifier must be rejected"
    );
}

#[test]
fn identifier_guard_accepts_valid_identifiers() {
    assert!(validate_sql_identifier("id").is_ok());
    assert!(validate_sql_identifier("label").is_ok());
    assert!(validate_sql_identifier("flags").is_ok());
    assert!(validate_sql_identifier("row_id").is_ok());
    assert!(validate_sql_identifier("_label").is_ok());
    assert!(validate_sql_identifier("col2").is_ok());
}

// ─────────────────────────────────────────────────────────────────
// PostgreSQL identifier injection guard
//
// validate_sql_identifier is the shared allowlist used by SQLite's
// query_projected and PgRowStore::query_projected. These tests call the function
// directly: the identifier guard is unit-testable without a live PostgreSQL instance.
// ─────────────────────────────────────────────────────────────────

#[test]
fn pg_identifier_guard_rejects_double_quote() {
    // A column name containing '"' can escape the double-quote delimiter in
    // a dynamically-constructed SELECT list even after quoting.
    let result = validate_sql_identifier(r#"col" FROM secrets; --"#);
    assert!(
        matches!(result, Err(StorageError::InvalidIdentifier { .. })),
        "double-quote in pg column name must be rejected"
    );
}

#[test]
fn pg_identifier_guard_rejects_whitespace() {
    let result = validate_sql_identifier("col name");
    assert!(
        matches!(result, Err(StorageError::InvalidIdentifier { .. })),
        "space in pg column name must be rejected"
    );
}

#[test]
fn pg_identifier_guard_accepts_valid_names() {
    // Representative set of valid identifiers that must pass through.
    for name in &["id", "content_hash", "created_at", "_internal", "col1", "Col_2A"] {
        assert!(
            validate_sql_identifier(name).is_ok(),
            "valid identifier {:?} must be accepted",
            name
        );
    }
}
