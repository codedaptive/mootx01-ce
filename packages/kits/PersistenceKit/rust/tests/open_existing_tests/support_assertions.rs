//! The shared refusal assertions and the every-column-type schema.

use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// Shared case bodies, run against any backend
// ─────────────────────────────────────────────────────────────────

/// The seeded row's `body` decodes as text in a whole-row read and in a projected
/// read.
pub(super) fn assert_body_decodes_as_text(storage: &dyn Storage) {
    let whole = storage
        .row_store()
        .query("legacy", None, &[], None, None)
        .expect("the whole-row read answers");
    assert_eq!(whole.len(), 1, "the seeded row is read");
    assert_eq!(
        whole[0].values.get("body"),
        Some(&TypedValue::Text(BODY.to_string())),
        "the whole-row body decodes as text"
    );

    let projected = storage
        .row_store()
        .query_projected("legacy", &["id", "body"], None, &[], None, None)
        .expect("the projected read answers");
    assert_eq!(projected.len(), 1, "the seeded row is read by the projected query");
    assert_eq!(
        projected[0].values.get("body"),
        Some(&TypedValue::Text(BODY.to_string())),
        "the projected body decodes as text"
    );
}

/// A stored version that differs from the declared one is refused, and the stored
/// version does not move.
pub(super) fn assert_ledger_mismatch_refused(storage: &dyn Storage) {
    storage.open(&stamp_legacy(2)).expect("kit legacy is stamped at 2");
    assert_eq!(
        storage.open_existing(&legacy_at(3)),
        Err(requires_migration(2, 3)),
        "a ledger at 2 refuses a declaration at 3"
    );
    assert_eq!(storage.current_schema_version_for(KIT), Ok(2), "a refused open leaves the version at 2");
}

/// A declared table the estate does not hold is refused, and the refusal creates
/// no table.
pub(super) fn assert_missing_table_refused(storage: &dyn Storage) {
    storage.open(&stamp_legacy(3)).expect("kit legacy is stamped at 3, with no table");
    assert_eq!(
        storage.open_existing(&legacy_at(3)),
        Err(incomplete("legacy")),
        "a declared table the estate lacks is refused"
    );
    assert_eq!(storage.table_exists("legacy"), Ok(false), "a refused open creates no table");
}

/// A declared column whose type differs from the stored column is refused. The
/// estate stores `body` as an integer, and the declaration says text.
pub(super) fn assert_column_type_mismatch_refused(storage: &dyn Storage) {
    let integer_body = SchemaDeclaration::new(
        KIT,
        3,
        vec![TableDeclaration::new(
            "legacy",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("body")],
            vec!["id".to_string()],
        )],
    );
    storage.open(&integer_body).expect("the estate stores body as an integer");
    assert_eq!(
        storage.open_existing(&legacy_at(3)),
        Err(incomplete("legacy")),
        "a text body does not match the stored integer body"
    );
}

/// A table exercising every native column type emitted by `open`.
pub(super) fn every_column_type_schema() -> SchemaDeclaration {
    SchemaDeclaration::new("every_column_type", 1, vec![TableDeclaration::new(
        "all_types",
        vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::bitmap("flags"),
            ColumnDeclaration::text("body"),
            ColumnDeclaration::timestamp("created_at"),
            ColumnDeclaration::int("count"),
            ColumnDeclaration::float("score"),
            ColumnDeclaration::bool_col("enabled"),
            ColumnDeclaration::blob("bytes"),
            ColumnDeclaration::json("document"),
            ColumnDeclaration::hlc("clock"),
            ColumnDeclaration::fingerprint("fingerprint"),
        ],
        vec!["id".into()],
    )])
}
