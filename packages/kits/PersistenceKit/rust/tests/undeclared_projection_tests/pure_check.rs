// codechi:test zit
//! V1 to V9: the pure check, `validate_projected_columns`, on the shared vectors.

use persistence_kit::error::{validate_projected_columns, StorageError};

use super::support::*;

// ---------------------------------------------------------------------------
// V1-V9: the pure check (contract C4)
// ---------------------------------------------------------------------------

/// V1: the first column the declaration does not declare is refused, with its table.
#[test]
fn v1_undeclared_column_is_refused_with_its_table_and_name() {
    assert_eq!(
        validate_projected_columns("items", &names(&["id", "ghost"]), Some(&declared())),
        Err(StorageError::UndeclaredColumn { table: "items".into(), column: "ghost".into() }),
    );
}

/// V2: a malformed name is `InvalidIdentifier`, even when an undeclared name follows it.
#[test]
fn v2_malformed_column_is_invalid_identifier_before_the_declaration_check() {
    assert_eq!(
        validate_projected_columns("items", &names(&["bad-name", "ghost"]), Some(&declared())),
        Err(StorageError::InvalidIdentifier { name: "bad-name".into() }),
    );
}

/// V3: every identifier check runs before any declaration check, wherever the
/// malformed name sits.
#[test]
fn v3_identifier_checks_run_before_any_declaration_check() {
    assert_eq!(
        validate_projected_columns("items", &names(&["ghost", "bad-name"]), Some(&declared())),
        Err(StorageError::InvalidIdentifier { name: "bad-name".into() }),
    );
}

/// V4: of several undeclared names, the first in caller order is the one refused.
#[test]
fn v4_first_undeclared_column_in_caller_order_is_refused() {
    assert_eq!(
        validate_projected_columns("items", &names(&["ghost", "phantom"]), Some(&declared())),
        Err(StorageError::UndeclaredColumn { table: "items".into(), column: "ghost".into() }),
    );
}

/// V5: an empty column list is a full read (S-171): no check, whatever the table
/// name and whether or not a declaration exists.
#[test]
fn v5_empty_column_list_is_a_full_read_with_no_check() {
    assert_eq!(validate_projected_columns("items", &[], None), Ok(()));
    assert_eq!(validate_projected_columns("bad-table", &[], None), Ok(()));
    assert_eq!(validate_projected_columns("bad-table", &[], Some(&declared())), Ok(()));
}

/// V6: a table with no declaration is not refused here; each backend keeps its
/// own undeclared-table handling.
#[test]
fn v6_undeclared_table_is_not_refused_by_the_column_check() {
    assert_eq!(validate_projected_columns("items", &names(&["ghost"]), None), Ok(()));
}

/// V7: a malformed table name is `InvalidIdentifier`, before any column is looked at.
#[test]
fn v7_malformed_table_name_is_invalid_identifier() {
    assert_eq!(
        validate_projected_columns("bad-table", &names(&["id"]), Some(&declared())),
        Err(StorageError::InvalidIdentifier { name: "bad-table".into() }),
    );
}

/// V8: every column declared, in any order, passes.
#[test]
fn v8_declared_columns_in_any_order_pass() {
    assert_eq!(validate_projected_columns("items", &names(&["label", "id"]), Some(&declared())), Ok(()));
}

/// V9: the refusal the check returns for `[id, ghost]` displays as the pinned text.
#[test]
fn v9_refusal_text_is_the_pinned_message() {
    let err = validate_projected_columns("items", &names(&["id", "ghost"]), Some(&declared()))
        .expect_err("ghost is not declared, so the check refuses it");
    assert_eq!(err.to_string(), REFUSAL_TEXT);
}

/// V9b: a constructed `UndeclaredColumn` displays as the pinned text.
#[test]
fn v9b_variant_displays_the_pinned_text() {
    assert_eq!(
        StorageError::UndeclaredColumn { table: "items".into(), column: "ghost".into() }.to_string(),
        REFUSAL_TEXT,
    );
}

/// A malformed column is `InvalidIdentifier` even for a table with no declaration.
#[test]
fn malformed_column_is_refused_with_no_declaration() {
    assert_eq!(
        validate_projected_columns("items", &names(&["bad-name"]), None),
        Err(StorageError::InvalidIdentifier { name: "bad-name".into() }),
    );
}

/// A malformed table is `InvalidIdentifier` even with no declaration.
#[test]
fn malformed_table_is_refused_with_no_declaration() {
    assert_eq!(
        validate_projected_columns("bad-table", &names(&["id"]), None),
        Err(StorageError::InvalidIdentifier { name: "bad-table".into() }),
    );
}
