// codechi:test zit
// decode_row_tests.rs — fail-closed tests of GrantStore::decode_row's `issued_at` handling.

use uuid::Uuid;

use super::{GrantStore, GrantStoreError};

#[test]
fn decode_row_valid_issued_at_succeeds() {
    let id = Uuid::new_v4();
    let grantee = Uuid::new_v4();
    let mut row: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    row.insert("id", Box::leak(id.to_string().into_boxed_str()));
    row.insert("grantee_id", Box::leak(grantee.to_string().into_boxed_str()));
    row.insert("issued_at", "2026-06-01T00:00:00Z");
    let result = GrantStore::decode_row(&row);
    assert!(result.is_ok(), "valid ISO-8601 issued_at must decode; got {:?}", result.err());
    let sg = result.unwrap();
    // 2026-06-01T00:00:00Z is Unix epoch second 1_780_272_000.
    assert!(
        (sg.grant.issued_at - 1_780_272_000.0).abs() < 1.0,
        "issued_at Unix epoch must be ~1780272000, got {}", sg.grant.issued_at
    );
}

#[test]
fn decode_row_corrupt_issued_at_returns_error_not_epoch_zero() {
    let id = Uuid::new_v4();
    let grantee = Uuid::new_v4();
    let mut row: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    row.insert("id", Box::leak(id.to_string().into_boxed_str()));
    row.insert("grantee_id", Box::leak(grantee.to_string().into_boxed_str()));
    row.insert("issued_at", "not-a-date");
    let result = GrantStore::decode_row(&row);
    assert!(result.is_err(), "corrupt issued_at must produce an error");
    match result.unwrap_err() {
        GrantStoreError::CorruptIssuedAt { stored_text } => {
            assert_eq!(stored_text, "not-a-date");
        }
        other => panic!("expected CorruptIssuedAt, got {:?}", other),
    }
}

#[test]
fn decode_row_empty_issued_at_returns_corrupt_error() {
    let id = Uuid::new_v4();
    let grantee = Uuid::new_v4();
    let mut row: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    row.insert("id", Box::leak(id.to_string().into_boxed_str()));
    row.insert("grantee_id", Box::leak(grantee.to_string().into_boxed_str()));
    row.insert("issued_at", "");
    let result = GrantStore::decode_row(&row);
    assert!(result.is_err(), "empty issued_at must error");
    assert!(matches!(result.unwrap_err(), GrantStoreError::CorruptIssuedAt { .. }));
}

#[test]
fn decode_row_absent_issued_at_returns_corrupt_error() {
    let id = Uuid::new_v4();
    let grantee = Uuid::new_v4();
    let mut row: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    row.insert("id", Box::leak(id.to_string().into_boxed_str()));
    row.insert("grantee_id", Box::leak(grantee.to_string().into_boxed_str()));
    let result = GrantStore::decode_row(&row);
    assert!(result.is_err(), "absent issued_at must error");
    assert!(matches!(result.unwrap_err(), GrantStoreError::CorruptIssuedAt { .. }));
}
