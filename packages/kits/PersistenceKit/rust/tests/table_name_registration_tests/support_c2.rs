//! Setup for the C2 vectors: the declarations, the pass row and the refusal assertions.

use std::collections::BTreeMap;
use persistence_kit::schema::{
    ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation,
    TableDeclaration,
};
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use uuid::Uuid;
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// C2 (table-name-i21 step 2): column, index and migration-operation
// names refused at registration, before any SQL runs, on SQLite and
// InMemory. Vectors R1-R9 and the pass vector. Every refusal vector
// carries exactly one bad identifier; the error names exactly that
// identifier; a refused declaration leaves nothing behind.
// ─────────────────────────────────────────────────────────────────

/// A table `t_ok` keyed by a uuid `id`, with `columns` after the key.
pub(super) fn t_ok_with(columns: Vec<ColumnDeclaration>) -> TableDeclaration {
    let mut all = vec![ColumnDeclaration::uuid("id")];
    all.extend(columns);
    TableDeclaration::new("t_ok", all, vec!["id".to_string()])
}

/// Version 1 of the migration vectors: `t_ok` with columns `id` and `c_1`.
pub(super) fn base_v1() -> SchemaDeclaration {
    schema(1, vec![t_ok_with(vec![ColumnDeclaration::text("c_1")])])
}

/// Version 2 of the migration vectors: the same tables plus one hop from
/// version 1 to 2 that carries `operation`.
fn hop_to_v2(operation: SchemaOperation) -> SchemaDeclaration {
    schema(2, vec![t_ok_with(vec![ColumnDeclaration::text("c_1")])]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![operation],
    }])
}

/// R1-R4 declaration: `t_ok` whose one column after the key is `column`.
pub(super) fn declaration_with_column(column: &str) -> SchemaDeclaration {
    schema(1, vec![t_ok_with(vec![ColumnDeclaration::text(column)])])
}

/// R5-R6 declaration: `t_ok` with column `c_1` and one index `name` on
/// `columns`.
pub(super) fn declaration_with_index(name: &str, columns: &[&str]) -> SchemaDeclaration {
    let index = IndexDeclaration::new(name, "t_ok", columns.iter().map(|c| c.to_string()).collect());
    schema(1, vec![t_ok_with(vec![ColumnDeclaration::text("c_1")])]).with_indices(vec![index])
}

/// The pass vector: `t_ok` with columns `c_1`, `_c` and `order` (a reserved
/// word, so the DDL must quote it), indexed on `c_1` and on `order`.
pub(super) fn pass_declaration() -> SchemaDeclaration {
    schema(
        1,
        vec![t_ok_with(vec![
            ColumnDeclaration::text("c_1"),
            ColumnDeclaration::text("_c"),
            ColumnDeclaration::text("order"),
        ])],
    )
    .with_indices(vec![
        IndexDeclaration::new("idx_t_ok_c_1", "t_ok", vec!["c_1".to_string()]),
        IndexDeclaration::new("idx_t_ok_order", "t_ok", vec!["order".to_string()]),
    ])
}

/// The row the pass vector writes: one value per declared column.
fn pass_row() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("c_1".to_string(), TypedValue::Text("one".to_string())),
        ("_c".to_string(), TypedValue::Text("two".to_string())),
        ("order".to_string(), TypedValue::Text("three".to_string())),
    ])
}

/// Asserts that `open` refuses `declared` with `bad` by name, and that the
/// refusal leaves nothing behind: `t_ok` is not created (`t_ok_exists` is the
/// backend's probe) and the kit's stored version stays 0.
pub(super) fn assert_open_refused(
    storage: &dyn Storage,
    declared: &SchemaDeclaration,
    bad: &str,
    t_ok_exists: impl Fn() -> bool,
) {
    assert_eq!(storage.open(declared), Err(refused(bad)), "open must refuse {bad:?} by name");
    assert!(!t_ok_exists(), "a refused open must not create t_ok");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 0, "a refused open stamps nothing");
}

/// Asserts that a version-1 to version-2 hop carrying `operation` is refused
/// by name, and that the stored version stays at 1. The caller probes the
/// backend for whatever the hop would have changed.
pub(super) fn assert_migrate_refused(storage: &dyn Storage, operation: SchemaOperation, bad: &str) {
    storage.open(&base_v1()).expect("the base opens at version 1");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 1, "the base stamps version 1");
    assert_eq!(storage.migrate(&hop_to_v2(operation)), Err(refused(bad)), "migrate must refuse {bad:?} by name");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 1, "the stored version must not move");
}

/// Writes the pass row through the row store and reads it back: the `order`
/// value must come back unchanged, so the reserved-word column round-trips.
pub(super) fn assert_pass_round_trip(storage: &dyn Storage) {
    let row_store = storage.row_store();
    row_store.insert("t_ok", pass_row()).expect("the pass row inserts");
    let rows = row_store.query("t_ok", None, &[], None, None).expect("the pass table reads");
    assert_eq!(rows.len(), 1, "one row was written");
    assert_eq!(rows[0].get("order"), Some(&TypedValue::Text("three".to_string())), "order must round-trip");
}
